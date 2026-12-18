//! One destination, kept connected: opens the source connection, sends what the encoder makes,
//! and when the connection ends, waits (see [`super::backoff`]) and opens it again, until it is
//! stopped or the server says that waiting will not help (a wrong password).
//!
//! Everything here runs on a thread of the destination. The interface only reads a [`Link`].

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_i18n::tr;

use super::backoff::Backoff;
use super::encoder::{Packet, Shared};
use super::{Call, Destination, Failure, Output, Progress, Secret, output};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(8);
const WRITE_TIMEOUT: Duration = Duration::from_secs(10);
const CALL_TIMEOUT: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(100);

/// Where a destination stands, for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Not started.
    Idle,
    Connecting,
    Live {
        since: Instant,
    },
    /// The connection ended; another try is made at `at`.
    Retry {
        at: Instant,
        why: Failure,
    },
    /// The server said no, and no try will change that.
    Failed(Failure),
    Stopped,
}

impl Link {
    pub fn is_live(self) -> bool {
        matches!(self, Link::Live { .. })
    }

    pub fn is_failed(self) -> bool {
        matches!(self, Link::Failed(_) | Link::Retry { .. })
    }

    /// The state as a word that never changes: `off`, `connecting`, `live`, `retrying`, `failed`
    /// or `stopped`.
    pub fn code(self) -> &'static str {
        match self {
            Link::Idle => "off",
            Link::Connecting => "connecting",
            Link::Live { .. } => "live",
            Link::Retry { .. } => "retrying",
            Link::Failed(_) => "failed",
            Link::Stopped => "stopped",
        }
    }
}

