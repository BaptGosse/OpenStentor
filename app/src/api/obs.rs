//! Talks to OBS Studio through its WebSocket server (obs-websocket 5, the one built into OBS 28
//! and later), so that a pad can switch the scene or start and stop the recording or the stream.
//!
//! The client is small on purpose: the handshake of the WebSocket, text frames, and the few
//! messages of the protocol that are needed (`Hello`, `Identify`, `Identified`, requests, their
//! answers and events). It connects when an action runs, with a short timeout, and keeps the
//! connection for the next presses. A second connection, the [`Feed`], stays open while the person
//! controls OBS and keeps a small [`State`] up to date from the events of OBS. The password is kept
//! in a file readable by the user only, like the access token, and is never written to a log or to
//! an error.

use std::io::{self, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};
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
const CODE_STUDIO_OFF: u64 = 506;
/// `InvalidResourceState`: for the replay buffer, that it is not turned on in OBS.
const CODE_BAD_STATE: u64 = 604;
/// Event categories the feed listens to: General (1), Scenes (4), Inputs (8), Outputs (64) and Ui (1024).
pub const SUBSCRIPTIONS: u64 = 1 | (1 << 2) | (1 << 3) | (1 << 6) | (1 << 10);
/// The silence after which the feed asks OBS something, to know whether it is still there.
const FEED_IDLE: Duration = Duration::from_secs(20);
const FEED_BACKOFF_FIRST: Duration = Duration::from_secs(1);
const FEED_BACKOFF_LAST: Duration = Duration::from_secs(15);
const MAX_INPUTS: usize = 64;
const MAX_EVENTS: usize = 256;
/// The range of `SetInputVolume` in decibels.
pub const VOLUME_MIN_DB: f64 = -100.0;
pub const VOLUME_MAX_DB: f64 = 26.0;

/// What a binding does to something that is on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Toggle {
    On,
    Off,
    #[default]
    Flip,
}

/// How a scene change is made: the transition chosen in OBS, or a cut or a fade of `duration_ms`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transition {
    /// OpenStentor chooses the transition. Otherwise the one chosen in OBS is left alone.
    pub own: bool,
    pub fade: bool,
    pub duration_ms: u32,
}

impl Default for Transition {
    fn default() -> Self {
        Transition { own: false, fade: false, duration_ms: 300 }
    }
}

/// What a pad asks OBS to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Puts the scene on air, whatever the mode.
    Scene(String),
    ToggleRecording,
    ToggleStreaming,
    /// A pad of the switcher: on air in the normal mode, in preview in studio mode.
    Switch(String),
    /// Takes the preview on air with the transition chosen.
    Take,
    /// Takes the preview on air with a cut, whatever the transition chosen.
    Cut,
    /// Puts the scene on air with a fade, whatever the transition chosen.
    Fade(String),
    /// Restarts a media source, or stops it when it is playing.
    MediaToggle(String),
    /// Turns studio mode on or off.
    Studio(bool),
    Source {
        scene: String,
        source: String,
        show: Toggle,
    },
    Mute {
        input: String,
        mute: Toggle,
    },
    SaveReplay,
    Screenshot,
    VirtualCam,
    Volume {
        input: String,
        db: f64,
    },
}

/// Where a connection to OBS stands, for the person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Link {
    #[default]
    Off,
    Connecting,
    Connected,
    Down(Failure),
}

/// An input of OBS with what is known of its audio.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub muted: bool,
    pub volume_db: Option<f64>,
}

/// What OBS is doing, kept up to date from its events.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub link: Link,
    /// The scenes in the order OBS shows them to the person.
    pub scenes: Vec<String>,
    pub program: Option<String>,
    pub preview: Option<String>,
    pub studio: bool,
    pub recording: bool,
    pub streaming: bool,
    pub inputs: Vec<Input>,
}

fn text_of<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key).and_then(Value::as_str)
}

impl State {
    fn input_mut(&mut self, name: &str) -> Option<&mut Input> {
        self.inputs.iter_mut().find(|i| i.name == name)
    }

    /// Takes an event of OBS into account; true when something changed.
    pub fn apply_event(&mut self, kind: &str, data: &Value) -> bool {
        let before = self.clone();
        match kind {
            "CurrentProgramSceneChanged" => self.program = text_of(data, "sceneName").map(str::to_string),
            "CurrentPreviewSceneChanged" => self.preview = text_of(data, "sceneName").map(str::to_string),
            "StudioModeStateChanged" => {
                self.studio = data.get("studioModeEnabled").and_then(Value::as_bool).unwrap_or(false);
                if !self.studio {
                    self.preview = None;
                }
            }
            "SceneListChanged" => self.scenes = scene_names(data),
            "InputMuteStateChanged" => {
                let muted = data.get("inputMuted").and_then(Value::as_bool).unwrap_or(false);
                if let Some(input) = text_of(data, "inputName").and_then(|n| self.input_mut(n)) {
                    input.muted = muted;
                }
            }
            "InputVolumeChanged" => {
                let db = data.get("inputVolumeDb").and_then(Value::as_f64);
                if let Some(input) = text_of(data, "inputName").and_then(|n| self.input_mut(n)) {
                    input.volume_db = db;
                }
            }
            "InputCreated" => {
                if let Some(name) = text_of(data, "inputName")
                    && self.input_mut(name).is_none()
                    && self.inputs.len() < MAX_INPUTS
                {
                    self.inputs.push(Input { name: name.to_string(), muted: false, volume_db: None });
                }
            }
            "InputRemoved" => {
                if let Some(name) = text_of(data, "inputName") {
                    self.inputs.retain(|i| i.name != name);
                }
            }
            "InputNameChanged" => {
                if let (Some(old), Some(new)) = (text_of(data, "oldInputName"), text_of(data, "inputName"))
                    && let Some(input) = self.input_mut(old)
                {
                    input.name = new.to_string();
                }
            }
            "RecordStateChanged" => {
                self.recording = data.get("outputActive").and_then(Value::as_bool).unwrap_or(false)
            }
            "StreamStateChanged" => {
                self.streaming = data.get("outputActive").and_then(Value::as_bool).unwrap_or(false)
            }
            _ => {}
        }
        *self != before
    }

