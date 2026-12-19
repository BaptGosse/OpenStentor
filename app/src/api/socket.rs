//! The local socket: JSON-RPC 2.0, one message per line, in the user's runtime folder.
//!
//! Only the user who runs the application may connect: on Unix the socket is private (mode 0600,
//! in a folder that belongs to the user) and the peer's user id is checked on every connection; on
//! Windows it is a named pipe whose access list holds the user alone. The
//! same socket makes the application a single instance: starting it again asks the running one
//! to show its window.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};

use super::dispatch::{Api, Outbox};
use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::types::{Command, ConsoleEntry};
use crate::cli::DemoModel;
use crate::platform::ipc::{self, Stream};
use crate::{paths, portable};

/// Longest request line accepted, in bytes.
pub const MAX_LINE: usize = 64 * 1024;
/// The line by which a client says that it leaves, where closing its end is not enough.
pub(crate) const LEAVE: &[u8] = b"\x04\n";
const MAX_CLIENTS: usize = 32;
/// How long a client waits for a place when all are taken; those that just left may still be leaving.
const PLACE_WAIT: Duration = Duration::from_secs(2);
const PLACE_PAUSE: Duration = Duration::from_millis(5);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

pub use crate::platform::ipc::{Listener, bind};

/// Where the socket lives (on Windows, the name of the pipe). `OPENSTENTOR_SOCKET` overrides it; a
/// demonstration has its own, named after its simulated consoles, so that it never answers for real
/// ones.
pub fn socket_path(demo: &[DemoModel]) -> PathBuf {
    if let Some(path) = std::env::var_os("OPENSTENTOR_SOCKET").map(PathBuf::from).filter(|p| p.is_absolute())
    {
        return path;
    }
    let name = match demo {
        [] => "openstentor".to_string(),
        [DemoModel::ProII] => "openstentor-demo".to_string(),
        models => {
            let models: Vec<&str> = models.iter().map(|m| m.name()).collect();
            format!("openstentor-demo-{}", models.join("-"))
        }
    };
    ipc::address(&name)
}

#[derive(Debug)]
pub enum BindError {
    /// Another OpenStentor answers on this socket.
    AlreadyRunning,
    Io(io::Error),
}

impl std::fmt::Display for BindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BindError::AlreadyRunning => f.write_str("OpenStentor is already running"),
            BindError::Io(e) => write!(f, "cannot create the control socket: {e}"),
        }
    }
}

impl From<io::Error> for BindError {
    fn from(e: io::Error) -> Self {
        BindError::Io(e)
    }
}

/// A line read from a client.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Text(Vec<u8>),
    TooLong,
    End,
}

/// Reads up to the next newline, refusing lines longer than `max` before they are stored.
pub fn read_line(reader: &mut impl BufRead, max: usize) -> io::Result<Line> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(if line.is_empty() { Line::End } else { Line::Text(line) });
        }
        let newline = available.iter().position(|b| *b == b'\n');
        let take = newline.unwrap_or(available.len());
        if line.len() + take > max {
            return Ok(Line::TooLong);
        }
        line.extend_from_slice(&available[..take]);
        reader.consume(take + usize::from(newline.is_some()));
        if newline.is_some() {
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            return Ok(Line::Text(line));
        }
    }
}

