//! Writing recordings out of this computer's folder: the cuts applied with a short fade at each
//! join, the loudness brought to a target in two passes, the title, author, show and cover written
//! in the file, the markers as chapters, several recordings in one go.
//!
//! The planning is plain data and text, so that it can be tested without ffmpeg; [`run`] is what
//! starts it.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

use openstentor_device::audio;
use openstentor_device::recfiles::{Format, safe_name};
use openstentor_device::transfer::free_space;
use openstentor_i18n::tr;

use super::cuts::{Cuts, FADE_S};
use super::markers::Marker;
use crate::pages::settings::size_text;

/// The loudest a peak may be, in dB below full scale.
pub const TRUE_PEAK: f64 = -1.0;
const RANGE: f64 = 11.0;
const EDGE: f64 = 0.0005;
/// Length of the blocks loudness is measured on: a shorter sound has none.
const LOUDNESS_BLOCK_S: f64 = 0.4;
/// How far before the end of a sound ffmpeg may say that it ended.
const SHORT_S: f64 = 0.5;

/// How loud the exported sound is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loudness {
    Podcast,
    PodcastMono,
    Video,
    AsRecorded,
}

impl Loudness {
    pub const ALL: [Loudness; 4] =
        [Loudness::Podcast, Loudness::PodcastMono, Loudness::Video, Loudness::AsRecorded];

    /// The target in LUFS; none when the volume is left as it is.
    pub fn lufs(self) -> Option<f64> {
        match self {
            Loudness::Podcast => Some(-16.0),
            Loudness::PodcastMono => Some(-19.0),
            Loudness::Video => Some(-14.0),
            Loudness::AsRecorded => None,
        }
    }

    pub fn mono(self) -> bool {
        self == Loudness::PodcastMono
    }

    /// The word kept in the settings.
    pub fn code(self) -> &'static str {
        match self {
            Loudness::Podcast => "podcast",
            Loudness::PodcastMono => "podcast-mono",
            Loudness::Video => "video",
            Loudness::AsRecorded => "as-recorded",
        }
    }

    pub fn from_code(code: &str) -> Loudness {
        Loudness::ALL.into_iter().find(|l| l.code() == code).unwrap_or(Loudness::Podcast)
    }

    pub fn title(self) -> String {
        match self {
            Loudness::Podcast => tr!("Podcast"),
            Loudness::PodcastMono => tr!("Podcast, mono"),
            Loudness::Video => tr!("Video platforms"),
            Loudness::AsRecorded => tr!("As recorded"),
        }
    }

    /// What it does, in plain words.
    pub fn hint(self) -> String {
        match self {
            Loudness::Podcast => tr!("Loud enough for podcast apps."),
            Loudness::PodcastMono => tr!("Loud enough for podcast apps, on one channel."),
            Loudness::Video => tr!("A little louder, for video sites."),
            Loudness::AsRecorded => tr!("The volume is left as it was recorded."),
        }
    }

    /// The numbers, for the advanced mode.
    pub fn numbers(self) -> String {
        match self.lufs() {
            Some(lufs) => tr!(
                "{lufs} LUFS, peaks under {peak} dB",
                lufs = format!("{lufs:.0}").replace('-', "\u{2212}"),
                peak = format!("{TRUE_PEAK:.0}").replace('-', "\u{2212}")
            ),
            None => tr!("No change of volume"),
        }
    }
}

/// What is written in the tags of the exported files.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tags {
    pub title: String,
    pub author: String,
    pub show: String,
    pub cover: Option<PathBuf>,
}

/// A part of the exported recording, in seconds of the exported file.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub start: f64,
    pub end: f64,
    pub title: String,
}

/// One file to write.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// The name of the file, without its extension.
    pub name: String,
    /// The tracks it is made of: one, or several that are mixed. A long track is in several files.
    pub inputs: Vec<Vec<PathBuf>>,
    pub mix: bool,
    pub rate: u32,
    pub channels: u16,
    /// Length of the original, in seconds.
    pub duration: f64,
    /// The passages that stay.
    pub kept: Vec<(f64, f64)>,
    pub tags: Tags,
    pub chapters: Vec<Chapter>,
}

impl Item {
    /// Length once the cuts are applied.
    pub fn length(&self) -> f64 {
        self.kept.iter().map(|(s, e)| e - s).sum()
    }

    /// Nothing is cut.
    pub fn whole(&self) -> bool {
        matches!(self.kept.as_slice(), [(s, e)] if *s <= EDGE && *e >= self.duration - EDGE)
    }
}

/// An export: what to write, where and how.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub items: Vec<Item>,
    pub destination: PathBuf,
    pub format: Format,
    pub loudness: Loudness,
    /// The sample rate to write, in hertz; none to keep the one of the recording.
    pub rate: Option<u32>,
}

/// The sample rates an export may be asked for, in hertz.
pub const RATES: [u32; 2] = [44_100, 48_000];

/// Whether `format` writes at `rate` as asked: Opus takes 48000 only, MP3 48000 at most.
pub fn allows_rate(format: Format, rate: u32) -> bool {
    format.rate(rate) == rate
}

/// Formats that carry a cover.
pub fn carries_cover(format: Format) -> bool {
    matches!(format, Format::Mp3 | Format::Aac | Format::Flac)
}

/// Formats in which ffmpeg writes chapters.
pub fn carries_chapters(format: Format) -> bool {
    matches!(format, Format::Mp3 | Format::Aac | Format::Opus)
}

impl Job {
    /// The sample rate `item` is written at.
    pub fn rate_for(&self, item: &Item) -> u32 {
        self.format.rate(self.rate.unwrap_or(item.rate))
    }

    /// The file is not written at the rate of the recording, so the sound has to be converted.
    pub fn changes_rate(&self, item: &Item) -> bool {
        self.rate.is_some() && self.rate_for(item) != item.rate
    }

    fn copies_plainly(&self, item: &Item) -> bool {
        self.format == Format::Wav
            && item.inputs.len() == 1
            && item.whole()
            && self.loudness.lufs().is_none()
            && !self.changes_rate(item)
    }

    /// Passes over the sound that an item takes: loudness is measured, then applied.
    fn passes(&self, item: &Item) -> u32 {
        if self.copies_plainly(item) {
            1
        } else if self.loudness.lufs().is_some() {
            2
        } else {
            1
        }
    }

