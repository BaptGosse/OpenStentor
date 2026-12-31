//! The connection to the daemon. A thread reads it, keeps the status up to date and says what
//! changed; commands wait for the answer of the daemon.

use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::command::Command;
use crate::model::Status;
use crate::patch;
use crate::protocol::{DaemonRequest, DaemonResponse, PATH, PUSH_ID, Request, Response};
use crate::ws::{self, Message, Messages};

/// Where the daemon listens unless the person changed its port.
pub const DEFAULT_ADDRESS: &str = "127.0.0.1:14564";
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);
/// A daemon on this computer accepts at once: waiting longer only delays saying it is not there.
const LOCAL_CONNECT: Duration = Duration::from_millis(500);

/// Why the daemon could not do what was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Nothing listens at this address.
    NotRunning(String),
    /// Something answers there, but it is not GoXLR Utility.
    NotUtility(String),
    Timeout,
    /// The daemon refused, with its reason.
    Rejected(String),
    /// The connection is gone.
    Lost(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotRunning(address) => write!(f, "GoXLR Utility is not running at {address}"),
            Error::NotUtility(why) => write!(f, "this is not GoXLR Utility: {why}"),
            Error::Timeout => f.write_str("GoXLR Utility did not answer in time"),
            Error::Rejected(why) => write!(f, "GoXLR Utility refused: {why}"),
            Error::Lost(why) => write!(f, "the connection to GoXLR Utility was lost: {why}"),
        }
    }
}

impl std::error::Error for Error {}

/// What the reading thread reports.
#[derive(Clone, Debug)]
pub enum Event {
    /// Something shown by [`Status`] changed.
    Changed(Arc<Status>),
    /// The connection ended without the program closing it.
    Lost(String),
}

#[derive(Default)]
struct Waiting {
    last_id: u64,
    answers: HashMap<u64, Sender<DaemonResponse>>,
    lost: Option<String>,
}

struct Current {
    raw: Value,
    status: Arc<Status>,
}

struct Shared {
    writer: Mutex<TcpStream>,
    current: Mutex<Current>,
    waiting: Mutex<Waiting>,
    closing: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

fn lost(error: impl fmt::Display) -> Error {
    Error::Lost(error.to_string())
}

impl Shared {
    fn write(&self, opcode: u8, payload: &[u8]) -> io::Result<()> {
        let frame = ws::encode_frame(true, opcode, payload, Some(ws::random()?));
        lock(&self.writer).write_all(&frame)
    }

    /// Sends a request nobody waits for.
    fn post(&self, data: DaemonRequest) -> io::Result<()> {
        let id = {
            let mut waiting = lock(&self.waiting);
            waiting.last_id += 1;
            waiting.last_id
        };
        self.write(ws::TEXT, serde_json::to_string(&Request { id, data })?.as_bytes())
    }

