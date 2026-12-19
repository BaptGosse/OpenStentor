//! An RTSP server: players such as VLC, ffplay and the Media Source of OBS open
//! `rtsp://<computer>:8554/mix` and get the sound as RTP, over UDP or interleaved in the RTSP
//! connection. One capture feeds every client: the packets are made once and sent to each.
//!
//! Pure Rust on `std::net`. Every request is checked against the allow-list and the user name and
//! password (Basic) when they are on, and every read has a deadline.

use std::cell::Cell;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::access::{Access, Failures, Verdict};
use super::bus::{Bus, RATE};
use super::rtp::{PAYLOAD_TYPE, Packetizer};
use crate::api::ws::{self, Until};

pub const DEFAULT_PORT: u16 = 8554;
pub const DEFAULT_PATH: &str = "mix";
/// What the client is told: it must show a sign of life within this many seconds.
pub const SESSION_TIMEOUT: u64 = 60;
const GRACE: Duration = Duration::from_secs(5);
const HEAD_TIMEOUT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(500);
const WRITE_TIMEOUT: Duration = Duration::from_secs(1);
const RTCP_EVERY: Duration = Duration::from_secs(5);
const IDLE_GRACE: Duration = Duration::from_secs(20);
const QUIET_WITHOUT_SESSION: Duration = Duration::from_secs(15);
const MAX_BODY: usize = 4096;
/// Refusals with 401 after which a connection is closed.
const MAX_REFUSALS: u32 = 3;
/// Packets a client reading in the connection may be behind before it is let go.
const QUEUE: usize = 256;
const SPARE: usize = 4;
const NTP_OFFSET: u64 = 2_208_988_800;
const NAME: &str = "OpenStentor";
const METHODS: &str = "OPTIONS, DESCRIBE, SETUP, PLAY, TEARDOWN, GET_PARAMETER";
const REALM: &str = "WWW-Authenticate: Basic realm=\"OpenStentor\", charset=\"UTF-8\"";

/// What is served and to whom; it can change while the server runs.
#[derive(Clone, Debug)]
pub struct Config {
    pub path: String,
    pub name: String,
    pub access: Access,
    /// Most clients at once.
    pub max: usize,
    /// Names of the channels, in order, for people reading the description.
    pub channel_names: Vec<String>,
}

/// A request of a client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub uri: String,
    headers: Vec<(String, String)>,
}

impl Request {
    /// Reads a request head. The error is the status to answer.
    pub fn parse(head: &str) -> Result<Request, u16> {
        let mut lines = head.split("\r\n");
        let mut parts = lines.next().unwrap_or("").split_whitespace();
        let (Some(method), Some(uri), Some(version), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(400);
        };
        if !version.starts_with("RTSP/") {
            return Err(400);
        }
        if version != "RTSP/1.0" {
            return Err(505);
        }
        let mut headers = Vec::new();
        for line in lines.take_while(|l| !l.is_empty()) {
            let (name, value) = line.split_once(':').ok_or(400u16)?;
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
        Ok(Request { method: method.to_ascii_uppercase(), uri: uri.into(), headers })
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// The sequence number to echo: digits only.
    pub fn cseq(&self) -> Option<&str> {
        self.header("cseq")
            .filter(|c| !c.is_empty() && c.len() <= 10 && c.bytes().all(|b| b.is_ascii_digit()))
    }

    fn content_length(&self) -> usize {
        self.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    /// The session the client names, without its parameters.
    fn session(&self) -> Option<&str> {
        self.header("session").and_then(|s| s.split(';').next()).map(str::trim).filter(|s| !s.is_empty())
    }
}

/// The path of an address (`rtsp://host:8554/mix/track1` gives `mix/track1`), `None` when it is
/// not an address of ours to read.
pub fn uri_path(uri: &str) -> Option<String> {
    let rest = match uri.strip_prefix("rtsp://") {
        Some(after) => after.find('/').map_or("", |i| &after[i..]),
        None if uri.starts_with('/') => uri,
        None => return None,
    };
    let path = rest.split(['?', '#']).next().unwrap_or("");
    Some(path.trim_matches('/').to_string())
}

/// Whether `asked` is the stream `path` or one of its tracks.
pub fn is_stream(asked: &str, path: &str) -> bool {
    asked == path || asked.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'))
}

fn authority(uri: &str) -> Option<&str> {
    uri.strip_prefix("rtsp://")?.split('/').next().filter(|a| !a.is_empty())
}

/// How a client wants its sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    /// RTP and RTCP to these ports of the client.
    Udp { rtp: u16, rtcp: u16 },
    /// RTP and RTCP in the RTSP connection, on these channels.
    Interleaved { rtp: u8, rtcp: u8 },
}

fn pair(text: &str) -> Option<(u16, u16)> {
    match text.split_once('-') {
        Some((a, b)) => Some((a.trim().parse().ok()?, b.trim().parse().ok()?)),
        None => {
            let a: u16 = text.trim().parse().ok()?;
            Some((a, a.checked_add(1)?))
        }
    }
}

fn channels(text: &str) -> Option<(u8, u8)> {
    let (a, b) = pair(text)?;
    Some((u8::try_from(a).ok()?, u8::try_from(b).ok()?))
}

/// The first transport of a `Transport` header that can be served: unicast RTP over UDP with
/// client ports, or over the connection.
pub fn parse_transport(value: &str) -> Option<Transport> {
    value.split(',').find_map(|candidate| {
        let mut parts = candidate.split(';').map(str::trim);
        let tcp = match parts.next()?.strip_prefix("RTP/AVP")? {
            "" | "/UDP" => false,
            "/TCP" => true,
            _ => return None,
        };
        let params: Vec<&str> = parts.collect();
        if params.iter().any(|p| p.eq_ignore_ascii_case("multicast")) {
            return None;
        }
        let find = |key: &str| params.iter().find_map(|p| p.strip_prefix(key));
        let interleaved = find("interleaved=").and_then(channels);
        let client = find("client_port=").and_then(pair);
        match (tcp, interleaved, client) {
            (true, pair, _) => {
                let (rtp, rtcp) = pair.unwrap_or((0, 1));
                Some(Transport::Interleaved { rtp, rtcp })
            }
            (false, _, Some((rtp, rtcp))) if rtp >= 1024 && rtcp >= 1024 => {
                Some(Transport::Udp { rtp, rtcp })
            }
            (false, Some((rtp, rtcp)), None) => Some(Transport::Interleaved { rtp, rtcp }),
            _ => None,
        }
    })
}

/// The `Transport` header of the answer.
pub fn transport_reply(transport: Transport, server: (u16, u16), ssrc: u32) -> String {
    match transport {
        Transport::Udp { rtp, rtcp } => format!(
            "RTP/AVP;unicast;client_port={rtp}-{rtcp};server_port={}-{};ssrc={ssrc:08X}",
            server.0, server.1
        ),
        Transport::Interleaved { rtp, rtcp } => {
            format!("RTP/AVP/TCP;unicast;interleaved={rtp}-{rtcp};ssrc={ssrc:08X}")
        }
    }
}

/// A packet inside the RTSP connection: `$`, the channel, the length on two bytes, the packet.
pub fn interleaved_frame(channel: u8, payload: &[u8]) -> Vec<u8> {
    let length = u16::try_from(payload.len()).unwrap_or(u16::MAX);
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&[b'$', channel]);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(&payload[..usize::from(length)]);
    frame
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Request Entity Too Large",
        454 => "Session Not Found",
        455 => "Method Not Valid in This State",
        461 => "Unsupported Transport",
        501 => "Not Implemented",
        503 => "Service Unavailable",
        505 => "RTSP Version Not Supported",
        _ => "Error",
    }
}

