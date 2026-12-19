//! The files side of the Recordings page: copying from the card, the list on this computer with
//! its waveform, playback and export, recording on this computer, and the warnings.
//!
//! One controller holds the state and is shared by every callback of the page. The console side
//! reaches it through [`console_changed`], batches through [`batch_update`], meters through
//! [`meters`]; a timer moves playback and the running recording along.

use openstentor_i18n::{self as i18n, tr, trn};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jiff::tz::TimeZone;
use openstentor_device::audio::{self, OVERVIEW_COLUMNS};
use openstentor_device::cardcare::{self, Computer};
use openstentor_device::recfiles::{self, Format, Track, free_name};
use openstentor_device::recordings::{
    Player, RecordButton, Recorder as ConsoleRecorder, RecorderState, Recording, RecordingMultitrack,
    RecordingOptions, Volume,
};
use openstentor_device::transfer::find_program;
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::capture::{self, AudioSource, Demo, Ended, Mode, Recorder, Spec};
use crate::copies::{self, ID_BASE, Plan, RowState, Session, Settings, Status};
use crate::dialogs::{Picker, Request};
use crate::local::{self, LocalRecording, Playback};
use crate::meters::{Capture, CaptureKind, Source as MeterSource};
use crate::pages::recordings::{bars, clock_text, remaining_on_disk_text, remaining_text, set_rows};
use crate::pages::settings::size_text;
use crate::transfers::{BatchStatus, BatchUpdate};
use crate::window::At;
use crate::worker::Command;
use crate::{
    AppWindow, CopyRow, LocalRow, RecKey, RecWarning, RecordingsPage, ToastKind, TrackRow, Ui, paths,
    platform,
};

mod demo;
mod detail;

pub type Sender = Arc<dyn Fn(Command) + Send + Sync>;

/// How the page finds the console's audio and starts a recording from it.
pub type Captures = Arc<dyn Fn() -> Vec<Capture> + Send + Sync>;
pub type Sources = Arc<dyn Fn(&Capture) -> std::io::Result<Box<dyn AudioSource>> + Send + Sync>;

/// What the page needs from the computer, replaceable in tests.
#[derive(Clone)]
pub struct Env {
    pub settings_path: PathBuf,
    pub sender: Sender,
    /// Folder used until the user chooses another.
    pub default_folder: PathBuf,
    pub picker: Option<Picker>,
    /// Plays a recording from any position.
    pub player: Option<PathBuf>,
    pub ffmpeg: Option<PathBuf>,
    pub tz: TimeZone,
    pub captures: Captures,
    pub sources: Sources,
    /// Reads waveforms and exports on other threads.
    pub background: bool,
    /// Where the waveforms are kept once computed.
    pub cache: Option<PathBuf>,
    /// The demo console: a recording of this computer is made up for it.
    pub demo: bool,
}

impl Env {
    /// The real computer: the console's shared sound, the programs found in the path, the system time zone. The
    /// options are kept in `config`; `captures` finds the sound card of the console.
    pub fn system(sender: Sender, config: &Path, captures: Captures) -> Env {
        Env {
            settings_path: config.join(copies::SETTINGS_FILE),
            sender,
            default_folder: copies::default_folder(),
            picker: Picker::find(),
            player: platform::recording_player(),
            ffmpeg: find_program("ffmpeg"),
            tz: TimeZone::system(),
            captures,
            sources: Arc::new(|c| {
                capture::open_shared(c, capture::record_command, false).map_err(std::io::Error::other)
            }),
            background: true,
            cache: Some(paths::cache_dir().join("waveforms")),
            demo: false,
        }
    }

    /// The demo console: a made-up signal in place of PipeWire.
    pub fn demo(sender: Sender, config: &Path) -> Env {
        Env {
            default_folder: paths::data_dir().join("demo-recordings"),
            sources: Arc::new(|c| Ok(Box::new(Demo::new(c.channels, c.rate)) as Box<dyn AudioSource>)),
            demo: true,
            ..Env::system(sender, config, Arc::new(|| vec![demo_capture()]))
        }
    }
}

fn demo_capture() -> Capture {
    Capture {
        node_name: "demo".into(),
        description: "Demo console".into(),
        kind: CaptureKind::Multitrack,
        product_id: Some(0x0094),
        channels: 20,
        positions: Vec::new(),
        sysfs: None,
        rate: 48_000,
        native_format: None,
    }
}

/// What the console reports that this part of the page uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsoleView {
    pub recordings: Vec<Recording>,
    pub recorder: ConsoleRecorder,
    pub volumes: Vec<Volume>,
    pub options: RecordingOptions,
    pub player: Player,
}

/// Seconds without sound on the main mix after which the page says so.
pub const SILENCE_AFTER: u64 = 10;
const LITTLE_ROOM: u64 = 30 * 60;
const VERY_LITTLE_ROOM: u64 = 5 * 60;
const TICK: Duration = Duration::from_millis(150);

/// Key of a recording on the console: its identity, or its number.
pub fn key_of(r: &Recording) -> String {
    r.uuid.clone().or_else(|| r.uid.map(|u| format!("uid-{u}"))).unwrap_or_else(|| r.name.clone())
}

/// What each key does, in words, for the way the record key is set.
pub fn key_help(key: Option<RecordButton>) -> Vec<(String, String)> {
    let record = match key {
        Some(RecordButton::ShortStops) => {
            tr!("Starts a recording. While recording, a short press stops it and a long press pauses it.")
        }
        _ => tr!("Starts a recording. While recording, a short press pauses it and a long press stops it."),
    };
    vec![
        (tr!("Record"), record),
        (tr!("Stop"), tr!("Ends the recording and keeps it on the card.")),
        (tr!("Marker"), tr!("Adds a marker at this moment, to find the spot again later.")),
    ]
}

/// Position of the recording the console plays, such as `00:12 of 03:45`.
pub fn position_text(player: &Player, duration_s: Option<f64>) -> String {
    let at = player.position_s.unwrap_or_else(|| duration_s.map_or(0.0, |d| d * player.progress)).max(0.0);
    match duration_s {
        Some(d) => tr!(
            "{position} of {duration}",
            position = clock_text((at * 1000.0) as i64),
            duration = clock_text((d * 1000.0) as i64)
        ),
        None => clock_text((at * 1000.0) as i64),
    }
}

/// What the page tells about, in the order it matters: `(kind, text)` with kind 0 information,
/// 1 warning, 2 error.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub recorder: ConsoleRecorder,
    pub card_lent: bool,
    pub has_destination: bool,
    pub destination: String,
    pub console_silent: Option<u64>,
    pub computer: Option<ComputerFacts>,
    pub recovered: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComputerFacts {
    pub running: bool,
    pub silent_s: u64,
    pub left_s: Option<u64>,
    pub ended: Option<Ended>,
}

pub fn warnings(f: &Facts) -> Vec<(i32, String)> {
    let mut out = Vec::new();
    if f.card_lent {
        out.push((
            1,
            tr!("The card is lent to this computer: the console cannot record until the copy ends."),
        ));
    } else if !f.has_destination || f.recorder.state == RecorderState::Unavailable {
        out.push((2, tr!("No card in the console. Insert an SD card or a USB drive to record.")));
    } else if let Some(left) = f.recorder.remaining_s {
        if left < VERY_LITTLE_ROOM {
            out.push((
                2,
                tr!("Almost no room left on the {destination}: {remaining}. Copy recordings away and free the card on the console.", destination = f.destination, remaining = remaining_text(left).to_lowercase()),
            ));
        } else if left < LITTLE_ROOM {
            out.push((
                1,
                tr!(
                    "Little room left on the {destination}: {remaining}.",
                    destination = f.destination,
                    remaining = remaining_text(left).to_lowercase()
                ),
            ));
        }
    }
    if f.recorder.state == RecorderState::Recording
        && let Some(s) = f.console_silent.filter(|s| *s >= SILENCE_AFTER)
    {
        out.push((
            1,
            tr!("Nothing is heard on the main mix for {s} s. Check that the faders are up, the channels are not muted and the microphones are connected.", s = s),
        ));
    }
    if let Some(c) = &f.computer {
        match &c.ended {
            Some(Ended::DiskFull) => out.push((
                2,
                tr!("The recording on this computer stopped because the disk is almost full. What was recorded is saved."),
            )),
            Some(Ended::SourceLost) => out.push((
                2,
                tr!("The recording on this computer stopped: the console no longer sends audio. What was recorded is saved."),
            )),
            Some(Ended::WriteFailed(why)) => {
                out.push((2, tr!("The recording on this computer stopped: {why}. What was recorded is saved.", why = why)));
            }
            Some(Ended::Stopped) | None => {}
        }
        if c.running {
            if let Some(left) = c.left_s.filter(|l| *l < 600) {
                out.push((
                    1,
                    tr!(
                        "The disk of this computer has room for about {minutes} more min of recording.",
                        minutes = left / 60
                    ),
                ));
            }
            if c.silent_s >= SILENCE_AFTER {
                out.push((
                    1,
                    tr!(
                        "Nothing is heard in the recording on this computer for {silent_s} s.",
                        silent_s = c.silent_s
                    ),
                ));
            }
        }
    }
    for name in &f.recovered {
        out.push((
            0,
            tr!(
                "\"{name}\" was cut short and has been put back in order: it plays up to its last second.",
                name = name
            ),
        ));
    }
    out
}

