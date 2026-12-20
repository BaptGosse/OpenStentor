//! Recording a sound on this computer and putting it on a pad.
//!
//! The computer records, from the sound the console already sends over USB (or from what the
//! computer plays). Nothing reaches the console before the last button: the take is cut and named
//! here, then goes to the pad as any sound file does, through [`session::begin_send`]. The console's
//! own pad recorder (`padRecordStateRequest`) is never written: it restarted a console.

use openstentor_i18n::{self as i18n, tr, trn};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime};

use openstentor_device::audio;
use openstentor_device::pads::{self, PadType};
use openstentor_device::recfiles::safe_name;
use openstentor_device::transfer::free_space;
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use super::{Sender, session};
use crate::capture::{
    self, AudioSource, ComputerOffer, Demo, Ended, Feed, RESERVE, Recorder, Spec, TrackPlan,
};
use crate::copies::{NOTE_FILE, OPEN_FILE};
use crate::kept;
use crate::library::{self, PreviewSettings};
use crate::meters::{Capture, Level, SampleFormat, Source, Track, decode, to_db};
use crate::pages::recordings::{clock_text, remaining_on_disk_text, remaining_text};
use crate::pages::{files, trim as wave};
use crate::window::At;
use crate::{AppWindow, PadsPage, Pages, RecordSource, ToastKind, Ui, paths};

/// The longest sound this page records: ten minutes, 173 MB once it is a 48 kHz 24-bit stereo file.
pub const MAX_SECONDS: u64 = 600;
/// A take shorter than this is thrown away without a word: nothing was said.
const MIN_SECONDS: f64 = 0.3;
/// A pad name is cut at this many characters by the console.
const NAME_LENGTH: usize = 32;
/// Bytes of one second of the file that is sent.
const BYTES_PER_SECOND: u64 = 48_000 * 3 * 2;
/// Bars across the waveform, each of them [`capture::WAVE_MS`] of sound until the take outgrows them.
pub const BARS: usize = 240;
/// Seconds without sound after which the panel says that nothing arrives.
const SILENT_AFTER: Duration = Duration::from_secs(3);
const TICK: Duration = Duration::from_millis(80);
/// How much the meter falls at each tick.
const FALL: f32 = 0.07;
/// Folder of [`Env::folder`] for the sounds that are sent, each alone in a folder that [`kept`] names.
const SENT_DIR: &str = "send";
/// Empty file beside a sound that is on no pad yet. It tells the next start about it, and [`kept::tidy`]
/// leaves a folder that holds two files alone.
const UNSENT: &str = "not-on-a-pad";

/// `step` of the page.
pub const CLOSED: i32 = 0;
pub const CHOOSING: i32 = 1;
pub const RECORDING: i32 = 2;
pub const REVIEWING: i32 = 3;

/// What the computer itself plays, as an audio source; `None` where it cannot be recorded.
pub type Computer = Arc<dyn Fn(Option<u64>) -> io::Result<Box<dyn AudioSource>> + Send + Sync>;

/// What the panel needs from the computer, replaceable in tests.
#[derive(Clone)]
pub struct Env {
    pub captures: files::Captures,
    pub sources: files::Sources,
    pub computer: Option<Computer>,
    /// What the list says about the sound of the computer now; it can change while the page is open
    /// (a virtual sound device is installed).
    pub offer: Arc<dyn Fn() -> ComputerOffer + Send + Sync>,
    /// Where the takes live while they are cut: the cache folder of the application.
    pub folder: PathBuf,
    /// Whether the sound of the console can be recorded on this computer.
    pub records: bool,
    /// Free space the disk must have before a recording; [`room_needed`] on a real computer.
    pub room: u64,
}

impl Env {
    /// The real computer: the console's shared sound everywhere it is read, and what the computer plays where the system offers a way.
    pub fn system(files: &files::Env) -> Env {
        let computer: Option<Computer> = capture::records_computer_sound().then(|| {
            let make: Computer = Arc::new(capture::open_computer);
            make
        });
        Env {
            captures: files.captures.clone(),
            sources: files.sources.clone(),
            computer,
            offer: Arc::new(capture::computer_offer),
            folder: paths::cache_dir().join("pad-record"),
            records: crate::platform::RECORDS,
            room: room_needed(),
        }
    }

    /// The demo console: an invented sound that begins after a moment of silence, so that the cut
    /// of the silences can be seen.
    pub fn demo(files: &files::Env) -> Env {
        let sources: files::Sources = Arc::new(|c: &Capture| -> io::Result<Box<dyn AudioSource>> {
            Ok(Box::new(Demo::new(c.channels, c.rate).after_silence(0.8)))
        });
        let computer: Computer = Arc::new(|_| -> io::Result<Box<dyn AudioSource>> {
            Ok(Box::new(Demo::new(capture::COMPUTER_CHANNELS, capture::COMPUTER_RATE).after_silence(0.8)))
        });
        Env {
            captures: files.captures.clone(),
            sources,
            computer: Some(computer),
            offer: Arc::new(|| ComputerOffer::Ready(vec![demo_source()])),
            folder: paths::cache_dir().join("pad-record"),
            records: true,
            room: room_needed(),
        }
    }
}

/// The one source of the demo computer.
fn demo_source() -> capture::ComputerSource {
    capture::ComputerSource {
        key: capture::computer_key(""),
        name: String::new(),
        kind: capture::ComputerKind::PipeWire,
    }
}

/// Where a sound comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A track of the console's capture.
    Console(Track),
    /// What the computer plays, from the source of this number ([`capture::source_id`]).
    Computer(u64),
}

/// One line of the list of what to record.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub name: String,
    pub detail: String,
    pub colour: Option<Color>,
    /// `None` when the source cannot be recorded now; `why` then says what to change.
    pub origin: Option<Origin>,
    pub why: String,
}

/// What the console calls a channel and the colour it gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    pub colour: Option<Color>,
}