/// `1:05` or `1:02:03`.
pub fn clock(duration: Duration) -> String {
    let s = duration.as_secs();
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// The state in words.
pub fn words(link: Link, now: Instant, bitrate: u32) -> String {
    match link {
        Link::Idle => tr!("Not started"),
        Link::Connecting => tr!("Connecting…"),
        Link::Live { since } => tr!(
            "Live for {time} at {kbps} kbit/s",
            time = clock(now.saturating_duration_since(since)),
            kbps = bitrate
        ),
        Link::Retry { at, why } => tr!(
            "{reason}. Trying again in {seconds} s",
            reason = why.words(),
            seconds = at.saturating_duration_since(now).as_secs() + 1
        ),
        Link::Failed(why) => why.words(),
        Link::Stopped => tr!("Stopped"),
    }
}

/// The text of the "now playing" and a counter that says when it changed.
#[derive(Default)]
pub struct Title {
    state: Mutex<(u64, String)>,
}

impl Title {
    pub fn set(&self, text: &str) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.1 != text {
            *state = (state.0 + 1, text.to_string());
        }
    }

    pub fn get(&self) -> (u64, String) {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// What a destination's thread needs.
pub struct Params {
    pub destination: Destination,
    pub secret: Secret,
    pub shared: Arc<Shared>,
    pub packets: Receiver<Packet>,
    pub link: Arc<Mutex<Link>>,
    pub stop: Arc<AtomicBool>,
    pub title: Arc<Title>,
    /// Bytes sent to the server, for the interface.
    pub sent: Arc<AtomicU64>,
}

fn set(link: &Mutex<Link>, value: Link) {
    *link.lock().unwrap_or_else(PoisonError::into_inner) = value;
}

fn pause(duration: Duration, stop: &AtomicBool) {
    let end = Instant::now() + duration;
    while !stop.load(Ordering::SeqCst) {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        thread::sleep(left.min(TICK));
    }
}

fn failure_of(error: &io::Error) -> Failure {
    match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Failure::NoAnswer,
        io::ErrorKind::ConnectionRefused
        | io::ErrorKind::NotFound
        | io::ErrorKind::AddrNotAvailable
        | io::ErrorKind::HostUnreachable
        | io::ErrorKind::NetworkUnreachable => Failure::Unreachable,
        _ => Failure::Closed,
    }
}

/// Connects to `host:port`, trying each address the name has.
pub fn connect(host: &str, port: u16, timeout: Duration) -> Result<TcpStream, Failure> {
    let addresses =
        (host.trim().trim_matches(['[', ']']), port).to_socket_addrs().map_err(|_| Failure::Unreachable)?;
    let mut last = Failure::Unreachable;
    for address in addresses {
        match TcpStream::connect_timeout(&address, timeout) {
            Ok(stream) => return Ok(stream),
            Err(e) => last = failure_of(&e),
        }
    }
    Err(last)
}

fn try_open(
    destination: &Destination,
    port: u16,
    mut exchange: Box<dyn super::Exchange>,
    stop: &AtomicBool,
) -> Result<TcpStream, Failure> {
    let mut stream = connect(&destination.host, port, CONNECT_TIMEOUT)?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
    let _ = stream.set_read_timeout(Some(TICK));
    stream.write_all(&exchange.opening()).map_err(|_| Failure::Closed)?;
    let started = Instant::now();
    let mut buffer = [0u8; 2048];
    loop {
        if stop.load(Ordering::SeqCst) {
            return Err(Failure::Closed);
        }
        match stream.read(&mut buffer) {
            Ok(0) => return Err(exchange.ended()),
            Ok(n) => match exchange.feed(&buffer[..n]) {
                Progress::Need => {}
                Progress::Failed(f) => return Err(f),
                Progress::Live(first) => {
                    stream.write_all(&first).map_err(|_| Failure::Closed)?;
                    return Ok(stream);
                }
            },
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                if started.elapsed() >= ANSWER_TIMEOUT {
                    return Err(match exchange.ended() {
                        Failure::Closed => Failure::NoAnswer,
                        other => other,
                    });
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(failure_of(&e)),
        }
    }
}

/// Opens a source connection to the server of `destination`, trying each way its kind knows.
pub fn open(
    output: &dyn Output,
    destination: &Destination,
    secret: &Secret,
    stop: &AtomicBool,
) -> Result<TcpStream, Failure> {
    let attempts = output.attempts(destination).max(1);
    let mut result = Err(Failure::Closed);
    for attempt in 0..attempts {
        result = try_open(
            destination,
            output.source_port(destination),
            output.exchange(destination, secret, attempt),
            stop,
        );
        if !matches!(result, Err(Failure::MethodRefused)) {
            break;
        }
    }
    result
}

/// Sends a call that sets the title, and ignores the answer: a server that does not take it
/// leaves the title as it was.
pub fn send_call(host: &str, call: &Call) -> bool {
    let Ok(mut stream) = connect(host, call.port, CALL_TIMEOUT) else { return false };
    let _ = stream.set_write_timeout(Some(CALL_TIMEOUT));
    let _ = stream.set_read_timeout(Some(CALL_TIMEOUT));
    if stream.write_all(&call.request).is_err() {
        return false;
    }
    let mut answer = [0u8; 512];
    stream
        .read(&mut answer)
        .is_ok_and(|n| super::http::status_line(&answer[..n]).is_some_and(|s| s.code == 200))
}

fn tell_title(params: &Params, output: &'static dyn Output, busy: &Arc<AtomicBool>, text: &str) {
    if text.is_empty() || busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(call) = output.title_call(&params.destination, &params.secret, text) else {
        busy.store(false, Ordering::SeqCst);
        return;
    };
    let host = params.destination.host.clone();
    let busy = busy.clone();
    thread::spawn(move || {
        send_call(&host, &call);
        busy.store(false, Ordering::SeqCst);
    });
}

/// Sends the audio until the connection fails or the stop is asked for.
fn pump(mut stream: TcpStream, params: &Params, output: &'static dyn Output) -> Failure {
    while params.packets.try_recv().is_ok() {}
    let head = params.shared.head.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if stream.write_all(&head).is_err() {
        return Failure::Closed;
    }
    let busy = Arc::new(AtomicBool::new(false));
    let mut told = 0;
    loop {
        if params.stop.load(Ordering::SeqCst) {
            return Failure::Closed;
        }
        let (version, text) = params.title.get();
        if version != told {
            told = version;
            tell_title(params, output, &busy, &text);
        }
        match params.packets.recv_timeout(Duration::from_millis(200)) {
            Ok(packet) => {
                if stream.write_all(&packet).is_err() {
                    return Failure::Closed;
                }
                params.sent.fetch_add(packet.len() as u64, Ordering::Relaxed);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Failure::Closed,
        }
    }
}

/// The loop of a destination.
pub fn run(params: Params) {
    let output = output(params.destination.kind);
    let mut backoff = Backoff::new();
    while !params.stop.load(Ordering::SeqCst) {
        set(&params.link, Link::Connecting);
        while !params.shared.ready.load(Ordering::SeqCst) && !params.stop.load(Ordering::SeqCst) {
            thread::sleep(TICK / 2);
        }
        if params.stop.load(Ordering::SeqCst) {
            break;
        }
        let wait = match open(output, &params.destination, &params.secret, &params.stop) {
            Ok(stream) => {
                let since = Instant::now();
                set(&params.link, Link::Live { since });
                let why = pump(stream, &params, output);
                if params.stop.load(Ordering::SeqCst) {
                    break;
                }
                let wait = backoff.after(since.elapsed());
                set(&params.link, Link::Retry { at: Instant::now() + wait, why });
                wait
            }
            Err(why) if why.retry() => {
                let wait = backoff.next_wait();
                set(&params.link, Link::Retry { at: Instant::now() + wait, why });
                wait
            }
            Err(why) => {
                set(&params.link, Link::Failed(why));
                return;
            }
        };
        pause(wait, &params.stop);
    }
    set(&params.link, Link::Stopped);
}

/// Starts the thread of a destination.
pub fn spawn(params: Params) -> JoinHandle<()> {
    thread::spawn(move || run(params))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_state_has_a_code() {
        use super::*;
        let now = Instant::now();
        let codes = [
            Link::Idle,
            Link::Connecting,
            Link::Live { since: now },
            Link::Retry { at: now, why: Failure::Closed },
            Link::Failed(Failure::WrongPassword),
            Link::Stopped,
        ]
        .map(Link::code);
        assert_eq!(codes, ["off", "connecting", "live", "retrying", "failed", "stopped"]);
    }

    use super::*;

    #[test]
    fn the_clock() {
        assert_eq!(clock(Duration::from_secs(5)), "0:05");
        assert_eq!(clock(Duration::from_secs(65)), "1:05");
        assert_eq!(clock(Duration::from_secs(3723)), "1:02:03");
    }

    #[test]
    fn the_words_of_each_state() {
        let now = Instant::now();
        assert_eq!(words(Link::Idle, now, 96), "Not started");
        assert_eq!(words(Link::Connecting, now, 96), "Connecting…");
        assert_eq!(
            words(Link::Live { since: now }, now + Duration::from_secs(75), 96),
            "Live for 1:15 at 96 kbit/s"
        );
        assert_eq!(
            words(Link::Retry { at: now + Duration::from_secs(4), why: Failure::Unreachable }, now, 96),
            "The server is unreachable. Trying again in 5 s"
        );
        assert_eq!(words(Link::Failed(Failure::WrongPassword), now, 96), "Refused: wrong password");
        assert_eq!(
            words(Link::Failed(Failure::MountInUse), now, 96),
            "Refused: the mount point is already in use"
        );
    }

    #[test]
    fn the_title_counter_moves_only_when_the_text_does() {
        let t = Title::default();
        assert_eq!(t.get().0, 0);
        t.set("Show");
        t.set("Show");
        assert_eq!(t.get(), (1, "Show".to_string()));
        t.set("Show 2");
        assert_eq!(t.get().0, 2);
    }

    #[test]
    fn io_errors_in_words() {
        assert_eq!(failure_of(&io::Error::from(io::ErrorKind::ConnectionRefused)), Failure::Unreachable);
        assert_eq!(failure_of(&io::Error::from(io::ErrorKind::TimedOut)), Failure::NoAnswer);
        assert_eq!(failure_of(&io::Error::from(io::ErrorKind::BrokenPipe)), Failure::Closed);
    }
}

/// What a test of the connection found, in words.
pub fn test_words(result: Result<(), Failure>) -> String {
    match result {
        Ok(()) => tr!("Connected: the server accepted the stream. Nothing was broadcast."),
        Err(why) => why.words(),
    }
}

/// Opens a source connection and closes it at once, to see whether the server takes it. It checks
/// the address, the port, the password and the mount point, not the audio.
pub fn test(destination: &Destination, secret: &Secret) -> Result<(), Failure> {
    let stop = AtomicBool::new(false);
    let stream = open(output(destination.kind), destination, secret, &stop)?;
    drop(stream);
    Ok(())
}

/// Runs [`test`] on a thread of its own; the answer comes on the channel.
pub fn spawn_test(destination: Destination, secret: Secret) -> Receiver<Result<(), Failure>> {
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(test(&destination, &secret));
    });
    rx
}
