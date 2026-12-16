//! Trim and fade editor of a sound pad: waveform, marker positions in seconds, local preview and
//! playback speed. The console has no speed setting: a new speed is rendered on this computer
//! with ffmpeg and the sound is sent to the pad again.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use opencaster_device::audio::{self, OVERVIEW_COLUMNS, Waveform};
use opencaster_device::audio_cache;
use opencaster_device::pads::{self, Envelope};
use opencaster_device::transfer::{self, Speed};
use opencaster_protocol::Change;
use slint::{ComponentHandle, SharedString};

use crate::pages::pads::Sender;
use crate::worker::Command as WorkerCommand;
use crate::{AppWindow, PadsPage};

pub const START: i32 = 0;
pub const FADE_IN: i32 = 1;
pub const FADE_OUT: i32 = 2;
pub const STOP: i32 = 3;

/// `wave-state` of the page.
pub const WAVE_UNKNOWN: i32 = 0;
pub const WAVE_LOADING: i32 = 1;
pub const WAVE_READY: i32 = 2;
pub const WAVE_FAILED: i32 = 3;

/// File the preview is written to, in the cache folder, overwritten each time.
pub const PREVIEW_FILE: &str = "preview.wav";
/// Extract a preview at another speed is cut to before it is rendered, overwritten each time.
pub const PREVIEW_SOURCE_FILE: &str = "preview-source.wav";

fn points(e: Envelope) -> [f64; 4] {
    [e.start, e.fade_in, e.fade_out, e.stop]
}

fn from_points(p: [f64; 4]) -> Envelope {
    Envelope { start: p[0], fade_in: p[1], fade_out: p[2], stop: p[3] }
}

/// Clamps every point to 0..=1 and puts them in order, `start ≤ fade in ≤ fade out ≤ stop`.
/// A non-finite point takes the value of the one before it.
pub fn ordered(e: Envelope) -> Envelope {
    let mut p = points(e);
    let mut floor = 0.0;
    for v in &mut p {
        *v = if v.is_finite() { v.clamp(floor, 1.0) } else { floor };
        floor = *v;
    }
    from_points(p)
}

/// Moves one point to `value` and pushes the others out of its way, so that the order holds.
pub fn push(e: Envelope, point: i32, value: f64) -> Option<Envelope> {
    let index = usize::try_from(point).ok().filter(|i| *i < 4)?;
    if !value.is_finite() {
        return None;
    }
    let v = value.clamp(0.0, 1.0);
    let mut p = points(ordered(e));
    p[index] = v;
    for (i, other) in p.iter_mut().enumerate() {
        if i < index {
            *other = other.min(v);
        } else if i > index {
            *other = other.max(v);
        }
    }
    Some(from_points(p))
}

/// `new`, with the points that differ from `old` by less than the precision of the user
/// interface kept as they are, so that untouched points are not written again.
pub fn keep_unchanged(old: Envelope, new: Envelope) -> Envelope {
    let (o, n) = (points(old), points(new));
    from_points(std::array::from_fn(|i| if (o[i] - n[i]).abs() < 1e-6 { o[i] } else { n[i] }))
}

pub fn seconds(fraction: f64, duration: f64) -> f64 {
    fraction.clamp(0.0, 1.0) * duration.max(0.0)
}

/// Fraction of a file of `duration` seconds; `None` without a duration.
pub fn fraction(seconds: f64, duration: f64) -> Option<f64> {
    (duration > 0.0 && seconds.is_finite()).then(|| (seconds / duration).clamp(0.0, 1.0))
}

/// `m:ss.cc`.
pub fn format_time(seconds: f64) -> String {
    let centis = if seconds.is_finite() { (seconds.max(0.0) * 100.0).round() as u64 } else { 0 };
    format!("{}:{:02}.{:02}", centis / 6000, centis / 100 % 60, centis % 100)
}

fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() || text.starts_with(['-', '+']) {
        return None;
    }
    text.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)
}

/// Seconds from `m:ss.cc`, `h:mm:ss.cc`, `ss.cc` or `12,5 s`.
pub fn parse_time(text: &str) -> Option<f64> {
    let text = text.trim().trim_end_matches('s').replace(',', ".");
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    parts.iter().try_fold(0.0, |total, part| Some(total * 60.0 + number(part)?))
}

