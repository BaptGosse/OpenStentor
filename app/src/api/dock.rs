//! The dock for OBS: a small web page served by the application, to load in OBS as a custom
//! browser dock.
//!
//! It listens on `127.0.0.1` only, whatever the other network settings say. The address carries a
//! secret of its own, kept apart from the API token and from the paired phones: the page and its
//! WebSocket both refuse a request that does not present it. The page reaches only [`ALLOWED`]
//! methods and the [`TOPICS`] of events, and everything it asks goes through the same code as the
//! other bridges ([`super::exec`]).

use std::io::{self, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use openstentor_i18n::tr;
use serde_json::{Value as Json, json};

use super::dispatch::{Api, Outbox};
use super::token;
use super::types::Topic;
use super::web::{self, Acceptor, Request, http};
use super::ws::{self, Rejection, Scope};
use crate::paths;

/// Where the secret of the address is kept.
pub const KEY_FILE: &str = "obs-dock-key";
pub const DEFAULT_PORT: u16 = 9176;
const MAX_CLIENTS: usize = 8;

/// The only methods the dock may call.
pub const ALLOWED: &[&str] = &[
    "state.get",
    "channels.list",
    "pads.list",
    "recorder.get",
    "channel.mute",
    "pad.press",
    "pad.hold",
    "bank.select",
    "bank.step",
    "recorder.start",
    "recorder.stop",
    "recorder.marker",
    "obs.state",
    "obs.scene",
    "obs.transition",
    "obs.studio",
    "events.subscribe",
    "events.unsubscribe",
];

/// The topics of events the dock may ask for.
pub const TOPICS: &[Topic] =
    &[Topic::Connection, Topic::Channel, Topic::Pad, Topic::Bank, Topic::Recorder, Topic::Obs];

const PAGE: &str = include_str!("dock_page.html");

pub fn key_path() -> PathBuf {
    paths::config_dir().join(KEY_FILE)
}

struct Inner {
    secret: String,
    live: Vec<Outbox>,
    /// The dock is off: a page whose handshake ends now is cut at once.
    closed: bool,
}

/// The secret of the address and the docks connected with it.
pub struct Dock {
    inner: Mutex<Inner>,
    path: PathBuf,
}

impl Dock {
    /// Reads the secret kept in `path`, making it (readable by the user only) when there is none.
    pub fn load(path: PathBuf) -> io::Result<Dock> {
        let secret = token::load_or_create(&path)?;
        Ok(Dock { inner: Mutex::new(Inner { secret, live: Vec::new(), closed: false }), path })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The secret, for the address the person copies. It is never logged or reported.
    pub fn secret(&self) -> String {
        self.lock().secret.clone()
    }

    /// Whether `presented` is the secret, compared without stopping at the first difference.
    pub fn accepts(&self, presented: &str) -> bool {
        token::equal(presented, &self.lock().secret)
    }

    /// Makes a new secret and cuts the docks that hold the old one.
    pub fn renew(&self) -> io::Result<String> {
        let mut inner = self.lock();
        let secret = token::regenerate(&self.path)?;
        inner.secret = secret.clone();
        for outbox in inner.live.drain(..) {
            outbox.close();
        }
        Ok(secret)
    }

    /// Cuts the docks connected now, and the ones still opening, for when the dock is turned off.
    pub fn disconnect_all(&self) {
        let mut inner = self.lock();
        inner.closed = true;
        for outbox in inner.live.drain(..) {
            outbox.close();
        }
    }

    fn reopen(&self) {
        self.lock().closed = false;
    }

    /// The number of docks connected now.
    pub fn connected(&self) -> usize {
        let mut inner = self.lock();
        inner.live.retain(|o| !o.is_dead());
        inner.live.len()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Keeps a connection whose handshake is done, or cuts it when the dock was turned off or the
    /// secret replaced since `key` was checked.
    fn admit(&self, outbox: &Outbox, key: &str) {
        let mut inner = self.lock();
        if inner.closed || !token::equal(key, &inner.secret) {
            outbox.close();
            return;
        }
        inner.live.retain(|o| !o.is_dead());
        inner.live.push(outbox.clone());
    }
}

/// A connection that presented `key`.
struct Visit<'a> {
    dock: &'a Dock,
    key: &'a str,
}

impl Scope for Visit<'_> {
    fn refuse(&self, line: &str) -> Option<String> {
        refusal(line)
    }

    fn opened(&self, outbox: &Outbox) {
        self.dock.admit(outbox, self.key);
    }
}

/// The answer that refuses a request outside [`ALLOWED`], or a subscription outside [`TOPICS`];
/// `None` lets it through (or lets the interface say why it is not a request).
pub fn refusal(line: &str) -> Option<String> {
    web::refusal(line, ALLOWED, TOPICS, "the OBS dock")
}

/// Why the dock could not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartError {
    pub port: u16,
    /// Another program already listens on the port.
    pub in_use: bool,
    pub detail: String,
}

