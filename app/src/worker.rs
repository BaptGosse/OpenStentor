//! Background thread that finds the console, keeps the session alive and runs commands.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use opencaster_device::audio_cache;
use opencaster_device::discovery::ConsoleKey;
use opencaster_device::transfer::{self, Placed, Speed, Storage};
use opencaster_device::{SessionError, SimulatedConsole, SimulatedVolume, Transport};

use crate::backend::Backend;
use crate::connection::{self, ConnectionInfo, Loss, Platform};
use crate::meters::{FLOOR_DB, Level, Source as MeterSource, Track};
use crate::shows::{Comparison, RestoreJob, ShowsEvent};
use crate::view::ConsoleState;

pub(crate) const FRAME: Duration = Duration::from_millis(33);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const ENTER_TIMEOUT: Duration = Duration::from_secs(10);
const ATTACH_TIMEOUT: Duration = Duration::from_secs(45);
/// Longest time the console may stay in transfer mode before it is taken out of it.
const MAX_TRANSFER: Duration = Duration::from_secs(15 * 60);
/// Folder of the cache holding converted and downloaded pad sounds.
pub const CONVERTED_DIR: &str = "converted";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Searching,
    ProtectionNeeded,
    Connecting,
    /// Getting the console back after an interruption: the whole state is read again.
    Resyncing,
    Connected,
    Demo,
    Unsupported,
    Failed,
    /// The system refuses to open the console (udev rule missing).
    NoAccess,
    /// Another program holds the console.
    Busy,
    /// Several consoles are connected and none was chosen yet.
    ChoiceNeeded,
}

/// Audio levels: one per strip (physical then virtual) and the main mix.
#[derive(Clone, Debug, PartialEq)]
pub struct MeterFrame {
    pub strips: Vec<Level>,
    pub main: Level,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Link {
        link: Link,
        detail: String,
    },
    /// Structured state of the connection: reason, remedy, consoles to choose from.
    Connection(ConnectionInfo),
    /// The plain text diagnostics report asked with [`Command::Diagnose`].
    Diagnostics(String),
    State(ConsoleState),
    Meters(MeterFrame),
    Saved(Result<PathBuf, String>),
    Compared {
        path: PathBuf,
        purpose: Purpose,
        result: Result<Box<Comparison>, String>,
    },
    Transfer(TransferUpdate),
    Shows(ShowsEvent),
}

/// Progress of a sound file assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Preparing,
    Entering,
    Waiting,
    Copying,
    Leaving,
    Done,
    Failed,
    Cancelled,
}

impl Stage {
    /// Number used by the user interface; 0 means no transfer.
    pub fn code(self) -> i32 {
        match self {
            Stage::Preparing => 1,
            Stage::Entering => 2,
            Stage::Waiting => 3,
            Stage::Copying => 4,
            Stage::Leaving => 5,
            Stage::Done => 6,
            Stage::Failed => 7,
            Stage::Cancelled => 8,
        }
    }

    pub fn is_final(self) -> bool {
        matches!(self, Stage::Done | Stage::Failed | Stage::Cancelled)
    }
}

/// What a transfer does with the console's storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferKind {
    /// Sends a sound file to a pad.
    Assign,
    /// Copies a pad's sound file to this computer; nothing is written to the console's storage.
    Fetch,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransferUpdate {
    pub pad_index: i32,
    pub kind: TransferKind,
    pub stage: Stage,
    pub detail: String,
}

/// Sends `source` to pad `pad_index`, creating a sound pad in an empty slot. `typed_name` is the
/// name in the editor; the file name is used when it is empty or the default one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssignSound {
    pub pad_index: i32,
    pub source: PathBuf,
    pub typed_name: String,
}

/// Message from a transfer thread to the connection thread.
pub struct Job(JobMessage);

enum Outcome {
    Done { placed: Option<Placed>, warning: Option<String> },
    Failed(String),
    Cancelled,
}

enum JobMessage {
    Stage(Stage),
    Enter(Sender<Result<(), String>>),
    Finish(Outcome),
}

/// Why a saved show is compared with the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Show the differences only.
    Compare,
    /// Show the differences before a restore, which waits for confirmation.
    Restore,
    /// Check the console after a restore.
    Verify,
}

/// A show to save with its descriptive data.
#[derive(Clone, Debug, Default)]
pub struct SaveShow {
    pub include_sensitive: bool,
    /// Stores the pad sounds that have a local copy, which makes a `.ocshow` file.
    pub include_sounds: bool,
    pub name: Option<String>,
    pub notes: String,
    pub tags: Vec<String>,
}

pub enum Command {
    SaveShow {
        include_sensitive: bool,
    },
    CompareShow {
        path: PathBuf,
        purpose: Purpose,
    },
    /// Saves the show with notes and tags, optionally with the pad sounds that have a local copy.
    SaveShowWith(SaveShow),
    /// Restores a saved show in stages, after a safety backup.
    Restore(Box<RestoreJob>),
    /// Undoes the last restore from its safety backup. The controls pause or cancel it.
    UndoRestore(Box<opencaster_device::restore::execute::Controls>),
    SetLevel {
        strip: usize,
        level: f32,
    },
    ToggleMute {
        strip: usize,
    },
    StepBank(i32),
    Edit(crate::pages::EditFn),
    /// Pad slot of the selected bank, or physical strip for listen.
    Press(opencaster_device::controls::Button),
    AssignSound(AssignSound),
    /// Renders the local copy of a sound pad's sound at another speed, from its original, and
    /// sends it back to the same pad. The pad keeps its name, colour, gain and envelope.
    ApplySpeed {
        pad_index: i32,
        speed: Speed,
    },
    /// Copies the sound file of a pad from the console into the cache, read-only.
    FetchSound {
        pad_index: i32,
    },
    CancelTransfer,
    Job(Job),
    /// A console may have been plugged, unplugged or changed mode.
    Presence,
    /// Use this console from now on (and next time).
    ChooseConsole(ConsoleKey),
    /// Produces the diagnostics report as [`Update::Diagnostics`].
    Diagnose,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Device,
    Demo,
}