    fn request(&self, data: DaemonRequest) -> Result<DaemonResponse, Error> {
        let (answer, answers) = mpsc::channel();
        let (id, text) = {
            let mut waiting = lock(&self.waiting);
            if let Some(why) = &waiting.lost {
                return Err(Error::Lost(why.clone()));
            }
            waiting.last_id += 1;
            let id = waiting.last_id;
            let text =
                serde_json::to_string(&Request { id, data }).map_err(|e| Error::Rejected(e.to_string()))?;
            waiting.answers.insert(id, answer);
            (id, text)
        };
        if let Err(e) = self.write(ws::TEXT, text.as_bytes()) {
            lock(&self.waiting).answers.remove(&id);
            return Err(lost(e));
        }
        match answers.recv_timeout(REPLY_TIMEOUT) {
            Ok(DaemonResponse::Error(why)) => Err(Error::Rejected(why)),
            Ok(response) => Ok(response),
            Err(RecvTimeoutError::Timeout) => {
                lock(&self.waiting).answers.remove(&id);
                Err(Error::Timeout)
            }
            Err(RecvTimeoutError::Disconnected) => {
                Err(Error::Lost(lock(&self.waiting).lost.clone().unwrap_or_default()))
            }
        }
    }
}

/// A connection to the daemon, closed when dropped.
pub struct Client {
    shared: Arc<Shared>,
    reader: Option<JoinHandle<()>>,
}

impl Client {
    /// Connects and reads the status, all within `timeout`. The events come on the receiver.
    pub fn connect(address: &str, timeout: Duration) -> Result<(Client, Receiver<Event>), Error> {
        let until = Instant::now() + timeout;
        let stream = open(address, timeout)?;
        let mut reader = handshake(&stream, address, until)?;
        let shared = Arc::new(Shared {
            writer: Mutex::new(stream),
            current: Mutex::new(Current { raw: Value::Null, status: Arc::default() }),
            waiting: Mutex::default(),
            closing: AtomicBool::new(false),
        });
        let mut messages = Messages::default();
        let raw = first_status(&shared, &mut reader, &mut messages, until)?;
        {
            let mut current = lock(&shared.current);
            current.status = Arc::new(Status::from_value(&raw));
            current.raw = raw;
        }
        reader.get_ref().set_read_timeout(None).map_err(lost)?;
        let (events, receiver) = mpsc::channel();
        let thread = {
            let shared = shared.clone();
            thread::Builder::new()
                .name("goxlr".into())
                .spawn(move || listen(&shared, reader, messages, &events))
                .map_err(lost)?
        };
        Ok((Client { shared, reader: Some(thread) }, receiver))
    }

    /// The status as of the last change received.
    pub fn status(&self) -> Arc<Status> {
        lock(&self.shared.current).status.clone()
    }

    /// The status as the daemon wrote it, with what [`Status`] leaves out.
    pub fn raw_status(&self) -> Value {
        lock(&self.shared.current).raw.clone()
    }

    pub fn is_connected(&self) -> bool {
        lock(&self.shared.waiting).lost.is_none()
    }

    /// Sends a command to the mixer with this serial number and waits for the daemon to accept it.
    /// The change itself arrives as an event.
    pub fn send(&self, serial: &str, command: Command) -> Result<(), Error> {
        match self.shared.request(DaemonRequest::Command(serial.to_string(), command))? {
            DaemonResponse::Ok => Ok(()),
            _ => Err(Error::NotUtility("unexpected answer to a command".into())),
        }
    }

