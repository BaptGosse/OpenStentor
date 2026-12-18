//! Talks to OBS Studio through its WebSocket server (obs-websocket 5, the one built into OBS 28
//! and later), so that a pad can switch the scene or start and stop the recording or the stream.
//!
//! The client is small on purpose: the handshake of the WebSocket, text frames, and the few
//! messages of the protocol that are needed (`Hello`, `Identify`, `Identified`, requests and their
//! answers). It connects when an action runs, with a short timeout, and keeps the connection for
//! the next presses. The password is kept in a file readable by the user only, like the access
//! token, and is never written to a log or to an error.

use std::io::{self, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use openstentor_i18n::tr;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::ws;
use crate::{paths, platform};

pub const DEFAULT_ADDRESS: &str = "127.0.0.1:4455";
/// The file, in the configuration folder, that holds the password of the server of OBS.
pub const PASSWORD_FILE: &str = "obs-password";

const SUBPROTOCOL: &str = "obswebsocket.json";
const RPC_VERSION: u64 = 1;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const IO_TIMEOUT: Duration = Duration::from_secs(4);
/// A connection that was not used for this long is not trusted any more: a new one is opened.
const KEEP: Duration = Duration::from_secs(300);
const MAX_MESSAGE: usize = 1024 * 1024;
/// Presses waiting for OBS: more are dropped, so that a closed OBS does not pile up threads.
const MAX_WAITING: usize = 4;
const CLOSE_AUTHENTICATION_FAILED: u16 = 4009;
const CODE_NOT_FOUND: u64 = 600;
/// Characters of the comment of OBS kept for the message shown to the person.
const MAX_COMMENT: usize = 200;

/// What a pad asks OBS to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    Scene(String),
    ToggleRecording,
    ToggleStreaming,
}

/// Why OBS could not be asked, in words the person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    Unreachable(String),
    PasswordNeeded,
    WrongPassword,
    SceneMissing(String),
    Refused(String),
    Lost,
}

impl Failure {
    pub fn text(&self) -> String {
        match self {
            Failure::Unreachable(address) => tr!(
                "OBS is not answering at {address}. In OBS, Tools, WebSocket Server Settings, turn the server on.",
                address = address
            ),
            Failure::PasswordNeeded => {
                tr!("OBS asks for a password. Enter it in Settings, Remote control, OBS.")
            }
            Failure::WrongPassword => {
                tr!("OBS refused the password. Check it in Settings, Remote control, OBS.")
            }
            Failure::SceneMissing(scene) => {
                tr!("OBS has no scene called “{scene}”.", scene = scene)
            }
            Failure::Refused(why) if why.is_empty() => tr!("OBS refused the request."),
            Failure::Refused(why) => tr!("OBS refused the request: {why}", why = why),
            Failure::Lost => tr!("The connection to OBS was lost."),
        }
    }
}

/// The address of the server and its password.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub address: String,
    pub password: String,
}

impl std::fmt::Debug for Settings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Settings").field("address", &self.address).finish_non_exhaustive()
    }
}

impl Settings {
    /// The address with its port: `127.0.0.1:4455` when empty, and the port 4455 when there is none.
    pub fn target(&self) -> String {
        let text = self.address.trim();
        if text.is_empty() {
            return DEFAULT_ADDRESS.to_string();
        }
        let text = text.strip_prefix("ws://").unwrap_or(text).trim_end_matches('/');
        let has_port = text.rsplit_once(':').is_some_and(|(host, port)| {
            !host.is_empty() && port.parse::<u16>().is_ok() && (!host.contains(':') || host.ends_with(']'))
        });
        if has_port { text.to_string() } else { format!("{text}:4455") }
    }
}

pub fn password_path() -> PathBuf {
    paths::config_dir().join(PASSWORD_FILE)
}

/// The password kept in the file; empty when there is none.
pub fn load_password() -> String {
    std::fs::read_to_string(password_path()).map(|t| t.trim().to_string()).unwrap_or_default()
}

/// Keeps the password in a file readable by the user only; an empty one removes the file.
pub fn save_password(password: &str) -> io::Result<()> {
    let path = password_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    if password.is_empty() {
        return Ok(());
    }
    platform::create_private(&path)?.write_all(password.as_bytes())
}

