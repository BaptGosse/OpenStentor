//! Recording the console's USB audio to files on this computer.
//!
//! The audio comes from `pw-record` on the capture node that the level meters already describe
//! ([`crate::meters::Capture`]), as raw 32-bit float samples. Each track is written as a 24-bit
//! WAV file that is valid at every moment (see [`openstentor_device::wavwriter`]), the disk is
//! watched so that a recording ends cleanly before the space runs out, and a folder left behind by
//! a crash is put back in order the next time the list is read.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_device::recfiles::{free_name, safe_name};
use openstentor_device::transfer::free_space;
use openstentor_device::wavwriter::{WavWriter, push_pcm24};

use crate::copies::{Note, NoteFile, OPEN_FILE, Origin, write_note};
use crate::local::now_ms;
use crate::meters::{Capture, CaptureKind, SampleFormat, Source, Track, decode, to_db};

/// Free space kept on the disk: the recording ends before it is used.
pub const RESERVE: u64 = 256 << 20;
/// A main mix quieter than this, for long enough, is reported as silence.
pub const SILENCE_DB: f32 = -60.0;
const BLOCK_WAIT: Duration = Duration::from_millis(100);
const DISK_CHECK: Duration = Duration::from_secs(2);

/// What is recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The stereo main mix.
    MainMix,
    /// The main mix and every channel the console sends, each in its own file.
    EveryChannel,
}

/// Name of a source when the console gives none.
pub fn source_label(source: Source) -> String {
    match source {
        Source::MainMix => "Main mix".into(),
        Source::Fader(n) => format!("Fader {n}"),
        Source::VirtualFader(n) => format!("Virtual fader {n}"),
        Source::Combo(n) => format!("Input {n}"),
        Source::Bluetooth => "Bluetooth".into(),
        Source::SmartPads => "Pads".into(),
        Source::System => "Computer sound".into(),
        Source::Chat => "Chat".into(),
        Source::Usb2 => "USB 2".into(),
        Source::ChatSend => "Chat send".into(),
        Source::Secondary => "USB 2 capture".into(),
        Source::Unknown(n) => format!("Channel {}", n + 1),
    }
}

/// A track to record and the file name it gets.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackPlan {
    pub track: Track,
    pub name: String,
}

/// The tracks `mode` records from `capture`. `names` are the console's names for sources (the
/// channel names); a source without one is called as [`source_label`] says. `EveryChannel` needs a
/// multitrack capture: with the console's multitrack off only the main mix is sent.
pub fn plan_tracks(capture: &Capture, mode: Mode, names: &HashMap<Source, String>) -> Vec<TrackPlan> {
    let all = capture.tracks();
    let chosen: Vec<Track> = match mode {
        Mode::MainMix => all.into_iter().filter(|t| t.source == Source::MainMix).collect(),
        Mode::EveryChannel => all,
    };
    let mut used: Vec<String> = Vec::new();
    chosen
        .into_iter()
        .map(|track| {
            let base = names
                .get(&track.source)
                .filter(|n| !n.trim().is_empty() && track.source != Source::MainMix)
                .map_or_else(
                    || source_label(track.source),
                    |n| format!("{} {}", source_label(track.source), n),
                );
            let mut name = safe_name(&base);
            let mut i = 2;
            while used.contains(&name) {
                name = format!("{} ({i})", safe_name(&base));
                i += 1;
            }
            used.push(name.clone());
            TrackPlan { track, name }
        })
        .collect()
}

/// Whether every channel can be recorded: the capture is the multitrack one with more than a mix.
pub fn can_record_every_channel(capture: &Capture) -> bool {
    capture.kind == CaptureKind::Multitrack && capture.tracks().len() > 1
}

/// The capture to record from among those found, the multitrack one first.
pub fn choose(captures: &[Capture]) -> Option<&Capture> {
    captures.iter().find(|c| c.kind == CaptureKind::Multitrack)
}

/// `pw-record` as a command that writes raw float samples of `capture` to its standard output.
pub fn record_command(capture: &Capture) -> Command {
    let mut command = Command::new("pw-record");
    command.args([
        "--raw",
        "--target",
        &capture.node_name,
        "--rate",
        &capture.rate.to_string(),
        "--channels",
        &capture.channels.to_string(),
        "--format",
        SampleFormat::F32.pipewire_name(),
        "--latency",
        "2048",
    ]);
    if capture.positions.len() == capture.channels {
        command.args(["--channel-map", &capture.positions.join(",")]);
    }
    command.args([
        "-P",
        "{ application.name = \"OpenStentor\" node.name = \"openstentor-recorder\" \
         media.name = \"Recording on this computer\" node.dont-fallback = true node.dont-move = true \
         node.dont-reconnect = true stream.dont-remix = true }",
        "-",
    ]);
    command
}

