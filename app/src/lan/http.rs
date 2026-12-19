//! Listening on the local network: the mix as an HTTP audio stream that a browser, VLC, OBS, a phone
//! or a television plays from an address.
//!
//! One encode serves every listener. The listener of the remote page ([`crate::api::remote`]) is the
//! model: the same request reader with its deadline, the same check of the `Host` header, a limit
//! on connections. Only the stream, its playlists and a small page are served.

use std::io::{self, BufReader, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_i18n::tr;

use super::access::{Access, Failures, Verdict};
use super::bus::Bus;
use super::ffmpeg::{Codec, Format, Pipeline};
use super::rtp::Published;
use crate::api::remote::{Request, host_is_local};
use crate::api::ws;

const TIMEOUT: Duration = Duration::from_secs(5);
const QUEUE: usize = 256;
const STALL: Duration = Duration::from_secs(10);
/// Connections beyond the listeners that are let in, for pages and playlists.
const SPARE: usize = 16;

/// The pieces of the stream that every listener gets.
pub type Piece = Arc<Vec<u8>>;

/// Why a listener was not let in.
#[derive(Debug, PartialEq, Eq)]
pub enum JoinError {
    Full,
    Failed(String),
}

/// Makes the encode that feeds a [`Hub`].
pub trait Engine: Send + Sync {
    fn codec(&self) -> Codec;
    /// What every listener receives before the first piece; asked once the encode runs.
    fn preamble(&self) -> Vec<u8>;
    /// Starts encoding into `hub`. Dropping the guard stops it.
    fn start(&self, hub: &Arc<Hub>) -> Result<Box<dyn Send>, String>;
}

struct Members {
    listeners: Vec<(u64, SyncSender<Piece>)>,
    next: u64,
}

/// The listeners and the one encode that serves them. The encode runs while someone listens.
pub struct Hub {
    max: AtomicUsize,
    members: Mutex<Members>,
    engine: Mutex<Arc<dyn Engine>>,
    running: Mutex<Option<Box<dyn Send>>>,
    dead: AtomicBool,
    problem: Mutex<Option<String>>,
}

/// A listener's place at the hub; dropping it leaves.
pub struct Listener {
    pub rx: Receiver<Piece>,
    pub preamble: Vec<u8>,
    pub content_type: &'static str,
    id: u64,
    hub: Arc<Hub>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.hub.leave(self.id);
    }
}

impl Hub {
    pub fn new(engine: Arc<dyn Engine>, max: usize) -> Arc<Hub> {
        Arc::new(Hub {
            max: AtomicUsize::new(max),
            members: Mutex::new(Members { listeners: Vec::new(), next: 0 }),
            engine: Mutex::new(engine),
            running: Mutex::new(None),
            dead: AtomicBool::new(false),
            problem: Mutex::new(None),
        })
    }

    fn members(&self) -> MutexGuard<'_, Members> {
        self.members.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn running(&self) -> MutexGuard<'_, Option<Box<dyn Send>>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn engine(&self) -> Arc<dyn Engine> {
        self.engine.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn set_max(&self, max: usize) {
        self.max.store(max, Ordering::Relaxed);
    }

    pub fn max(&self) -> usize {
        self.max.load(Ordering::Relaxed)
    }

    pub fn listeners(&self) -> usize {
        self.members().listeners.len()
    }