/// How a row of a copy reads.
pub fn row_note(state: &RowState, plan: &Plan) -> String {
    match state {
        RowState::Waiting => match plan.status {
            Status::New => tr!("Waiting"),
            Status::Resume => tr!("Continues an earlier copy"),
            Status::Renamed => tr!("Waiting, new name"),
            Status::Copied => tr!("Already on this computer"),
        },
        RowState::Copying => tr!("Copying"),
        RowState::Verifying => tr!("Checking"),
        RowState::Done => tr!("Copied and checked"),
        RowState::Kept => tr!("Already on this computer"),
        RowState::Failed(why) => tr!("Failed: {why}", why = why),
        RowState::Cancelled => tr!("Stopped"),
    }
}

fn row_state_code(state: &RowState) -> i32 {
    match state {
        RowState::Waiting => 0,
        RowState::Copying => 1,
        RowState::Verifying => 2,
        RowState::Done => 3,
        RowState::Kept => 4,
        RowState::Failed(_) => 5,
        RowState::Cancelled => 6,
    }
}

/// What a finished copy says.
pub fn summary(session: &Session) -> (String, bool) {
    let done = session.done_count();
    let kept = session.rows.iter().filter(|r| r.state == RowState::Kept).count();
    let failed = session.rows.iter().filter(|r| matches!(r.state, RowState::Failed(_))).count();
    match &session.finished {
        Some(BatchStatus::Done) if done == 0 => (
            trn!(
                "Nothing to copy: {n} recording is already on this computer.",
                "Nothing to copy: {n} recordings are already on this computer.",
                kept
            ),
            false,
        ),
        Some(BatchStatus::Done) => {
            let extra = if kept > 0 {
                tr!(" {kept} already here, not copied again.", kept = kept)
            } else {
                String::new()
            };
            (
                tr!(
                    "{copied}{extra}",
                    copied = trn!(
                        "{n} recording copied and checked by size and SHA-256.",
                        "{n} recordings copied and checked by size and SHA-256.",
                        done
                    ),
                    extra = extra
                ),
                false,
            )
        }
        Some(BatchStatus::Cancelled) => (
            trn!(
                "Copy stopped. {n} recording copied; copying again continues where it stopped.",
                "Copy stopped. {n} recordings copied; copying again continues where it stopped.",
                done
            ),
            false,
        ),
        Some(BatchStatus::Failed(why)) => (
            trn!(
                "{n} recording not copied: {why}. Copying again continues where it stopped.",
                "{n} recordings not copied: {why}. Copying again continues where it stopped.",
                failed.max(1),
                why = why
            ),
            true,
        ),
        None => (String::new(), false),
    }
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// The last two folders of a path, or only the last when both are long, for a line too short to hold
/// all of it; the full path is the tip, so the name of the folder is never the part that is cut.
fn tail(path: &Path) -> String {
    let names: Vec<String> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    match names.as_slice() {
        [.., parent, last] if names.len() > 2 && parent.chars().count() + last.chars().count() <= 24 => {
            format!("\u{2026}/{parent}/{last}")
        }
        [.., last] if names.len() > 2 => format!("\u{2026}/{last}"),
        _ => shown(path),
    }
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

fn stamp(ms: Option<i64>, tz: &TimeZone) -> String {
    crate::pages::recordings::date_text(ms, tz)
}

/// The local rows and what they say.
pub fn local_row(r: &LocalRecording, tz: &TimeZone) -> LocalRow {
    let origin = match r.origin {
        copies::Origin::Console => tr!("From the console"),
        copies::Origin::Computer => tr!("This computer"),
        copies::Origin::Unknown => tr!("Other"),
    };
    let tracks = trn!("{n} track", "{n} tracks", r.tracks.len());
    LocalRow {
        name: r.name.as_str().into(),
        date: stamp(r.created_ms, tz).into(),
        origin: origin.into(),
        duration: clock_text((r.duration_s * 1000.0) as i64).into(),
        size: size_text(r.size).into(),
        tracks: tracks.into(),
        recovered: r.recovered,
        ticked: false,
    }
}

fn channels_text(t: &Track, advanced: bool) -> String {
    let channels = match t.channels {
        1 => tr!("mono"),
        2 => tr!("stereo"),
        n => tr!("{n} channels", n = n),
    };
    if advanced {
        tr!(
            "{channels}, {rate} kHz, {bits} bit",
            channels = channels,
            rate = i18n::decimal(t.sample_rate as f64 / 1000.0, 1),
            bits = t.bits
        )
    } else {
        channels
    }
}

fn track_row(t: &Track, selected: bool, playing: bool, advanced: bool) -> TrackRow {
    TrackRow {
        title: t.title.as_str().into(),
        detail: channels_text(t, advanced).into(),
        duration: clock_text((t.duration_s * 1000.0) as i64).into(),
        selected,
        playing,
        playable: t.playable(),
        why: if t.playable() {
            SharedString::new()
        } else {
            tr!("This file has {channels} channels: export it to listen to it", channels = t.channels).into()
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wave {
    None,
    Loading,
    Ready,
    Failed,
}

struct ComputerRun {
    recorder: Recorder,
}

struct State {
    env: Env,
    settings: Settings,
    view: ConsoleView,
    selected: BTreeSet<String>,
    copied: HashMap<String, PathBuf>,
    plans: Vec<Plan>,
    session: Option<Session>,
    next_batch: u64,
    locals: Vec<LocalRecording>,
    local_selected: Option<usize>,
    track_selected: BTreeSet<String>,
    wave_path: Option<PathBuf>,
    wave_state: Wave,
    wave_cache: HashMap<PathBuf, audio::Waveform>,
    wave_duration: f64,
    playback: Option<Playback>,
    play_from: f64,
    formats: Vec<Format>,
    format: usize,
    mix: bool,
    export_busy: bool,
    export_summary: String,
    captures: Vec<Capture>,
    computer: Option<ComputerRun>,
    computer_end: Option<Ended>,
    computer_blocker: String,
    console_quiet_since: Option<Instant>,
    console_silent: Option<u64>,
    recovered: Vec<String>,
    timer: Timer,
    advanced: bool,
    detail: detail::Detail,
    /// What this computer read of the lent card, once it was asked.
    card_facts: Option<Computer>,
    card_asked: bool,
    ejecting: bool,
    /// The identity of a recording to play from its copy as soon as the copy in progress is done.
    listen_after: Option<String>,
}

type Shared = Rc<RefCell<State>>;

/// The files side of one console, once it is wired.
#[derive(Default)]
struct Files(Option<Shared>);

fn with_state<R>(at: &impl At, f: impl FnOnce(&Shared) -> R) -> Option<R> {
    let shared = at.state::<Files>().borrow().0.clone();
    shared.as_ref().map(f)
}

impl State {
    fn new(env: Env) -> State {
        let settings = Settings::load(&env.settings_path);
        let formats = recfiles::available_formats(env.ffmpeg.as_deref());
        let format = formats.iter().position(|f| f.label() == settings.format).unwrap_or(0);
        State {
            detail: detail::Detail::new(&settings),
            settings,
            view: ConsoleView::default(),
            selected: BTreeSet::new(),
            copied: HashMap::new(),
            plans: Vec::new(),
            session: None,
            next_batch: 0,
            locals: Vec::new(),
            local_selected: None,
            track_selected: BTreeSet::new(),
            wave_path: None,
            wave_state: Wave::None,
            wave_cache: HashMap::new(),
            wave_duration: 0.0,
            playback: None,
            play_from: 0.0,
            formats,
            format,
            mix: false,
            export_busy: false,
            export_summary: String::new(),
            captures: Vec::new(),
            computer: None,
            computer_end: None,
            computer_blocker: String::new(),
            console_quiet_since: None,
            console_silent: None,
            recovered: Vec::new(),
            timer: Timer::default(),
            advanced: false,
            card_facts: None,
            card_asked: false,
            ejecting: false,
            listen_after: None,
            env,
        }
    }

    fn folder(&self) -> PathBuf {
        self.settings.folder.clone().unwrap_or_else(|| self.env.default_folder.clone())
    }

    fn selected_recordings(&self) -> Vec<Recording> {
        self.view.recordings.iter().filter(|r| self.selected.contains(&key_of(r))).cloned().collect()
    }

    fn refresh_copied(&mut self) {
        self.copied = copies::copied_index(&self.folder());
    }

    fn rescan(&mut self) {
        let active = self.computer.as_ref().map(|c| c.recorder.folder().to_path_buf());
        let open = self.selected_local().map(|l| l.dir.clone());
        self.locals = local::scan(&self.folder(), active.as_deref());
        if let Some(dir) = open {
            self.local_selected = self.locals.iter().position(|l| l.dir == dir);
        }
        self.detail.ticked.retain(|d| self.locals.iter().any(|l| &l.dir == d));
        self.recovered.extend(self.locals.iter().filter(|l| l.recovered).map(|l| l.name.clone()));
        self.recovered.sort();
        self.recovered.dedup();
        if self.local_selected.is_some_and(|i| i >= self.locals.len()) {
            self.local_selected = None;
        }
        detail::open(self);
    }

    fn selected_local(&self) -> Option<&LocalRecording> {
        self.locals.get(self.local_selected?)
    }

    /// The files of the sound that starts at `path`, in order, each with its length.
    fn files_at(&self, path: &Path) -> Vec<(PathBuf, f64)> {
        let track = self.selected_local().and_then(|l| Some((l, l.track_at(path)?)));
        track.map_or_else(|| vec![(path.to_path_buf(), self.wave_duration)], |(l, t)| l.files(t))
    }

    fn sd_volume(&self) -> Option<&Volume> {
        self.view
            .volumes
            .iter()
            .find(|v| v.present && v.kind == openstentor_device::recordings::VolumeKind::Sd)
    }

    fn card_lent(&self) -> bool {
        self.sd_volume().is_some_and(Volume::lent)
    }

    fn copy_runs(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.finished.is_none())
    }

    fn copy_blocker(&self) -> String {
        if self.view.recorder.state.is_running() {
            return tr!(
                "Stop the recording first: while the card is lent to the computer, the console cannot record."
            );
        }
        match self.sd_volume() {
            None => tr!("There is no SD card in the console."),
            Some(_) => String::new(),
        }
    }

    fn facts(&self) -> Facts {
        let destination = self.view.volumes.iter().find(|v| v.present && v.is_rec_destination);
        let computer = self.computer.as_ref().map(|c| {
            let s = c.recorder.status();
            ComputerFacts {
                running: s.running,
                silent_s: s.silent_for.as_secs(),
                left_s: s.time_left().map(|d| d.as_secs()),
                ended: s.ended,
            }
        });
        let computer = computer.or_else(|| {
            self.computer_end.clone().map(|ended| ComputerFacts {
                running: false,
                silent_s: 0,
                left_s: None,
                ended: Some(ended),
            })
        });
        Facts {
            recorder: self.view.recorder.clone(),
            card_lent: self.view.volumes.iter().any(Volume::lent),
            has_destination: destination.is_some(),
            destination: destination.map(|v| v.kind.shown()).unwrap_or_default(),
            console_silent: self.console_silent,
            computer,
            recovered: self.recovered.clone(),
        }
    }
}

fn notify(ui: &AppWindow, kind: ToastKind, text: String) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

/// The health line of the card and the key that ejects it.
fn push_card(ui: &AppWindow, st: &State) {
    let page = ui.global::<RecordingsPage>();
    let card = st.sd_volume().and_then(|v| v.state);
    let health = card.and_then(|c| cardcare::health(&c, st.card_facts.as_ref()));
    page.set_health_text(health.as_ref().map(|h| h.text.as_str()).unwrap_or_default().into());
    page.set_health_kind(health.map_or(0, |h| h.level as i32));
    page.set_can_eject(st.card_lent() && !st.copy_runs());
    page.set_ejecting(st.ejecting);
}

fn push_console(ui: &AppWindow, st: &State) {
    push_card(ui, st);
    let page = ui.global::<RecordingsPage>();
    let keys: Vec<RecKey> = key_help(st.view.options.key)
        .into_iter()
        .map(|(name, text)| RecKey { name: name.into(), text: text.into() })
        .collect();
    set_rows(page.get_keys(), keys, |m| page.set_keys(m));
    let facts = st.facts();
    let warnings: Vec<RecWarning> =
        warnings(&facts).into_iter().map(|(kind, text)| RecWarning { kind, text: text.into() }).collect();
    set_rows(page.get_warnings(), warnings, |m| page.set_warnings(m));
    let options = &st.view.options;
    page.set_options_available(options.multitrack.is_some() || options.key.is_some());
    page.set_multitrack_mode(options.multitrack.map_or(-1, |m| match m {
        RecordingMultitrack::Off => 0,
        RecordingMultitrack::PreFader => 1,
        RecordingMultitrack::PostFader => 2,
        RecordingMultitrack::Unknown(_) => -1,
    }));
    page.set_bypass(options.bypass.unwrap_or(false));
    page.set_key_mode(options.key.map_or(-1, |k| match k {
        RecordButton::ShortPauses => 0,
        RecordButton::ShortStops => 1,
        RecordButton::Unknown(_) => -1,
    }));
    page.set_selected_count(st.selected_recordings().len() as i32);
    page.set_folder(shown(&st.folder()).into());
    page.set_folder_short(tail(&st.folder()).into());
    page.set_can_browse(st.env.picker.is_some());
}

/// Marks the rows of the console list: ticked, and already on this computer.
fn decorate(st: &State, rows: &mut [crate::RecordingRow], recordings: &[Recording]) {
    for (row, r) in rows.iter_mut().zip(recordings) {
        row.selected = st.selected.contains(&key_of(r));
        row.copied = if r.uuid.as_ref().is_some_and(|u| st.copied.contains_key(u)) {
            tr!("On this computer").into()
        } else {
            SharedString::new()
        };
    }
}

fn push_rows(ui: &AppWindow, st: &State) {
    let page = ui.global::<RecordingsPage>();
    let mut rows: Vec<crate::RecordingRow> = page.get_recordings().iter().collect();
    if rows.len() == st.view.recordings.len() {
        decorate(st, &mut rows, &st.view.recordings);
        set_rows(page.get_recordings(), rows, |m| page.set_recordings(m));
    }
    page.set_selected_count(st.selected_recordings().len() as i32);
}

fn push_copy(ui: &AppWindow, st: &State) {
    push_card(ui, st);
    let page = ui.global::<RecordingsPage>();
    let busy = st.session.as_ref().is_some_and(|s| s.finished.is_none());
    let finished = st.session.as_ref().is_some_and(|s| s.finished.is_some());
    let rows: Vec<CopyRow> = match &st.session {
        Some(s) => s
            .rows
            .iter()
            .map(|r| CopyRow {
                name: r.plan.name.as_str().into(),
                target: r.plan.target_name.as_str().into(),
                note: row_note(&r.state, &r.plan).into(),
                state: row_state_code(&r.state),
                progress: if r.total > 0 { (r.done as f64 / r.total as f64) as f32 } else { 0.0 },
                duration: length_text(r.plan.duration_s),
            })
            .collect(),
        None => st
            .plans
            .iter()
            .map(|p| CopyRow {
                name: p.name.as_str().into(),
                target: p.target_name.as_str().into(),
                note: row_note(&RowState::Waiting, p).into(),
                state: if p.status == Status::Copied { 4 } else { 0 },
                progress: 0.0,
                duration: length_text(p.duration_s),
            })
            .collect(),
    };
    set_rows(page.get_copy_rows(), rows, |m| page.set_copy_rows(m));
    page.set_copy_busy(busy);
    page.set_copy_finished(finished);
    if let Some(s) = &st.session {
        page.set_copy_progress(s.fraction());
        page.set_copy_stage(
            s.rows
                .iter()
                .find(|r| matches!(r.state, RowState::Copying | RowState::Verifying))
                .map(|r| format!("{}: {}", r.plan.target_name, row_note(&r.state, &r.plan)))
                .unwrap_or_else(|| stage_text(s))
                .into(),
        );
        page.set_copy_speed(s.speed().map(copies::speed_text).unwrap_or_default().into());
        page.set_copy_left(s.seconds_left().map(copies::left_text).unwrap_or_default().into());
        let (text, failed) = summary(s);
        page.set_copy_summary(text.into());
        page.set_copy_failed(failed);
        page.set_copy_outcome(outcome_code(s));
    } else {
        page.set_copy_outcome(0);
    }
    let blocker = st.copy_blocker();
    let to_copy = st.plans.iter().filter(|p| p.status != Status::Copied).count();
    page.set_copy_blocker(blocker.as_str().into());
    page.set_copy_can_start(blocker.is_empty() && to_copy > 0 && !busy);
    page.set_copy_start_text(
        match to_copy {
            0 => tr!("Nothing to copy"),
            n => trn!("Copy {n} recording", "Copy {n} recordings", n),
        }
        .into(),
    );
}

fn length_text(seconds: f64) -> SharedString {
    clock_text((seconds * 1000.0) as i64).into()
}

/// How the copy that ended ended: 1 all copied, 2 stopped, 3 failed; 0 while it runs.
fn outcome_code(session: &Session) -> i32 {
    match session.finished {
        None => 0,
        Some(BatchStatus::Done) => 1,
        Some(BatchStatus::Cancelled) => 2,
        Some(BatchStatus::Failed(_)) => 3,
    }
}

fn stage_text(s: &Session) -> String {
    use crate::transfers::Stage;
    match s.stage {
        Some(Stage::Entering) => tr!("Asking the console to lend its card"),
        Some(Stage::Waiting) => tr!("Waiting for the card to appear on this computer"),
        Some(Stage::Leaving) => tr!("Giving the card back to the console"),
        Some(Stage::Preparing) | None => tr!("Preparing"),
        _ => tr!("Copying"),
    }
}

fn push_local(ui: &AppWindow, st: &State) {
    let page = ui.global::<RecordingsPage>();
    let rows: Vec<LocalRow> = st
        .locals
        .iter()
        .map(|r| LocalRow { ticked: st.detail.ticked.contains(&r.dir), ..local_row(r, &st.env.tz) })
        .collect();
    set_rows(page.get_locals(), rows, |m| page.set_locals(m));
    page.set_local_selected(st.local_selected.map_or(-1, |i| i as i32));
    let playing = st.playback.as_ref().map(|p| p.path.clone());
    let tracks: Vec<TrackRow> = st
        .selected_local()
        .map(|l| {
            l.tracks
                .iter()
                .map(|t| {
                    let path = l.dir.join(&t.relative);
                    track_row(
                        t,
                        st.track_selected.contains(&t.relative),
                        playing.as_ref() == Some(&path),
                        st.advanced,
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let count = tracks.iter().filter(|t| t.selected).count();
    set_rows(page.get_tracks(), tracks, |m| page.set_tracks(m));
    page.set_export_count(count as i32);
    page.set_formats(model(st.formats.iter().map(|f| SharedString::from(f.label())).collect()));
    page.set_format(st.format as i32);
    page.set_can_mix(st.env.ffmpeg.is_some());
    page.set_mix(st.mix);
    page.set_export_summary(st.export_summary.as_str().into());
    page.set_export_busy(st.export_busy);
    page.set_export_note(export_note(st).into());
    page.set_player_missing(
        if st.env.player.is_none() { i18n::t(platform::RECORDING_PLAYER_MISSING) } else { String::new() }
            .into(),
    );
    page.set_wave_title(
        st.wave_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
            .into(),
    );
    page.set_wave_state(match st.wave_state {
        Wave::None => 0,
        Wave::Loading => 1,
        Wave::Ready => 2,
        Wave::Failed => 3,
    });
    page.set_folder(shown(&st.folder()).into());
    page.set_folder_short(tail(&st.folder()).into());
    detail::push(ui, st);
}

fn export_note(st: &State) -> String {
    if st.env.ffmpeg.is_none() {
        let how = openstentor_device::platform::install_hint("ffmpeg").unwrap_or("see ffmpeg.org");
        return tr!(
            "Install ffmpeg to export MP3, AAC, FLAC and Opus, or to mix tracks ({how}). WAV files are copied \
             as they are.",
            how = how
        );
    }
    String::new()
}

fn push_position(ui: &AppWindow, st: &State) {
    let page = ui.global::<RecordingsPage>();
    match &st.playback {
        Some(p) => {
            let at = p.position();
            page.set_play_active(true);
            page.set_play_position(clock_text((at * 1000.0) as i64).into());
            page.set_play_fraction(if st.wave_duration > 0.0 {
                (at / st.wave_duration).clamp(0.0, 1.0) as f32
            } else {
                0.0
            });
            page.set_play_text(
                tr!(
                    "{position} of {duration}",
                    position = clock_text((at * 1000.0) as i64),
                    duration = clock_text((st.wave_duration * 1000.0) as i64)
                )
                .into(),
            );
        }
        None => {
            page.set_play_active(false);
            page.set_play_position(clock_text((st.play_from * 1000.0) as i64).into());
            page.set_play_text(
                if st.wave_duration > 0.0 {
                    tr!(
                        "{position} of {duration}",
                        position = clock_text((st.play_from * 1000.0) as i64),
                        duration = clock_text((st.wave_duration * 1000.0) as i64)
                    )
                } else {
                    String::new()
                }
                .into(),
            );
            page.set_play_fraction(if st.wave_duration > 0.0 {
                (st.play_from / st.wave_duration).clamp(0.0, 1.0) as f32
            } else {
                0.0
            });
        }
    }
}

fn push_computer(ui: &AppWindow, st: &State) {
    let page = ui.global::<RecordingsPage>();
    let capture = capture::choose(&st.captures);
    page.set_every_channel_available(capture.is_some_and(capture::can_record_every_channel));
    page.set_every_channel(
        st.settings.every_channel && capture.is_some_and(capture::can_record_every_channel),
    );
    page.set_computer_available(capture.is_some() && st.computer.is_none());
    let blocker = if st.computer.is_some() {
        String::new()
    } else if !st.computer_blocker.is_empty() {
        st.computer_blocker.clone()
    } else if capture.is_none() && !platform::RECORDS {
        tr!(
            "Recording the console's sound on this computer is not available on this system. The console can record on its card, and the files are copied from there."
        )
    } else if capture.is_none() {
        capture::console_not_found()
    } else {
        String::new()
    };
    page.set_computer_blocker(blocker.into());
    match &st.computer {
        Some(c) => {
            let s = c.recorder.status();
            page.set_computer_recording(s.running);
            page.set_computer_elapsed(clock_text(s.elapsed.as_millis() as i64).into());
            page.set_computer_size(size_text(s.bytes).into());
            page.set_computer_level(crate::meters::Level::fraction(s.level_db, -60.0));
            page.set_computer_target(shown(c.recorder.folder()).into());
            page.set_computer_left(
                s.time_left().map(|d| remaining_on_disk_text(d.as_secs())).unwrap_or_default().into(),
            );
        }
        None => {
            page.set_computer_recording(false);
            page.set_computer_elapsed("00:00".into());
            page.set_computer_size(SharedString::new());
            page.set_computer_left(SharedString::new());
            page.set_computer_level(0.0);
        }
    }
}

fn push_all(ui: &AppWindow, st: &State) {
    push_console(ui, st);
    push_rows(ui, st);
    push_copy(ui, st);
    push_local(ui, st);
    push_position(ui, st);
    push_computer(ui, st);
}

/// The console state changed: remember what the page needs of it and refresh.
pub fn console_changed(ui: &AppWindow, view: ConsoleView) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.view == view {
            return;
        }
        let list_changed = st.view.recordings != view.recordings;
        st.view = view;
        if list_changed {
            let known: BTreeSet<String> = st.view.recordings.iter().map(key_of).collect();
            st.selected.retain(|k| known.contains(k));
        }
        st.advanced = ui.global::<Ui>().get_advanced();
        if st.card_lent() {
            if !st.card_asked && !st.copy_runs() {
                st.card_asked = true;
                (st.env.sender)(Command::InspectCard);
            }
        } else {
            st.card_asked = false;
            st.card_facts = None;
        }
        push_console(ui, &st);
        push_rows(ui, &st);
        if ui.global::<RecordingsPage>().get_copy_open() || st.session.is_some() {
            let tz = st.env.tz.clone();
            if st.session.is_none() {
                let (selected, folder) = (st.selected_recordings(), st.folder());
                st.plans = copies::plan(&selected, &folder, &tz);
            }
            push_copy(ui, &st);
        }
    });
}

/// What this computer read of the lent card arrived.
pub fn card_facts(ui: &AppWindow, facts: Option<Computer>) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.card_facts = facts;
        push_card(ui, &st);
    });
}

/// The card was ejected and given back, or the system kept it.
pub fn card_ejected(ui: &AppWindow, result: Result<(), String>) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.ejecting = false;
        if result.is_ok() {
            st.card_facts = None;
            st.card_asked = false;
        }
        push_card(ui, &st);
    });
    match result {
        Ok(()) => {
            notify(ui, ToastKind::Success, tr!("The card was ejected safely and given back to the console."))
        }
        Err(why) => notify(ui, ToastKind::Warning, tr!("The card was not ejected: {reason}", reason = why)),
    }
}

