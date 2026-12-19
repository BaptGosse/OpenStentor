//! The remote page: a small web page served by the application for a phone or a tablet, and the
//! pairing that lets it in.
//!
//! It has its own listener, on the local network, because the WebSocket bridge listens on this
//! computer only by default and that default stays. The page is one self-contained document; it
//! trades a six-digit code, shown in the settings, for a token that only reaches [`ALLOWED`]
//! methods, over a WebSocket on the same port. Everything it asks goes through the same code as
//! the other bridges ([`super::exec`]), with network access.

use std::fs;
use std::io::{self, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use openstentor_i18n::tr;
use serde_json::{Value as Json, json};

use super::dispatch::{Api, Outbox};
use super::error::{ApiError, ErrorCode};
use super::token;
use super::types::{SubscribeParams, Topic};
use super::ws::{self, Rejection, Scope};
use crate::{paths, platform};

/// Where the paired devices are kept, as hashes.
pub const DEVICES_FILE: &str = "remote-devices";
pub const DEFAULT_PORT: u16 = 9173;
/// How long a pairing code works.
pub const CODE_LIFETIME: Duration = Duration::from_secs(10 * 60);
/// Wrong codes after which the code is dead.
pub const MAX_WRONG: u32 = 5;
/// Devices kept; pairing another one forgets the oldest.
pub const MAX_DEVICES: usize = 16;
const MAX_CLIENTS: usize = 16;
const MAX_BODY: usize = 256;
const TIMEOUT: Duration = Duration::from_secs(5);

/// The only methods a paired device may call.
pub const ALLOWED: &[&str] = &[
    "state.get",
    "consoles.list",
    "channels.list",
    "pads.list",
    "recorder.get",
    "channel.mute",
    "channel.listen",
    "channel.level",
    "pad.press",
    "pad.hold",
    "bank.select",
    "bank.step",
    "recorder.start",
    "recorder.stop",
    "recorder.marker",
    "streaming.state",
    "streaming.start",
    "streaming.stop",
    "compositions.list",
    "composition.run",
    "composition.stop",
    "composition.answer",
    "events.subscribe",
    "events.unsubscribe",
];

/// The topics of events a paired device may ask for: those of the console, the radio stream and the
/// compositions. What
/// OBS, the sharing on the network and the software mixes tell is for the other interfaces.
pub const TOPICS: &[Topic] = &[
    Topic::Connection,
    Topic::Channel,
    Topic::Pad,
    Topic::Bank,
    Topic::Recorder,
    Topic::Meters,
    Topic::Streaming,
    Topic::Compositions,
];

const PAGE: &str = include_str!("remote_page.html");
const STRINGS_MARK: &str = "/*STRINGS*/{}";

pub fn devices_path() -> PathBuf {
    paths::config_dir().join(DEVICES_FILE)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256, for the hashes of the tokens kept on disk.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(data).into()
}

fn hash_of(token: &str) -> String {
    hex(&sha256(token.as_bytes()))
}

/// Why a pairing attempt failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairError {
    /// There is no code, or it is older than [`CODE_LIFETIME`].
    Expired,
    /// [`MAX_WRONG`] wrong codes were tried; a new code is needed.
    Locked,
    /// Not the code; `left` tries remain.
    Wrong { left: u32 },
    /// The paired device could not be written down.
    Storage,
}

struct Code {
    value: String,
    born: Instant,
    wrong: u32,
}

struct Inner {
    code: Option<Code>,
    devices: Vec<String>,
    live: Vec<Outbox>,
    /// The remote is off: a page whose handshake ends now is cut at once.
    closed: bool,
}

/// The pairing code and the devices that traded it for a token. Tokens are never kept, only their
/// SHA-256.
pub struct Pairing {
    inner: Mutex<Inner>,
    path: PathBuf,
}

fn random_code() -> io::Result<String> {
    let mut bytes = [0u8; 8];
    platform::random(&mut bytes)?;
    Ok(format!("{:06}", u64::from_le_bytes(bytes) % 1_000_000))
}

fn random_token() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    platform::random(&mut bytes)?;
    Ok(hex(&bytes))
}

fn persist(path: &Path, hashes: &[String]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut file = platform::create_private(path)?;
    for hash in hashes {
        writeln!(file, "{hash}")?;
    }
    Ok(())
}