    pub fn problem(&self) -> Option<String> {
        self.problem.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn set_problem(&self, text: Option<String>) {
        *self.problem.lock().unwrap_or_else(|e| e.into_inner()) = text;
    }

    pub fn join(self: &Arc<Hub>) -> Result<Listener, JoinError> {
        let mut running = self.running();
        if self.listeners() >= self.max() {
            return Err(JoinError::Full);
        }
        let engine = self.engine();
        if running.is_none() || self.dead.swap(false, Ordering::Relaxed) {
            *running = None;
            match engine.start(self) {
                Ok(guard) => {
                    *running = Some(guard);
                    self.set_problem(None);
                }
                Err(why) => {
                    self.set_problem(Some(why.clone()));
                    return Err(JoinError::Failed(why));
                }
            }
        }
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let mut members = self.members();
        let id = members.next;
        members.next += 1;
        members.listeners.push((id, tx));
        Ok(Listener {
            rx,
            preamble: engine.preamble(),
            content_type: engine.codec().content_type(),
            id,
            hub: self.clone(),
        })
    }

    fn leave(&self, id: u64) {
        let mut running = self.running();
        let empty = {
            let mut members = self.members();
            members.listeners.retain(|(i, _)| *i != id);
            members.listeners.is_empty()
        };
        if empty {
            *running = None;
        }
    }

    /// Gives a piece of the stream to every listener; one that cannot keep up is let go.
    pub fn broadcast(&self, bytes: &[u8]) {
        let piece: Piece = Arc::new(bytes.to_vec());
        self.members().listeners.retain(|(_, tx)| match tx.try_send(piece.clone()) {
            Ok(()) => true,
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => false,
        });
    }

    /// Ends every listener's connection, for an encode that stopped.
    pub fn close_all(&self) {
        self.dead.store(true, Ordering::Relaxed);
        self.members().listeners.clear();
    }

    /// Changes the encode. Listeners stay when the codec stays; otherwise they are let go and
    /// reconnect.
    pub fn set_engine(self: &Arc<Hub>, engine: Arc<dyn Engine>) -> Result<(), String> {
        let mut running = self.running();
        let same = self.engine().codec() == engine.codec();
        *self.engine.lock().unwrap_or_else(|e| e.into_inner()) = engine.clone();
        *running = None;
        if !same {
            self.members().listeners.clear();
        }
        if self.listeners() > 0 {
            match engine.start(self) {
                Ok(guard) => *running = Some(guard),
                Err(why) => {
                    self.members().listeners.clear();
                    self.set_problem(Some(why.clone()));
                    return Err(why);
                }
            }
        }
        Ok(())
    }
}

/// The encode of an ffmpeg fed from the bus.
pub struct FfmpegEngine {
    pub ffmpeg: PathBuf,
    pub format: Format,
    pub bus: Arc<Bus>,
}

impl Engine for FfmpegEngine {
    fn codec(&self) -> Codec {
        self.format.codec
    }

    fn preamble(&self) -> Vec<u8> {
        Vec::new()
    }

    fn start(&self, hub: &Arc<Hub>) -> Result<Box<dyn Send>, String> {
        let sub = self.bus.subscribe()?;
        let (out, over) = (hub.clone(), hub.clone());
        let pipeline = Pipeline::start(
            &self.ffmpeg,
            self.format.args(self.bus.width()),
            sub,
            Box::new(move |bytes| out.broadcast(bytes)),
            Arc::new(move || {
                over.set_problem(Some(tr!("The encoder stopped")));
                over.close_all();
            }),
        )?;
        Ok(Box::new(pipeline))
    }
}

/// The header of a WAV stream of unknown length.
pub fn wav_header(channels: u16, rate: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(44);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&u32::MAX.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * u32::from(channels) * 2).to_le_bytes());
    out.extend_from_slice(&(channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&u32::MAX.to_le_bytes());
    out
}

/// 16-bit little-endian samples.
pub fn wav_bytes(samples: &[f32], out: &mut Vec<u8>) {
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_767.0).round() as i16).to_le_bytes());
    }
}

/// Plain 16-bit samples of every channel of the bus, made here without ffmpeg.
pub struct WavEngine {
    pub bus: Arc<Bus>,
}

struct Stopper(Arc<AtomicBool>);

impl Drop for Stopper {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl Engine for WavEngine {
    fn codec(&self) -> Codec {
        Codec::Wav
    }

    fn preamble(&self) -> Vec<u8> {
        wav_header(u16::try_from(self.bus.width()).unwrap_or(2), super::bus::RATE)
    }

    fn start(&self, hub: &Arc<Hub>) -> Result<Box<dyn Send>, String> {
        let sub = self.bus.subscribe()?;
        let stop = Arc::new(AtomicBool::new(false));
        let (flag, hub) = (stop.clone(), hub.clone());
        thread::spawn(move || {
            let mut bytes = Vec::new();
            while !flag.load(Ordering::Relaxed) {
                match sub.rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(chunk) => {
                        bytes.clear();
                        wav_bytes(&chunk, &mut bytes);
                        hub.broadcast(&bytes);
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => {
                        if !flag.load(Ordering::Relaxed) {
                            hub.set_problem(Some(tr!("The console's sound stopped")));
                            hub.close_all();
                        }
                        break;
                    }
                }
            }
        });
        Ok(Box::new(Stopper(stop)))
    }
}

/// What the server shows and checks, changed while it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub name: String,
    pub description: String,
    /// The stream's path without the slash, such as `listen`.
    pub path: String,
    pub kbps: Option<u32>,
    pub access: Access,
}

/// Where the description of the RTP stream is served.
pub const SDP_PATH: &str = "/rtp.sdp";

/// What a request gets.
#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Page,
    Stream,
    M3u,
    Pls,
    Sdp,
    Refuse { status: u16, reason: &'static str, www_authenticate: bool },
}

fn refuse(status: u16, reason: &'static str) -> Route {
    Route::Refuse { status, reason, www_authenticate: false }
}