/// Fraction typed in a position field: a time when the duration is known, a percentage otherwise.
pub fn parse_position(text: &str, duration: f64) -> Option<f64> {
    if duration > 0.0 {
        return fraction(parse_time(text)?, duration);
    }
    let text = text.trim().trim_end_matches('%').replace(',', ".");
    number(&text).map(|p| (p / 100.0).clamp(0.0, 1.0))
}

/// What a position field shows: a time when the duration is known, a percentage otherwise.
pub fn position_text(fraction: f64, duration: f64) -> String {
    if duration > 0.0 {
        format_time(seconds(fraction, duration))
    } else {
        format!("{:.1} %", fraction.clamp(0.0, 1.0) * 100.0)
    }
}

/// `1.25×`.
pub fn speed_text(factor: f64) -> String {
    format!("{:.2}×", if factor.is_finite() { factor } else { 1.0 })
}

/// SVG path of the waveform: the highest samples left to right, then the lowest back, through
/// the middle of each column, in a box of one unit per column and 200 units high (100 is silence).
pub fn path_commands(w: &Waveform) -> String {
    let mut out = String::with_capacity(w.columns.len() * 24);
    let y = |v: f32| 100.0 - f64::from(v.clamp(-1.0, 1.0)) * 100.0;
    for (i, (_, hi)) in w.columns.iter().enumerate() {
        let _ = write!(out, "{}{}.5 {:.1} ", if i == 0 { "M" } else { "L" }, i, y(hi.max(0.01)));
    }
    for (i, (lo, _)) in w.columns.iter().enumerate().rev() {
        let _ = write!(out, "L{}.5 {:.1} ", i, y(lo.min(-0.01)));
    }
    if !out.is_empty() {
        out.push('Z');
    }
    out
}

