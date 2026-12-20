//! WebSocket bridge: the JSON-RPC interface over text frames, for programs that run in a
//! browser (OBS docks, Stream Deck plugins) or cannot open a Unix socket.
//!
//! Only what the interface needs is implemented: the opening handshake, text messages (also in
//! fragments), ping/pong and close. A client must present the token and, when it is a web page,
//! come from a local origin or one the user listed.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::dispatch::{Api, Outbox};
use super::exec::Access;
use super::token;

const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_HEAD: usize = 8192;
/// Largest message accepted, in bytes.
pub const MAX_MESSAGE: usize = 64 * 1024;
const MAX_CLIENTS: usize = 16;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend(((data.len() as u64) * 8).to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let next = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = next;
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn accept_key(key: &str) -> String {
    STANDARD.encode(sha1(format!("{key}{GUID}").as_bytes()))
}

/// Who may connect.
#[derive(Clone, Debug)]
pub struct Policy {
    pub token: String,
    /// Origins allowed besides localhost, such as `https://dock.example.org`.
    pub origins: Vec<String>,
}

/// Why a handshake was refused, as an HTTP status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    pub status: u16,
    pub reason: &'static str,
    pub hint: &'static str,
}

fn reject(status: u16, reason: &'static str, hint: &'static str) -> Rejection {
    Rejection { status, reason, hint }
}

impl Rejection {
    pub fn response(&self) -> String {
        format!(
            "HTTP/1.1 {} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.status,
            self.reason,
            self.hint.len(),
            self.hint
        )
    }
}

/// Whether a page with this `Origin` may talk to the bridge. Requests without an origin do not
/// come from a web page and are only held back by the token.
pub fn origin_allowed(origin: Option<&str>, extra: &[String]) -> bool {
    let Some(origin) = origin else { return true };
    let lower = origin.trim().to_lowercase();
    if extra.iter().any(|o| o.trim().to_lowercase() == lower) {
        return true;
    }
    let Some(rest) = lower.strip_prefix("http://").or_else(|| lower.strip_prefix("https://")) else {
        return false;
    };
    let host = if let Some(v6) = rest.strip_prefix('[') {
        v6.split(']').next().map(|h| format!("[{h}]")).unwrap_or_default()
    } else {
        rest.split([':', '/']).next().unwrap_or("").to_string()
    };
    matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]")
}

fn query_token(target: &str) -> Option<&str> {
    let query = target.split_once('?')?.1;
    query.split('&').find_map(|pair| pair.strip_prefix("token="))
}

/// Checks the opening request and returns the `Sec-WebSocket-Accept` value.
pub fn handshake(head: &str, policy: &Policy) -> Result<String, Rejection> {
    let mut lines = head.split("\r\n");
    let request = lines.next().unwrap_or("");
    let mut parts = request.split(' ');
    let (method, target, version) = (parts.next(), parts.next(), parts.next());
    let (Some("GET"), Some(target), Some(version)) = (method, target, version) else {
        return Err(reject(400, "Bad Request", "expected a GET request\n"));
    };
    if !version.starts_with("HTTP/1.1") {
        return Err(reject(400, "Bad Request", "HTTP/1.1 is required\n"));
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines.take_while(|l| !l.is_empty()) {
        let (name, value) = line.split_once(':').ok_or_else(|| reject(400, "Bad Request", "bad header\n"))?;
        headers.push((name.trim().to_lowercase(), value.trim().to_string()));
    }
    let header = |name: &str| headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str());
    let path = target.split('?').next().unwrap_or("");
    if path != "/" && path != "/ws" {
        return Err(reject(404, "Not Found", "the WebSocket is at / or /ws\n"));
    }
    let upgrade = header("upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    let connection = header("connection").is_some_and(|v| v.to_lowercase().contains("upgrade"));
    if !upgrade || !connection {
        return Err(reject(426, "Upgrade Required", "this is a WebSocket endpoint\n"));
    }
    if header("sec-websocket-version") != Some("13") {
        return Err(reject(426, "Upgrade Required", "only WebSocket version 13 is supported\n"));
    }
    if !origin_allowed(header("origin"), &policy.origins) {
        return Err(reject(
            403,
            "Forbidden",
            "this origin is not allowed; add it to the allowed origins in the OpenStentor preferences\n",
        ));
    }
    let presented = query_token(target)
        .or_else(|| header("authorization").and_then(|v| v.strip_prefix("Bearer ")))
        .unwrap_or("");
    if policy.token.is_empty() || !token::equal(presented, &policy.token) {
        return Err(reject(401, "Unauthorized", "a valid token is required (?token=...)\n"));
    }
    let key = header("sec-websocket-key")
        .filter(|k| k.len() == 24 && STANDARD.decode(k).is_ok_and(|d| d.len() == 16));
    match key {
        Some(key) => Ok(accept_key(key)),
        None => Err(reject(400, "Bad Request", "bad Sec-WebSocket-Key\n")),
    }
}

pub const TEXT: u8 = 0x1;
pub const BINARY: u8 = 0x2;
pub const CLOSE: u8 = 0x8;
pub const PING: u8 = 0x9;
pub const PONG: u8 = 0xA;
const CONTINUATION: u8 = 0x0;

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub fin: bool,
    pub opcode: u8,
    pub payload: Vec<u8>,
}

