//! A low-latency stream that other software finds by itself: RTP packets of 16-bit linear audio
//! to a multicast group, announced with SAP (the announcements VLC lists as "Network streams (SAP)"
//! and PipeWire can receive). Multicast cannot be protected by a password: a unicast destination
//! sends to one computer only and announces nothing.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use openstentor_i18n::tr;

use super::bus::{Bus, RATE};

pub const SAP_GROUP: Ipv4Addr = Ipv4Addr::new(224, 2, 127, 254);
pub const SAP_PORT: u16 = 9875;
pub const PAYLOAD_TYPE: u8 = 96;
/// Most channels sent in one stream: what receivers of the AES67 kind expect is 8.
pub const MAX_CHANNELS: usize = 64;
/// Bytes of audio in a packet, at most.
const MAX_PAYLOAD: usize = 1400;
const ANNOUNCE_EVERY: Duration = Duration::from_secs(5);

/// Cuts a flow of interleaved samples into RTP packets of 16-bit big-endian samples.
pub struct Packetizer {
    ssrc: u32,
    sequence: u16,
    timestamp: u32,
    channels: usize,
    frames: usize,
    bits: u8,
    pending: Vec<f32>,
}

impl Packetizer {
    /// `ptime_ms` is the duration of a packet; it is cut to what fits in one datagram.
    pub fn new(ssrc: u32, channels: usize, ptime_ms: u32) -> Packetizer {
        Packetizer::with_bits(ssrc, channels, ptime_ms, 16)
    }

    /// Like [`Packetizer::new`], with samples of 16 bits (L16) or 24 bits (L24).
    pub fn with_bits(ssrc: u32, channels: usize, ptime_ms: u32, bits: u8) -> Packetizer {
        let bits = if bits == 24 { 24 } else { 16 };
        let channels = channels.clamp(1, MAX_CHANNELS);
        let width = usize::from(bits / 8);
        let per_ms = (RATE / 1000) as usize;
        let fits = MAX_PAYLOAD / (channels * width);
        let mut frames = (per_ms * ptime_ms.max(1) as usize).min(fits).max(1);
        if frames >= per_ms {
            frames -= frames % per_ms;
        }
        Packetizer { ssrc, sequence: 0, timestamp: 0, channels, frames, bits, pending: Vec::new() }
    }

    pub fn frames(&self) -> usize {
        self.frames
    }

    /// The duration of a packet in whole milliseconds, as announced; at least 1.
    pub fn ptime_ms(&self) -> u32 {
        ((self.frames as u32) / (RATE / 1000)).max(1)
    }

    /// The sequence number and the timestamp the next packet will carry.
    pub fn next_position(&self) -> (u16, u32) {
        (self.sequence, self.timestamp)
    }

    pub fn push(&mut self, interleaved: &[f32]) -> Vec<Vec<u8>> {
        self.pending.extend_from_slice(interleaved);
        let step = self.frames * self.channels;
        let mut packets = Vec::new();
        let mut used = 0;
        while self.pending.len() - used >= step {
            let mut packet = Vec::with_capacity(12 + step * 3);
            packet.push(0x80);
            packet.push(PAYLOAD_TYPE);
            packet.extend_from_slice(&self.sequence.to_be_bytes());
            packet.extend_from_slice(&self.timestamp.to_be_bytes());
            packet.extend_from_slice(&self.ssrc.to_be_bytes());
            for s in &self.pending[used..used + step] {
                if self.bits == 24 {
                    let value = (s.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
                    packet.extend_from_slice(&value.to_be_bytes()[1..]);
                } else {
                    packet.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_767.0).round() as i16).to_be_bytes());
                }
            }
            packets.push(packet);
            self.sequence = self.sequence.wrapping_add(1);
            self.timestamp = self.timestamp.wrapping_add(self.frames as u32);
            used += step;
        }
        self.pending.drain(..used);
        packets
    }
}

/// The description of the stream that receivers read.
pub struct Session<'a> {
    pub name: &'a str,
    pub origin: Ipv4Addr,
    pub destination: Ipv4Addr,
    pub port: u16,
    pub ttl: u8,
    pub channels: usize,
    pub ptime_ms: u32,
    pub id: u64,
    /// Names of the channels, in order, for people reading the description.
    pub channel_names: &'a [String],
}

fn plain(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

impl Session<'_> {
    pub fn sdp(&self) -> String {
        let connection = if self.destination.is_multicast() {
            format!("{}/{}", self.destination, self.ttl.max(1))
        } else {
            self.destination.to_string()
        };
        let mut sdp = format!(
            "v=0\r\no=- {id} {id} IN IP4 {origin}\r\ns={name}\r\n",
            id = self.id,
            origin = self.origin,
            name = plain(self.name)
        );
        if !self.channel_names.is_empty() {
            let names: Vec<String> = self.channel_names.iter().map(|n| plain(n)).collect();
            sdp.push_str(&format!("i={}\r\n", names.join(", ")));
        }
        sdp.push_str(&format!(
            "c=IN IP4 {connection}\r\nt=0 0\r\nm=audio {port} RTP/AVP {pt}\r\na=rtpmap:{pt} L16/{rate}/{channels}\r\na=ptime:{ptime}\r\na=recvonly\r\n",
            port = self.port,
            pt = PAYLOAD_TYPE,
            rate = RATE,
            channels = self.channels,
            ptime = self.ptime_ms
        ));
        sdp
    }
}

