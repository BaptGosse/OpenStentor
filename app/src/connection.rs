//! The connection loop of the worker: finds the console, opens it, serves commands while it is
//! live, and gets back to a correct state after any interruption.
//!
//! ```text
//!  Searching ──console──▶ Connecting ──synced──▶ Connected
//!      ▲                      │ failed               │ lost (unplugged, stalled, slept…)
//!      │                      ▼                      ▼
//!      └──────────── Failed / NoAccess / Busy ◀── Resyncing
//! ```
//!
//! After any interruption the whole state is read again from the console: nothing queued on the
//! computer side is trusted. Commands sent while the console is away are dropped, and the user
//! is told how many.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use opencaster_device::diagnostics::{ConsoleFacts, Counters, Diagnostics, ErrorEntry, System};
use opencaster_device::discovery::{self, Bus, Choice, Console, ConsoleKey, Memory, known_product_ids};
use opencaster_device::reconnect::{Backoff, Clock, Patience, Reason, SystemClock, Watchdog};
use opencaster_device::remedy::{self, Remedy};
use opencaster_device::safety::{self, BootEnv, Protection};
use opencaster_device::transfer::{self, Storage, VolumeKind};
use opencaster_device::transport::{OpenError, is_disconnect};
use opencaster_device::{Health, SessionError, Transport};

use crate::backend::Backend;
use crate::board::BoardUpdate;
use crate::shows::{self, RestoreEvent, ShowsEvent};
use crate::transfers::{BatchRequest, BatchUpdate, failed_report};
use crate::worker::{
    Command, Context, Ended, FRAME, Link, Stage, TransferKind, TransferUpdate, Update, serve,
};

const MAX_ERRORS: usize = 32;
/// Time during which a refused open is assumed to be the system still applying permissions.
const PERMISSION_RACE: Duration = Duration::from_secs(3);
const PERMISSION_RETRY: Duration = Duration::from_millis(200);
/// How much longer the console may stay silent while it is in transfer mode.
const TRANSFER_PATIENCE: u32 = 4;

/// Makes the storage used by a transfer; the argument is true when it is only read.
pub type StorageMaker = Arc<dyn Fn(VolumeKind, bool) -> Box<dyn Storage> + Send + Sync>;

/// Every delay of the connection loop.
#[derive(Clone, Debug)]
pub struct Timings {
    pub patience: Patience,
    pub backoff: Backoff,
    pub connect_timeout: Duration,
    /// Pause after a presence change, so that the system finishes configuring the device.
    pub settle: Duration,
    /// Safety net: rescan this often while waiting for a console, in case an event was missed.
    pub rescan: Duration,
    /// Pause before looking again at a console that is refused or unprotected.
    pub recheck: Duration,
    /// A connection that ends sooner than this counts as a failure: the retry delay keeps growing.
    pub stable: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Timings {
            patience: Patience::default(),
            backoff: Backoff::default(),
            connect_timeout: Duration::from_secs(5),
            settle: Duration::from_millis(150),
            rescan: Duration::from_secs(10),
            recheck: Duration::from_secs(3),
            stable: Duration::from_secs(3),
        }
    }
}

/// Everything that depends on the operating system, so that tests can replace it.
pub struct Platform {
    pub bus: Arc<dyn Bus>,
    pub clock: Arc<dyn Clock>,
    pub timings: Timings,
    pub storage: StorageMaker,
    /// Measure audio levels (needs PipeWire).
    pub meters: bool,
}

impl Platform {
    pub fn system() -> Platform {
        Platform {
            bus: discovery::system_bus(),
            clock: Arc::new(SystemClock),
            timings: Timings::default(),
            storage: Arc::new(|kind: VolumeKind, read_only| {
                Box::new(if read_only || !kind.writable() {
                    transfer::Udisks::read_only()
                } else {
                    transfer::Udisks::new()
                })
            }),
            meters: cfg!(target_os = "linux"),
        }
    }
}