fn eject_card(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.ejecting || !st.card_lent() {
            return;
        }
        if st.copy_runs() {
            notify(
                ui,
                ToastKind::Warning,
                tr!("A copy is running. Wait for it to end, then eject the card."),
            );
            return;
        }
        st.ejecting = true;
        (st.env.sender)(Command::EjectCard);
        push_card(ui, &st);
    });
}

/// The rows of the console list, marked with what the controller knows.
pub fn mark_rows(ui: &AppWindow, rows: &mut [crate::RecordingRow], recordings: &[Recording]) {
    with_state(ui, |shared| decorate(&shared.borrow(), rows, recordings));
}

/// A reading of the main mix: counts how long it has been quiet while the console records.
pub fn meters(ui: &AppWindow, main_db: f32, now: Instant) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let recording = st.view.recorder.state == RecorderState::Recording;
        let silent = if !recording || main_db > capture::SILENCE_DB {
            st.console_quiet_since = None;
            None
        } else {
            let since = *st.console_quiet_since.get_or_insert(now);
            Some(now.saturating_duration_since(since).as_secs() / 5 * 5)
        };
        if silent != st.console_silent {
            st.console_silent = silent;
            push_console(ui, &st);
        }
    });
}

/// A batch update from the worker: follows the copy of the page.
pub fn batch_update(ui: &AppWindow, update: &BatchUpdate) -> bool {
    let id = match update {
        BatchUpdate::Stage { id, .. } | BatchUpdate::Item { id, .. } | BatchUpdate::Progress { id, .. } => {
            *id
        }
        BatchUpdate::Finished(report) => report.id,
    };
    if !copies::owns(id) {
        return false;
    }
    let mut listen = None;
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(session) = st.session.as_mut() else { return };
        if !session.update(update, Instant::now()) {
            return;
        }
        if let BatchUpdate::Finished(report) = update {
            let problems = session.write_notes(report);
            let (text, failed) = summary(session);
            st.refresh_copied();
            st.rescan();
            if !problems.is_empty() {
                notify(
                    ui,
                    ToastKind::Warning,
                    tr!("A copy could not be noted: {value}", value = problems.join("; ")),
                );
            }
            let took = st.session.as_ref().map(|s| s.started.elapsed()).unwrap_or_default();
            crate::desktop::job_finished(&text, failed, took);
            notify(ui, if failed { ToastKind::Error } else { ToastKind::Success }, text);
            push_all(ui, &st);
            listen = st.listen_after.take().filter(|uuid| st.copied.contains_key(uuid));
        } else {
            push_copy(ui, &st);
        }
    });
    if let Some(uuid) = listen {
        close_copy(ui);
        listen_local(ui, &uuid, 0.0);
    }
    true
}