/// A SAP packet: `deletion` tells receivers to forget the stream.
pub fn sap_packet(origin: Ipv4Addr, id: u64, sdp: &str, deletion: bool) -> Vec<u8> {
    let mut packet = vec![0x20 | if deletion { 0x04 } else { 0 }, 0];
    packet.extend_from_slice(&((id ^ (id >> 16)) as u16).to_be_bytes());
    packet.extend_from_slice(&origin.octets());
    packet.extend_from_slice(b"application/sdp\0");
    packet.extend_from_slice(sdp.as_bytes());
    packet
}

/// What the sending says about itself.
#[derive(Default)]
pub struct Counters {
    pub packets: AtomicU64,
}

/// The description of the stream running now, which the HTTP server hands out; empty while none runs.
pub type Published = Arc<Mutex<Option<String>>>;

/// Name of the file made for players that need the description.
pub const SDP_FILE: &str = "OpenStentor.sdp";

/// Writes the description into `dir`, creating it if needed, and tells where it went.
pub fn save_sdp(dir: &Path, sdp: &str) -> Result<PathBuf, String> {
    let fail = |e: std::io::Error| {
        tr!("The file could not be saved in {folder}: {error}", folder = dir.display(), error = e)
    };
    std::fs::create_dir_all(dir).map_err(fail)?;
    let file = dir.join(SDP_FILE);
    std::fs::write(&file, sdp).map_err(fail)?;
    Ok(file)
}

/// The running stream; it stops when dropped.
pub struct Sending {
    stop: Arc<AtomicBool>,
    pub counters: Arc<Counters>,
    /// The description receivers read.
    pub sdp: String,
}

