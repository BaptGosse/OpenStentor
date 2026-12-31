//! The intercom, receiving: a VBAN stream of the local network, played into a channel of the console.
//!
//! VBAN has no password: only the addresses of the allow-list are listened to, and only the stream
//! of the chosen name.

use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use openstentor_computer::PlaybackChannel;
use openstentor_i18n::tr;

use super::access::Net;
use super::bus::RATE;
use super::jitter::Jitter;
use super::playback::{self, Player};
use super::vban::{Header, unpack, wire_name};
use crate::meters::to_db;

const BLOCK: usize = 480;
const SILENT_AFTER: Duration = Duration::from_secs(1);

/// Why a packet is not played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    Address,
    Name,
    Rate,
}

pub struct Plan {
    pub port: u16,
    pub name: String,
    pub channel: PlaybackChannel,
    pub allow: Vec<Net>,
    pub jitter_ms: u32,
}

/// Whether a packet from `from` is for us.
pub fn accept(plan: &Plan, from: IpAddr, header: &Header) -> Result<(), Reject> {
    if !plan.allow.iter().any(|n| n.contains(from)) {
        return Err(Reject::Address);
    }
    if header.name != wire_name(&plan.name) {
        return Err(Reject::Name);
    }
    if header.rate() != Some(RATE) {
        return Err(Reject::Rate);
    }
    Ok(())
}

/// Two channels out of a packet: a single channel on both sides, the first two of the others.
pub fn stereo(channels: usize, samples: &[f32]) -> Vec<f32> {
    match channels {
        0 => Vec::new(),
        1 => samples.iter().flat_map(|s| [*s, *s]).collect(),
        2 => samples.to_vec(),
        n => samples.chunks_exact(n).flat_map(|f| [f[0], f[1]]).collect(),
    }
}

/// What the receiving says about itself.
pub struct Stats {
    pub packets: AtomicU64,
    pub refused: AtomicU64,
    /// Peak of the last block played, in dB, as the bits of an `f32`.
    pub level: AtomicU32,
    pub problem: Mutex<Option<String>>,
}

impl Stats {
    pub fn level_db(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }
}

/// The running receiver, which stops when dropped.
pub struct Receiving {
    stop: Arc<AtomicBool>,
    pub stats: Arc<Stats>,
}

impl Drop for Receiving {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

struct Shared {
    jitter: Mutex<Jitter>,
    last: Mutex<Option<Instant>>,
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn start(plan: Plan) -> Result<Receiving, String> {
    let socket = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], plan.port)))
        .map_err(|_| tr!("The port {port} is already used", port = plan.port))?;
    socket.set_read_timeout(Some(Duration::from_millis(100))).map_err(|e| e.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let stats = Arc::new(Stats {
        packets: AtomicU64::new(0),
        refused: AtomicU64::new(0),
        level: AtomicU32::new(f32::NEG_INFINITY.to_bits()),
        problem: Mutex::new(None),
    });
    let target = (RATE / 1000 * plan.jitter_ms.clamp(5, 500)) as usize;
    let shared = Arc::new(Shared {
        jitter: Mutex::new(Jitter::new(2, target, target * 4 + BLOCK * 2)),
        last: Mutex::new(None),
    });
    let channel = plan.channel;
    {
        let (flag, stats, shared) = (stop.clone(), stats.clone(), shared.clone());
        thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            let mut samples = Vec::new();
            while !flag.load(Ordering::Relaxed) {
                let Ok((n, from)) = socket.recv_from(&mut buffer) else { continue };
                let Ok((header, data)) = Header::decode(&buffer[..n]) else { continue };
                if accept(&plan, from.ip(), &header).is_err() {
                    stats.refused.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                samples.clear();
                unpack(header.format, data, &mut samples);
                let pair = stereo(header.channels, &samples);
                locked(&shared.jitter).push(header.counter, &pair);
                *locked(&shared.last) = Some(Instant::now());
                stats.packets.fetch_add(1, Ordering::Relaxed);
            }
        });
    }
    {
        let (flag, stats) = (stop.clone(), stats.clone());
        thread::spawn(move || play(&flag, &stats, &shared, channel));
    }
    Ok(Receiving { stop, stats })
}