fn serve_client(stream: Stream, api: &Api) -> io::Result<()> {
    ipc::limit_writes(&stream, WRITE_TIMEOUT)?;
    let (outbox, queue) = Outbox::new();
    let session = api.open_session(outbox.clone());
    let mut writer = stream.try_clone()?;
    let dead = outbox.dead_flag();
    let writer_thread = thread::spawn(move || {
        loop {
            if dead.load(Ordering::Relaxed) {
                break;
            }
            match queue.recv_timeout(Duration::from_millis(500)) {
                Ok(text) => {
                    if writer.write_all(text.as_bytes()).and_then(|()| writer.write_all(b"\n")).is_err() {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        ipc::hang_up(&writer);
    });
    let mut reader = BufReader::new(stream);
    let result = loop {
        match read_line(&mut reader, MAX_LINE) {
            Ok(Line::Text(bytes)) if LEAVE.strip_suffix(b"\n") == Some(bytes.as_slice()) => break Ok(()),
            Ok(Line::Text(bytes)) if bytes.iter().all(u8::is_ascii_whitespace) => {}
            Ok(Line::Text(bytes)) => {
                let keep = match String::from_utf8(bytes) {
                    Ok(text) => api.serve_line(&text, &session, Access::Local),
                    Err(_) => {
                        let error = ApiError::new(ErrorCode::ParseError, "requests must be UTF-8 text");
                        let body = json!({ "jsonrpc": "2.0", "id": null, "error": error.to_rpc() });
                        outbox.send(body.to_string().into())
                    }
                };
                if !keep {
                    break Ok(());
                }
            }
            Ok(Line::TooLong) => {
                let error = ApiError::new(
                    ErrorCode::TooLarge,
                    format!("a request line must not exceed {} bytes", MAX_LINE),
                );
                let body = json!({ "jsonrpc": "2.0", "id": null, "error": error.to_rpc() });
                outbox.send(body.to_string().into());
                break Ok(());
            }
            Ok(Line::End) => break Ok(()),
            Err(e) => break Err(e),
        }
    };
    drop(session);
    drop(outbox);
    let _ = writer_thread.join();
    result
}

/// Waits for a free place, at most `wait`.
fn a_place_is_free(clients: &AtomicUsize, stop: &AtomicBool, wait: Duration) -> bool {
    let started = Instant::now();
    while clients.load(Ordering::Relaxed) >= MAX_CLIENTS {
        if started.elapsed() >= wait || stop.load(Ordering::Relaxed) {
            return false;
        }
        thread::sleep(PLACE_PAUSE);
    }
    true
}

/// Tells a client why it is not served, instead of hanging up without a word.
fn refuse(mut stream: Stream) {
    let error = ApiError::new(ErrorCode::Failed, "too many programs are connected to OpenStentor");
    let body = json!({ "jsonrpc": "2.0", "id": null, "error": error.to_rpc() });
    let _ = ipc::limit_writes(&stream, WRITE_TIMEOUT);
    let _ = stream.write_all(format!("{body}\n").as_bytes());
    let _ = stream.flush();
}

/// The listening socket and its accept thread.
pub struct SocketServer {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl SocketServer {
    pub fn start(listener: Listener, path: PathBuf, api: Arc<Api>) -> SocketServer {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let clients = Arc::new(AtomicUsize::new(0));
        let thread = thread::spawn(move || {
            loop {
                let stream = ipc::accept(&listener);
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                if !ipc::same_user(&stream) {
                    continue;
                }
                if !a_place_is_free(&clients, &flag, PLACE_WAIT) {
                    refuse(stream);
                    continue;
                }
                clients.fetch_add(1, Ordering::Relaxed);
                let (api, clients) = (api.clone(), clients.clone());
                thread::spawn(move || {
                    let _ = serve_client(stream, &api);
                    clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
        SocketServer { path, stop, thread: Some(thread) }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Stops accepting and removes the socket file.
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = Stream::connect(&self.path);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        ipc::remove(&self.path);
    }
}

/// Connection to a running application, for the command line.
pub struct Client {
    reader: BufReader<Stream>,
    writer: Stream,
    next_id: u64,
}

impl Drop for Client {
    fn drop(&mut self) {
        ipc::take_leave(&self.writer);
    }
}

fn io_error(e: io::Error) -> ApiError {
    ApiError::new(ErrorCode::Failed, format!("lost the connection to OpenStentor: {e}"))
}

impl Client {
    pub fn connect(path: &Path) -> io::Result<Client> {
        let stream = Stream::connect(path)?;
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        ipc::limit_writes(&stream, WRITE_TIMEOUT)?;
        Ok(Client { reader: BufReader::new(stream.try_clone()?), writer: stream, next_id: 1 })
    }

    pub fn set_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> {
        self.writer.set_read_timeout(timeout)
    }

    fn send(&mut self, console: Option<&str>, command: &Command) -> Result<u64, ApiError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut body =
            serde_json::to_value(command).map_err(|e| ApiError::new(ErrorCode::Internal, e.to_string()))?;
        if let Json::Object(map) = &mut body {
            map.insert("jsonrpc".into(), json!("2.0"));
            map.insert("id".into(), json!(id));
            if let Some(console) = console {
                let params = map.entry("params").or_insert_with(|| json!({}));
                if let Some(params) = params.as_object_mut() {
                    params.insert("console".into(), json!(console));
                }
            }
        }
        let mut text = body.to_string();
        text.push('\n');
        self.writer.write_all(text.as_bytes()).map_err(io_error)?;
        Ok(id)
    }

    /// The next message from the application: an answer or an event notification.
    pub fn read_message(&mut self) -> Result<Option<Json>, ApiError> {
        match read_line(&mut self.reader, 4 * MAX_LINE) {
            Ok(Line::Text(bytes)) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|e| ApiError::new(ErrorCode::Internal, format!("unreadable answer: {e}"))),
            Ok(Line::End) => Ok(None),
            Ok(Line::TooLong) => Err(ApiError::new(ErrorCode::TooLarge, "answer too large")),
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                Err(ApiError::new(ErrorCode::Timeout, "OpenStentor did not answer in time"))
            }
            Err(e) => Err(io_error(e)),
        }
    }

    /// Names the copy of OpenStentor that answers, when it keeps its files elsewhere than this one: a
    /// portable program and an installed one share the socket.
    pub fn other_copy(&mut self) -> Option<String> {
        let version = self.call(&Command::Version).ok()?;
        other_copy(&version, &paths::data_dir(), portable::root().is_some())
    }

    /// What names the console shown now in later requests: its key, or its number when the key is not
    /// given. `None` while no console is known.
    pub fn shown_console(&mut self) -> Result<Option<String>, ApiError> {
        let list: Vec<ConsoleEntry> = serde_json::from_value(self.call(&Command::Consoles)?)
            .map_err(|e| ApiError::new(ErrorCode::Internal, format!("unreadable answer: {e}")))?;
        Ok(list.into_iter().find(|c| c.shown).map(|c| c.key.unwrap_or_else(|| c.number.to_string())))
    }

    /// Sends a command for the console shown and waits for its result.
    pub fn call(&mut self, command: &Command) -> Result<Json, ApiError> {
        self.call_on(None, command)
    }

    /// Sends a command for the console called `console` and waits for its result. Notifications
    /// received meanwhile are dropped.
    pub fn call_on(&mut self, console: Option<&str>, command: &Command) -> Result<Json, ApiError> {
        let id = self.send(console, command)?;
        loop {
            let Some(message) = self.read_message()? else {
                return Err(ApiError::new(ErrorCode::Failed, "OpenStentor closed the connection"));
            };
            if let (Some(Json::Null), Some(error)) = (message.get("id"), message.get("error")) {
                return Err(ApiError::from_rpc(error));
            }
            if message.get("id") != Some(&json!(id)) {
                continue;
            }
            return match message.get("error") {
                Some(error) => Err(ApiError::from_rpc(error)),
                None => Ok(message.get("result").cloned().unwrap_or(Json::Null)),
            };
        }
    }
}

/// The program behind `version`, or its number when it does not say more, unless its files are in
/// `ours`. A version that does not tell its folder only knows the usual ones.
fn other_copy(version: &Json, ours: &Path, portable: bool) -> Option<String> {
    let text = |key: &str| version.get(key).and_then(Json::as_str);
    let same = match text("folder").map(Path::new) {
        None => !portable,
        Some(theirs) => {
            theirs == ours
                || matches!((fs::canonicalize(theirs), fs::canonicalize(ours)), (Ok(a), Ok(b)) if a == b)
        }
    };
    let named = || text("program").map(str::to_string);
    (!same).then(|| named().unwrap_or_else(|| format!("OpenStentor {}", text("app_version").unwrap_or("?"))))
}

/// [`Client::other_copy`] for the application listening on `path`.
pub fn copy_on(path: &Path) -> Option<String> {
    let mut client = Client::connect(path).ok()?;
    client.set_timeout(Some(Duration::from_secs(3))).ok()?;
    client.other_copy()
}

/// Asks the application listening on `path` to show its window. `Ok(false)` when nothing
/// listens there.
pub fn activate_existing(path: &Path) -> Result<bool, ApiError> {
    let mut client = match Client::connect(path) {
        Ok(c) => c,
        Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
            return Ok(false);
        }
        Err(e) => return Err(io_error(e)),
    };
    client.set_timeout(Some(Duration::from_secs(3))).map_err(io_error)?;
    client.call(&Command::AppShow).map(|_| true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn lines_are_split_and_limited() {
        let mut input = Cursor::new(b"one\ntwo\r\nlast".to_vec());
        assert_eq!(read_line(&mut input, 10).expect("line"), Line::Text(b"one".to_vec()));
        assert_eq!(read_line(&mut input, 10).expect("line"), Line::Text(b"two".to_vec()));
        assert_eq!(read_line(&mut input, 10).expect("line"), Line::Text(b"last".to_vec()));
        assert_eq!(read_line(&mut input, 10).expect("line"), Line::End);
        let mut long = Cursor::new(vec![b'x'; 100]);
        assert_eq!(read_line(&mut long, 10).expect("line"), Line::TooLong);
        let mut exact = Cursor::new(b"0123456789\n".to_vec());
        assert_eq!(read_line(&mut exact, 10).expect("line"), Line::Text(b"0123456789".to_vec()));
    }

    #[test]
    fn a_client_waits_for_a_place_and_is_told_when_there_is_none() {
        let stop = AtomicBool::new(false);
        let clients = Arc::new(AtomicUsize::new(MAX_CLIENTS - 1));
        assert!(a_place_is_free(&clients, &stop, Duration::ZERO));
        clients.store(MAX_CLIENTS, Ordering::Relaxed);
        assert!(!a_place_is_free(&clients, &stop, Duration::from_millis(20)));
        let leaving = clients.clone();
        let other = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            leaving.fetch_sub(1, Ordering::Relaxed);
        });
        assert!(a_place_is_free(&clients, &stop, Duration::from_secs(20)));
        other.join().expect("the client that leaves");
    }

    #[test]
    fn the_copy_that_answers_is_named_when_its_files_are_elsewhere() {
        let ours = Path::new("/usb/OpenStentor-data/data");
        let installed = json!({
            "app_version": "0.4.0",
            "program": "/programs/OpenStentor.exe",
            "folder": "/account/openstentor",
        });
        assert_eq!(other_copy(&installed, ours, true).as_deref(), Some("/programs/OpenStentor.exe"));
        let same = json!({ "app_version": "0.4.0", "program": "/usb/x.exe", "folder": ours.to_str() });
        assert_eq!(other_copy(&same, ours, true), None);
        let older = json!({ "app_version": "0.3.0" });
        assert_eq!(other_copy(&older, ours, true).as_deref(), Some("OpenStentor 0.3.0"));
        assert_eq!(other_copy(&older, Path::new("/account/openstentor"), false), None);
    }

    #[test]
    fn each_demonstration_has_its_own_socket() {
        use DemoModel::{Duo, ProII};
        let paths = [&[][..], &[ProII], &[Duo], &[ProII, Duo], &[ProII, ProII]].map(socket_path);
        for (i, path) in paths.iter().enumerate() {
            assert!(paths[..i].iter().all(|p| p != path), "{}", path.display());
        }
    }
}