/// Whether a recording of the console, by its identity, has a copy on this computer, and whether a
/// copy of it can start now.
pub fn copy_state(ui: &AppWindow, uuid: &str) -> (bool, bool) {
    with_state(ui, |shared| {
        let st = shared.borrow();
        (st.copied.contains_key(uuid), !st.copy_runs() && st.copy_blocker().is_empty())
    })
    .unwrap_or_default()
}

/// Plays on this computer the recording the console plays: from its copy, or once it is copied.
pub fn listen_here(ui: &AppWindow) -> bool {
    let path = with_state(ui, |shared| shared.borrow().view.player.path.clone()).flatten();
    path.is_some_and(|path| listen_to(ui, &path))
}

/// Plays on this computer the recording of the console at `path`, from the place where the console
/// stands in it: from its copy at once, or once it is copied. Says why when that cannot start.
/// Returns whether the sound now comes from this computer, or will once the copy is done.
pub fn listen_to(ui: &AppWindow, path: &str) -> bool {
    let page = ui.global::<RecordingsPage>();
    page.set_listen_note(SharedString::new());
    let found = with_state(ui, |shared| {
        let st = shared.borrow();
        let recording = st.view.recordings.iter().find(|r| r.path.as_deref() == Some(path))?;
        let uuid = recording.uuid.clone()?;
        let from = if st.view.player.path.as_deref() == Some(path) {
            openstentor_device::recordings::position_of(&st.view.player, recording.duration_s)
        } else {
            0.0
        };
        Some((uuid, key_of(recording), from))
    })
    .flatten();
    let Some((uuid, key, from)) = found else { return false };
    if copy_state(ui, &uuid).0 {
        listen_local(ui, &uuid, from);
        return true;
    }
    let blocker = with_state(ui, |shared| {
        let st = shared.borrow();
        if st.copy_runs() { tr!("A copy is already running: wait for it to end.") } else { st.copy_blocker() }
    })
    .unwrap_or_default();
    if !blocker.is_empty() {
        page.set_listen_note(blocker.into());
        return false;
    }
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.selected.clear();
        st.selected.insert(key);
        push_rows(ui, &st);
    });
    open_copy(ui);
    start_copy(ui);
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.listen_after = st.copy_runs().then_some(uuid);
    });
    true
}