/// The command that plays `file` on this computer.
pub fn preview_command(program: &Path, file: &Path) -> Command {
    let mut command = Command::new(program);
    command.arg(file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command
}

/// One preview at a time, stopped when the player is dropped. A preview at another speed is
/// rendered first; stopping it meanwhile drops the rendering.
#[derive(Default)]
struct Player {
    child: Option<(i32, Child)>,
    rendering: Option<(i32, u64)>,
    generation: u64,
}

impl Player {
    fn stop(&mut self) -> Option<i32> {
        self.generation += 1;
        let rendering = self.rendering.take().map(|(index, _)| index);
        let Some((index, mut child)) = self.child.take() else { return rendering };
        let _ = child.kill();
        let _ = child.wait();
        Some(index)
    }

    /// Pad index of the preview that is still being prepared or playing.
    fn playing(&mut self) -> Option<i32> {
        if let Some((index, _)) = self.rendering {
            return Some(index);
        }
        let (index, child) = self.child.as_mut()?;
        let index = *index;
        match child.try_wait() {
            Ok(None) => Some(index),
            _ => {
                self.child = None;
                None
            }
        }
    }

    fn begin(&mut self, index: i32) -> u64 {
        self.generation += 1;
        self.rendering = Some((index, self.generation));
        self.generation
    }

    /// Starts `command` unless the preview `token` was stopped meanwhile.
    fn start(&mut self, index: i32, token: u64, command: &mut Command) -> std::io::Result<()> {
        if self.rendering != Some((index, token)) {
            return Ok(());
        }
        self.rendering = None;
        self.child = Some((index, command.spawn()?));
        Ok(())
    }

    /// Forgets the preview `token` after a failure; false when it was stopped meanwhile.
    fn abandon(&mut self, index: i32, token: u64) -> bool {
        let current = self.rendering == Some((index, token));
        if current {
            self.rendering = None;
        }
        current
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

type SharedPlayer = Arc<Mutex<Player>>;

fn lock(player: &SharedPlayer) -> MutexGuard<'_, Player> {
    player.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Writes the part of `audio` between the envelope points, with its fades, played at `speed`,
/// to [`PREVIEW_FILE`] in `dir`.
pub fn prepare_preview(audio: &Path, e: Envelope, speed: Speed, dir: &Path) -> Result<PathBuf, String> {
    let failed = |e: &dyn std::fmt::Display| format!("Cannot prepare the preview: {e}");
    std::fs::create_dir_all(dir).map_err(|e| failed(&e))?;
    let file = dir.join(PREVIEW_FILE);
    let cut = if speed.is_normal() { file.clone() } else { dir.join(PREVIEW_SOURCE_FILE) };
    match audio::write_section(audio, points(ordered(e)), &cut) {
        Ok(0) => return Err("Start and stop are at the same place: nothing to play.".into()),
        Ok(_) => {}
        Err(e) => return Err(failed(&e)),
    }
    if !speed.is_normal() {
        transfer::render(&cut, &file, Some(speed)).map_err(|e| failed(&e))?;
    }
    Ok(file)
}

/// Where the waveforms are read and how.
#[derive(Clone, Debug)]
pub struct Options {
    /// Folder of the local pad sounds and of `index.json`.
    pub dir: PathBuf,
    /// Program that plays the preview (`pw-play`); `None` when missing.
    pub player: Option<PathBuf>,
    /// Reads waveforms on a separate thread; otherwise on the calling one.
    pub background: bool,
}

#[derive(Default)]
struct State {
    /// Pad, `padFilePath` and local audio of the waveform shown.
    loaded: Option<(i32, String, PathBuf)>,
}

type Shared = Rc<RefCell<State>>;

fn show_waveform(page: &PadsPage, result: Result<Waveform, String>) {
    match result {
        Ok(w) => {
            page.set_wave_path(path_commands(&w).into());
            page.set_wave_columns(w.columns.len().max(1) as f32);
            page.set_wave_duration(w.duration() as f32);
            page.set_wave_detail(SharedString::new());
            page.set_wave_state(WAVE_READY);
        }
        Err(e) => {
            page.set_wave_path(SharedString::new());
            page.set_wave_duration(0.0);
            page.set_wave_detail(e.into());
            page.set_wave_state(WAVE_FAILED);
        }
    }
}

fn read(audio: &Path) -> Result<Waveform, String> {
    audio::peaks(audio, OVERVIEW_COLUMNS).map_err(|e| e.to_string())
}

fn inspect(ui: &AppWindow, state: &Shared, options: &Options, index: i32, file_path: &str) {
    let page = ui.global::<PadsPage>();
    let same = page.get_wave_pad() == index && page.get_wave_file() == file_path;
    if same && matches!(page.get_wave_state(), WAVE_READY | WAVE_LOADING) {
        return;
    }
    page.set_wave_pad(index);
    page.set_wave_file(file_path.into());
    page.set_wave_path(SharedString::new());
    page.set_wave_duration(0.0);
    page.set_wave_detail(SharedString::new());
    page.set_wave_speed(1.0);
    page.set_wave_keep_pitch(true);
    let Some(audio) = audio_cache::find(&options.dir, index, file_path) else {
        state.borrow_mut().loaded = None;
        page.set_wave_state(WAVE_UNKNOWN);
        return;
    };
    let speed = audio_cache::lookup(&options.dir, index).map_or(Speed::NORMAL, |e| e.speed());
    page.set_wave_speed(speed.factor as f32);
    page.set_wave_keep_pitch(speed.keep_pitch);
    state.borrow_mut().loaded = Some((index, file_path.to_string(), audio.clone()));
    if !options.background {
        return show_waveform(&page, read(&audio));
    }
    page.set_wave_state(WAVE_LOADING);
    let weak = ui.as_weak();
    let file_path = file_path.to_string();
    std::thread::spawn(move || {
        let result = read(&audio);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else { return };
            let page = ui.global::<PadsPage>();
            if page.get_wave_pad() == index && page.get_wave_file() == file_path.as_str() {
                show_waveform(&page, result);
            }
        });
    });
}

fn preview(
    ui: &AppWindow,
    state: &Shared,
    player: &SharedPlayer,
    options: &Options,
    index: i32,
    e: Envelope,
    speed: Speed,
) {
    let page = ui.global::<PadsPage>();
    page.set_preview_error(SharedString::new());
    let stopped = lock(player).stop();
    page.set_preview_pad(-1);
    if stopped.is_some() {
        return;
    }
    let audio = match &state.borrow().loaded {
        Some((pad, _, audio)) if *pad == index => audio.clone(),
        _ => return page.set_preview_error("Load the waveform first.".into()),
    };
    let Some(program) = options.player.clone() else {
        return page.set_preview_error(
            "pw-play is not installed: the preview needs PipeWire (package pipewire-utils).".into(),
        );
    };
    let token = lock(player).begin(index);
    page.set_preview_pad(index);
    let (dir, shared) = (options.dir.clone(), player.clone());
    let job = move || -> Result<(), String> {
        let result = prepare_preview(&audio, e, speed, &dir).and_then(|file| {
            lock(&shared)
                .start(index, token, &mut preview_command(&program, &file))
                .map_err(|e| format!("Cannot start {}: {e}", program.display()))
        });
        match result {
            Err(_) if !lock(&shared).abandon(index, token) => Ok(()),
            other => other,
        }
    };
    if !options.background {
        if let Err(e) = job() {
            page.set_preview_pad(-1);
            page.set_preview_error(e.into());
        }
        return;
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        if let Err(e) = job() {
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = weak.upgrade() else { return };
                let page = ui.global::<PadsPage>();
                page.set_preview_pad(-1);
                page.set_preview_error(e.into());
            });
        }
    });
}