impl Pairing {
    /// Reads the paired devices kept in `path`, when there are any.
    pub fn load(path: PathBuf) -> Pairing {
        let devices = fs::read_to_string(&path)
            .map(|text| {
                text.lines()
                    .map(str::trim)
                    .filter(|l| l.len() == 64 && l.bytes().all(|b| b.is_ascii_hexdigit()))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        Pairing { inner: Mutex::new(Inner { code: None, devices, live: Vec::new(), closed: false }), path }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The code to show, made when there is none or when it can no longer be used.
    pub fn code(&self) -> String {
        self.code_at(Instant::now())
    }

    pub fn code_at(&self, now: Instant) -> String {
        let mut inner = self.lock();
        let usable = inner
            .code
            .as_ref()
            .is_some_and(|c| now.duration_since(c.born) < CODE_LIFETIME && c.wrong < MAX_WRONG);
        if !usable {
            let value = random_code().unwrap_or_default();
            inner.code = (!value.is_empty()).then_some(Code { value, born: now, wrong: 0 });
        }
        inner.code.as_ref().map(|c| c.value.clone()).unwrap_or_default()
    }

    /// Replaces the code, which also resets the count of wrong tries.
    pub fn new_code(&self) -> String {
        self.lock().code = None;
        self.code()
    }

    /// Forgets the code, for when the remote is turned off.
    pub fn clear_code(&self) {
        self.lock().code = None;
    }

    /// Trades a code for a token.
    pub fn pair(&self, attempt: &str) -> Result<String, PairError> {
        self.pair_at(attempt, Instant::now())
    }

    pub fn pair_at(&self, attempt: &str, now: Instant) -> Result<String, PairError> {
        let mut inner = self.lock();
        let Some(code) = inner.code.as_mut() else { return Err(PairError::Expired) };
        if now.duration_since(code.born) >= CODE_LIFETIME {
            inner.code = None;
            return Err(PairError::Expired);
        }
        if code.wrong >= MAX_WRONG {
            inner.code = None;
            return Err(PairError::Locked);
        }
        if !token::equal(attempt.trim(), &code.value) {
            code.wrong += 1;
            let left = MAX_WRONG - code.wrong;
            if left == 0 {
                inner.code = None;
            }
            return Err(PairError::Wrong { left });
        }
        let token = random_token().map_err(|_| PairError::Storage)?;
        let mut devices = inner.devices.clone();
        devices.push(hash_of(&token));
        if devices.len() > MAX_DEVICES {
            devices.remove(0);
        }
        persist(&self.path, &devices).map_err(|_| PairError::Storage)?;
        inner.devices = devices;
        inner.code = None;
        Ok(token)
    }

    /// Whether `token` was given to a paired device.
    pub fn knows(&self, token: &str) -> bool {
        if token.len() != 64 {
            return false;
        }
        let hash = hash_of(token);
        self.lock().devices.iter().fold(false, |found, d| token::equal(d, &hash) | found)
    }

    pub fn device_count(&self) -> usize {
        self.lock().devices.len()
    }

    /// Forgets every paired device and drops the pages connected now.
    pub fn forget_all(&self) -> io::Result<()> {
        let mut inner = self.lock();
        persist(&self.path, &[])?;
        inner.devices.clear();
        for outbox in inner.live.drain(..) {
            outbox.close();
        }
        Ok(())
    }

    /// Drops the pages connected now, and the ones still opening, for when the remote is turned off.
    pub fn disconnect_all(&self) {
        let mut inner = self.lock();
        inner.closed = true;
        for outbox in inner.live.drain(..) {
            outbox.close();
        }
    }
}

impl Scope for Pairing {
    fn refuse(&self, line: &str) -> Option<String> {
        refusal(line)
    }

    fn opened(&self, outbox: &Outbox) {
        let mut inner = self.lock();
        if inner.closed {
            outbox.close();
            return;
        }
        inner.live.retain(|o| !o.is_dead());
        inner.live.push(outbox.clone());
    }
}

/// The answer that refuses a request outside [`ALLOWED`]; `None` lets it through (or lets the
/// interface say why it is not a request).
pub fn refusal(line: &str) -> Option<String> {
    let Json::Object(object) = serde_json::from_str::<Json>(line).ok()? else { return None };
    let method = object.get("method")?.as_str()?;
    let id = object.get("id").cloned().unwrap_or(Json::Null);
    let refused = |what: String| {
        let error = ApiError::new(ErrorCode::NotAllowed, what);
        Some(json!({ "jsonrpc": "2.0", "id": id, "error": error.to_rpc() }).to_string())
    };
    if !ALLOWED.contains(&method) {
        return refused(format!("\"{method}\" is not available to a paired phone"));
    }
    if method == "events.subscribe" {
        let params =
            object.get("params").cloned().and_then(|p| serde_json::from_value::<SubscribeParams>(p).ok());
        if let Some(topic) = params.iter().flat_map(|p| p.topics.iter()).find(|t| !TOPICS.contains(t)) {
            return refused(format!("the topic \"{}\" is not available to a paired phone", topic.name()));
        }
    }
    None
}

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub query: String,
    /// The request says HTTP/1.0, which only [`Request::parse_any`] lets through.
    pub http10: bool,
    headers: Vec<(String, String)>,
}

impl Request {
    /// A request of HTTP/1.1, as the pages and the WebSocket need.
    pub fn parse(head: &str) -> Result<Request, Rejection> {
        Request::read(head, false)
    }

    /// A request of HTTP/1.0 or HTTP/1.1, for plain streams that old players ask for.
    pub fn parse_any(head: &str) -> Result<Request, Rejection> {
        Request::read(head, true)
    }

    fn read(head: &str, allow_10: bool) -> Result<Request, Rejection> {
        let bad = |hint: &'static str| Rejection { status: 400, reason: "Bad Request", hint };
        let mut lines = head.split("\r\n");
        let mut parts = lines.next().unwrap_or("").split(' ');
        let (Some(method), Some(target), Some(version)) = (parts.next(), parts.next(), parts.next()) else {
            return Err(bad("bad request line\n"));
        };
        let http10 = allow_10 && version == "HTTP/1.0";
        if !http10 && !version.starts_with("HTTP/1.1") {
            return Err(bad(if allow_10 {
                "HTTP/1.0 or HTTP/1.1 is required\n"
            } else {
                "HTTP/1.1 is required\n"
            }));
        }
        let mut headers = Vec::new();
        for line in lines.take_while(|l| !l.is_empty()) {
            let (name, value) = line.split_once(':').ok_or_else(|| bad("bad header\n"))?;
            headers.push((name.trim().to_lowercase(), value.trim().to_string()));
        }
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        Ok(Request { method: method.into(), path: path.into(), query: query.into(), http10, headers })
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    fn query_token(&self) -> Option<&str> {
        self.query.split('&').find_map(|pair| pair.strip_prefix("token="))
    }
}

/// Whether the page was reached by an address of the local network: an IP address, `localhost`,
/// a name without dots or ending in `.local`. A name on the internet pointed at this computer (a
/// DNS rebinding) is refused.
pub fn host_is_local(host: &str) -> bool {
    if let Some(v6) = host.strip_prefix('[') {
        return v6.split(']').next().is_some_and(|a| a.parse::<Ipv6Addr>().is_ok());
    }
    let name = match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    let lower = name.to_lowercase();
    !lower.is_empty()
        && (lower.parse::<Ipv4Addr>().is_ok() || !lower.contains('.') || lower.ends_with(".local"))
}

/// Whether a page that sends `origin` is the page of this very server, reached as `host`. A request
/// without an origin is not a web page.
pub fn same_origin(origin: Option<&str>, host: Option<&str>) -> bool {
    let Some(origin) = origin else { return true };
    let Some(host) = host.filter(|h| !h.is_empty()) else { return false };
    let lower = origin.trim().to_lowercase();
    let rest = lower.strip_prefix("http://").or_else(|| lower.strip_prefix("https://"));
    rest == Some(host.to_lowercase().as_str())
}

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Redirect,
    Page,
    Pair,
    Socket,
    Refuse(Rejection),
}

fn refuse(status: u16, reason: &'static str, hint: &'static str) -> Route {
    Route::Refuse(Rejection { status, reason, hint })
}

pub fn route(request: &Request) -> Route {
    if !request.header("host").is_some_and(host_is_local) {
        return refuse(403, "Forbidden", "open this page with the address shown in OpenStentor\n");
    }
    let get = request.method == "GET";
    match request.path.as_str() {
        "/" if get => Route::Redirect,
        "/remote" | "/remote/" if get => Route::Page,
        "/remote/ws" if get => Route::Socket,
        "/remote/pair" if request.method == "POST" => Route::Pair,
        "/" | "/remote" | "/remote/" | "/remote/ws" | "/remote/pair" => {
            refuse(405, "Method Not Allowed", "this address does not answer this method\n")
        }
        _ => refuse(404, "Not Found", "the remote page is at /remote\n"),
    }
}

/// The page, with the texts of the language of the application in it.
pub fn page(strings: &Json) -> String {
    let text = strings
        .to_string()
        .replace('<', "\\u003c")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029");
    PAGE.replacen(STRINGS_MARK, &text, 1)
}

/// The texts of the page, in the language of the application.
pub fn strings() -> Json {
    json!({
        "title": tr!("Remote control"),
        "pairTitle": tr!("Pair this device"),
        "pairHelp": tr!("Enter the 6-digit code shown in the OpenStentor settings."),
        "code": tr!("Code"),
        "pair": tr!("Pair"),
        "wrong": tr!("This is not the code. {n} tries left.", n = "{n}"),
        "locked": tr!("Too many wrong codes. Ask for a new one in OpenStentor."),
        "expired": tr!("This code is no longer valid. Ask for a new one in OpenStentor."),
        "failed": tr!("Pairing did not work. Try again."),
        "connecting": tr!("Connecting"),
        "connected": tr!("Connected"),
        "lost": tr!("Connection lost. Trying again."),
        "notConnected": tr!("No console connected"),
        "unpair": tr!("Forget this pairing"),
        "recorder": tr!("Recorder"),
        "start": tr!("Start"),
        "stop": tr!("Stop"),
        "marker": tr!("Marker"),
        "onAir": tr!("On air"),
        "compositions": tr!("Compositions"),
        "compYes": tr!("Go on"),
        "compNo": tr!("Stop here"),
        "confirmAir": tr!("Tap again to go on air"),
        "idle": tr!("Ready"),
        "recording": tr!("Recording"),
        "paused": tr!("Paused"),
        "channels": tr!("Channels"),
        "mute": tr!("Mute"),
        "listen": tr!("Listen"),
        "level": tr!("Level of {name}", name = "{name}"),
        "muteOf": tr!("Mute {name}", name = "{name}"),
        "listenOf": tr!("Listen to {name}", name = "{name}"),
        "pads": tr!("Pads"),
        "bank": tr!("Bank {n}", n = "{n}"),
        "previous": tr!("Previous bank"),
        "next": tr!("Next bank"),
        "empty": tr!("Empty"),
        "refused": tr!("The console did not accept this."),
        "mixListen": tr!("Listen to the mix"),
        "listenPort": crate::lan::listening_port(),
        "palette": crate::bridge::PAD_PALETTE.iter().map(|c| format!("#{c:06x}")).collect::<Vec<_>>(),
    })
}

fn http(status: u16, reason: &str, content_type: &str, body: &str, extra: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self' ws:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\nConnection: close\r\n{extra}\r\n{body}",
        body.len()
    )
}

/// The answer to `POST /remote/pair`: status, reason and JSON body.
pub fn pair_reply(
    pairing: &Pairing,
    content_type: Option<&str>,
    body: &[u8],
    now: Instant,
) -> (u16, &'static str, Json) {
    if !content_type.is_some_and(|t| t.to_lowercase().starts_with("application/json")) {
        return (415, "Unsupported Media Type", json!({ "error": "json" }));
    }
    let code = serde_json::from_slice::<Json>(body)
        .ok()
        .and_then(|v| v.get("code").and_then(Json::as_str).map(str::to_string));
    let Some(code) = code else {
        return (400, "Bad Request", json!({ "error": "invalid" }));
    };
    match pairing.pair_at(&code, now) {
        Ok(token) => (200, "OK", json!({ "token": token })),
        Err(PairError::Wrong { left }) => (403, "Forbidden", json!({ "error": "wrong", "left": left })),
        Err(PairError::Expired) => (410, "Gone", json!({ "error": "expired" })),
        Err(PairError::Locked) => (429, "Too Many Requests", json!({ "error": "locked" })),
        Err(PairError::Storage) => (500, "Internal Server Error", json!({ "error": "failed" })),
    }
}

/// Checks the opening request of the page's WebSocket and returns the `Sec-WebSocket-Accept` value.
pub fn upgrade(request: &Request, pairing: &Pairing) -> Result<String, Rejection> {
    let fail = |status, reason, hint| Rejection { status, reason, hint };
    let upgrading = request.header("upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
        && request.header("connection").is_some_and(|v| v.to_lowercase().contains("upgrade"));
    if !upgrading || request.header("sec-websocket-version") != Some("13") {
        return Err(fail(426, "Upgrade Required", "this is a WebSocket endpoint\n"));
    }
    if !same_origin(request.header("origin"), request.header("host")) {
        return Err(fail(403, "Forbidden", "this origin is not allowed\n"));
    }
    let presented = request
        .query_token()
        .or_else(|| request.header("authorization").and_then(|v| v.strip_prefix("Bearer ")))
        .unwrap_or("");
    if !pairing.knows(presented) {
        return Err(fail(401, "Unauthorized", "pair this device first\n"));
    }
    request
        .header("sec-websocket-key")
        .filter(|k| k.len() == 24 && STANDARD.decode(k).is_ok_and(|d| d.len() == 16))
        .map(ws::accept_key)
        .ok_or_else(|| fail(400, "Bad Request", "bad Sec-WebSocket-Key\n"))
}

fn read_body(reader: &mut BufReader<TcpStream>, request: &Request, until: Instant) -> io::Result<Vec<u8>> {
    let length: usize = request
        .header("content-length")
        .and_then(|v| v.parse().ok())
        .filter(|n| *n <= MAX_BODY)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "bad body length"))?;
    let mut body = vec![0u8; length];
    ws::Until::new(reader, until).read_exact(&mut body)?;
    Ok(body)
}