/// Opens the copy of a recording of the console on this computer and plays its sound from `from_s`.
fn listen_local(ui: &AppWindow, uuid: &str, from_s: f64) {
    let found = with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let dir = st.copied.get(uuid)?.clone();
        if !st.locals.iter().any(|l| l.dir == dir) {
            st.rescan();
        }
        let index = st.locals.iter().position(|l| l.dir == dir)?;
        let local = &st.locals[index];
        let main = local.main_tracks().into_iter().next()?;
        Some((index as i32, local.dir.join(&main.relative)))
    })
    .flatten();
    let Some((index, path)) = found else { return };
    ui.global::<RecordingsPage>().set_tab(1);
    select_local(ui, index);
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        play_from(ui, &mut st, path, from_s.max(0.0));
        push_local(ui, &st);
        push_position(ui, &st);
    });
}

fn start_copy(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.session.as_ref().is_some_and(|s| s.finished.is_none()) || !st.copy_blocker().is_empty() {
            return;
        }
        if st.plans.iter().all(|p| p.status == Status::Copied) {
            return;
        }
        st.next_batch += 1;
        let id = ID_BASE + st.next_batch;
        let plans = st.plans.clone();
        let request = copies::request(id, &plans);
        st.session = Some(Session::new(id, plans));
        (st.env.sender)(Command::Batch(request));
        push_copy(ui, &st);
    });
}