/// Whether `host` is exactly this computer's loopback address or `localhost`, with the port the
/// request came in on. Any other name, a missing host or another port could be a DNS rebinding.
pub fn host_is_dock(host: Option<&str>, port: u16) -> bool {
    let Some(host) = host else { return false };
    let lower = host.to_ascii_lowercase();
    lower == format!("127.0.0.1:{port}") || lower == format!("localhost:{port}")
}

/// Whether a page that sends `origin` is this very server. A request without an origin is not a
/// web page.
pub fn origin_is_dock(origin: Option<&str>, port: u16) -> bool {
    let Some(origin) = origin else { return true };
    let lower = origin.trim().to_ascii_lowercase();
    lower == format!("http://127.0.0.1:{port}") || lower == format!("http://localhost:{port}")
}

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Page,
    Socket,
    Refuse(Rejection),
}

fn refuse(status: u16, reason: &'static str, hint: &'static str) -> Route {
    Route::Refuse(Rejection { status, reason, hint })
}

/// Decides what a request gets, for a server that listens on `port`: the host, the origin, the
/// path and last the secret of the address, for the page and the socket alike.
pub fn route(request: &Request, port: u16, dock: &Dock) -> Route {
    if !host_is_dock(request.header("host"), port) {
        return refuse(403, "Forbidden", "open the dock with the address shown in OpenStentor\n");
    }
    if !origin_is_dock(request.header("origin"), port) {
        return refuse(403, "Forbidden", "this origin is not allowed\n");
    }
    let found = match request.path.as_str() {
        "/dock" | "/dock/" => Route::Page,
        "/dock/ws" => Route::Socket,
        _ => return refuse(404, "Not Found", "the dock is at /dock\n"),
    };
    if request.method != "GET" {
        return refuse(405, "Method Not Allowed", "this address does not answer this method\n");
    }
    if !dock.accepts(request.param("key").unwrap_or("")) {
        return refuse(401, "Unauthorized", "copy the address of the dock again from OpenStentor\n");
    }
    found
}

/// The page, with the texts of the language of the application in it.
pub fn page(strings: &Json) -> String {
    web::embed(PAGE, strings)
}