/// Characters a `Host` header may hold here: a name or an address and a port.
fn host_is_plain(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 255
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']' | b'_'))
}

/// Decides what a request from `peer` gets. The checks of who may listen come first, and say
/// nothing about what failed.
pub fn route(request: &Request, peer: IpAddr, config: &Config) -> Route {
    let host_ok = match request.header("host") {
        Some(h) => host_is_plain(h) && host_is_local(h),
        None => request.http10 && request.path == format!("/{}", config.path),
    };
    if !host_ok {
        return refuse(403, "Forbidden");
    }
    match config.access.check(peer, &request.query, request.header("authorization")) {
        Verdict::Allow => {}
        Verdict::Forbidden => return refuse(403, "Forbidden"),
        Verdict::Unauthorized => {
            return Route::Refuse { status: 401, reason: "Unauthorized", www_authenticate: true };
        }
    }
    let stream = format!("/{}", config.path);
    let known = request.path == "/"
        || request.path == stream
        || request.path == format!("{stream}.m3u")
        || request.path == format!("{stream}.pls")
        || request.path == SDP_PATH;
    if !known {
        return refuse(404, "Not Found");
    }
    if !matches!(request.method.as_str(), "GET" | "HEAD") {
        return refuse(405, "Method Not Allowed");
    }
    if request.path == "/" {
        Route::Page
    } else if request.path == SDP_PATH {
        Route::Sdp
    } else if request.path == stream {
        Route::Stream
    } else if request.path.ends_with(".m3u") {
        Route::M3u
    } else {
        Route::Pls
    }
}

fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// What follows the path of an address to carry the private key.
pub fn key_suffix(key: Option<&str>) -> String {
    key.map(|k| format!("?key={k}")).unwrap_or_default()
}

/// The address of the stream for a `host` that includes its port.
pub fn stream_url(host: &str, path: &str, key: Option<&str>) -> String {
    format!("http://{host}/{path}{}", key_suffix(key))
}

/// A playlist of one stream, in the M3U format.
pub fn m3u(name: &str, url: &str) -> String {
    format!("#EXTM3U\n#EXTINF:-1,{}\n{url}\n", clean(name))
}

/// A playlist of one stream, in the PLS format.
pub fn pls(name: &str, url: &str) -> String {
    format!("[playlist]\nNumberOfEntries=1\nFile1={url}\nTitle1={}\nLength1=-1\nVersion=2\n", clean(name))
}

/// The page that plays the stream and tells how to listen with other programs.
pub fn page(config: &Config, host: &str, key: Option<&str>) -> String {
    let url = stream_url(host, &config.path, key);
    let list = format!("http://{host}/{}.m3u{}", config.path, key_suffix(key));
    let source = format!("/{}{}", config.path, key_suffix(key));
    let name = escape(&config.name);
    let about = if config.description.is_empty() {
        String::new()
    } else {
        format!("<p>{}</p>", escape(&config.description))
    };
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{name}</title><style>body{{font:16px/1.5 system-ui,sans-serif;max-width:40rem;margin:2rem auto;padding:0 1rem}}\
audio{{width:100%;margin:1rem 0}}code{{display:block;padding:.5rem;background:#8882;border-radius:6px;overflow-wrap:anywhere}}</style></head>\
<body><h1>{name}</h1>{about}<audio controls preload=\"none\" src=\"{source}\"></audio>\
<h2>{address}</h2><code>{url}</code><h2>{playlist}</h2><code>{list}</code>\
<h2>{how}</h2><ul><li>{vlc}</li><li>{browser}</li><li>{obs}</li></ul></body></html>",
        source = escape(&source),
        address = escape(&tr!("Address of the stream")),
        url = escape(&url),
        playlist = escape(&tr!("Playlist")),
        list = escape(&list),
        how = escape(&tr!("How to listen")),
        vlc = escape(&tr!("VLC: Media, Open Network Stream, then paste the address.")),
        browser = escape(&tr!("A browser: press play above, or paste the address in a new tab.")),
        obs = escape(&tr!("OBS: add a Media Source, turn off Local File and paste the address.")),
    )
}

fn head(status: u16, reason: &str, content_type: &str, length: usize, extra: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {length}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; media-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\nConnection: close\r\n{extra}\r\n"
    )
}

fn stream_head(config: &Config, content_type: &str) -> String {
    let bitrate = config.kbps.map(|k| format!("icy-br: {k}\r\n")).unwrap_or_default();
    format!(
        "HTTP/1.0 200 OK\r\nContent-Type: {content_type}\r\nicy-name: {}\r\nicy-description: {}\r\nicy-pub: 0\r\n{bitrate}Cache-Control: no-store, no-cache\r\nPragma: no-cache\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        clean(&config.name),
        clean(&config.description)
    )
}