/// A console as the interface shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleInfo {
    pub key: ConsoleKey,
    pub name: String,
    pub mode: &'static str,
    pub support: &'static str,
    pub port: String,
    pub firmware: Option<String>,
}

impl ConsoleInfo {
    fn of(console: &Console) -> ConsoleInfo {
        ConsoleInfo {
            key: console.key(),
            name: console.name(),
            mode: console.mode.label(),
            support: console.support.label(),
            port: format!("usb {}", console.port),
            firmware: console.firmware.clone(),
        }
    }
}

/// Everything the interface needs to explain the state of the connection.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectionInfo {
    pub link: Link,
    /// Why the previous connection ended, while it is being restored.
    pub reason: Option<Reason>,
    /// The console being used or tried.
    pub console: Option<ConsoleInfo>,
    /// Consoles to choose from when [`Link::ChoiceNeeded`].
    pub choices: Vec<ConsoleInfo>,
    /// What the user can do, with exact commands where there are some.
    pub remedy: Option<Remedy>,
    /// Failed attempts in a row.
    pub attempt: u32,
    /// Delay before the next attempt.
    pub retry_in: Option<Duration>,
    /// Freeze protection of the console in use.
    pub protection: Option<Protection>,
    /// Commands discarded while the console was away, reported once the console is back.
    pub dropped_commands: u32,
}

impl ConnectionInfo {
    fn new(link: Link) -> ConnectionInfo {
        ConnectionInfo {
            link,
            reason: None,
            console: None,
            choices: Vec::new(),
            remedy: None,
            attempt: 0,
            retry_in: None,
            protection: None,
            dropped_commands: 0,
        }
    }

    /// One line for places that only have room for text.
    pub fn detail(&self) -> String {
        match (&self.remedy, self.reason) {
            (Some(remedy), _) => remedy.title.clone(),
            (None, Some(reason)) => reason.text().to_string(),
            (None, None) => String::new(),
        }
    }

    fn same_state(&self, other: &ConnectionInfo) -> bool {
        self.link == other.link
            && self.reason == other.reason
            && self.console.as_ref().map(|c| c.key) == other.console.as_ref().map(|c| c.key)
            && self.remedy.as_ref().map(|r| r.problem) == other.remedy.as_ref().map(|r| r.problem)
            && self.choices.len() == other.choices.len()
            && self.dropped_commands == other.dropped_commands
    }
}

/// How a connection ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub reason: Reason,
    pub detail: String,
}

impl From<&io::Error> for Loss {
    fn from(e: &io::Error) -> Self {
        let reason = if is_disconnect(e) { Reason::Unplugged } else { Reason::Io };
        Loss { reason, detail: e.to_string() }
    }
}

impl From<&SessionError> for Loss {
    fn from(e: &SessionError) -> Self {
        match e {
            SessionError::Io(e) => Loss::from(e),
            SessionError::Stalled(stall) => Loss { reason: (*stall).into(), detail: e.to_string() },
            other => Loss { reason: Reason::Io, detail: other.to_string() },
        }
    }
}

struct Ledger {
    system: System,
    counters: Counters,
    errors: Vec<(Instant, Reason)>,
    link: &'static str,
    since: Option<Instant>,
    console: Option<ConsoleFacts>,
}

