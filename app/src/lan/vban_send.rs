//! The intercom, sending: the mix or chosen channels of the console as a VBAN stream.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use openstentor_i18n::tr;

use super::access::is_local;
use super::bus::{Bus, RATE};
use super::vban::{Format, Sender};

/// How long a name is waited for on the thread of the interface; a slower answer is kept for the
/// next time.
const RESOLVE_WAIT: Duration = Duration::from_millis(1500);
const KEEP_NAMES: Duration = Duration::from_secs(5 * 60);
const MOST_NAMES: usize = 64;

type Names = Mutex<HashMap<(String, u16), (Instant, Vec<SocketAddr>)>>;

fn names() -> &'static Names {
    static NAMES: OnceLock<Names> = OnceLock::new();
    NAMES.get_or_init(Mutex::default)
}

fn remember(text: &str, port: u16, found: Vec<SocketAddr>) {
    let mut names = names().lock().unwrap_or_else(|e| e.into_inner());
    if names.len() >= MOST_NAMES {
        names.retain(|_, (when, _)| when.elapsed() < KEEP_NAMES);
    }
    if names.len() < MOST_NAMES {
        names.insert((text.to_string(), port), (Instant::now(), found));
    }
}

/// The addresses of a name or of `name:port`. The names already found are kept for a few minutes,
/// and the lookup runs on a thread of its own that is waited for a moment only: a name server that
/// does not answer cannot freeze the interface.
fn resolve(text: &str, port: u16) -> Vec<SocketAddr> {
    let key = (text.to_string(), port);
    if let Some((when, found)) = names().lock().unwrap_or_else(|e| e.into_inner()).get(&key)
        && when.elapsed() < KEEP_NAMES
    {
        return found.clone();
    }
    let (tx, rx) = mpsc::channel();
    let name = text.to_string();
    thread::spawn(move || {
        let found: Vec<SocketAddr> = name
            .to_socket_addrs()
            .or_else(|_| (name.as_str(), port).to_socket_addrs())
            .map(|a| a.collect())
            .unwrap_or_default();
        if !found.is_empty() {
            remember(&name, port, found.clone());
        }
        let _ = tx.send(found);
    });
    rx.recv_timeout(RESOLVE_WAIT).unwrap_or_default()
}

/// The address a stream is sent to. It must be on the local network: a stream is never sent to the
/// internet.
pub fn destination(text: &str, port: u16) -> Result<SocketAddr, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(tr!("Type the address of the computer that receives the intercom"));
    }
    let candidates: Vec<SocketAddr> = match text.parse::<IpAddr>() {
        Ok(ip) => vec![SocketAddr::new(ip, port)],
        Err(_) => resolve(text, port),
    };
    let found = candidates
        .into_iter()
        .next()
        .ok_or_else(|| tr!("\"{address}\" cannot be found on the network", address = text))?;
    if is_local(found.ip()) {
        Ok(found)
    } else {
        Err(tr!("The intercom only goes to the local network: this address is on the internet"))
    }
}

/// What the sending is doing.
#[derive(Default)]
pub struct Stats {
    pub packets: AtomicU64,
    pub problem: Mutex<Option<String>>,
}

/// The running intercom, which stops when dropped.
pub struct Sending {
    stop: Arc<AtomicBool>,
    pub stats: Arc<Stats>,
}

impl Drop for Sending {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub struct Plan {
    pub to: SocketAddr,
    pub name: String,
    pub format: Format,
    pub frame: usize,
}

pub fn start(bus: &Arc<Bus>, plan: Plan) -> Result<Sending, String> {
    let sub = bus.subscribe()?;
    let channels = bus.width();
    let mut sender = Sender::new(&plan.name, RATE, channels, plan.format, plan.frame)
        .ok_or_else(|| tr!("This stream cannot be sent: too many channels"))?;
    let socket =
        UdpSocket::bind(if plan.to.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }).map_err(|e| e.to_string())?;
    socket.set_broadcast(true).map_err(|e| e.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let stats = Arc::new(Stats::default());
    let (flag, seen) = (stop.clone(), stats.clone());
    thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
            match sub.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(chunk) => {
                    for packet in sender.push(&chunk) {
                        if socket.send_to(&packet, plan.to).is_ok() {
                            seen.packets.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    if !flag.load(Ordering::Relaxed) {
                        *seen.problem.lock().unwrap_or_else(|e| e.into_inner()) =
                            Some(tr!("The console's sound stopped"));
                    }
                    break;
                }
            }
        }
    });
    Ok(Sending { stop, stats })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lan::bus::tests::Fake;
    use crate::lan::bus::{Bus, ChannelSet};
    use crate::lan::vban::Header;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn the_destination_must_be_typed_and_local() {
        assert!(destination("", 6980).is_err());
        assert_eq!(destination("192.168.1.30", 6980).expect("local").to_string(), "192.168.1.30:6980");
        assert_eq!(destination("255.255.255.255", 6980).expect("broadcast").port(), 6980);
        assert!(destination("8.8.8.8", 6980).expect_err("internet").contains("local network"));
    }

    #[test]
    fn a_name_found_once_is_not_looked_up_again_on_the_thread_of_the_interface() {
        let host = "studio-pc.openstentor-test.invalid";
        assert!(destination(host, 6980).is_err());
        remember(host, 6980, vec!["192.168.1.30:6980".parse().expect("address")]);
        let started = Instant::now();
        assert_eq!(destination(host, 6980).expect("remembered").to_string(), "192.168.1.30:6980");
        assert!(started.elapsed() < Duration::from_millis(100));
        assert!(destination(host, 6981).is_err(), "the port is part of what is remembered");
        remember("far-pc.openstentor-test.invalid", 6980, vec!["8.8.8.8:6980".parse().expect("address")]);
        assert!(
            destination("far-pc.openstentor-test.invalid", 6980)
                .expect_err("internet")
                .contains("local network")
        );
    }

    #[test]
    fn the_stream_arrives_as_vban_packets() {
        let receiver = UdpSocket::bind("127.0.0.1:0").expect("socket");
        receiver.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        let provider = Arc::new(Fake { opened: AtomicUsize::new(0) });
        let bus = Bus::new(ChannelSet::main(), provider);
        let plan = Plan {
            to: receiver.local_addr().expect("address"),
            name: "Intercom".into(),
            format: Format::I16,
            frame: 256,
        };
        let sending = start(&bus, plan).expect("started");
        let mut buffer = [0u8; 2048];
        let (n, _) = receiver.recv_from(&mut buffer).expect("packet");
        let (header, data) = Header::decode(&buffer[..n]).expect("decoded");
        assert_eq!((header.name.as_str(), header.samples, header.channels), ("Intercom", 256, 2));
        assert_eq!(header.rate(), Some(48_000));
        assert_eq!(data.len(), 256 * 2 * 2);
        assert!(sending.stats.packets.load(Ordering::Relaxed) >= 1);
    }
}