/// One step of an audio source.
pub enum Feed {
    Data(Vec<u8>),
    /// Nothing arrived yet.
    Idle,
    /// The source is gone.
    End,
}

/// Where the audio comes from.
pub trait AudioSource: Send {
    fn next(&mut self, wait: Duration) -> Feed;
}

/// `pw-record`, read on its own thread so that stopping never waits for audio.
pub struct PipeWire {
    child: Child,
    chunks: Receiver<Vec<u8>>,
}

impl PipeWire {
    pub fn start(capture: &Capture) -> io::Result<PipeWire> {
        let mut command = record_command(capture);
        let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("pw-record has no output"));
        };
        let (tx, chunks) = mpsc::channel();
        thread::spawn(move || {
            let mut buffer = vec![0u8; 1 << 16];
            while let Ok(n) = stdout.read(&mut buffer) {
                if n == 0 || tx.send(buffer[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Ok(PipeWire { child, chunks })
    }
}

impl AudioSource for PipeWire {
    fn next(&mut self, wait: Duration) -> Feed {
        match self.chunks.recv_timeout(wait) {
            Ok(data) => Feed::Data(data),
            Err(RecvTimeoutError::Timeout) => Feed::Idle,
            Err(RecvTimeoutError::Disconnected) => Feed::End,
        }
    }
}

impl Drop for PipeWire {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A made-up multitrack signal in real time, for the demo console.
pub struct Demo {
    channels: usize,
    rate: u32,
    frame: u64,
    last: Instant,
}

impl Demo {
    pub fn new(channels: usize, rate: u32) -> Demo {
        Demo { channels, rate, frame: 0, last: Instant::now() }
    }
}

impl AudioSource for Demo {
    fn next(&mut self, wait: Duration) -> Feed {
        thread::sleep(wait.min(Duration::from_millis(40)));
        let due = (self.last.elapsed().as_secs_f64() * f64::from(self.rate)) as u64;
        self.last += Duration::from_secs_f64(due as f64 / f64::from(self.rate));
        let mut bytes = Vec::with_capacity(due as usize * self.channels * 4);
        for _ in 0..due {
            let t = self.frame as f64 / f64::from(self.rate);
            for c in 0..self.channels {
                let pair = (c / 2) as f64;
                let swell = 0.25 + 0.2 * (t * (0.7 + pair * 0.13)).sin();
                let v = swell * (t * 220.0 * (1.0 + pair * 0.25) * std::f64::consts::TAU).sin();
                bytes.extend_from_slice(&(v as f32).to_le_bytes());
            }
            self.frame += 1;
        }
        if bytes.is_empty() { Feed::Idle } else { Feed::Data(bytes) }
    }
}

/// Why a recording ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The user stopped it.
    Stopped,
    /// The disk was about to be full.
    DiskFull,
    /// The audio stopped arriving, for instance because the console was unplugged.
    SourceLost,
    /// A file could not be written.
    WriteFailed(String),
}

/// What a recording is doing, for the interface.
#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    pub running: bool,
    pub elapsed: Duration,
    pub bytes: u64,
    pub bytes_per_second: u64,
    /// Peak of the main mix in the last block, in dBFS.
    pub level_db: f32,
    /// How long the main mix has been below [`SILENCE_DB`].
    pub silent_for: Duration,
    pub free: Option<u64>,
    pub ended: Option<Ended>,
    pub files: Vec<PathBuf>,
}

impl Status {
    /// Recording time left on the disk before the reserve, at the current rate.
    pub fn time_left(&self) -> Option<Duration> {
        let usable = self.free?.saturating_sub(RESERVE);
        (self.bytes_per_second > 0).then(|| Duration::from_secs(usable / self.bytes_per_second))
    }
}

struct Writers {
    folder: PathBuf,
    plans: Vec<TrackPlan>,
    writers: Vec<WavWriter>,
    part: u32,
    rate: u32,
    files: Vec<PathBuf>,
}

impl Writers {
    fn create(folder: &Path, plans: &[TrackPlan], rate: u32, part: u32) -> io::Result<Writers> {
        let mut writers = Vec::new();
        let mut files = Vec::new();
        for plan in plans {
            let channels = if plan.track.right.is_some() { 2 } else { 1 };
            let name = if part == 1 { plan.name.clone() } else { format!("{} part {part}", plan.name) };
            let file = free_name(folder, &name, Some("wav"));
            let writer = WavWriter::create(&folder.join(&file), channels, rate)?;
            files.push(folder.join(file));
            writers.push(writer);
        }
        Ok(Writers { folder: folder.to_path_buf(), plans: plans.to_vec(), writers, part, rate, files })
    }

    fn write(&mut self, samples: &[f32], channels: usize) -> io::Result<()> {
        let frames = samples.len() / channels;
        let widest: u64 = self
            .plans
            .iter()
            .map(|p| (frames * 3 * if p.track.right.is_some() { 2 } else { 1 }) as u64)
            .max()
            .unwrap_or(0);
        if self.writers.iter().any(|w| !w.has_room(widest)) {
            self.roll()?;
        }
        for (plan, writer) in self.plans.iter().zip(&mut self.writers) {
            let mut out = Vec::with_capacity(frames * 6);
            for frame in samples.chunks_exact(channels) {
                push_pcm24(frame.get(plan.track.left).copied().unwrap_or(0.0), &mut out);
                if let Some(right) = plan.track.right {
                    push_pcm24(frame.get(right).copied().unwrap_or(0.0), &mut out);
                }
            }
            writer.write(&out)?;
        }
        Ok(())
    }

    fn roll(&mut self) -> io::Result<()> {
        let next = Writers::create(&self.folder, &self.plans, self.rate, self.part + 1)?;
        for writer in std::mem::replace(&mut self.writers, next.writers) {
            writer.finish()?;
        }
        self.files.extend(next.files);
        self.part += 1;
        Ok(())
    }

    fn finish(self) -> io::Result<()> {
        let mut result = Ok(());
        for writer in self.writers {
            if let Err(e) = writer.finish() {
                result = Err(e);
            }
        }
        result
    }

    fn sync(&mut self) {
        for writer in &mut self.writers {
            let _ = writer.sync();
        }
    }
}

/// What to record and where.
pub struct Spec {
    pub name: String,
    pub folder: PathBuf,
    pub channels: usize,
    pub rate: u32,
    pub tracks: Vec<TrackPlan>,
}

/// A recording on this computer, running on its own thread.
pub struct Recorder {
    shared: Arc<Mutex<Status>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    folder: PathBuf,
}

impl Recorder {
    /// Creates the folder (which must not exist), then records from `source` until stopped.
    pub fn start(spec: Spec, source: Box<dyn AudioSource>) -> io::Result<Recorder> {
        if spec.tracks.is_empty() || spec.channels == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "there is nothing to record"));
        }
        fs::create_dir_all(spec.folder.parent().unwrap_or(Path::new(".")))?;
        fs::create_dir(&spec.folder)?;
        fs::write(spec.folder.join(OPEN_FILE), b"")?;
        let writers = match Writers::create(&spec.folder, &spec.tracks, spec.rate, 1) {
            Ok(w) => w,
            Err(e) => {
                let _ = fs::remove_file(spec.folder.join(OPEN_FILE));
                return Err(e);
            }
        };
        let rate_bytes: u64 =
            spec.tracks.iter().map(|t| if t.track.right.is_some() { 6 } else { 3 }).sum::<u64>()
                * u64::from(spec.rate);
        let shared = Arc::new(Mutex::new(Status {
            running: true,
            elapsed: Duration::ZERO,
            bytes: 0,
            bytes_per_second: rate_bytes,
            level_db: crate::meters::FLOOR_DB,
            silent_for: Duration::ZERO,
            free: free_space(&spec.folder),
            ended: None,
            files: writers.files.clone(),
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let folder = spec.folder.clone();
        let (s, f) = (shared.clone(), stop.clone());
        let thread = thread::spawn(move || run(spec, source, writers, &s, &f));
        Ok(Recorder { shared, stop, thread: Some(thread), folder })
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn status(&self) -> Status {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Ends the recording and waits until its files are closed.
    pub fn stop(&mut self) -> Status {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.status()
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run(
    spec: Spec,
    mut source: Box<dyn AudioSource>,
    mut writers: Writers,
    shared: &Mutex<Status>,
    stop: &AtomicBool,
) {
    let frame_bytes = spec.channels * 4;
    let mut pending: Vec<u8> = Vec::new();
    let mut samples: Vec<f32> = Vec::new();
    let (mut frames, mut audible_at) = (0u64, Instant::now());
    let (mut last_check, mut ended) = (Instant::now(), None);
    while ended.is_none() {
        if stop.load(Ordering::SeqCst) {
            ended = Some(Ended::Stopped);
            break;
        }
        match source.next(BLOCK_WAIT) {
            Feed::End => ended = Some(Ended::SourceLost),
            Feed::Idle => {}
            Feed::Data(data) => {
                pending.extend_from_slice(&data);
                let whole = pending.len() - pending.len() % frame_bytes;
                samples.clear();
                decode(SampleFormat::F32, &pending[..whole], &mut samples);
                pending.drain(..whole);
                let peak = samples
                    .chunks_exact(spec.channels)
                    .flat_map(|f| f.iter().take(2))
                    .fold(0.0f32, |m, s| m.max(s.abs()));
                if let Err(e) = writers.write(&samples, spec.channels) {
                    ended = Some(Ended::WriteFailed(e.to_string()));
                }
                frames += (samples.len() / spec.channels) as u64;
                let db = to_db(peak);
                if db > SILENCE_DB {
                    audible_at = Instant::now();
                }
                let mut status = shared.lock().unwrap_or_else(PoisonError::into_inner);
                status.level_db = db;
                status.silent_for = audible_at.elapsed();
                status.elapsed = Duration::from_secs_f64(frames as f64 / f64::from(spec.rate));
                status.bytes = writers.writers.iter().map(WavWriter::data_len).sum();
                status.files.clone_from(&writers.files);
            }
        }
        if last_check.elapsed() >= DISK_CHECK {
            last_check = Instant::now();
            let free = free_space(&spec.folder);
            shared.lock().unwrap_or_else(PoisonError::into_inner).free = free;
            if free.is_some_and(|f| f < RESERVE) {
                ended = Some(Ended::DiskFull);
            }
            writers.sync();
        }
    }
    let files = writers.files.clone();
    let closed = writers.finish();
    let reason = match (ended, closed) {
        (Some(Ended::Stopped) | None, Err(e)) => Some(Ended::WriteFailed(e.to_string())),
        (reason, _) => reason,
    };
    let _ = fs::remove_file(spec.folder.join(OPEN_FILE));
    let note = Note {
        origin: Origin::Computer,
        name: spec.name.clone(),
        uuid: None,
        created_ms: Some(now_ms()),
        files: files
            .iter()
            .filter_map(|f| {
                Some(NoteFile {
                    relative: f.file_name()?.to_string_lossy().into_owned(),
                    size: fs::metadata(f).ok()?.len(),
                    sha256: String::new(),
                })
            })
            .collect(),
    };
    let _ = write_note(&spec.folder, &note);
    let mut status = shared.lock().unwrap_or_else(PoisonError::into_inner);
    status.running = false;
    status.ended = reason;
    status.files = files;
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::audio;

    fn capture(channels: usize, kind: CaptureKind) -> Capture {
        Capture {
            sysfs: None,
            node_name: "alsa_input.usb-RODE".into(),
            description: "RØDECaster".into(),
            kind,
            product_id: Some(0x0094),
            channels,
            positions: Vec::new(),
            rate: 48_000,
            native_format: None,
        }
    }

    #[test]
    fn the_main_mix_is_always_a_track_and_every_channel_adds_the_rest() {
        let c = capture(20, CaptureKind::Multitrack);
        let names =
            HashMap::from([(Source::Fader(1), "Mic".to_string()), (Source::MainMix, "ignored".into())]);
        let mix = plan_tracks(&c, Mode::MainMix, &names);
        assert_eq!(mix.len(), 1);
        assert_eq!(mix[0].name, "Main mix");
        let all = plan_tracks(&c, Mode::EveryChannel, &names);
        assert_eq!(all.len(), 10);
        assert_eq!(all[1].name, "Fader 1 Mic");
        assert_eq!(all[2].name, "Fader 2");
        assert!(can_record_every_channel(&c));
        assert!(!can_record_every_channel(&capture(2, CaptureKind::Multitrack)));
        assert!(!can_record_every_channel(&capture(2, CaptureKind::Chat)));
        assert_eq!(plan_tracks(&capture(2, CaptureKind::Multitrack), Mode::EveryChannel, &names).len(), 1);
    }

    #[test]
    fn two_channels_with_one_name_stay_two_files() {
        let c = capture(20, CaptureKind::Multitrack);
        let names =
            HashMap::from([(Source::Fader(1), "Mic".to_string()), (Source::Fader(2), "Mic".to_string())]);
        let all = plan_tracks(&c, Mode::EveryChannel, &names);
        assert_ne!(all[1].name, all[2].name);
    }

    #[test]
    fn the_command_records_the_node_the_meters_use_without_moving_other_streams() {
        let c = capture(20, CaptureKind::Multitrack);
        let command = record_command(&c);
        let args: Vec<_> = command.get_args().filter_map(|a| a.to_str()).collect();
        assert!(args.windows(2).any(|w| w == ["--target", "alsa_input.usb-RODE"]));
        assert!(args.windows(2).any(|w| w == ["--channels", "20"]));
        assert!(
            args.iter().any(|a| a.contains("node.dont-move = true") && a.contains("openstentor-recorder"))
        );
        assert_eq!(args.last(), Some(&"-"));
        assert_eq!(choose(&[capture(2, CaptureKind::Chat), c.clone()]).map(|c| c.channels), Some(20));
        assert!(choose(&[capture(2, CaptureKind::Chat)]).is_none());
    }

    #[test]
    fn a_recording_makes_valid_files_and_a_note_and_stops_on_request() {
        let base = tempfile::tempdir().expect("temp dir");
        let c = capture(20, CaptureKind::Multitrack);
        let tracks = plan_tracks(&c, Mode::EveryChannel, &HashMap::new());
        let spec = Spec {
            name: "Test".into(),
            folder: base.path().join("take"),
            channels: 20,
            rate: 48_000,
            tracks,
        };
        let mut recorder = Recorder::start(spec, Box::new(Demo::new(20, 48_000))).expect("start");
        assert!(base.path().join("take").join(OPEN_FILE).exists());
        thread::sleep(Duration::from_millis(700));
        let live = recorder.status();
        assert!(live.running && live.bytes > 0 && live.level_db > SILENCE_DB, "{live:?}");
        for file in &live.files {
            assert!(audio::info(file).is_ok(), "{} is valid while recording", file.display());
        }
        let done = recorder.stop();
        assert!(!done.running);
        assert_eq!(done.ended, Some(Ended::Stopped));
        assert_eq!(done.files.len(), 10);
        let main = audio::info(&done.files[0]).expect("main mix");
        assert_eq!((main.channels, main.bits_per_sample), (2, 24));
        assert!(main.frames() > 20_000, "{} frames", main.frames());
        assert!(!base.path().join("take").join(OPEN_FILE).exists());
        let note = crate::copies::read_note(&base.path().join("take")).expect("note");
        assert_eq!((note.origin, note.files.len()), (Origin::Computer, 10));
        assert!(
            Recorder::start(
                Spec {
                    name: "x".into(),
                    folder: base.path().join("take"),
                    channels: 2,
                    rate: 48_000,
                    tracks: plan_tracks(&c, Mode::MainMix, &HashMap::new())
                },
                Box::new(Demo::new(2, 48_000))
            )
            .is_err(),
            "a folder that exists is never reused"
        );
    }

    struct Dies(u32);

    impl AudioSource for Dies {
        fn next(&mut self, _: Duration) -> Feed {
            if self.0 == 0 {
                return Feed::End;
            }
            self.0 -= 1;
            Feed::Data(vec![0u8; 2 * 4 * 480])
        }
    }

    #[test]
    fn a_lost_source_ends_with_closed_files_and_silence_is_measured() {
        let base = tempfile::tempdir().expect("temp dir");
        let c = capture(2, CaptureKind::Multitrack);
        let spec = Spec {
            name: "Lost".into(),
            folder: base.path().join("lost"),
            channels: 2,
            rate: 48_000,
            tracks: plan_tracks(&c, Mode::MainMix, &HashMap::new()),
        };
        let mut recorder = Recorder::start(spec, Box::new(Dies(5))).expect("start");
        let mut status = recorder.status();
        for _ in 0..50 {
            status = recorder.status();
            if !status.running {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let done = recorder.stop();
        assert_eq!(done.ended, Some(Ended::SourceLost), "{status:?}");
        assert_eq!(audio::info(&done.files[0]).expect("info").frames(), 2400);
        assert!(done.silent_for >= Duration::ZERO && done.level_db <= SILENCE_DB);
    }

    #[test]
    fn time_left_stops_at_the_reserve() {
        let status = Status {
            running: true,
            elapsed: Duration::ZERO,
            bytes: 0,
            bytes_per_second: 288_000,
            level_db: -20.0,
            silent_for: Duration::ZERO,
            free: Some(RESERVE + 288_000 * 600),
            ended: None,
            files: Vec::new(),
        };
        assert_eq!(status.time_left(), Some(Duration::from_secs(600)));
        assert_eq!(Status { free: Some(RESERVE / 2), ..status.clone() }.time_left(), Some(Duration::ZERO));
        assert_eq!(Status { free: None, ..status }.time_left(), None);
    }
}