/// An answer: the status line, `CSeq`, the headers, and the body when there is one.
pub fn reply(status: u16, cseq: &str, headers: &[String], body: &str) -> Vec<u8> {
    let mut text = format!("RTSP/1.0 {status} {}\r\nCSeq: {cseq}\r\nServer: {NAME}\r\n", reason(status));
    for header in headers {
        text.push_str(header);
        text.push_str("\r\n");
    }
    if !body.is_empty() {
        text.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    text.push_str("\r\n");
    text.push_str(body);
    text.into_bytes()
}

/// The duration of a packet once it is cut to what fits in a datagram, in whole milliseconds.
pub fn packet_ms(channels: usize, bits: u8, ptime_ms: u32) -> u32 {
    Packetizer::with_bits(0, channels, ptime_ms, bits).ptime_ms()
}

fn plain(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// What the stream is, for the description a player reads.
pub struct Media<'a> {
    pub name: &'a str,
    pub origin: &'a str,
    pub id: u64,
    pub channels: usize,
    pub bits: u8,
    pub ptime_ms: u32,
    pub channel_names: &'a [String],
}

impl Media<'_> {
    pub fn sdp(&self) -> String {
        let mut sdp = format!(
            "v=0\r\no=- {id} {id} IN IP4 {origin}\r\ns={name}\r\n",
            id = self.id,
            origin = plain(self.origin),
            name = plain(self.name)
        );
        let names: Vec<String> = self.channel_names.iter().map(|n| plain(n)).collect();
        if !names.is_empty() {
            sdp.push_str(&format!("i={}\r\n", names.join(", ")));
        }
        sdp.push_str("c=IN IP4 0.0.0.0\r\nt=0 0\r\na=tool:OpenStentor\r\na=control:*\r\n");
        sdp.push_str(&format!(
            "m=audio 0 RTP/AVP {pt}\r\na=rtpmap:{pt} L{bits}/{rate}/{channels}\r\na=ptime:{ptime}\r\na=control:track1\r\n",
            pt = PAYLOAD_TYPE,
            bits = if self.bits == 24 { 24 } else { 16 },
            rate = RATE,
            channels = self.channels,
            ptime = self.ptime_ms
        ));
        if !names.is_empty() {
            sdp.push_str(&format!("a=x-channel-names:{}\r\n", names.join(",")));
        }
        sdp
    }
}

/// A compound RTCP packet: a sender report and the name of the source.
pub fn sender_report(ssrc: u32, unix: Duration, rtp_time: u32, packets: u32, octets: u32) -> Vec<u8> {
    let seconds = (unix.as_secs() + NTP_OFFSET) as u32;
    let fraction = ((u64::from(unix.subsec_nanos()) << 32) / 1_000_000_000) as u32;
    let mut packet = vec![0x80, 200, 0, 6];
    for word in [ssrc, seconds, fraction, rtp_time, packets, octets] {
        packet.extend_from_slice(&word.to_be_bytes());
    }
    let cname = NAME.as_bytes();
    let mut chunk = ssrc.to_be_bytes().to_vec();
    chunk.extend_from_slice(&[1, cname.len() as u8]);
    chunk.extend_from_slice(cname);
    chunk.push(0);
    while !chunk.len().is_multiple_of(4) {
        chunk.push(0);
    }
    packet.extend_from_slice(&[0x81, 202]);
    packet.extend_from_slice(&(((chunk.len() / 4) as u16).to_be_bytes()));
    packet.extend_from_slice(&chunk);
    packet
}

/// The wall clock of the sound, for the sender reports. Reading the computer's clock at each report
/// would move with the size of the captured chunks, and a player that follows the reports would
/// shift its sound by a few milliseconds every time.
struct SoundClock {
    unix: Duration,
    frames: u64,
}

impl SoundClock {
    /// How far the sound may be from the computer's clock before it is set again: a pause of the
    /// capture, not a drift.
    const FAR: f64 = 0.25;
    /// The most a report may move, in seconds.
    const STEP: f64 = 0.001;

    fn new(unix: Duration, frames: u64) -> SoundClock {
        SoundClock { unix, frames }
    }

    /// The time of the frame number `frames`, which follows the computer's clock slowly.
    fn at(&mut self, frames: u64, now: Duration) -> Duration {
        let played = frames.saturating_sub(self.frames) as f64 / f64::from(RATE);
        let sound = self.unix.as_secs_f64() + played;
        let behind = now.as_secs_f64() - sound;
        let unix = if behind.abs() > Self::FAR {
            now
        } else {
            self.unix
                + Duration::from_secs_f64(played)
                + Duration::from_secs_f64(Self::STEP + (behind * 0.1).clamp(-Self::STEP, Self::STEP))
                - Duration::from_secs_f64(Self::STEP)
        };
        *self = SoundClock { unix, frames };
        unix
    }
}

fn unix_now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

/// How a client receives.
enum Route {
    Udp {
        rtp: SocketAddr,
        rtcp: SocketAddr,
    },
    /// Packets wait in a queue that a thread of this client writes to the connection, so that a
    /// client that stops reading holds back nobody else.
    Tcp {
        queue: SyncSender<Vec<u8>>,
        closer: TcpStream,
        rtp: u8,
        rtcp: u8,
    },
}

impl Route {
    fn interleaved(writer: &Arc<Mutex<TcpStream>>, rtp: u8, rtcp: u8, capacity: usize) -> io::Result<Route> {
        let closer = writer.lock().unwrap_or_else(|e| e.into_inner()).try_clone()?;
        let cut = closer.try_clone()?;
        let (queue, frames) = mpsc::sync_channel::<Vec<u8>>(capacity);
        let out = writer.clone();
        thread::spawn(move || {
            while let Ok(frame) = frames.recv() {
                if send(&out, &frame).is_err() {
                    let _ = cut.shutdown(Shutdown::Both);
                    break;
                }
            }
        });
        Ok(Route::Tcp { queue, closer, rtp, rtcp })
    }
}

struct Client {
    id: String,
    peer: IpAddr,
    owner: u64,
    route: Route,
    playing: bool,
    seen: Instant,
}

impl Client {
    fn close(&self) {
        if let Route::Tcp { closer, .. } = &self.route {
            let _ = closer.shutdown(Shutdown::Both);
        }
    }
}

struct Running {
    generation: u64,
    width: usize,
    stop: Arc<AtomicBool>,
    wanted: Instant,
}

#[derive(Default)]
struct State {
    clients: Vec<Client>,
    running: Option<Running>,
    generation: u64,
}

/// The capture, the packets made once, and every client they go to.
pub struct Hub {
    bus: Arc<Bus>,
    bits: u8,
    ptime_ms: u32,
    ssrc: u32,
    id: u64,
    rtp_socket: UdpSocket,
    rtcp_socket: UdpSocket,
    position: AtomicU64,
    report_soon: AtomicBool,
    state: Mutex<State>,
}