pub struct Worker {
    commands: Sender<Command>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn spawn(source: Source, shows_dir: PathBuf, notify: impl Fn(Update) + Send + 'static) -> Worker {
        Worker::spawn_with(source, shows_dir, crate::paths::cache_dir(), notify)
    }

    /// Like [`Worker::spawn`], with converted sound files (and the demo console's pad storage)
    /// kept in `cache_dir`.
    pub fn spawn_with(
        source: Source,
        shows_dir: PathBuf,
        cache_dir: PathBuf,
        notify: impl Fn(Update) + Send + 'static,
    ) -> Worker {
        let (commands, rx) = mpsc::channel();
        let jobs = commands.clone();
        let thread = thread::spawn(move || {
            let ctx = Context { shows_dir, cache_dir, jobs };
            match source {
                Source::Demo => run_demo(&rx, &notify, &ctx),
                Source::Device => {
                    connection::run(Platform::system(), crate::paths::state_dir(), &rx, &notify, &ctx)
                }
            }
        });
        Worker { commands, thread: Some(thread) }
    }

    /// Like [`Worker::spawn_with`], on a console bus, clock and storage of the caller's choice
    /// (a simulated bus in tests), keeping the memory of the last console and the transfer
    /// marker in `state_dir`.
    pub fn spawn_on(
        platform: Platform,
        shows_dir: PathBuf,
        cache_dir: PathBuf,
        state_dir: PathBuf,
        notify: impl Fn(Update) + Send + 'static,
    ) -> Worker {
        let (commands, rx) = mpsc::channel();
        let jobs = commands.clone();
        let thread = thread::spawn(move || {
            let ctx = Context { shows_dir, cache_dir, jobs };
            connection::run(platform, state_dir, &rx, &notify, &ctx);
        });
        Worker { commands, thread: Some(thread) }
    }

    pub fn sender(&self) -> Sender<Command> {
        self.commands.clone()
    }

    pub fn stop(mut self) {
        let _ = self.commands.send(Command::Stop);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn link(notify: &dyn Fn(Update), link: Link, detail: impl Into<String>) {
    notify(Update::Link { link, detail: detail.into() });
}

pub(crate) enum Ended {
    Stopped,
    Lost(Loss),
    /// The user chose another console.
    Switch(ConsoleKey),
}

pub(crate) struct Context {
    shows_dir: PathBuf,
    cache_dir: PathBuf,
    pub(crate) jobs: Sender<Command>,
}

impl Context {
    fn demo_volume(&self) -> PathBuf {
        self.cache_dir.join("demo-volume")
    }

    fn convert_dir(&self) -> PathBuf {
        self.cache_dir.join(CONVERTED_DIR)
    }
}

/// Makes the storage of a transfer; the argument is true when the storage is only read.
pub(crate) type StorageFactory<'a> = &'a dyn Fn(bool) -> Box<dyn Storage>;

struct ActiveTransfer {
    pad_index: i32,
    kind: TransferKind,
    name: String,
    entered: Option<Instant>,
    cancel: Arc<AtomicBool>,
    handle: JoinHandle<()>,
    finished_seen: bool,
}

/// At most one sound file assignment; owns the duty to take the console out of transfer mode.
#[derive(Default)]
struct Transfers {
    active: Option<ActiveTransfer>,
}

fn save_show_with<T: Transport>(
    backend: &Backend<T>,
    dir: &std::path::Path,
    sounds: &std::path::Path,
    request: SaveShow,
) -> Result<PathBuf, String> {
    let mut show =
        backend.snapshot(request.include_sensitive).ok_or("the console state is not available yet")?;
    if let Some(name) = request.name.filter(|n| !n.trim().is_empty()) {
        show.name = name.trim().to_string();
    }
    show.notes = request.notes;
    show.tags = request.tags;
    if request.include_sounds {
        crate::shows::attach_sounds(&mut show, sounds);
    }
    crate::shows::write_new(&mut show, dir, None, false).map_err(|e| e.to_string())
}

fn send_all<T: Transport>(
    backend: &mut Backend<T>,
    changes: Vec<opencaster_protocol::Change>,
) -> Result<(), SessionError> {
    let edit: crate::pages::EditFn = Box::new(move |_| changes);
    backend.edit(edit)
}

fn report(
    notify: &dyn Fn(Update),
    pad_index: i32,
    kind: TransferKind,
    stage: Stage,
    detail: impl Into<String>,
) {
    notify(Update::Transfer(TransferUpdate { pad_index, kind, stage, detail: detail.into() }));
}

impl Transfers {
    fn start<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        request: AssignSound,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let index = request.pad_index;
        let kind = TransferKind::Assign;
        if self.active.is_some() {
            return report(notify, index, kind, Stage::Failed, "another sound file is being sent");
        }
        let Some(tree) = backend.tree() else {
            return report(notify, index, kind, Stage::Failed, "the console state is not available yet");
        };
        if let Err(e) = transfer::check_target(tree, index) {
            return report(notify, index, kind, Stage::Failed, e.to_string());
        }
        let name = transfer::pad_name(index, &request.typed_name, &request.source);
        let task = Task::Assign { source: request.source, name: name.clone(), speed: None };
        report(notify, index, kind, Stage::Preparing, "");
        self.launch(index, kind, name, task, ctx, storage(false));
    }

    /// Sends the sound of a sound pad again, rendered at `speed` from the local original. Only
    /// `padFilePath` changes on the pad; its name is kept as it is.
    fn apply_speed<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        pad_index: i32,
        speed: Speed,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let kind = TransferKind::Assign;
        let failed = |why: &str| report(notify, pad_index, kind, Stage::Failed, why);
        if self.active.is_some() {
            return failed("another transfer is running");
        }
        let Some(tree) = backend.tree() else { return failed("the console state is not available yet") };
        let Some(pad) = opencaster_device::pads::find_pad(tree, pad_index) else {
            return failed("this pad does not exist");
        };
        if pad.kind != opencaster_device::pads::PadType::Sound || pad.file_path.is_empty() {
            return failed("this pad has no sound file");
        }
        let Some(local) = audio_cache::find(&ctx.convert_dir(), pad_index, &pad.file_path) else {
            return failed(
                "there is no copy of this sound on this computer: load the waveform from the console first",
            );
        };
        let task = Task::Assign { source: local, name: pad.name.clone(), speed: Some(speed) };
        report(notify, pad_index, kind, Stage::Preparing, "");
        self.launch(pad_index, kind, pad.name, task, ctx, storage(false));
    }