impl Drop for Sending {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Where the stream goes and how it is described.
pub struct Plan {
    pub name: String,
    pub destination: Ipv4Addr,
    pub port: u16,
    pub ttl: u8,
    pub ptime_ms: u32,
    pub origin: Ipv4Addr,
    pub channel_names: Vec<String>,
}

impl Plan {
    /// Whether this is announced: only a multicast group is.
    pub fn announced(&self) -> bool {
        self.destination.is_multicast()
    }
}

pub fn start(bus: &Arc<Bus>, plan: Plan, id: u64) -> Result<Sending, String> {
    let sub = bus.subscribe()?;
    let channels = bus.width().clamp(1, MAX_CHANNELS);
    let socket = UdpSocket::bind(SocketAddrV4::new(plan.origin, 0))
        .or_else(|_| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)))
        .map_err(|e| e.to_string())?;
    if plan.destination.is_multicast() {
        socket.set_multicast_ttl_v4(u32::from(plan.ttl.max(1))).map_err(|e| e.to_string())?;
        socket.set_multicast_loop_v4(true).map_err(|e| e.to_string())?;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let counters = Arc::new(Counters::default());
    let (flag, count) = (stop.clone(), counters.clone());
    let target = SocketAddr::new(IpAddr::V4(plan.destination), plan.port);
    let sap = SocketAddr::new(IpAddr::V4(SAP_GROUP), SAP_PORT);
    let packetizer = Packetizer::new((id & 0xFFFF_FFFF) as u32, channels, plan.ptime_ms);
    let session = Session {
        name: &plan.name,
        origin: plan.origin,
        destination: plan.destination,
        port: plan.port,
        ttl: plan.ttl,
        channels,
        ptime_ms: packetizer.ptime_ms(),
        id,
        channel_names: &plan.channel_names,
    };
    let sdp = session.sdp();
    let text = sdp.clone();
    thread::spawn(move || {
        let mut packetizer = packetizer;
        let sdp = text;
        let mut last = Instant::now().checked_sub(ANNOUNCE_EVERY).unwrap_or_else(Instant::now);
        while !flag.load(Ordering::Relaxed) {
            if plan.announced() && last.elapsed() >= ANNOUNCE_EVERY {
                let _ = socket.send_to(&sap_packet(plan.origin, id, &sdp, false), sap);
                last = Instant::now();
            }
            match sub.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(chunk) => {
                    for packet in packetizer.push(&chunk) {
                        if socket.send_to(&packet, target).is_ok() {
                            count.packets.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        if plan.announced() {
            let _ = socket.send_to(&sap_packet(plan.origin, id, &sdp, true), sap);
        }
    });
    Ok(Sending { stop, counters, sdp })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packets_have_an_rtp_header_and_big_endian_samples() {
        let mut p = Packetizer::new(0x0102_0304, 2, 10);
        assert_eq!(p.frames(), 336);
        let packets = p.push(&vec![1.0; 2 * 672]);
        assert_eq!(packets.len(), 2);
        let first = &packets[0];
        assert_eq!(first.len(), 12 + 336 * 2 * 2);
        assert_eq!(&first[..2], &[0x80, 96]);
        assert_eq!(&first[2..4], &[0, 0]);
        assert_eq!(&first[8..12], &[1, 2, 3, 4]);
        assert_eq!(&first[12..14], &[0x7F, 0xFF]);
        assert_eq!(&packets[1][2..4], &[0, 1]);
        assert_eq!(&packets[1][4..8], &336u32.to_be_bytes());
    }

    #[test]
    fn samples_of_24_bits_take_three_bytes_each() {
        let mut p = Packetizer::with_bits(1, 2, 10, 24);
        assert_eq!(p.frames(), 192);
        assert_eq!(p.next_position(), (0, 0));
        let packets = p.push(&vec![1.0; 2 * 192]);
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0].len(), 12 + 192 * 2 * 3);
        assert_eq!(&packets[0][12..15], &[0x7F, 0xFF, 0xFF]);
        assert_eq!(p.next_position(), (1, 192));
        let many = Packetizer::with_bits(1, 20, 10, 24);
        assert!(12 + many.frames() * 20 * 3 <= 1500);
    }

    #[test]
    fn a_packet_lasts_a_whole_number_of_milliseconds_and_the_announcement_says_so() {
        let stereo = Packetizer::new(1, 2, 10);
        assert_eq!((stereo.frames(), stereo.ptime_ms()), (336, 7));
        assert_eq!(stereo.frames() % 48, 0);
        let wide = Packetizer::with_bits(1, 2, 10, 24);
        assert_eq!((wide.frames(), wide.ptime_ms()), (192, 4));
        let short = Packetizer::new(1, 2, 5);
        assert_eq!((short.frames(), short.ptime_ms()), (240, 5));
        let many = Packetizer::new(1, 64, 10);
        assert_eq!((many.frames(), many.ptime_ms()), (10, 1));
    }

    #[test]
    fn many_channels_make_shorter_packets_that_still_fit() {
        let p = Packetizer::new(1, 20, 10);
        assert_eq!(p.frames(), 35);
        assert!(12 + p.frames() * 20 * 2 <= 1500);
    }

    #[test]
    fn the_description_says_how_to_receive() {
        let names = vec!["Main L".to_string(), "Main R".to_string()];
        let session = Session {
            name: "Studio",
            origin: Ipv4Addr::new(192, 168, 1, 20),
            destination: Ipv4Addr::new(239, 255, 74, 1),
            port: 5004,
            ttl: 1,
            channels: 2,
            ptime_ms: 10,
            id: 7,
            channel_names: &names,
        };
        let sdp = session.sdp();
        assert!(sdp.starts_with("v=0\r\no=- 7 7 IN IP4 192.168.1.20\r\ns=Studio\r\n"));
        assert!(sdp.contains("i=Main L, Main R\r\n"));
        assert!(sdp.contains("c=IN IP4 239.255.74.1/1\r\n"));
        assert!(sdp.contains("m=audio 5004 RTP/AVP 96\r\na=rtpmap:96 L16/48000/2\r\n"));
        assert!(sdp.contains("a=ptime:10\r\n"));
        let unicast = Session { destination: Ipv4Addr::new(192, 168, 1, 30), ..session };
        assert!(unicast.sdp().contains("c=IN IP4 192.168.1.30\r\n"));
    }

    #[test]
    fn the_announcement_has_the_sap_layout() {
        let packet = sap_packet(Ipv4Addr::new(192, 168, 1, 20), 5, "v=0\r\n", false);
        assert_eq!(packet[0], 0x20);
        assert_eq!(packet[1], 0);
        assert_eq!(&packet[4..8], &[192, 168, 1, 20]);
        assert_eq!(&packet[8..24], b"application/sdp\0");
        assert!(packet.ends_with(b"v=0\r\n"));
        assert_eq!(sap_packet(Ipv4Addr::LOCALHOST, 5, "", true)[0], 0x24);
    }

    #[test]
    fn the_description_is_saved_in_a_file_named_after_the_application() {
        let dir = tempfile::tempdir().expect("dir");
        let folder = dir.path().join("Downloads");
        let file = save_sdp(&folder, "v=0\r\n").expect("saved");
        assert_eq!(file, folder.join("OpenStentor.sdp"));
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "v=0\r\n");
        let blocked = dir.path().join("plain");
        std::fs::write(&blocked, "x").expect("file");
        assert!(save_sdp(&blocked.join("inside"), "v=0\r\n").is_err());
    }

    #[test]
    fn only_a_group_is_announced() {
        let plan = |d: Ipv4Addr| Plan {
            name: String::new(),
            destination: d,
            port: 1,
            ttl: 1,
            ptime_ms: 10,
            origin: Ipv4Addr::LOCALHOST,
            channel_names: Vec::new(),
        };
        assert!(plan(Ipv4Addr::new(239, 1, 1, 1)).announced());
        assert!(!plan(Ipv4Addr::new(192, 168, 1, 3)).announced());
    }
}