/// The words for a source, in the language of the user.
pub fn source_text(source: Source) -> String {
    match source {
        Source::MainMix => tr!("Main mix"),
        Source::Fader(n) => tr!("Fader {fader}", fader = n),
        Source::VirtualFader(n) => tr!("Virtual fader {fader}", fader = n),
        Source::Combo(n) => tr!("Input {input}", input = n),
        Source::Bluetooth => tr!("Bluetooth"),
        Source::SmartPads => tr!("Pads"),
        Source::System => tr!("System"),
        Source::Chat => tr!("Chat"),
        Source::Usb2 => tr!("USB 2"),
        Source::ChatSend => tr!("Chat send"),
        Source::Secondary => tr!("USB 2 capture"),
        Source::Unknown(n) => tr!("Channel {channel}", channel = u32::from(n) + 1),
    }
}

/// A track whose left channel is heard on both sides when it has no right one, so that every take
/// is the stereo file the console wants.
fn stereo(track: Track) -> Track {
    Track { right: Some(track.right.unwrap_or(track.left)), ..track }
}

/// The sources to offer, in order. A source that cannot be recorded stays in the list, with what to
/// change. `capture` is the console's main capture, `records` says whether this computer can
/// record the console at all and `computer` what is offered for its own sound.
pub fn choices(
    capture: Option<&Capture>,
    names: &HashMap<Source, Named>,
    records: bool,
    computer: &ComputerOffer,
) -> Vec<Choice> {
    let missing = if records {
        capture::console_not_found()
    } else {
        tr!("Recording the console's sound is not available on this system.")
    };
    let tracks = capture.map(Capture::tracks).unwrap_or_default();
    let main = tracks.iter().find(|t| t.source == Source::MainMix).copied();
    let mut list = vec![Choice {
        name: tr!("Everything you hear"),
        detail: tr!("The main mix of the console"),
        colour: None,
        origin: main.map(|t| Origin::Console(stereo(t))),
        why: if main.is_some() { String::new() } else { missing.clone() },
    }];
    let channels: Vec<Track> = tracks.iter().filter(|t| t.source != Source::MainMix).copied().collect();
    if channels.is_empty() {
        list.push(Choice {
            name: tr!("One microphone or channel"),
            detail: String::new(),
            colour: None,
            origin: None,
            why: if capture.is_some() {
                tr!(
                    "The console sends only its main mix to the computer. Turn on the multitrack output in the Mixes page to record one microphone or channel alone."
                )
            } else {
                missing
            },
        });
    }
    for track in channels {
        let label = source_text(track.source);
        let named = names.get(&track.source).filter(|n| !n.name.trim().is_empty());
        list.push(Choice {
            name: named.map_or_else(|| label.clone(), |n| n.name.trim().to_owned()),
            detail: if named.is_some() { label } else { String::new() },
            colour: named.and_then(|n| n.colour),
            origin: Some(Origin::Console(stereo(track))),
            why: String::new(),
        });
    }
    match computer {
        ComputerOffer::Absent => {}
        ComputerOffer::Ready(sources) => list.extend(sources.iter().map(|source| Choice {
            name: tr!("Sound of this computer"),
            detail: capture::computer_detail(source),
            colour: None,
            origin: Some(Origin::Computer(capture::source_id(&source.key))),
            why: String::new(),
        })),
        ComputerOffer::Missing(why) => list.push(Choice {
            name: tr!("Sound of this computer"),
            detail: tr!("What this computer plays"),
            colour: None,
            origin: None,
            why: why.clone(),
        }),
    }
    list
}

/// The loudest sample of the channels of `track` in interleaved `samples`.
pub fn peak_of(samples: &[f32], channels: usize, track: Track) -> f32 {
    if channels == 0 {
        return 0.0;
    }
    samples
        .chunks_exact(channels)
        .flat_map(|frame| [frame.get(track.left), track.right.and_then(|r| frame.get(r))])
        .flatten()
        .filter(|s| s.is_finite())
        .fold(0.0, |m, s| m.max(s.abs()))
}

/// The bars of a take that is still growing, in a box of one unit per bar and 200 high: one bar for
/// each column while they fit in `capacity`, then several columns to a bar. 100 is the middle.
pub fn live_path(columns: &[(f32, f32)], capacity: usize) -> String {
    if columns.is_empty() || capacity == 0 {
        return String::new();
    }
    let group = columns.len().div_ceil(capacity);
    let peak = columns.iter().map(|c| c.0.abs().max(c.1.abs())).fold(0.0_f32, f32::max).max(0.25);
    let mut out = String::with_capacity(columns.len() / group * 24);
    for (i, chunk) in columns.chunks(group).enumerate() {
        let loudest = chunk.iter().map(|c| c.0.abs().max(c.1.abs())).fold(0.0_f32, f32::max);
        let half = (f64::from(loudest / peak).clamp(0.0, 1.0) * 96.0).max(1.5);
        let _ = write!(out, "M{i}.5 {:.1} L{i}.5 {:.1} ", 100.0 - half, 100.0 + half);
    }
    out
}

/// The text a take gets as its name when the user has not typed one.
fn default_name() -> String {
    tr!("Recording")
}

/// Name of the file sent to the console: the name typed, as the console keeps it.
pub fn sent_name(typed: &str) -> String {
    let typed: String = typed.trim().chars().take(NAME_LENGTH).collect();
    let name = if typed.is_empty() { default_name() } else { typed };
    safe_name(&name)
}

/// What it takes on the disk of this computer to record and cut a sound of the longest length.
pub fn room_needed() -> u64 {
    RESERVE + 2 * MAX_SECONDS * BYTES_PER_SECOND
}