    /// Copies the sound file of a sound pad into the cache. Only transfer mode is changed on the
    /// console; its storage is only read.
    fn fetch<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        pad_index: i32,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let kind = TransferKind::Fetch;
        let failed = |why: &str| report(notify, pad_index, kind, Stage::Failed, why);
        if self.active.is_some() {
            return failed("another transfer is running");
        }
        let Some(tree) = backend.tree() else { return failed("the console state is not available yet") };
        let Some(pad) = opencaster_device::pads::find_pad(tree, pad_index) else {
            return failed("this pad does not exist");
        };
        if pad.kind != opencaster_device::pads::PadType::Sound || pad.file_path.is_empty() {
            return failed("this pad has no sound file");
        }
        if transfer::volume_file(std::path::Path::new("/"), &pad.file_path).is_none() {
            return failed("the pad's sound file is not in the console's pad storage");
        }
        let task = Task::Fetch { console_path: pad.file_path.clone() };
        report(notify, pad_index, kind, Stage::Preparing, "");
        self.launch(pad_index, kind, String::new(), task, ctx, storage(true));
    }

    fn launch(
        &mut self,
        pad_index: i32,
        kind: TransferKind,
        name: String,
        task: Task,
        ctx: &Context,
        storage: Box<dyn Storage>,
    ) {
        let cancel = Arc::new(AtomicBool::new(false));
        let job = JobContext {
            pad_index,
            task,
            convert_dir: ctx.convert_dir(),
            storage,
            cancel: cancel.clone(),
            jobs: ctx.jobs.clone(),
        };
        let handle = thread::spawn(move || run_job(job));
        self.active = Some(ActiveTransfer {
            pad_index,
            kind,
            name,
            entered: None,
            cancel,
            handle,
            finished_seen: false,
        });
    }

    fn cancel(&self) {
        if let Some(active) = &self.active {
            active.cancel.store(true, Ordering::SeqCst);
        }
    }

    fn handle<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        message: JobMessage,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        let Some(active) = self.active.as_mut() else {
            if let JobMessage::Enter(reply) = message {
                let _ = reply.send(Err("the transfer was stopped".into()));
            }
            return Ok(());
        };
        let index = active.pad_index;
        let kind = active.kind;
        match message {
            JobMessage::Stage(stage) => report(notify, index, kind, stage, ""),
            JobMessage::Enter(reply) => {
                let writes = backend
                    .tree()
                    .ok_or_else(|| "the console state is not available".to_string())
                    .and_then(|t| {
                        match kind {
                            TransferKind::Assign => transfer::enter_writes(t, index, &active.name),
                            TransferKind::Fetch => transfer::enter_read_writes(t),
                        }
                        .map_err(|e| e.to_string())
                    });
                match writes {
                    Ok(writes) => {
                        active.entered = Some(Instant::now());
                        let sent = send_all(backend, writes);
                        let _ = reply.send(sent.as_ref().map(|_| ()).map_err(ToString::to_string));
                        sent?;
                    }
                    Err(e) => {
                        let _ = reply.send(Err(e));
                    }
                }
            }
            JobMessage::Finish(outcome) => {
                let Some(active) = self.active.take() else { return Ok(()) };
                let placed = match &outcome {
                    Outcome::Done { placed: Some(placed), .. } => {
                        Some((placed.console_path.as_str(), active.name.as_str()))
                    }
                    _ => None,
                };
                if active.entered.is_some()
                    && let Some(tree) = backend.tree()
                {
                    let writes = transfer::finish_writes(tree, index, placed);
                    send_all(backend, writes)?;
                }
                match outcome {
                    Outcome::Done { warning, .. } => {
                        report(notify, index, kind, Stage::Done, warning.unwrap_or_default())
                    }
                    Outcome::Failed(e) => report(notify, index, kind, Stage::Failed, e),
                    Outcome::Cancelled => report(notify, index, kind, Stage::Cancelled, ""),
                }
            }
        }
        Ok(())
    }

    /// Takes the console out of transfer mode when the transfer thread died or took too long.
    fn watch<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        let Some(active) = self.active.as_mut() else { return Ok(()) };
        let overdue = active.entered.is_some_and(|t| t.elapsed() >= MAX_TRANSFER);
        let dead = active.handle.is_finished() && std::mem::replace(&mut active.finished_seen, true);
        if !overdue && !dead {
            return Ok(());
        }
        active.cancel.store(true, Ordering::SeqCst);
        let (index, kind) = (active.pad_index, active.kind);
        let detail = if overdue { "the transfer took too long" } else { "the transfer stopped unexpectedly" };
        self.abort(backend)?;
        report(notify, index, kind, Stage::Failed, detail);
        Ok(())
    }

    /// Leaves transfer mode if it was entered; the transfer thread is left to end on its own.
    fn abort<T: Transport>(&mut self, backend: &mut Backend<T>) -> Result<(), SessionError> {
        let Some(active) = self.active.take() else { return Ok(()) };
        active.cancel.store(true, Ordering::SeqCst);
        if active.entered.is_some()
            && let Some(tree) = backend.tree()
        {
            send_all(backend, transfer::leave_writes(tree))?;
        }
        Ok(())
    }
}