impl Ledger {
    fn report(&self, live: Option<Health>) -> String {
        let mut d = Diagnostics::new(env!("CARGO_PKG_VERSION"), self.system.clone());
        d.console = self.console.clone();
        d.link = self.link.to_string();
        d.connected_for = self.since.map(|t| t.elapsed());
        d.counters = self.counters;
        if let Some(h) = live {
            d.counters.probes += h.probes;
            d.counters.rejected_messages += u32::try_from(h.rejected).unwrap_or(u32::MAX);
        }
        let entries: Vec<ErrorEntry> = self
            .errors
            .iter()
            .map(|(at, reason)| ErrorEntry { reason: *reason, ago: at.elapsed() })
            .collect();
        d.set_errors(&entries);
        d.render()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn link_code(link: Link) -> &'static str {
    match link {
        Link::Searching => "searching",
        Link::ProtectionNeeded => "protection-needed",
        Link::Connecting => "connecting",
        Link::Resyncing => "resyncing",
        Link::Connected => "connected",
        Link::Demo => "demo",
        Link::Unsupported => "unsupported",
        Link::Failed => "failed",
        Link::NoAccess => "no-access",
        Link::Busy => "busy",
        Link::ChoiceNeeded => "choice-needed",
    }
}

/// File whose presence says that the console may still be in transfer mode.
#[derive(Clone, Debug)]
pub struct TransferMarker {
    path: PathBuf,
}

impl TransferMarker {
    pub fn new(state_dir: &std::path::Path) -> TransferMarker {
        TransferMarker { path: state_dir.join("transfer-mode") }
    }

    pub fn exists(&self) -> bool {
        self.path.exists()
    }