fn protocol(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_string())
}

/// Reads one frame sent by a client (which must mask it).
pub fn read_frame(reader: &mut impl Read, max: usize) -> io::Result<Frame> {
    let mut head = [0u8; 2];
    reader.read_exact(&mut head)?;
    let fin = head[0] & 0x80 != 0;
    if head[0] & 0x70 != 0 {
        return Err(protocol("reserved bits are set"));
    }
    let opcode = head[0] & 0x0F;
    if head[1] & 0x80 == 0 {
        return Err(protocol("client frames must be masked"));
    }
    let length = match head[1] & 0x7F {
        126 => {
            let mut b = [0u8; 2];
            reader.read_exact(&mut b)?;
            u64::from(u16::from_be_bytes(b))
        }
        127 => {
            let mut b = [0u8; 8];
            reader.read_exact(&mut b)?;
            u64::from_be_bytes(b)
        }
        n => u64::from(n),
    };
    if opcode >= 0x8 && (!fin || length > 125) {
        return Err(protocol("bad control frame"));
    }
    if length > max as u64 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "message too large"));
    }
    let mut mask = [0u8; 4];
    reader.read_exact(&mut mask)?;
    let mut payload = vec![0u8; length as usize];
    reader.read_exact(&mut payload)?;
    for (i, byte) in payload.iter_mut().enumerate() {
        *byte ^= mask[i % 4];
    }
    Ok(Frame { fin, opcode, payload })
}

/// A frame as a server sends it, never masked.
pub fn encode_frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0x80 | opcode];
    match payload.len() {
        n if n < 126 => out.push(n as u8),
        n if n <= usize::from(u16::MAX) => {
            out.push(126);
            out.extend((n as u16).to_be_bytes());
        }
        n => {
            out.push(127);
            out.extend((n as u64).to_be_bytes());
        }
    }
    out.extend_from_slice(payload);
    out
}

/// Reads of a connection that give up at `until`, however slowly the bytes come: each read waits
/// for what is left of the time, not for a fresh timeout.
pub(crate) struct Until<'a> {
    reader: &'a mut BufReader<TcpStream>,
    until: Instant,
}

impl<'a> Until<'a> {
    pub(crate) fn new(reader: &'a mut BufReader<TcpStream>, until: Instant) -> Until<'a> {
        Until { reader, until }
    }

    fn wait(&self) -> io::Result<()> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the peer is too slow"));
        }
        self.reader.get_ref().set_read_timeout(Some(left))
    }
}

impl Read for Until<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.wait()?;
        self.reader.read(buf)
    }
}

impl BufRead for Until<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.wait()?;
        self.reader.fill_buf()
    }

    fn consume(&mut self, amount: usize) {
        self.reader.consume(amount);
    }
}