/// The string OBS expects in `Identify`: the base64 of the SHA-256 of the base64 of the SHA-256 of
/// the password followed by the salt, followed by the challenge.
pub fn auth_string(password: &str, salt: &str, challenge: &str) -> String {
    let secret = STANDARD.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
    STANDARD.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}

/// What `Hello` asks of the client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    /// The `(challenge, salt)` to answer when the server has a password.
    pub authentication: Option<(String, String)>,
}

pub fn parse_hello(text: &str) -> Option<Hello> {
    let message: Value = serde_json::from_str(text).ok()?;
    if message.get("op")?.as_u64()? != 0 {
        return None;
    }
    let data = message.get("d")?;
    let authentication = data.get("authentication").and_then(|a| {
        Some((a.get("challenge")?.as_str()?.to_string(), a.get("salt")?.as_str()?.to_string()))
    });
    Some(Hello { authentication })
}

/// The `Identify` message; no event is asked for, since none is read.
pub fn identify(authentication: Option<&str>) -> String {
    let mut data = json!({ "rpcVersion": RPC_VERSION, "eventSubscriptions": 0 });
    if let (Some(auth), Some(map)) = (authentication, data.as_object_mut()) {
        map.insert("authentication".into(), json!(auth));
    }
    json!({ "op": 1, "d": data }).to_string()
}

pub fn is_identified(text: &str) -> bool {
    serde_json::from_str::<Value>(text).ok().and_then(|m| m.get("op")?.as_u64()) == Some(2)
}

/// A request with its identifier.
pub fn request(kind: &str, id: &str, data: Option<Value>) -> String {
    let mut inner = json!({ "requestType": kind, "requestId": id });
    if let (Some(data), Some(map)) = (data, inner.as_object_mut()) {
        map.insert("requestData".into(), data);
    }
    json!({ "op": 6, "d": inner }).to_string()
}

/// The request and its data that make OBS do `what`.
pub fn request_for(what: &Do) -> (&'static str, Option<Value>) {
    match what {
        Do::Scene(name) => ("SetCurrentProgramScene", Some(json!({ "sceneName": name }))),
        Do::ToggleRecording => ("ToggleRecord", None),
        Do::ToggleStreaming => ("ToggleStream", None),
    }
}

/// The answer to the request `id`: its data, or the code and the comment of OBS. `None` when the
/// message is something else (an answer to another request, an event).
pub fn parse_response(text: &str, id: &str) -> Option<Result<Value, (u64, String)>> {
    let message: Value = serde_json::from_str(text).ok()?;
    if message.get("op")?.as_u64()? != 7 {
        return None;
    }
    let data = message.get("d")?;
    if data.get("requestId")?.as_str()? != id {
        return None;
    }
    let status = data.get("requestStatus")?;
    if status.get("result").and_then(Value::as_bool) == Some(true) {
        return Some(Ok(data.get("responseData").cloned().unwrap_or(Value::Null)));
    }
    let code = status.get("code").and_then(Value::as_u64).unwrap_or(0);
    let comment =
        status.get("comment").and_then(Value::as_str).unwrap_or("").chars().take(MAX_COMMENT).collect();
    Some(Err((code, comment)))
}

/// The names of the scenes of a `GetSceneList` answer, in the order OBS shows them (OBS numbers
/// them from the bottom of its list).
pub fn scene_names(data: &Value) -> Vec<String> {
    let mut scenes: Vec<(u64, String)> = data
        .get("scenes")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|s| {
                    Some((s.get("sceneIndex")?.as_u64()?, s.get("sceneName")?.as_str()?.to_string()))
                })
                .collect()
        })
        .unwrap_or_default();
    scenes.sort_by(|a, b| b.0.cmp(&a.0));
    scenes.into_iter().map(|(_, name)| name).collect()
}

/// A frame as a client sends it: always masked.
pub fn client_frame(opcode: u8, payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    let mut out = vec![0x80 | opcode];
    match payload.len() {
        n if n < 126 => out.push(0x80 | n as u8),
        n if n <= usize::from(u16::MAX) => {
            out.push(0x80 | 126);
            out.extend((n as u16).to_be_bytes());
        }
        n => {
            out.push(0x80 | 127);
            out.extend((n as u64).to_be_bytes());
        }
    }
    out.extend_from_slice(&mask);
    out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    out
}