enum Task {
    /// With a speed, `source` is the pad's current local sound and the file sent is rendered
    /// from its original.
    Assign {
        source: PathBuf,
        name: String,
        speed: Option<Speed>,
    },
    Fetch {
        console_path: String,
    },
}

struct JobContext {
    pad_index: i32,
    task: Task,
    convert_dir: PathBuf,
    storage: Box<dyn Storage>,
    cancel: Arc<AtomicBool>,
    jobs: Sender<Command>,
}

/// Sends the outcome exactly once, also when the transfer thread unwinds.
struct Finisher {
    jobs: Sender<Command>,
    sent: bool,
}

impl Finisher {
    fn finish(&mut self, outcome: Outcome) {
        self.sent = true;
        let _ = self.jobs.send(Command::Job(Job(JobMessage::Finish(outcome))));
    }
}

impl Drop for Finisher {
    fn drop(&mut self) {
        if !self.sent {
            self.finish(Outcome::Failed("the transfer stopped unexpectedly".into()));
        }
    }
}

fn run_job(mut job: JobContext) {
    let mut finisher = Finisher { jobs: job.jobs.clone(), sent: false };
    let outcome = transfer_file(&mut job);
    finisher.finish(outcome);
}

fn file_name_of(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or_default().to_string()
}

/// The local file to send and what to record about it once sent.
struct Prepared {
    file: PathBuf,
    source_name: String,
    rendering: Option<audio_cache::Rendering>,
}

fn prepare(job: &JobContext) -> Result<Option<Prepared>, transfer::Error> {
    match &job.task {
        Task::Assign { speed: Some(speed), .. } => {
            let render = audio_cache::render_speed(&job.convert_dir, job.pad_index, *speed)?;
            Ok(Some(Prepared {
                file: render.audio,
                source_name: render.source_name,
                rendering: Some(render.rendering),
            }))
        }
        Task::Assign { source, speed: None, .. } => Ok(Some(Prepared {
            file: transfer::prepare_audio(source, &job.convert_dir, job.pad_index)?,
            source_name: source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            rendering: None,
        })),
        Task::Fetch { .. } => Ok(None),
    }
}

/// What a copy read from the console keeps of the previous entry: its original sound, while the
/// pad still plays the same file.
fn kept_rendering(
    dir: &std::path::Path,
    pad_index: i32,
    console_path: &str,
) -> Option<audio_cache::Rendering> {
    audio_cache::lookup(dir, pad_index)
        .filter(|e| e.file_path == console_path)
        .and_then(|e| e.rendering)
        .filter(|r| r.original.is_file())
}