/// Connects the waveform, the console download and the preview of the trim editor.
pub fn wire(ui: &AppWindow, send: Sender, options: Options) {
    let page = ui.global::<PadsPage>();
    let state: Shared = Rc::default();
    let player: SharedPlayer = Arc::default();

    let weak = ui.as_weak();
    let (s, o) = (state.clone(), options.clone());
    page.on_inspect(move |index, file_path| {
        if let Some(ui) = weak.upgrade() {
            inspect(&ui, &s, &o, index, &file_path);
        }
    });
    let s = send.clone();
    page.on_fetch_waveform(move |index| {
        if usize::try_from(index).is_ok_and(|i| i < pads::PAD_COUNT) {
            s(WorkerCommand::FetchSound { pad_index: index });
        }
    });
    page.on_apply_speed(move |index, speed, keep_pitch| {
        if usize::try_from(index).is_ok_and(|i| i < pads::PAD_COUNT) {
            let speed = Speed::new(f64::from(speed), keep_pitch);
            send(WorkerCommand::ApplySpeed { pad_index: index, speed });
        }
    });
    page.on_speed_text(|speed| speed_text(Speed::new(f64::from(speed), true).factor).into());
    let weak = ui.as_weak();
    let (s, p, o) = (state, player.clone(), options.clone());
    page.on_preview(move |index, start, fade_in, fade_out, stop, speed, keep_pitch| {
        if let Some(ui) = weak.upgrade() {
            let e = Envelope {
                start: f64::from(start),
                fade_in: f64::from(fade_in),
                fade_out: f64::from(fade_out),
                stop: f64::from(stop),
            };
            preview(&ui, &s, &p, &o, index, e, Speed::new(f64::from(speed), keep_pitch));
        }
    });
    if options.background {
        let weak = ui.as_weak();
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(250), move || {
            let Some(ui) = weak.upgrade() else { return };
            let page = ui.global::<PadsPage>();
            if page.get_preview_pad() >= 0 && lock(&player).playing().is_none() {
                page.set_preview_pad(-1);
            }
        });
        std::mem::forget(timer);
    }
}

/// Writes for a whole envelope set by dragging markers.
pub fn envelope_change(pad: &pads::Pad, e: Envelope) -> Vec<Change> {
    pads::envelope_writes(pad, keep_unchanged(pad.envelope, ordered(e)))
}