/// What a server sent.
#[derive(Debug, PartialEq, Eq)]
pub enum Incoming {
    Text(String),
    Ping(Vec<u8>),
    Close(Option<u16>),
}

/// Reads one message of a server: frames are never masked, and fragments are joined.
pub fn read_message(reader: &mut impl Read) -> io::Result<Incoming> {
    let mut joined: Vec<u8> = Vec::new();
    loop {
        let mut head = [0u8; 2];
        reader.read_exact(&mut head)?;
        let fin = head[0] & 0x80 != 0;
        let opcode = head[0] & 0x0F;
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
        if length > MAX_MESSAGE as u64 || joined.len() as u64 + length > MAX_MESSAGE as u64 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "message too large"));
        }
        if head[1] & 0x80 != 0 {
            let mut mask = [0u8; 4];
            reader.read_exact(&mut mask)?;
        }
        let mut payload = vec![0u8; length as usize];
        reader.read_exact(&mut payload)?;
        match opcode {
            ws::PING => return Ok(Incoming::Ping(payload)),
            ws::PONG => continue,
            ws::CLOSE => {
                let code = payload.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]]));
                return Ok(Incoming::Close(code));
            }
            ws::TEXT | ws::BINARY | 0x0 => {
                joined.extend_from_slice(&payload);
                if fin {
                    let text = String::from_utf8(joined)
                        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "not text"))?;
                    return Ok(Incoming::Text(text));
                }
            }
            _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "unknown frame")),
        }
    }
}

fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0u8; N];
    platform::random(&mut bytes)?;
    Ok(bytes)
}

/// One open connection to the server of OBS.
pub struct Conn {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    next: u64,
    /// When the exchange under way is given up, however the server trickles or floods.
    until: Instant,
}

impl Conn {
    /// Opens the WebSocket, then identifies with the password when OBS wants one.
    pub fn open(settings: &Settings) -> Result<Conn, Failure> {
        let target = settings.target();
        let unreachable = || Failure::Unreachable(target.clone());
        let stream = target
            .to_socket_addrs()
            .map_err(|_| unreachable())?
            .find_map(|a| TcpStream::connect_timeout(&a, CONNECT_TIMEOUT).ok())
            .ok_or_else(unreachable)?;
        stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(|_| unreachable())?;
        stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(|_| unreachable())?;
        let _ = stream.set_nodelay(true);
        let writer = stream.try_clone().map_err(|_| unreachable())?;
        let until = Instant::now() + IO_TIMEOUT;
        let mut conn = Conn { reader: BufReader::new(stream), writer, next: 0, until };
        conn.upgrade(&target).map_err(|_| unreachable())?;
        conn.identify(&settings.password)?;
        Ok(conn)
    }

    fn upgrade(&mut self, target: &str) -> io::Result<()> {
        let key = STANDARD.encode(random::<16>()?);
        let head = format!(
            "GET / HTTP/1.1\r\nHost: {target}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Protocol: {SUBPROTOCOL}\r\n\r\n"
        );
        self.writer.write_all(head.as_bytes())?;
        let answer = ws::read_head(&mut self.reader, self.until)?;
        let accepted = answer.starts_with("HTTP/1.1 101")
            && answer.lines().any(|line| {
                line.split_once(':').is_some_and(|(name, value)| {
                    name.trim().eq_ignore_ascii_case("sec-websocket-accept")
                        && value.trim() == ws::accept_key(&key)
                })
            });
        if accepted { Ok(()) } else { Err(io::Error::new(io::ErrorKind::InvalidData, "refused")) }
    }

    fn send(&mut self, text: &str) -> Result<(), Failure> {
        let mask = random::<4>().map_err(|_| Failure::Lost)?;
        self.writer.write_all(&client_frame(ws::TEXT, text.as_bytes(), mask)).map_err(|_| Failure::Lost)
    }