/// Listens to a source to show its level before the recording starts.
struct Listener {
    peak: Arc<AtomicU32>,
    lost: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Listener {
    fn start(mut source: Box<dyn AudioSource>, channels: usize, track: Track) -> Listener {
        let peak = Arc::new(AtomicU32::new(0));
        let lost = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let (p, l, s) = (peak.clone(), lost.clone(), stop.clone());
        let thread = thread::spawn(move || {
            let frame_bytes = (channels * 4).max(4);
            let (mut pending, mut samples): (Vec<u8>, Vec<f32>) = (Vec::new(), Vec::new());
            while !s.load(Ordering::SeqCst) {
                match source.next(Duration::from_millis(100)) {
                    Feed::End => {
                        l.store(true, Ordering::SeqCst);
                        break;
                    }
                    Feed::Idle => {}
                    Feed::Data(data) => {
                        pending.extend_from_slice(&data);
                        let whole = pending.len() - pending.len() % frame_bytes;
                        samples.clear();
                        decode(SampleFormat::F32, &pending[..whole], &mut samples);
                        pending.drain(..whole);
                        p.fetch_max(peak_of(&samples, channels, track).to_bits(), Ordering::SeqCst);
                    }
                }
            }
        });
        Listener { peak, lost, stop, thread: Some(thread) }
    }

    /// The loudest sample since the last call.
    fn take_peak(&self) -> f32 {
        f32::from_bits(self.peak.swap(0, Ordering::SeqCst))
    }

    fn is_lost(&self) -> bool {
        self.lost.load(Ordering::SeqCst)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A finished take, in a folder of the cache.
struct Take {
    folder: PathBuf,
    files: Vec<PathBuf>,
    file: PathBuf,
    columns: Vec<(f32, f32)>,
}

#[derive(Default)]
struct Playing {
    child: Mutex<Option<Child>>,
    generation: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct State {
    env: Option<Env>,
    sender: Option<Sender>,
    capture: Option<Capture>,
    choices: Vec<Choice>,
    chosen: usize,
    step: i32,
    listener: Option<Listener>,
    run: Option<Recorder>,
    take: Option<Take>,
    shown_level: f32,
    playing: Arc<Playing>,
    /// The sound is not listened to while another page is shown.
    parked: bool,
    timer: slint::Timer,
}

fn with<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

fn say(ui: &AppWindow, kind: ToastKind, text: &str) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn problem(ui: &AppWindow, text: &str) {
    ui.global::<PadsPage>().set_record_problem(text.into());
}

fn update_rows<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    if let Some(model) = current.as_any().downcast_ref::<VecModel<T>>()
        && model.row_count() == rows.len()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if model.row_data(i).as_ref() != Some(&row) {
                model.set_row_data(i, row);
            }
        }
        return None;
    }
    Some(ModelRc::from(std::rc::Rc::new(VecModel::from(rows))))
}

fn channel_names(ui: &AppWindow) -> HashMap<Source, Named> {
    let mut names = HashMap::new();
    let named =
        |s: crate::Strip| Named { name: s.name.to_string(), colour: s.has_colour.then_some(s.colour) };
    for (i, s) in ui.get_physical_strips().iter().enumerate() {
        names.insert(Source::Fader(i as u8 + 1), named(s));
    }
    for (i, s) in ui.get_virtual_strips().iter().enumerate() {
        names.insert(Source::VirtualFader(i as u8 + 1), named(s));
    }
    names
}

fn show_step(ui: &AppWindow, step: i32) {
    with(ui, |s| s.step = step);
    ui.global::<PadsPage>().set_record_step(step);
}

fn show_choices(ui: &AppWindow) {
    let (rows, chosen) = with(ui, |s| {
        let rows: Vec<RecordSource> = s
            .choices
            .iter()
            .map(|c| RecordSource {
                name: c.name.as_str().into(),
                detail: c.detail.as_str().into(),
                colour: c.colour.unwrap_or_default(),
                has_colour: c.colour.is_some(),
                available: c.origin.is_some(),
                why: c.why.as_str().into(),
            })
            .collect();
        (rows, s.chosen)
    });
    let page = ui.global::<PadsPage>();
    if let Some(model) = update_rows(page.get_record_sources(), rows) {
        page.set_record_sources(model);
    }
    page.set_record_chosen(i32::try_from(chosen).unwrap_or(0));
}

/// The line to keep chosen in `list`: the one with the same origin as `before`, else the first
/// that can be recorded. Two channels can carry the same name; their origins differ.
fn kept_choice(list: &[Choice], before: Option<Origin>) -> usize {
    list.iter()
        .position(|c| before.is_some() && c.origin == before)
        .or_else(|| list.iter().position(|c| c.origin.is_some()))
        .unwrap_or(0)
}

/// Looks at what the console sends now and lists it again, keeping the source that was chosen when
/// it is still there.
fn refresh(ui: &AppWindow) {
    let Some(env) = with(ui, |s| s.env.clone()) else { return };
    let captures = (env.captures)();
    let names = channel_names(ui);
    let capture = capture::choose_main(&captures).cloned();
    let offer = if env.computer.is_some() { (env.offer)() } else { ComputerOffer::Absent };
    let list = choices(capture.as_ref(), &names, env.records, &offer);
    with(ui, |s| {
        let before = s.choices.get(s.chosen).and_then(|c| c.origin);
        s.chosen = kept_choice(&list, before);
        s.choices = list;
        s.capture = capture;
    });
    show_choices(ui);
}

fn open_source(
    env: &Env,
    capture: Option<&Capture>,
    origin: Origin,
) -> io::Result<(Box<dyn AudioSource>, usize, u32, Track)> {
    match (origin, capture) {
        (Origin::Console(track), Some(capture)) => {
            Ok(((env.sources)(capture)?, capture.channels, capture.rate, track))
        }
        (Origin::Computer(id), _) => {
            let make = env
                .computer
                .as_ref()
                .ok_or_else(|| io::Error::other(tr!("the sound of this computer cannot be recorded here")))?;
            let source = make(Some(id))?;
            Ok((source, capture::COMPUTER_CHANNELS, capture::COMPUTER_RATE, Track::stereo(Source::System, 0)))
        }
        (Origin::Console(_), None) => Err(io::Error::other("the console's sound was not found")),
    }
}

fn start_listener(ui: &AppWindow) {
    stop_listener(ui);
    let setup = with(ui, |s| {
        let env = s.env.clone()?;
        let origin = s.choices.get(s.chosen).and_then(|c| c.origin)?;
        Some((env, origin, s.capture.clone()))
    });
    let page = ui.global::<PadsPage>();
    page.set_record_can_record(false);
    let Some((env, origin, capture)) = setup else { return };
    match open_source(&env, capture.as_ref(), origin) {
        Ok((source, channels, _, track)) => {
            with(ui, |s| s.listener = Some(Listener::start(source, channels, track)));
            problem(ui, "");
            page.set_record_can_record(true);
        }
        Err(e) => problem(ui, &tr!("The sound could not be opened: {error}", error = e)),
    }
}

fn stop_listener(ui: &AppWindow) {
    let listener = with(ui, |s| {
        s.shown_level = 0.0;
        s.listener.take()
    });
    drop(listener);
    ui.global::<PadsPage>().set_record_level(0.0);
}

/// Opens the panel in place of the editor of the pad.
pub fn open(ui: &AppWindow) {
    let Some(env) = with(ui, |s| s.env.clone()) else { return };
    let page = ui.global::<PadsPage>();
    if !env.records {
        say(ui, ToastKind::Info, &page.get_record_blocked());
        return;
    }
    page.set_library_open(false);
    if with(ui, |s| s.step) == CLOSED {
        forget_take(ui);
        page.set_record_cut_start(0.0);
        page.set_record_cut_stop(1.0);
        page.set_record_bars(SharedString::new());
        page.set_record_time("00:00".into());
        page.set_record_playing(false);
        problem(ui, "");
        show_step(ui, CHOOSING);
        refresh(ui);
        start_listener(ui);
        start_timer(ui);
    }
    if let Err(why) = room_check(&env) {
        problem(ui, &why);
    }
    page.set_record_open(true);
}

fn room_check(env: &Env) -> Result<(), String> {
    fs::create_dir_all(&env.folder).map_err(|e| {
        tr!("The folder {file} cannot be created: {error}", file = env.folder.display(), error = e)
    })?;
    match free_space(&env.folder) {
        Some(free) if free < env.room => Err(tr!(
            "There is not enough room on this disk to record a sound: free some space, then try again."
        )),
        _ => Ok(()),
    }
}

fn start_timer(ui: &AppWindow) {
    let weak = ui.as_weak();
    with(ui, |s| {
        s.timer.start(slint::TimerMode::Repeated, TICK, move || {
            if let Some(ui) = weak.upgrade() {
                tick(&ui);
            }
        });
    });
}

fn level_fraction(db: f32) -> f32 {
    Level::fraction(db, -60.0)
}

fn tick(ui: &AppWindow) {
    let page = ui.global::<PadsPage>();
    match with(ui, |s| s.step) {
        CHOOSING if ui.get_page() != ui.global::<Pages>().get_pads() => {
            if with(ui, |s| s.listener.is_some()) {
                stop_listener(ui);
                with(ui, |s| s.parked = true);
            }
        }
        CHOOSING => {
            if with(ui, |s| std::mem::take(&mut s.parked)) {
                start_listener(ui);
            }
            let (peak, lost) = with(ui, |s| {
                let peak = s.listener.as_ref().map(Listener::take_peak);
                let lost = s.listener.as_ref().is_some_and(Listener::is_lost);
                s.shown_level =
                    peak.map_or(0.0, |p| level_fraction(to_db(p))).max(s.shown_level - FALL).max(0.0);
                (s.shown_level, lost)
            });
            page.set_record_level(peak);
            if lost {
                stop_listener(ui);
                page.set_record_can_record(false);
                problem(
                    ui,
                    &tr!(
                        "The sound stopped arriving. Check the USB cable of the console, then press Look again."
                    ),
                );
            }
        }
        RECORDING => tick_recording(ui),
        _ => {}
    }
    if page.get_record_playing() {
        let playing = with(ui, |s| s.playing.clone());
        let ended =
            lock(&playing.child).as_mut().is_some_and(|c| c.try_wait().map(|s| s.is_some()).unwrap_or(true));
        if ended {
            page.set_record_playing(false);
        }
    }
}

fn tick_recording(ui: &AppWindow) {
    let page = ui.global::<PadsPage>();
    let seen = with(ui, |s| s.run.as_ref().map(|r| (r.status(), r.wave())));
    let Some((status, wave)) = seen else { return };
    let elapsed = status.elapsed.as_secs();
    page.set_record_time(clock_text(i64::try_from(status.elapsed.as_millis()).unwrap_or(i64::MAX)).into());
    page.set_record_level(level_fraction(status.level_db));
    page.set_record_silent(status.silent_for >= SILENT_AFTER);
    page.set_record_bars(live_path(&wave, BARS).into());
    let left = MAX_SECONDS.saturating_sub(elapsed);
    let text = match status.time_left() {
        Some(disk) if disk.as_secs() < left => remaining_on_disk_text(disk.as_secs()),
        _ => remaining_text(left),
    };
    page.set_record_left(text.into());
    if status.running && elapsed >= MAX_SECONDS {
        say(
            ui,
            ToastKind::Info,
            &trn!(
                "The recording stopped: a sound can last up to {n} minute.",
                "The recording stopped: a sound can last up to {n} minutes.",
                MAX_SECONDS / 60
            ),
        );
    }
    if !status.running || elapsed >= MAX_SECONDS {
        finish(ui, if status.running { Some(Ended::Stopped) } else { status.ended.clone() });
    }
}

/// Turns the key: starts the recording of the source that is chosen.
pub fn begin(ui: &AppWindow) {
    if with(ui, |s| s.step) != CHOOSING {
        return;
    }
    let Some(env) = with(ui, |s| s.env.clone()) else { return };
    if let Err(why) = room_check(&env) {
        return problem(ui, &why);
    }
    let setup = with(ui, |s| {
        let origin = s.choices.get(s.chosen).and_then(|c| c.origin)?;
        Some((origin, s.capture.clone()))
    });
    let Some((origin, capture)) = setup else {
        return problem(ui, &tr!("Choose a sound to record."));
    };
    stop_listener(ui);
    let started = open_source(&env, capture.as_ref(), origin).and_then(|(source, channels, rate, track)| {
        let folder = env.folder.join(openstentor_device::recfiles::free_name(&env.folder, "Take", None));
        let spec = Spec {
            name: tr!("Pad recording"),
            folder,
            channels,
            rate,
            tracks: vec![TrackPlan { track, name: "Take".into() }],
        };
        Recorder::start(spec, source)
    });
    let page = ui.global::<PadsPage>();
    match started {
        Ok(recorder) => {
            with(ui, |s| s.run = Some(recorder));
            problem(ui, "");
            page.set_record_time("00:00".into());
            page.set_record_bars(SharedString::new());
            page.set_record_silent(false);
            page.set_record_left(remaining_text(MAX_SECONDS).into());
            show_step(ui, RECORDING);
        }
        Err(e) => {
            start_listener(ui);
            problem(ui, &tr!("The recording could not start: {error}", error = e));
        }
    }
}

/// Stops the recording the user asked to stop.
pub fn stop(ui: &AppWindow) {
    if with(ui, |s| s.step) == RECORDING {
        finish(ui, Some(Ended::Stopped));
    }
}

fn finish(ui: &AppWindow, why: Option<Ended>) {
    let Some(mut recorder) = with(ui, |s| s.run.take()) else { return };
    let status = recorder.stop();
    let columns = recorder.wave();
    let folder = recorder.folder().to_path_buf();
    drop(recorder);
    let file = status.files.first().cloned();
    let duration = file.as_ref().and_then(|f| audio::info(f).ok()).map_or(0.0, |i| i.duration());
    let take = Take { files: status.files.clone(), file: file.unwrap_or_default(), folder, columns };
    let page = ui.global::<PadsPage>();
    page.set_record_level(0.0);
    page.set_record_silent(false);
    if duration < MIN_SECONDS {
        forget(&take);
        show_step(ui, CHOOSING);
        start_listener(ui);
        problem(ui, &tr!("Nothing was recorded. Check that the source is playing, then try again."));
        return;
    }
    match why {
        Some(Ended::SourceLost) => {
            say(ui, ToastKind::Warning, &tr!("The sound stopped arriving. What was recorded is kept."))
        }
        Some(Ended::DiskFull) => say(
            ui,
            ToastKind::Warning,
            &tr!("The disk was nearly full, so the recording stopped. What was recorded is kept."),
        ),
        Some(Ended::WriteFailed(e)) => say(
            ui,
            ToastKind::Error,
            &tr!("The recording could not be written to the end: {error}", error = e),
        ),
        Some(Ended::Stopped) | None => {}
    }
    let peak = take.columns.iter().map(|c| c.0.abs().max(c.1.abs())).fold(0.0_f32, f32::max).max(0.1);
    page.set_record_bars(wave::bars_path(&take.columns, BARS, peak).into());
    page.set_record_duration(duration as f32);
    page.set_record_name(default_name().into());
    let (from, to) = wave::silence_bounds(&take.columns).unwrap_or((0.0, 1.0));
    page.set_record_cut_start(from as f32);
    page.set_record_cut_stop(to as f32);
    with(ui, |s| s.take = Some(take));
    show_step(ui, REVIEWING);
}

/// The cut points that leave out the silence at both ends of the take; the whole take when there is
/// none to leave out.
pub fn trim_silence(ui: &AppWindow) {
    let bounds = with(ui, |s| s.take.as_ref().and_then(|t| wave::silence_bounds(&t.columns)));
    let page = ui.global::<PadsPage>();
    let (from, to) = bounds.unwrap_or((0.0, 1.0));
    page.set_record_cut_start(from as f32);
    page.set_record_cut_stop(to as f32);
}

/// Removes the files of a take, one by one, and its folder once it is empty.
fn forget(take: &Take) {
    for file in &take.files {
        let _ = fs::remove_file(file);
    }
    let _ = fs::remove_file(take.folder.join(NOTE_FILE));
    let _ = fs::remove_file(take.folder.join(OPEN_FILE));
    let _ = fs::remove_dir(&take.folder);
}

fn forget_take(ui: &AppWindow) {
    stop_preview(ui);
    if let Some(take) = with(ui, |s| s.take.take()) {
        forget(&take);
    }
}

fn stop_preview(ui: &AppWindow) {
    let playing = with(ui, |s| s.playing.clone());
    playing.generation.fetch_add(1, Ordering::SeqCst);
    if let Some(mut child) = lock(&playing.child).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    ui.global::<PadsPage>().set_record_playing(false);
}

/// Plays the part of the take between the markers, or stops it when it plays.
pub fn listen(ui: &AppWindow, start: f32, stop: f32) {
    let page = ui.global::<PadsPage>();
    if page.get_record_playing() {
        return stop_preview(ui);
    }
    let setup = with(ui, |s| {
        let take = s.take.as_ref()?;
        Some((take.file.clone(), s.env.as_ref()?.folder.join("preview"), s.playing.clone()))
    });
    let Some((file, dir, playing)) = setup else { return };
    let Some(program) = library::player() else {
        return problem(ui, &i18n::t(crate::platform::PLAYER_MISSING));
    };
    problem(ui, "");
    playing.generation.fetch_add(1, Ordering::SeqCst);
    let generation = playing.generation.load(Ordering::SeqCst);
    page.set_record_playing(true);
    let weak = ui.as_weak();
    thread::spawn(move || {
        let fail = |text: String| {
            let _ = weak.upgrade_in_event_loop(move |ui| {
                ui.global::<PadsPage>().set_record_playing(false);
                problem(&ui, &text);
            });
        };
        let (from, to) = (f64::from(start.min(stop)), f64::from(stop.max(start)));
        let settings = PreviewSettings { points: [from, from, to, to], ..PreviewSettings::default() };
        let prepared = match library::prepare_preview(&file, &settings, &dir) {
            Ok(f) => f,
            Err(e) => return fail(e.to_string()),
        };
        if playing.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        match library::play(&program, &prepared) {
            Ok(child) => *lock(&playing.child) = Some(child),
            Err(e) => fail(tr!("Cannot start {program}: {error}", program = program.display(), error = e)),
        }
    });
}

/// Records again: the take is thrown away and the sources are listed anew.
pub fn again(ui: &AppWindow) {
    if with(ui, |s| s.step) != REVIEWING {
        return;
    }
    forget_take(ui);
    let page = ui.global::<PadsPage>();
    page.set_record_bars(SharedString::new());
    page.set_record_time("00:00".into());
    problem(ui, "");
    show_step(ui, CHOOSING);
    refresh(ui);
    start_listener(ui);
}

/// Looks at the sources again, after the user plugged something in or changed the multitrack mode.
pub fn look_again(ui: &AppWindow) {
    if with(ui, |s| s.step) != CHOOSING {
        return;
    }
    problem(ui, "");
    refresh(ui);
    start_listener(ui);
    if let Some(env) = with(ui, |s| s.env.clone())
        && let Err(why) = room_check(&env)
    {
        problem(ui, &why);
    }
}

/// Chooses what to record.
pub fn choose(ui: &AppWindow, index: i32) {
    let Ok(i) = usize::try_from(index) else { return };
    let usable = with(ui, |s| {
        let ok = s.step == CHOOSING && s.choices.get(i).is_some_and(|c| c.origin.is_some());
        if ok {
            s.chosen = i;
        }
        ok.then(|| s.choices.get(i).and_then(|c| c.origin)).flatten()
    });
    if let Some(Origin::Computer(id)) = usable {
        capture::remember_computer_source(id);
    }
    if usable.is_some() {
        ui.global::<PadsPage>().set_record_chosen(index);
        start_listener(ui);
    }
}

/// Closes the panel and throws the take away. Never while a recording runs.
pub fn close(ui: &AppWindow) {
    if with(ui, |s| s.step) == RECORDING {
        return;
    }
    stop_listener(ui);
    forget_take(ui);
    with(ui, |s| s.timer.stop());
    show_step(ui, CLOSED);
    ui.global::<PadsPage>().set_record_open(false);
}

/// Whether a pad can be given the sound: it is empty, has no type yet or plays a sound.
fn can_take_sound(ui: &AppWindow, pad: i32) -> bool {
    match session::tree(ui).and_then(|t| pads::find_pad(&t, pad)) {
        None => true,
        Some(p) => matches!(p.kind, PadType::Empty | PadType::Sound),
    }
}

/// Cuts the take between the markers and sends it to `pad`: the only step that reaches the console.
pub fn send(ui: &AppWindow, pad: i32, start: f32, stop: f32, name: &str) {
    if with(ui, |s| s.step) != REVIEWING {
        return;
    }
    if session::is_busy(ui) {
        return say(
            ui,
            ToastKind::Warning,
            &tr!("Another transfer is running. Wait for it to end, then try again."),
        );
    }
    if !session::grid(ui).contains(pad) || !can_take_sound(ui, pad) {
        return say(ui, ToastKind::Warning, &tr!("Choose an empty pad or a sound pad."));
    }
    let Some(sender) = with(ui, |s| s.sender.clone()) else { return };
    let setup = with(ui, |s| Some((s.take.as_ref()?.file.clone(), s.env.as_ref()?.folder.join(SENT_DIR))));
    let Some((file, dir)) = setup else { return };
    stop_preview(ui);
    let target = match keep_cut(&file, &dir, pad, name, f64::from(start), f64::from(stop)) {
        Ok(target) => target,
        Err(e) => return problem(ui, &tr!("The sound could not be cut: {error}", error = e)),
    };
    close(ui);
    if !session::begin_send(ui, &sender, vec![(pad, target.clone())], false) {
        session::add_waiting(ui, vec![target]);
    }
}

/// Cuts the take into a file of its own, marked as on no pad yet. The take can go once it is written.
fn keep_cut(take: &Path, dir: &Path, pad: i32, name: &str, start: f64, stop: f64) -> io::Result<PathBuf> {
    let target = kept::place(dir, SystemTime::now(), pad, 0, &format!("{}.wav", sent_name(name)));
    let folder = target.parent().unwrap_or(dir);
    let written = write_cut(take, folder, &target, start, stop)
        .and_then(|()| File::create(target.with_file_name(UNSENT)).map(drop));
    if let Err(e) = written {
        let _ = fs::remove_file(&target);
        let _ = fs::remove_dir(folder);
        return Err(e);
    }
    Ok(target)
}

/// Whether `file` is a recording made here that is on no pad yet: nothing else holds its sound.
pub fn is_unsent(file: &Path) -> bool {
    file.with_file_name(UNSENT).is_file()
}

/// The recording `file` is on its pad. It stays as the local copy of that sound, until the next ones
/// need its room. False when it is another file, or was on a pad already.
pub fn reached(file: &Path) -> bool {
    if !is_unsent(file) {
        return false;
    }
    let _ = fs::remove_file(file.with_file_name(UNSENT));
    if let Some(dir) = file.parent().and_then(Path::parent) {
        let now = SystemTime::now();
        kept::tidy(dir, now, now);
    }
    true
}

/// Deletes a recording that is on no pad, and its folder once it is empty.
pub fn throw_away(file: &Path) {
    if !is_unsent(file) {
        return;
    }
    let _ = fs::remove_file(file);
    let _ = fs::remove_file(file.with_file_name(UNSENT));
    if let Some(folder) = file.parent() {
        let _ = fs::remove_dir(folder);
    }
}

/// The recordings of `dir` that are on no pad yet, the oldest first.
fn unsent(dir: &Path) -> Vec<PathBuf> {
    let Ok(folders) = fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = folders
        .filter_map(Result::ok)
        .filter_map(|folder| fs::read_dir(folder.path()).ok())
        .filter_map(|inside| {
            let mut files = inside.filter_map(Result::ok).map(|entry| entry.path());
            files.find(|file| file.extension().is_some_and(|e| e == "wav") && is_unsent(file))
        })
        .collect();
    files.sort();
    files
}

/// Puts the recordings that a former run left on no pad among the waiting sounds.
pub fn recover(ui: &AppWindow) {
    let Some(env) = with(ui, |s| s.env.clone()) else { return };
    let left = unsent(&env.folder.join(SENT_DIR));
    if !left.is_empty() {
        session::add_waiting(ui, left);
    }
}

fn write_cut(source: &Path, dir: &Path, target: &Path, start: f64, stop: f64) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut out = BufWriter::new(File::create(target)?);
    audio::write_cut(source, start.min(stop), stop.max(start), &mut out)?;
    out.flush()?;
    out.into_inner().map_err(|e| e.into_error())?.sync_all()
}