/// The texts of the page, in the language of the application.
pub fn strings() -> Json {
    json!({
        "title": tr!("Dock in OBS"),
        "connecting": tr!("Connecting"),
        "connected": tr!("Connected"),
        "lost": tr!("Connection lost. Trying again."),
        "stale": tr!("This address is no longer valid. Copy the new one from OpenStentor."),
        "notConnected": tr!("No console connected"),
        "scenes": tr!("Scenes"),
        "obsOff": tr!("Control OBS is off in OpenStentor, so the scenes are hidden."),
        "obsDown": tr!("OpenStentor is not connected to OBS, so the scenes are hidden."),
        "onAir": tr!("On air"),
        "preview": tr!("Preview"),
        "take": tr!("Take"),
        "pads": tr!("Pads"),
        "bank": tr!("Bank {n}", n = "{n}"),
        "previous": tr!("Previous bank"),
        "next": tr!("Next bank"),
        "empty": tr!("Empty"),
        "recorder": tr!("Recorder"),
        "start": tr!("Start"),
        "stop": tr!("Stop"),
        "marker": tr!("Marker"),
        "idle": tr!("Ready"),
        "recording": tr!("Recording"),
        "paused": tr!("Paused"),
        "channels": tr!("Channels"),
        "mute": tr!("Mute"),
        "muted": tr!("Muted"),
        "muteOf": tr!("Mute {name}", name = "{name}"),
        "refused": tr!("The console did not accept this."),
        "palette": crate::bridge::PAD_PALETTE.iter().map(|c| format!("#{c:06x}")).collect::<Vec<_>>(),
    })
}

fn answer(rejection: &Rejection) -> String {
    http(rejection.status, rejection.reason, "text/plain; charset=utf-8", rejection.hint, "")
}

/// Checks the opening request of the WebSocket (the route already checked the host, the origin and
/// the secret) and returns the `Sec-WebSocket-Accept` value.
pub fn upgrade(request: &Request) -> Result<String, Rejection> {
    if !web::upgrading(request) {
        return Err(Rejection {
            status: 426,
            reason: "Upgrade Required",
            hint: "this is a WebSocket endpoint\n",
        });
    }
    web::websocket_accept(request)
}

fn serve(stream: TcpStream, api: &Api, dock: &Arc<Dock>) -> io::Result<()> {
    web::prepare(&stream)?;
    let port = stream.local_addr()?.port();
    let until = Instant::now() + web::TIMEOUT;
    let mut reader = BufReader::new(stream.try_clone()?);
    let head = ws::read_head(&mut reader, until)?;
    let mut raw = stream.try_clone()?;
    let request = match Request::parse(&head) {
        Ok(request) => request,
        Err(rejection) => return raw.write_all(answer(&rejection).as_bytes()),
    };
    match route(&request, port, dock) {
        Route::Refuse(rejection) => raw.write_all(answer(&rejection).as_bytes()),
        Route::Page => {
            raw.write_all(http(200, "OK", "text/html; charset=utf-8", &page(&strings()), "").as_bytes())
        }
        Route::Socket => match upgrade(&request) {
            Ok(accept) => {
                raw.write_all(ws::switching(&accept).as_bytes())?;
                let key = request.param("key").unwrap_or("");
                ws::serve_frames(stream, reader, api, Some(&Visit { dock, key }))
            }
            Err(rejection) => raw.write_all(answer(&rejection).as_bytes()),
        },
    }
}

/// The listening socket of the dock and its accept thread.
pub struct DockServer {
    acceptor: Acceptor,
    dock: Arc<Dock>,
}

impl DockServer {
    /// Listens on `127.0.0.1:port`, and never on another address.
    pub fn start(port: u16, api: Arc<Api>, dock: Arc<Dock>) -> Result<DockServer, StartError> {
        dock.reopen();
        let addr = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port);
        let shared = dock.clone();
        let acceptor = Acceptor::start(addr, MAX_CLIENTS, move |stream| {
            let _ = serve(stream, &api, &shared);
        })
        .map_err(|e| StartError {
            port,
            in_use: e.kind() == io::ErrorKind::AddrInUse,
            detail: e.to_string(),
        })?;
        Ok(DockServer { acceptor, dock })
    }

    pub fn addr(&self) -> SocketAddr {
        self.acceptor.addr()
    }

    pub fn stop(self) {
        self.dock.disconnect_all();
        self.acceptor.stop();
    }
}

/// The address to load in OBS, without the secret: what the settings show.
pub fn shown_address(port: u16) -> String {
    format!("http://127.0.0.1:{port}/dock?key=\u{2026}")
}

