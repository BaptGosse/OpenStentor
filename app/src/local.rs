//! Recordings that are on this computer: the list, their waveform, playback and export.

use openstentor_i18n::tr;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use openstentor_device::audio::{self, Encoding, WavInfo, Waveform};
use openstentor_device::recfiles::{self, Format, Track, free_name, safe_name};
use openstentor_device::wavwriter;

use crate::copies::{OPEN_FILE, Origin, read_note};
use crate::platform;

/// Folder of `base` that receives exports; it is not a recording.
pub const EXPORTS_DIR: &str = "Exports";

/// A folder of `base` that holds a recording.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalRecording {
    pub dir: PathBuf,
    pub name: String,
    pub created_ms: Option<i64>,
    pub origin: Origin,
    pub tracks: Vec<Track>,
    /// Length of the longest track.
    pub duration_s: f64,
    pub size: u64,
    /// The recording was cut short (a crash, a full disk) and its files were put back in order.
    pub recovered: bool,
}

/// Tracks whose lengths differ by less than this were recorded together, even when a crash ended
/// each of them at another moment.
const TOGETHER_S: f64 = 2.0;

impl LocalRecording {
    /// The files of `track` in order, each with its length in seconds.
    pub fn files(&self, track: &Track) -> Vec<(PathBuf, f64)> {
        track.parts.iter().map(|p| (self.dir.join(&p.relative), p.duration_s)).collect()
    }

    /// The track whose first file is `path`.
    pub fn track_at(&self, path: &Path) -> Option<&Track> {
        self.tracks.iter().find(|t| self.dir.join(&t.relative) == path)
    }

    /// The tracks that stand for the recording when none is chosen: its mixes, else the first one.
    pub fn main_tracks(&self) -> Vec<&Track> {
        let mixes: Vec<&Track> = self.tracks.iter().filter(|t| t.is_mix).collect();
        if mixes.is_empty() { self.tracks.first().into_iter().collect() } else { mixes }
    }

    /// The track whose cuts and markers also go with `track`: the first one that lasts as long. A
    /// file of another length was not recorded at the same time and has its own.
    pub fn leader<'a>(&'a self, track: &'a Track) -> &'a Track {
        let together = |t: &&Track| (t.duration_s - track.duration_s).abs() < TOGETHER_S;
        self.tracks.iter().find(together).unwrap_or(track)
    }
}

/// The file that holds the moment `at` of a sound kept in `files`, and the moment it starts at.
pub fn part_at(files: &[(PathBuf, f64)], at: f64) -> Option<(&Path, f64)> {
    let mut start = 0.0;
    for (i, (file, length)) in files.iter().enumerate() {
        if at < start + length || i + 1 == files.len() {
            return Some((file, start));
        }
        start += length;
    }
    None
}

fn modified_ms(path: &Path) -> Option<i64> {
    let time = fs::metadata(path).ok()?.modified().ok()?;
    i64::try_from(time.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
}

fn recover(dir: &Path) -> bool {
    let tracks = recfiles::scan_tracks(dir);
    let mut changed = false;
    for part in tracks.iter().flat_map(|t| &t.parts) {
        changed |= wavwriter::repair(&dir.join(&part.relative)).unwrap_or(false);
    }
    let _ = fs::remove_file(dir.join(OPEN_FILE));
    changed
}

/// The recordings of `base`, newest first. A folder left with its "being recorded" marker by a
/// crash is put back in order, except `active`, which is being written now.
pub fn scan(base: &Path, active: Option<&Path>) -> Vec<LocalRecording> {
    let Ok(entries) = fs::read_dir(base) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let dir = entry.path();
        let Some(folder) = entry.file_name().to_str().map(str::to_string) else { continue };
        if folder.starts_with('.') || folder == EXPORTS_DIR || !dir.is_dir() {
            continue;
        }
        let is_active = active.is_some_and(|a| a == dir);
        let recovered = !is_active && dir.join(OPEN_FILE).exists() && recover(&dir);
        let tracks = recfiles::scan_tracks(&dir);
        if tracks.is_empty() {
            continue;
        }
        let note = read_note(&dir);
        out.push(LocalRecording {
            name: note.as_ref().map(|n| n.name.clone()).filter(|n| !n.is_empty()).unwrap_or(folder),
            created_ms: note.as_ref().and_then(|n| n.created_ms).or_else(|| modified_ms(&dir)),
            origin: note.map_or(Origin::Unknown, |n| n.origin),
            duration_s: tracks.iter().map(|t| t.duration_s).fold(0.0, f64::max),
            size: tracks.iter().map(|t| t.size).sum(),
            tracks,
            dir,
            recovered,
        });
    }
    out.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then_with(|| a.name.cmp(&b.name)));
    out
}