    /// About how many bytes the files take.
    pub fn estimate(&self) -> u64 {
        self.items
            .iter()
            .map(|item| {
                let seconds = if self.copies_plainly(item) { item.duration } else { item.length() };
                let channels = if self.loudness.mono() { 1 } else { u64::from(item.channels.max(1)) };
                let per_second = match self.format {
                    Format::Wav => u64::from(self.rate_for(item)) * channels * 3,
                    Format::Flac => u64::from(self.rate_for(item)) * channels * 2,
                    Format::Mp3 | Format::Aac => 24_000,
                    Format::Opus => 16_000,
                };
                (seconds * per_second as f64 * 1.1) as u64
            })
            .sum()
    }

    /// Why the files would not fit in the destination; none when they do or when it cannot be known.
    pub fn space_problem(&self) -> Option<String> {
        let needed = self.estimate();
        let mut at = self.destination.as_path();
        while !at.exists() {
            at = at.parent()?;
        }
        let free = free_space(at)?;
        (free < needed.saturating_add(50_000_000)).then(|| {
            tr!(
                "There is not enough room on this disk: about {needed} are needed and {free} are free.",
                needed = size_text(needed),
                free = size_text(free)
            )
        })
    }
}

/// What ffmpeg measured of the sound in the first pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub integrated: f64,
    pub peak: f64,
    pub range: f64,
    pub threshold: f64,
    pub offset: f64,
}

/// What the first pass says of the loudness of a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loud {
    Measured(Measured),
    /// Nothing in the sound is loud enough to count.
    Silent,
}

/// Reads the measurement `loudnorm` prints at the end of its first pass; none when it is not there.
pub fn parse_measured(stderr: &str) -> Option<Loud> {
    let end = stderr.rfind('}')?;
    let start = stderr[..end].rfind('{')?;
    let value: serde_json::Value = serde_json::from_str(&stderr[start..=end]).ok()?;
    let number = |key: &str| value.get(key)?.as_str()?.trim().parse::<f64>().ok();
    let integrated = number("input_i")?;
    if integrated == f64::NEG_INFINITY {
        return Some(Loud::Silent);
    }
    let measured = Measured {
        integrated,
        peak: number("input_tp")?,
        range: number("input_lra")?,
        threshold: number("input_thresh")?,
        offset: number("target_offset")?,
    };
    let Measured { peak, range, threshold, offset, .. } = measured;
    let known = [integrated, peak, range, threshold, offset].iter().all(|v| v.is_finite());
    known.then_some(Loud::Measured(measured))
}

/// How the sound goes through the filters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pass {
    /// Nothing is measured or normalised.
    Plain,
    Measure,
    Apply(Measured),
}

/// The ffmpeg filter graph of an item: the files of each track joined, the tracks mixed, the cuts
/// with a fade at each join, a single channel when asked, then the loudness. Its result is `[out]`.
pub fn filter_graph(item: &Item, loudness: Loudness, pass: Pass) -> String {
    let mut parts: Vec<String> = Vec::new();
    let n = item.inputs.len();
    let mut sources = Vec::with_capacity(n);
    let mut first = 0;
    for (track, files) in item.inputs.iter().enumerate() {
        if files.len() > 1 {
            let labels: String = (first..first + files.len()).map(|i| format!("[{i}:a]")).collect();
            parts.push(format!("{labels}concat=n={}:v=0:a=1[t{track}]", files.len()));
            sources.push(format!("[t{track}]"));
        } else {
            sources.push(format!("[{first}:a]"));
        }
        first += files.len();
    }
    if item.mix && n > 1 {
        for (i, source) in sources.iter().enumerate() {
            parts.push(format!("{source}aformat=channel_layouts=stereo[a{i}]"));
        }
        let labels: String = (0..n).map(|i| format!("[a{i}]")).collect();
        parts.push(format!("{labels}amix=inputs={n}:normalize=0,alimiter=limit=0.95:level=false[mix]"));
    } else {
        parts.push(format!("{}anull[mix]", sources.first().map_or("[0:a]", String::as_str)));
    }
    let mut last = "mix";
    if !item.whole() {
        let count = item.kept.len();
        if count > 1 {
            let outs: String = (0..count).map(|i| format!("[m{i}]")).collect();
            parts.push(format!("[mix]asplit={count}{outs}"));
        }
        for (i, (start, end)) in item.kept.iter().enumerate() {
            let source = if count > 1 { format!("[m{i}]") } else { "[mix]".to_string() };
            let length = end - start;
            let fade = FADE_S.min(length / 2.0);
            let mut step = format!("{source}atrim=start={start:.6}:end={end:.6},asetpts=PTS-STARTPTS");
            if *start > EDGE {
                let _ = write!(step, ",afade=t=in:st=0:d={fade:.4}");
            }
            if *end < item.duration - EDGE {
                let _ = write!(step, ",afade=t=out:st={:.6}:d={fade:.4}", length - fade);
            }
            parts.push(format!("{step}[s{i}]"));
        }
        let joined: String = (0..count).map(|i| format!("[s{i}]")).collect();
        parts.push(format!("{joined}concat=n={count}:v=0:a=1[cut]"));
        last = "cut";
    }
    if loudness.mono() && item.channels != 1 {
        parts.push(format!("[{last}]aformat=channel_layouts=mono[mono]"));
        last = "mono";
    }
    let normalise = match (loudness.lufs(), pass) {
        (Some(lufs), Pass::Measure) => {
            Some(format!("loudnorm=I={lufs}:TP={TRUE_PEAK}:LRA={RANGE}:print_format=json"))
        }
        (Some(lufs), Pass::Apply(m)) => Some(format!(
            "loudnorm=I={lufs}:TP={TRUE_PEAK}:LRA={RANGE}:measured_I={}:measured_TP={}:measured_LRA={}:measured_thresh={}:offset={}:linear=true",
            m.integrated, m.peak, m.range, m.threshold, m.offset
        )),
        _ => None,
    };
    parts.push(format!("[{last}]{}[out]", normalise.as_deref().unwrap_or("anull")));
    parts.join(";")
}

fn escape_meta(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '=' | ';' | '#' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\n' | '\r' => out.push_str("\\\n"),
            _ => out.push(c),
        }
    }
    out
}