fn random_bytes<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0u8; N];
    crate::platform::random(&mut bytes)?;
    Ok(bytes)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Hub {
    pub fn new(bus: Arc<Bus>, bits: u8, ptime_ms: u32) -> io::Result<Arc<Hub>> {
        let rtp_socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        let rtcp_socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        Ok(Arc::new(Hub {
            bus,
            bits: if bits == 24 { 24 } else { 16 },
            ptime_ms: ptime_ms.clamp(1, 40),
            ssrc: u32::from_be_bytes(random_bytes::<4>()?),
            id: u64::from_be_bytes(random_bytes::<8>()?) >> 1,
            rtp_socket,
            rtcp_socket,
            position: AtomicU64::new(0),
            report_soon: AtomicBool::new(false),
            state: Mutex::new(State::default()),
        }))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn ssrc(&self) -> u32 {
        self.ssrc
    }

    pub fn bits(&self) -> u8 {
        self.bits
    }

    pub fn ptime_ms(&self) -> u32 {
        self.ptime_ms
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// The local ports clients are told to expect the packets and the reports from.
    pub fn server_ports(&self) -> (u16, u16) {
        let port = |s: &UdpSocket| s.local_addr().map_or(0, |a| a.port());
        (port(&self.rtp_socket), port(&self.rtcp_socket))
    }

    /// Clients that are receiving.
    pub fn playing(&self) -> usize {
        self.state().clients.iter().filter(|c| c.playing).count()
    }

    /// Opens the capture when it is not open and says how many channels it has.
    pub fn ensure(self: &Arc<Hub>) -> Result<usize, String> {
        let mut state = self.state();
        if let Some(run) = state.running.as_mut() {
            run.wanted = Instant::now();
            return Ok(run.width);
        }
        let sub = self.bus.subscribe()?;
        let width = self.bus.width().max(1);
        state.generation += 1;
        let generation = state.generation;
        let stop = Arc::new(AtomicBool::new(false));
        state.running = Some(Running { generation, width, stop: stop.clone(), wanted: Instant::now() });
        self.position.store(0, Ordering::Relaxed);
        let hub = self.clone();
        thread::spawn(move || hub.pump(sub, width, generation, &stop));
        Ok(width)
    }

    fn pump(&self, sub: super::bus::Subscription, width: usize, generation: u64, stop: &AtomicBool) {
        let mut packetizer = Packetizer::with_bits(self.ssrc, width, self.ptime_ms, self.bits);
        let (mut packets, mut octets) = (0u32, 0u32);
        let mut reported = Instant::now();
        let mut frames = 0u64;
        let mut clock: Option<SoundClock> = None;
        while !stop.load(Ordering::Relaxed) {
            match sub.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(chunk) => {
                    for packet in packetizer.push(&chunk) {
                        self.send_all(&packet);
                        frames += packetizer.frames() as u64;
                        packets = packets.wrapping_add(1);
                        octets = octets.wrapping_add((packet.len() - 12) as u32);
                    }
                    let (sequence, time) = packetizer.next_position();
                    self.position.store((u64::from(sequence) << 32) | u64::from(time), Ordering::Relaxed);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    let mut state = self.state();
                    if state.running.as_ref().is_some_and(|r| r.generation == generation) {
                        state.running = None;
                        for client in state.clients.drain(..) {
                            client.close();
                        }
                    }
                    return;
                }
            }
            if packets > 0
                && (reported.elapsed() >= RTCP_EVERY || self.report_soon.swap(false, Ordering::Relaxed))
            {
                reported = Instant::now();
                let (_, time) = packetizer.next_position();
                let now = unix_now();
                let unix = clock.get_or_insert_with(|| SoundClock::new(now, frames)).at(frames, now);
                self.report(&sender_report(self.ssrc, unix, time, packets, octets));
            }
            let mut state = self.state();
            let limit = Duration::from_secs(SESSION_TIMEOUT) + GRACE;
            state.clients.retain(|c| {
                let keep = c.seen.elapsed() < limit;
                if !keep {
                    c.close();
                }
                keep
            });
            let idle = state.running.as_ref().is_some_and(|r| r.generation == generation)
                && !state.clients.iter().any(|c| c.playing)
                && state.running.as_ref().is_some_and(|r| r.wanted.elapsed() > IDLE_GRACE);
            if idle {
                state.running = None;
                return;
            }
        }
    }

    fn send_all(&self, packet: &[u8]) {
        let mut state = self.state();
        state.clients.retain(|client| {
            if !client.playing {
                return true;
            }
            let sent = match &client.route {
                Route::Udp { rtp, .. } => {
                    let _ = self.rtp_socket.send_to(packet, rtp);
                    true
                }
                Route::Tcp { queue, rtp, .. } => queue.try_send(interleaved_frame(*rtp, packet)).is_ok(),
            };
            if !sent {
                client.close();
            }
            sent
        });
    }

    fn report(&self, packet: &[u8]) {
        let mut state = self.state();
        state.clients.retain(|client| {
            if !client.playing {
                return true;
            }
            match &client.route {
                Route::Udp { rtcp, .. } => {
                    let _ = self.rtcp_socket.send_to(packet, rtcp);
                    true
                }
                Route::Tcp { queue, rtcp, .. } => {
                    let sent = queue.try_send(interleaved_frame(*rtcp, packet)).is_ok();
                    if !sent {
                        client.close();
                    }
                    sent
                }
            }
        });
    }

    /// Makes a session, or changes the transport of the one named. The error is the status to answer.
    fn setup(&self, ask: Setup<'_>) -> Result<String, u16> {
        let route = match ask.transport {
            Transport::Udp { rtp, rtcp } => {
                Route::Udp { rtp: SocketAddr::new(ask.peer, rtp), rtcp: SocketAddr::new(ask.peer, rtcp) }
            }
            Transport::Interleaved { rtp, rtcp } => {
                Route::interleaved(ask.writer, rtp, rtcp, QUEUE).map_err(|_| 503u16)?
            }
        };
        let mut state = self.state();
        if let Some(id) = ask.session {
            let client = state.clients.iter_mut().find(|c| c.id == id && c.peer == ask.peer).ok_or(454u16)?;
            (client.route, client.owner, client.seen) = (route, ask.owner, Instant::now());
            return Ok(id.to_string());
        }
        if state.clients.len() >= ask.max.max(1) {
            return Err(503);
        }
        let id = hex(&random_bytes::<8>().map_err(|_| 503u16)?);
        state.clients.push(Client {
            id: id.clone(),
            peer: ask.peer,
            owner: ask.owner,
            route,
            playing: false,
            seen: Instant::now(),
        });
        Ok(id)
    }

    /// Checks a session that is about to play; gives the sequence number and the timestamp to expect.
    fn prepare(&self, id: &str, peer: IpAddr) -> Result<(u16, u32), u16> {
        let mut state = self.state();
        let client = state.clients.iter_mut().find(|c| c.id == id && c.peer == peer).ok_or(454u16)?;
        client.seen = Instant::now();
        let position = self.position.load(Ordering::Relaxed);
        Ok(((position >> 32) as u16, position as u32))
    }

    /// Starts the sound for a session, once its answer has been sent.
    fn play(&self, id: &str, peer: IpAddr) {
        if let Some(client) = self.state().clients.iter_mut().find(|c| c.id == id && c.peer == peer) {
            client.playing = true;
            self.report_soon.store(true, Ordering::Relaxed);
        }
    }

    fn touch(&self, id: &str, peer: IpAddr) -> bool {
        let mut state = self.state();
        state
            .clients
            .iter_mut()
            .find(|c| c.id == id && c.peer == peer)
            .map(|c| c.seen = Instant::now())
            .is_some()
    }

    fn touch_owner(&self, owner: u64) {
        for client in self.state().clients.iter_mut().filter(|c| c.owner == owner) {
            client.seen = Instant::now();
        }
    }

    fn owns(&self, owner: u64) -> bool {
        self.state().clients.iter().any(|c| c.owner == owner)
    }

    fn teardown(&self, id: &str, peer: IpAddr) -> bool {
        let mut state = self.state();
        let before = state.clients.len();
        state.clients.retain(|c| !(c.id == id && c.peer == peer));
        state.clients.len() != before
    }

    fn drop_connection(&self, owner: u64) {
        self.state().clients.retain(|c| !(c.owner == owner && matches!(c.route, Route::Tcp { .. })));
    }

    /// Ends every session and the capture.
    pub fn close(&self) {
        let mut state = self.state();
        if let Some(run) = state.running.take() {
            run.stop.store(true, Ordering::Relaxed);
        }
        for client in state.clients.drain(..) {
            client.close();
        }
    }
}

struct Setup<'a> {
    owner: u64,
    peer: IpAddr,
    writer: &'a Arc<Mutex<TcpStream>>,
    transport: Transport,
    session: Option<&'a str>,
    max: usize,
}