fn answer(
    raw: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &str,
    head_only: bool,
) -> io::Result<()> {
    let mut out = head(status, reason, content_type, body.len(), "");
    if !head_only {
        out.push_str(body);
    }
    raw.write_all(out.as_bytes())
}

struct Shared {
    hub: Arc<Hub>,
    config: Arc<RwLock<Config>>,
    failures: Arc<Failures>,
    sdp: Published,
}

fn serve(stream: TcpStream, shared: &Shared) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.set_nodelay(true)?;
    let peer = stream.peer_addr()?.ip();
    let mut reader = BufReader::new(stream.try_clone()?);
    let text = ws::read_head(&mut reader, Instant::now() + TIMEOUT)?;
    let mut raw = stream;
    let Ok(request) = Request::parse_any(&text) else {
        return answer(&mut raw, 400, "Bad Request", "text/plain; charset=utf-8", "", false);
    };
    let head_only = request.method == "HEAD";
    let config = shared.config.read().unwrap_or_else(|e| e.into_inner()).clone();
    let host = request.header("host").unwrap_or("").to_string();
    let key = config.access.key.clone();
    let url = || stream_url(&host, &config.path, key.as_deref());
    let routed = route(&request, peer, &config);
    match &routed {
        Route::Refuse { status: 403, .. } => {
            shared.failures.record(peer, Instant::now());
        }
        Route::Refuse { status: 401, .. } if request.header("authorization").is_some() => {
            shared.failures.record(peer, Instant::now());
        }
        Route::Refuse { .. } => {}
        _ => shared.failures.clear(peer),
    }
    match routed {
        Route::Refuse { status, reason, www_authenticate } => {
            let extra = if www_authenticate {
                "WWW-Authenticate: Basic realm=\"OpenStentor\", charset=\"UTF-8\"\r\n"
            } else {
                ""
            };
            raw.write_all(head(status, reason, "text/plain; charset=utf-8", 0, extra).as_bytes())
        }
        Route::Page => answer(
            &mut raw,
            200,
            "OK",
            "text/html; charset=utf-8",
            &page(&config, &host, key.as_deref()),
            head_only,
        ),
        Route::Sdp => {
            let sdp = shared.sdp.lock().unwrap_or_else(|e| e.into_inner()).clone();
            match sdp {
                Some(text) => answer(&mut raw, 200, "OK", "application/sdp", &text, head_only),
                None => raw.write_all(head(404, "Not Found", "text/plain; charset=utf-8", 0, "").as_bytes()),
            }
        }
        Route::M3u => answer(&mut raw, 200, "OK", "audio/x-mpegurl", &m3u(&config.name, &url()), head_only),
        Route::Pls => answer(&mut raw, 200, "OK", "audio/x-scpls", &pls(&config.name, &url()), head_only),
        Route::Stream if head_only => {
            raw.write_all(stream_head(&config, shared.hub.engine().codec().content_type()).as_bytes())
        }
        Route::Stream => match shared.hub.join() {
            Err(_) => answer(&mut raw, 503, "Service Unavailable", "text/plain; charset=utf-8", "", false),
            Ok(listener) => {
                raw.write_all(stream_head(&config, listener.content_type).as_bytes())?;
                raw.write_all(&listener.preamble)?;
                while let Ok(piece) = listener.rx.recv_timeout(STALL) {
                    raw.write_all(&piece)?;
                }
                Ok(())
            }
        },
    }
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
        sdp: Published,
    ) -> io::Result<Server> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let config = Arc::new(RwLock::new(config));
        let shared = Arc::new(Shared { hub: hub.clone(), config: config.clone(), failures, sdp });
        let clients = Arc::new(AtomicUsize::new(0));
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                let Ok(peer) = stream.peer_addr().map(|a| a.ip()) else { continue };
                let admitted = shared.config.read().unwrap_or_else(|e| e.into_inner()).access.admits(peer);
                if !admitted || !shared.failures.wait(peer, Instant::now()).is_zero() {
                    continue;
                }
                if clients.load(Ordering::Relaxed) >= shared.hub.max() + SPARE {
                    continue;
                }
                clients.fetch_add(1, Ordering::Relaxed);
                let (shared, clients) = (shared.clone(), clients.clone());
                thread::spawn(move || {
                    let _ = serve(stream, &shared);
                    clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(Server { stop, addr, config, hub, thread: Some(thread) })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Changes what is served. When who may listen changes, the listeners connected now are let go,
    /// so that nobody keeps a stream they would no longer be given.
    pub fn set_config(&self, config: Config) {
        let changed = {
            let mut current = self.config.write().unwrap_or_else(|e| e.into_inner());
            let changed = current.access != config.access;
            *current = config;
            changed
        };
        if changed {
            self.hub.members().listeners.clear();
        }
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.hub.members().listeners.clear();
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
    use crate::lan::access::parse_list;
    use std::io::Read;

    fn config() -> Config {
        Config {
            name: "Studio <1>".into(),
            description: String::new(),
            path: "listen".into(),
            kbps: Some(128),
            access: Access::default(),
        }
    }

    fn request(method: &str, target: &str) -> Request {
        Request::parse(&format!("{method} {target} HTTP/1.1\r\nHost: 192.168.1.20:9174\r\n\r\n"))
            .expect("request")
    }

    fn peer() -> IpAddr {
        "192.168.1.9".parse().expect("address")
    }

    struct Fake {
        codec: Codec,
        starts: Arc<AtomicUsize>,
        stopped: Arc<AtomicBool>,
    }

    impl Engine for Fake {
        fn codec(&self) -> Codec {
            self.codec
        }

        fn preamble(&self) -> Vec<u8> {
            b"HEAD".to_vec()
        }

        fn start(&self, hub: &Arc<Hub>) -> Result<Box<dyn Send>, String> {
            self.starts.fetch_add(1, Ordering::Relaxed);
            self.stopped.store(false, Ordering::Relaxed);
            let stop = Arc::new(AtomicBool::new(false));
            let (flag, hub, done) = (stop.clone(), hub.clone(), self.stopped.clone());
            thread::spawn(move || {
                while !flag.load(Ordering::Relaxed) {
                    hub.broadcast(b"audio");
                    thread::sleep(Duration::from_millis(5));
                }
                done.store(true, Ordering::Relaxed);
            });
            Ok(Box::new(Stopper(stop)))
        }
    }

    fn fake(codec: Codec) -> (Arc<Fake>, Arc<AtomicUsize>, Arc<AtomicBool>) {
        let starts = Arc::new(AtomicUsize::new(0));
        let stopped = Arc::new(AtomicBool::new(false));
        (Arc::new(Fake { codec, starts: starts.clone(), stopped: stopped.clone() }), starts, stopped)
    }

    #[test]
    fn the_routes() {
        let c = config();
        assert_eq!(route(&request("GET", "/"), peer(), &c), Route::Page);
        assert_eq!(route(&request("GET", "/listen"), peer(), &c), Route::Stream);
        assert_eq!(route(&request("GET", "/listen.m3u"), peer(), &c), Route::M3u);
        assert_eq!(route(&request("GET", "/listen.pls"), peer(), &c), Route::Pls);
        assert_eq!(route(&request("GET", "/rtp.sdp"), peer(), &c), Route::Sdp);
        assert_eq!(route(&request("POST", "/rtp.sdp"), peer(), &c), refuse(405, "Method Not Allowed"));
        assert_eq!(route(&request("GET", "/other"), peer(), &c), refuse(404, "Not Found"));
        assert_eq!(route(&request("POST", "/listen"), peer(), &c), refuse(405, "Method Not Allowed"));
        let strange = Request::parse("GET / HTTP/1.1\r\nHost: studio.example.org\r\n\r\n").expect("request");
        assert_eq!(route(&strange, peer(), &c), refuse(403, "Forbidden"));
        let none = Request::parse("GET / HTTP/1.1\r\n\r\n").expect("request");
        assert_eq!(route(&none, peer(), &c), refuse(403, "Forbidden"));
        let odd = Request::parse("GET / HTTP/1.1\r\nHost: a<b>\r\n\r\n").expect("request");
        assert_eq!(route(&odd, peer(), &c), refuse(403, "Forbidden"));
    }

    #[test]
    fn an_address_outside_the_local_network_is_refused_without_a_list() {
        let c = config();
        let far: IpAddr = "8.8.8.8".parse().expect("address");
        assert_eq!(route(&request("GET", "/listen"), far, &c), refuse(403, "Forbidden"));
        assert_eq!(route(&request("GET", "/"), far, &c), refuse(403, "Forbidden"));
        let tailscale: IpAddr = "100.100.1.1".parse().expect("address");
        assert_eq!(route(&request("GET", "/listen"), tailscale, &c), Route::Stream);
        let listed =
            Config { access: Access { allow: parse_list("8.8.8.0/24").expect("list"), ..c.access }, ..c };
        assert_eq!(route(&request("GET", "/listen"), far, &listed), Route::Stream);
    }

    #[test]
    fn a_stream_may_be_asked_in_http_1_0_without_a_host_and_nothing_else_may() {
        let c = config();
        let old = |method: &str, target: &str| {
            Request::parse_any(&format!("{method} {target} HTTP/1.0\r\n\r\n")).expect("request")
        };
        assert_eq!(route(&old("GET", "/listen"), peer(), &c), Route::Stream);
        assert_eq!(route(&old("HEAD", "/listen"), peer(), &c), Route::Stream);
        assert_eq!(route(&old("GET", "/"), peer(), &c), refuse(403, "Forbidden"));
        assert_eq!(route(&old("GET", "/listen.m3u"), peer(), &c), refuse(403, "Forbidden"));
        let modern = Request::parse_any("GET /listen HTTP/1.1\r\n\r\n").expect("request");
        assert_eq!(route(&modern, peer(), &c), refuse(403, "Forbidden"));
        let rebound = Request::parse_any("GET /listen HTTP/1.0\r\nHost: evil.example.com\r\n\r\n");
        assert_eq!(route(&rebound.expect("request"), peer(), &c), refuse(403, "Forbidden"));
        assert_eq!(route(&request("HEAD", "/"), peer(), &c), Route::Page);
        assert_eq!(route(&request("PUT", "/"), peer(), &c), refuse(405, "Method Not Allowed"));
    }

    #[test]
    fn the_path_of_the_stream_can_be_changed() {
        let c = Config { path: "mix".into(), ..config() };
        assert_eq!(route(&request("GET", "/mix"), peer(), &c), Route::Stream);
        assert_eq!(route(&request("GET", "/listen"), peer(), &c), refuse(404, "Not Found"));
    }

    #[test]
    fn the_checks_say_nothing_about_what_failed() {
        let key = "0123456789abcdef0123456789abcdef";
        let c = Config { access: Access { key: Some(key.into()), ..Access::default() }, ..config() };
        assert_eq!(route(&request("GET", "/listen"), peer(), &c), refuse(403, "Forbidden"));
        assert_eq!(route(&request("GET", &format!("/listen?key={key}")), peer(), &c), Route::Stream);
        let locked = Config {
            access: Access { allow: parse_list("10.0.0.0/8").expect("list"), ..Access::default() },
            ..config()
        };
        assert_eq!(route(&request("GET", "/listen"), peer(), &locked), refuse(403, "Forbidden"));
        let login = Config {
            access: Access { login: Some(("a".into(), "b".into())), ..Access::default() },
            ..config()
        };
        assert_eq!(
            route(&request("GET", "/listen"), peer(), &login),
            Route::Refuse { status: 401, reason: "Unauthorized", www_authenticate: true }
        );
    }

    #[test]
    fn the_playlists_point_at_the_stream() {
        let url = stream_url("192.168.1.20:9174", "listen", Some("k"));
        assert_eq!(url, "http://192.168.1.20:9174/listen?key=k");
        assert_eq!(
            m3u("Show\r\nX", &url),
            "#EXTM3U\n#EXTINF:-1,ShowX\nhttp://192.168.1.20:9174/listen?key=k\n"
        );
        assert!(pls("Show", &url).contains("File1=http://192.168.1.20:9174/listen?key=k\n"));
        assert!(pls("Show", &url).starts_with("[playlist]\n"));
    }

    #[test]
    fn the_page_escapes_the_name_and_carries_the_addresses() {
        let html = page(&config(), "192.168.1.20:9174", None);
        assert!(html.contains("<audio controls"));
        assert!(html.contains("Studio &lt;1&gt;"));
        assert!(!html.contains("Studio <1>"));
        assert!(html.contains("http://192.168.1.20:9174/listen"));
        assert!(html.contains("listen.m3u"));
        assert!(!html.contains("<script"));
    }

    #[test]
    fn the_wav_stream_has_a_valid_header() {
        let h = wav_header(2, 48_000);
        assert_eq!(h.len(), 44);
        assert_eq!(&h[..4], b"RIFF");
        assert_eq!(&h[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes([h[24], h[25], h[26], h[27]]), 48_000);
        assert_eq!(u32::from_le_bytes([h[28], h[29], h[30], h[31]]), 192_000);
        let many = wav_header(20, 48_000);
        assert_eq!(u16::from_le_bytes([many[22], many[23]]), 20);
        let mut out = Vec::new();
        wav_bytes(&[1.0, -1.0, 0.0, 0.5], &mut out);
        assert_eq!(out, [0xFF, 0x7F, 0x01, 0x80, 0, 0, 0x00, 0x40]);
    }

    #[test]
    fn the_encode_runs_only_while_someone_listens_and_the_limit_holds() {
        let (engine, starts, stopped) = fake(Codec::Mp3);
        let hub = Hub::new(engine, 2);
        let a = hub.join().expect("first");
        let b = hub.join().expect("second");
        assert_eq!(starts.load(Ordering::Relaxed), 1);
        assert_eq!(hub.listeners(), 2);
        assert_eq!(hub.join().err(), Some(JoinError::Full));
        assert_eq!(a.rx.recv_timeout(Duration::from_secs(2)).expect("piece").as_slice(), b"audio");
        assert_eq!(a.content_type, "audio/mpeg");
        assert_eq!(a.preamble, b"HEAD");
        drop(a);
        drop(b);
        assert_eq!(hub.listeners(), 0);
        let deadline = Instant::now() + Duration::from_secs(2);
        while !stopped.load(Ordering::Relaxed) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(stopped.load(Ordering::Relaxed));
    }

    #[test]
    fn a_change_of_settings_keeps_the_listeners_when_the_codec_stays() {
        let (first, ..) = fake(Codec::Mp3);
        let hub = Hub::new(first, 4);
        let _listener = hub.join().expect("joined");
        let (second, starts, _) = fake(Codec::Mp3);
        hub.set_engine(second).expect("changed");
        assert_eq!(hub.listeners(), 1);
        assert_eq!(starts.load(Ordering::Relaxed), 1);
        let (third, ..) = fake(Codec::Flac);
        hub.set_engine(third).expect("changed");
        assert_eq!(hub.listeners(), 0);
    }

    #[test]
    fn the_server_answers_the_page_the_stream_and_the_limit() {
        let (engine, ..) = fake(Codec::Mp3);
        let hub = Hub::new(engine, 1);
        let addr: SocketAddr = "127.0.0.1:0".parse().expect("address");
        let server =
            Server::start(addr, hub.clone(), config(), Arc::default(), Arc::default()).expect("server");
        let port = server.addr().port();
        let ask = |path: &str| {
            let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect");
            s.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
            write!(s, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").expect("write");
            s
        };
        let mut page = ask("/");
        let mut text = String::new();
        page.read_to_string(&mut text).expect("read");
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("Content-Type: text/html"));
        let mut stream = ask("/listen");
        let mut seen = vec![0u8; 600];
        let mut got = 0;
        while !String::from_utf8_lossy(&seen[..got]).contains("HEADaudio") && got < seen.len() {
            got += stream.read(&mut seen[got..]).expect("read");
        }
        let head = String::from_utf8_lossy(&seen[..got]).into_owned();
        assert!(head.starts_with("HTTP/1.0 200 OK"), "{head}");
        assert!(head.contains("Content-Type: audio/mpeg"));
        assert!(head.contains("icy-name: Studio <1>"));
        assert!(head.contains("icy-br: 128"));
        let mut second = ask("/listen");
        let mut refused = String::new();
        second.read_to_string(&mut refused).expect("read");
        assert!(refused.starts_with("HTTP/1.1 503"), "{refused}");
        drop(stream);
        server.stop();
    }

    fn started(config: Config, failures: Arc<Failures>) -> (Server, u16) {
        let (engine, ..) = fake(Codec::Mp3);
        let addr: SocketAddr = "127.0.0.1:0".parse().expect("address");
        let server =
            Server::start(addr, Hub::new(engine, 4), config, failures, Arc::default()).expect("server");
        let port = server.addr().port();
        (server, port)
    }

    fn raw(port: u16, request: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        s.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        s.write_all(request.as_bytes()).expect("write");
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }

    #[test]
    fn the_description_is_served_as_sdp_and_refused_like_the_other_routes() {
        let sdp = "v=0\r\ns=Studio\r\n";
        let slot: Published = Arc::default();
        let (engine, ..) = fake(Codec::Mp3);
        let addr: SocketAddr = "127.0.0.1:0".parse().expect("address");
        let key = "0123456789abcdef0123456789abcdef".to_string();
        let protected = Config { access: Access { key: Some(key.clone()), ..Access::default() }, ..config() };
        let server = Server::start(addr, Hub::new(engine, 4), protected, Arc::default(), slot.clone())
            .expect("server");
        let port = server.addr().port();
        let get =
            |target: &str| raw(port, &format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
        assert!(get(&format!("/rtp.sdp?key={key}")).starts_with("HTTP/1.1 404"));
        *slot.lock().expect("slot") = Some(sdp.to_string());
        let ok = get(&format!("/rtp.sdp?key={key}"));
        assert!(ok.starts_with("HTTP/1.1 200 OK"), "{ok}");
        assert!(ok.contains("Content-Type: application/sdp"));
        assert!(ok.ends_with(sdp));
        assert!(get("/rtp.sdp").starts_with("HTTP/1.1 403"));
        server.stop();
    }

    #[test]
    fn head_answers_with_the_headers_only_and_http_1_0_gets_the_stream() {
        let (server, port) = started(config(), Arc::default());
        let page = raw(port, &format!("HEAD / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
        assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");
        let length: usize = page
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .and_then(|v| v.trim().parse().ok())
            .expect("length");
        assert!(length > 100);
        assert!(page.ends_with("\r\n\r\n"), "no body after a HEAD");
        let stream = raw(port, "HEAD /listen HTTP/1.0\r\n\r\n");
        assert!(stream.starts_with("HTTP/1.0 200 OK") && stream.contains("Content-Type: audio/mpeg"));
        assert!(!stream.contains("audio\r\n") && stream.ends_with("\r\n\r\n"));
        let mut old = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        old.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        old.write_all(b"GET /listen HTTP/1.0\r\n\r\n").expect("write");
        let mut seen = vec![0u8; 600];
        let mut got = 0;
        while !String::from_utf8_lossy(&seen[..got]).contains("HEADaudio") && got < seen.len() {
            got += old.read(&mut seen[got..]).expect("read");
        }
        assert!(String::from_utf8_lossy(&seen[..got]).starts_with("HTTP/1.0 200 OK"));
        drop(old);
        let refused = raw(port, "GET / HTTP/1.0\r\n\r\n");
        assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
        server.stop();
    }

    #[test]
    fn listeners_are_let_go_when_who_may_listen_changes_and_kept_otherwise() {
        let (server, port) = started(config(), Arc::default());
        let listener = server.hub.join().expect("joined");
        server.set_config(Config { name: "Other".into(), ..config() });
        assert_eq!(server.hub.listeners(), 1);
        let locked = Config {
            access: Access { key: Some("0123456789abcdef0123456789abcdef".into()), ..Access::default() },
            ..config()
        };
        server.set_config(locked.clone());
        assert_eq!(server.hub.listeners(), 0);
        let end = loop {
            match listener.rx.recv_timeout(Duration::from_secs(2)) {
                Ok(_) => {}
                Err(e) => break e,
            }
        };
        assert_eq!(end, RecvTimeoutError::Disconnected);
        drop(listener);
        let refused = raw(port, &format!("GET /listen HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
        assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
        let key = locked.access.key.clone().unwrap_or_default();
        let allowed =
            raw(port, &format!("HEAD /listen?key={key} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
        assert!(allowed.starts_with("HTTP/1.0 200 OK"), "{allowed}");
        server.stop();
    }

    #[test]
    fn an_address_that_failed_too_often_is_not_answered_until_it_has_waited() {
        let failures = Arc::new(Failures::default());
        let (server, port) = started(config(), failures.clone());
        let me: IpAddr = "127.0.0.1".parse().expect("address");
        let request = format!("HEAD / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
        assert!(raw(port, &request).starts_with("HTTP/1.1 200"));
        for _ in 0..crate::lan::access::FREE_TRIES + 3 {
            failures.record(me, Instant::now());
        }
        assert_eq!(raw(port, &request), "");
        failures.clear(me);
        assert!(raw(port, &request).starts_with("HTTP/1.1 200"));
        server.stop();
    }

    #[test]
    fn wrong_credentials_are_counted_against_the_address_and_a_good_try_forgives() {
        let failures = Arc::new(Failures::default());
        let login = Config {
            access: Access {
                login: Some(("ana".into(), crate::lan::access::hash_password("s3cret-pass").expect("hash"))),
                ..Access::default()
            },
            ..config()
        };
        let (server, port) = started(login, failures.clone());
        let me: IpAddr = "127.0.0.1".parse().expect("address");
        let ask =
            |auth: &str| raw(port, &format!("HEAD /listen HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{auth}\r\n"));
        assert!(ask("").starts_with("HTTP/1.1 401"));
        assert_eq!(failures.record(me, Instant::now()), 1, "no credentials is not a failed try");
        failures.clear(me);
        let bad = format!("Authorization: Basic {}\r\n", base64_of("ana:wrong"));
        assert!(ask(&bad).starts_with("HTTP/1.1 401"));
        assert!(ask(&bad).starts_with("HTTP/1.1 401"));
        assert_eq!(failures.record(me, Instant::now()), 3);
        let good = format!("Authorization: Basic {}\r\n", base64_of("ana:s3cret-pass"));
        assert!(ask(&good).starts_with("HTTP/1.0 200"));
        assert_eq!(failures.record(me, Instant::now()), 1, "a good try forgives the failures");
        server.stop();
    }

    fn base64_of(text: &str) -> String {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.encode(text)
    }
}
