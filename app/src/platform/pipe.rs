//! The private channel on Windows: a named pipe that only the user can open.
//!
//! The pipe is called `\\.\pipe\openstentor-<user>`, refuses other computers, and its access list
//! grants everything to its owner and nothing to anybody else. When OpenStentor runs as an
//! administrator the owner is the Administrators group, so an ordinary program of the same user
//! is refused.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use interprocess::local_socket::traits::{Listener as _, Stream as _};
use interprocess::local_socket::{GenericFilePath, ListenerOptions, Name, ToFsName};
use interprocess::os::windows::local_socket::ListenerOptionsExt;
use interprocess::os::windows::security_descriptor::SecurityDescriptor;

use crate::api::socket::BindError;

/// A protected access list with one entry: full access for the owner of the pipe.
const OWNER_ONLY: &str = "D:P(A;;GA;;;OW)";

/// `ERROR_PIPE_LISTENING`: nobody opened the other end yet.
const NOBODY_YET: i32 = 536;
const NOBODY_PAUSE: Duration = Duration::from_millis(5);

pub type Listener = interprocess::local_socket::Listener;

/// One end of a connection. Pipes have no timeouts: a read with one is served by a helper thread
/// that reads the pipe and hands over what it gets, and a write waits for the other side.
#[derive(Clone, Debug)]
pub struct Stream(Arc<Pipe>);

#[derive(Debug)]
struct Pipe {
    inner: interprocess::local_socket::Stream,
    read_timeout: Mutex<Option<Duration>>,
    inbox: Mutex<Option<Inbox>>,
}

#[derive(Debug)]
struct Inbox {
    chunks: Receiver<io::Result<Vec<u8>>>,
    spare: Vec<u8>,
}

/// Reads a pipe, waiting for its client when there is none yet. `interprocess` waits for a client
/// without an `OVERLAPPED`, and Windows may then say that one came while the pipe still listens:
/// ending the connection on that error would hang up on the client that takes this pipe next.
fn read_once_taken(
    mut read: impl FnMut(&mut [u8]) -> io::Result<usize>,
    buffer: &mut [u8],
) -> io::Result<usize> {
    loop {
        match read(buffer) {
            Err(e) if e.raw_os_error() == Some(NOBODY_YET) => thread::sleep(NOBODY_PAUSE),
            result => return result,
        }
    }
}

fn pipe_name(path: &Path) -> io::Result<Name<'_>> {
    path.to_fs_name::<GenericFilePath>()
}

/// Where the channel named `name` lives.
pub fn address(name: &str) -> PathBuf {
    let user: String = std::env::var("USERNAME")
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    PathBuf::from(format!(r"\\.\pipe\{name}-{user}"))
}

/// Creates the listening pipe. Windows removes it with the process, so none is ever left behind.
pub fn bind(path: &Path) -> Result<Listener, BindError> {
    let text = widestring::U16CString::from_str(OWNER_ONLY).map_err(io::Error::other)?;
    let access = SecurityDescriptor::deserialize(&text)?;
    match ListenerOptions::new().name(pipe_name(path)?).security_descriptor(access).create_sync() {
        Ok(listener) => Ok(listener),
        Err(e) => match Stream::connect(path) {
            Ok(_) => Err(BindError::AlreadyRunning),
            Err(_) => Err(BindError::Io(e)),
        },
    }
}

pub fn accept(listener: &Listener) -> io::Result<Stream> {
    listener.accept().map(Stream::over)
}

/// Always true: the access list of the pipe already turned everybody else away.
pub fn same_user(_stream: &Stream) -> bool {
    true
}

pub fn remove(_path: &Path) {}

/// Pipes cannot limit how long a write takes; a client that stops reading only holds up its own
/// thread.
pub fn limit_writes(_stream: &Stream, _timeout: Duration) -> io::Result<()> {
    Ok(())
}

/// The connection ends when both sides dropped it.
pub fn hang_up(_stream: &Stream) {}

impl Stream {
    pub fn connect(path: &Path) -> io::Result<Stream> {
        interprocess::local_socket::Stream::connect(pipe_name(path)?).map(Stream::over)
    }

    fn over(inner: interprocess::local_socket::Stream) -> Stream {
        Stream(Arc::new(Pipe { inner, read_timeout: Mutex::new(None), inbox: Mutex::new(None) }))
    }