/// SVG path of a waveform: the highest samples left to right, then the lowest back, in a box of one
/// unit per column and 200 units high (100 is silence).
pub fn wave_path(w: &Waveform) -> String {
    let mut out = String::with_capacity(w.columns.len() * 24);
    let y = |v: f32| 100.0 - f64::from(v.clamp(-1.0, 1.0)) * 100.0;
    for (i, (_, hi)) in w.columns.iter().enumerate() {
        let _ = write!(out, "{}{i}.5 {:.1} ", if i == 0 { "M" } else { "L" }, y(hi.max(0.01)));
    }
    for (i, (lo, _)) in w.columns.iter().enumerate().rev() {
        let _ = write!(out, "L{i}.5 {:.1} ", y(lo.min(-0.01)));
    }
    if !out.is_empty() {
        out.push('Z');
    }
    out
}

/// The `pw-play --format` name of a sample layout.
pub fn raw_format(info: &WavInfo) -> Option<&'static str> {
    Some(match (info.encoding, info.bits_per_sample) {
        (Encoding::Pcm, 8) => "u8",
        (Encoding::Pcm, 16) => "s16",
        (Encoding::Pcm, 24) => "s24",
        (Encoding::Pcm, 32) => "s32",
        (Encoding::Float, 32) => "f32",
        (Encoding::Float, 64) => "f64",
        _ => return None,
    })
}

