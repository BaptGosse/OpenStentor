//! The local socket: JSON-RPC 2.0, one message per line, in the user's runtime folder.
//!
//! Only the user who runs the application may connect: the socket is private (mode 0600, in a
//! folder that belongs to the user) and the peer's user id is checked on every connection. The
//! same socket makes the application a single instance: starting it again asks the running one
//! to show its window.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::{Value as Json, json};

use super::dispatch::{Api, Outbox};
use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::types::Command;
use crate::paths;

/// Longest request line accepted, in bytes.
pub const MAX_LINE: usize = 64 * 1024;
const MAX_CLIENTS: usize = 32;
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

/// Where the socket lives. `OPENCASTER_SOCKET` overrides it; the demo console has its own so
/// that it never answers for a real one.
pub fn socket_path(demo: bool) -> PathBuf {
    socket_path_for(demo.then_some(crate::cli::DemoModel::ProII))
}

/// Like [`socket_path`], with one socket for each simulated console.
pub fn socket_path_for(demo: Option<crate::cli::DemoModel>) -> PathBuf {
    if let Some(path) = std::env::var_os("OPENCASTER_SOCKET").map(PathBuf::from).filter(|p| p.is_absolute()) {
        return path;
    }
    let name = match demo {
        None => "opencaster.sock",
        Some(crate::cli::DemoModel::ProII) => "opencaster-demo.sock",
        Some(crate::cli::DemoModel::Duo) => "opencaster-demo-duo.sock",
    };
    match std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()) {
        Some(dir) => dir.join(name),
        None => paths::cache_dir().join(name),
    }
}

#[derive(Debug)]
pub enum BindError {
    /// Another OpenCaster answers on this socket.
    AlreadyRunning,
    Io(io::Error),
}

impl std::fmt::Display for BindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BindError::AlreadyRunning => f.write_str("OpenCaster is already running"),
            BindError::Io(e) => write!(f, "cannot create the control socket: {e}"),
        }
    }
}

impl From<io::Error> for BindError {
    fn from(e: io::Error) -> Self {
        BindError::Io(e)
    }
}

fn my_uid() -> u32 {
    rustix::process::getuid().as_raw()
}

/// Creates the listening socket, replacing one left behind by a crashed run.
pub fn bind(path: &Path) -> Result<UnixListener, BindError> {
    if let Some(dir) = path.parent() {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    if let Ok(meta) = fs::symlink_metadata(path) {
        if !meta.file_type().is_socket() {
            return Err(BindError::Io(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("{} exists and is not a socket", path.display()),
            )));
        }
        if meta.uid() != my_uid() {
            return Err(BindError::Io(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} belongs to another user", path.display()),
            )));
        }
        match UnixStream::connect(path) {
            Ok(_) => return Err(BindError::AlreadyRunning),
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
                fs::remove_file(path)?;
            }
            Err(e) => return Err(BindError::Io(e)),
        }
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}

fn same_user(stream: &UnixStream) -> bool {
    rustix::net::sockopt::socket_peercred(stream).is_ok_and(|cred| cred.uid.as_raw() == my_uid())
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

fn serve_client(stream: UnixStream, api: &Api) -> io::Result<()> {
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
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
        let _ = writer.shutdown(std::net::Shutdown::Both);
    });
    let mut reader = BufReader::new(stream);
    let result = loop {
        match read_line(&mut reader, MAX_LINE) {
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

/// The listening socket and its accept thread.
pub struct SocketServer {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl SocketServer {
    pub fn start(listener: UnixListener, path: PathBuf, api: Arc<Api>) -> SocketServer {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let clients = Arc::new(AtomicUsize::new(0));
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                if !same_user(&stream) || clients.load(Ordering::Relaxed) >= MAX_CLIENTS {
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
        let _ = UnixStream::connect(&self.path);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let _ = fs::remove_file(&self.path);
    }
}

/// Connection to a running application, for the command line.
pub struct Client {
    reader: BufReader<UnixStream>,
    writer: UnixStream,
    next_id: u64,
}

fn io_error(e: io::Error) -> ApiError {
    ApiError::new(ErrorCode::Failed, format!("lost the connection to OpenCaster: {e}"))
}

impl Client {
    pub fn connect(path: &Path) -> io::Result<Client> {
        let stream = UnixStream::connect(path)?;
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
        Ok(Client { reader: BufReader::new(stream.try_clone()?), writer: stream, next_id: 1 })
    }

    pub fn set_timeout(&mut self, timeout: Option<Duration>) -> io::Result<()> {
        self.writer.set_read_timeout(timeout)
    }

    fn send(&mut self, command: &Command) -> Result<u64, ApiError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut body =
            serde_json::to_value(command).map_err(|e| ApiError::new(ErrorCode::Internal, e.to_string()))?;
        if let Json::Object(map) = &mut body {
            map.insert("jsonrpc".into(), json!("2.0"));
            map.insert("id".into(), json!(id));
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
                Err(ApiError::new(ErrorCode::Timeout, "OpenCaster did not answer in time"))
            }
            Err(e) => Err(io_error(e)),
        }
    }

    /// Sends a command and waits for its result. Notifications received meanwhile are dropped.
    pub fn call(&mut self, command: &Command) -> Result<Json, ApiError> {
        let id = self.send(command)?;
        loop {
            let Some(message) = self.read_message()? else {
                return Err(ApiError::new(ErrorCode::Failed, "OpenCaster closed the connection"));
            };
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
    fn a_live_socket_is_not_replaced_and_a_stale_one_is() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("run").join("test.sock");
        let first = bind(&path).expect("bind");
        let mode = fs::metadata(&path).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(matches!(bind(&path), Err(BindError::AlreadyRunning)));
        drop(first);
        assert!(path.exists());
        assert!(bind(&path).is_ok());
    }

    #[test]
    fn something_that_is_not_a_socket_is_left_alone() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("file.sock");
        fs::write(&path, "data").expect("write");
        assert!(matches!(bind(&path), Err(BindError::Io(_))));
        assert_eq!(fs::read_to_string(&path).expect("read"), "data");
    }

    #[test]
    fn the_demo_console_has_its_own_socket() {
        assert_ne!(socket_path(true), socket_path(false));
        assert_ne!(
            socket_path_for(Some(crate::cli::DemoModel::Duo)),
            socket_path_for(Some(crate::cli::DemoModel::ProII))
        );
        assert_eq!(socket_path(true), socket_path_for(Some(crate::cli::DemoModel::ProII)));
    }
}