    fn set(&self) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&self.path, b"1");
    }

    fn clear(&self) {
        if self.path.exists() {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

fn in_transfer_mode<T: Transport>(backend: &Backend<T>) -> bool {
    backend.tree().and_then(transfer::transfer_mode).is_some_and(|m| m != transfer::TRANSFER_OFF)
}

/// Takes the console out of transfer mode when it, or the marker left by a previous run, says it
/// may be in it. Returns true when the console was asked to leave.
pub fn recover_transfer_mode<T: Transport>(
    backend: &mut Backend<T>,
    marker: &TransferMarker,
) -> Result<bool, SessionError> {
    if !in_transfer_mode(backend) && !marker.exists() {
        return Ok(false);
    }
    if let Some(tree) = backend.tree() {
        let writes = transfer::leave_writes(tree);
        let edit: crate::pages::EditFn = Box::new(move |_| writes);
        backend.edit(edit)?;
    }
    marker.clear();
    Ok(true)
}

/// Keeps the marker file in step with the console's transfer mode, and gives the console more
/// time to answer while it is busy with its storage.
struct TransferWatch {
    marker: TransferMarker,
    marked: bool,
    relaxed: bool,
    base: Patience,
}

impl TransferWatch {
    fn observe<T: Transport>(&mut self, backend: &mut Backend<T>) {
        let on = in_transfer_mode(backend);
        if on != self.marked {
            if on {
                self.marker.set();
            } else {
                self.marker.clear();
            }
            self.marked = on;
        }
        if on != self.relaxed {
            backend.set_patience(if on { self.base.relaxed(TRANSFER_PATIENCE) } else { self.base });
            self.relaxed = on;
        }
    }
}

enum Wait {
    Stop,
    Presence,
    Choose(ConsoleKey),
    Elapsed,
}

enum Attempt {
    Ready(Box<Backend<Box<dyn Transport>>>),
    /// Try again after this delay, or sooner if a console is plugged.
    Retry(Duration),
    Stopped,
}

struct Loop<'a> {
    platform: Platform,
    rx: &'a Receiver<Command>,
    notify: &'a dyn Fn(Update),
    ctx: &'a Context,
    memory: Memory,
    marker: TransferMarker,
    ledger: Arc<Mutex<Ledger>>,
    backoff: Backoff,
    remembered: Option<ConsoleKey>,
    picked: Option<ConsoleKey>,
    last: Option<(ConsoleKey, u16)>,
    loss: Option<Reason>,
    shown: Option<ConnectionInfo>,
    dropped: u32,
    boot: Option<BootEnv>,
    presence_at: Instant,
}

/// Runs until the worker is stopped.
pub(crate) fn run(
    platform: Platform,
    state_dir: PathBuf,
    rx: &Receiver<Command>,
    notify: &dyn Fn(Update),
    ctx: &Context,
) {
    if !platform.bus.supported() {
        notify(Update::Link { link: Link::Unsupported, detail: String::new() });
        while !matches!(rx.recv(), Ok(Command::Stop) | Err(_)) {}
        return;
    }
    let memory = Memory::new(&state_dir);
    let ledger = Arc::new(Mutex::new(Ledger {
        system: System::probe(),
        counters: Counters::default(),
        errors: Vec::new(),
        link: "searching",
        since: None,
        console: None,
    }));
    let wake = {
        let jobs = ctx.jobs.clone();
        Arc::new(move || {
            let _ = jobs.send(Command::Presence);
        })
    };
    let _watch = platform.bus.watch(wake);
    let backoff = platform.timings.backoff.clone();
    let mut lp = Loop {
        platform,
        rx,
        notify,
        ctx,
        remembered: memory.load(),
        memory,
        marker: TransferMarker::new(&state_dir),
        ledger,
        backoff,
        picked: None,
        last: None,
        loss: None,
        shown: None,
        dropped: 0,
        boot: None,
        presence_at: Instant::now(),
    };
    lp.main();
}

impl Loop<'_> {
    fn show(&mut self, info: ConnectionInfo) {
        let detail = info.detail();
        self.show_with(info, detail);
    }

    fn show_with(&mut self, info: ConnectionInfo, detail: String) {
        {
            let mut ledger = lock(&self.ledger);
            ledger.link = link_code(info.link);
            if info.link != Link::Connected {
                ledger.since = None;
            }
        }
        if self.shown.as_ref().is_some_and(|s| s.same_state(&info)) {
            return;
        }
        (self.notify)(Update::Link { link: info.link, detail });
        (self.notify)(Update::Connection(info.clone()));
        self.shown = Some(info);
    }

    fn info(&self, link: Link, console: &Console, reason: Option<Reason>) -> ConnectionInfo {
        let mut info = ConnectionInfo::new(link);
        info.reason = reason;
        info.console = Some(ConsoleInfo::of(console));
        info.attempt = self.backoff.attempts();
        info.dropped_commands = self.dropped;
        info
    }

    fn record(&mut self, reason: Reason, health: Option<Health>) {
        let mut ledger = lock(&self.ledger);
        ledger.errors.push((Instant::now(), reason));
        let extra = ledger.errors.len().saturating_sub(MAX_ERRORS);
        ledger.errors.drain(..extra);
        match reason {
            Reason::NoAnswer | Reason::DecodeErrors => ledger.counters.stalls += 1,
            Reason::Slept => ledger.counters.sleeps += 1,
            _ => {}
        }
        if let Some(h) = health {
            ledger.counters.probes += h.probes;
            ledger.counters.rejected_messages += u32::try_from(h.rejected).unwrap_or(u32::MAX);
        }
    }

    /// Answers a command that arrived while no console is connected.
    fn refuse(&mut self, command: Command) {
        let gone = "the console is not connected";
        match command {
            Command::SaveShow { .. } | Command::SaveShowWith(_) => {
                (self.notify)(Update::Saved(Err(gone.into())))
            }
            Command::Restore(_) => self.refuse_restore(false),
            Command::UndoRestore(_) => self.refuse_restore(true),
            Command::CompareShow { path, purpose } => {
                (self.notify)(Update::Compared { path, purpose, result: Err(gone.into()) })
            }
            Command::AssignSound(request) => self.refuse_transfer(request.pad_index, TransferKind::Assign),
            Command::ApplySpeed { pad_index, .. } => self.refuse_transfer(pad_index, TransferKind::Assign),
            Command::FetchSound { pad_index } => self.refuse_transfer(pad_index, TransferKind::Fetch),
            Command::Batch(BatchRequest { id, .. })
            | Command::PadOperation { id, .. }
            | Command::ImportBoard { id, .. } => {
                self.dropped += 1;
                (self.notify)(Update::Batch(BatchUpdate::Finished(failed_report(id, gone))));
            }
            Command::ExportBoard { id, .. } => {
                (self.notify)(Update::Board(BoardUpdate::Exported { id, result: Err(gone.into()) }));
            }
            Command::PreviewBoard { id, .. } => {
                (self.notify)(Update::Board(BoardUpdate::Preview { id, result: Err(gone.into()) }));
            }
            Command::Diagnose => {
                let text = lock(&self.ledger).report(None);
                (self.notify)(Update::Diagnostics(text));
            }
            Command::SetLevel { .. }
            | Command::ToggleMute { .. }
            | Command::StepBank(_)
            | Command::Edit(_)
            | Command::Press(_) => self.dropped += 1,
            Command::CancelTransfer
            | Command::Job(_)
            | Command::Presence
            | Command::ChooseConsole(_)
            | Command::Stop => {}
        }
    }

    fn refuse_restore(&mut self, undo: bool) {
        self.dropped += 1;
        let outcome = shows::refused(undo, "the console is not connected");
        (self.notify)(Update::Shows(ShowsEvent::Restore(RestoreEvent::Finished(Box::new(outcome)))));
    }

    fn refuse_transfer(&mut self, pad_index: i32, kind: TransferKind) {
        self.dropped += 1;
        (self.notify)(Update::Transfer(TransferUpdate {
            pad_index,
            kind,
            stage: Stage::Failed,
            detail: "the console is not connected".into(),
        }));
    }

    /// Waits up to `delay` for something that matters, answering commands meant for a console.
    fn wait(&mut self, delay: Duration) -> Wait {
        let deadline = Instant::now() + delay;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.rx.recv_timeout(left) {
                Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => return Wait::Stop,
                Ok(Command::Presence) => {
                    self.presence_at = Instant::now();
                    return if self.settle() { Wait::Stop } else { Wait::Presence };
                }
                Ok(Command::ChooseConsole(key)) => return Wait::Choose(key),
                Ok(other) => self.refuse(other),
                Err(RecvTimeoutError::Timeout) => return Wait::Elapsed,
            }
        }
    }

    /// Lets the system finish configuring a device that just changed; true when asked to stop.
    fn settle(&mut self) -> bool {
        let deadline = Instant::now() + self.platform.timings.settle;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.rx.recv_timeout(left) {
                Ok(Command::Stop) | Err(RecvTimeoutError::Disconnected) => return true,
                Ok(Command::Presence) => {}
                Ok(other) => self.refuse(other),
                Err(RecvTimeoutError::Timeout) => return false,
            }
        }
    }

    /// Drops what was queued while the console was away, so that nothing is applied late to a
    /// console that is in another state. True when asked to stop.
    fn discard_queued(&mut self) -> bool {
        loop {
            match self.rx.try_recv() {
                Ok(Command::Stop) | Err(TryRecvError::Disconnected) => return true,
                Ok(Command::ChooseConsole(key)) => self.picked = Some(key),
                Ok(other) => self.refuse(other),
                Err(TryRecvError::Empty) => return false,
            }
        }
    }

    fn boot_env(&mut self) -> BootEnv {
        self.boot.get_or_insert_with(BootEnv::probe).clone()
    }

    fn choose(&mut self, key: ConsoleKey) {
        self.picked = Some(key);
        self.remembered = Some(key);
        let _ = self.memory.save(key);
        self.backoff.reset();
    }

    /// Waits for a presence change, a choice or the safety-net rescan; true when stopped.
    fn idle(&mut self) -> bool {
        match self.wait(self.platform.timings.rescan) {
            Wait::Stop => true,
            Wait::Choose(key) => {
                self.choose(key);
                false
            }
            Wait::Presence => {
                self.backoff.reset();
                false
            }
            Wait::Elapsed => false,
        }
    }

    fn main(&mut self) {
        let mut retry = Duration::ZERO;
        loop {
            if !retry.is_zero() {
                match self.wait(retry) {
                    Wait::Stop => return,
                    Wait::Presence => self.backoff.reset(),
                    Wait::Choose(key) => self.choose(key),
                    Wait::Elapsed => {}
                }
            }
            retry = Duration::ZERO;
            let found = self.platform.bus.scan();
            let console = match discovery::choose(&found, self.picked.or(self.remembered)) {
                Choice::Nobody => {
                    let mut info = ConnectionInfo::new(Link::Searching);
                    info.reason = self.loss;
                    info.remedy = Some(remedy::gone());
                    info.dropped_commands = self.dropped;
                    self.show(info);
                    if self.idle() {
                        return;
                    }
                    continue;
                }
                Choice::Ask(list) => {
                    let mut info = ConnectionInfo::new(Link::ChoiceNeeded);
                    info.choices = list.into_iter().map(ConsoleInfo::of).collect();
                    info.remedy = Some(remedy::several());
                    self.show(info);
                    if self.idle() {
                        return;
                    }
                    continue;
                }
                Choice::Use(console) => console.clone(),
            };
            match self.connect(&console) {
                Attempt::Stopped => return,
                Attempt::Retry(delay) => retry = delay,
                Attempt::Ready(backend) => {
                    let started = Instant::now();
                    match self.serve(*backend, &console) {
                        Ended::Stopped => return,
                        Ended::Switch(key) => {
                            self.choose(key);
                            self.loss = None;
                        }
                        Ended::Lost(_) if started.elapsed() < self.platform.timings.stable => {
                            retry = self.backoff.next_delay()
                        }
                        Ended::Lost(_) => self.backoff.reset(),
                    }
                }
            }
        }
    }

    fn open(&mut self, console: &Console, reason: Option<Reason>) -> Result<Box<dyn Transport>, Attempt> {
        let recheck = self.platform.timings.recheck;
        let mut quick = 0;
        loop {
            match self.platform.bus.open(console) {
                Ok(transport) => return Ok(transport),
                Err(OpenError::NoAccess) if quick < 5 && self.presence_at.elapsed() < PERMISSION_RACE => {
                    quick += 1;
                    if let Wait::Stop = self.wait(PERMISSION_RETRY) {
                        return Err(Attempt::Stopped);
                    }
                }
                Err(OpenError::NoAccess) => {
                    let mut info = self.info(Link::NoAccess, console, reason);
                    info.remedy = Some(remedy::no_access());
                    info.retry_in = Some(recheck);
                    self.show(info);
                    return Err(Attempt::Retry(recheck));
                }
                Err(OpenError::Busy) => {
                    let holders = self.platform.bus.holders(console);
                    let mut info = self.info(Link::Busy, console, reason);
                    info.remedy = Some(remedy::busy(&holders));
                    info.retry_in = Some(recheck);
                    self.show(info);
                    return Err(Attempt::Retry(recheck));
                }
                Err(OpenError::Gone) => {
                    let delay = self.backoff.next_delay();
                    self.loss = Some(Reason::Unplugged);
                    return Err(Attempt::Retry(delay));
                }
                Err(OpenError::Other(e)) => {
                    let loss = Loss::from(&e);
                    let delay = self.backoff.next_delay();
                    let mut info = self.info(Link::Failed, console, Some(loss.reason));
                    info.retry_in = Some(delay);
                    self.record(loss.reason, None);
                    self.show(info);
                    return Err(Attempt::Retry(delay));
                }
            }
        }
    }

    fn connect(&mut self, console: &Console) -> Attempt {
        let timings = self.platform.timings.clone();
        let reason = match self.last {
            Some((key, pid)) if key == console.key() && pid != console.product_id => {
                Some(Reason::ModeChanged)
            }
            _ => self.loss,
        };
        if !self.platform.bus.protection(console).is_safe() {
            let mut ids = known_product_ids();
            if !ids.contains(&console.product_id) {
                ids.push(console.product_id);
            }
            let mut info = self.info(Link::ProtectionNeeded, console, reason);
            info.remedy = Some(safety::freeze_remedy(&self.boot_env(), &ids));
            info.retry_in = Some(timings.recheck);
            self.show(info);
            return Attempt::Retry(timings.recheck);
        }
        let transport = match self.open(console, reason) {
            Ok(t) => t,
            Err(attempt) => return attempt,
        };
        let link = if reason.is_some() { Link::Resyncing } else { Link::Connecting };
        let info = self.info(link, console, reason);
        self.show(info);
        let mut backend = match Backend::connect(transport, console.firmware.clone(), timings.connect_timeout)
        {
            Ok(b) => b,
            Err(e) => {
                let timed_out = matches!(e, SessionError::Timeout);
                let failure = if timed_out { Reason::NoAnswer } else { Loss::from(&e).reason };
                let holders = if timed_out { self.platform.bus.holders(console) } else { Vec::new() };
                let delay = self.backoff.next_delay();
                let link = if holders.is_empty() { Link::Failed } else { Link::Busy };
                let mut info = self.info(link, console, Some(failure));
                info.remedy = (!holders.is_empty()).then(|| remedy::busy(&holders));
                info.retry_in = Some(delay);
                self.record(failure, None);
                self.show(info);
                return Attempt::Retry(delay);
            }
        };
        backend.set_watchdog(Watchdog::new(timings.patience, self.platform.clock.clone()));
        if let Err(e) = recover_transfer_mode(&mut backend, &self.marker) {
            let delay = self.backoff.next_delay();
            self.record(Loss::from(&e).reason, None);
            return Attempt::Retry(delay);
        }
        if self.discard_queued() {
            return Attempt::Stopped;
        }
        Attempt::Ready(Box::new(backend))
    }

    fn serve(&mut self, mut backend: Backend<Box<dyn Transport>>, console: &Console) -> Ended {
        let key = console.key();
        let protection = self.platform.bus.protection(console);
        {
            let mut ledger = lock(&self.ledger);
            ledger.counters.connections += 1;
            if self.last.is_some() {
                ledger.counters.reconnects += 1;
            }
            ledger.since = Some(Instant::now());
            ledger.console = Some(ConsoleFacts::of(console, Some(protection)));
        }
        let report = self.ledger.clone();
        backend.set_diagnose(Arc::new(move |health| lock(&report).report(Some(health))));
        self.last = Some((key, console.product_id));
        if self.remembered != Some(key) {
            self.remembered = Some(key);
            let _ = self.memory.save(key);
        }
        let mut info = self.info(Link::Connected, console, None);
        info.protection = Some(protection);
        self.loss = None;
        let device = backend.device().to_string();
        self.show_with(info, device);
        self.dropped = 0;

        let mut meters = if self.platform.meters { crate::worker::meter_source() } else { None };
        let mut next_meter = Instant::now();
        let mut watch = TransferWatch {
            marker: self.marker.clone(),
            marked: in_transfer_mode(&backend),
            relaxed: false,
            base: self.platform.timings.patience,
        };
        let notify = self.notify;
        let tick = |b: &mut Backend<Box<dyn Transport>>| {
            watch.observe(b);
            if let Some(source) = meters.as_mut()
                && Instant::now() >= next_meter
            {
                next_meter = Instant::now() + FRAME;
                notify(Update::Meters(source()));
            }
        };
        let ended = serve(&mut backend, self.rx, self.notify, self.ctx, &*self.platform.storage, tick);
        let health = backend.health();
        drop(backend);
        match ended {
            Ended::Lost(loss) => {
                let reason = if health.slept { Reason::Slept } else { loss.reason };
                self.record(reason, Some(health));
                self.loss = Some(reason);
                if reason != Reason::Unplugged {
                    let info = self.info(Link::Resyncing, console, Some(reason));
                    self.show(info);
                }
                Ended::Lost(Loss { reason, detail: loss.detail })
            }
            other => other,
        }
    }
}