/// Reads a head up to its empty line, all of it before `until`.
pub(crate) fn read_head(reader: &mut BufReader<TcpStream>, until: Instant) -> io::Result<String> {
    let mut reader = Until::new(reader, until);
    let mut head = String::new();
    loop {
        let left = (MAX_HEAD - head.len()) as u64;
        if left == 0 {
            return Err(protocol("request head too large"));
        }
        if reader.by_ref().take(left).read_line(&mut head)? == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "closed during the handshake"));
        }
        if head.ends_with("\r\n\r\n") {
            return Ok(head);
        }
    }
}

pub(super) type Shared = Arc<Mutex<TcpStream>>;

pub(super) fn write_frame(stream: &Shared, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut stream = stream.lock().unwrap_or_else(|e| e.into_inner());
    stream.write_all(&encode_frame(opcode, payload))
}

fn serve_connection(stream: TcpStream, api: &Api, policy: &Policy) -> io::Result<()> {
    stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT))?;
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let head = read_head(&mut reader, Instant::now() + HANDSHAKE_TIMEOUT)?;
    let mut raw = stream.try_clone()?;
    let accept = match handshake(&head, policy) {
        Ok(accept) => accept,
        Err(rejection) => {
            raw.write_all(rejection.response().as_bytes())?;
            return Ok(());
        }
    };
    raw.write_all(switching(&accept).as_bytes())?;
    serve_frames(stream, reader, api, None)
}

pub(super) fn switching(accept: &str) -> String {
    format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    )
}

/// What a connection that is not the full interface may do: the messages it may send and the
/// queues it must be able to cut.
pub(super) trait Scope {
    /// The answer to refuse a message with, or `None` to let it through.
    fn refuse(&self, line: &str) -> Option<String>;
    /// Called with the queue of each new connection.
    fn opened(&self, outbox: &Outbox);
}