/// The command that plays raw samples of `info` from its standard input. `None` for a layout it cannot
/// play.
pub fn play_command(program: &Path, info: &WavInfo) -> Option<Command> {
    let format = raw_format(info)?;
    if !(1..=2).contains(&info.channels) {
        return None;
    }
    let mut command = Command::new(program);
    command
        .args(["--raw", "--rate", &info.sample_rate.to_string(), "--channels", &info.channels.to_string()])
        .args(["--format", format, "--media-role", "Music", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Some(command)
}

/// A recording file that plays, started at any position and at any speed.
pub struct Playback {
    child: Child,
    /// The program that changes the speed and feeds the player, at any speed but the normal one.
    source: Option<Child>,
    stop: Arc<AtomicBool>,
    feeder: Option<JoinHandle<()>>,
    started: Instant,
    /// Where the file that plays starts in the sound it is a part of.
    start_s: f64,
    offset_s: f64,
    speed: f64,
    duration_s: f64,
    /// The sound that plays, named by its first file.
    pub path: PathBuf,
}

/// The arguments of the ffmpeg that gives `file` from `from` seconds, `speed` times as fast with
/// the same pitch, as raw 16-bit samples on its standard output.
pub fn speed_args(file: &Path, from: f64, speed: f64, info: &WavInfo) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> =
        ["-hide_banner", "-nostdin", "-loglevel", "error", "-ss"].iter().map(Into::into).collect();
    args.push(format!("{from:.3}").into());
    args.push("-i".into());
    args.push(file.into());
    args.extend(["-af".to_string(), format!("atempo={speed:.3}")].map(Into::into));
    args.extend(["-f", "s16le", "-ac"].map(Into::into));
    args.push(info.channels.to_string().into());
    args.extend(["-ar".to_string(), info.sample_rate.to_string(), "-".to_string()].map(Into::into));
    args
}

impl Playback {
    /// Starts playing `file` from `from_s` seconds.
    pub fn start(program: &Path, file: &Path, from_s: f64) -> Result<Playback, String> {
        Playback::start_at(program, None, file, from_s, 1.0)
    }

    /// Starts playing `file` from `from_s` seconds, `speed` times as fast. A speed other than 1
    /// needs `ffmpeg` and a player that takes samples on its standard input.
    pub fn start_at(
        program: &Path,
        ffmpeg: Option<&Path>,
        file: &Path,
        from_s: f64,
        speed: f64,
    ) -> Result<Playback, String> {
        let info = audio::info(file)
            .map_err(|e| tr!("{file} cannot be read: {error}", file = file.display(), error = e))?;
        let raw = WavInfo { encoding: Encoding::Pcm, bits_per_sample: 16, ..info };
        let from = from_s.clamp(0.0, info.duration());
        let changed = (speed - 1.0).abs() > 0.001;
        let stop = Arc::new(AtomicBool::new(false));
        if let (true, Some(ffmpeg), Some(mut command)) = (changed, ffmpeg, play_command(program, &raw)) {
            let mut source = Command::new(ffmpeg)
                .args(speed_args(file, from, speed.clamp(0.5, 2.0), &info))
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| tr!("Cannot start {program}: {error}", program = "ffmpeg", error = e))?;
            let Some(pipe) = source.stdout.take() else {
                let _ = source.kill();
                let _ = source.wait();
                return Err(tr!("Cannot start {program}: {error}", program = "ffmpeg", error = "no output"));
            };
            let child = match command.stdin(Stdio::from(pipe)).spawn() {
                Ok(child) => child,
                Err(e) => {
                    let _ = source.kill();
                    let _ = source.wait();
                    return Err(tr!(
                        "Cannot start {program}: {error}",
                        program = program.display(),
                        error = e
                    ));
                }
            };
            return Ok(Playback {
                child,
                source: Some(source),
                stop,
                feeder: None,
                started: Instant::now(),
                start_s: 0.0,
                offset_s: from,
                speed,
                duration_s: info.duration(),
                path: file.to_path_buf(),
            });
        }
        let fed = play_command(program, &info).ok_or_else(|| {
            tr!("this file has more than two channels or an unusual format: export it to listen to it")
        })?;
        let mut command = platform::play_from(program, file, from).unwrap_or(fed);
        let mut child = command
            .spawn()
            .map_err(|e| tr!("Cannot start {program}: {error}", program = program.display(), error = e))?;
        let (flag, path) = (stop.clone(), file.to_path_buf());
        let first = (from * f64::from(info.sample_rate)) as u64;
        let feeder = child.stdin.take().map(|mut stdin| {
            std::thread::spawn(move || {
                let _ = feed(&path, &info, first, &flag, &mut stdin);
            })
        });
        Ok(Playback {
            child,
            source: None,
            stop,
            feeder,
            started: Instant::now(),
            start_s: 0.0,
            offset_s: from,
            speed: 1.0,
            duration_s: info.duration(),
            path: file.to_path_buf(),
        })
    }

    /// The same playback, as that of one file of `sound`, in which the file starts at `start_s`.
    pub fn part_of(mut self, sound: &Path, start_s: f64) -> Playback {
        self.path = sound.to_path_buf();
        self.start_s = start_s;
        self
    }

    /// Where playback is, in seconds of the recording.
    pub fn position(&self) -> f64 {
        let heard = self.started.elapsed().as_secs_f64() * self.speed;
        self.start_s + (self.offset_s + heard).min(self.duration_s)
    }

    /// Where the file that plays ends, in seconds of the recording.
    pub fn end(&self) -> f64 {
        self.start_s + self.duration_s
    }

    /// Whether the player has finished or was closed.
    pub fn finished(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(Some(_)))
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(mut source) = self.source.take() {
            let _ = source.kill();
            let _ = source.wait();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(feeder) = self.feeder.take() {
            let _ = feeder.join();
        }
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.stop();
    }
}