/// Writes for one point typed in a position field; nothing when the text is not a position.
pub fn position_change(pad: &pads::Pad, point: i32, text: &str, duration: f64) -> Vec<Change> {
    parse_position(text, duration)
        .and_then(|v| push(pad.envelope, point, v))
        .map(|e| envelope_change(pad, e))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(s: f64, fi: f64, fo: f64, e: f64) -> Envelope {
        Envelope { start: s, fade_in: fi, fade_out: fo, stop: e }
    }

    #[test]
    fn markers_stay_ordered() {
        assert_eq!(ordered(env(0.5, 0.2, 2.0, 0.9)), env(0.5, 0.5, 1.0, 1.0));
        assert_eq!(ordered(env(f64::NAN, -1.0, 0.3, f64::INFINITY)), env(0.0, 0.0, 0.3, 0.3));
        let e = env(0.0, 0.0, 1.0, 1.0);
        assert_eq!(push(e, START, 0.4), Some(env(0.4, 0.4, 1.0, 1.0)));
        assert_eq!(push(e, STOP, 0.25), Some(env(0.0, 0.0, 0.25, 0.25)));
        assert_eq!(push(env(0.2, 0.3, 0.6, 0.8), FADE_IN, 0.7), Some(env(0.2, 0.7, 0.7, 0.8)));
        assert_eq!(push(env(0.2, 0.3, 0.6, 0.8), FADE_OUT, 0.1), Some(env(0.1, 0.1, 0.1, 0.8)));
        assert_eq!(push(e, STOP, 7.0), Some(e));
        assert_eq!(push(e, 4, 0.5), None);
        assert_eq!(push(e, START, f64::NAN), None);
    }

    #[test]
    fn untouched_points_are_kept() {
        let old = env(0.1, 0.123_456_789, 0.8, 1.0);
        let new = env(0.1, 0.123_456_789 + 1e-9, 0.5, 1.0);
        assert_eq!(keep_unchanged(old, new), env(0.1, 0.123_456_789, 0.5, 1.0));
    }

    #[test]
    fn times_and_fractions_convert() {
        assert_eq!(format_time(0.0), "0:00.00");
        assert_eq!(format_time(1.254), "0:01.25");
        assert_eq!(format_time(59.999), "1:00.00");
        assert_eq!(format_time(125.5), "2:05.50");
        assert_eq!(format_time(f64::NAN), "0:00.00");
        assert_eq!(parse_time("2:05.50"), Some(125.5));
        assert_eq!(parse_time(" 12,5 s"), Some(12.5));
        assert_eq!(parse_time("1:00:01"), Some(3601.0));
        assert_eq!(parse_time("-1"), None);
        assert_eq!(parse_time("a:01"), None);
        assert_eq!(parse_time(""), None);
        assert_eq!(seconds(0.25, 8.0), 2.0);
        assert_eq!(fraction(2.0, 8.0), Some(0.25));
        assert_eq!(fraction(20.0, 8.0), Some(1.0));
        assert_eq!(fraction(2.0, 0.0), None);
        assert_eq!(parse_position("0:02.00", 8.0), Some(0.25));
        assert_eq!(parse_position("25 %", 0.0), Some(0.25));
        assert_eq!(parse_position("250", 0.0), Some(1.0));
        assert_eq!(parse_position("x", 0.0), None);
        assert_eq!(position_text(0.25, 8.0), "0:02.00");
        assert_eq!(position_text(0.125, 0.0), "12.5 %");
    }

    #[test]
    fn the_waveform_path_closes_around_the_peaks() {
        let w =
            Waveform { sample_rate: 48_000, channels: 2, frames: 2, columns: vec![(-0.5, 0.5), (0.0, 0.0)] };
        assert_eq!(path_commands(&w), "M0.5 50.0 L1.5 99.0 L1.5 101.0 L0.5 150.0 Z");
        let empty = Waveform { columns: Vec::new(), ..w };
        assert_eq!(path_commands(&empty), "");
    }

    #[test]
    fn speeds_are_shown_with_two_decimals() {
        assert_eq!(speed_text(1.0), "1.00×");
        assert_eq!(speed_text(1.25), "1.25×");
        assert_eq!(speed_text(f64::NAN), "1.00×");
    }

    #[test]
    fn a_stopped_rendering_is_not_played() {
        let mut player = Player::default();
        let token = player.begin(3);
        assert_eq!(player.playing(), Some(3));
        assert_eq!(player.stop(), Some(3));
        assert!(player.start(3, token, &mut Command::new("/nonexistent/player")).is_ok());
        assert_eq!(player.playing(), None);
        assert!(!player.abandon(3, token));
        let token = player.begin(4);
        assert!(player.abandon(4, token));
        assert_eq!(player.playing(), None);
    }

    #[test]
    fn the_preview_plays_the_extract_with_pw_play() {
        let command = preview_command(Path::new("/usr/bin/pw-play"), Path::new("/cache/preview.wav"));
        assert_eq!(command.get_program(), "/usr/bin/pw-play");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["/cache/preview.wav"]);
    }
}