/// The chapters in the `ffmetadata` form that ffmpeg reads.
pub fn ffmetadata(chapters: &[Chapter]) -> String {
    let mut out = String::from(";FFMETADATA1\n");
    for c in chapters {
        let _ = write!(
            out,
            "[CHAPTER]\nTIMEBASE=1/1000\nSTART={}\nEND={}\ntitle={}\n",
            (c.start * 1000.0).round() as i64,
            (c.end * 1000.0).round().max((c.start * 1000.0).round() + 1.0) as i64,
            escape_meta(&c.title)
        );
    }
    out
}

/// The chapters of an exported recording: one at each marker that is kept, placed where the
/// marker falls once the cuts are applied. A first chapter is added when the first marker is not
/// at the beginning.
pub fn chapters(markers: &[Marker], cuts: &Cuts, duration: f64) -> Vec<Chapter> {
    let mut starts: Vec<(f64, String)> = markers
        .iter()
        .enumerate()
        .filter(|(_, m)| m.seconds >= 0.0 && m.seconds < duration && cuts.skip_to(m.seconds).is_none())
        .map(|(i, m)| (cuts.edited_time(m.seconds), m.name(i + 1)))
        .collect();
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    starts.dedup_by(|b, a| b.0 - a.0 < 1.0);
    if starts.is_empty() {
        return Vec::new();
    }
    if starts[0].0 > 1.0 {
        starts.insert(0, (0.0, tr!("Beginning")));
    }
    let length = cuts.kept_length(duration);
    (0..starts.len())
        .map(|i| Chapter {
            start: starts[i].0,
            end: starts.get(i + 1).map_or(length, |next| next.0),
            title: starts[i].1.clone(),
        })
        .collect()
}

fn arg(text: impl Into<OsString>) -> OsString {
    text.into()
}

/// The ffmpeg arguments that write `item` over `output`, a file of ours (or measure it, for
/// [`Pass::Measure`]). `meta` is the file of the chapters.
pub fn ffmpeg_args(job: &Job, item: &Item, output: &Path, pass: Pass, meta: Option<&Path>) -> Vec<OsString> {
    let measuring = pass == Pass::Measure;
    let mut args: Vec<OsString> =
        ["-hide_banner", "-nostdin", "-nostats", "-progress", "pipe:1", "-loglevel"]
            .into_iter()
            .map(arg)
            .collect();
    args.push(arg(if measuring { "info" } else { "error" }));
    args.push(arg("-y"));
    let mut next = 0;
    for input in item.inputs.iter().flatten() {
        if let Some(info) = audio::info(input).ok().filter(|i| i.wrapped) {
            args.extend(["-ignore_length", "1", "-t"].map(arg));
            args.push(arg(format!("{:.6}", info.duration())));
        }
        args.push(arg("-i"));
        args.push(arg(input));
        next += 1;
    }
    let cover = item.tags.cover.as_ref().filter(|_| carries_cover(job.format) && !measuring);
    let cover_at = cover.map(|c| {
        args.push(arg("-i"));
        args.push(arg(c));
        next += 1;
        next - 1
    });
    let meta_at = meta.filter(|_| !measuring).map(|m| {
        args.push(arg("-i"));
        args.push(arg(m));
        next += 1;
        next - 1
    });
    args.push(arg("-filter_complex"));
    args.push(arg(filter_graph(item, job.loudness, pass)));
    args.push(arg("-map"));
    args.push(arg("[out]"));
    if measuring {
        args.extend(["-f", "null", "-"].map(arg));
        return args;
    }
    if let Some(at) = cover_at {
        args.extend(["-map".to_string(), format!("{at}:v"), "-c:v".into(), "copy".into()].map(arg));
        args.extend(["-disposition:v:0", "attached_pic"].map(arg));
        if job.format == Format::Mp3 {
            args.extend(["-id3v2_version", "3", "-metadata:s:v", "title=Cover", "-metadata:s:v"].map(arg));
            args.push(arg("comment=Cover (front)"));
        }
    }
    if let Some(at) = meta_at {
        args.extend(
            ["-map_metadata".to_string(), at.to_string(), "-map_chapters".into(), at.to_string()].map(arg),
        );
    }
    for (key, value) in
        [("title", &item.tags.title), ("artist", &item.tags.author), ("album", &item.tags.show)]
    {
        if !value.trim().is_empty() {
            args.push(arg("-metadata"));
            args.push(arg(format!("{key}={}", value.trim())));
        }
    }
    args.extend(job.format.codec_args().iter().copied().map(arg));
    if job.loudness.lufs().is_some() || job.rate.is_some() {
        args.extend(["-ar".to_string(), job.rate_for(item).to_string()].map(arg));
    }
    args.extend(["-f", job.format.muxer()].map(arg));
    args.push(arg(output));
    args
}

/// What the export has reached.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    /// Number of the file being written, from 0.
    pub index: usize,
    pub count: usize,
    /// Its name.
    pub name: String,
    /// Share of the whole export done, from 0 to 1.
    pub fraction: f64,
}

/// What an export wrote, and what it could not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub written: Vec<PathBuf>,
    pub failed: Vec<String>,
    pub cancelled: bool,
}

enum Stop {
    Cancelled,
    Failed(String),
}

struct Running {
    child: Child,
    errors: Option<JoinHandle<String>>,
}

fn start(ffmpeg: &Path, args: &[OsString]) -> Result<Running, Stop> {
    let mut child = Command::new(ffmpeg)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Stop::Failed(tr!("cannot run ffmpeg: {error}", error = e)))?;
    let errors = child.stderr.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = pipe.read_to_end(&mut text);
            String::from_utf8_lossy(&text).into_owned()
        })
    });
    Ok(Running { child, errors })
}