/// Selects the most recent recording of the console and opens the copy on it, which is not started.
pub fn offer_latest(ui: &AppWindow) {
    let chosen = with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let latest = st.view.recordings.iter().max_by_key(|r| r.created_ms.unwrap_or(0)).map(key_of);
        if let Some(key) = latest {
            st.selected.clear();
            st.selected.insert(key);
            push_rows(ui, &st);
        }
    });
    if chosen.is_some() {
        open_copy(ui);
    }
}

fn open_copy(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.session.as_ref().is_some_and(|s| s.finished.is_some()) {
            st.session = None;
        }
        if st.session.is_none() {
            st.refresh_copied();
            let (selected, folder, tz) = (st.selected_recordings(), st.folder(), st.env.tz.clone());
            st.plans = copies::plan(&selected, &folder, &tz);
        }
        ui.global::<RecordingsPage>().set_copy_open(true);
        push_copy(ui, &st);
    });
}

fn close_copy(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        ui.global::<RecordingsPage>().set_copy_open(false);
        if st.session.as_ref().is_some_and(|s| s.finished.is_some()) {
            st.session = None;
            st.selected.clear();
            push_rows(ui, &st);
            push_copy(ui, &st);
        }
    });
}

fn set_folder(ui: &AppWindow, folder: &str) {
    let folder = folder.trim();
    if folder.is_empty() {
        return;
    }
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.session.as_ref().is_some_and(|s| s.finished.is_none()) {
            return;
        }
        st.settings.folder = Some(PathBuf::from(folder));
        if let Err(e) = st.settings.save(&st.env.settings_path) {
            notify(ui, ToastKind::Warning, tr!("The folder could not be remembered: {error}", error = e));
        }
        st.session = None;
        st.refresh_copied();
        st.rescan();
        let (selected, folder, tz) = (st.selected_recordings(), st.folder(), st.env.tz.clone());
        st.plans = copies::plan(&selected, &folder, &tz);
        push_all(ui, &st);
    });
}

fn browse(ui: &AppWindow) {
    let Some((picker, start)) = with_state(ui, |s| {
        let st = s.borrow();
        (st.env.picker.clone(), st.folder())
    })
    .and_then(|(p, s)| Some((p?, s))) else {
        return;
    };
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        if let Some(folder) = picker.ask_one(&Request::RecordingsFolder { start }) {
            let _ = weak.upgrade_in_event_loop(move |ui| set_folder(&ui, &shown(&folder)));
        }
    });
}

fn load_wave(ui: &AppWindow, st: &mut State, path: PathBuf) {
    st.wave_path = Some(path.clone());
    st.play_from = 0.0;
    detail::follow(st, &path);
    let files: Vec<PathBuf> = st.files_at(&path).into_iter().map(|(file, _)| file).collect();
    st.wave_duration = files.iter().filter_map(|f| audio::info(f).ok()).map(|i| i.duration()).sum();
    let page = ui.global::<RecordingsPage>();
    let as_long = |w: &&audio::Waveform| (w.duration() - st.wave_duration).abs() < 0.001;
    if let Some(w) = st.wave_cache.get(&path).filter(as_long) {
        page.set_wave_path(bars::path(w).into());
        page.set_wave_columns(bars::WIDTH);
        st.wave_state = Wave::Ready;
        return;
    }
    st.wave_state = Wave::Loading;
    page.set_wave_path(SharedString::new());
    let weak = ui.as_weak();
    let cache = st.env.cache.clone();
    let read = move || {
        crate::pages::recordings::wavecache::peaks(cache.as_deref(), &files, OVERVIEW_COLUMNS)
            .map(|w| (path.clone(), w))
    };
    fn apply(ui: &AppWindow, st: &mut State, result: std::io::Result<(PathBuf, audio::Waveform)>) {
        match result {
            Ok((path, w)) if st.wave_path.as_ref() == Some(&path) => {
                let page = ui.global::<RecordingsPage>();
                page.set_wave_path(bars::path(&w).into());
                page.set_wave_columns(bars::WIDTH);
                st.wave_cache.insert(path, w);
                st.wave_state = Wave::Ready;
            }
            Ok((path, w)) => {
                st.wave_cache.insert(path, w);
            }
            Err(_) => st.wave_state = Wave::Failed,
        }
        push_local(ui, st);
    }
    if st.env.background {
        std::thread::spawn(move || {
            let result = read();
            let _ = weak.upgrade_in_event_loop(move |ui| {
                with_state(&ui, |shared| apply(&ui, &mut shared.borrow_mut(), result));
            });
        });
    } else if let Some(ui) = weak.upgrade() {
        apply(&ui, st, read());
    }
}

fn select_local(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(i) = usize::try_from(index).ok().filter(|i| *i < st.locals.len()) else { return };
        stop_playback(&mut st);
        st.local_selected = Some(i);
        st.export_summary.clear();
        detail::open(&mut st);
        let local = st.locals[i].clone();
        st.track_selected = local.main_tracks().into_iter().map(|t| t.relative.clone()).collect();
        if let Some(first) = local.tracks.first() {
            load_wave(ui, &mut st, local.dir.join(&first.relative));
        }
        push_local(ui, &st);
        push_position(ui, &st);
    });
}

fn stop_playback(st: &mut State) {
    if let Some(mut p) = st.playback.take() {
        p.stop();
    }
}

fn play_from(ui: &AppWindow, st: &mut State, path: PathBuf, from: f64) {
    stop_playback(st);
    let Some(player) = st.env.player.clone() else { return };
    if st.wave_path.as_ref() != Some(&path) {
        load_wave(ui, st, path.clone());
    }
    let from = st.detail.cuts.skip_to(from).unwrap_or(from);
    let speed = detail::speed(st);
    let files = st.files_at(&path);
    let Some((file, start)) = local::part_at(&files, from) else { return };
    match Playback::start_at(&player, st.env.ffmpeg.as_deref(), file, from - start, speed) {
        Ok(p) => {
            st.play_from = from;
            st.playback = Some(p.part_of(&path, start));
        }
        Err(e) => notify(ui, ToastKind::Error, e),
    }
}

fn play_track(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(local) = st.selected_local().cloned() else { return };
        let Some(track) = usize::try_from(index).ok().and_then(|i| local.tracks.get(i)) else { return };
        if !track.playable() {
            return;
        }
        let path = local.dir.join(&track.relative);
        if st.playback.as_ref().is_some_and(|p| p.path == path) {
            stop_playback(&mut st);
        } else {
            play_from(ui, &mut st, path, 0.0);
        }
        push_local(ui, &st);
        push_position(ui, &st);
    });
}

fn seek(ui: &AppWindow, fraction: f32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(path) = st.wave_path.clone() else { return };
        if st.wave_duration <= 0.0 {
            return;
        }
        let from = f64::from(fraction.clamp(0.0, 1.0)) * st.wave_duration;
        play_from(ui, &mut st, path, from);
        push_local(ui, &st);
        push_position(ui, &st);
    });
}

fn toggle_track(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(relative) = st
            .selected_local()
            .and_then(|l| usize::try_from(index).ok().and_then(|i| l.tracks.get(i)))
            .map(|t| t.relative.clone())
        else {
            return;
        };
        if !st.track_selected.remove(&relative) {
            st.track_selected.insert(relative);
        }
        push_local(ui, &st);
    });
}

/// Where exports go: next to the recordings, not among them.
pub fn exports_dir(base: &Path) -> PathBuf {
    base.join(local::EXPORTS_DIR)
}

fn export_text(r: &local::ExportResult) -> String {
    let n = r.written.len();
    let files = trn!("{n} file", "{n} files", n);
    match (n, r.failed.first()) {
        (0, Some(why)) => tr!("Nothing exported: {why}", why = why),
        (_, Some(why)) => {
            tr!("{files} exported, {count} failed: {why}", files = files, count = r.failed.len(), why = why)
        }
        _ => tr!("{files} exported to the Exports folder.", files = files),
    }
}

