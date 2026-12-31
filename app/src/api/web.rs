//! What the small web servers of the application share: reading a request, the strict answer
//! of a page, the checks of a WebSocket opening, the accept loop and the refusal of what a scope
//! does not allow.

use std::io::{self, BufReader, Read};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::types::{SubscribeParams, Topic};
use super::ws::{self, Rejection};

/// How long a request may take to arrive, and an answer to leave.
pub(super) const TIMEOUT: Duration = Duration::from_secs(5);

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

    /// The value of the first parameter of the query called `name`, as it was written.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.query.split('&').find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
    }
}

/// Where the texts of the page go in the template of a page.
pub(super) const STRINGS_MARK: &str = "/*STRINGS*/{}";

/// A page template with the texts of the language of the application in it, made safe to sit in a
/// script.
pub(super) fn embed(template: &str, strings: &Json) -> String {
    let text = strings
        .to_string()
        .replace('<', "\\u003c")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029");
    template.replacen(STRINGS_MARK, &text, 1)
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

/// A strict answer: the page may run its own script and talk to its own server, and nothing else.
pub(super) fn http(status: u16, reason: &str, content_type: &str, body: &str, extra: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self' ws:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\nConnection: close\r\n{extra}\r\n{body}",
        body.len()
    )
}

/// Whether the request asks to become a WebSocket, version 13.
pub(super) fn upgrading(request: &Request) -> bool {
    request.header("upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket"))
        && request.header("connection").is_some_and(|v| v.to_lowercase().contains("upgrade"))
        && request.header("sec-websocket-version") == Some("13")
}

/// The `Sec-WebSocket-Accept` value for the key of the request.
pub(super) fn websocket_accept(request: &Request) -> Result<String, Rejection> {
    request
        .header("sec-websocket-key")
        .filter(|k| k.len() == 24 && STANDARD.decode(k).is_ok_and(|d| d.len() == 16))
        .map(ws::accept_key)
        .ok_or(Rejection { status: 400, reason: "Bad Request", hint: "bad Sec-WebSocket-Key\n" })
}

/// Reads the body of a request that says how long it is, at most `max` bytes, before `until`.
pub(super) fn read_body(
    reader: &mut BufReader<TcpStream>,
    request: &Request,
    max: usize,
    until: Instant,
) -> io::Result<Vec<u8>> {
    let length: usize = request
        .header("content-length")
        .and_then(|v| v.parse().ok())
        .filter(|n| *n <= max)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "bad body length"))?;
    let mut body = vec![0u8; length];
    ws::Until::new(reader, until).read_exact(&mut body)?;
    Ok(body)
}

/// The timeouts of a client connection.
pub(super) fn prepare(stream: &TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.set_nodelay(true)
}

/// The answer that refuses a JSON-RPC request outside `allowed` or, for a subscription, naming a
/// topic outside `topics`; `None` lets it through (or lets the interface say why it is not a
/// request). `who` completes "is not available to …".
pub(super) fn refusal(line: &str, allowed: &[&str], topics: &[Topic], who: &str) -> Option<String> {
    let Json::Object(object) = serde_json::from_str::<Json>(line).ok()? else { return None };
    let method = object.get("method")?.as_str()?;
    let id = object.get("id").cloned().unwrap_or(Json::Null);
    let refused = |what: String| {
        let error = ApiError::new(ErrorCode::NotAllowed, what);
        Some(json!({ "jsonrpc": "2.0", "id": id, "error": error.to_rpc() }).to_string())
    };
    if !allowed.contains(&method) {
        return refused(format!("\"{method}\" is not available to {who}"));
    }
    if method == "events.subscribe" {
        let params =
            object.get("params").cloned().and_then(|p| serde_json::from_value::<SubscribeParams>(p).ok());
        if let Some(topic) = params.iter().flat_map(|p| p.topics.iter()).find(|t| !topics.contains(t)) {
            return refused(format!("the topic \"{}\" is not available to {who}", topic.name()));
        }
    }
    None
}

/// The listening socket of a small server and its accept thread. At most `max_clients` connections
/// are served at once; the others are dropped.
pub(super) struct Acceptor {
    stop: Arc<AtomicBool>,
    addr: SocketAddr,
    thread: Option<JoinHandle<()>>,
}

impl Acceptor {
    pub(super) fn start(
        addr: SocketAddr,
        max_clients: usize,
        serve: impl Fn(TcpStream) + Send + Sync + 'static,
    ) -> io::Result<Acceptor> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let clients = Arc::new(AtomicUsize::new(0));
        let serve = Arc::new(serve);
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                if clients.load(Ordering::Relaxed) >= max_clients {
                    continue;
                }
                clients.fetch_add(1, Ordering::Relaxed);
                let (serve, clients) = (serve.clone(), clients.clone());
                thread::spawn(move || {
                    serve(stream);
                    clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        Ok(Acceptor { stop, addr, thread: Some(thread) })
    }

    pub(super) fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Stops accepting and waits for the accept thread; connections already open are not cut here.
    pub(super) fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let wake = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), self.addr.port());
        let _ = TcpStream::connect_timeout(&wake, Duration::from_millis(500));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