fn serve(stream: TcpStream, api: &Api, pairing: &Arc<Pairing>) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.set_nodelay(true)?;
    let until = Instant::now() + TIMEOUT;
    let mut reader = BufReader::new(stream.try_clone()?);
    let head = ws::read_head(&mut reader, until)?;
    let mut raw = stream.try_clone()?;
    let request = match Request::parse(&head) {
        Ok(request) => request,
        Err(rejection) => return raw.write_all(rejection.response().as_bytes()),
    };
    match route(&request) {
        Route::Refuse(rejection) => raw.write_all(rejection.response().as_bytes()),
        Route::Redirect => raw.write_all(
            http(302, "Found", "text/plain; charset=utf-8", "", "Location: /remote\r\n").as_bytes(),
        ),
        Route::Page => {
            raw.write_all(http(200, "OK", "text/html; charset=utf-8", &page(&strings()), "").as_bytes())
        }
        Route::Pair => {
            if !same_origin(request.header("origin"), request.header("host")) {
                let hint = "this origin is not allowed\n";
                let rejection = Rejection { status: 403, reason: "Forbidden", hint };
                return raw.write_all(rejection.response().as_bytes());
            }
            let body = read_body(&mut reader, &request, until)?;
            let (status, reason, answer) =
                pair_reply(pairing, request.header("content-type"), &body, Instant::now());
            raw.write_all(http(status, reason, "application/json", &answer.to_string(), "").as_bytes())
        }
        Route::Socket => match upgrade(&request, pairing) {
            Ok(accept) => {
                raw.write_all(ws::switching(&accept).as_bytes())?;
                ws::serve_frames(stream, reader, api, Some(&**pairing))
            }
            Err(rejection) => raw.write_all(rejection.response().as_bytes()),
        },
    }
}