fn play(flag: &AtomicBool, stats: &Stats, shared: &Shared, channel: PlaybackChannel) {
    let mut player: Option<Box<dyn Player>> = None;
    let mut block = vec![0.0f32; BLOCK * 2];
    let mut next = Instant::now();
    while !flag.load(Ordering::Relaxed) {
        let active = locked(&shared.last).is_some_and(|t| t.elapsed() < SILENT_AFTER);
        if !active && locked(&shared.jitter).frames() == 0 {
            player = None;
            stats.level.store(f32::NEG_INFINITY.to_bits(), Ordering::Relaxed);
            thread::sleep(Duration::from_millis(50));
            next = Instant::now();
            continue;
        }
        if player.is_none() {
            match playback::open(channel) {
                Ok(p) => {
                    player = Some(p);
                    *locked(&stats.problem) = None;
                }
                Err(why) => {
                    *locked(&stats.problem) = Some(why);
                    thread::sleep(Duration::from_secs(1));
                    continue;
                }
            }
        }
        locked(&shared.jitter).pull(&mut block);
        let peak = block.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        stats.level.store(to_db(peak).to_bits(), Ordering::Relaxed);
        if let Some(p) = player.as_mut()
            && p.write(&block).is_err()
        {
            player = None;
            *locked(&stats.problem) = Some(tr!("The console's channel is not there"));
            thread::sleep(Duration::from_secs(1));
        }
        next += Duration::from_millis(10);
        let now = Instant::now();
        if next > now {
            thread::sleep(next - now);
        } else {
            next = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lan::access::parse_list;
    use crate::lan::vban::Format;

    fn plan() -> Plan {
        Plan {
            port: 6980,
            name: "Intercom".into(),
            channel: PlaybackChannel::Chat,
            allow: parse_list("192.168.1.30").expect("list"),
            jitter_ms: 20,
        }
    }

    fn header(name: &str, rate_index: u8) -> Header {
        Header { rate_index, samples: 256, channels: 2, format: Format::I16, name: name.into(), counter: 0 }
    }

    fn ip(text: &str) -> IpAddr {
        text.parse().expect("address")
    }

    #[test]
    fn only_the_allowed_address_and_the_chosen_name_are_played() {
        let p = plan();
        assert_eq!(accept(&p, ip("192.168.1.30"), &header("Intercom", 3)), Ok(()));
        assert_eq!(accept(&p, ip("192.168.1.31"), &header("Intercom", 3)), Err(Reject::Address));
        assert_eq!(accept(&p, ip("192.168.1.30"), &header("Other", 3)), Err(Reject::Name));
        assert_eq!(accept(&p, ip("192.168.1.30"), &header("Intercom", 16)), Err(Reject::Rate));
        let nobody = Plan { allow: Vec::new(), ..plan() };
        assert_eq!(accept(&nobody, ip("192.168.1.30"), &header("Intercom", 3)), Err(Reject::Address));
    }

    #[test]
    fn a_long_name_is_compared_as_it_travels() {
        let p = Plan { name: "a very long stream name".into(), ..plan() };
        assert_eq!(accept(&p, ip("192.168.1.30"), &header("a very long stre", 3)), Ok(()));
    }

    #[test]
    fn any_packet_becomes_two_channels() {
        assert_eq!(stereo(1, &[0.5, 0.25]), [0.5, 0.5, 0.25, 0.25]);
        assert_eq!(stereo(2, &[0.1, 0.2]), [0.1, 0.2]);
        assert_eq!(stereo(4, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), [1.0, 2.0, 5.0, 6.0]);
        assert!(stereo(0, &[1.0]).is_empty());
    }
}