/// Runs ffmpeg to its end, telling how far it got (from 0 to 1, of `seconds` of sound), and
/// answers what it printed on its error output. With `timed`, what it says last is the length it
/// wrote: a source that could not be read to its end is an error, which ffmpeg does not make of it.
fn run_ffmpeg(
    ffmpeg: &Path,
    args: &[OsString],
    seconds: f64,
    timed: bool,
    cancel: &AtomicBool,
    mut report: impl FnMut(f64),
) -> Result<String, Stop> {
    let mut run = start(ffmpeg, args)?;
    let mut reached: Option<f64> = None;
    if let Some(out) = run.child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if cancel.load(Ordering::SeqCst) {
                let _ = run.child.kill();
                let _ = run.child.wait();
                return Err(Stop::Cancelled);
            }
            if let Some(us) = line.strip_prefix("out_time_us=").and_then(|v| v.trim().parse::<f64>().ok())
                && seconds > 0.0
            {
                let at = reached.unwrap_or(0.0).max(us / 1_000_000.0);
                reached = Some(at);
                report((at / seconds).clamp(0.0, 1.0));
            }
        }
    }
    let status = run.child.wait().map_err(|e| Stop::Failed(tr!("cannot run ffmpeg: {error}", error = e)))?;
    let text = run.errors.take().and_then(|h| h.join().ok()).unwrap_or_default();
    if cancel.load(Ordering::SeqCst) {
        return Err(Stop::Cancelled);
    }
    if status.success() {
        if timed && reached.is_some_and(|at| at + SHORT_S < seconds) {
            return Err(Stop::Failed(tr!("ffmpeg stopped before the end of the sound")));
        }
        Ok(text)
    } else {
        let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or_default();
        Err(Stop::Failed(last.trim().to_string()))
    }
}

fn cannot_write(file: &Path, error: &io::Error) -> Stop {
    Stop::Failed(tr!("cannot write {file}: {error}", file = file.display(), error = error))
}

/// Creates a file in `dir` that was not there: `name.extension`, else `name (2).extension`.
fn create_free(dir: &Path, name: &str, extension: &str) -> Result<PathBuf, Stop> {
    let mut path = dir.join(format!("{name}.{extension}"));
    for number in 2..1000 {
        match File::create_new(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                path = dir.join(format!("{name} ({number}).{extension}"));
            }
            Err(e) => return Err(cannot_write(&path, &e)),
        }
    }
    Err(cannot_write(&path, &io::ErrorKind::AlreadyExists.into()))
}

/// Gives a finished file its name: the first free one, taken before the file is moved over it.
fn finish(partial: &Path, dir: &Path, name: &str, extension: &str) -> Result<PathBuf, Stop> {
    if let Ok(file) = OpenOptions::new().write(true).open(partial) {
        file.sync_all().map_err(|e| cannot_write(partial, &e))?;
    }
    let output = create_free(dir, name, extension)?;
    fs::rename(partial, &output).map_err(|e| {
        let _ = fs::remove_file(&output);
        cannot_write(&output, &e)
    })?;
    Ok(output)
}

fn copy_plainly(
    files: &[PathBuf],
    output: &Path,
    cancel: &AtomicBool,
    mut report: impl FnMut(f64),
) -> Result<(), Stop> {
    let copied = match files {
        [] => return Err(Stop::Failed(tr!("there is nothing to export"))),
        [file] => fs::copy(file, output),
        _ => File::create(output).and_then(|mut out| {
            audio::write_joined(files, &mut out, |share| {
                report(share);
                !cancel.load(Ordering::SeqCst)
            })
        }),
    };
    match copied {
        Ok(_) => {
            report(1.0);
            Ok(())
        }
        Err(_) if cancel.load(Ordering::SeqCst) => Err(Stop::Cancelled),
        Err(e) => Err(cannot_write(output, &e)),
    }
}

fn write_item(
    job: &Job,
    item: &Item,
    ffmpeg: Option<&Path>,
    output: &Path,
    cancel: &AtomicBool,
    mut report: impl FnMut(f64),
) -> Result<(), Stop> {
    if item.kept.is_empty() {
        return Err(Stop::Failed(tr!("nothing is left once the cuts are applied")));
    }
    if job.copies_plainly(item) {
        return copy_plainly(
            item.inputs.first().map(Vec::as_slice).unwrap_or_default(),
            output,
            cancel,
            report,
        );
    }
    if ffmpeg.is_none() && job.changes_rate(item) {
        return Err(Stop::Failed(tr!("ffmpeg is needed to change the sample rate")));
    }
    let ffmpeg = ffmpeg.ok_or_else(|| {
        Stop::Failed(tr!(
            "ffmpeg is needed to cut, to set the loudness and to write MP3, AAC, FLAC and Opus files"
        ))
    })?;
    let seconds = item.length();
    let meta = if carries_chapters(job.format) && !item.chapters.is_empty() {
        let name = output.file_name().and_then(|n| n.to_str()).unwrap_or("chapters");
        Some(create_free(&job.destination, name, "ffmeta")?)
    } else {
        None
    };
    let result = (|| {
        if let Some(file) = &meta {
            fs::write(file, ffmetadata(&item.chapters)).map_err(|e| cannot_write(file, &e))?;
        }
        let (mut pass, mut from) = (Pass::Plain, 0.0);
        if job.loudness.lufs().is_some() {
            let args = ffmpeg_args(job, item, output, Pass::Measure, None);
            let text = run_ffmpeg(ffmpeg, &args, seconds, true, cancel, |f| report(f * 0.5))?;
            from = 0.5;
            pass = match parse_measured(&text) {
                Some(Loud::Measured(measured)) => Pass::Apply(measured),
                Some(Loud::Silent) if seconds >= LOUDNESS_BLOCK_S => Pass::Plain,
                _ => {
                    return Err(Stop::Failed(tr!(
                        "its loudness could not be measured: choose \u{201c}{choice}\u{201d} to export it",
                        choice = Loudness::AsRecorded.title()
                    )));
                }
            };
        }
        let timed = item.tags.cover.is_none() || !carries_cover(job.format);
        let args = ffmpeg_args(job, item, output, pass, meta.as_deref());
        run_ffmpeg(ffmpeg, &args, seconds, timed, cancel, |f| report(from + f * (1.0 - from)))?;
        if fs::metadata(output).is_ok_and(|m| m.len() > 0) {
            Ok(())
        } else {
            Err(Stop::Failed(tr!("ffmpeg wrote no file")))
        }
    })();
    if let Some(file) = &meta {
        let _ = fs::remove_file(file);
    }
    result
}