/// The listening socket of the remote page and its accept thread.
pub struct RemoteServer {
    stop: Arc<AtomicBool>,
    addr: SocketAddr,
    pairing: Arc<Pairing>,
    thread: Option<JoinHandle<()>>,
}

impl RemoteServer {
    pub fn start(addr: SocketAddr, api: Arc<Api>, pairing: Arc<Pairing>) -> io::Result<RemoteServer> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        pairing.lock().closed = false;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let clients = Arc::new(AtomicUsize::new(0));
        let shared = pairing.clone();
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                if clients.load(Ordering::Relaxed) >= MAX_CLIENTS {
                    continue;
                }
                clients.fetch_add(1, Ordering::Relaxed);
                let (api, pairing, clients) = (api.clone(), shared.clone(), clients.clone());
                thread::spawn(move || {
                    let _ = serve(stream, &api, &pairing);
                    clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(RemoteServer { stop, addr, pairing, thread: Some(thread) })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.pairing.disconnect_all();
        let wake = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), self.addr.port());
        let _ = TcpStream::connect_timeout(&wake, Duration::from_millis(500));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The address a phone on the same network would type, when this computer has one: the interface
/// that leads to the outside, found without sending anything.
pub fn lan_address(port: u16) -> Option<String> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() && !ip.is_loopback() => {
            Some(format!("http://{ip}:{port}/remote"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairing() -> (tempfile::TempDir, Pairing) {
        let dir = tempfile::tempdir().expect("temp dir");
        let pairing = Pairing::load(dir.path().join(DEVICES_FILE));
        (dir, pairing)
    }

    fn request(method: &str, path: &str, extra: &str) -> Request {
        Request::parse(&format!("{method} {path} HTTP/1.1\r\nHost: 192.168.1.20:9173\r\n{extra}\r\n"))
            .expect("request")
    }

    #[test]
    fn sha256_matches_the_standard() {
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(
            hex(&sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn a_code_has_six_digits_and_works_once() {
        let (_dir, pairing) = pairing();
        let code = pairing.code();
        assert_eq!(code.len(), 6);
        assert!(code.bytes().all(|b| b.is_ascii_digit()));
        assert_eq!(pairing.code(), code);
        let token = pairing.pair(&code).expect("paired");
        assert_eq!(token.len(), 64);
        assert!(pairing.knows(&token));
        assert_eq!(pairing.pair(&code), Err(PairError::Expired));
    }

    #[test]
    fn a_code_expires_after_ten_minutes() {
        let (_dir, pairing) = pairing();
        let start = Instant::now();
        let code = pairing.code_at(start);
        let late = start + CODE_LIFETIME;
        assert_eq!(pairing.pair_at(&code, late), Err(PairError::Expired));
        let fresh = pairing.code_at(late);
        assert_eq!(fresh.len(), 6);
        assert!(pairing.pair_at(&fresh, late + CODE_LIFETIME - Duration::from_secs(1)).is_ok());
    }

    #[test]
    fn five_wrong_codes_kill_the_code() {
        let (_dir, pairing) = pairing();
        let code = pairing.code();
        let wrong = if code == "000000" { "000001" } else { "000000" };
        for left in (0..MAX_WRONG).rev() {
            assert_eq!(pairing.pair(wrong), Err(PairError::Wrong { left }));
        }
        assert_eq!(pairing.pair(&code), Err(PairError::Expired));
        assert_eq!(pairing.code().len(), 6);
    }

    #[test]
    fn tokens_are_kept_as_hashes_and_survive_a_restart() {
        let (dir, pairing) = pairing();
        let code = pairing.code();
        let token = pairing.pair(&code).expect("paired");
        let kept = fs::read_to_string(dir.path().join(DEVICES_FILE)).expect("file");
        assert!(!kept.contains(&token));
        assert!(kept.contains(&hash_of(&token)));
        let again = Pairing::load(dir.path().join(DEVICES_FILE));
        assert!(again.knows(&token));
        assert!(!again.knows(&"0".repeat(64)));
        assert!(!again.knows(""));
    }

    #[test]
    fn forgetting_the_devices_revokes_the_tokens() {
        let (dir, pairing) = pairing();
        let code = pairing.code();
        let token = pairing.pair(&code).expect("paired");
        let (outbox, _queue) = Outbox::new();
        pairing.opened(&outbox);
        assert_eq!(pairing.device_count(), 1);
        pairing.forget_all().expect("forget");
        assert!(!pairing.knows(&token));
        assert_eq!(pairing.device_count(), 0);
        assert!(outbox.is_dead());
        assert!(!Pairing::load(dir.path().join(DEVICES_FILE)).knows(&token));
    }

    #[test]
    fn a_page_that_opens_after_the_remote_is_turned_off_is_cut() {
        let (_dir, pairing) = pairing();
        pairing.disconnect_all();
        let (late, _queue) = Outbox::new();
        pairing.opened(&late);
        assert!(late.is_dead());
        pairing.lock().closed = false;
        let (again, _queue) = Outbox::new();
        pairing.opened(&again);
        assert!(!again.is_dead());
    }

    #[test]
    fn the_oldest_device_goes_when_there_are_too_many() {
        let (_dir, pairing) = pairing();
        let mut tokens = Vec::new();
        for _ in 0..=MAX_DEVICES {
            let code = pairing.new_code();
            tokens.push(pairing.pair(&code).expect("paired"));
        }
        assert!(!pairing.knows(&tokens[0]));
        assert!(pairing.knows(&tokens[MAX_DEVICES]));
        assert_eq!(pairing.device_count(), MAX_DEVICES);
    }

    #[test]
    fn a_method_outside_the_scope_is_refused() {
        let line = r#"{"jsonrpc":"2.0","id":7,"method":"param.set","params":{}}"#;
        let answer: Json = serde_json::from_str(&refusal(line).expect("refused")).expect("json");
        assert_eq!(answer["id"], 7);
        assert_eq!(answer["error"]["data"]["code"], "not_allowed");
        for method in [
            "raw.set",
            "raw.get",
            "show.save",
            "pad.save",
            "midi.note",
            "sound.play",
            "app.show",
            "recorder.pause",
            "param.get",
        ] {
            let line = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}"}}"#);
            assert!(refusal(&line).is_some(), "{method}");
        }
        for method in ALLOWED {
            let line = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}"}}"#);
            assert!(refusal(&line).is_none(), "{method}");
        }
        assert!(refusal("not json").is_none());
        assert!(refusal(r#"{"jsonrpc":"2.0","id":1}"#).is_none());
    }

    #[test]
    fn a_phone_may_subscribe_only_to_the_console_and_the_radio() {
        let subscribe = |params: &str| {
            refusal(&format!(r#"{{"jsonrpc":"2.0","id":4,"method":"events.subscribe","params":{params}}}"#))
        };
        assert_eq!(subscribe(r#"{}"#), None);
        assert_eq!(subscribe(r#"{"topics":[]}"#), None);
        assert_eq!(subscribe(r#"{"topics":["streaming"]}"#), None);
        assert_eq!(
            subscribe(r#"{"topics":["channel","pad","bank","recorder","connection","meters"]}"#),
            None
        );
        for topic in ["obs", "lan", "mixes"] {
            let answer = subscribe(&format!(r#"{{"topics":["streaming","{topic}"]}}"#)).expect(topic);
            let value: Json = serde_json::from_str(&answer).expect("json");
            assert_eq!(value["id"], 4);
            assert!(value["error"]["message"].as_str().is_some_and(|m| m.contains(topic)), "{answer}");
        }
        assert_eq!(subscribe(r#"{"topics":["nonsense"]}"#), None);
        assert_eq!(refusal(r#"{"jsonrpc":"2.0","id":1,"method":"events.subscribe"}"#), None);
        assert!(refusal(r#"{"jsonrpc":"2.0","id":1,"method":"events.unsubscribe"}"#).is_none());
        for topic in Topic::ALL {
            assert_eq!(TOPICS.contains(&topic), !matches!(topic, Topic::Obs | Topic::Lan | Topic::Mixes));
        }
    }

    #[test]
    fn a_notification_outside_the_scope_is_refused_too() {
        let line = r#"{"jsonrpc":"2.0","method":"param.set","params":{"name":"x","value":1}}"#;
        let answer: Json = serde_json::from_str(&refusal(line).expect("refused")).expect("json");
        assert_eq!(answer["id"], Json::Null);
        assert_eq!(answer["error"]["data"]["code"], "not_allowed");
        assert!(refusal(r#"{"jsonrpc":"2.0","method":"show.save"}"#).is_some());
        assert!(refusal(r#"{"jsonrpc":"2.0","method":"channel.mute","params":{}}"#).is_none());
    }

    #[test]
    fn every_allowed_method_is_a_known_command() {
        for method in ALLOWED {
            let outcome = super::super::dispatch::parse_command(method, Some(json!({})));
            let unknown = outcome.err().is_some_and(|e| e.message.contains("unknown method"));
            assert!(!unknown, "{method}");
        }
    }

    #[test]
    fn the_routes() {
        assert_eq!(route(&request("GET", "/remote", "")), Route::Page);
        assert_eq!(route(&request("GET", "/remote/", "")), Route::Page);
        assert_eq!(route(&request("GET", "/", "")), Route::Redirect);
        assert_eq!(route(&request("GET", "/remote/ws?token=x", "")), Route::Socket);
        assert_eq!(route(&request("POST", "/remote/pair", "")), Route::Pair);
        let status = |r: Route| match r {
            Route::Refuse(r) => r.status,
            _ => 0,
        };
        assert_eq!(status(route(&request("GET", "/other", ""))), 404);
        assert_eq!(status(route(&request("GET", "/api-token", ""))), 404);
        assert_eq!(status(route(&request("GET", "/remote/pair", ""))), 405);
        assert_eq!(status(route(&request("POST", "/remote", ""))), 405);
        let rebound = Request::parse("GET /remote HTTP/1.1\r\nHost: evil.example.com:9173\r\n\r\n");
        assert_eq!(status(route(&rebound.expect("request"))), 403);
        let none = Request::parse("GET /remote HTTP/1.1\r\n\r\n").expect("request");
        assert_eq!(status(route(&none)), 403);
    }

    #[test]
    fn only_a_plain_stream_may_come_in_http_1_0() {
        let old = "GET /listen HTTP/1.0\r\n\r\n";
        assert!(Request::parse(old).is_err());
        let any = Request::parse_any(old).expect("request");
        assert!(any.http10 && any.header("host").is_none());
        let new = Request::parse_any("GET / HTTP/1.1\r\nHost: a\r\n\r\n").expect("request");
        assert!(!new.http10);
        assert!(Request::parse_any("GET / HTTP/2.0\r\n\r\n").is_err());
        assert!(Request::parse_any("GET / HTTP/0.9\r\n\r\n").is_err());
    }

    #[test]
    fn hosts_and_origins() {
        for host in [
            "192.168.1.20:9173",
            "10.0.0.2",
            "localhost:9173",
            "studio:9173",
            "studio.local",
            "[fe80::1]:9173",
        ] {
            assert!(host_is_local(host), "{host}");
        }
        for host in ["example.com", "evil.example.com:9173", "", "[nope]"] {
            assert!(!host_is_local(host), "{host}");
        }
        assert!(same_origin(None, Some("192.168.1.20:9173")));
        assert!(same_origin(Some("http://192.168.1.20:9173"), Some("192.168.1.20:9173")));
        assert!(!same_origin(Some("http://192.168.1.21:9173"), Some("192.168.1.20:9173")));
        assert!(!same_origin(Some("https://evil.example"), Some("192.168.1.20:9173")));
        assert!(!same_origin(Some("null"), Some("192.168.1.20:9173")));
        assert!(!same_origin(Some("http://192.168.1.20:9173"), None));
    }

    #[test]
    fn the_socket_needs_a_paired_token_and_its_own_origin() {
        let (_dir, pairing) = pairing();
        let code = pairing.code();
        let token = pairing.pair(&code).expect("paired");
        let headers = "Upgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n";
        let own = format!("{headers}Origin: http://192.168.1.20:9173\r\n");
        let ok = request("GET", &format!("/remote/ws?token={token}"), &own);
        assert_eq!(upgrade(&ok, &pairing).as_deref(), Ok("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="));
        let status = |r: Request| upgrade(&r, &pairing).err().map(|r| r.status);
        assert_eq!(status(request("GET", "/remote/ws?token=nope", headers)), Some(401));
        assert_eq!(status(request("GET", "/remote/ws", headers)), Some(401));
        assert_eq!(status(request("GET", &format!("/remote/ws?token={token}"), "")), Some(426));
        let foreign = format!("{headers}Origin: https://evil.example\r\n");
        assert_eq!(status(request("GET", &format!("/remote/ws?token={token}"), &foreign)), Some(403));
    }

    #[test]
    fn the_pairing_request() {
        let (_dir, pairing) = pairing();
        let code = pairing.code();
        let now = Instant::now();
        let json = Some("application/json");
        assert_eq!(pair_reply(&pairing, None, b"{}", now).0, 415);
        assert_eq!(pair_reply(&pairing, Some("text/plain"), b"{}", now).0, 415);
        assert_eq!(pair_reply(&pairing, json, b"nope", now).0, 400);
        assert_eq!(pair_reply(&pairing, json, br#"{"code":"abcdef"}"#, now).0, 403);
        let (status, _, body) = pair_reply(&pairing, json, format!(r#"{{"code":"{code}"}}"#).as_bytes(), now);
        assert_eq!(status, 200);
        assert!(pairing.knows(body["token"].as_str().unwrap_or_default()));
    }

    #[test]
    fn the_page_is_self_contained_and_carries_the_texts() {
        let text = page(&json!({ "title": "A </script> title" }));
        assert!(text.contains("<!doctype html>"));
        assert!(text.contains("\\u003c/script>"));
        assert!(!text.contains(STRINGS_MARK));
        for external in ["http://", "https://", "src=\"//", "@import", "<link"] {
            assert!(!PAGE.contains(external), "{external}");
        }
        assert!(PAGE.len() < 40 * 1024);
        for method in [
            "channel.mute",
            "channel.level",
            "pad.press",
            "pad.hold",
            "bank.step",
            "recorder.marker",
            "events.subscribe",
        ] {
            assert!(PAGE.contains(method), "{method}");
        }
        for method in ["raw.set", "param.set", "show.save"] {
            assert!(!PAGE.contains(method), "{method}");
        }
    }

    #[test]
    fn the_strings_are_there() {
        let strings = strings();
        for key in [
            "title",
            "pairTitle",
            "pair",
            "start",
            "stop",
            "marker",
            "onAir",
            "compositions",
            "compYes",
            "compNo",
            "confirmAir",
            "mute",
            "listen",
            "bank",
        ] {
            assert!(strings[key].as_str().is_some_and(|t| !t.is_empty()), "{key}");
        }
        assert_eq!(strings["palette"].as_array().map(Vec::len), Some(12));
    }

    #[test]
    fn the_page_has_an_on_air_key_that_stays_inside_the_scope() {
        for method in ["streaming.state", "streaming.start", "streaming.stop"] {
            assert!(ALLOWED.contains(&method), "{method}");
            assert!(PAGE.contains(method), "{method}");
        }
        for method in ["lan.output", "obs.scene", "mix.strip"] {
            assert!(!ALLOWED.contains(&method), "{method}");
        }
        assert!(PAGE.contains(r#","streaming","#) && PAGE.contains(r#"id="airBtn""#));
    }

    #[test]
    fn the_page_has_a_card_for_the_compositions_inside_the_scope() {
        for method in ["compositions.list", "composition.run", "composition.stop", "composition.answer"] {
            assert!(ALLOWED.contains(&method), "{method}");
            assert!(PAGE.contains(method), "{method}");
        }
        assert!(PAGE.contains(r#""compositions"]"#) && PAGE.contains(r#"id="comps""#));
        assert!(TOPICS.contains(&Topic::Compositions));
        assert!(PAGE.contains("b.textContent=c.name"), "a name is shown as text, never as markup");
    }

    #[test]
    fn going_on_air_needs_a_second_tap_and_stopping_does_not() {
        let at = PAGE.find("function airPressed()").expect("handler");
        let handler = &PAGE[at..PAGE.len().min(at + 400)];
        let start = handler.find(r#"act("streaming.start")"#).expect("start");
        let arm = handler.find("airArmed=true").expect("arm");
        assert!(arm < start, "the first tap only arms the key");
        assert!(handler.find(r#"act("streaming.stop")"#).expect("stop") < arm);
        assert!(PAGE.contains(r#"$("airBtn").onclick=airPressed"#));
        assert!(!PAGE.contains(r#"act(air&&air.running?"streaming.stop":"streaming.start")"#));
        assert!(strings()["confirmAir"].as_str().is_some_and(|s| !s.is_empty()));
    }
}