    /// The level of the microphone, in dB (see [`crate::range::MIC_LEVEL`]).
    pub fn mic_level(&self, serial: &str) -> Result<f64, Error> {
        match self.shared.request(DaemonRequest::GetMicLevel(serial.to_string()))? {
            DaemonResponse::MicLevel(level) => Ok(level),
            _ => Err(Error::NotUtility("unexpected answer for the level".into())),
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.shared.closing.store(true, Ordering::SeqCst);
        let _ = self.shared.write(ws::CLOSE, &1000u16.to_be_bytes());
        let _ = lock(&self.shared.writer).shutdown(Shutdown::Both);
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

fn open(address: &str, timeout: Duration) -> Result<TcpStream, Error> {
    let not_running = || Error::NotRunning(address.to_string());
    let targets: Vec<SocketAddr> = address.to_socket_addrs().map_err(|_| not_running())?.collect();
    for target in &targets {
        let wait = if target.ip().is_loopback() { timeout.min(LOCAL_CONNECT) } else { timeout };
        if wait.is_zero() {
            return Err(Error::Timeout);
        }
        if let Ok(stream) = TcpStream::connect_timeout(target, wait) {
            stream.set_nodelay(true).map_err(lost)?;
            stream.set_write_timeout(Some(REPLY_TIMEOUT)).map_err(lost)?;
            return Ok(stream);
        }
    }
    Err(not_running())
}

fn during_setup(error: io::Error) -> Error {
    match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Error::Timeout,
        _ => Error::NotUtility(error.to_string()),
    }
}

fn handshake(stream: &TcpStream, address: &str, until: Instant) -> Result<BufReader<TcpStream>, Error> {
    let key = ws::new_key().map_err(during_setup)?;
    let request = format!(
        "GET {PATH} HTTP/1.1\r\nHost: {address}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    let mut writer = stream;
    writer.write_all(request.as_bytes()).map_err(during_setup)?;
    let mut reader = BufReader::new(stream.try_clone().map_err(during_setup)?);
    let head = ws::read_head(&mut reader, until).map_err(during_setup)?;
    let status = head.split("\r\n").next().unwrap_or_default();
    if status.split(' ').nth(1) != Some("101") {
        return Err(Error::NotUtility(format!("it answered {status:?}")));
    }
    if ws::header(&head, "sec-websocket-accept") != Some(ws::accept_key(&key).as_str()) {
        return Err(Error::NotUtility("wrong WebSocket key in its answer".into()));
    }
    Ok(reader)
}

fn first_status(
    shared: &Shared,
    reader: &mut BufReader<TcpStream>,
    messages: &mut Messages,
    until: Instant,
) -> Result<Value, Error> {
    shared.post(DaemonRequest::GetStatus).map_err(during_setup)?;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Error::Timeout);
        }
        reader.get_ref().set_read_timeout(Some(left)).map_err(during_setup)?;
        match messages.next(reader, false).map_err(during_setup)? {
            Message::Ping(payload) => shared.write(ws::PONG, &payload).map_err(during_setup)?,
            Message::Close => return Err(Error::NotUtility("it closed the connection".into())),
            Message::Text(text) => {
                let response: Response =
                    serde_json::from_str(&text).map_err(|e| Error::NotUtility(e.to_string()))?;
                match response.data {
                    DaemonResponse::Status(status) => return Ok(status),
                    DaemonResponse::Patch(_) => {}
                    _ => return Err(Error::NotUtility("no status in its answer".into())),
                }
            }
        }
    }
}

fn listen(shared: &Shared, mut reader: BufReader<TcpStream>, mut messages: Messages, events: &Sender<Event>) {
    let mut resyncing = false;
    let why = loop {
        let text = match messages.next(&mut reader, false) {
            Ok(Message::Text(text)) => text,
            Ok(Message::Ping(payload)) => {
                if let Err(e) = shared.write(ws::PONG, &payload) {
                    break e.to_string();
                }
                continue;
            }
            Ok(Message::Close) => break "the daemon closed the connection".to_string(),
            Err(e) => break e.to_string(),
        };
        let Ok(response) = serde_json::from_str::<Response>(&text) else { continue };
        let changed = match &response.data {
            DaemonResponse::Status(status) => {
                resyncing = false;
                let mut current = lock(&shared.current);
                current.raw = status.clone();
                refresh(&mut current)
            }
            DaemonResponse::Patch(ops) if response.id == PUSH_ID && !resyncing => {
                let mut current = lock(&shared.current);
                if patch::apply(&mut current.raw, ops).is_ok() {
                    refresh(&mut current)
                } else {
                    drop(current);
                    resyncing = true;
                    if let Err(e) = shared.post(DaemonRequest::GetStatus) {
                        break e.to_string();
                    }
                    None
                }
            }
            _ => None,
        };
        if let Some(status) = changed {
            let _ = events.send(Event::Changed(status));
        }
        let waiter = lock(&shared.waiting).answers.remove(&response.id);
        if let Some(waiter) = waiter {
            let _ = waiter.send(response.data);
        }
    };
    let mut waiting = lock(&shared.waiting);
    waiting.lost = Some(why.clone());
    waiting.answers.clear();
    drop(waiting);
    if !shared.closing.load(Ordering::SeqCst) {
        let _ = events.send(Event::Lost(why));
    }
}

/// Rebuilds the typed status; `None` when nothing it shows changed.
fn refresh(current: &mut Current) -> Option<Arc<Status>> {
    let status = Status::from_value(&current.raw);
    if status == *current.status {
        return None;
    }
    current.status = Arc::new(status);
    Some(current.status.clone())
}