fn feed(
    path: &Path,
    info: &WavInfo,
    from_frame: u64,
    stop: &AtomicBool,
    out: &mut impl Write,
) -> std::io::Result<()> {
    let mut file = File::open(path)?;
    let block = info.block_align().max(1);
    let start = from_frame.min(info.frames()) * block;
    file.seek(SeekFrom::Start(info.data_offset + start))?;
    let mut left = info.data_len - start;
    let mut buffer = vec![0u8; 1 << 16];
    while left > 0 && !stop.load(Ordering::SeqCst) {
        let want = left.min(buffer.len() as u64) as usize;
        let n = file.read(&mut buffer[..want])?;
        if n == 0 {
            break;
        }
        out.write_all(&buffer[..n])?;
        left -= n as u64;
    }
    Ok(())
}

/// What an export does.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportJob {
    pub recording: String,
    /// Tracks to export: path of the file and its title.
    pub tracks: Vec<(PathBuf, String)>,
    pub destination: PathBuf,
    pub format: Format,
    /// One file that sums the tracks, instead of one file per track.
    pub mix: bool,
}

/// What an export wrote, and what it could not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportResult {
    pub written: Vec<PathBuf>,
    pub failed: Vec<String>,
}

/// Runs an export; `ffmpeg` is needed for anything but copying one WAV file.
pub fn export(job: &ExportJob, ffmpeg: Option<&Path>) -> ExportResult {
    let mut result = ExportResult::default();
    if let Err(e) = fs::create_dir_all(&job.destination) {
        result.failed.push(tr!(
            "cannot create {folder}: {error}",
            folder = job.destination.display(),
            error = e
        ));
        return result;
    }
    let ext = Some(job.format.extension());
    let one = |name: String, inputs: Vec<PathBuf>, mix: bool, result: &mut ExportResult| {
        let file = free_name(&job.destination, &safe_name(&name), ext);
        let output = job.destination.join(file);
        match recfiles::export(ffmpeg, &inputs, &output, job.format, mix) {
            Ok(()) => result.written.push(output),
            Err(e) => result.failed.push(format!("{name}: {e}")),
        }
    };
    if job.mix && job.tracks.len() > 1 {
        let inputs = job.tracks.iter().map(|(p, _)| p.clone()).collect();
        one(
            tr!("{recording} (mix of {count} tracks)", recording = job.recording, count = job.tracks.len()),
            inputs,
            true,
            &mut result,
        );
    } else {
        for (path, title) in &job.tracks {
            one(format!("{} - {title}", job.recording), vec![path.clone()], false, &mut result);
        }
    }
    result
}

