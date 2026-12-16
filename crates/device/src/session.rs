use std::fmt;
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use openstentor_protocol::usb::{self, REPORT_SIZE, Reassembler};
use openstentor_protocol::{Change, DecodeError, Node, Value, apply, decode, encode};

use crate::guard::Refusal;
use crate::reconnect::{Patience, Stall, SystemClock, Watch, Watchdog};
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
    /// The session is open but the console can no longer be trusted: reconnect.
    Stalled(Stall),
    /// The guard did not let the write through. Nothing was sent and the session is as it was.
    Refused(Refusal),
}

impl SessionError {
    /// True when the session is over and the console has to be connected again.
    pub fn is_loss(&self) -> bool {
        matches!(self, SessionError::Io(_) | SessionError::Stalled(_))
    }
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SessionError::Io(e) => write!(f, "I/O error: {e}"),
            SessionError::Decode(e) => write!(f, "invalid message: {e}"),
            SessionError::Timeout => f.write_str("the console did not answer in time"),
            SessionError::Stalled(stall) => fmt::Display::fmt(stall, f),
            SessionError::Refused(refusal) => fmt::Display::fmt(refusal, f),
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
    unapplied: usize,
    /// A message could not be followed since the last full state.
    doubt: bool,
    watchdog: Watchdog,
}

/// Counters that tell whether a session is still trustworthy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Health {
    /// Messages skipped since the session started.
    pub rejected: usize,
    /// Consecutive messages skipped right now.
    pub decode_streak: usize,
    /// Harmless requests sent because the console was silent.
    pub probes: u32,
    /// True once a sleep of the computer was noticed.
    pub slept: bool,
}

impl Event {
    /// True when child positions of the tree may have changed, so that a path computed before
    /// may now lead to another node.
    pub fn is_structural(&self) -> bool {
        match self {
            Event::Name(_) => false,
            Event::FullSync => true,
            Event::Changed(change) => matches!(
                change,
                Change::FullSync(_)
                    | Change::ChildAdded { .. }
                    | Change::ChildRemoved { .. }
                    | Change::ChildMoved { .. }
            ),
        }
    }
}

/// Whether the place a change is about can have moved. The nodes of a list, such as the pads, shift
/// when one before them comes or goes; those under the root and the controls of the panel are always
/// there.
fn can_have_moved(tree: Option<&Node>, change: &Change) -> bool {
    let Change::PropertyChanged { path, .. } = change else { return true };
    let [root, _, ..] = path.as_slice() else { return false };
    tree.and_then(|t| t.children.get(*root)).is_none_or(|n| n.name != "PHYSICALINTERFACE")
}

impl<T: Transport> Session<T> {
    pub fn new(transport: T) -> Self {
        Session {
            transport,
            reassembler: Reassembler::default(),
            tree: None,
            name: None,
            rejected: 0,
            unapplied: 0,
            doubt: false,
            watchdog: Watchdog::new(Patience::default(), Arc::new(SystemClock)),
        }
    }

    /// Replaces the watchdog, for example to use shorter delays or another clock.
    pub fn set_watchdog(&mut self, watchdog: Watchdog) {
        self.watchdog = watchdog;
    }

    pub fn set_patience(&mut self, patience: Patience) {
        self.watchdog.set_patience(patience);
    }

    pub fn patience(&self) -> Patience {
        self.watchdog.patience()
    }

    pub fn health(&self) -> Health {
        Health {
            rejected: self.rejected,
            decode_streak: self.watchdog.streak(),
            probes: self.watchdog.probes(),
            slept: self.watchdog.slept(),
        }
    }

    /// Sends the harmless name request the console always answers.
    pub fn probe(&mut self) -> Result<(), SessionError> {
        self.transport.write_report(&usb::name_request())?;
        Ok(())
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
                Err(SessionError::Decode(_)) => {
                    self.rejected += 1;
                    self.watchdog.decoded(false);
                }
                Err(e) => return Err(e),
            }
        }
        match self.watchdog.check() {
            Watch::Quiet => Ok(events),
            Watch::Probe => {
                self.probe()?;
                Ok(events)
            }
            Watch::Stall(stall) => Err(SessionError::Stalled(stall)),
        }
    }

    fn handle(&mut self, report: &[u8]) -> Result<Option<Event>, SessionError> {
        self.watchdog.heard();
        if let Some(name) = usb::name_reply(report) {
            self.name = Some(name.clone());
            return Ok(Some(Event::Name(name)));
        }
        let Some(message) = self.reassembler.push(report) else { return Ok(None) };
        let change = decode(&message).inspect_err(|_| self.doubt = true)?;
        self.watchdog.decoded(true);
        if !apply(&mut self.tree, &change) && self.tree.is_some() {
            self.unapplied += 1;
            self.doubt = true;
        }
        Ok(Some(match change {
            Change::FullSync(_) => {
                self.doubt = false;
                Event::FullSync
            }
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
        self.check(&change)?;
        self.send(&encode(&change))?;
        apply(&mut self.tree, &change);
        Ok(())
    }

    /// Changes one property on the console and in the local mirror.
    /// The console does not echo changes back to the session that sent them.
    pub fn set_property(&mut self, path: Vec<usize>, name: &str, value: Value) -> Result<(), SessionError> {
        let change = Change::PropertyChanged { path, name: name.to_string(), value };
        self.check(&change)?;
        self.send(&encode(&change))?;
        apply(&mut self.tree, &change);
        Ok(())
    }

    fn check(&self, change: &Change) -> Result<(), Refusal> {
        if self.doubt && can_have_moved(self.tree.as_ref(), change) {
            return Err(Refusal::OutOfStep);
        }
        crate::guard::check(self.tree.as_ref(), change)
    }

    /// True from a message that could not be decoded or applied until the next full state: a node
    /// may have come or gone, and those after it in its list are no longer where the mirror has
    /// them. Writes to the nodes of a list are refused meanwhile. Ask for the state with
    /// [`resync`](crate::restore::execute::resync).
    pub fn in_doubt(&self) -> bool {
        self.doubt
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

    /// Messages of the console that the mirror could not follow, undecodable or about a node it
    /// does not have. When it grows, the mirror is no longer what the console has.
    pub fn out_of_step(&self) -> usize {
        self.rejected + self.unapplied
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }
}