struct Shared {
    hub: Arc<Hub>,
    config: Arc<RwLock<Config>>,
    stop: Arc<AtomicBool>,
    failures: Arc<Failures>,
}

struct Connection<'a> {
    id: u64,
    peer: IpAddr,
    local: IpAddr,
    writer: Arc<Mutex<TcpStream>>,
    shared: &'a Shared,
    refused: Cell<u32>,
}

fn send(writer: &Arc<Mutex<TcpStream>>, bytes: &[u8]) -> io::Result<()> {
    writer.lock().unwrap_or_else(|e| e.into_inner()).write_all(bytes)
}

impl Connection<'_> {
    /// The answer, the session that starts playing once it has been sent, and whether the
    /// connection is closed after it.
    fn answer(&self, request: &Request, config: &Config) -> (Vec<u8>, Option<String>, bool) {
        let mut play = None;
        let mut close = false;
        let bytes = self.respond(request, config, &mut play, &mut close);
        (bytes, play, close)
    }

    fn respond(
        &self,
        request: &Request,
        config: &Config,
        play: &mut Option<String>,
        close: &mut bool,
    ) -> Vec<u8> {
        let Some(cseq) = request.cseq() else { return reply(400, "0", &[], "") };
        let failures = &self.shared.failures;
        match config.access.check(self.peer, "", request.header("authorization")) {
            Verdict::Allow => {
                self.refused.set(0);
                failures.clear(self.peer);
            }
            Verdict::Forbidden => {
                failures.record(self.peer, Instant::now());
                *close = true;
                return reply(403, cseq, &[], "");
            }
            Verdict::Unauthorized => {
                if request.header("authorization").is_some() {
                    failures.record(self.peer, Instant::now());
                }
                self.refused.set(self.refused.get() + 1);
                *close = self.refused.get() >= MAX_REFUSALS;
                return reply(401, cseq, &[REALM.to_string()], "");
            }
        }
        self.shared.hub.touch_owner(self.id);
        let hub = &self.shared.hub;
        let asked = uri_path(&request.uri);
        let on_stream = asked.as_deref().is_some_and(|a| is_stream(a, &config.path));
        let session = request.session();
        let session_header = |id: &str| format!("Session: {id};timeout={SESSION_TIMEOUT}");
        let base = format!(
            "rtsp://{}/{}/",
            authority(&request.uri).map_or_else(|| self.local.to_string(), str::to_string),
            config.path
        );
        match request.method.as_str() {
            "OPTIONS" => reply(200, cseq, &[format!("Public: {METHODS}")], ""),
            "DESCRIBE" => {
                if !on_stream {
                    return reply(404, cseq, &[], "");
                }
                let Ok(width) = hub.ensure() else { return reply(503, cseq, &[], "") };
                let sdp = Media {
                    name: &config.name,
                    origin: &self.local.to_string(),
                    id: hub.id(),
                    channels: width,
                    bits: hub.bits(),
                    ptime_ms: packet_ms(width, hub.bits(), hub.ptime_ms()),
                    channel_names: &config.channel_names,
                }
                .sdp();
                let headers = [format!("Content-Base: {base}"), "Content-Type: application/sdp".to_string()];
                reply(200, cseq, &headers, &sdp)
            }
            "SETUP" => {
                if !on_stream {
                    return reply(404, cseq, &[], "");
                }
                let Some(transport) = request.header("transport").and_then(parse_transport) else {
                    return reply(461, cseq, &[], "");
                };
                if hub.ensure().is_err() {
                    return reply(503, cseq, &[], "");
                }
                let ask = Setup {
                    owner: self.id,
                    peer: self.peer,
                    writer: &self.writer,
                    transport,
                    session,
                    max: config.max,
                };
                match hub.setup(ask) {
                    Ok(id) => {
                        let headers = [
                            session_header(&id),
                            format!(
                                "Transport: {}",
                                transport_reply(transport, hub.server_ports(), hub.ssrc())
                            ),
                        ];
                        reply(200, cseq, &headers, "")
                    }
                    Err(status) => reply(status, cseq, &[], ""),
                }
            }
            "PLAY" => {
                if !on_stream {
                    return reply(404, cseq, &[], "");
                }
                let Some(id) = session else { return reply(454, cseq, &[], "") };
                if hub.ensure().is_err() {
                    return reply(503, cseq, &[], "");
                }
                match hub.prepare(id, self.peer) {
                    Ok((sequence, time)) => {
                        *play = Some(id.to_string());
                        let headers = [
                            session_header(id),
                            "Range: npt=0.000-".to_string(),
                            format!("RTP-Info: url={base}track1;seq={sequence};rtptime={time}"),
                        ];
                        reply(200, cseq, &headers, "")
                    }
                    Err(status) => reply(status, cseq, &[], ""),
                }
            }
            "TEARDOWN" => match session {
                Some(id) if hub.teardown(id, self.peer) => reply(200, cseq, &[], ""),
                _ => reply(454, cseq, &[], ""),
            },
            "GET_PARAMETER" => match session {
                Some(id) if !hub.touch(id, self.peer) => reply(454, cseq, &[], ""),
                Some(id) => reply(200, cseq, &[session_header(id)], ""),
                None => reply(200, cseq, &[], ""),
            },
            "PAUSE" | "RECORD" | "ANNOUNCE" | "REDIRECT" | "SET_PARAMETER" => {
                reply(405, cseq, &[format!("Allow: {METHODS}")], "")
            }
            _ => reply(501, cseq, &[], ""),
        }
    }
}

fn talk(reader: &mut BufReader<TcpStream>, conn: &Connection<'_>) -> io::Result<()> {
    let hub = &conn.shared.hub;
    let mut quiet = Instant::now();
    loop {
        if conn.shared.stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        reader.get_ref().set_read_timeout(Some(POLL))?;
        let first = match reader.fill_buf() {
            Ok([]) => return Ok(()),
            Ok(buffer) => buffer[0],
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                let limit = if hub.owns(conn.id) {
                    Duration::from_secs(SESSION_TIMEOUT) + GRACE
                } else {
                    QUIET_WITHOUT_SESSION
                };
                if quiet.elapsed() > limit {
                    return Ok(());
                }
                continue;
            }
            Err(e) => return Err(e),
        };
        quiet = Instant::now();
        if first == b'$' {
            let mut until = Until::new(reader, Instant::now() + HEAD_TIMEOUT);
            let mut header = [0u8; 4];
            until.read_exact(&mut header)?;
            let length = u64::from(u16::from_be_bytes([header[2], header[3]]));
            io::copy(&mut until.by_ref().take(length), &mut io::sink())?;
            let admitted =
                conn.shared.config.read().unwrap_or_else(|e| e.into_inner()).access.admits(conn.peer);
            if admitted {
                hub.touch_owner(conn.id);
            }
            continue;
        }
        let head = ws::read_head(reader, Instant::now() + HEAD_TIMEOUT)?;
        let request = match Request::parse(&head) {
            Ok(request) => request,
            Err(status) => {
                send(&conn.writer, &reply(status, "0", &[], ""))?;
                return Ok(());
            }
        };
        let length = request.content_length();
        if length > MAX_BODY {
            send(&conn.writer, &reply(413, request.cseq().unwrap_or("0"), &[], ""))?;
            return Ok(());
        }
        if length > 0 {
            let mut until = Until::new(reader, Instant::now() + HEAD_TIMEOUT);
            io::copy(&mut until.by_ref().take(length as u64), &mut io::sink())?;
        }
        let config = conn.shared.config.read().unwrap_or_else(|e| e.into_inner()).clone();
        let (bytes, play, close) = conn.answer(&request, &config);
        send(&conn.writer, &bytes)?;
        if let Some(id) = play {
            hub.play(&id, conn.peer);
        }
        if close {
            return Ok(());
        }
    }
}