/// Current time in milliseconds since the epoch.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::copies::{Note, write_note};
    use openstentor_device::simulator::demo_recording;

    fn folder(base: &Path, name: &str, files: &[(&str, u16)]) -> PathBuf {
        let dir = base.join(name);
        for (file, channels) in files {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
            fs::write(path, demo_recording(*channels, 1.0, 3)).expect("wav");
        }
        dir
    }

    #[test]
    fn the_list_is_every_folder_with_audio_newest_first() {
        let base = tempfile::tempdir().expect("temp dir");
        let a = folder(base.path(), "a", &[("Stereo Mix.wav", 2), ("Multitrack/Mic 1.wav", 1)]);
        let b = folder(base.path(), "b", &[("Mix.wav", 2)]);
        fs::create_dir(base.path().join("empty")).expect("empty");
        fs::write(base.path().join("loose.wav"), b"x").expect("loose file");
        write_note(
            &a,
            &Note {
                origin: Origin::Console,
                name: "Interview".into(),
                created_ms: Some(100),
                ..Note::default()
            },
        )
        .expect("note");
        write_note(&b, &Note { origin: Origin::Computer, created_ms: Some(900), ..Note::default() })
            .expect("note");
        let list = scan(base.path(), None);
        assert_eq!(list.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["b", "Interview"]);
        assert_eq!((list[1].origin, list[1].tracks.len()), (Origin::Console, 2));
        assert_eq!(list[1].tracks[0].relative, "Stereo Mix.wav");
        assert!((list[0].duration_s - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_recording_cut_short_is_recovered_unless_it_is_being_written() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = folder(base.path(), "crash", &[("Main mix.wav", 2)]);
        let wav = dir.join("Main mix.wav");
        let mut bytes = fs::read(&wav).expect("read");
        bytes.truncate(44 + 6 * 100);
        fs::write(&wav, &bytes).expect("cut");
        fs::write(dir.join(OPEN_FILE), "").expect("marker");
        let mut stale = bytes[..44].to_vec();
        stale[40..44].copy_from_slice(&1_000_000u32.to_le_bytes());
        stale.extend_from_slice(&bytes[44..]);
        fs::write(&wav, stale).expect("stale header");
        assert!(scan(base.path(), Some(&dir)).iter().all(|r| !r.recovered));
        assert!(dir.join(OPEN_FILE).exists(), "the recording in progress keeps its marker");
        let list = scan(base.path(), None);
        assert!(list[0].recovered && !dir.join(OPEN_FILE).exists());
        assert_eq!(audio::info(&wav).expect("info").frames(), 100);
    }

    #[test]
    fn a_recording_in_several_files_is_as_long_as_all_of_them_and_each_is_recovered() {
        let base = tempfile::tempdir().expect("temp dir");
        let names = ["Main mix.wav", "Main mix part 2.wav", "Fader 1.wav", "Fader 1 part 2.wav"];
        let dir = folder(base.path(), "long", &names.map(|n| (n, 2)));
        for name in ["Main mix part 2.wav", "Fader 1 part 2.wav"] {
            let mut bytes = fs::read(dir.join(name)).expect("read");
            bytes[40..44].copy_from_slice(&600u32.to_le_bytes());
            fs::write(dir.join(name), bytes).expect("stale header");
        }
        fs::write(dir.join(OPEN_FILE), "").expect("marker");
        let list = scan(base.path(), None);
        let r = &list[0];
        assert!(r.recovered);
        assert_eq!(r.tracks.len(), 2);
        assert!((r.duration_s - 2.0).abs() < 1e-6, "{}", r.duration_s);
        let files = r.files(&r.tracks[0]);
        assert_eq!(part_at(&files, 0.5), Some((dir.join("Main mix.wav").as_path(), 0.0)));
        assert_eq!(part_at(&files, 1.0), Some((dir.join("Main mix part 2.wav").as_path(), 1.0)));
        assert_eq!(part_at(&files, 9.0), Some((dir.join("Main mix part 2.wav").as_path(), 1.0)));
        assert_eq!(part_at(&[], 0.0), None);
        assert_eq!(r.track_at(&dir.join("Main mix.wav")), Some(&r.tracks[0]));
        assert_eq!(r.track_at(&dir.join("Main mix part 2.wav")), None);
    }

    #[test]
    fn a_file_of_another_length_does_not_share_the_cuts_of_the_mix() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = folder(base.path(), "r", &[("Mix.wav", 2), ("Mic 1.wav", 1)]);
        fs::write(dir.join("Other.wav"), demo_recording(2, 6.0, 1)).expect("wav");
        let list = scan(base.path(), None);
        let r = &list[0];
        assert_eq!(r.main_tracks().iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["Mix"]);
        let leaders: Vec<&str> = r.tracks.iter().map(|t| r.leader(t).title.as_str()).collect();
        assert_eq!(leaders, ["Mix", "Mix", "Other"]);
    }

    #[test]
    fn the_player_gets_raw_samples_in_their_own_format() {
        let info = WavInfo {
            encoding: Encoding::Pcm,
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 24,
            data_offset: 44,
            data_len: 0,
            wrapped: false,
        };
        let command = play_command(Path::new("/usr/bin/pw-play"), &info).expect("command");
        let args: Vec<_> = command.get_args().filter_map(|a| a.to_str()).collect();
        assert!(args.windows(2).any(|w| w == ["--format", "s24"]));
        assert!(args.windows(2).any(|w| w == ["--rate", "48000"]));
        assert_eq!(args.last(), Some(&"-"));
        assert!(play_command(Path::new("pw-play"), &WavInfo { channels: 16, ..info }).is_none());
        assert_eq!(
            raw_format(&WavInfo { encoding: Encoding::Float, bits_per_sample: 32, ..info }),
            Some("f32")
        );
        assert_eq!(raw_format(&WavInfo { bits_per_sample: 12, ..info }), None);
    }

    #[test]
    fn another_speed_goes_through_ffmpeg_keeping_the_pitch() {
        let info = WavInfo {
            encoding: Encoding::Pcm,
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 24,
            data_offset: 44,
            data_len: 0,
            wrapped: false,
        };
        let args: Vec<String> = speed_args(Path::new("/r/a.wav"), 12.5, 1.5, &info)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args.windows(2).any(|w| w == ["-ss", "12.500"]));
        assert!(args.windows(2).any(|w| w == ["-af", "atempo=1.500"]));
        assert!(args.windows(2).any(|w| w == ["-f", "s16le"]));
        assert_eq!(args.last().map(String::as_str), Some("-"));
    }

    #[test]
    fn playing_from_a_position_sends_only_what_follows() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = folder(base.path(), "p", &[("a.wav", 2)]);
        let info = audio::info(&dir.join("a.wav")).expect("info");
        let mut sent = Vec::new();
        feed(&dir.join("a.wav"), &info, 24_000, &AtomicBool::new(false), &mut sent).expect("feed");
        assert_eq!(sent.len() as u64, info.data_len - 24_000 * 6);
        sent.clear();
        feed(&dir.join("a.wav"), &info, 10_000_000, &AtomicBool::new(false), &mut sent)
            .expect("past the end");
        assert!(sent.is_empty());
        feed(&dir.join("a.wav"), &info, 0, &AtomicBool::new(true), &mut sent).expect("stopped");
        assert!(sent.is_empty());
    }

    #[test]
    fn the_waveform_is_a_closed_shape_one_unit_per_column() {
        let w =
            Waveform { sample_rate: 48_000, channels: 2, frames: 3, columns: vec![(-0.5, 0.5), (-1.0, 1.0)] };
        assert_eq!(wave_path(&w), "M0.5 50.0 L1.5 0.0 L1.5 200.0 L0.5 150.0 Z");
        assert_eq!(wave_path(&Waveform { columns: vec![], ..w }), "");
    }

    #[test]
    fn exports_never_overwrite_and_name_files_after_the_recording() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = folder(base.path(), "r", &[("Mic 1.wav", 1), ("Mic 2.wav", 1)]);
        let job = ExportJob {
            recording: "Interview".into(),
            tracks: vec![(dir.join("Mic 1.wav"), "Mic 1".into()), (dir.join("Mic 2.wav"), "Mic 2".into())],
            destination: base.path().join("out"),
            format: Format::Wav,
            mix: false,
        };
        let first = export(&job, None);
        assert_eq!(first.written.len(), 2);
        assert!(first.written[0].ends_with("Interview - Mic 1.wav"));
        let second = export(&job, None);
        assert!(second.written[0].ends_with("Interview - Mic 1 (2).wav"), "{:?}", second.written);
        let mixed = export(&ExportJob { mix: true, ..job }, None);
        assert!(mixed.written.is_empty() && mixed.failed[0].contains("ffmpeg"), "{:?}", mixed.failed);
    }
}