    fn receive(&mut self) -> Result<Incoming, Failure> {
        loop {
            match read_message(&mut ws::Until::new(&mut self.reader, self.until)) {
                Ok(Incoming::Ping(payload)) => {
                    let mask = random::<4>().map_err(|_| Failure::Lost)?;
                    self.writer
                        .write_all(&client_frame(ws::PONG, &payload, mask))
                        .map_err(|_| Failure::Lost)?;
                }
                Ok(other) => return Ok(other),
                Err(_) => return Err(Failure::Lost),
            }
        }
    }

    fn text(&mut self) -> Result<String, Failure> {
        match self.receive()? {
            Incoming::Text(text) => Ok(text),
            Incoming::Close(Some(CLOSE_AUTHENTICATION_FAILED)) => Err(Failure::WrongPassword),
            _ => Err(Failure::Lost),
        }
    }

    fn identify(&mut self, password: &str) -> Result<(), Failure> {
        let hello = parse_hello(&self.text()?).ok_or(Failure::Lost)?;
        let auth = match hello.authentication {
            Some(_) if password.is_empty() => return Err(Failure::PasswordNeeded),
            Some((challenge, salt)) => Some(auth_string(password, &salt, &challenge)),
            None => None,
        };
        self.send(&identify(auth.as_deref()))?;
        if is_identified(&self.text()?) { Ok(()) } else { Err(Failure::Lost) }
    }

    /// Sends a request and waits for its answer.
    pub fn call(&mut self, kind: &str, data: Option<Value>) -> Result<Value, Failure> {
        self.next += 1;
        self.until = Instant::now() + IO_TIMEOUT;
        let id = self.next.to_string();
        self.send(&request(kind, &id, data))?;
        loop {
            let text = self.text()?;
            match parse_response(&text, &id) {
                Some(Ok(data)) => return Ok(data),
                Some(Err((code, comment))) => {
                    return Err(if code == CODE_NOT_FOUND {
                        Failure::SceneMissing(String::new())
                    } else {
                        Failure::Refused(comment)
                    });
                }
                None => {}
            }
        }
    }
}

/// The connection kept between two presses, the settings, and what was already told.
pub struct Obs {
    settings: Mutex<Settings>,
    /// The connection, when it was last used, and the settings it was opened with.
    conn: Mutex<Option<(Conn, Instant, Settings)>>,
    told: Mutex<Option<String>>,
    waiting: AtomicUsize,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

static GLOBAL: OnceLock<Obs> = OnceLock::new();

/// The one client of the application.
pub fn global() -> &'static Obs {
    GLOBAL.get_or_init(Obs::new)
}

impl Obs {
    pub fn new() -> Obs {
        Obs {
            settings: Mutex::new(Settings::default()),
            conn: Mutex::new(None),
            told: Mutex::new(None),
            waiting: AtomicUsize::new(0),
        }
    }

    /// Takes the address of the preferences and the password of its file; a connection to another
    /// server, or with another password, is let go at the next request. Never waits for a request
    /// under way: the interface calls it.
    pub fn configure(&self, address: &str) {
        self.set(Settings { address: address.to_string(), password: load_password() });
    }