fn serve(stream: TcpStream, shared: &Shared, id: u64) -> io::Result<()> {
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let peer = stream.peer_addr()?.ip();
    let local = stream.local_addr()?.ip();
    let writer = Arc::new(Mutex::new(stream.try_clone()?));
    let mut reader = BufReader::new(stream);
    let conn = Connection { id, peer, local, writer: writer.clone(), shared, refused: Cell::new(0) };
    let result = talk(&mut reader, &conn);
    shared.hub.drop_connection(id);
    let _ = writer.lock().unwrap_or_else(|e| e.into_inner()).shutdown(Shutdown::Both);
    result
}

/// The listening socket and its accept thread.
pub struct Server {
    stop: Arc<AtomicBool>,
    addr: SocketAddr,
    config: Arc<RwLock<Config>>,
    hub: Arc<Hub>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    pub fn start(
        addr: SocketAddr,
        hub: Arc<Hub>,
        config: Config,
        failures: Arc<Failures>,
    ) -> io::Result<Server> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let config = Arc::new(RwLock::new(config));
        let shared =
            Arc::new(Shared { hub: hub.clone(), config: config.clone(), stop: stop.clone(), failures });
        let connections = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let thread = thread::spawn({
            let shared = shared.clone();
            move || {
                let mut next = 0u64;
                for stream in listener.incoming() {
                    if shared.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let Ok(peer) = stream.peer_addr().map(|a| a.ip()) else { continue };
                    let (max, admitted) = {
                        let config = shared.config.read().unwrap_or_else(|e| e.into_inner());
                        (config.max, config.access.admits(peer))
                    };
                    if !admitted || !shared.failures.wait(peer, Instant::now()).is_zero() {
                        continue;
                    }
                    if connections.load(Ordering::Relaxed) >= max + SPARE {
                        continue;
                    }
                    connections.fetch_add(1, Ordering::Relaxed);
                    next += 1;
                    let (shared, connections, id) = (shared.clone(), connections.clone(), next);
                    thread::spawn(move || {
                        let _ = serve(stream, &shared, id);
                        connections.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            }
        });
        Ok(Server { stop, addr, config, hub, thread: Some(thread) })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn hub(&self) -> &Arc<Hub> {
        &self.hub
    }

    /// Changes what is served. When who may listen changes, every session ends, so that nobody keeps
    /// a stream they would no longer be given.
    pub fn set_config(&self, config: Config) {
        let changed = {
            let mut current = self.config.write().unwrap_or_else(|e| e.into_inner());
            let changed = current.access != config.access;
            *current = config;
            changed
        };
        if changed {
            self.hub.close();
        }
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.hub.close();
        let wake = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), self.addr.port());
        let _ = TcpStream::connect_timeout(&wake, Duration::from_millis(500));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lan::access::{Secrets, parse_list};
    use crate::lan::bus::{ChannelSet, tests::Fake};
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use std::sync::atomic::AtomicUsize;

    fn config() -> Config {
        Config {
            path: "mix".into(),
            name: "Studio".into(),
            access: Access::default(),
            max: 4,
            channel_names: vec!["Main L".into(), "Main R".into()],
        }
    }

    fn start(config: Config) -> Server {
        start_with(config, Arc::default())
    }

    fn start_with(config: Config, failures: Arc<Failures>) -> Server {
        let bus = Bus::new(ChannelSet::main(), Arc::new(Fake { opened: AtomicUsize::new(0) }));
        let hub = Hub::new(bus, 16, 5).expect("hub");
        Server::start(SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0), hub, config, failures).expect("server")
    }

    fn closed(c: &mut Client) -> bool {
        if c.reader.get_ref().set_read_timeout(Some(Duration::from_secs(5))).is_err() {
            return true;
        }
        let mut sink = [0u8; 4096];
        loop {
            match c.reader.read(&mut sink) {
                Ok(0) => return true,
                Ok(_) => {}
                Err(e) => return !matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut),
            }
        }
    }

    fn login_config() -> Config {
        let mut secrets = Secrets { user: "ana".into(), ..Secrets::default() };
        secrets.set_password("s3cret-pass").expect("password");
        Config {
            access: Access { login: Some(("ana".into(), secrets.password_hash)), ..Access::default() },
            ..config()
        }
    }

    fn basic(user: &str, password: &str) -> String {
        format!("Authorization: Basic {}", STANDARD.encode(format!("{user}:{password}")))
    }

    struct Client {
        reader: BufReader<TcpStream>,
        writer: TcpStream,
        cseq: u32,
        port: u16,
    }

    struct Answer {
        status: u16,
        head: String,
        body: String,
    }

    impl Answer {
        fn header(&self, name: &str) -> Option<&str> {
            self.head.lines().find_map(|l| {
                let (n, v) = l.split_once(':')?;
                n.eq_ignore_ascii_case(name).then(|| v.trim())
            })
        }
    }

    impl Client {
        fn connect(server: &Server) -> Client {
            let writer = TcpStream::connect(server.addr()).expect("connect");
            writer.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
            let reader = BufReader::new(writer.try_clone().expect("clone"));
            Client { reader, writer, cseq: 0, port: server.addr().port() }
        }

        fn ask(&mut self, method: &str, path: &str, headers: &[String]) -> Answer {
            self.cseq += 1;
            let mut text =
                format!("{method} rtsp://127.0.0.1:{}/{path} RTSP/1.0\r\nCSeq: {}\r\n", self.port, self.cseq);
            for h in headers {
                text.push_str(h);
                text.push_str("\r\n");
            }
            text.push_str("\r\n");
            self.writer.write_all(text.as_bytes()).expect("sent");
            while self.reader.fill_buf().expect("data").first() == Some(&b'$') {
                self.frame();
            }
            let mut head = String::new();
            loop {
                let mut line = String::new();
                self.reader.read_line(&mut line).expect("line");
                if line == "\r\n" {
                    break;
                }
                head.push_str(&line);
            }
            let status = head.split_whitespace().nth(1).and_then(|s| s.parse().ok()).expect("status");
            let length = head
                .lines()
                .find_map(|l| l.strip_prefix("Content-Length: "))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0usize);
            let mut body = vec![0u8; length];
            self.reader.read_exact(&mut body).expect("body");
            Answer { status, head, body: String::from_utf8(body).expect("text") }
        }