    /// The scene list with the scene on air and the one in preview, from `GetSceneList`.
    pub fn apply_scene_list(&mut self, data: &Value) {
        self.scenes = scene_names(data);
        self.program = text_of(data, "currentProgramSceneName").map(str::to_string);
        self.preview = text_of(data, "currentPreviewSceneName").map(str::to_string);
    }
}

/// The names of the inputs of a `GetInputList` answer.
pub fn input_names(data: &Value) -> Vec<String> {
    let Some(list) = data.get("inputs").and_then(Value::as_array) else { return Vec::new() };
    list.iter().filter_map(|i| text_of(i, "inputName")).map(str::to_string).take(MAX_INPUTS).collect()
}

/// The name of the cut or of the fade among the transitions of `GetSceneTransitionList`, by their
/// kind, since the names follow the language of OBS.
pub fn transition_name(list: &Value, fade: bool) -> Option<String> {
    let (kind, fallback) = if fade { ("fade_transition", "Fade") } else { ("cut_transition", "Cut") };
    let all = list.get("transitions")?.as_array()?;
    let named = |wanted: &dyn Fn(&Value) -> bool| {
        all.iter().find(|t| wanted(t)).and_then(|t| text_of(t, "transitionName")).map(str::to_string)
    };
    named(&|t| text_of(t, "transitionKind") == Some(kind))
        .or_else(|| named(&|t| text_of(t, "transitionName") == Some(fallback)))
}

/// What a pad of the switcher does: the scene goes on air, or in preview in studio mode.
pub fn switch_request(studio: bool, scene: &str) -> (&'static str, Option<Value>) {
    let kind = if studio { "SetCurrentPreviewScene" } else { "SetCurrentProgramScene" };
    (kind, Some(json!({ "sceneName": scene })))
}

/// A volume in decibels as OBS takes it: nothing below its floor, nothing above its ceiling.
pub fn volume_for_obs(db: f64) -> f64 {
    if db.is_nan() { VOLUME_MIN_DB } else { db.clamp(VOLUME_MIN_DB, VOLUME_MAX_DB) }
}

/// The folder where the screenshots go: the pictures of the person, or their home folder.
pub fn pictures_dir() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    std::env::var_os("XDG_PICTURES_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home.clone().map(|h| h.join("Pictures")).filter(|p| p.is_dir()))
        .or(home)
        .unwrap_or_else(std::env::temp_dir)
}

/// The file of a screenshot taken at `stamp` (`2026-12-18 21.04.05`).
pub fn screenshot_file(dir: &std::path::Path, stamp: &str) -> PathBuf {
    dir.join(format!("OBS {stamp}.png"))
}

/// Why OBS could not be asked, in words the person reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    Unreachable(String),
    PasswordNeeded,
    WrongPassword,
    SceneMissing(String),
    SourceMissing(String),
    StudioOff,
    /// The thing asked for is not in a state that allows it; the comment of OBS says why.
    BadState(String),
    ReplayOff,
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
                tr!("OBS asks for a password. Enter it on the OBS page.")
            }
            Failure::WrongPassword => {
                tr!("OBS refused the password. Check it on the OBS page.")
            }
            Failure::SceneMissing(scene) => {
                tr!("OBS has no scene called “{scene}”.", scene = scene)
            }
            Failure::SourceMissing(name) => {
                tr!("OBS has no source called “{name}” there.", name = name)
            }
            Failure::StudioOff => tr!("Studio mode is off in OBS. Turn it on to use the Take pad."),
            Failure::ReplayOff => {
                tr!(
                    "The replay buffer is off in OBS. Turn it on in OBS, Settings, Output, Replay Buffer, then start it."
                )
            }
            Failure::BadState(why) if why.is_empty() => tr!("OBS refused the request."),
            Failure::BadState(why) => tr!("OBS refused the request: {why}", why = why),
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