/// Serves the frames of a connection whose handshake is done.
pub(super) fn serve_frames(
    stream: TcpStream,
    mut reader: BufReader<TcpStream>,
    api: &Api,
    scope: Option<&dyn Scope>,
) -> io::Result<()> {
    stream.set_read_timeout(None)?;

    let shared: Shared = Arc::new(Mutex::new(stream));
    let (outbox, queue) = Outbox::new();
    let session = api.open_session(outbox.clone());
    if let Some(scope) = scope {
        scope.opened(&outbox);
    }
    let writer = {
        let (shared, dead) = (shared.clone(), outbox.dead_flag());
        thread::spawn(move || {
            loop {
                if dead.load(Ordering::Relaxed) {
                    break;
                }
                match queue.recv_timeout(Duration::from_millis(500)) {
                    Ok(text) => {
                        if write_frame(&shared, TEXT, text.as_bytes()).is_err() {
                            break;
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            let _ = shared.lock().unwrap_or_else(|e| e.into_inner()).shutdown(Shutdown::Both);
        })
    };

    let mut fragments: Vec<u8> = Vec::new();
    let mut held: Vec<serde_json::Map<String, serde_json::Value>> = Vec::new();
    let result = loop {
        let frame = match read_frame(&mut reader, MAX_MESSAGE) {
            Ok(f) => f,
            Err(e) => {
                let code: u16 = if e.kind() == io::ErrorKind::InvalidInput { 1009 } else { 1002 };
                if e.kind() != io::ErrorKind::UnexpectedEof {
                    let _ = write_frame(&shared, CLOSE, &code.to_be_bytes());
                }
                break Err(e);
            }
        };
        let message = match frame.opcode {
            PING => {
                let _ = write_frame(&shared, PONG, &frame.payload);
                continue;
            }
            PONG => continue,
            CLOSE => {
                let _ = write_frame(&shared, CLOSE, frame.payload.get(..2).unwrap_or(&[]));
                break Ok(());
            }
            BINARY => {
                let _ = write_frame(&shared, CLOSE, &1003u16.to_be_bytes());
                break Ok(());
            }
            TEXT | CONTINUATION => {
                if frame.opcode == TEXT {
                    fragments.clear();
                }
                fragments.extend_from_slice(&frame.payload);
                if fragments.len() > MAX_MESSAGE {
                    let _ = write_frame(&shared, CLOSE, &1009u16.to_be_bytes());
                    break Ok(());
                }
                if !frame.fin {
                    continue;
                }
                std::mem::take(&mut fragments)
            }
            _ => {
                let _ = write_frame(&shared, CLOSE, &1002u16.to_be_bytes());
                break Ok(());
            }
        };
        let Ok(text) = String::from_utf8(message) else {
            let _ = write_frame(&shared, CLOSE, &1007u16.to_be_bytes());
            break Ok(());
        };
        if let Some(answer) = scope.and_then(|s| s.refuse(&text)) {
            if !session.outbox().send(answer.into()) {
                break Ok(());
            }
            continue;
        }
        if outbox.is_dead() {
            break Ok(());
        }
        note_hold(&mut held, &text);
        if !api.serve_line(&text, &session, Access::Network) {
            break Ok(());
        }
    };
    for mut params in held {
        params.insert("down".into(), false.into());
        let line = serde_json::json!({"jsonrpc": "2.0", "method": "pad.hold", "params": params}).to_string();
        let _ = api.handle(&line, Some(&session), Access::Network);
    }
    drop(session);
    drop(outbox);
    let _ = writer.join();
    result
}

/// Keeps the pads this connection holds down through `pad.hold`, so that they are released when it
/// ends: a page that loses its network while a pad is held must not leave it sounding.
fn note_hold(held: &mut Vec<serde_json::Map<String, serde_json::Value>>, line: &str) {
    let Ok(serde_json::Value::Object(request)) = serde_json::from_str::<serde_json::Value>(line) else {
        return;
    };
    if request.get("method").and_then(serde_json::Value::as_str) != Some("pad.hold") {
        return;
    }
    let Some(serde_json::Value::Object(mut params)) = request.get("params").cloned() else { return };
    let Some(down) = params.remove("down").and_then(|d| d.as_bool()) else { return };
    held.retain(|p| p != &params);
    if down && held.len() < 64 {
        held.push(params);
    }
}

/// The listening socket and its accept thread.
pub struct WebSocketServer {
    stop: Arc<AtomicBool>,
    addr: SocketAddr,
    thread: Option<JoinHandle<()>>,
}

impl WebSocketServer {
    pub fn start(addr: SocketAddr, api: Arc<Api>, policy: Policy) -> io::Result<WebSocketServer> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let policy = Arc::new(policy);
        let clients = Arc::new(AtomicUsize::new(0));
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
                let (api, policy, clients) = (api.clone(), policy.clone(), clients.clone());
                thread::spawn(move || {
                    let _ = serve_connection(stream, &api, &policy);
                    clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(WebSocketServer { stop, addr, thread: Some(thread) })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect_timeout(&self.addr, Duration::from_millis(500));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_pad_held_through_the_connection_is_remembered_until_released() {
        let mut held = Vec::new();
        let hold = |down: bool| {
            format!(
                r#"{{"jsonrpc":"2.0","id":1,"method":"pad.hold","params":{{"bank":2,"pad":4,"down":{down}}}}}"#
            )
        };
        super::note_hold(&mut held, &hold(true));
        super::note_hold(&mut held, &hold(true));
        assert_eq!(held.len(), 1, "the same pad twice is one hold");
        super::note_hold(
            &mut held,
            r#"{"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":1}}"#,
        );
        super::note_hold(&mut held, "not json");
        assert_eq!(held.len(), 1);
        assert_eq!(held[0].get("pad"), Some(&serde_json::Value::from(4)));
        super::note_hold(&mut held, &hold(false));
        assert!(held.is_empty(), "released");
    }

    use super::*;

    fn policy() -> Policy {
        Policy { token: "secret-token".into(), origins: vec!["https://dock.example.org".into()] }
    }

    fn request(path: &str, extra: &str) -> String {
        format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:9171\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n{extra}\r\n"
        )
    }

    #[test]
    fn sha1_and_accept_key_match_the_standards() {
        let hex: String = sha1(b"abc").iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    #[test]
    fn a_valid_handshake_is_accepted() {
        assert_eq!(
            handshake(&request("/?token=secret-token", ""), &policy()).as_deref(),
            Ok("s3pPLMBiTxaQ9kYGzzhZRbK+xOo=")
        );
        assert!(
            handshake(
                &request("/ws", "Authorization: Bearer secret-token\r\nOrigin: http://localhost:3000\r\n"),
                &policy()
            )
            .is_ok()
        );
        assert!(
            handshake(&request("/?token=secret-token", "Origin: https://dock.example.org\r\n"), &policy())
                .is_ok()
        );
    }

    #[test]
    fn foreign_origins_and_bad_tokens_are_refused() {
        let status = |req: String| handshake(&req, &policy()).err().map(|r| r.status);
        assert_eq!(status(request("/?token=secret-token", "Origin: https://evil.example\r\n")), Some(403));
        assert_eq!(status(request("/?token=secret-token", "Origin: null\r\n")), Some(403));
        assert_eq!(
            status(request("/?token=secret-token", "Origin: http://localhost.evil.example\r\n")),
            Some(403)
        );
        assert_eq!(status(request("/?token=wrong", "")), Some(401));
        assert_eq!(status(request("/", "")), Some(401));
        assert_eq!(status(request("/other?token=secret-token", "")), Some(404));
        let empty = Policy { token: String::new(), origins: vec![] };
        assert_eq!(handshake(&request("/?token=", ""), &empty).err().map(|r| r.status), Some(401));
        let plain = "GET / HTTP/1.1\r\nHost: x\r\n\r\n";
        assert_eq!(handshake(plain, &policy()).err().map(|r| r.status), Some(426));
    }

    #[test]
    fn origins_are_judged_by_host() {
        assert!(origin_allowed(None, &[]));
        assert!(origin_allowed(Some("http://127.0.0.1:8080"), &[]));
        assert!(origin_allowed(Some("https://LOCALHOST"), &[]));
        assert!(origin_allowed(Some("http://[::1]:3000"), &[]));
        assert!(!origin_allowed(Some("http://192.168.1.5"), &[]));
        assert!(!origin_allowed(Some("file://"), &[]));
    }

    fn masked(opcode: u8, fin: bool, payload: &[u8]) -> Vec<u8> {
        let mask = [1u8, 2, 3, 4];
        let mut out = vec![(if fin { 0x80 } else { 0 }) | opcode];
        match payload.len() {
            n if n < 126 => out.push(0x80 | n as u8),
            n => {
                out.push(0x80 | 126);
                out.extend((n as u16).to_be_bytes());
            }
        }
        out.extend(mask);
        out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
        out
    }

    #[test]
    fn frames_round_trip_and_limits_hold() {
        let frame = read_frame(&mut masked(TEXT, true, b"hello").as_slice(), 100).expect("frame");
        assert_eq!(frame, Frame { fin: true, opcode: TEXT, payload: b"hello".to_vec() });
        let long = vec![b'a'; 300];
        let frame = read_frame(&mut masked(TEXT, true, &long).as_slice(), 1000).expect("long frame");
        assert_eq!(frame.payload.len(), 300);
        assert!(read_frame(&mut masked(TEXT, true, &long).as_slice(), 100).is_err());
        assert!(read_frame(&mut [0x81u8, 0x01, b'x'].as_slice(), 100).is_err());
        assert!(read_frame(&mut masked(PING, false, b"x").as_slice(), 100).is_err());
        assert_eq!(encode_frame(TEXT, b"hi"), vec![0x81, 2, b'h', b'i']);
        let big = encode_frame(TEXT, &long);
        assert_eq!(&big[..4], &[0x81, 126, 1, 44]);
    }

    #[test]
    fn a_head_sent_a_byte_at_a_time_cannot_hold_the_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("address");
        let trickle = thread::spawn(move || {
            let mut client = TcpStream::connect(addr).expect("connect");
            let start = Instant::now();
            for byte in b"GET / HTTP/1.1\r\nX-Slow: ".iter().cycle() {
                if start.elapsed() > Duration::from_secs(10) || client.write_all(&[*byte]).is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
            }
        });
        let (stream, _) = listener.accept().expect("accept");
        let mut reader = BufReader::new(stream);
        let start = Instant::now();
        let kind = read_head(&mut reader, start + Duration::from_millis(500)).err().map(|e| e.kind());
        assert!(matches!(kind, Some(io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock)), "{kind:?}");
        assert!(start.elapsed() < Duration::from_secs(3));
        drop(reader);
        let _ = trickle.join();
    }
}