        fn frame(&mut self) -> (u8, Vec<u8>) {
            let mut header = [0u8; 4];
            self.reader.read_exact(&mut header).expect("frame header");
            assert_eq!(header[0], b'$');
            let mut payload = vec![0u8; usize::from(u16::from_be_bytes([header[2], header[3]]))];
            self.reader.read_exact(&mut payload).expect("frame");
            (header[1], payload)
        }
    }

    fn session_id(answer: &Answer) -> String {
        answer.header("session").expect("session").split(';').next().expect("id").to_string()
    }

    #[test]
    fn a_request_is_read_with_its_headers() {
        let r = Request::parse(
            "DESCRIBE rtsp://h:8554/mix RTSP/1.0\r\nCSeq: 7\r\nAccept: application/sdp\r\n\r\n",
        )
        .expect("request");
        assert_eq!((r.method.as_str(), r.uri.as_str()), ("DESCRIBE", "rtsp://h:8554/mix"));
        assert_eq!(r.cseq(), Some("7"));
        assert_eq!(r.header("accept"), Some("application/sdp"));
        assert_eq!(Request::parse("play rtsp://h/x RTSP/1.0\r\n\r\n").expect("lower").method, "PLAY");
        assert_eq!(Request::parse("GET / HTTP/1.1\r\n\r\n"), Err(400));
        assert_eq!(Request::parse("PLAY x RTSP/2.0\r\n\r\n"), Err(505));
        assert_eq!(Request::parse("PLAY x\r\n\r\n"), Err(400));
        assert_eq!(Request::parse("PLAY x RTSP/1.0\r\nbad header\r\n\r\n"), Err(400));
        let odd = Request::parse("PLAY x RTSP/1.0\r\nCSeq: 1; drop\r\n\r\n").expect("odd");
        assert_eq!(odd.cseq(), None);
        let session = Request::parse("PLAY x RTSP/1.0\r\nSession: abc;timeout=5\r\n\r\n").expect("session");
        assert_eq!(session.session(), Some("abc"));
    }

    #[test]
    fn addresses_are_cut_into_path_and_tracks() {
        assert_eq!(uri_path("rtsp://192.168.1.4:8554/mix").as_deref(), Some("mix"));
        assert_eq!(uri_path("rtsp://host/mix/track1/").as_deref(), Some("mix/track1"));
        assert_eq!(uri_path("rtsp://host").as_deref(), Some(""));
        assert_eq!(uri_path("rtsp://host/mix?x=1").as_deref(), Some("mix"));
        assert_eq!(uri_path("/mix").as_deref(), Some("mix"));
        assert_eq!(uri_path("http://host/mix"), None);
        assert!(is_stream("mix", "mix") && is_stream("mix/track1", "mix"));
        assert!(!is_stream("mixer", "mix") && !is_stream("", "mix"));
    }

    #[test]
    fn the_transport_asked_is_understood() {
        let udp = Transport::Udp { rtp: 5000, rtcp: 5001 };
        assert_eq!(parse_transport("RTP/AVP;unicast;client_port=5000-5001"), Some(udp));
        assert_eq!(parse_transport("RTP/AVP/UDP;unicast;client_port=5000"), Some(udp));
        assert_eq!(
            parse_transport("RTP/AVP/TCP;unicast;interleaved=2-3"),
            Some(Transport::Interleaved { rtp: 2, rtcp: 3 })
        );
        assert_eq!(parse_transport("RTP/AVP/TCP;unicast"), Some(Transport::Interleaved { rtp: 0, rtcp: 1 }));
        assert_eq!(
            parse_transport("RTP/AVP;multicast, RTP/AVP/TCP;unicast;interleaved=0-1"),
            Some(Transport::Interleaved { rtp: 0, rtcp: 1 })
        );
        assert_eq!(parse_transport("RTP/AVP;multicast;destination=239.1.1.1;port=5000-5001"), None);
        assert_eq!(parse_transport("RTP/SAVP;unicast;client_port=5000-5001"), None);
        assert_eq!(parse_transport("RTP/AVP;unicast;client_port=80-81"), None);
        assert_eq!(parse_transport("RTP/AVP;unicast"), None);
    }

    #[test]
    fn the_transport_answer_names_the_ports_the_channels_and_the_source() {
        let udp = transport_reply(Transport::Udp { rtp: 5000, rtcp: 5001 }, (40000, 40001), 0xAB);
        assert_eq!(udp, "RTP/AVP;unicast;client_port=5000-5001;server_port=40000-40001;ssrc=000000AB");
        let tcp = transport_reply(Transport::Interleaved { rtp: 0, rtcp: 1 }, (1, 2), 0x1234_5678);
        assert_eq!(tcp, "RTP/AVP/TCP;unicast;interleaved=0-1;ssrc=12345678");
    }

    #[test]
    fn an_answer_echoes_the_sequence_number_and_carries_its_body() {
        let text = String::from_utf8(reply(200, "9", &["Session: s".to_string()], "abc")).expect("text");
        assert_eq!(
            text,
            "RTSP/1.0 200 OK\r\nCSeq: 9\r\nServer: OpenStentor\r\nSession: s\r\nContent-Length: 3\r\n\r\nabc"
        );
        let refused = String::from_utf8(reply(401, "1", &[REALM.to_string()], "")).expect("text");
        assert!(refused.starts_with("RTSP/1.0 401 Unauthorized\r\n") && refused.contains("Basic realm="));
        assert!(!refused.contains("Content-Length"));
    }

    #[test]
    fn a_packet_in_the_connection_has_its_marker_channel_and_length() {
        assert_eq!(interleaved_frame(2, &[9, 8, 7]), [b'$', 2, 0, 3, 9, 8, 7]);
        assert_eq!(interleaved_frame(0, &[]), [b'$', 0, 0, 0]);
    }

    #[test]
    fn the_description_says_how_to_receive() {
        let names = vec!["Main L".to_string(), "Main R".to_string()];
        let media = Media {
            name: "Studio",
            origin: "192.168.1.20",
            id: 7,
            channels: 2,
            bits: 16,
            ptime_ms: 20,
            channel_names: &names,
        };
        let sdp = media.sdp();
        assert!(sdp.starts_with("v=0\r\no=- 7 7 IN IP4 192.168.1.20\r\ns=Studio\r\ni=Main L, Main R\r\n"));
        assert!(sdp.contains("c=IN IP4 0.0.0.0\r\n"));
        assert!(sdp.contains(
            "m=audio 0 RTP/AVP 96\r\na=rtpmap:96 L16/48000/2\r\na=ptime:20\r\na=control:track1\r\n"
        ));
        assert!(sdp.contains("a=control:*\r\n"));
        assert!(sdp.contains("a=x-channel-names:Main L,Main R\r\n"));
        let wide = Media { bits: 24, channels: 10, channel_names: &[], ..media };
        let sdp = wide.sdp();
        assert!(sdp.contains("a=rtpmap:96 L24/48000/10\r\n"));
        assert!(!sdp.contains("i=") && !sdp.contains("x-channel-names"));
        let odd = Media { name: "A\r\nb", ..wide };
        assert!(odd.sdp().contains("s=Ab\r\n"));
    }

    #[test]
    fn the_packet_time_told_is_the_one_that_fits() {
        assert_eq!(packet_ms(2, 16, 5), 5);
        assert_eq!(packet_ms(2, 16, 20), 7);
        assert_eq!(packet_ms(2, 24, 20), 4);
        assert_eq!(packet_ms(64, 16, 20), 1);
    }

    #[test]
    fn the_reports_keep_the_pace_of_the_sound_when_the_chunks_arrive_unevenly() {
        let start = Duration::from_secs(1_000);
        let mut clock = SoundClock::new(start, 0);
        let mut last = (clock.at(0, start), 0u64);
        for n in 1..200u64 {
            let frames = n * 5 * u64::from(RATE);
            let late = Duration::from_millis([0, 21, 4, 15][(n % 4) as usize]);
            let unix = clock.at(frames, start + Duration::from_secs(n * 5) + late);
            let played = (frames - last.1) as f64 / f64::from(RATE);
            let moved = (unix.as_secs_f64() - last.0.as_secs_f64() - played).abs();
            assert!(moved <= 0.001_01, "report {n} moved the sound by {moved} s");
            last = (unix, frames);
        }
    }

    #[test]
    fn the_reports_follow_a_drifting_console_and_a_pause_of_the_capture() {
        let start = Duration::from_secs(1_000);
        let mut clock = SoundClock::new(start, 0);
        let mut now = start;
        let mut frames = 0u64;
        for _ in 0..720 {
            frames += 5 * u64::from(RATE);
            now += Duration::from_micros(5_000_500);
            let unix = clock.at(frames, now);
            assert!((now.as_secs_f64() - unix.as_secs_f64()).abs() < 0.01);
        }
        frames += 5 * u64::from(RATE);
        now += Duration::from_secs(9);
        assert_eq!(clock.at(frames, now), now);
    }

    #[test]
    fn the_sender_report_has_the_rtcp_layout() {
        let report = sender_report(0x0102_0304, Duration::new(10, 500_000_000), 480, 3, 1440);
        assert_eq!(&report[..4], &[0x80, 200, 0, 6]);
        assert_eq!(&report[4..8], &[1, 2, 3, 4]);
        assert_eq!(u32::from_be_bytes(report[8..12].try_into().expect("four")), 10 + NTP_OFFSET as u32);
        assert_eq!(u32::from_be_bytes(report[12..16].try_into().expect("four")), 1 << 31);
        assert_eq!(u32::from_be_bytes(report[16..20].try_into().expect("four")), 480);
        assert_eq!(u32::from_be_bytes(report[20..24].try_into().expect("four")), 3);
        assert_eq!(u32::from_be_bytes(report[24..28].try_into().expect("four")), 1440);
        assert_eq!(&report[28..30], &[0x81, 202]);
        assert_eq!(report.len() % 4, 0);
        let words = u16::from_be_bytes([report[30], report[31]]) as usize;
        assert_eq!(report.len(), 28 + 4 + words * 4);
        assert!(report.windows(NAME.len()).any(|w| w == NAME.as_bytes()));
    }

    #[test]
    fn a_player_over_tcp_gets_the_description_then_the_sound() {
        let server = start(config());
        let mut c = Client::connect(&server);
        let options = c.ask("OPTIONS", "mix", &[]);
        assert_eq!(options.status, 200);
        assert!(options.header("public").expect("public").contains("DESCRIBE"));
        assert_eq!(options.header("cseq"), Some("1"));
        let describe = c.ask("DESCRIBE", "mix", &["Accept: application/sdp".into()]);
        assert_eq!(describe.status, 200);
        assert_eq!(describe.header("content-type"), Some("application/sdp"));
        assert!(describe.header("content-base").expect("base").ends_with("/mix/"));
        assert!(describe.body.contains("a=rtpmap:96 L16/48000/2"));
        assert!(describe.body.contains("s=Studio"));
        let setup = c.ask("SETUP", "mix/track1", &["Transport: RTP/AVP/TCP;unicast;interleaved=0-1".into()]);
        assert_eq!(setup.status, 200);
        assert!(
            setup
                .header("transport")
                .expect("transport")
                .starts_with("RTP/AVP/TCP;unicast;interleaved=0-1;ssrc=")
        );
        let id = session_id(&setup);
        assert_eq!(setup.header("session"), Some(format!("{id};timeout=60").as_str()));
        let play = c.ask("PLAY", "mix", &[format!("Session: {id}")]);
        assert_eq!(play.status, 200);
        assert!(play.header("rtp-info").expect("info").contains("track1;seq="));
        let (channel, packet) = c.frame();
        assert_eq!(channel, 0);
        assert_eq!(&packet[..2], &[0x80, 96]);
        assert_eq!(&packet[12..16], &[0x7F, 0xFF, 0x80, 0x01]);
        assert_eq!(server.hub().playing(), 1);
        let keepalive = c.ask("GET_PARAMETER", "mix", &[format!("Session: {id}")]);
        assert_eq!(keepalive.status, 200);
        assert_eq!(keepalive.header("session"), Some(format!("{id};timeout=60").as_str()));
        server.stop();
    }

    #[test]
    fn a_player_over_udp_gets_packets_on_its_ports() {
        let server = start(config());
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("udp");
        udp.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        let port = udp.local_addr().expect("addr").port();
        let mut c = Client::connect(&server);
        let setup = c.ask(
            "SETUP",
            "mix/track1",
            &[format!("Transport: RTP/AVP;unicast;client_port={port}-{}", port + 1)],
        );
        assert_eq!(setup.status, 200);
        let transport = setup.header("transport").expect("transport").to_string();
        assert!(
            transport.contains(&format!("client_port={port}-{}", port + 1))
                && transport.contains("server_port=")
        );
        let id = session_id(&setup);
        assert_eq!(c.ask("PLAY", "mix", &[format!("Session: {id}")]).status, 200);
        let mut buffer = [0u8; 2000];
        let (n, from) = udp.recv_from(&mut buffer).expect("packet");
        assert_eq!(n, 12 + 240 * 2 * 2);
        assert_eq!(&buffer[..2], &[0x80, 96]);
        assert_eq!(from.port(), server.hub().server_ports().0);
        assert_eq!(c.ask("TEARDOWN", "mix", &[format!("Session: {id}")]).status, 200);
        assert_eq!(server.hub().playing(), 0);
        assert_eq!(c.ask("PLAY", "mix", &[format!("Session: {id}")]).status, 454);
        server.stop();
    }

    #[test]
    fn mistakes_get_their_status() {
        let server = start(Config { max: 1, ..config() });
        let mut c = Client::connect(&server);
        assert_eq!(c.ask("DESCRIBE", "other", &[]).status, 404);
        assert_eq!(c.ask("SETUP", "mix", &["Transport: RTP/AVP;multicast".into()]).status, 461);
        assert_eq!(c.ask("PLAY", "mix", &[]).status, 454);
        assert_eq!(c.ask("PLAY", "mix", &["Session: nothing".into()]).status, 454);
        assert_eq!(c.ask("PAUSE", "mix", &["Session: nothing".into()]).status, 405);
        assert_eq!(c.ask("FROBNICATE", "mix", &[]).status, 501);
        let tcp = "Transport: RTP/AVP/TCP;unicast;interleaved=0-1".to_string();
        assert_eq!(c.ask("SETUP", "mix", std::slice::from_ref(&tcp)).status, 200);
        let mut other = Client::connect(&server);
        assert_eq!(other.ask("SETUP", "mix", &[tcp]).status, 503);
        server.stop();
    }

    #[test]
    fn protection_is_checked_on_every_request() {
        let mut secrets = Secrets { user: "ana".into(), ..Secrets::default() };
        secrets.set_password("s3cret-pass").expect("password");
        let login =
            Access { login: Some(("ana".into(), secrets.password_hash.clone())), ..Access::default() };
        let server = start(Config { access: login, ..config() });
        let mut c = Client::connect(&server);
        let refused = c.ask("OPTIONS", "mix", &[]);
        assert_eq!(refused.status, 401);
        assert!(refused.header("www-authenticate").expect("realm").starts_with("Basic"));
        let wrong = format!("Authorization: Basic {}", STANDARD.encode("ana:nope"));
        assert_eq!(c.ask("DESCRIBE", "mix", &[wrong]).status, 401);
        let right = format!("Authorization: Basic {}", STANDARD.encode("ana:s3cret-pass"));
        assert_eq!(c.ask("DESCRIBE", "mix", std::slice::from_ref(&right)).status, 200);
        assert_eq!(c.ask("SETUP", "mix", &["Transport: RTP/AVP/TCP;unicast".into()]).status, 401);
        assert_eq!(c.ask("OPTIONS", "mix", &[right]).status, 200);
        server.stop();

        let outside = Access { allow: parse_list("192.168.50.0/24").expect("list"), ..Access::default() };
        let server = start(Config { access: outside, ..config() });
        let mut c = Client::connect(&server);
        c.writer.write_all(b"OPTIONS rtsp://x/mix RTSP/1.0\r\nCSeq: 1\r\n\r\n").expect("sent");
        assert!(closed(&mut c), "a peer outside the list is not answered");
        assert_eq!(server.hub().playing(), 0);
        server.stop();
    }

    #[test]
    fn a_connection_is_closed_after_a_forbidden_and_after_three_refusals() {
        let server = start(config());
        let mut c = Client::connect(&server);
        assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 200);
        let outside = Access { allow: parse_list("192.168.50.0/24").expect("list"), ..Access::default() };
        server.set_config(Config { access: outside, ..config() });
        assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 403);
        assert!(closed(&mut c));
        server.stop();

        let server = start(login_config());
        let mut c = Client::connect(&server);
        let wrong = basic("ana", "nope");
        assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 401);
        assert_eq!(c.ask("OPTIONS", "mix", std::slice::from_ref(&wrong)).status, 401);
        c.reader.get_ref().set_read_timeout(Some(Duration::from_millis(300))).expect("timeout");
        assert!(!matches!(c.reader.fill_buf(), Ok([])), "two refusals do not close");
        c.reader.get_ref().set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        assert_eq!(c.ask("OPTIONS", "mix", &[wrong]).status, 401);
        assert!(closed(&mut c));
        server.stop();
    }

    #[test]
    fn a_good_request_starts_the_count_of_refusals_again() {
        let server = start(login_config());
        let mut c = Client::connect(&server);
        let right = basic("ana", "s3cret-pass");
        for _ in 0..3 {
            assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 401);
            assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 401);
            assert_eq!(c.ask("OPTIONS", "mix", std::slice::from_ref(&right)).status, 200);
        }
        server.stop();
    }

    #[test]
    fn an_address_that_guesses_is_counted_and_made_to_wait_at_the_door() {
        let failures = Arc::new(Failures::default());
        let server = start_with(login_config(), failures.clone());
        let me = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let mut c = Client::connect(&server);
        assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 401);
        assert_eq!(failures.record(me, Instant::now()), 1, "asking without credentials is not a failure");
        failures.clear(me);
        assert_eq!(c.ask("OPTIONS", "mix", &[basic("ana", "nope")]).status, 401);
        assert_eq!(c.ask("OPTIONS", "mix", &[basic("bob", "nope")]).status, 401);
        assert_eq!(failures.record(me, Instant::now()), 3);
        for _ in 0..3 {
            failures.record(me, Instant::now());
        }
        let mut late = Client::connect(&server);
        late.writer.write_all(b"OPTIONS rtsp://x/mix RTSP/1.0\r\nCSeq: 1\r\n\r\n").expect("sent");
        assert!(closed(&mut late), "a waiting address is not answered");
        failures.clear(me);
        let mut again = Client::connect(&server);
        assert_eq!(again.ask("OPTIONS", "mix", &[basic("ana", "s3cret-pass")]).status, 200);
        assert_eq!(failures.record(me, Instant::now()), 1, "a good request forgives");
        server.stop();
    }

    #[test]
    fn a_refused_request_does_not_keep_a_session_alive() {
        let server = start(login_config());
        let mut c = Client::connect(&server);
        let right = basic("ana", "s3cret-pass");
        let setup = c.ask(
            "SETUP",
            "mix/track1",
            &[right.clone(), "Transport: RTP/AVP/TCP;unicast;interleaved=0-1".into()],
        );
        assert_eq!(setup.status, 200);
        let old = Instant::now().checked_sub(Duration::from_secs(30)).expect("instant");
        for client in &mut server.hub().state().clients {
            client.seen = old;
        }
        assert_eq!(c.ask("GET_PARAMETER", "mix", &[]).status, 401);
        assert_eq!(server.hub().state().clients[0].seen, old);
        assert_eq!(c.ask("GET_PARAMETER", "mix", &[right]).status, 200);
        assert!(server.hub().state().clients[0].seen > old);
        server.stop();
    }

    #[test]
    fn taking_access_away_ends_the_sessions_in_progress() {
        let server = start(config());
        let mut c = Client::connect(&server);
        let setup = c.ask("SETUP", "mix", &["Transport: RTP/AVP/TCP;unicast".into()]);
        let id = session_id(&setup);
        assert_eq!(c.ask("PLAY", "mix", &[format!("Session: {id}")]).status, 200);
        let _ = c.frame();
        assert_eq!(server.hub().playing(), 1);
        server.set_config(Config { name: "Renamed".into(), ..config() });
        assert_eq!(server.hub().playing(), 1, "a change that is not about access keeps them");
        let outside = Access { allow: parse_list("192.168.50.0/24").expect("list"), ..Access::default() };
        server.set_config(Config { access: outside, ..config() });
        assert_eq!(server.hub().playing(), 0);
        assert!(closed(&mut c));
        server.stop();
    }

    #[test]
    fn a_client_that_stops_reading_is_let_go_without_holding_back_the_others() {
        let server = start(config());
        let hub = server.hub().clone();
        let (peer, _held) = {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("listener");
            let client = TcpStream::connect(listener.local_addr().expect("addr")).expect("connect");
            let (accepted, _) = listener.accept().expect("accepted");
            (accepted, client)
        };
        let (queue, _unread) = mpsc::sync_channel::<Vec<u8>>(2);
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("udp");
        udp.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        let address = IpAddr::V4(Ipv4Addr::LOCALHOST);
        {
            let mut state = hub.state();
            for (id, route) in [
                ("slow", Route::Tcp { queue, closer: peer.try_clone().expect("clone"), rtp: 0, rtcp: 1 }),
                (
                    "fast",
                    Route::Udp {
                        rtp: udp.local_addr().expect("addr"),
                        rtcp: udp.local_addr().expect("addr"),
                    },
                ),
            ] {
                state.clients.push(super::Client {
                    id: id.into(),
                    peer: address,
                    owner: 1,
                    route,
                    playing: true,
                    seen: Instant::now(),
                });
            }
        }
        let started = Instant::now();
        for _ in 0..4 {
            hub.send_all(&[0x80, 96, 0, 0]);
        }
        assert!(started.elapsed() < Duration::from_millis(500));
        let left: Vec<String> = hub.state().clients.iter().map(|c| c.id.clone()).collect();
        assert_eq!(left, ["fast"]);
        let mut buffer = [0u8; 16];
        assert_eq!(udp.recv_from(&mut buffer).expect("packet").0, 4);
        server.stop();
    }

    #[test]
    fn a_session_belongs_to_the_address_that_made_it() {
        let server = start(config());
        let mut c = Client::connect(&server);
        let setup = c.ask("SETUP", "mix", &["Transport: RTP/AVP/TCP;unicast".into()]);
        let id = session_id(&setup);
        let hub = server.hub();
        assert!(hub.touch(&id, IpAddr::V4(Ipv4Addr::LOCALHOST)));
        assert!(!hub.touch(&id, IpAddr::V4(Ipv4Addr::new(10, 0, 0, 9))));
        assert_eq!(hub.prepare(&id, IpAddr::V4(Ipv4Addr::new(10, 0, 0, 9))), Err(454));
        server.stop();
    }

    #[test]
    fn a_closed_connection_ends_its_interleaved_session() {
        let server = start(config());
        let mut c = Client::connect(&server);
        let setup = c.ask("SETUP", "mix", &["Transport: RTP/AVP/TCP;unicast".into()]);
        let id = session_id(&setup);
        assert_eq!(c.ask("PLAY", "mix", &[format!("Session: {id}")]).status, 200);
        drop(c);
        let until = Instant::now() + Duration::from_secs(5);
        while server.hub().playing() > 0 && Instant::now() < until {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(server.hub().playing(), 0);
        server.stop();
    }

    #[test]
    fn stopping_closes_the_clients_and_the_port() {
        let server = start(config());
        let addr = server.addr();
        let mut c = Client::connect(&server);
        assert_eq!(c.ask("OPTIONS", "mix", &[]).status, 200);
        server.stop();
        let mut byte = [0u8; 1];
        assert_eq!(c.reader.read(&mut byte).unwrap_or(0), 0);
        assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_err());
    }
}