/// The `Identify` message; `events` is the `eventSubscriptions` bitmask, 0 for none.
pub fn identify(authentication: Option<&str>, events: u64) -> String {
    let mut data = json!({ "rpcVersion": RPC_VERSION, "eventSubscriptions": events });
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
/// The one request that does `what`, for what one request does.
pub fn request_for(what: &Do) -> Option<(&'static str, Option<Value>)> {
    Some(match what {
        Do::Scene(name) => ("SetCurrentProgramScene", Some(json!({ "sceneName": name }))),
        Do::ToggleRecording => ("ToggleRecord", None),
        Do::ToggleStreaming => ("ToggleStream", None),
        Do::SaveReplay => ("SaveReplayBuffer", None),
        Do::VirtualCam => ("ToggleVirtualCam", None),
        Do::Studio(on) => ("SetStudioModeEnabled", Some(json!({ "studioModeEnabled": on }))),
        _ => return None,
    })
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

/// The type and the data of an event (`op` 5); `None` for any other message.
pub fn parse_event(text: &str) -> Option<(String, Value)> {
    let message: Value = serde_json::from_str(text).ok()?;
    if message.get("op")?.as_u64()? != 5 {
        return None;
    }
    let data = message.get("d")?;
    Some((
        data.get("eventType")?.as_str()?.to_string(),
        data.get("eventData").cloned().unwrap_or(Value::Null),
    ))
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
    scenes.sort_by_key(|s| std::cmp::Reverse(s.0));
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
    /// Events that arrived while an answer was awaited.
    events: Vec<String>,
}

impl Conn {
    /// Opens the WebSocket, then identifies with the password when OBS wants one.
    pub fn open(settings: &Settings) -> Result<Conn, Failure> {
        Conn::open_for(settings, 0)
    }

    /// [`Conn::open`], asking OBS for the events of the categories in the bitmask `events`.
    pub fn open_for(settings: &Settings, events: u64) -> Result<Conn, Failure> {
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
        let mut conn = Conn { reader: BufReader::new(stream), writer, next: 0, until, events: Vec::new() };
        conn.upgrade(&target).map_err(|_| unreachable())?;
        conn.identify(&settings.password, events)?;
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

    fn identify(&mut self, password: &str, events: u64) -> Result<(), Failure> {
        let hello = parse_hello(&self.text()?).ok_or(Failure::Lost)?;
        let auth = match hello.authentication {
            Some(_) if password.is_empty() => return Err(Failure::PasswordNeeded),
            Some((challenge, salt)) => Some(auth_string(password, &salt, &challenge)),
            None => None,
        };
        self.send(&identify(auth.as_deref(), events))?;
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
                    return Err(match code {
                        CODE_NOT_FOUND => Failure::SceneMissing(String::new()),
                        CODE_STUDIO_OFF => Failure::StudioOff,
                        CODE_BAD_STATE => Failure::BadState(comment),
                        _ => Failure::Refused(comment),
                    });
                }
                None => {
                    if parse_event(&text).is_some() && self.events.len() < MAX_EVENTS {
                        self.events.push(text);
                    }
                }
            }
        }
    }

    /// The events that came in while requests were answered, oldest first.
    pub fn take_events(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }

    /// Closes both directions; a thread waiting on this connection wakes up.
    pub fn close(&self) {
        let _ = self.writer.shutdown(std::net::Shutdown::Both);
    }

    fn socket(&self) -> io::Result<TcpStream> {
        self.writer.try_clone()
    }

    /// The next message, or `None` when nothing came for `wait`.
    fn receive_within(&mut self, wait: Duration) -> Result<Option<String>, Failure> {
        let _ = self.writer.set_read_timeout(Some(wait));
        loop {
            match read_message(&mut self.reader) {
                Ok(Incoming::Text(text)) => return Ok(Some(text)),
                Ok(Incoming::Ping(payload)) => {
                    let mask = random::<4>().map_err(|_| Failure::Lost)?;
                    self.writer
                        .write_all(&client_frame(ws::PONG, &payload, mask))
                        .map_err(|_| Failure::Lost)?;
                }
                Ok(Incoming::Close(_)) => return Err(Failure::Lost),
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                    return Ok(None);
                }
                Err(_) => return Err(Failure::Lost),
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
    transition: Mutex<Transition>,
    /// The transition of OBS that a forced cut or fade replaced, then the one that replaced it.
    replaced: Mutex<Option<(String, String)>>,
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
            transition: Mutex::new(Transition::default()),
            replaced: Mutex::new(None),
        }
    }

    /// The transition the switcher uses when a scene goes on air.
    pub fn set_transition(&self, transition: Transition) {
        *lock(&self.transition) = transition;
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
        let settings = self.settings();
        self.carry_out(&settings, what).map_err(|failure| match (failure, what) {
            (Failure::SceneMissing(_), Do::Scene(name) | Do::Switch(name) | Do::Fade(name)) => {
                Failure::SceneMissing(name.clone())
            }
            (Failure::SceneMissing(_), Do::Source { source, .. }) => Failure::SourceMissing(source.clone()),
            (
                Failure::SceneMissing(_),
                Do::Mute { input, .. } | Do::Volume { input, .. } | Do::MediaToggle(input),
            ) => Failure::SourceMissing(input.clone()),
            (Failure::BadState(_), Do::SaveReplay) => Failure::ReplayOff,
            (other, _) => other,
        })
    }

    fn carry_out(&self, settings: &Settings, what: &Do) -> Result<(), Failure> {
        match what {
            Do::Scene(_)
            | Do::ToggleRecording
            | Do::ToggleStreaming
            | Do::SaveReplay
            | Do::VirtualCam
            | Do::Studio(_) => {
                let (kind, data) = request_for(what).ok_or(Failure::Lost)?;
                self.ask(settings, kind, data).map(|_| ())
            }
            Do::Switch(scene) => {
                let studio = self
                    .ask(settings, "GetStudioModeEnabled", None)?
                    .get("studioModeEnabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if !studio {
                    self.prepare_transition(settings);
                }
                let (kind, data) = switch_request(studio, scene);
                self.ask(settings, kind, data).map(|_| ())
            }
            Do::Take => {
                self.prepare_transition(settings);
                self.ask(settings, "TriggerStudioModeTransition", None).map(|_| ())
            }
            Do::Cut => {
                self.force_transition(settings, false);
                self.ask(settings, "TriggerStudioModeTransition", None).map(|_| ())
            }
            Do::Fade(scene) => {
                self.force_transition(settings, true);
                self.ask(settings, "SetCurrentProgramScene", Some(json!({ "sceneName": scene }))).map(|_| ())
            }
            Do::MediaToggle(input) => {
                let status =
                    self.ask(settings, "GetMediaInputStatus", Some(json!({ "inputName": input })))?;
                let playing = text_of(&status, "mediaState") == Some("OBS_MEDIA_STATE_PLAYING");
                let action = if playing {
                    "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_STOP"
                } else {
                    "OBS_WEBSOCKET_MEDIA_INPUT_ACTION_RESTART"
                };
                self.ask(
                    settings,
                    "TriggerMediaInputAction",
                    Some(json!({ "inputName": input, "mediaAction": action })),
                )
                .map(|_| ())
            }
            Do::Source { scene, source, show } => {
                let found = self.ask(
                    settings,
                    "GetSceneItemId",
                    Some(json!({ "sceneName": scene, "sourceName": source })),
                )?;
                let id = found.get("sceneItemId").and_then(Value::as_u64).ok_or(Failure::Lost)?;
                let enabled = match show {
                    Toggle::On => true,
                    Toggle::Off => false,
                    Toggle::Flip => {
                        let now = self.ask(
                            settings,
                            "GetSceneItemEnabled",
                            Some(json!({ "sceneName": scene, "sceneItemId": id })),
                        )?;
                        !now.get("sceneItemEnabled").and_then(Value::as_bool).unwrap_or(false)
                    }
                };
                self.ask(
                    settings,
                    "SetSceneItemEnabled",
                    Some(json!({ "sceneName": scene, "sceneItemId": id, "sceneItemEnabled": enabled })),
                )
                .map(|_| ())
            }
            Do::Mute { input, mute: Toggle::Flip } => {
                self.ask(settings, "ToggleInputMute", Some(json!({ "inputName": input }))).map(|_| ())
            }
            Do::Mute { input, mute } => self
                .ask(
                    settings,
                    "SetInputMute",
                    Some(json!({ "inputName": input, "inputMuted": *mute == Toggle::On })),
                )
                .map(|_| ()),
            Do::Screenshot => {
                let answer = self.ask(settings, "GetCurrentProgramScene", None)?;
                let scene = text_of(&answer, "currentProgramSceneName")
                    .or_else(|| text_of(&answer, "sceneName"))
                    .ok_or(Failure::Lost)?
                    .to_string();
                let stamp = jiff::Zoned::now().strftime("%Y-%m-%d %H.%M.%S").to_string();
                let file = screenshot_file(&pictures_dir(), &stamp);
                self.ask(
                    settings,
                    "SaveSourceScreenshot",
                    Some(json!({
                        "sourceName": scene,
                        "imageFormat": "png",
                        "imageFilePath": file.to_string_lossy(),
                    })),
                )
                .map(|_| ())
            }
            Do::Volume { input, db } => self
                .ask(
                    settings,
                    "SetInputVolume",
                    Some(json!({ "inputName": input, "inputVolumeDb": volume_for_obs(*db) })),
                )
                .map(|_| ()),
        }
    }

    /// Chooses the transition of the switcher before a scene goes on air. OBS refusing it does not
    /// stop the scene from changing.
    fn prepare_transition(&self, settings: &Settings) {
        let transition = *lock(&self.transition);
        let replaced = lock(&self.replaced).take();
        if transition.own {
            self.use_transition(settings, transition);
        } else if let Some((before, forced)) = replaced
            && let Ok(list) = self.ask(settings, "GetSceneTransitionList", None)
            && text_of(&list, "currentSceneTransitionName") == Some(forced.as_str())
        {
            let _ =
                self.ask(settings, "SetCurrentSceneTransition", Some(json!({ "transitionName": before })));
        }
    }

    /// A cut or a fade for this change only: the transition chosen in OBS comes back at the next one.
    fn force_transition(&self, settings: &Settings, fade: bool) {
        let transition = *lock(&self.transition);
        let changed = self.use_transition(settings, Transition { fade, ..transition });
        if let (false, Some((before, now))) = (transition.own, changed) {
            let mut replaced = lock(&self.replaced);
            let first = replaced.take().filter(|(_, forced)| *forced == before).map(|(first, _)| first);
            *replaced = Some((first.unwrap_or(before), now));
        }
    }

    /// Makes OBS use the cut or the fade. Returns its transition before and now, when that changed it.
    fn use_transition(&self, settings: &Settings, transition: Transition) -> Option<(String, String)> {
        let list = self.ask(settings, "GetSceneTransitionList", None).ok()?;
        let name = transition_name(&list, transition.fade)?;
        let before = text_of(&list, "currentSceneTransitionName").unwrap_or_default().to_string();
        if before != name {
            let _ = self.ask(settings, "SetCurrentSceneTransition", Some(json!({ "transitionName": name })));
        }
        if transition.own && transition.fade {
            let ms = transition.duration_ms.clamp(50, 20_000);
            let _ = self.ask(
                settings,
                "SetCurrentSceneTransitionDuration",
                Some(json!({ "transitionDuration": ms })),
            );
        }
        (before != name && !before.is_empty()).then_some((before, name))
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

/// Something told whenever the state of OBS changes; it must be quick and never block.
pub type Listener = Arc<dyn Fn(&State) + Send + Sync>;

/// The state of OBS shared between the feed that updates it and whoever reads it.
#[derive(Default)]
pub struct Live {
    state: Mutex<State>,
    listeners: Mutex<Vec<(u64, Listener)>>,
    next: AtomicU64,
}

static LIVE: OnceLock<Arc<Live>> = OnceLock::new();

/// The state of the application.
pub fn live() -> &'static Arc<Live> {
    LIVE.get_or_init(|| Arc::new(Live::default()))
}

impl Live {
    pub fn state(&self) -> State {
        lock(&self.state).clone()
    }

    /// Calls `listener` with the new state at each change, until [`Live::unwatch`].
    pub fn watch(&self, listener: Listener) -> u64 {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        lock(&self.listeners).push((id, listener));
        id
    }

    pub fn unwatch(&self, id: u64) {
        lock(&self.listeners).retain(|(i, _)| *i != id);
    }

    /// Changes the state; the listeners hear of it when `change` says something changed.
    pub fn update(&self, change: impl FnOnce(&mut State) -> bool) {
        let snapshot = {
            let mut state = lock(&self.state);
            change(&mut state).then(|| state.clone())
        };
        if let Some(state) = snapshot {
            let listeners: Vec<Listener> = lock(&self.listeners).iter().map(|(_, l)| l.clone()).collect();
            for listener in listeners {
                listener(&state);
            }
        }
    }

    fn set_link(&self, link: Link) {
        self.update(|s| {
            let changed = s.link != link;
            s.link = link;
            changed
        });
    }

    /// Forgets what was known, as when OBS goes away.
    fn forget(&self, link: Link) {
        self.update(|s| {
            let fresh = State { link, ..State::default() };
            let changed = *s != fresh;
            *s = fresh;
            changed
        });
    }
}

/// Reads the whole state of OBS with requests, once the connection is identified.
fn load(conn: &mut Conn) -> Result<State, Failure> {
    let mut state = State { link: Link::Connected, ..State::default() };
    state.apply_scene_list(&conn.call("GetSceneList", None)?);
    state.studio = conn
        .call("GetStudioModeEnabled", None)?
        .get("studioModeEnabled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !state.studio {
        state.preview = None;
    }
    let active = |data: &Value| data.get("outputActive").and_then(Value::as_bool).unwrap_or(false);
    state.recording = active(&conn.call("GetRecordStatus", None)?);
    state.streaming = active(&conn.call("GetStreamStatus", None)?);
    for name in input_names(&conn.call("GetInputList", None)?) {
        let named = || Some(json!({ "inputName": name }));
        let muted = conn
            .call("GetInputMute", named())
            .ok()
            .and_then(|d| d.get("inputMuted").and_then(Value::as_bool))
            .unwrap_or(false);
        let volume_db = conn
            .call("GetInputVolume", named())
            .ok()
            .and_then(|d| d.get("inputVolumeDb").and_then(Value::as_f64));
        state.inputs.push(Input { name, muted, volume_db });
    }
    Ok(state)
}

/// Waits for `delay`, or until `stop` is set.
fn pause(delay: Duration, stop: &AtomicBool) {
    let end = Instant::now() + delay;
    while !stop.load(Ordering::Relaxed) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Follows one connection until it breaks or `stop` is set.
fn follow(conn: &mut Conn, live: &Live, stop: &AtomicBool) -> Failure {
    let first = match load(conn) {
        Ok(state) => state,
        Err(failure) => return failure,
    };
    live.update(|s| {
        *s = first;
        true
    });
    let mut silent = 0;
    loop {
        for text in conn.take_events() {
            if let Some((kind, data)) = parse_event(&text) {
                live.update(|s| s.apply_event(&kind, &data));
            }
        }
        if stop.load(Ordering::Relaxed) {
            return Failure::Lost;
        }
        match conn.receive_within(FEED_IDLE) {
            Ok(Some(text)) => {
                silent = 0;
                if let Some((kind, data)) = parse_event(&text) {
                    live.update(|s| s.apply_event(&kind, &data));
                }
            }
            Ok(None) if silent == 0 => {
                silent = 1;
                conn.next += 1;
                let id = conn.next.to_string();
                if conn.send(&request("GetVersion", &id, None)).is_err() {
                    return Failure::Lost;
                }
            }
            Ok(None) | Err(_) => return Failure::Lost,
        }
    }
}

/// A connection kept open to learn what OBS does, which comes back when OBS comes back.
pub struct Feed {
    stop: Arc<AtomicBool>,
    socket: Arc<Mutex<Option<TcpStream>>>,
    thread: Option<JoinHandle<()>>,
}

impl Feed {
    /// Starts on its own thread; the interface never waits for it.
    pub fn start(settings: Settings, live: Arc<Live>) -> Feed {
        let stop = Arc::new(AtomicBool::new(false));
        let socket: Arc<Mutex<Option<TcpStream>>> = Arc::default();
        let (flag, slot) = (stop.clone(), socket.clone());
        let thread = std::thread::spawn(move || {
            let mut delay = FEED_BACKOFF_FIRST;
            while !flag.load(Ordering::Relaxed) {
                live.set_link(Link::Connecting);
                let down = match Conn::open_for(&settings, SUBSCRIPTIONS) {
                    Ok(mut conn) => {
                        *lock(&slot) = conn.socket().ok();
                        delay = FEED_BACKOFF_FIRST;
                        let failure = if flag.load(Ordering::Relaxed) {
                            Failure::Lost
                        } else {
                            follow(&mut conn, &live, &flag)
                        };
                        conn.close();
                        *lock(&slot) = None;
                        failure
                    }
                    Err(failure) => failure,
                };
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                live.forget(Link::Down(down));
                pause(delay, &flag);
                delay = (delay * 2).min(FEED_BACKOFF_LAST);
            }
            live.forget(Link::Off);
        });
        Feed { stop, socket, thread: Some(thread) }
    }

    /// Stops it and waits for its thread.
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(socket) = lock(&self.socket).as_ref() {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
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
        let sent = value(identify(Some(AUTH), 0));
        assert_eq!(sent["op"], 1);
        assert_eq!(sent["d"]["rpcVersion"], 1);
        assert_eq!(sent["d"]["authentication"], AUTH);
        assert_eq!(sent["d"]["eventSubscriptions"], 0);
        assert!(value(identify(None, 0))["d"].get("authentication").is_none());
        assert_eq!(value(identify(None, SUBSCRIPTIONS))["d"]["eventSubscriptions"], 1101);

        let (kind, data) = request_for(&Do::Scene("Interview".into())).expect("request");
        let sent = value(request(kind, "7", data));
        assert_eq!(sent["op"], 6);
        assert_eq!(sent["d"]["requestType"], "SetCurrentProgramScene");
        assert_eq!(sent["d"]["requestId"], "7");
        assert_eq!(sent["d"]["requestData"]["sceneName"], "Interview");
        assert_eq!(request_for(&Do::ToggleRecording), Some(("ToggleRecord", None)));
        assert_eq!(request_for(&Do::ToggleStreaming), Some(("ToggleStream", None)));
        assert_eq!(request_for(&Do::SaveReplay), Some(("SaveReplayBuffer", None)));
        assert_eq!(request_for(&Do::VirtualCam), Some(("ToggleVirtualCam", None)));
        assert_eq!(request_for(&Do::Take), None);
        assert_eq!(
            request_for(&Do::Studio(true)),
            Some(("SetStudioModeEnabled", Some(json!({ "studioModeEnabled": true }))))
        );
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
        fake_obs_with(password, scenes, false, Vec::new())
    }

    /// Like [`fake_obs`], with the studio mode on or off and events sent while the state is read
    /// (the first) and once it is read (the others).
    fn fake_obs_with(
        password: Option<&'static str>,
        scenes: &'static [&'static str],
        studio: bool,
        events: Vec<Value>,
    ) -> FakeObs {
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
            let mut events = events.into_iter();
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
                        "responseData": { "currentProgramSceneName": scenes.first().copied().unwrap_or(""),
                            "scenes": scenes.iter().enumerate()
                            .map(|(i, n)| json!({ "sceneIndex": scenes.len() - 1 - i, "sceneName": n }))
                            .collect::<Vec<_>>() } }),
                    "SetCurrentProgramScene"
                        if !scenes
                            .contains(&asked["d"]["requestData"]["sceneName"].as_str().unwrap_or("")) =>
                    {
                        json!({ "requestId": id, "requestStatus":
                            { "result": false, "code": 600, "comment": "No scene was found" } })
                    }
                    "GetStudioModeEnabled" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "studioModeEnabled": studio } }),
                    "GetRecordStatus" | "GetStreamStatus" => json!({ "requestId": id,
                        "requestStatus": status(true, 100), "responseData": { "outputActive": false } }),
                    "GetInputList" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "inputs": [{ "inputName": "Mic/Aux", "inputKind": "x" }] } }),
                    "GetInputMute" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "inputMuted": false } }),
                    "GetInputVolume" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "inputVolumeDb": -6.0, "inputVolumeMul": 0.5 } }),
                    "GetSceneTransitionList" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "currentSceneTransitionName": "Cut", "transitions": [
                            { "transitionName": "Fondu", "transitionKind": "fade_transition" },
                            { "transitionName": "Cut", "transitionKind": "cut_transition" }] } }),
                    "GetSceneItemId" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "sceneItemId": 7 } }),
                    "GetSceneItemEnabled" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "sceneItemEnabled": true } }),
                    "GetCurrentProgramScene" => json!({ "requestId": id, "requestStatus": status(true, 100),
                        "responseData": { "currentProgramSceneName": scenes.first().copied().unwrap_or("") } }),
                    _ => json!({ "requestId": id, "requestStatus": status(true, 100) }),
                };
                let before_answer = kind == "GetRecordStatus";
                let last = kind == "GetInputVolume";
                seen.push(asked);
                if before_answer && let Some(event) = events.next() {
                    say(&mut writer, event);
                }
                say(&mut writer, json!({ "op": 7, "d": answer }));
                if last {
                    for event in events.by_ref() {
                        say(&mut writer, event);
                    }
                }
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
    fn event(kind: &str, data: Value) -> Value {
        json!({ "op": 5, "d": { "eventType": kind, "eventIntent": 4, "eventData": data } })
    }

    fn with_inputs() -> State {
        State {
            scenes: vec!["Intro".into(), "Interview".into()],
            program: Some("Intro".into()),
            inputs: vec![Input { name: "Mic/Aux".into(), muted: false, volume_db: Some(-6.0) }],
            ..State::default()
        }
    }

    #[test]
    fn each_event_of_obs_updates_the_state() {
        let mut s = with_inputs();
        assert!(s.apply_event("CurrentProgramSceneChanged", &json!({ "sceneName": "Interview" })));
        assert_eq!(s.program.as_deref(), Some("Interview"));
        assert!(!s.apply_event("CurrentProgramSceneChanged", &json!({ "sceneName": "Interview" })));
        assert!(s.apply_event("StudioModeStateChanged", &json!({ "studioModeEnabled": true })));
        assert!(s.studio);
        assert!(s.apply_event("CurrentPreviewSceneChanged", &json!({ "sceneName": "Intro" })));
        assert_eq!(s.preview.as_deref(), Some("Intro"));
        assert!(s.apply_event("StudioModeStateChanged", &json!({ "studioModeEnabled": false })));
        assert!(!s.studio && s.preview.is_none(), "no preview outside the studio mode");
        let list = json!({ "scenes": [{ "sceneIndex": 0, "sceneName": "B" }, { "sceneIndex": 1, "sceneName": "A" }] });
        assert!(s.apply_event("SceneListChanged", &list));
        assert_eq!(s.scenes, ["A", "B"]);
        assert!(
            s.apply_event("InputMuteStateChanged", &json!({ "inputName": "Mic/Aux", "inputMuted": true }))
        );
        assert!(s.inputs[0].muted);
        assert!(
            s.apply_event("InputVolumeChanged", &json!({ "inputName": "Mic/Aux", "inputVolumeDb": -12.5 }))
        );
        assert_eq!(s.inputs[0].volume_db, Some(-12.5));
        assert!(!s.apply_event("InputMuteStateChanged", &json!({ "inputName": "Nope", "inputMuted": true })));
        assert!(s.apply_event("RecordStateChanged", &json!({ "outputActive": true, "outputState": "x" })));
        assert!(s.recording);
        assert!(s.apply_event("StreamStateChanged", &json!({ "outputActive": true })));
        assert!(s.streaming);
        assert!(s.apply_event("StreamStateChanged", &json!({ "outputActive": false })));
        assert!(!s.streaming);
        assert!(s.apply_event("InputCreated", &json!({ "inputName": "Music" })));
        assert!(
            s.apply_event("InputNameChanged", &json!({ "oldInputName": "Music", "inputName": "Jingles" }))
        );
        assert!(s.inputs.iter().any(|i| i.name == "Jingles"));
        assert!(s.apply_event("InputRemoved", &json!({ "inputName": "Jingles" })));
        assert_eq!(s.inputs.len(), 1);
        assert!(!s.apply_event("SomethingElse", &json!({})));
    }

    #[test]
    fn events_and_lists_are_read() {
        let text =
            event("InputMuteStateChanged", json!({ "inputName": "A", "inputMuted": true })).to_string();
        let (kind, data) = parse_event(&text).expect("event");
        assert_eq!((kind.as_str(), data["inputMuted"].as_bool()), ("InputMuteStateChanged", Some(true)));
        assert!(parse_event(r#"{"op":7,"d":{}}"#).is_none() && parse_event("nonsense").is_none());
        assert_eq!(
            input_names(&json!({ "inputs": [{ "inputName": "A" }, { "inputName": "B" }] })),
            ["A", "B"]
        );
        let list = json!({ "transitions": [
            { "transitionName": "Fondu", "transitionKind": "fade_transition" },
            { "transitionName": "Coupure", "transitionKind": "cut_transition" }] });
        assert_eq!(transition_name(&list, true).as_deref(), Some("Fondu"));
        assert_eq!(transition_name(&list, false).as_deref(), Some("Coupure"));
        let named = json!({ "transitions": [{ "transitionName": "Fade" }] });
        assert_eq!(transition_name(&named, true).as_deref(), Some("Fade"));
        assert_eq!(transition_name(&named, false), None);
    }

    #[test]
    fn a_pad_of_the_switcher_puts_a_scene_on_air_or_in_preview() {
        let (kind, data) = switch_request(false, "Intro");
        assert_eq!((kind, data), ("SetCurrentProgramScene", Some(json!({ "sceneName": "Intro" }))));
        let (kind, data) = switch_request(true, "Intro");
        assert_eq!((kind, data), ("SetCurrentPreviewScene", Some(json!({ "sceneName": "Intro" }))));
    }

    #[test]
    fn volumes_stay_inside_what_obs_takes() {
        assert_eq!(volume_for_obs(f64::NEG_INFINITY), VOLUME_MIN_DB);
        assert_eq!(volume_for_obs(-300.0), VOLUME_MIN_DB);
        assert_eq!(volume_for_obs(-6.0), -6.0);
        assert_eq!(volume_for_obs(40.0), VOLUME_MAX_DB);
        assert_eq!(volume_for_obs(f64::NAN), VOLUME_MIN_DB);
        let file = screenshot_file(std::path::Path::new("/home/x/Pictures"), "2026-12-18 21.04.05");
        assert_eq!(file, PathBuf::from("/home/x/Pictures/OBS 2026-12-18 21.04.05.png"));
    }

    fn asked(seen: &[Value], kind: &str) -> Vec<Value> {
        seen.iter().filter(|m| m["d"]["requestType"] == kind).cloned().collect()
    }

    #[test]
    fn the_switcher_follows_the_mode_and_the_transition() {
        let server = fake_obs_with(None, &["Intro", "Interview"], false, Vec::new());
        let obs = Obs::new();
        obs.set(settings(&server.address, ""));
        obs.set_transition(Transition { own: true, fade: true, duration_ms: 500 });
        assert_eq!(obs.perform(&Do::Switch("Interview".into())), Ok(()));
        assert_eq!(obs.perform(&Do::Take), Ok(()));
        drop(obs);
        let seen = server.thread.join().expect("server");
        assert_eq!(asked(&seen, "SetCurrentProgramScene")[0]["d"]["requestData"]["sceneName"], "Interview");
        assert_eq!(
            asked(&seen, "SetCurrentSceneTransition")[0]["d"]["requestData"]["transitionName"],
            "Fondu"
        );
        assert_eq!(
            asked(&seen, "SetCurrentSceneTransitionDuration")[0]["d"]["requestData"]["transitionDuration"],
            500
        );
        assert_eq!(asked(&seen, "TriggerStudioModeTransition").len(), 1);

        let server = fake_obs_with(None, &["Intro", "Interview"], true, Vec::new());
        let obs = Obs::new();
        obs.set(settings(&server.address, ""));
        assert_eq!(obs.perform(&Do::Switch("Interview".into())), Ok(()));
        drop(obs);
        let seen = server.thread.join().expect("server");
        assert!(asked(&seen, "SetCurrentProgramScene").is_empty(), "the preview is set, not the program");
        assert_eq!(asked(&seen, "SetCurrentPreviewScene")[0]["d"]["requestData"]["sceneName"], "Interview");
        assert!(asked(&seen, "SetCurrentSceneTransition").is_empty(), "nothing to prepare for a preview");
    }

    #[test]
    fn the_transition_chosen_in_obs_is_left_alone_until_asked() {
        let server = fake_obs_with(None, &["Intro", "Interview"], false, Vec::new());
        let obs = Obs::new();
        obs.set(settings(&server.address, ""));
        assert_eq!(obs.perform(&Do::Switch("Interview".into())), Ok(()));
        assert_eq!(obs.perform(&Do::Take), Ok(()));
        drop(obs);
        let seen = server.thread.join().expect("server");
        assert_eq!(asked(&seen, "SetCurrentProgramScene").len(), 1);
        assert_eq!(asked(&seen, "TriggerStudioModeTransition").len(), 1);
        for kind in ["SetCurrentSceneTransition", "SetCurrentSceneTransitionDuration"] {
            assert!(asked(&seen, kind).is_empty(), "{kind} changes what the person chose in OBS");
        }
    }

    #[test]
    fn sources_inputs_and_the_rest_are_asked_the_way_the_protocol_says() {
        let server = fake_obs(None, &["Intro"]);
        let obs = Obs::new();
        obs.set(settings(&server.address, ""));
        let source = |show| Do::Source { scene: "Intro".into(), source: "Webcam".into(), show };
        assert_eq!(obs.perform(&source(Toggle::Off)), Ok(()));
        assert_eq!(obs.perform(&source(Toggle::Flip)), Ok(()));
        let mute = |mute| Do::Mute { input: "Mic/Aux".into(), mute };
        assert_eq!(obs.perform(&mute(Toggle::On)), Ok(()));
        assert_eq!(obs.perform(&mute(Toggle::Flip)), Ok(()));
        assert_eq!(obs.perform(&Do::SaveReplay), Ok(()));
        assert_eq!(obs.perform(&Do::VirtualCam), Ok(()));
        assert_eq!(obs.perform(&Do::Screenshot), Ok(()));
        assert_eq!(obs.perform(&Do::Volume { input: "Mic/Aux".into(), db: -400.0 }), Ok(()));
        drop(obs);
        let seen = server.thread.join().expect("server");
        let item = asked(&seen, "GetSceneItemId");
        assert_eq!(item[0]["d"]["requestData"], json!({ "sceneName": "Intro", "sourceName": "Webcam" }));
        let set = asked(&seen, "SetSceneItemEnabled");
        assert_eq!(
            set[0]["d"]["requestData"],
            json!({ "sceneName": "Intro", "sceneItemId": 7, "sceneItemEnabled": false })
        );
        assert_eq!(set[1]["d"]["requestData"]["sceneItemEnabled"], false, "the item was on, so it goes off");
        assert_eq!(
            asked(&seen, "SetInputMute")[0]["d"]["requestData"],
            json!({ "inputName": "Mic/Aux", "inputMuted": true })
        );
        assert_eq!(asked(&seen, "ToggleInputMute")[0]["d"]["requestData"]["inputName"], "Mic/Aux");
        assert_eq!(asked(&seen, "SaveReplayBuffer").len() + asked(&seen, "ToggleVirtualCam").len(), 2);
        let shot = &asked(&seen, "SaveSourceScreenshot")[0]["d"]["requestData"];
        assert_eq!((shot["sourceName"].as_str(), shot["imageFormat"].as_str()), (Some("Intro"), Some("png")));
        assert!(shot["imageFilePath"].as_str().is_some_and(|p| p.contains("OBS ") && p.ends_with(".png")));
        assert_eq!(asked(&seen, "SetInputVolume")[0]["d"]["requestData"]["inputVolumeDb"], -100.0);
    }

    #[test]
    fn a_missing_source_and_a_closed_studio_are_told_apart() {
        assert_eq!(Failure::SourceMissing("Mic".into()).text(), "OBS has no source called “Mic” there.");
        assert!(Failure::StudioOff.text().contains("Studio mode"));
    }

    #[test]
    fn the_feed_keeps_the_state_from_the_events_of_obs() {
        let events = vec![
            event("CurrentProgramSceneChanged", json!({ "sceneName": "Interview" })),
            event("InputMuteStateChanged", json!({ "inputName": "Mic/Aux", "inputMuted": true })),
            event(
                "RecordStateChanged",
                json!({ "outputActive": true, "outputState": "OBS_WEBSOCKET_OUTPUT_STARTED" }),
            ),
        ];
        let server = fake_obs_with(None, &["Intro", "Interview"], false, events);
        let live = Arc::new(Live::default());
        let heard = Arc::new(AtomicUsize::new(0));
        let counter = heard.clone();
        live.watch(Arc::new(move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
        }));
        let feed = Feed::start(settings(&server.address, ""), live.clone());
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end && !live.state().recording {
            std::thread::sleep(Duration::from_millis(20));
        }
        let state = live.state();
        assert_eq!(state.link, Link::Connected);
        assert_eq!(state.scenes, ["Intro", "Interview"]);
        assert_eq!(state.program.as_deref(), Some("Interview"), "an event that came during the load counts");
        assert!(state.inputs[0].muted && state.recording && !state.studio);
        assert_eq!(state.inputs[0].volume_db, Some(-6.0));
        assert!(heard.load(Ordering::SeqCst) >= 3);
        feed.stop();
        assert_eq!(live.state().link, Link::Off);
        let seen = server.thread.join().expect("server");
        assert_eq!(seen[0]["d"]["eventSubscriptions"], SUBSCRIPTIONS);
    }

    #[test]
    fn the_feed_comes_back_when_obs_comes_back() {
        let free = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = free.local_addr().expect("address").to_string();
        drop(free);
        let live = Arc::new(Live::default());
        let feed = Feed::start(settings(&address, ""), live.clone());
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end && !matches!(live.state().link, Link::Down(_)) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(live.state().link, Link::Down(Failure::Unreachable(address)));
        feed.stop();
        assert_eq!(live.state().link, Link::Off);
    }
}