/// The whole address, secret included: what the person copies, and nothing else shows.
pub fn full_address(port: u16, secret: &str) -> String {
    format!("http://127.0.0.1:{port}/dock?key={secret}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock() -> (tempfile::TempDir, Dock) {
        let dir = tempfile::tempdir().expect("temp dir");
        let dock = Dock::load(dir.path().join(KEY_FILE)).expect("dock");
        (dir, dock)
    }

    fn request(method: &str, target: &str, host: Option<&str>, extra: &str) -> Request {
        let host = host.map(|h| format!("Host: {h}\r\n")).unwrap_or_default();
        Request::parse(&format!("{method} {target} HTTP/1.1\r\n{host}{extra}\r\n")).expect("request")
    }

    fn status(route: Route) -> u16 {
        match route {
            Route::Refuse(r) => r.status,
            Route::Page => 200,
            Route::Socket => 101,
        }
    }

    const HOST: &str = "127.0.0.1:9176";

    #[test]
    fn the_routes() {
        let (_dir, dock) = dock();
        let key = dock.secret();
        let get = |target: &str| route(&request("GET", target, Some(HOST), ""), 9176, &dock);
        assert_eq!(get(&format!("/dock?key={key}")), Route::Page);
        assert_eq!(get(&format!("/dock/?key={key}")), Route::Page);
        assert_eq!(get(&format!("/dock/ws?key={key}")), Route::Socket);
        assert_eq!(status(get("/")), 404);
        assert_eq!(status(get("/api-token")), 404);
        assert_eq!(status(get("/remote")), 404);
        assert_eq!(status(get("/dock/other")), 404);
        let post = |target: &str| route(&request("POST", target, Some(HOST), ""), 9176, &dock);
        assert_eq!(status(post(&format!("/dock?key={key}"))), 405);
        assert_eq!(status(post(&format!("/dock/ws?key={key}"))), 405);
    }

    #[test]
    fn only_the_loopback_address_and_localhost_with_the_port_are_hosts() {
        for host in ["127.0.0.1:9176", "localhost:9176", "LOCALHOST:9176"] {
            assert!(host_is_dock(Some(host), 9176), "{host}");
        }
        for host in [
            "evil.example",
            "evil.example:9176",
            "127.0.0.1.evil.example:9176",
            "localhost.evil.example:9176",
            "127.0.0.1:9177",
            "127.0.0.1",
            "localhost",
            "192.168.1.20:9176",
            "[::1]:9176",
            "0.0.0.0:9176",
            "",
        ] {
            assert!(!host_is_dock(Some(host), 9176), "{host}");
        }
        assert!(!host_is_dock(None, 9176));
        let (_dir, dock) = dock();
        let key = dock.secret();
        let target = format!("/dock?key={key}");
        for host in [Some("evil.example"), Some("127.0.0.1.evil.example:9176"), Some("127.0.0.1:9999"), None]
        {
            assert_eq!(status(route(&request("GET", &target, host, ""), 9176, &dock)), 403, "{host:?}");
        }
        let ws = format!("/dock/ws?key={key}");
        assert_eq!(status(route(&request("GET", &ws, Some("evil.example"), ""), 9176, &dock)), 403);
    }

    #[test]
    fn an_origin_must_be_this_very_dock() {
        assert!(origin_is_dock(None, 9176));
        assert!(origin_is_dock(Some("http://127.0.0.1:9176"), 9176));
        assert!(origin_is_dock(Some("http://localhost:9176"), 9176));
        for origin in [
            "null",
            "https://evil.example",
            "http://evil.example:9176",
            "http://127.0.0.1:9177",
            "http://127.0.0.1",
            "https://127.0.0.1:9176",
            "http://127.0.0.1.evil.example:9176",
            "",
        ] {
            assert!(!origin_is_dock(Some(origin), 9176), "{origin}");
        }
        let (_dir, dock) = dock();
        let key = dock.secret();
        let own = format!("Origin: http://{HOST}\r\n");
        let foreign = "Origin: https://evil.example\r\n";
        let page = format!("/dock?key={key}");
        let socket = format!("/dock/ws?key={key}");
        assert_eq!(route(&request("GET", &page, Some(HOST), &own), 9176, &dock), Route::Page);
        assert_eq!(route(&request("GET", &socket, Some(HOST), &own), 9176, &dock), Route::Socket);
        assert_eq!(status(route(&request("GET", &page, Some(HOST), foreign), 9176, &dock)), 403);
        assert_eq!(status(route(&request("GET", &socket, Some(HOST), foreign), 9176, &dock)), 403);
    }

    #[test]
    fn the_page_and_the_socket_need_the_right_key() {
        let (_dir, dock) = dock();
        let key = dock.secret();
        assert_eq!(key.len(), 64);
        let wrong = "0".repeat(64);
        for path in ["/dock", "/dock/ws"] {
            let at = |target: &str| route(&request("GET", target, Some(HOST), ""), 9176, &dock);
            assert_eq!(status(at(path)), 401, "{path} without a key");
            assert_eq!(status(at(&format!("{path}?key="))), 401, "{path} with an empty key");
            assert_eq!(status(at(&format!("{path}?key={wrong}"))), 401, "{path} with a wrong key");
            assert_eq!(status(at(&format!("{path}?key={}", &key[..63]))), 401, "{path} with a short key");
            assert_eq!(status(at(&format!("{path}?key={key}0"))), 401, "{path} with a long key");
            assert_eq!(
                status(at(&format!("{path}?token={key}"))),
                401,
                "{path} with the key under another name"
            );
            assert_ne!(status(at(&format!("{path}?key={key}"))), 401, "{path} with the key");
        }
        let bearer = format!("Authorization: Bearer {key}\r\n");
        assert_eq!(status(route(&request("GET", "/dock", Some(HOST), &bearer), 9176, &dock)), 401);
    }

    #[test]
    fn the_key_is_in_its_own_private_file_and_is_not_the_api_token() {
        let (dir, dock) = dock();
        let path = dir.path().join(KEY_FILE);
        assert_eq!(dock.path(), path);
        assert_eq!(std::fs::read_to_string(&path).expect("file").trim(), dock.secret());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).expect("metadata").permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let again = Dock::load(path).expect("reload");
        assert_eq!(again.secret(), dock.secret());
        assert_ne!(KEY_FILE, token::FILE);
        assert!(!dock.accepts(""));
    }

    #[test]
    fn a_new_address_cuts_the_open_docks_and_turns_the_old_key_away() {
        let (dir, dock) = dock();
        let old = dock.secret();
        let (outbox, _queue) = Outbox::new();
        dock.admit(&outbox, &old);
        assert_eq!(dock.connected(), 1);
        assert!(!outbox.is_dead());
        let new = dock.renew().expect("renew");
        assert_ne!(new, old);
        assert!(outbox.is_dead());
        assert_eq!(dock.connected(), 0);
        assert!(dock.accepts(&new) && !dock.accepts(&old));
        assert_eq!(Dock::load(dir.path().join(KEY_FILE)).expect("reload").secret(), new);
        let (still_opening, _queue) = Outbox::new();
        dock.admit(&still_opening, &old);
        assert!(still_opening.is_dead(), "its key was checked before the new address");
        let (later, _queue) = Outbox::new();
        dock.admit(&later, &new);
        assert!(!later.is_dead());
    }

    #[test]
    fn turning_the_dock_off_cuts_the_docks_and_the_ones_still_opening() {
        let (_dir, dock) = dock();
        let key = dock.secret();
        let (open, _queue) = Outbox::new();
        dock.admit(&open, &key);
        dock.disconnect_all();
        assert!(open.is_dead());
        let (late, _queue) = Outbox::new();
        dock.admit(&late, &key);
        assert!(late.is_dead());
        dock.reopen();
        let (again, _queue) = Outbox::new();
        dock.admit(&again, &key);
        assert!(!again.is_dead());
    }

    #[test]
    fn the_socket_needs_a_real_upgrade() {
        let headers = "Upgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n";
        let ok = request("GET", "/dock/ws", Some(HOST), headers);
        assert_eq!(upgrade(&ok).as_deref(), Ok("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="));
        let plain = request("GET", "/dock/ws", Some(HOST), "");
        assert_eq!(upgrade(&plain).err().map(|r| r.status), Some(426));
        let bad = headers.replace("dGhlIHNhbXBsZSBub25jZQ==", "short");
        assert_eq!(upgrade(&request("GET", "/dock/ws", Some(HOST), &bad)).err().map(|r| r.status), Some(400));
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
    fn a_method_outside_the_scope_is_refused() {
        let line = r#"{"jsonrpc":"2.0","id":7,"method":"param.set","params":{}}"#;
        let answer: Json = serde_json::from_str(&refusal(line).expect("refused")).expect("json");
        assert_eq!(answer["id"], 7);
        assert_eq!(answer["error"]["data"]["code"], "not_allowed");
        for method in [
            "raw.get",
            "raw.set",
            "param.set",
            "streaming.start",
            "streaming.stop",
            "streaming.state",
            "channel.level",
            "channel.listen",
            "consoles.list",
            "show.save",
            "pad.save",
            "midi.note",
            "sound.play",
            "app.show",
            "recorder.pause",
            "lan.output",
            "mix.strip",
            "composition.run",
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
    fn a_notification_or_a_batch_outside_the_scope_is_refused_too() {
        let line = r#"{"jsonrpc":"2.0","method":"param.set","params":{"name":"x","value":1}}"#;
        let answer: Json = serde_json::from_str(&refusal(line).expect("refused")).expect("json");
        assert_eq!(answer["id"], Json::Null);
        assert_eq!(answer["error"]["data"]["code"], "not_allowed");
        assert!(refusal(r#"{"jsonrpc":"2.0","method":"channel.mute","params":{}}"#).is_none());
        let batch =
            r#"[{"jsonrpc":"2.0","id":1,"method":"raw.get"},{"jsonrpc":"2.0","id":2,"method":"state.get"}]"#;
        assert!(
            refusal(batch).is_none(),
            "a batch is not an object, and the interface refuses it as a whole"
        );
    }

    #[test]
    fn the_dock_may_subscribe_only_to_the_console_and_obs() {
        let subscribe = |params: &str| {
            refusal(&format!(r#"{{"jsonrpc":"2.0","id":4,"method":"events.subscribe","params":{params}}}"#))
        };
        assert_eq!(subscribe(r#"{}"#), None);
        assert_eq!(subscribe(r#"{"topics":["connection","channel","pad","bank","recorder","obs"]}"#), None);
        for topic in ["meters", "streaming", "lan", "mixes", "compositions"] {
            let answer = subscribe(&format!(r#"{{"topics":["obs","{topic}"]}}"#)).expect(topic);
            let value: Json = serde_json::from_str(&answer).expect("json");
            assert_eq!(value["id"], 4);
            assert_eq!(value["error"]["data"]["code"], "not_allowed");
            assert!(value["error"]["message"].as_str().is_some_and(|m| m.contains(topic)), "{answer}");
        }
        for topic in Topic::ALL {
            let wanted = matches!(
                topic,
                Topic::Connection | Topic::Channel | Topic::Pad | Topic::Bank | Topic::Recorder
            ) || topic == Topic::Obs;
            assert_eq!(TOPICS.contains(&topic), wanted, "{}", topic.name());
        }
    }

    fn quoted_methods(text: &str) -> Vec<&str> {
        let mut found = Vec::new();
        for quoted in text.split('"').skip(1).step_by(2) {
            let mut parts = quoted.split('.');
            let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else { continue };
            let word = |w: &str| !w.is_empty() && w.bytes().all(|c| c.is_ascii_lowercase());
            if word(a) && word(b) {
                found.push(quoted);
            }
        }
        found
    }

    #[test]
    fn the_page_is_self_contained_and_carries_its_texts() {
        let text = page(&json!({ "title": "A </script> title" }));
        assert!(text.contains("<!doctype html>"));
        assert!(text.contains("\\u003c/script>"));
        assert!(!text.contains(web::STRINGS_MARK));
        for external in ["http://", "https://", "src=\"//", "@import", "<link", "<img", "<iframe", "url("] {
            assert!(!PAGE.contains(external), "{external}");
        }
        assert!(PAGE.len() < 40 * 1024);
        let strings = strings();
        for key in [
            "title",
            "connecting",
            "connected",
            "lost",
            "stale",
            "notConnected",
            "scenes",
            "obsOff",
            "obsDown",
            "onAir",
            "preview",
            "take",
            "pads",
            "bank",
            "previous",
            "next",
            "empty",
            "recorder",
            "start",
            "stop",
            "marker",
            "mute",
            "muted",
            "muteOf",
            "refused",
        ] {
            assert!(strings[key].as_str().is_some_and(|t| !t.is_empty()), "{key}");
            assert!(PAGE.contains(&format!("S.{key}")), "the page never uses {key}");
        }
        assert_eq!(strings["palette"].as_array().map(Vec::len), Some(12));
    }

    #[test]
    fn the_page_calls_only_what_the_scope_allows() {
        let used = quoted_methods(PAGE);
        assert!(!used.is_empty());
        for method in &used {
            assert!(ALLOWED.contains(method), "{method}");
        }
        for method in [
            "state.get",
            "obs.state",
            "obs.scene",
            "obs.transition",
            "channel.mute",
            "pad.press",
            "pad.hold",
            "bank.step",
            "recorder.start",
            "recorder.stop",
            "recorder.marker",
            "events.subscribe",
        ] {
            assert!(used.contains(&method), "{method}");
        }
        for method in ["raw.set", "param.set", "show.save", "streaming.start", "channel.level"] {
            assert!(!PAGE.contains(method), "{method}");
        }
        assert!(PAGE.contains(r#"["connection","channel","pad","bank","recorder","obs"]"#));
        assert!(PAGE.contains("/dock/ws"));
        assert!(!PAGE.contains("/remote"));
    }

    #[test]
    fn the_page_never_carries_the_secret() {
        let (_dir, dock) = dock();
        let secret = dock.secret();
        let text = page(&strings());
        assert!(!text.contains(&secret));
        assert!(!PAGE.contains(&secret));
        assert!(PAGE.contains("get(\"key\")"), "the page reads the key from its own address");
        assert!(!PAGE.contains("localStorage") && !PAGE.contains("document.cookie"));
        assert!(!format!("{:?}", strings()).contains(&secret));
    }

    #[test]
    fn the_address_shown_hides_the_key_and_the_one_copied_has_it() {
        let shown = shown_address(9176);
        assert_eq!(shown, "http://127.0.0.1:9176/dock?key=\u{2026}");
        let full = full_address(9176, "abc");
        assert_eq!(full, "http://127.0.0.1:9176/dock?key=abc");
        assert!(full.starts_with(shown.trim_end_matches('\u{2026}')));
    }

    #[test]
    fn a_refusal_carries_the_strict_headers() {
        let text = answer(&Rejection { status: 401, reason: "Unauthorized", hint: "no\n" });
        assert!(text.starts_with("HTTP/1.1 401 Unauthorized\r\n"));
        for header in [
            "Cache-Control: no-store",
            "X-Content-Type-Options: nosniff",
            "Referrer-Policy: no-referrer",
            "frame-ancestors 'none'",
        ] {
            assert!(text.contains(header), "{header}");
        }
        assert!(!text.contains("Access-Control"));
    }
}