    pub fn try_clone(&self) -> io::Result<Stream> {
        Ok(self.clone())
    }

    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        *self.0.read_timeout.lock().unwrap_or_else(PoisonError::into_inner) = timeout;
        Ok(())
    }

    fn start_reader(&self) -> Inbox {
        let (send, chunks) = mpsc::channel();
        let pipe = self.0.clone();
        thread::spawn(move || {
            loop {
                let mut buffer = vec![0u8; 8192];
                match read_once_taken(|b| (&pipe.inner).read(b), &mut buffer) {
                    Ok(0) => {
                        let _ = send.send(Ok(Vec::new()));
                        break;
                    }
                    Ok(n) => {
                        buffer.truncate(n);
                        if send.send(Ok(buffer)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = send.send(Err(e));
                        break;
                    }
                }
            }
        });
        Inbox { chunks, spare: Vec::new() }
    }

    fn read_queued(&self, buffer: &mut [u8], timeout: Option<Duration>) -> io::Result<usize> {
        let mut guard = self.0.inbox.lock().unwrap_or_else(PoisonError::into_inner);
        let inbox = guard.get_or_insert_with(|| self.start_reader());
        if inbox.spare.is_empty() {
            let next = match timeout {
                Some(timeout) => inbox.chunks.recv_timeout(timeout),
                None => inbox.chunks.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match next {
                Ok(Ok(chunk)) => inbox.spare = chunk,
                Ok(Err(e)) => return Err(e),
                Err(RecvTimeoutError::Timeout) => return Err(io::Error::from(io::ErrorKind::TimedOut)),
                Err(RecvTimeoutError::Disconnected) => return Ok(0),
            }
        }
        let n = inbox.spare.len().min(buffer.len());
        buffer[..n].copy_from_slice(&inbox.spare[..n]);
        inbox.spare.drain(..n);
        Ok(n)
    }
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let timeout = *self.0.read_timeout.lock().unwrap_or_else(PoisonError::into_inner);
        let started = self.0.inbox.lock().unwrap_or_else(PoisonError::into_inner).is_some();
        match timeout {
            None if !started => read_once_taken(|b| (&self.0.inner).read(b), buffer),
            _ => self.read_queued(buffer, timeout),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        (&self.0.inner).write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&self.0.inner).flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        PathBuf::from(format!(r"\\.\pipe\openstentor-test-{name}-{}", std::process::id()))
    }

    #[test]
    fn a_pipe_carries_both_ways_and_is_taken_once() {
        let path = scratch("both-ways");
        let listener = bind(&path).expect("bind");
        let server = thread::spawn(move || {
            let mut stream = accept(&listener).expect("accept");
            let mut word = [0u8; 4];
            stream.read_exact(&mut word).expect("read");
            stream.write_all(&word).expect("write");
            accept(&listener).expect("the second instance knocks");
        });
        let mut client = Stream::connect(&path).expect("connect");
        client.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
        client.write_all(b"ping").expect("write");
        let mut word = [0u8; 4];
        client.read_exact(&mut word).expect("read");
        assert_eq!(&word, b"ping");
        assert!(matches!(bind(&path), Err(BindError::AlreadyRunning)));
        server.join().expect("server");
    }

    #[test]
    fn a_pipe_nobody_opened_yet_is_read_again() {
        let mut tries = 0;
        let mut buffer = [0u8; 4];
        let read = |b: &mut [u8]| {
            tries += 1;
            if tries < 3 {
                return Err(io::Error::from_raw_os_error(NOBODY_YET));
            }
            b[0] = 7;
            Ok(1)
        };
        assert_eq!(read_once_taken(read, &mut buffer).expect("read"), 1);
        assert_eq!((tries, buffer[0]), (3, 7));
        let gone = read_once_taken(|_| Err(io::Error::from_raw_os_error(5)), &mut buffer);
        assert_eq!(gone.expect_err("another error").raw_os_error(), Some(5));
    }

    #[test]
    fn every_short_connection_gets_its_answer() {
        const CALLS: usize = 300;
        let path = scratch("short");
        let listener = bind(&path).expect("bind");
        thread::spawn(move || {
            while let Ok(mut stream) = accept(&listener) {
                thread::spawn(move || {
                    let mut word = [0u8; 4];
                    if stream.read_exact(&mut word).is_ok() {
                        let _ = stream.write_all(&word);
                    }
                });
            }
        });
        for n in 0..CALLS {
            let mut client = Stream::connect(&path).expect("connect");
            let word = (n as u32).to_le_bytes();
            client.write_all(&word).expect("write");
            let mut answer = [0u8; 4];
            client.read_exact(&mut answer).unwrap_or_else(|e| panic!("connection {n}: {e}"));
            assert_eq!(answer, word);
        }
    }

    #[test]
    fn a_silent_pipe_times_out_and_a_missing_one_is_not_found() {
        let path = scratch("silent");
        let _listener = bind(&path).expect("bind");
        let mut client = Stream::connect(&path).expect("connect");
        client.set_read_timeout(Some(Duration::from_millis(50))).expect("timeout");
        let error = client.read(&mut [0u8; 4]).expect_err("nothing was sent");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        let missing = Stream::connect(&scratch("missing")).expect_err("no such pipe");
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    }
}