/// Writes every item of `job`, each under a `.part` name until it is complete. `report` hears of
/// the progress; `cancel` stops it between two reports and removes the file that was being written.
pub fn run(
    job: &Job,
    ffmpeg: Option<&Path>,
    cancel: &AtomicBool,
    mut report: impl FnMut(Progress),
) -> Outcome {
    let mut outcome = Outcome::default();
    if let Err(e) = fs::create_dir_all(&job.destination) {
        outcome.failed.push(tr!(
            "cannot create {folder}: {error}",
            folder = job.destination.display(),
            error = e
        ));
        return outcome;
    }
    if let Some(problem) = job.space_problem() {
        outcome.failed.push(problem);
        return outcome;
    }
    let work: Vec<f64> = job.items.iter().map(|i| i.length().max(1.0) * f64::from(job.passes(i))).collect();
    let total: f64 = work.iter().sum();
    let mut before = 0.0;
    for (index, item) in job.items.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            outcome.cancelled = true;
            break;
        }
        let (file, extension) = (safe_name(&item.name), job.format.extension());
        let (count, name, weight) = (job.items.len(), item.name.clone(), work[index]);
        let result = create_free(&job.destination, &format!("{file}.{extension}"), "part").and_then(|part| {
            let written = write_item(job, item, ffmpeg, &part, cancel, |f| {
                report(Progress {
                    index,
                    count,
                    name: name.clone(),
                    fraction: ((before + f * weight) / total).clamp(0.0, 1.0),
                });
            });
            written.and_then(|()| finish(&part, &job.destination, &file, extension)).inspect_err(|_| {
                let _ = fs::remove_file(&part);
            })
        });
        before += weight;
        match result {
            Ok(output) => outcome.written.push(output),
            Err(Stop::Cancelled) => {
                outcome.cancelled = true;
                break;
            }
            Err(Stop::Failed(why)) => outcome.failed.push(format!("{}: {why}", item.name)),
        }
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::recordings::cuts::Cut;

    fn item(kept: Vec<(f64, f64)>) -> Item {
        Item {
            name: "Episode".into(),
            inputs: vec![vec![PathBuf::from("/r/Mix.wav")]],
            mix: false,
            rate: 48_000,
            channels: 2,
            duration: 100.0,
            kept,
            tags: Tags::default(),
            chapters: Vec::new(),
        }
    }

    fn job(item: Item, format: Format, loudness: Loudness) -> Job {
        Job { items: vec![item], destination: PathBuf::from("/out"), format, loudness, rate: None }
    }

    fn words(args: &[OsString]) -> Vec<String> {
        args.iter().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn loudness_targets_are_the_ones_of_podcasts_and_video() {
        assert_eq!(Loudness::Podcast.lufs(), Some(-16.0));
        assert_eq!(Loudness::PodcastMono.lufs(), Some(-19.0));
        assert_eq!(Loudness::Video.lufs(), Some(-14.0));
        assert_eq!(Loudness::AsRecorded.lufs(), None);
        assert!(Loudness::PodcastMono.mono() && !Loudness::Podcast.mono());
        assert_eq!(Loudness::from_code("video"), Loudness::Video);
        assert_eq!(Loudness::from_code("nonsense"), Loudness::Podcast);
        for l in Loudness::ALL {
            assert_eq!(Loudness::from_code(l.code()), l);
        }
        assert_eq!(Loudness::Podcast.title(), "Podcast");
        assert_eq!(Loudness::Podcast.hint(), "Loud enough for podcast apps.");
        assert_eq!(Loudness::Video.numbers(), "\u{2212}14 LUFS, peaks under \u{2212}1 dB");
    }

    #[test]
    fn the_cuts_become_trims_with_a_fade_at_each_join_then_one_sound() {
        let graph = filter_graph(&item(vec![(5.0, 40.0), (50.0, 100.0)]), Loudness::AsRecorded, Pass::Plain);
        assert!(graph.contains("[mix]asplit=2[m0][m1]"), "{graph}");
        assert!(graph.contains("[m0]atrim=start=5.000000:end=40.000000,asetpts=PTS-STARTPTS,afade=t=in:st=0:d=0.0400,afade=t=out:st=34.960000:d=0.0400[s0]"), "{graph}");
        assert!(
            graph.contains(
                "[m1]atrim=start=50.000000:end=100.000000,asetpts=PTS-STARTPTS,afade=t=in:st=0:d=0.0400[s1]"
            ),
            "{graph}"
        );
        assert!(graph.contains("[s0][s1]concat=n=2:v=0:a=1[cut]"));
        assert!(graph.ends_with("[cut]anull[out]"));
        let whole = filter_graph(&item(vec![(0.0, 100.0)]), Loudness::AsRecorded, Pass::Plain);
        assert_eq!(whole, "[0:a]anull[mix];[mix]anull[out]");
        let end_only = filter_graph(&item(vec![(0.0, 60.0)]), Loudness::AsRecorded, Pass::Plain);
        assert!(
            !end_only.contains("asplit")
                && end_only.contains("afade=t=out")
                && !end_only.contains("afade=t=in")
        );
    }

    #[test]
    fn a_very_short_passage_gets_a_shorter_fade() {
        let graph = filter_graph(&item(vec![(10.0, 10.02)]), Loudness::AsRecorded, Pass::Plain);
        assert!(graph.contains("d=0.0100"), "{graph}");
    }

    #[test]
    fn tracks_are_mixed_before_the_cuts_and_mono_comes_before_loudness() {
        let mut two = item(vec![(0.0, 100.0)]);
        two.inputs.push(vec![PathBuf::from("/r/Mic.wav")]);
        two.mix = true;
        let graph = filter_graph(&two, Loudness::PodcastMono, Pass::Measure);
        assert!(graph.starts_with("[0:a]aformat=channel_layouts=stereo[a0];[1:a]aformat=channel_layouts=stereo[a1];[a0][a1]amix=inputs=2:normalize=0,alimiter=limit=0.95:level=false[mix]"), "{graph}");
        assert!(graph.contains("[mix]aformat=channel_layouts=mono[mono]"));
        assert!(graph.ends_with("[mono]loudnorm=I=-19:TP=-1:LRA=11:print_format=json[out]"), "{graph}");
    }

    #[test]
    fn the_files_of_a_long_track_are_joined_before_the_cuts_and_the_mix() {
        let long = |name: &str| vec![format!("/r/{name}.wav").into(), format!("/r/{name} part 2.wav").into()];
        let mut one = item(vec![(0.0, 40.0), (60.0, 100.0)]);
        one.inputs = vec![long("Mix")];
        let graph = filter_graph(&one, Loudness::AsRecorded, Pass::Plain);
        assert!(
            graph.starts_with("[0:a][1:a]concat=n=2:v=0:a=1[t0];[t0]anull[mix];[mix]asplit=2[m0][m1];"),
            "{graph}"
        );
        let mut mixed = item(vec![(0.0, 100.0)]);
        mixed.inputs = vec![long("Mix"), vec!["/r/Music.wav".into()], long("Mic")];
        mixed.mix = true;
        mixed.tags.cover = Some("/r/cover.png".into());
        let graph = filter_graph(&mixed, Loudness::AsRecorded, Pass::Plain);
        assert!(
            graph.contains("[t0]aformat=channel_layouts=stereo[a0]")
                && graph.contains("[2:a]aformat=channel_layouts=stereo[a1]")
                && graph.contains("[3:a][4:a]concat=n=2:v=0:a=1[t2]")
                && graph.contains("[t2]aformat=channel_layouts=stereo[a2]")
                && graph.contains("[a0][a1][a2]amix=inputs=3"),
            "{graph}"
        );
        let args = words(&ffmpeg_args(
            &job(mixed.clone(), Format::Mp3, Loudness::AsRecorded),
            &mixed,
            Path::new("/out/a.part"),
            Pass::Plain,
            Some(Path::new("/out/a.ffmeta")),
        ))
        .join(" ");
        assert!(args.contains("-i /r/Mic part 2.wav -i /r/cover.png -i /out/a.ffmeta"), "{args}");
        assert!(args.contains("-map 5:v") && args.contains("-map_chapters 6"), "{args}");
    }

    #[test]
    fn the_second_pass_applies_what_the_first_measured() {
        let measured = Measured { integrated: -23.4, peak: -2.1, range: 7.0, threshold: -33.6, offset: 0.3 };
        let graph = filter_graph(&item(vec![(0.0, 100.0)]), Loudness::Podcast, Pass::Apply(measured));
        assert!(graph.ends_with("loudnorm=I=-16:TP=-1:LRA=11:measured_I=-23.4:measured_TP=-2.1:measured_LRA=7:measured_thresh=-33.6:offset=0.3:linear=true[out]"), "{graph}");
        let plain = filter_graph(&item(vec![(0.0, 100.0)]), Loudness::AsRecorded, Pass::Measure);
        assert!(!plain.contains("loudnorm"));
    }

    #[test]
    fn the_measure_is_read_from_the_end_of_what_ffmpeg_printed() {
        let text = "size=N/A\n[Parsed_loudnorm_0 @ 0x55] \n{\n\t\"input_i\" : \"-23.41\",\n\t\"input_tp\" : \"-2.10\",\n\t\"input_lra\" : \"7.00\",\n\t\"input_thresh\" : \"-33.62\",\n\t\"output_i\" : \"-16.0\",\n\t\"target_offset\" : \"0.31\"\n}\n";
        let measured =
            Measured { integrated: -23.41, peak: -2.1, range: 7.0, threshold: -33.62, offset: 0.31 };
        assert_eq!(parse_measured(text), Some(Loud::Measured(measured)));
        let silent = text.replace("-23.41", "-inf").replace("0.31", "inf");
        assert_eq!(parse_measured(&silent), Some(Loud::Silent));
        assert_eq!(parse_measured(&text.replace("-33.62", "nan")), None);
        assert_eq!(parse_measured("nothing here"), None);
    }

    #[test]
    fn the_command_writes_tags_a_cover_and_chapters_where_the_format_has_them() {
        let mut it = item(vec![(0.0, 100.0)]);
        it.tags = Tags {
            title: "Pilot".into(),
            author: "Ana".into(),
            show: "The show".into(),
            cover: Some(PathBuf::from("/r/cover.png")),
        };
        it.chapters = vec![Chapter { start: 0.0, end: 100.0, title: "All".into() }];
        let mp3 = words(&ffmpeg_args(
            &job(it.clone(), Format::Mp3, Loudness::Podcast),
            &it,
            Path::new("/out/Episode.mp3.part"),
            Pass::Plain,
            Some(Path::new("/out/Episode.ffmeta")),
        ));
        let joined = mp3.join(" ");
        assert!(joined.contains("-i /r/Mix.wav -i /r/cover.png -i /out/Episode.ffmeta"), "{joined}");
        assert!(
            joined.contains("-map 1:v -c:v copy -disposition:v:0 attached_pic -id3v2_version 3"),
            "{joined}"
        );
        assert!(joined.contains("-map_metadata 2 -map_chapters 2"), "{joined}");
        assert!(mp3.windows(2).any(|w| w == ["-metadata", "title=Pilot"]));
        assert!(mp3.windows(2).any(|w| w == ["-metadata", "artist=Ana"]));
        assert!(mp3.windows(2).any(|w| w == ["-metadata", "album=The show"]));
        assert!(mp3.windows(2).any(|w| w == ["-ar", "48000"]));
        assert!(mp3.ends_with(&["-f".into(), "mp3".into(), "/out/Episode.mp3.part".into()]), "{joined}");
        let opus = words(&ffmpeg_args(
            &job(it.clone(), Format::Opus, Loudness::AsRecorded),
            &it,
            Path::new("/out/Episode.opus"),
            Pass::Plain,
            None,
        ));
        assert!(!opus.iter().any(|a| a == "attached_pic"), "{opus:?}");
        assert!(!opus.iter().any(|a| a == "-ar"));
        it.rate = 44_100;
        let loud = words(&ffmpeg_args(
            &job(it.clone(), Format::Opus, Loudness::Podcast),
            &it,
            Path::new("/out/Episode.opus.part"),
            Pass::Plain,
            None,
        ));
        assert!(loud.windows(2).any(|w| w == ["-ar", "48000"]), "{loud:?}");
        let wav = words(&ffmpeg_args(
            &job(it.clone(), Format::Wav, Loudness::Podcast),
            &it,
            Path::new("/out/Episode.wav.part"),
            Pass::Plain,
            None,
        ));
        assert!(wav.windows(2).any(|w| w == ["-ar", "44100"]), "{wav:?}");
        assert!(wav.windows(2).any(|w| w == ["-rf64", "auto"]), "{wav:?}");
        let measure = words(&ffmpeg_args(
            &job(it.clone(), Format::Mp3, Loudness::Podcast),
            &it,
            Path::new("/out/Episode.mp3"),
            Pass::Measure,
            Some(Path::new("/out/Episode.ffmeta")),
        ));
        assert!(
            measure.ends_with(&["-f".into(), "null".into(), "-".into()])
                && !measure.iter().any(|a| a.contains("cover"))
        );
    }

    #[test]
    fn markers_become_chapters_placed_after_the_cuts() {
        let markers = vec![
            Marker { seconds: 10.0, label: "Intro".into() },
            Marker { seconds: 35.0, label: String::new() },
            Marker { seconds: 70.0, label: "News".into() },
        ];
        let cuts = Cuts::new(vec![Cut { start: 30.0, end: 50.0 }]);
        let found = chapters(&markers, &cuts, 100.0);
        let titles: Vec<&str> = found.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Beginning", "Intro", "News"], "the marker inside the cut is gone");
        assert_eq!(found[1].start, 10.0);
        assert_eq!((found[2].start, found[2].end), (50.0, 80.0));
        assert_eq!((found[0].start, found[0].end), (0.0, 10.0));
        assert!(chapters(&[], &cuts, 100.0).is_empty());
        let at_start = chapters(&[Marker { seconds: 0.0, label: "Go".into() }], &Cuts::default(), 60.0);
        assert_eq!(at_start.len(), 1);
        assert_eq!(at_start[0].end, 60.0);
    }

    #[test]
    fn chapter_titles_are_escaped_for_the_metadata_file() {
        let text = ffmetadata(&[Chapter { start: 1.5, end: 3.0, title: "A=B; #1".into() }]);
        assert_eq!(
            text,
            ";FFMETADATA1\n[CHAPTER]\nTIMEBASE=1/1000\nSTART=1500\nEND=3000\ntitle=A\\=B\\; \\#1\n"
        );
    }

    #[test]
    fn a_plain_wav_is_copied_and_everything_else_takes_passes() {
        let whole = item(vec![(0.0, 100.0)]);
        let plain = job(whole.clone(), Format::Wav, Loudness::AsRecorded);
        assert!(plain.copies_plainly(&whole) && plain.passes(&whole) == 1);
        assert!(!job(whole.clone(), Format::Wav, Loudness::Podcast).copies_plainly(&whole));
        assert_eq!(job(whole.clone(), Format::Flac, Loudness::Podcast).passes(&whole), 2);
        assert!(
            !job(item(vec![(1.0, 100.0)]), Format::Wav, Loudness::AsRecorded)
                .copies_plainly(&item(vec![(1.0, 100.0)]))
        );
    }

    #[test]
    fn a_sample_rate_is_asked_with_ar_and_the_encoder_has_the_last_word() {
        let it = item(vec![(0.0, 100.0)]);
        let rate = |format, asked: Option<u32>, loudness| {
            let mut j = job(it.clone(), format, loudness);
            j.rate = asked;
            let args = words(&ffmpeg_args(&j, &it, Path::new("/out/E.part"), Pass::Plain, None));
            let at = args.iter().position(|a| a == "-ar").map(|i| args[i + 1].clone());
            (at, j.rate_for(&it))
        };
        assert_eq!(rate(Format::Flac, Some(44_100), Loudness::AsRecorded), (Some("44100".into()), 44_100));
        assert_eq!(rate(Format::Mp3, Some(48_000), Loudness::AsRecorded), (Some("48000".into()), 48_000));
        assert_eq!(rate(Format::Opus, Some(44_100), Loudness::AsRecorded), (Some("48000".into()), 48_000));
        assert_eq!(
            rate(Format::Flac, None, Loudness::AsRecorded),
            (None, 48_000),
            "as recorded asks nothing"
        );
        assert_eq!(rate(Format::Flac, None, Loudness::Podcast).0, Some("48000".into()));
        let mut high = item(vec![(0.0, 100.0)]);
        high.rate = 96_000;
        let mut mp3 = job(high.clone(), Format::Mp3, Loudness::AsRecorded);
        assert_eq!(mp3.rate_for(&high), 48_000, "MP3 goes to 48000 at most");
        mp3.rate = Some(44_100);
        assert_eq!(mp3.rate_for(&high), 44_100);
    }

    #[test]
    fn only_the_rates_a_format_writes_are_allowed() {
        assert!(allows_rate(Format::Wav, 44_100) && allows_rate(Format::Wav, 48_000));
        assert!(allows_rate(Format::Mp3, 44_100) && allows_rate(Format::Mp3, 48_000));
        assert!(!allows_rate(Format::Opus, 44_100) && allows_rate(Format::Opus, 48_000));
        assert!(RATES.iter().all(|r| allows_rate(Format::Aac, *r) && allows_rate(Format::Flac, *r)));
    }

    #[test]
    fn a_plain_wav_is_only_copied_when_the_rate_does_not_change() {
        let whole = item(vec![(0.0, 100.0)]);
        let mut wav = job(whole.clone(), Format::Wav, Loudness::AsRecorded);
        wav.rate = Some(48_000);
        assert!(wav.copies_plainly(&whole), "the recording is at 48000 already");
        wav.rate = Some(44_100);
        assert!(!wav.copies_plainly(&whole) && wav.changes_rate(&whole));
        wav.rate = None;
        assert!(wav.copies_plainly(&whole));
    }

    #[test]
    fn the_room_needed_follows_the_rate_that_is_written() {
        let whole = item(vec![(0.0, 100.0)]);
        let mut wav = job(whole.clone(), Format::Wav, Loudness::AsRecorded);
        let at_48 = wav.estimate();
        wav.rate = Some(44_100);
        assert!(wav.estimate() < at_48);
    }

    #[test]
    fn a_rate_that_needs_converting_is_refused_without_ffmpeg_and_nothing_is_left_behind() {
        let dir = tempfile::tempdir().expect("dir");
        let input = dir.path().join("in.wav");
        fs::write(&input, b"RIFF").expect("write");
        let mut it = item(vec![(0.0, 100.0)]);
        it.inputs = vec![vec![input]];
        let mut wav = job(it, Format::Wav, Loudness::AsRecorded);
        wav.destination = dir.path().join("out");
        wav.rate = Some(44_100);
        let outcome = run(&wav, None, &AtomicBool::new(false), |_| {});
        assert!(outcome.written.is_empty() && !outcome.cancelled);
        assert_eq!(outcome.failed.len(), 1);
        assert_eq!(
            fs::read_dir(&wav.destination).expect("folder").count(),
            0,
            "no file, not even a partial one"
        );
    }

    #[test]
    fn the_room_needed_follows_the_length_that_is_kept() {
        let whole = job(item(vec![(0.0, 100.0)]), Format::Wav, Loudness::AsRecorded);
        let cut = job(item(vec![(0.0, 50.0)]), Format::Mp3, Loudness::Podcast);
        assert_eq!(whole.estimate(), (100.0 * 48_000.0 * 2.0 * 3.0 * 1.1) as u64);
        assert_eq!(cut.estimate(), (50.0 * 24_000.0 * 1.1) as u64);
        let mono = job(item(vec![(0.0, 100.0)]), Format::Wav, Loudness::PodcastMono);
        assert_eq!(mono.estimate(), (100.0 * 48_000.0 * 3.0 * 1.1) as u64);
    }

    #[test]
    fn nothing_left_after_the_cuts_is_a_failure_that_says_so_and_cancel_writes_nothing() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut nothing = item(Vec::new());
        nothing.inputs = vec![vec![dir.path().join("a.wav")]];
        let mut j = job(nothing, Format::Wav, Loudness::AsRecorded);
        j.destination = dir.path().join("out");
        let result = run(&j, None, &AtomicBool::new(false), |_| {});
        assert!(result.written.is_empty() && result.failed[0].contains("nothing is left"), "{result:?}");
        let cancelled = run(&j, None, &AtomicBool::new(true), |_| {});
        assert!(cancelled.cancelled && cancelled.written.is_empty());
        assert_eq!(fs::read_dir(&j.destination).expect("folder").count(), 0);
    }

    #[test]
    fn a_stopped_export_leaves_nothing_and_never_touches_the_files_of_others() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (out, wav) = (dir.path().join("out"), dir.path().join("a.wav"));
        fs::write(&wav, openstentor_device::simulator::demo_recording(2, 1.0, 1)).expect("wav");
        fs::create_dir(&out).expect("folder");
        for name in ["Episode.wav.part", "Episode.wav"] {
            fs::write(out.join(name), b"not ours").expect("file");
        }
        let mut it = item(vec![(0.0, 2.0)]);
        it.inputs = vec![vec![wav.clone(), wav]];
        it.duration = 2.0;
        let mut j = job(it, Format::Wav, Loudness::AsRecorded);
        j.destination = out.clone();
        let stop = AtomicBool::new(false);
        let stopped = run(&j, None, &stop, |_| stop.store(true, Ordering::SeqCst));
        assert!(stopped.cancelled && stopped.written.is_empty(), "{stopped:?}");
        assert_eq!(fs::read_dir(&out).expect("folder").count(), 2);
        let done = run(&j, None, &AtomicBool::new(false), |_| {});
        assert!(done.written[0].ends_with("Episode (2).wav"), "{done:?}");
        assert_eq!(audio::info(&done.written[0]).expect("info").frames(), 96_000);
        assert_eq!(fs::read_dir(&out).expect("folder").count(), 3);
        for name in ["Episode.wav.part", "Episode.wav"] {
            assert_eq!(fs::read(out.join(name)).expect("file"), b"not ours");
        }
    }

    #[test]
    fn a_plain_wav_export_never_overwrites_and_reports_its_end() {
        let dir = tempfile::tempdir().expect("temp dir");
        let wav = dir.path().join("a.wav");
        fs::write(&wav, openstentor_device::simulator::demo_recording(2, 1.0, 1)).expect("wav");
        let mut it = item(vec![(0.0, 1.0)]);
        it.inputs = vec![vec![wav]];
        it.duration = 1.0;
        let mut j = job(it, Format::Wav, Loudness::AsRecorded);
        j.destination = dir.path().join("out");
        let mut seen = Vec::new();
        let first = run(&j, None, &AtomicBool::new(false), |p| seen.push(p.fraction));
        let second = run(&j, None, &AtomicBool::new(false), |_| {});
        assert!(first.written[0].ends_with("Episode.wav") && second.written[0].ends_with("Episode (2).wav"));
        assert_eq!(seen.last().copied(), Some(1.0));
    }

    #[test]
    fn with_ffmpeg_a_cut_and_normalised_file_is_written_in_two_passes() {
        let Some(ffmpeg) = openstentor_device::transfer::find_program("ffmpeg") else { return };
        let dir = tempfile::tempdir().expect("temp dir");
        let wav = dir.path().join("a.wav");
        fs::write(&wav, openstentor_device::simulator::demo_recording(2, 4.0, 3)).expect("wav");
        let mut it = item(vec![(0.5, 1.5), (2.5, 4.0)]);
        it.inputs = vec![vec![wav]];
        it.duration = 4.0;
        it.tags.title = "Test".into();
        it.chapters = vec![Chapter { start: 0.0, end: 2.5, title: "One".into() }];
        let mut j = job(it, Format::Flac, Loudness::Podcast);
        j.destination = dir.path().join("out");
        let mut seen = Vec::new();
        let result = run(&j, Some(&ffmpeg), &AtomicBool::new(false), |p| seen.push(p.fraction));
        assert!(result.failed.is_empty(), "{result:?}");
        assert!(result.written[0].is_file());
        assert!(seen.windows(2).all(|w| w[0] <= w[1] + 1e-9), "{seen:?}");
    }

    #[test]
    fn with_ffmpeg_a_cut_over_the_join_of_two_files_is_exact() {
        let Some(ffmpeg) = openstentor_device::transfer::find_program("ffmpeg") else { return };
        let dir = tempfile::tempdir().expect("temp dir");
        let files = [dir.path().join("Main mix.wav"), dir.path().join("Main mix part 2.wav")];
        fs::write(&files[0], openstentor_device::simulator::demo_recording(2, 3.0, 3)).expect("wav");
        fs::write(&files[1], openstentor_device::simulator::demo_recording(2, 2.0, 4)).expect("wav");
        let mut it = item(vec![(0.0, 2.5), (3.5, 5.0)]);
        it.inputs = vec![files.to_vec()];
        it.duration = 5.0;
        let mut j = job(it, Format::Wav, Loudness::AsRecorded);
        j.destination = dir.path().join("out");
        let result = run(&j, Some(&ffmpeg), &AtomicBool::new(false), |_| {});
        assert!(result.failed.is_empty(), "{result:?}");
        let frames = |path: &Path| {
            let mut all = Vec::new();
            audio::read_frames(path, 0, |f| all.push((f[0], f[1]))).expect("read");
            all
        };
        let (out, first, second) = (frames(&result.written[0]), frames(&files[0]), frames(&files[1]));
        assert_eq!(out.len(), 4 * 48_000);
        let (join, fade) = (120_000, 1_920);
        assert_eq!(out[..join - fade], first[..join - fade]);
        assert_eq!(out[join + fade..], second[24_000 + fade..]);
    }
}