/// Connects the panel. `files` says where the sound comes from; nothing is opened before the user
/// presses the key to record.
pub fn wire(ui: &AppWindow, send_command: Sender, files: &files::Env, demo: bool) {
    static RECOVERED: AtomicBool = AtomicBool::new(false);
    let env = if demo { Env::demo(files) } else { Env::system(files) };
    wire_with(ui, send_command, env);
    if !demo && !RECOVERED.swap(true, Ordering::SeqCst) {
        recover(ui);
    }
}

/// [`wire`] with an environment of its own, for tests.
pub fn wire_with(ui: &AppWindow, send_command: Sender, env: Env) {
    let page = ui.global::<PadsPage>();
    page.set_record_supported(env.records);
    page.set_record_blocked(
        if env.records {
            SharedString::new()
        } else {
            tr!("Recording is not available on this system. Record in another program and add the file with Add sounds.").into()
        },
    );
    page.set_record_max_text(
        trn!("A sound can last up to {n} minute.", "A sound can last up to {n} minutes.", MAX_SECONDS / 60)
            .into(),
    );
    with(ui, |s| {
        s.env = Some(env);
        s.sender = Some(send_command);
    });
    let weak = ui.as_weak();
    page.on_open_record(move || {
        if let Some(ui) = weak.upgrade() {
            open(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_close(move || {
        if let Some(ui) = weak.upgrade() {
            close(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_choose(move |i| {
        if let Some(ui) = weak.upgrade() {
            choose(&ui, i);
        }
    });
    let weak = ui.as_weak();
    page.on_record_begin(move || {
        if let Some(ui) = weak.upgrade() {
            begin(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_stop(move || {
        if let Some(ui) = weak.upgrade() {
            stop(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_listen(move |start, stop| {
        if let Some(ui) = weak.upgrade() {
            listen(&ui, start, stop);
        }
    });
    let weak = ui.as_weak();
    page.on_record_trim_silence(move || {
        if let Some(ui) = weak.upgrade() {
            trim_silence(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_again(move || {
        if let Some(ui) = weak.upgrade() {
            again(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_look_again(move || {
        if let Some(ui) = weak.upgrade() {
            look_again(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_record_send(move |pad, start, stop, name| {
        if let Some(ui) = weak.upgrade() {
            send(&ui, pad, start, stop, &name);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meters::CaptureKind;

    fn capture(channels: usize) -> Capture {
        Capture {
            sysfs: None,
            node_name: "alsa_input.usb-RODE".into(),
            description: "RØDECaster".into(),
            kind: CaptureKind::Multitrack,
            product_id: Some(0x0094),
            channels,
            positions: Vec::new(),
            rate: 48_000,
            native_format: None,
        }
    }

    fn names() -> HashMap<Source, Named> {
        HashMap::from([
            (Source::Fader(1), Named { name: "Bruno".into(), colour: Some(Color::from_rgb_u8(1, 2, 3)) }),
            (Source::Fader(2), Named { name: " ".into(), colour: None }),
        ])
    }

    #[test]
    fn the_chosen_source_is_kept_by_its_origin_not_by_its_name() {
        let line = |name: &str, origin: Option<Origin>| Choice {
            name: name.into(),
            detail: String::new(),
            colour: None,
            origin,
            why: String::new(),
        };
        let first = Origin::Console(Track::stereo(Source::Fader(1), 2));
        let second = Origin::Console(Track::stereo(Source::Fader(2), 4));
        let list = [
            line("Everything you hear", Some(Origin::Console(Track::stereo(Source::MainMix, 0)))),
            line("Mic", Some(first)),
            line("Mic", Some(second)),
        ];
        assert_eq!(kept_choice(&list, Some(second)), 2);
        assert_eq!(kept_choice(&list, Some(first)), 1);
        assert_eq!(kept_choice(&list, Some(Origin::Computer(capture::source_id("computer:")))), 0);
        assert_eq!(kept_choice(&list, None), 0);
        assert_eq!(kept_choice(&[line("Gone", None)], None), 0);
    }

    #[test]
    fn the_multitrack_lists_the_main_mix_each_channel_and_the_computer() {
        let list = choices(Some(&capture(20)), &names(), true, &ComputerOffer::Ready(vec![demo_source()]));
        assert_eq!(list.len(), 1 + 9 + 1);
        assert_eq!(list[0].name, "Everything you hear");
        assert!(list.iter().all(|c| c.origin.is_some()), "{list:?}");
        let bruno = &list[1];
        assert_eq!((bruno.name.as_str(), bruno.detail.as_str()), ("Bruno", "Fader 1"));
        assert!(bruno.colour.is_some());
        assert_eq!((list[2].name.as_str(), list[2].detail.as_str()), ("Fader 2", ""));
        assert_eq!(
            list.last().and_then(|c| c.origin),
            Some(Origin::Computer(capture::source_id("computer:")))
        );
    }

    #[test]
    fn every_take_is_stereo_even_from_a_mono_input() {
        let list = choices(Some(&capture(16)), &HashMap::new(), true, &ComputerOffer::Absent);
        let Some(Origin::Console(track)) = list.iter().filter_map(|c| c.origin).nth(1) else {
            panic!("no channel");
        };
        assert_eq!((track.source, track.right), (Source::Combo(1), Some(track.left)));
        assert!(list.iter().all(|c| c.origin != Some(Origin::Computer(capture::source_id("computer:")))));
    }

    #[test]
    fn a_console_that_sends_only_its_main_mix_says_what_to_turn_on() {
        let list =
            choices(Some(&capture(2)), &HashMap::new(), true, &ComputerOffer::Ready(vec![demo_source()]));
        assert!(list[0].origin.is_some());
        let channels = &list[1];
        assert!(channels.origin.is_none() && channels.why.contains("multitrack"), "{channels:?}");
    }

    #[test]
    fn without_the_console_only_the_computer_can_be_recorded_and_each_line_says_why() {
        let list = choices(None, &HashMap::new(), true, &ComputerOffer::Ready(vec![demo_source()]));
        assert!(list[0].origin.is_none() && list[0].why.contains("USB 1"), "{:?}", list[0]);
        assert!(list[1].origin.is_none() && !list[1].why.is_empty());
        assert_eq!(list[2].origin, Some(Origin::Computer(capture::source_id("computer:"))));
        let elsewhere = choices(None, &HashMap::new(), false, &ComputerOffer::Absent);
        assert!(elsewhere.iter().all(|c| c.origin.is_none() && !c.why.is_empty()), "{elsewhere:?}");
    }

    #[test]
    fn each_source_of_the_computer_is_a_line_and_a_missing_one_says_what_to_install() {
        let sources = capture::macos_computer_sources(&["BlackHole 2ch".to_string()], Some("Speakers"), true);
        let list = choices(None, &HashMap::new(), true, &ComputerOffer::Ready(sources));
        assert_eq!(list.len(), 2 + 2);
        assert_eq!(list[2].detail, "Everything this Mac plays");
        assert_eq!(list[3].detail, "What plays through BlackHole 2ch");
        assert_eq!(list[3].origin, Some(Origin::Computer(capture::source_id("computer:BlackHole 2ch"))));
        let missing = ComputerOffer::Missing("Install BlackHole".into());
        let list = choices(Some(&capture(2)), &HashMap::new(), true, &missing);
        let line = list.last().expect("a line");
        assert_eq!(
            (line.name.as_str(), line.origin, line.why.as_str()),
            ("Sound of this computer", None, "Install BlackHole")
        );
        assert_eq!(kept_choice(&list, Some(Origin::Computer(1))), 0);
    }

    #[test]
    fn the_peak_is_read_on_the_channels_of_the_track_only() {
        let samples = [0.1, -0.5, 0.9, 0.2, -0.3, 0.7];
        assert_eq!(peak_of(&samples, 3, Track::stereo(Source::MainMix, 0)), 0.5);
        assert_eq!(peak_of(&samples, 3, Track::mono(Source::Combo(1), 2)), 0.9);
        assert_eq!(peak_of(&samples, 0, Track::mono(Source::Combo(1), 2)), 0.0);
        assert_eq!(peak_of(&[f32::NAN, 0.25], 2, Track::stereo(Source::MainMix, 0)), 0.25);
    }

    #[test]
    fn the_waveform_grows_bar_by_bar_then_shrinks_to_fit() {
        let column = (-0.5_f32, 0.5_f32);
        let few = live_path(&[column; 3], BARS);
        assert_eq!(few.matches('M').count(), 3);
        assert!(few.starts_with("M0.5 4.0 L0.5 196.0 "), "{few}");
        let many = live_path(&vec![column; BARS * 2 + 1], BARS);
        assert_eq!(many.matches('M').count(), (BARS * 2 + 1).div_ceil(3));
        assert!(many.matches('M').count() <= BARS);
        assert_eq!(live_path(&[], BARS), "");
        assert_eq!(live_path(&[column], 0), "");
    }

    #[test]
    fn a_name_becomes_a_file_the_console_accepts() {
        assert_eq!(sent_name("  Intro: take 2/3 "), "Intro take 2 3");
        assert_eq!(sent_name(""), "Recording");
        assert_eq!(sent_name(&"x".repeat(100)).chars().count(), NAME_LENGTH);
    }

    #[test]
    fn the_room_that_a_ten_minute_take_needs_is_known() {
        assert_eq!(MAX_SECONDS, 600);
        assert_eq!(room_needed(), RESERVE + 2 * 600 * 288_000);
    }

    #[test]
    fn a_take_is_removed_file_by_file() {
        let base = tempfile::tempdir().expect("temp dir");
        let folder = base.path().join("take");
        fs::create_dir(&folder).expect("folder");
        let file = folder.join("Take.wav");
        fs::write(&file, b"x").expect("file");
        fs::write(folder.join(NOTE_FILE), b"{}").expect("note");
        forget(&Take {
            folder: folder.clone(),
            files: vec![file],
            file: PathBuf::new(),
            columns: Vec::new(),
        });
        assert!(!folder.exists());
    }

    /// One second of sound.
    fn raw_take(path: &Path) {
        let mut writer = openstentor_device::wavwriter::WavWriter::create(path, 2, 48_000).expect("writer");
        let mut bytes = Vec::new();
        for _ in 0..48_000 * 2 {
            openstentor_device::wavwriter::push_pcm24(0.25, &mut bytes);
        }
        writer.write(&bytes).expect("write");
        writer.finish().expect("finish");
    }

    #[test]
    fn a_recording_is_found_again_until_its_pad_has_it() {
        let base = tempfile::tempdir().expect("temp dir");
        let raw = base.path().join("raw.wav");
        raw_take(&raw);
        let dir = base.path().join(SENT_DIR);
        let one = keep_cut(&raw, &dir, 2, "Intro", 0.0, 1.0).expect("cut");
        let two = keep_cut(&raw, &dir, 3, "Intro", 0.5, 1.0).expect("cut");
        assert_ne!(one, two, "the same name takes nothing from the first");
        assert_eq!(one.file_name(), two.file_name());
        assert_eq!(unsent(&dir), [one.clone(), two.clone()]);
        let now = SystemTime::now() + Duration::from_secs(365 * 24 * 60 * 60);
        kept::tidy(&dir, now, now);
        assert!(one.is_file() && two.is_file(), "time takes nothing that is on no pad");

        assert!(reached(&one) && !reached(&one));
        assert!(one.is_file(), "it is the local copy of the sound of its pad");
        assert_eq!(unsent(&dir), std::slice::from_ref(&two));
        kept::tidy(&dir, now, now);
        assert!(!one.exists() && two.is_file());

        throw_away(&two);
        assert!(!two.exists() && unsent(&dir).is_empty());
        assert!(two.parent().is_some_and(|folder| !folder.exists()));
    }

    #[test]
    fn a_file_of_the_user_is_never_thrown_away() {
        let base = tempfile::tempdir().expect("temp dir");
        let file = base.path().join("song.wav");
        raw_take(&file);
        assert!(!is_unsent(&file));
        throw_away(&file);
        assert!(!reached(&file) && file.is_file());
    }

    #[test]
    fn a_cut_that_fails_leaves_nothing_behind() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = base.path().join(SENT_DIR);
        assert!(keep_cut(&base.path().join("missing.wav"), &dir, 2, "Intro", 0.0, 1.0).is_err());
        assert!(unsent(&dir).is_empty());
        assert_eq!(fs::read_dir(&dir).map_or(0, Iterator::count), 0);
    }

    #[test]
    fn a_cut_is_a_console_file_of_the_part_between_the_markers() {
        let base = tempfile::tempdir().expect("temp dir");
        let raw = base.path().join("raw.wav");
        raw_take(&raw);
        let target = base.path().join("send").join("Intro.wav");
        write_cut(&raw, &base.path().join("send"), &target, 0.25, 0.75).expect("cut");
        let info = audio::info(&target).expect("info");
        assert_eq!((info.channels, info.sample_rate, info.bits_per_sample), (2, 48_000, 24));
        assert_eq!(info.frames(), 24_000);
    }
}