    pub fn set(&self, settings: Settings) {
        let mut current = lock(&self.settings);
        if *current != settings {
            *current = settings;
            *lock(&self.told) = None;
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    fn ask(&self, settings: &Settings, kind: &str, data: Option<Value>) -> Result<Value, Failure> {
        let mut slot = lock(&self.conn);
        if let Some((conn, used, with)) = slot.as_mut()
            && used.elapsed() < KEEP
            && with == settings
        {
            match conn.call(kind, data.clone()) {
                Err(Failure::Lost) => {}
                other => {
                    *used = Instant::now();
                    return other;
                }
            }
        }
        *slot = None;
        let mut conn = Conn::open(settings)?;
        let answer = conn.call(kind, data);
        if !matches!(answer, Err(Failure::Lost)) {
            *slot = Some((conn, Instant::now(), settings.clone()));
        }
        answer
    }

    /// Asks OBS to do `what`, and waits for the answer.
    pub fn perform(&self, what: &Do) -> Result<(), Failure> {
        let (kind, data) = request_for(what);
        self.ask(&self.settings(), kind, data).map(|_| ()).map_err(|failure| match (failure, what) {
            (Failure::SceneMissing(_), Do::Scene(name)) => Failure::SceneMissing(name.clone()),
            (other, _) => other,
        })
    }

    /// The names of the scenes of OBS.
    pub fn scenes(&self) -> Result<Vec<String>, Failure> {
        self.ask(&self.settings(), "GetSceneList", None).map(|data| scene_names(&data))
    }

    /// Whether this failure is a new one for the person, and remembers it.
    fn is_new(&self, failure: &Failure) -> bool {
        let text = failure.text();
        let mut told = lock(&self.told);
        if told.as_deref() == Some(text.as_str()) {
            return false;
        }
        *told = Some(text);
        true
    }

    fn forget_failure(&self) {
        *lock(&self.told) = None;
    }

    /// Runs `what` away from the caller. A failure is passed to `tell` once; it is told again only
    /// after something worked, or after another failure.
    pub fn run(&'static self, what: Do, tell: fn(String)) {
        if self.waiting.fetch_add(1, Ordering::SeqCst) >= MAX_WAITING {
            self.waiting.fetch_sub(1, Ordering::SeqCst);
            return;
        }
        std::thread::spawn(move || {
            let result = self.perform(&what);
            self.waiting.fetch_sub(1, Ordering::SeqCst);
            match result {
                Ok(()) => self.forget_failure(),
                Err(failure) => {
                    if self.is_new(&failure) {
                        tell(failure.text());
                    }
                }
            }
        });
    }
}

impl Default for Obs {
    fn default() -> Self {
        Obs::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::net::TcpListener;

    const PASSWORD: &str = "supersecretpassword";
    const SALT: &str = "lM1GncleQOaCu9lT1yeUZhFYnqhsLLP1G5lAGo3ixaI=";
    const CHALLENGE: &str = "+IxH4CnCiqpX1rM9scsNynZzbOe4KhDeYcTNS3PDaeY=";
    const AUTH: &str = "1Ct943GAT+6YQUUX47Ia/ncufilbe6+oD6lY+5kaCu4=";

    #[test]
    fn the_authentication_string_is_the_one_of_the_protocol_example() {
        assert_eq!(auth_string(PASSWORD, SALT, CHALLENGE), AUTH);
        assert_ne!(auth_string("other", SALT, CHALLENGE), AUTH);
    }

    #[test]
    fn the_hello_of_a_server_with_a_password_is_read() {
        let text = format!(
            r#"{{"op":0,"d":{{"obsWebSocketVersion":"5.1.0","rpcVersion":1,"authentication":{{"challenge":"{CHALLENGE}","salt":"{SALT}"}}}}}}"#
        );
        let hello = parse_hello(&text).expect("hello");
        assert_eq!(hello.authentication, Some((CHALLENGE.into(), SALT.into())));
        let open = parse_hello(r#"{"op":0,"d":{"rpcVersion":1}}"#).expect("hello");
        assert_eq!(open.authentication, None);
        assert!(parse_hello(r#"{"op":2,"d":{}}"#).is_none() && parse_hello("nonsense").is_none());
    }

    #[test]
    fn messages_are_built_as_the_protocol_says() {
        let value = |text: String| serde_json::from_str::<Value>(&text).expect("json");
        let sent = value(identify(Some(AUTH)));
        assert_eq!(sent["op"], 1);
        assert_eq!(sent["d"]["rpcVersion"], 1);
        assert_eq!(sent["d"]["authentication"], AUTH);
        assert_eq!(sent["d"]["eventSubscriptions"], 0);
        assert!(value(identify(None))["d"].get("authentication").is_none());

        let (kind, data) = request_for(&Do::Scene("Interview".into()));
        let sent = value(request(kind, "7", data));
        assert_eq!(sent["op"], 6);
        assert_eq!(sent["d"]["requestType"], "SetCurrentProgramScene");
        assert_eq!(sent["d"]["requestId"], "7");
        assert_eq!(sent["d"]["requestData"]["sceneName"], "Interview");
        assert_eq!(request_for(&Do::ToggleRecording), ("ToggleRecord", None));
        assert_eq!(request_for(&Do::ToggleStreaming), ("ToggleStream", None));
        assert!(value(request("ToggleRecord", "1", None))["d"].get("requestData").is_none());
    }

    #[test]
    fn answers_are_matched_to_their_request() {
        let ok = r#"{"op":7,"d":{"requestType":"GetSceneList","requestId":"3",
            "requestStatus":{"result":true,"code":100},
            "responseData":{"scenes":[{"sceneIndex":0,"sceneName":"Last"},{"sceneIndex":2,"sceneName":"First"},
            {"sceneIndex":1,"sceneName":"Middle"}]}}}"#;
        let data = parse_response(ok, "3").expect("answer").expect("success");
        assert_eq!(scene_names(&data), ["First", "Middle", "Last"]);
        assert!(parse_response(ok, "4").is_none());
        let missing = r#"{"op":7,"d":{"requestId":"5","requestStatus":{"result":false,"code":600,"comment":"No scene was found"}}}"#;
        assert_eq!(parse_response(missing, "5"), Some(Err((600, "No scene was found".into()))));
        assert!(parse_response(r#"{"op":5,"d":{}}"#, "5").is_none());
    }

    #[test]
    fn a_long_comment_of_the_server_is_cut() {
        let long = "é".repeat(100_000);
        let text = json!({ "op": 7, "d": { "requestId": "1",
            "requestStatus": { "result": false, "code": 702, "comment": long } } })
        .to_string();
        let Some(Err((code, comment))) = parse_response(&text, "1") else { panic!("an answer") };
        assert_eq!((code, comment.chars().count()), (702, MAX_COMMENT));
    }

    #[test]
    fn frames_are_masked_and_read_back() {
        let mask = [1, 2, 3, 4];
        let frame = client_frame(ws::TEXT, b"hello", mask);
        let mut reader = io::Cursor::new(frame);
        let read = ws::read_frame(&mut reader, 1024).expect("frame");
        assert_eq!((read.opcode, read.payload.as_slice()), (ws::TEXT, &b"hello"[..]));
        let long = vec![b'a'; 70_000];
        let mut reader = io::Cursor::new(client_frame(ws::TEXT, &long, mask));
        assert_eq!(ws::read_frame(&mut reader, 100_000).expect("frame").payload, long);

        let mut server = io::Cursor::new(ws::encode_frame(ws::TEXT, "bonjour".as_bytes()));
        assert_eq!(read_message(&mut server).expect("message"), Incoming::Text("bonjour".into()));
        let mut closing = io::Cursor::new(ws::encode_frame(ws::CLOSE, &4009u16.to_be_bytes()));
        assert_eq!(read_message(&mut closing).expect("close"), Incoming::Close(Some(4009)));
        let mut pieces = Vec::new();
        pieces.extend([0x01, 3, b'a', b'b', b'c']);
        pieces.extend([0x80, 2, b'd', b'e']);
        assert_eq!(
            read_message(&mut io::Cursor::new(pieces)).expect("joined"),
            Incoming::Text("abcde".into())
        );
    }

    #[test]
    fn the_address_gets_its_port() {
        let target = |a: &str| Settings { address: a.into(), password: String::new() }.target();
        assert_eq!(target(""), "127.0.0.1:4455");
        assert_eq!(target("  "), "127.0.0.1:4455");
        assert_eq!(target("192.168.1.20"), "192.168.1.20:4455");
        assert_eq!(target("192.168.1.20:4456"), "192.168.1.20:4456");
        assert_eq!(target("ws://studio.local:4455/"), "studio.local:4455");
        assert_eq!(target("localhost"), "localhost:4455");
    }

    #[test]
    fn the_password_never_shows_in_a_debug_print() {
        let settings = Settings { address: "127.0.0.1:4455".into(), password: "hunter2".into() };
        assert!(!format!("{settings:?}").contains("hunter2"));
    }

    /// A stand-in for the server of OBS, on a local port, that answers one connection.
    struct FakeObs {
        address: String,
        thread: std::thread::JoinHandle<Vec<Value>>,
    }

    fn fake_obs(password: Option<&'static str>, scenes: &'static [&'static str]) -> FakeObs {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address").to_string();
        let thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept");
            stream.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut writer = stream;
            let mut head = String::new();
            while !head.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut head).expect("head"), 0);
            }
            let key = head
                .lines()
                .find_map(|l| l.strip_prefix("Sec-WebSocket-Key: "))
                .expect("key")
                .trim()
                .to_string();
            assert!(head.contains("Sec-WebSocket-Protocol: obswebsocket.json"));
            writer
                .write_all(
                    format!(
                        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\nSec-WebSocket-Protocol: obswebsocket.json\r\n\r\n",
                        ws::accept_key(&key)
                    )
                    .as_bytes(),
                )
                .expect("upgrade");
            let say = |writer: &mut TcpStream, value: Value| {
                writer.write_all(&ws::encode_frame(ws::TEXT, value.to_string().as_bytes())).expect("send");
            };
            let mut hello = json!({ "obsWebSocketVersion": "5.1.0", "rpcVersion": 1 });
            if password.is_some() {
                hello["authentication"] = json!({ "challenge": CHALLENGE, "salt": SALT });
            }
            say(&mut writer, json!({ "op": 0, "d": hello }));
            let mut seen = Vec::new();
            let Ok(frame) = ws::read_frame(&mut reader, 65_536) else { return seen };
            let identify: Value = serde_json::from_slice(&frame.payload).expect("json");
            if let Some(password) = password
                && identify["d"]["authentication"] != auth_string(password, SALT, CHALLENGE)
            {
                writer.write_all(&ws::encode_frame(ws::CLOSE, &4009u16.to_be_bytes())).expect("close");
                seen.push(identify);
                return seen;
            }
            seen.push(identify);
            say(&mut writer, json!({ "op": 2, "d": { "negotiatedRpcVersion": 1 } }));
            while let Ok(frame) = ws::read_frame(&mut reader, 65_536) {
                if frame.opcode == ws::CLOSE {
                    break;
                }
                let asked: Value = serde_json::from_slice(&frame.payload).expect("json");
                let id = asked["d"]["requestId"].clone();
                let kind = asked["d"]["requestType"].as_str().unwrap_or("").to_string();
                let status = |result: bool, code: u64| json!({ "result": result, "code": code });
                let answer = match kind.as_str() {
                    "GetSceneList" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "scenes": scenes.iter().enumerate()
                            .map(|(i, n)| json!({ "sceneIndex": scenes.len() - 1 - i, "sceneName": n }))
                            .collect::<Vec<_>>() } }),
                    "SetCurrentProgramScene"
                        if !scenes
                            .contains(&asked["d"]["requestData"]["sceneName"].as_str().unwrap_or("")) =>
                    {
                        json!({ "requestId": id, "requestStatus":
                            { "result": false, "code": 600, "comment": "No scene was found" } })
                    }
                    _ => json!({ "requestId": id, "requestStatus": status(true, 100) }),
                };
                seen.push(asked);
                say(&mut writer, json!({ "op": 7, "d": answer }));
            }
            seen
        });
        FakeObs { address, thread }
    }

    fn settings(address: &str, password: &str) -> Settings {
        Settings { address: address.into(), password: password.into() }
    }

    #[test]
    fn a_scene_is_switched_and_the_connection_is_kept() {
        let server = fake_obs(Some(PASSWORD), &["Intro", "Interview"]);
        let obs = Obs::new();
        obs.set(settings(&server.address, PASSWORD));
        assert_eq!(obs.perform(&Do::Scene("Interview".into())), Ok(()));
        assert_eq!(obs.perform(&Do::ToggleRecording), Ok(()));
        assert_eq!(obs.scenes(), Ok(vec!["Intro".to_string(), "Interview".to_string()]));
        drop(obs);
        let seen = server.thread.join().expect("server");
        assert_eq!(seen[0]["d"]["authentication"], auth_string(PASSWORD, SALT, CHALLENGE));
        assert_eq!(seen[1]["d"]["requestType"], "SetCurrentProgramScene");
        assert_eq!(seen[1]["d"]["requestData"]["sceneName"], "Interview");
        assert_eq!(seen[2]["d"]["requestType"], "ToggleRecord");
        assert_eq!(seen.len(), 4, "one connection served the three requests");
    }

    #[test]
    fn a_missing_scene_and_a_wrong_password_are_told_apart() {
        let server = fake_obs(None, &["Intro"]);
        let obs = Obs::new();
        obs.set(settings(&server.address, ""));
        assert_eq!(obs.perform(&Do::Scene("Nope".into())), Err(Failure::SceneMissing("Nope".into())));
        drop(obs);
        let _ = server.thread.join();

        let server = fake_obs(Some(PASSWORD), &[]);
        let obs = Obs::new();
        obs.set(settings(&server.address, "wrong"));
        assert_eq!(obs.perform(&Do::ToggleStreaming), Err(Failure::WrongPassword));
        let _ = server.thread.join();

        let server = fake_obs(Some(PASSWORD), &[]);
        let obs = Obs::new();
        obs.set(settings(&server.address, ""));
        assert_eq!(obs.perform(&Do::ToggleStreaming), Err(Failure::PasswordNeeded));
        let _ = server.thread.join();
    }

    #[test]
    fn a_closed_obs_is_said_with_the_address() {
        let free = TcpListener::bind("127.0.0.1:0").expect("bind").local_addr().expect("address").to_string();
        let obs = Obs::new();
        obs.set(settings(&free, ""));
        assert_eq!(obs.perform(&Do::ToggleRecording), Err(Failure::Unreachable(free.clone())));
        assert!(Failure::Unreachable(free.clone()).text().contains(&free));
    }

    /// A server that answers the handshake, then sends events forever instead of the answer.
    fn flooding_obs() -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address").to_string();
        let thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept");
            stream.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut writer = stream;
            let mut head = String::new();
            while !head.ends_with("\r\n\r\n") {
                if reader.read_line(&mut head).unwrap_or(0) == 0 {
                    return;
                }
            }
            let key = head
                .lines()
                .find_map(|l| l.strip_prefix("Sec-WebSocket-Key: "))
                .unwrap_or("")
                .trim()
                .to_string();
            let upgrade = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                ws::accept_key(&key)
            );
            let say = |writer: &mut TcpStream, value: Value| {
                writer.write_all(&ws::encode_frame(ws::TEXT, value.to_string().as_bytes()))
            };
            let _ = writer.write_all(upgrade.as_bytes());
            let _ = say(&mut writer, json!({ "op": 0, "d": { "rpcVersion": 1 } }));
            let _ = ws::read_frame(&mut reader, 65_536);
            let _ = say(&mut writer, json!({ "op": 2, "d": { "negotiatedRpcVersion": 1 } }));
            let _ = ws::read_frame(&mut reader, 65_536);
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(15)
                && say(&mut writer, json!({ "op": 5, "d": { "eventType": "Noise" } })).is_ok()
            {
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        (address, thread)
    }

    #[test]
    fn a_server_that_floods_instead_of_answering_cannot_hold_a_press() {
        let (address, server) = flooding_obs();
        let obs = Obs::new();
        obs.set(settings(&address, ""));
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(obs.perform(&Do::ToggleRecording));
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)), Ok(Err(Failure::Lost)));
        let _ = server.join();
    }

    #[test]
    fn changing_the_settings_does_not_wait_for_a_press() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address").to_string();
        let silent = std::thread::spawn(move || {
            let held = listener.accept();
            std::thread::sleep(Duration::from_secs(6));
            drop(held);
        });
        let obs = std::sync::Arc::new(Obs::new());
        obs.set(settings(&address, ""));
        let pressing = obs.clone();
        let press = std::thread::spawn(move || pressing.perform(&Do::ToggleRecording));
        std::thread::sleep(Duration::from_millis(300));
        let start = Instant::now();
        obs.set(settings("127.0.0.1:1", ""));
        assert!(start.elapsed() < Duration::from_secs(1));
        assert_eq!(press.join().expect("press"), Err(Failure::Unreachable(address)));
        let _ = silent.join();
    }

    #[test]
    fn a_failure_is_told_once_until_something_works() {
        let obs = Obs::new();
        let closed = Failure::Unreachable("127.0.0.1:4455".into());
        assert!(obs.is_new(&closed));
        assert!(!obs.is_new(&closed));
        assert!(obs.is_new(&Failure::WrongPassword));
        obs.forget_failure();
        assert!(obs.is_new(&Failure::WrongPassword));
    }
}
