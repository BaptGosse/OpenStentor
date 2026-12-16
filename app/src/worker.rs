//! Background thread that finds the console, keeps the session alive and runs commands.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use opencaster_device::discovery::ConsoleKey;
use opencaster_device::pads::ops::PadOperation;
use opencaster_device::transfer::{self, Speed, Storage, VolumeKind};
use opencaster_device::{SessionError, SimulatedConsole, SimulatedVolume, Transport};

use crate::backend::Backend;
use crate::board::{BoardUpdate, ImportOptions, Scope};
use crate::connection::{self, ConnectionInfo, Loss, Platform};
use crate::meters::{FLOOR_DB, Level, Source as MeterSource, Track};
use crate::shows::{Comparison, RestoreJob, ShowsEvent};
use crate::transfers::{self, StorageFactory, Transfers};
pub use crate::transfers::{
    AssignSound, BatchId, BatchRequest, BatchUpdate, CONVERTED_DIR, Job, Stage, TransferKind, TransferUpdate,
};
use crate::view::ConsoleState;

pub(crate) const FRAME: Duration = Duration::from_millis(33);
pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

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
    Batch(BatchUpdate),
    Board(BoardUpdate),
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
    /// Runs a batch of transfer operations in one session.
    Batch(BatchRequest),
    /// Copies, moves, swaps, clears or restores pads; the report carries the inverse.
    PadOperation {
        id: BatchId,
        operation: PadOperation,
    },
    ExportBoard {
        id: BatchId,
        scope: Scope,
        destination: PathBuf,
    },
    PreviewBoard {
        id: BatchId,
        path: PathBuf,
        options: ImportOptions,
    },
    ImportBoard {
        id: BatchId,
        path: PathBuf,
        options: ImportOptions,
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
    pub(crate) shows_dir: PathBuf,
    pub(crate) cache_dir: PathBuf,
    pub(crate) jobs: Sender<Command>,
}

impl Context {
    fn demo_volume(&self) -> PathBuf {
        self.cache_dir.join("demo-volume")
    }

    pub(crate) fn convert_dir(&self) -> PathBuf {
        self.cache_dir.join(CONVERTED_DIR)
    }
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
        if let Err(SessionError::Io(e)) = transfers::send_all(backend, writes) {
            return Ended::Lost(Loss::from(&e));
        }
    }
    let mut transfers = Transfers::default();
    let ended = serve_loop(backend, rx, notify, ctx, storage, &mut transfers, tick);
    let _ = transfers.abort_with(backend, notify, "the connection was closed during the transfer");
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
                Ok(Command::Batch(request)) => transfers.run_batch(backend, request, ctx, storage, notify),
                Ok(Command::PadOperation { id, operation }) => {
                    if let Err(SessionError::Io(e)) =
                        transfers.pad_operation(backend, id, operation, ctx, storage, notify)
                    {
                        return Ended::Lost(Loss::from(&e));
                    }
                    dirty = true;
                }
                Ok(Command::ExportBoard { id, scope, destination }) => {
                    transfers.export_board(backend, id, scope, destination, ctx, storage, notify)
                }
                Ok(Command::PreviewBoard { id, path, options }) => {
                    Transfers::preview_board(backend, id, &path, &options, notify)
                }
                Ok(Command::ImportBoard { id, path, options }) => {
                    Transfers::import_board(backend, id, path, options, ctx, notify)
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
                    if let Err(SessionError::Io(e)) = transfers.handle(backend, message, ctx, storage, notify)
                    {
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
    let storage = move |kind: VolumeKind, _: bool| -> Box<dyn Storage> {
        match (&volume, kind) {
            (Some(v), VolumeKind::PadStorage) => Box::new(v.clone()),
            _ => Box::new(Unavailable),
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
