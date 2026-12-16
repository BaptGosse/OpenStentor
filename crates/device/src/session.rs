use std::fmt;
use std::io;
use std::time::{Duration, Instant};

use opencaster_protocol::usb::{self, REPORT_SIZE, Reassembler};
use opencaster_protocol::{Change, DecodeError, Node, Value, apply, decode, encode};

use crate::transport::Transport;

const DRAIN_LIMIT: usize = 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Answer to the name request sent when the session starts.
    Name(String),
    /// The whole state was received; the mirror has been replaced.
    FullSync,
    /// An incremental change, already applied to the mirror.
    Changed(Change),
}

#[derive(Debug)]
pub enum SessionError {
    Io(io::Error),
    Decode(DecodeError),
    Timeout,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SessionError::Io(e) => write!(f, "I/O error: {e}"),
            SessionError::Decode(e) => write!(f, "invalid message: {e}"),
            SessionError::Timeout => f.write_str("the console did not answer in time"),
        }
    }
}

impl std::error::Error for SessionError {}

impl From<io::Error> for SessionError {
    fn from(e: io::Error) -> Self {
        SessionError::Io(e)
    }
}

impl From<DecodeError> for SessionError {
    fn from(e: DecodeError) -> Self {
        SessionError::Decode(e)
    }
}

/// A live session that keeps a local mirror of the console state tree.
pub struct Session<T: Transport> {
    transport: T,
    reassembler: Reassembler,
    tree: Option<Node>,
    name: Option<String>,
    rejected: usize,
}

impl<T: Transport> Session<T> {
    pub fn new(transport: T) -> Self {
        Session { transport, reassembler: Reassembler::default(), tree: None, name: None, rejected: 0 }
    }

    /// Sends the name request and opens the session; the console answers with a full sync.
    pub fn start(&mut self) -> Result<(), SessionError> {
        self.transport.write_report(&usb::name_request())?;
        self.send(&usb::SESSION_OPEN)
    }

    fn send(&mut self, message: &[u8]) -> Result<(), SessionError> {
        for report in usb::to_reports(message).chunks(REPORT_SIZE) {
            self.transport.write_report(report)?;
        }
        Ok(())
    }

    /// Reads at most one report and returns the event it completes, if any.
    pub fn poll(&mut self, timeout: Duration) -> Result<Option<Event>, SessionError> {
        match self.transport.read_report(timeout)? {
            Some(report) => self.handle(&report),
            None => Ok(None),
        }
    }

    /// Reads every report already available, waiting up to `timeout` for the first one.
    /// Messages that cannot be decoded are skipped and counted by [`Session::rejected`].
    pub fn drain(&mut self, timeout: Duration) -> Result<Vec<Event>, SessionError> {
        let mut events = Vec::new();
        let mut wait = timeout;
        for _ in 0..DRAIN_LIMIT {
            let Some(report) = self.transport.read_report(wait)? else { break };
            wait = Duration::ZERO;
            match self.handle(&report) {
                Ok(Some(event)) => events.push(event),
                Ok(None) => {}
                Err(SessionError::Decode(_)) => self.rejected += 1,
                Err(e) => return Err(e),
            }
        }
        Ok(events)
    }

    fn handle(&mut self, report: &[u8]) -> Result<Option<Event>, SessionError> {
        if let Some(name) = usb::name_reply(report) {
            self.name = Some(name.clone());
            return Ok(Some(Event::Name(name)));
        }
        let Some(message) = self.reassembler.push(report) else { return Ok(None) };
        let change = decode(&message)?;
        apply(&mut self.tree, &change);
        Ok(Some(match change {
            Change::FullSync(_) => Event::FullSync,
            other => Event::Changed(other),
        }))
    }

    /// Processes reports until a full sync arrives.
    pub fn wait_full_sync(&mut self, timeout: Duration) -> Result<&Node, SessionError> {
        let deadline = Instant::now() + timeout;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            if let Some(Event::FullSync) = self.poll(left.min(Duration::from_millis(250)))? {
                break;
            }
        }
        self.tree.as_ref().ok_or(SessionError::Timeout)
    }

    /// Sends any change (property, child added, removed or moved) and applies it to the local mirror.
    /// The console does not echo changes back to the session that sent them.
    pub fn send_change(&mut self, change: Change) -> Result<(), SessionError> {
        self.send(&encode(&change))?;
        apply(&mut self.tree, &change);
        Ok(())
    }

    /// Changes one property on the console and in the local mirror.
    /// The console does not echo changes back to the session that sent them.
    pub fn set_property(&mut self, path: Vec<usize>, name: &str, value: Value) -> Result<(), SessionError> {
        let change = Change::PropertyChanged { path, name: name.to_string(), value };
        self.send(&encode(&change))?;
        apply(&mut self.tree, &change);
        Ok(())
    }

    pub fn tree(&self) -> Option<&Node> {
        self.tree.as_ref()
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Number of messages skipped by [`Session::drain`] because they could not be decoded.
    pub fn rejected(&self) -> usize {
        self.rejected
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }
}