fn transfer_file(job: &mut JobContext) -> Outcome {
    let prepared = match prepare(job) {
        Ok(p) => p,
        Err(e) => return Outcome::Failed(e.to_string()),
    };
    if job.cancel.load(Ordering::SeqCst) {
        return Outcome::Cancelled;
    }
    let root = match enter_and_attach(job) {
        Ok(root) => root,
        Err(outcome) => return outcome,
    };
    let stage = |s: Stage| {
        let _ = job.jobs.send(Command::Job(Job(JobMessage::Stage(s))));
    };
    let cancelled = job.cancel.load(Ordering::SeqCst);
    if !cancelled {
        stage(Stage::Copying);
    }
    let copied = match (&job.task, &prepared) {
        _ if cancelled => Err(transfer::Error::Cancelled),
        (Task::Assign { name, .. }, Some(prepared)) => {
            transfer::copy_to_volume(&root, job.pad_index, &prepared.file, name)
                .map(|p| (Some(p), prepared.file.clone()))
        }
        (Task::Fetch { console_path }, _) => {
            audio_cache::copy_from_volume(&root, console_path, &job.convert_dir, job.pad_index)
                .map(|local| (None, local))
        }
        (Task::Assign { .. }, None) => Err(transfer::Error::Cancelled),
    };
    stage(Stage::Leaving);
    let detached = job.storage.detach();
    let unmount_warning =
        detached.err().map(|e| format!("the console's storage could not be unmounted: {e}"));
    match copied {
        Ok((placed, local)) => {
            let (source_name, console_path, rendering) = match (&job.task, &placed, prepared) {
                (Task::Assign { .. }, Some(p), Some(prepared)) => {
                    (prepared.source_name, p.console_path.clone(), prepared.rendering)
                }
                (Task::Fetch { console_path }, _, _) => (
                    file_name_of(console_path),
                    console_path.clone(),
                    kept_rendering(&job.convert_dir, job.pad_index, console_path),
                ),
                _ => (String::new(), String::new(), None),
            };
            let recorded = audio_cache::record_rendered(
                &job.convert_dir,
                job.pad_index,
                &local,
                &source_name,
                &console_path,
                rendering.as_ref(),
            );
            let warning = unmount_warning.or_else(|| {
                recorded.err().map(|e| format!("the local copy of the sound could not be indexed: {e}"))
            });
            Outcome::Done { placed, warning }
        }
        Err(transfer::Error::Cancelled) => Outcome::Cancelled,
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

/// Asks the connection thread to enter transfer mode, then waits for the volume. On failure the
/// storage is detached and the outcome to report is returned.
fn enter_and_attach(job: &mut JobContext) -> Result<PathBuf, Outcome> {
    let stage = |s: Stage| {
        let _ = job.jobs.send(Command::Job(Job(JobMessage::Stage(s))));
    };
    let cancel = job.cancel.clone();
    let cancelled = move || cancel.load(Ordering::SeqCst);
    stage(Stage::Entering);
    let (reply, entered) = mpsc::channel();
    if job.jobs.send(Command::Job(Job(JobMessage::Enter(reply)))).is_err() {
        return Err(Outcome::Failed("the connection was closed".into()));
    }
    match entered.recv_timeout(ENTER_TIMEOUT) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => return Err(Outcome::Failed(e)),
        Err(_) => return Err(Outcome::Failed("the console did not answer".into())),
    }
    stage(Stage::Waiting);
    match job.storage.attach(ATTACH_TIMEOUT, &cancelled) {
        Ok(root) => Ok(root),
        Err(e) => {
            stage(Stage::Leaving);
            let _ = job.storage.detach();
            Err(match e {
                transfer::Error::Cancelled => Outcome::Cancelled,
                e => Outcome::Failed(e.to_string()),
            })
        }
    }
}

pub(crate) fn serve<T: Transport>(
    backend: &mut Backend<T>,
    rx: &Receiver<Command>,
    notify: &dyn Fn(Update),
    ctx: &Context,
    storage: StorageFactory,
    tick: impl FnMut(&mut Backend<T>),
) -> Ended {
    if let Some(tree) = backend.tree()
        && transfer::transfer_mode(tree).is_some_and(|m| m != transfer::TRANSFER_OFF)
    {
        let writes = transfer::leave_writes(tree);
        if let Err(SessionError::Io(e)) = send_all(backend, writes) {
            return Ended::Lost(Loss::from(&e));
        }
    }
    let mut transfers = Transfers::default();
    let ended = serve_loop(backend, rx, notify, ctx, storage, &mut transfers, tick);
    if let Some(index) = transfers.active.as_ref().map(|a| a.pad_index) {
        let kind = transfers.active.as_ref().map_or(TransferKind::Assign, |a| a.kind);
        let _ = transfers.abort(backend);
        report(notify, index, kind, Stage::Failed, "the connection was closed during the transfer");
    }
    ended
}

fn serve_loop<T: Transport>(
    backend: &mut Backend<T>,
    rx: &Receiver<Command>,
    notify: &dyn Fn(Update),
    ctx: &Context,
    storage: StorageFactory,
    transfers: &mut Transfers,
    mut tick: impl FnMut(&mut Backend<T>),
) -> Ended {
    let shows_dir = ctx.shows_dir.as_path();
    notify(Update::State(backend.state()));
    let prefs = crate::prefs::Preferences::load(&crate::prefs::path());
    let backup =
        backend.auto_backup(shows_dir, crate::backups::Settings::from(&prefs), &crate::shows::DesktopTrash);
    notify(Update::Shows(ShowsEvent::Backup(backup)));
    let mut dirty = false;
    let mut last = Instant::now();
    loop {
        match backend.pump(Duration::from_millis(10)) {
            Ok(changed) => dirty |= changed,
            Err(e @ (SessionError::Io(_) | SessionError::Stalled(_))) => return Ended::Lost(Loss::from(&e)),
            Err(_) => {}
        }
        tick(backend);
        if dirty && last.elapsed() >= FRAME {
            notify(Update::State(backend.state()));
            dirty = false;
            last = Instant::now();
        }
        let mut levels: Vec<(usize, f32)> = Vec::new();
        loop {
            match rx.try_recv() {
                Ok(Command::SaveShow { include_sensitive }) => {
                    notify(Update::Saved(backend.export(shows_dir, include_sensitive)));
                }
                Ok(Command::SaveShowWith(request)) => {
                    notify(Update::Saved(save_show_with(backend, shows_dir, &ctx.convert_dir(), request)));
                }
                Ok(Command::Restore(job)) => {
                    crate::shows::restore_show(backend, *job, shows_dir, &|e| {
                        notify(Update::Shows(ShowsEvent::Restore(e)))
                    });
                    dirty = true;
                }
                Ok(Command::UndoRestore(controls)) => {
                    crate::shows::undo_restore(
                        backend,
                        opencaster_device::restore::execute::Pace::default(),
                        &controls,
                        shows_dir,
                        &|e| notify(Update::Shows(ShowsEvent::Restore(e))),
                    );
                    dirty = true;
                }
                Ok(Command::CompareShow { path, purpose }) => {
                    let result = backend.compare(&path).map(Box::new);
                    notify(Update::Compared { path, purpose, result });
                }
                Ok(Command::SetLevel { strip, level }) => {
                    match levels.iter_mut().find(|(s, _)| *s == strip) {
                        Some(entry) => entry.1 = level,
                        None => levels.push((strip, level)),
                    }
                }
                Ok(Command::Press(button)) => {
                    if let Err(SessionError::Io(e)) = backend.press(button) {
                        return Ended::Lost(Loss::from(&e));
                    }
                    dirty = true;
                }
                Ok(Command::Edit(edit)) => {
                    if let Err(SessionError::Io(e)) = backend.edit(edit) {
                        return Ended::Lost(Loss::from(&e));
                    }
                    dirty = true;
                }
                Ok(Command::StepBank(step)) => {
                    if let Err(SessionError::Io(e)) = backend.step_bank(step) {
                        return Ended::Lost(Loss::from(&e));
                    }
                    dirty = true;
                }
                Ok(Command::ToggleMute { strip }) => {
                    if let Err(SessionError::Io(e)) = backend.toggle_mute(strip) {
                        return Ended::Lost(Loss::from(&e));
                    }
                    dirty = true;
                }
                Ok(Command::AssignSound(request)) => transfers.start(backend, request, ctx, storage, notify),
                Ok(Command::ApplySpeed { pad_index, speed }) => {
                    transfers.apply_speed(backend, pad_index, speed, ctx, storage, notify)
                }
                Ok(Command::FetchSound { pad_index }) => {
                    transfers.fetch(backend, pad_index, ctx, storage, notify)
                }
                Ok(Command::CancelTransfer) => transfers.cancel(),
                Ok(Command::Presence) => {}
                Ok(Command::ChooseConsole(key)) => return Ended::Switch(key),
                Ok(Command::Diagnose) => {
                    if let Some(report) = backend.diagnose() {
                        notify(Update::Diagnostics(report));
                    }
                }
                Ok(Command::Job(Job(message))) => {
                    if let Err(SessionError::Io(e)) = transfers.handle(backend, message, notify) {
                        return Ended::Lost(Loss::from(&e));
                    }
                    dirty = true;
                }
                Ok(Command::Stop) | Err(TryRecvError::Disconnected) => return Ended::Stopped,
                Err(TryRecvError::Empty) => break,
            }
        }
        if let Err(SessionError::Io(e)) = transfers.watch(backend, notify) {
            return Ended::Lost(Loss::from(&e));
        }
        for (strip, level) in levels {
            if let Err(SessionError::Io(e)) = backend.set_level(strip, level) {
                return Ended::Lost(Loss::from(&e));
            }
            dirty = true;
        }
    }
}

fn run_demo(rx: &Receiver<Command>, notify: &dyn Fn(Update), ctx: &Context) {
    let mut console = SimulatedConsole::realistic();
    let volume = SimulatedVolume::new(ctx.demo_volume()).ok();
    if let Some(volume) = volume.clone() {
        if let Some(tree) = &console.tree {
            let _ = volume.seed_sounds(tree);
        }
        console = console.with_volume(volume);
    }
    let mut backend = match Backend::connect(console, Some("1.7.7".into()), CONNECT_TIMEOUT) {
        Ok(b) => b,
        Err(e) => return link(notify, Link::Failed, e.to_string()),
    };
    link(notify, Link::Demo, "");
    let storage = move |_: bool| -> Box<dyn Storage> {
        match &volume {
            Some(v) => Box::new(v.clone()),
            None => Box::new(Unavailable),
        }
    };
    let start = Instant::now();
    let mut next = start;
    serve(&mut backend, rx, notify, ctx, &storage, |b| {
        if Instant::now() < next {
            return;
        }
        next += Duration::from_millis(60);
        let t = start.elapsed().as_secs_f32();
        let level = |phase: f32, loudness: f32| {
            let db = (-60.0 + loudness * (0.5 + 0.5 * (t * 2.3 + phase).sin() * (t * 0.7 + phase).cos()))
                .max(FLOOR_DB);
            Level { peak_db: db, rms_db: db - 6.0, hold_db: db + 2.0, clip: false }
        };
        let strips: Vec<Level> = (0..9)
            .map(|i| if i == 8 { Level::SILENT } else { level(i as f32 * 1.3, 50.0 - i as f32 * 3.0) })
            .collect();
        notify(Update::Meters(MeterFrame { strips, main: level(0.4, 54.0) }));
        let wave = |speed: f32, phase: f32| (64.0 + 44.0 * (t * speed + phase).sin()).round() as i32;
        let console = b.transport_mut();
        for (fader, level) in [(6, wave(0.9, 0.0)), (8, wave(0.6, 1.7))] {
            console.move_fader(fader, level);
        }
    });
}

/// Storage of a console whose volume cannot be reached.
struct Unavailable;

impl Storage for Unavailable {
    fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<PathBuf, transfer::Error> {
        Err(transfer::Error::VolumeNotFound)
    }

    fn detach(&mut self) -> Result<(), transfer::Error> {
        Ok(())
    }
}

/// Maps capture tracks to strips (6 physical, then 3 virtual) and the main mix.
pub fn meter_frame(tracks: &[Track], levels: &[Level]) -> MeterFrame {
    let mut frame = MeterFrame { strips: vec![Level::SILENT; 9], main: Level::SILENT };
    for track in tracks {
        let level = track.level(levels);
        match track.source {
            MeterSource::MainMix => frame.main = level,
            MeterSource::Fader(n @ 1..=6) => frame.strips[usize::from(n) - 1] = level,
            MeterSource::VirtualFader(n @ 1..=3) => frame.strips[usize::from(n) + 5] = level,
            _ => {}
        }
    }
    frame
}

/// Starts measuring the console's audio levels; each call of the returned function gives the
/// latest frame. `None` when the audio cannot be captured.
#[cfg(target_os = "linux")]
pub(crate) fn meter_source() -> Option<Box<dyn FnMut() -> MeterFrame>> {
    use crate::meters::{Ballistics, CaptureKind, Meters, find_captures};
    let capture = find_captures().ok()?.into_iter().find(|c| c.kind == CaptureKind::Multitrack)?;
    let meters = Meters::start_with(&capture, Ballistics::default(), None).ok()?;
    let tracks = capture.tracks();
    Some(Box::new(move || meter_frame(&tracks, &meters.snapshot().levels)))
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn meter_source() -> Option<Box<dyn FnMut() -> MeterFrame>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// A volume that never appears.
    struct Missing;

    impl Storage for Missing {
        fn attach(
            &mut self,
            timeout: Duration,
            cancelled: &dyn Fn() -> bool,
        ) -> Result<PathBuf, transfer::Error> {
            let deadline = Instant::now() + timeout;
            while Instant::now() < deadline {
                if cancelled() {
                    return Err(transfer::Error::Cancelled);
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(transfer::Error::VolumeNotFound)
        }

        fn detach(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }
    }

    struct Bench {
        backend: Backend<SimulatedConsole>,
        rx: Receiver<Command>,
        ctx: Context,
        transfers: Transfers,
        updates: Arc<Mutex<Vec<TransferUpdate>>>,
        _dir: tempfile::TempDir,
    }

    impl Bench {
        fn new() -> Bench {
            let dir = tempfile::tempdir().expect("temp dir");
            let backend =
                Backend::connect(SimulatedConsole::realistic(), None, CONNECT_TIMEOUT).expect("connect");
            let (jobs, rx) = mpsc::channel();
            let ctx = Context { shows_dir: dir.path().into(), cache_dir: dir.path().into(), jobs };
            Bench { backend, rx, ctx, transfers: Transfers::default(), updates: Arc::default(), _dir: dir }
        }

        fn notify(&self) -> impl Fn(Update) + use<> {
            let updates = self.updates.clone();
            move |u| {
                if let Update::Transfer(t) = u
                    && let Ok(mut list) = updates.lock()
                {
                    list.push(t);
                }
            }
        }

        fn start(&mut self, source: PathBuf) {
            let index = pads_free(&self.backend);
            let notify = self.notify();
            let request = AssignSound { pad_index: index, source, typed_name: String::new() };
            self.transfers.start(&self.backend, request, &self.ctx, &|_| Box::new(Missing), &notify);
        }

        /// Handles job messages until `until` holds.
        fn run_until(&mut self, until: impl Fn(&Bench) -> bool) {
            let notify = self.notify();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !until(self) {
                assert!(Instant::now() < deadline, "timed out");
                if let Ok(Command::Job(Job(message))) = self.rx.recv_timeout(Duration::from_millis(20)) {
                    self.transfers.handle(&mut self.backend, message, &notify).expect("handle");
                }
            }
        }

        fn mode(&self) -> Option<i32> {
            self.backend.tree().and_then(transfer::transfer_mode)
        }

        fn last(&self) -> Option<Stage> {
            self.updates.lock().ok().and_then(|l| l.last().map(|t| t.stage))
        }
    }

    fn pads_free(backend: &Backend<SimulatedConsole>) -> i32 {
        let tree = backend.tree().expect("tree");
        (0..64).find(|i| opencaster_device::pads::find_pad(tree, *i).is_none()).expect("an empty slot")
    }

    fn sound_file(bench: &Bench) -> PathBuf {
        let path = bench.ctx.cache_dir.join("a.wav");
        let mut bytes = transfer::wav_header(6).to_vec();
        bytes.extend_from_slice(&[0; 6]);
        std::fs::write(&path, bytes).expect("write");
        path
    }

    #[test]
    fn a_cancelled_transfer_leaves_transfer_mode() {
        let mut bench = Bench::new();
        let source = sound_file(&bench);
        bench.start(source);
        bench.run_until(|b| b.mode() == Some(transfer::TRANSFER_ON));
        bench.transfers.cancel();
        bench.run_until(|b| b.last() == Some(Stage::Cancelled));
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
        assert!(bench.transfers.active.is_none());
    }

    #[test]
    fn stopping_during_a_transfer_leaves_transfer_mode() {
        let mut bench = Bench::new();
        let source = sound_file(&bench);
        bench.start(source);
        bench.run_until(|b| b.mode() == Some(transfer::TRANSFER_ON));
        bench.transfers.abort(&mut bench.backend).expect("abort");
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
        let notify = bench.notify();
        while let Ok(Command::Job(Job(message))) = bench.rx.recv_timeout(Duration::from_millis(200)) {
            bench.transfers.handle(&mut bench.backend, message, &notify).expect("handle");
        }
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn a_second_transfer_is_refused_while_one_runs() {
        let mut bench = Bench::new();
        let source = sound_file(&bench);
        bench.start(source.clone());
        bench.start(source);
        assert_eq!(bench.last(), Some(Stage::Failed));
        bench.transfers.cancel();
        bench.run_until(|b| b.transfers.active.is_none());
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
    }

    fn console_wav(path: &std::path::Path, frames: usize) {
        let mut bytes = transfer::wav_header((frames * 6) as u32).to_vec();
        for i in 0..frames {
            let b = (((i as f64 * 0.03).sin() * 2_000_000.0) as i32).to_le_bytes();
            bytes.extend_from_slice(&[b[0], b[1], b[2], b[0], b[1], b[2]]);
        }
        std::fs::write(path, bytes).expect("write");
    }

    fn frames(path: &std::path::Path) -> u64 {
        opencaster_device::audio::info(path).expect("info").frames()
    }

    #[test]
    fn a_new_speed_goes_to_the_same_pad_and_keeps_its_settings() {
        let dir = tempfile::tempdir().expect("temp dir");
        let volume = SimulatedVolume::new(dir.path().join("volume")).expect("volume");
        let console = SimulatedConsole::realistic().with_volume(volume.clone());
        let backend = Backend::connect(console, None, CONNECT_TIMEOUT).expect("connect");
        let (jobs, rx) = mpsc::channel();
        let cache = dir.path().join("cache");
        let ctx = Context { shows_dir: dir.path().into(), cache_dir: cache, jobs };
        let mut bench =
            Bench { backend, rx, ctx, transfers: Transfers::default(), updates: Arc::default(), _dir: dir };
        let tree = bench.backend.tree().expect("tree");
        let before = opencaster_device::pads::pads(tree)
            .into_iter()
            .find(|p| p.kind == opencaster_device::pads::PadType::Sound && !p.file_path.is_empty())
            .expect("a sound pad");
        let index = before.index;
        let convert = bench.ctx.convert_dir();
        std::fs::create_dir_all(&convert).expect("mkdir");
        let local = audio_cache::pad_file(&convert, index);
        console_wav(&local, 24_000);
        audio_cache::record(&convert, index, &local, "jingle.mp3", &before.file_path).expect("record");

        let apply = |bench: &mut Bench, speed: Speed| {
            bench.updates.lock().expect("lock").clear();
            let notify = bench.notify();
            let storage = volume.clone();
            let factory = move |_: bool| -> Box<dyn Storage> { Box::new(storage.clone()) };
            bench.transfers.apply_speed(&bench.backend, index, speed, &bench.ctx, &factory, &notify);
            bench.run_until(|b| b.last().is_some_and(Stage::is_final));
            let detail = bench.updates.lock().expect("lock").last().map(|u| u.detail.clone());
            assert_eq!(bench.last(), Some(Stage::Done), "{detail:?}");
            assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
            let pad =
                opencaster_device::pads::find_pad(bench.backend.tree().expect("tree"), index).expect("pad");
            assert_eq!(
                (&pad.name, pad.colour, pad.gain, pad.envelope, pad.looped, pad.play_mode),
                (&before.name, before.colour, before.gain, before.envelope, before.looped, before.play_mode)
            );
            let entry = audio_cache::lookup(&convert, index).expect("entry");
            assert_eq!(entry.file_path, pad.file_path);
            assert_eq!(entry.source_name, "jingle.mp3");
            assert_eq!(entry.speed(), speed);
            assert_eq!(audio_cache::find(&convert, index, &pad.file_path), Some(entry.audio.clone()));
            let sent = volume.file(&pad.file_path).expect("volume file");
            assert_eq!(std::fs::read(sent).expect("read"), std::fs::read(&entry.audio).expect("read"));
            (pad.file_path, entry)
        };

        let (first_path, entry) = apply(&mut bench, Speed::NORMAL);
        assert_ne!(first_path, before.file_path);
        let original = audio_cache::original_file(&convert, index);
        assert_eq!(entry.audio, original);
        assert_eq!(frames(&original), 24_000);

        if transfer::find_program("ffmpeg").is_none() {
            return;
        }
        let (fast_path, entry) = apply(&mut bench, Speed::new(2.0, true));
        assert_ne!(fast_path, first_path);
        assert!((11_400..=12_600).contains(&frames(&entry.audio)));
        let (_, entry) = apply(&mut bench, Speed::new(1.25, false));
        assert_eq!(entry.speed_source(), original.as_path());
        assert!((18_700..=19_700).contains(&frames(&entry.audio)), "rendered from the original");
    }

    #[test]
    fn a_speed_change_needs_a_local_copy() {
        let mut bench = Bench::new();
        let tree = bench.backend.tree().expect("tree");
        let pad = opencaster_device::pads::pads(tree)
            .into_iter()
            .find(|p| p.kind == opencaster_device::pads::PadType::Sound && !p.file_path.is_empty())
            .expect("a sound pad");
        let notify = bench.notify();
        let speed = Speed::new(1.5, true);
        bench.transfers.apply_speed(
            &bench.backend,
            pad.index,
            speed,
            &bench.ctx,
            &|_| Box::new(Missing),
            &notify,
        );
        assert_eq!(bench.last(), Some(Stage::Failed));
        assert!(bench.transfers.active.is_none());
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn demo_worker_streams_state_and_saves_shows() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (tx, updates) = mpsc::channel();
        let tx = Mutex::new(tx);
        let cache = tempfile::tempdir().expect("temp dir");
        let worker = Worker::spawn_with(
            Source::Demo,
            dir.path().to_path_buf(),
            cache.path().to_path_buf(),
            move |u| {
                if let Ok(t) = tx.lock() {
                    let _ = t.send(u);
                }
            },
        );
        let next = || updates.recv_timeout(Duration::from_secs(5)).expect("update");
        assert_eq!(next(), Update::Link { link: Link::Demo, detail: String::new() });
        let Update::State(first) = next() else { panic!("expected the console state") };
        assert_eq!(first.strips.len(), 9);

        worker.sender().send(Command::SaveShow { include_sensitive: false }).expect("send");
        let saved = loop {
            if let Update::Saved(result) = next() {
                break result.expect("saved");
            }
        };
        assert!(saved.starts_with(dir.path()));

        worker
            .sender()
            .send(Command::CompareShow { path: saved.clone(), purpose: Purpose::Restore })
            .expect("send");
        let (path, purpose, result) = loop {
            if let Update::Compared { path, purpose, result } = next() {
                break (path, purpose, result);
            }
        };
        assert_eq!((path, purpose), (saved, Purpose::Restore));
        let comparison = result.expect("comparison");
        assert!(comparison.plan.not_restorable.is_empty());
        assert!(comparison.plan.steps.iter().all(|s| s.description.starts_with("Virtual fader")));
        worker.stop();
    }
}