fn channel_names(ui: &AppWindow) -> HashMap<MeterSource, String> {
    let mut names = HashMap::new();
    for (i, s) in ui.get_physical_strips().iter().enumerate() {
        names.insert(MeterSource::Fader(i as u8 + 1), s.name.to_string());
    }
    for (i, s) in ui.get_virtual_strips().iter().enumerate() {
        names.insert(MeterSource::VirtualFader(i as u8 + 1), s.name.to_string());
    }
    names
}

fn computer_record(ui: &AppWindow) {
    let names = channel_names(ui);
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.computer.is_some() {
            return;
        }
        st.captures = (st.env.captures)();
        st.computer_blocker.clear();
        st.computer_end = None;
        let Some(capture) = capture::choose(&st.captures).cloned() else {
            push_computer(ui, &st);
            return;
        };
        let mode = if st.settings.every_channel && capture::can_record_every_channel(&capture) {
            Mode::EveryChannel
        } else {
            Mode::MainMix
        };
        let base = st.folder();
        if let Err(e) = std::fs::create_dir_all(&base) {
            st.computer_blocker =
                tr!("The folder {file} cannot be created: {error}", file = base.display(), error = e);
            return push_computer(ui, &st);
        }
        if openstentor_device::transfer::free_space(&base).is_some_and(|f| f < capture::RESERVE * 2) {
            st.computer_blocker = tr!(
                "There is not enough room on this disk to record: free some space or choose another folder."
            );
            return push_computer(ui, &st);
        }
        let name = copies::readable_name(Some(local::now_ms()), &tr!("Computer recording"), &st.env.tz);
        let folder = base.join(free_name(&base, &name, None));
        let spec = Spec {
            name: tr!("Computer recording"),
            folder,
            channels: capture.channels,
            rate: capture.rate,
            tracks: capture::plan_tracks(&capture, mode, &names),
        };
        let started = (st.env.sources)(&capture).and_then(|source| Recorder::start(spec, source));
        match started {
            Ok(recorder) => st.computer = Some(ComputerRun { recorder }),
            Err(e) => st.computer_blocker = tr!("The recording could not start: {error}", error = e),
        }
        push_computer(ui, &st);
        push_console(ui, &st);
    });
}

fn computer_stop(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(mut run) = st.computer.take() else { return };
        let status = run.recorder.stop();
        let ended = status.ended.clone().filter(|e| *e != Ended::Stopped);
        let name =
            run.recorder.folder().file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        st.computer_end = ended;
        st.rescan();
        notify(ui, ToastKind::Success, tr!("Recording saved as {name}.", name = name));
        push_all(ui, &st);
    });
}

fn tick(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if let Some(p) = st.playback.as_mut()
            && p.finished()
        {
            let (path, end, heard) = (p.path.clone(), p.end(), p.position());
            if heard > end - 1.0 && end < st.wave_duration - 0.05 {
                play_from(ui, &mut st, path, end);
            } else {
                st.playback = None;
                st.play_from = 0.0;
            }
            push_local(ui, &st);
        }
        detail::skip_cuts(ui, &mut st);
        if st.playback.is_some() || ui.global::<RecordingsPage>().get_play_active() {
            push_position(ui, &st);
        }
        let ended = st.computer.as_ref().is_some_and(|c| !c.recorder.status().running);
        if ended {
            let status = st.computer.as_mut().map(|c| c.recorder.stop());
            st.computer = None;
            st.computer_end = status.and_then(|s| s.ended).filter(|e| *e != Ended::Stopped);
            st.rescan();
            push_all(ui, &st);
        } else if st.computer.is_some() {
            push_computer(ui, &st);
            push_console(ui, &st);
        }
    });
}

fn tab_changed(ui: &AppWindow, tab: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.advanced = ui.global::<Ui>().get_advanced();
        if tab == 1 {
            st.captures = (st.env.captures)();
            st.refresh_copied();
            st.rescan();
        }
        push_all(ui, &st);
    });
}

/// Connects the files side of the page. `sender` reaches the worker.
pub fn wire(ui: &AppWindow, env: Env) {
    let known = with_state(ui, Rc::clone);
    let shared = known.unwrap_or_else(|| Rc::new(RefCell::new(State::new(env))));
    ui.state::<Files>().borrow_mut().0 = Some(shared.clone());
    let page = ui.global::<RecordingsPage>();
    let weak = ui.as_weak();
    let on_ui = move |f: fn(&AppWindow)| {
        let weak = weak.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                f(&ui);
            }
        }
    };
    page.on_eject_card(on_ui.clone()(eject_card));
    page.on_open_copy(on_ui.clone()(open_copy));
    page.on_close_copy(on_ui.clone()(close_copy));
    page.on_start_copy(on_ui.clone()(start_copy));
    page.on_browse_folder(on_ui.clone()(browse));
    page.on_computer_record(on_ui.clone()(computer_record));
    page.on_computer_stop(on_ui.clone()(computer_stop));
    page.on_stop_playback(on_ui.clone()(|ui| {
        with_state(ui, |s| {
            let mut st = s.borrow_mut();
            st.play_from = detail::position(&st);
            stop_playback(&mut st);
            push_local(ui, &st);
            push_position(ui, &st);
        });
    }));
    page.on_refresh_locals(on_ui.clone()(|ui| tab_changed(ui, 1)));
    let w = ui.as_weak();
    page.on_cancel_copy(move || {
        with_state(&w, |s| (s.borrow().env.sender)(Command::CancelTransfer));
    });
    let w = ui.as_weak();
    page.on_open_folder(move || {
        with_state(&w, |s| {
            let folder = s.borrow().folder();
            let _ = paths::open_folder(&folder);
        });
    });
    let w = ui.as_weak();
    page.on_open_exports(move || {
        with_state(&w, |s| {
            let folder = exports_dir(&s.borrow().folder());
            let _ = paths::open_folder(&folder);
        });
    });
    let w = ui.as_weak();
    page.on_set_folder(move |f| {
        if let Some(ui) = w.upgrade() {
            set_folder(&ui, &f);
        }
    });
    let w = ui.as_weak();
    page.on_tab_changed(move |tab| {
        if let Some(ui) = w.upgrade() {
            tab_changed(&ui, tab);
        }
    });
    let w = ui.as_weak();
    page.on_toggle_selected(move |i| {
        let Some(ui) = w.upgrade() else { return };
        with_state(&ui, |s| {
            let mut st = s.borrow_mut();
            if let Some(key) = usize::try_from(i).ok().and_then(|i| st.view.recordings.get(i)).map(key_of)
                && !st.selected.remove(&key)
            {
                st.selected.insert(key);
            }
            push_rows(&ui, &st);
        });
    });
    let w = ui.as_weak();
    page.on_select_all(move |on| {
        let Some(ui) = w.upgrade() else { return };
        with_state(&ui, |s| {
            let mut st = s.borrow_mut();
            st.selected = if on { st.view.recordings.iter().map(key_of).collect() } else { BTreeSet::new() };
            push_rows(&ui, &st);
        });
    });
    let w = ui.as_weak();
    page.on_select_local(move |i| {
        if let Some(ui) = w.upgrade() {
            select_local(&ui, i);
        }
    });
    let w = ui.as_weak();
    page.on_play_track(move |i| {
        if let Some(ui) = w.upgrade() {
            play_track(&ui, i);
        }
    });
    let w = ui.as_weak();
    page.on_seek(move |f| {
        if let Some(ui) = w.upgrade() {
            seek(&ui, f);
        }
    });
    let w = ui.as_weak();
    page.on_toggle_track(move |i| {
        if let Some(ui) = w.upgrade() {
            toggle_track(&ui, i);
        }
    });
    let w = ui.as_weak();
    page.on_set_format(move |i| {
        let Some(ui) = w.upgrade() else { return };
        with_state(&ui, |s| {
            let mut st = s.borrow_mut();
            if let Some(f) = usize::try_from(i).ok().filter(|i| *i < st.formats.len()) {
                st.format = f;
                st.settings.format = st.formats[f].label().to_string();
                let _ = st.settings.save(&st.env.settings_path);
            }
            push_local(&ui, &st);
        });
    });
    let w = ui.as_weak();
    page.on_set_mix(move |on| {
        let Some(ui) = w.upgrade() else { return };
        with_state(&ui, |s| {
            let mut st = s.borrow_mut();
            st.mix = on;
            push_local(&ui, &st);
        });
    });
    let w = ui.as_weak();
    page.on_export_tracks(move || {
        if let Some(ui) = w.upgrade() {
            detail::export_now(&ui);
        }
    });
    let w = ui.as_weak();
    page.on_set_every_channel(move |on| {
        let Some(ui) = w.upgrade() else { return };
        with_state(&ui, |s| {
            let mut st = s.borrow_mut();
            st.settings.every_channel = on;
            let _ = st.settings.save(&st.env.settings_path);
            push_computer(&ui, &st);
        });
    });
    let timer_ui = ui.as_weak();
    shared.borrow().timer.start(TimerMode::Repeated, TICK, move || {
        if let Some(ui) = timer_ui.upgrade() {
            tick(&ui);
        }
    });
    detail::wire(ui);
    let mut st = shared.borrow_mut();
    if st.env.demo && local::scan(&st.folder(), None).is_empty() {
        demo::seed(&st.folder());
    }
    st.refresh_copied();
    st.rescan();
    push_all(ui, &st);
    drop(st);
    demo::apply(ui);
}

/// Steps the page once: playback position, the running recording. The timer does it on its own
/// in the application; tests call it.
pub fn step(ui: &AppWindow) {
    tick(ui);
}

/// Stops what plays and records on this computer.
pub fn shutdown(at: &impl At) {
    with_state(at, |s| {
        let mut st = s.borrow_mut();
        stop_playback(&mut st);
        if let Some(mut run) = st.computer.take() {
            run.recorder.stop();
        }
    });
}

/// Stops what runs on this computer and the export that is being written, as the application closes.
pub fn quit(at: &impl At) {
    shutdown(at);
    with_state(at, |s| detail::abandon(&mut s.borrow_mut()));
}

/// Whether the console records and nothing has been heard for a while.
pub fn records_silence(at: &impl At) -> bool {
    with_state(at, |s| s.borrow().console_silent.is_some_and(|s| s >= SILENCE_AFTER)).unwrap_or(false)
}

/// The recording options writes of the console, from the segmented controls.
pub fn multitrack_of(index: i32) -> Option<RecordingMultitrack> {
    match index {
        0 => Some(RecordingMultitrack::Off),
        1 => Some(RecordingMultitrack::PreFader),
        2 => Some(RecordingMultitrack::PostFader),
        _ => None,
    }
}

pub fn key_of_index(index: i32) -> Option<RecordButton> {
    match index {
        0 => Some(RecordButton::ShortPauses),
        1 => Some(RecordButton::ShortStops),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::recordings::PlayerState;

    #[test]
    fn the_folder_name_is_the_part_that_stays() {
        assert_eq!(tail(Path::new("/home/a/demo/records")), "\u{2026}/demo/records");
        assert_eq!(tail(Path::new("/home/a/demo-recordings/second-session")), "\u{2026}/second-session");
        assert_eq!(tail(Path::new("/home")), "/home");
    }

    fn recorder(state: RecorderState, remaining: Option<u64>) -> ConsoleRecorder {
        ConsoleRecorder { state, remaining_s: remaining, ..ConsoleRecorder::default() }
    }

    fn facts(state: RecorderState, remaining: Option<u64>) -> Facts {
        Facts {
            recorder: recorder(state, remaining),
            has_destination: true,
            destination: "SD card".into(),
            ..Facts::default()
        }
    }

    #[test]
    fn a_console_that_can_record_has_nothing_to_warn_about() {
        assert!(warnings(&facts(RecorderState::Idle, Some(92 * 3600))).is_empty());
    }

    #[test]
    fn no_card_is_an_error_and_a_lent_card_says_who_has_it() {
        let none = Facts { has_destination: false, ..facts(RecorderState::Unavailable, None) };
        let w = warnings(&none);
        assert_eq!(w[0].0, 2);
        assert!(w[0].1.contains("No card"));
        let lent = Facts { card_lent: true, ..none };
        assert!(warnings(&lent)[0].1.contains("lent to this computer"));
    }

    #[test]
    fn little_room_is_warned_in_two_steps() {
        assert_eq!(warnings(&facts(RecorderState::Idle, Some(20 * 60)))[0].0, 1);
        let last = warnings(&facts(RecorderState::Idle, Some(3 * 60)));
        assert_eq!(last[0].0, 2);
        assert!(last[0].1.contains("3 min left") || last[0].1.contains("min left"), "{}", last[0].1);
        assert!(warnings(&facts(RecorderState::Idle, Some(31 * 60))).is_empty());
    }

    #[test]
    fn silence_is_only_reported_while_recording_and_after_ten_seconds() {
        let quiet = |state, s| Facts { console_silent: Some(s), ..facts(state, Some(90_000)) };
        assert!(warnings(&quiet(RecorderState::Recording, 5)).is_empty());
        assert!(warnings(&quiet(RecorderState::Idle, 30)).is_empty());
        assert!(warnings(&quiet(RecorderState::Paused, 30)).is_empty());
        let w = warnings(&quiet(RecorderState::Recording, 15));
        assert_eq!(w.len(), 1);
        assert!(w[0].1.contains("15 s") && w[0].1.contains("main mix"));
    }

    #[test]
    fn what_ended_a_recording_on_this_computer_is_said_with_what_was_kept() {
        let ended = |e| Facts {
            computer: Some(ComputerFacts { running: false, silent_s: 0, left_s: None, ended: Some(e) }),
            ..facts(RecorderState::Idle, Some(90_000))
        };
        assert!(warnings(&ended(Ended::DiskFull))[0].1.contains("saved"));
        assert!(warnings(&ended(Ended::SourceLost))[0].1.contains("no longer sends"));
        assert!(warnings(&ended(Ended::Stopped)).is_empty());
        let running = Facts {
            computer: Some(ComputerFacts { running: true, silent_s: 20, left_s: Some(300), ended: None }),
            ..facts(RecorderState::Idle, Some(90_000))
        };
        assert_eq!(warnings(&running).len(), 2);
    }

    #[test]
    fn the_keys_follow_the_record_key_setting() {
        assert!(key_help(Some(RecordButton::ShortPauses))[0].1.contains("a short press pauses"));
        assert!(key_help(Some(RecordButton::ShortStops))[0].1.contains("a short press stops"));
        assert_eq!(key_help(None).len(), 3);
    }

    #[test]
    fn the_position_on_the_console_reads_as_time_of_length() {
        let player =
            Player { state: PlayerState::Playing, path: None, progress: 0.5, position_s: Some(12.0) };
        assert_eq!(position_text(&player, Some(225.0)), "00:12 of 03:45");
        let by_progress = Player { position_s: None, ..player };
        assert_eq!(position_text(&by_progress, Some(100.0)), "00:50 of 01:40");
        assert_eq!(position_text(&by_progress, None), "00:00");
    }

    #[test]
    fn recordings_without_identity_still_have_a_key() {
        let r = |uuid: Option<&str>, uid| Recording {
            uid,
            name: "R".into(),
            uuid: uuid.map(str::to_string),
            path: None,
            folder: None,
            created_ms: None,
            duration_s: None,
        };
        assert_eq!(key_of(&r(Some("aa"), Some(1))), "aa");
        assert_eq!(key_of(&r(None, Some(4))), "uid-4");
        assert_eq!(key_of(&r(None, None)), "R");
    }

    #[test]
    fn export_results_are_summed_up() {
        let ok = local::ExportResult { written: vec!["/a".into(), "/b".into()], failed: vec![] };
        assert_eq!(export_text(&ok), "2 files exported to the Exports folder.");
        let bad = local::ExportResult { written: vec![], failed: vec!["x: ffmpeg is not installed".into()] };
        assert!(export_text(&bad).starts_with("Nothing exported"));
        assert_eq!(multitrack_of(2), Some(RecordingMultitrack::PostFader));
        assert_eq!(key_of_index(1), Some(RecordButton::ShortStops));
        assert_eq!(multitrack_of(7), None);
    }
}
