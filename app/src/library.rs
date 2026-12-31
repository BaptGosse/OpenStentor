//! The sound library of this computer: folders of audio files indexed with their name, duration and
//! format, a cached waveform overview, tags and favourites, search, and a preview that goes
//! through the same trim, speed and loudness pipeline as the sounds sent to the console.
//!
//! The index (what was read from the files) lives in a cache file and can be rebuilt at any time;
//! the tags and favourites are the user's own data and live in a separate JSON file that a scan never
//! touches. Files are only ever read.

use openstentor_i18n::tr;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::UNIX_EPOCH;

use openstentor_device::audio;
use openstentor_device::platform;
use openstentor_device::transfer::{self, Loudness, RenderSettings, Speed};
use serde::{Deserialize, Serialize};

use crate::transfers::SendItem;

/// Columns of the waveform overview kept for each sound.
pub const PEAK_COLUMNS: usize = 160;
const MAX_DEPTH: usize = 12;
const EXTENSIONS: [&str; 10] = ["wav", "flac", "mp3", "ogg", "opus", "m4a", "aac", "aif", "aiff", "wma"];
const INDEX_VERSION: u32 = 1;
const PEAK_RATE: u32 = 8000;
const PEAK_SECONDS: u64 = 3600;
pub const PREVIEW_FILE: &str = "library-preview.wav";
const PREVIEW_CUT: &str = "library-preview-cut.wav";
const PREVIEW_CONVERTED: &str = "library-preview-source.wav";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryError {
    Io(String),
    MissingTool(&'static str),
    Unreadable(String),
    Cancelled,
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LibraryError::Io(why) | LibraryError::Unreadable(why) => f.write_str(why),
            LibraryError::MissingTool(tool) => f.write_str(&tr!("{tool} is not installed", tool = tool)),
            LibraryError::Cancelled => f.write_str(&tr!("cancelled")),
        }
    }
}

impl std::error::Error for LibraryError {}

/// One audio file of the library.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sound {
    pub path: PathBuf,
    /// File name without its extension.
    pub name: String,
    pub duration: f64,
    /// Short description such as `WAV 48 kHz 24-bit stereo`.
    pub format: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub size: u64,
    pub modified: u64,
    /// Lowest and highest sample of each of [`PEAK_COLUMNS`] columns, between -1 and 1.
    pub peaks: Vec<(f32, f32)>,
    /// Why the file could not be read; the other fields are then empty.
    #[serde(default)]
    pub problem: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct IndexFile {
    version: u32,
    sounds: Vec<Sound>,
}

#[derive(Default, Serialize, Deserialize)]
struct MetaFile {
    #[serde(default)]
    favourites: BTreeSet<String>,
    #[serde(default)]
    tags: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Clone, Debug)]
pub struct LibraryConfig {
    pub folders: Vec<PathBuf>,
    /// Rebuildable cache of what the scan read.
    pub index_file: PathBuf,
    /// Tags and favourites.
    pub meta_file: PathBuf,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanReport {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub unreadable: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Name,
    Duration,
    /// Most recently modified first.
    Recent,
}

/// A search: words must all appear in the name, the folder or a tag (`tag:word` matches tags
/// only), whatever the case and accents of ASCII letters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub text: String,
    pub favourites_only: bool,
    pub tag: Option<String>,
    pub min_seconds: Option<f64>,
    pub max_seconds: Option<f64>,
    pub sort: Sort,
}

pub struct Library {
    config: LibraryConfig,
    sounds: Vec<Sound>,
    meta: MetaFile,
}

fn key(path: &Path) -> String {
    path.components().collect::<PathBuf>().to_string_lossy().into_owned()
}

fn modified_of(meta: &fs::Metadata) -> u64 {
    meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

fn write_json(path: &Path, text: &str) -> Result<(), LibraryError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| {
            LibraryError::Io(tr!("cannot create {file}: {error}", file = dir.display(), error = e))
        })?;
    }
    let partial = path.with_extension("json.part");
    fs::write(&partial, text).map_err(|e| {
        LibraryError::Io(tr!("cannot write {file}: {error}", file = partial.display(), error = e))
    })?;
    fs::rename(&partial, path)
        .map_err(|e| LibraryError::Io(tr!("cannot write {file}: {error}", file = path.display(), error = e)))
}

impl Library {
    /// Opens the library: reads the cached index and the tags, both optional.
    pub fn open(config: LibraryConfig) -> Library {
        let sounds = fs::read_to_string(&config.index_file)
            .ok()
            .and_then(|t| serde_json::from_str::<IndexFile>(&t).ok())
            .filter(|i| i.version == INDEX_VERSION)
            .map(|i| i.sounds)
            .unwrap_or_default();
        let meta = fs::read_to_string(&config.meta_file)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Library { config, sounds, meta }
    }

    pub fn sounds(&self) -> &[Sound] {
        &self.sounds
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.config.folders
    }

    pub fn get(&self, path: &Path) -> Option<&Sound> {
        self.sounds.iter().find(|s| s.path == path)
    }

    /// Reads the folders again. Files unchanged since the last scan (same size and modification
    /// time) are not read again; files that disappeared leave the index. `progress` gets
    /// `(files seen, files to look at)`.
    pub fn scan(
        &mut self,
        cancelled: &dyn Fn() -> bool,
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<ScanReport, LibraryError> {
        let mut files = Vec::new();
        for folder in &self.config.folders {
            collect(folder, 0, &mut files);
        }
        files.sort();
        files.dedup();
        let known: BTreeMap<PathBuf, Sound> = self.sounds.drain(..).map(|s| (s.path.clone(), s)).collect();
        let mut report = ScanReport::default();
        let mut sounds = Vec::with_capacity(files.len());
        let total = files.len();
        for (i, path) in files.iter().enumerate() {
            if cancelled() {
                self.sounds = known.into_values().collect();
                return Err(LibraryError::Cancelled);
            }
            progress(i, total);
            let Ok(meta) = fs::metadata(path) else { continue };
            let (size, modified) = (meta.len(), modified_of(&meta));
            match known.get(path) {
                Some(old) if old.size == size && old.modified == modified => sounds.push(old.clone()),
                old => {
                    let sound = analyse(path, size, modified);
                    if sound.problem.is_some() {
                        report.unreadable += 1;
                    }
                    if old.is_some() {
                        report.updated += 1;
                    } else {
                        report.added += 1;
                    }
                    sounds.push(sound);
                }
            }
        }
        progress(total, total);
        let kept: BTreeSet<&PathBuf> = files.iter().collect();
        report.removed = known.keys().filter(|p| !kept.contains(p)).count();
        self.sounds = sounds;
        self.save_index()?;
        Ok(report)
    }

    fn save_index(&self) -> Result<(), LibraryError> {
        let text = serde_json::to_string(&IndexFile { version: INDEX_VERSION, sounds: self.sounds.clone() })
            .map_err(|e| LibraryError::Io(e.to_string()))?;
        write_json(&self.config.index_file, &text)
    }

    fn save_meta(&self) -> Result<(), LibraryError> {
        let text = serde_json::to_string_pretty(&self.meta).map_err(|e| LibraryError::Io(e.to_string()))?;
        write_json(&self.config.meta_file, &text)
    }

    pub fn is_favourite(&self, path: &Path) -> bool {
        self.meta.favourites.contains(&key(path))
    }

    pub fn set_favourite(&mut self, path: &Path, on: bool) -> Result<(), LibraryError> {
        let changed =
            if on { self.meta.favourites.insert(key(path)) } else { self.meta.favourites.remove(&key(path)) };
        if changed { self.save_meta() } else { Ok(()) }
    }

    pub fn tags_of(&self, path: &Path) -> Vec<String> {
        self.meta.tags.get(&key(path)).map(|t| t.iter().cloned().collect()).unwrap_or_default()
    }

    /// Every tag in use, sorted.
    pub fn all_tags(&self) -> Vec<String> {
        let all: BTreeSet<&String> = self.meta.tags.values().flatten().collect();
        all.into_iter().cloned().collect()
    }

    /// Adds a tag (trimmed, lower case, no spaces around); an empty tag is ignored.
    pub fn add_tag(&mut self, path: &Path, tag: &str) -> Result<(), LibraryError> {
        let tag = tag.trim().to_lowercase();
        if tag.is_empty() {
            return Ok(());
        }
        if self.meta.tags.entry(key(path)).or_default().insert(tag) { self.save_meta() } else { Ok(()) }
    }

    pub fn remove_tag(&mut self, path: &Path, tag: &str) -> Result<(), LibraryError> {
        let tag = tag.trim().to_lowercase();
        let k = key(path);
        let Some(tags) = self.meta.tags.get_mut(&k) else { return Ok(()) };
        let changed = tags.remove(&tag);
        if tags.is_empty() {
            self.meta.tags.remove(&k);
        }
        if changed { self.save_meta() } else { Ok(()) }
    }

    pub fn search(&self, query: &Query) -> Vec<&Sound> {
        let words: Vec<String> = query.text.split_whitespace().map(str::to_lowercase).collect();
        let wanted_tag = query.tag.as_ref().map(|t| t.trim().to_lowercase());
        let mut found: Vec<&Sound> = self
            .sounds
            .iter()
            .filter(|s| !query.favourites_only || self.is_favourite(&s.path))
            .filter(|s| query.min_seconds.is_none_or(|m| s.duration >= m))
            .filter(|s| query.max_seconds.is_none_or(|m| s.duration <= m))
            .filter(|s| {
                let tags = self.tags_of(&s.path);
                wanted_tag.as_ref().is_none_or(|t| tags.contains(t))
                    && words.iter().all(|w| match w.strip_prefix("tag:") {
                        Some(tag) => tags.iter().any(|t| t.contains(tag)),
                        None => {
                            s.name.to_lowercase().contains(w)
                                || s.path
                                    .parent()
                                    .is_some_and(|p| p.to_string_lossy().to_lowercase().contains(w))
                                || tags.iter().any(|t| t.contains(w))
                        }
                    })
            })
            .collect();
        match query.sort {
            Sort::Name => found.sort_by_key(|s| s.name.to_lowercase()),
            Sort::Duration => found.sort_by(|a, b| a.duration.total_cmp(&b.duration)),
            Sort::Recent => found.sort_by_key(|s| std::cmp::Reverse(s.modified)),
        }
        found
    }

    /// The item that sends `sound` to pad `pad_index`, with the loudness step when asked.
    pub fn send_item(&self, sound: &Sound, pad_index: i32, loudness: Option<Loudness>) -> SendItem {
        SendItem {
            pad_index,
            source: sound.path.clone(),
            typed_name: String::new(),
            render: loudness.map(|l| RenderSettings { speed: Speed::NORMAL, loudness: Some(l) }),
            rerender: false,
        }
    }
}

fn collect(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.filter_map(Result::ok) {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() {
            collect(&path, depth + 1, out);
        } else if kind.is_file() && is_audio(&path) {
            out.push(path);
        }
    }
}

fn describe(codec: &str, rate: u32, channels: u16, bits: Option<u16>) -> String {
    let khz = f64::from(rate) / 1000.0;
    let layout = match channels {
        1 => "mono".to_string(),
        2 => "stereo".to_string(),
        n => format!("{n} channels"),
    };
    let depth = bits.filter(|b| *b > 0).map(|b| format!(" {b}-bit")).unwrap_or_default();
    format!("{} {khz} kHz{depth} {layout}", codec.to_uppercase())
}

fn blank(path: &Path, size: u64, modified: u64) -> Sound {
    Sound {
        path: path.to_path_buf(),
        name: path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        duration: 0.0,
        format: String::new(),
        sample_rate: 0,
        channels: 0,
        size,
        modified,
        peaks: Vec::new(),
        problem: None,
    }
}

fn analyse(path: &Path, size: u64, modified: u64) -> Sound {
    let mut sound = blank(path, size, modified);
    match read_sound(path) {
        Ok(read) => {
            sound.duration = read.duration;
            sound.format = read.format;
            sound.sample_rate = read.sample_rate;
            sound.channels = read.channels;
            sound.peaks = read.peaks;
        }
        Err(e) => sound.problem = Some(e.to_string()),
    }
    sound
}

struct Analysis {
    duration: f64,
    format: String,
    sample_rate: u32,
    channels: u16,
    peaks: Vec<(f32, f32)>,
}

fn read_sound(path: &Path) -> Result<Analysis, LibraryError> {
    if let Ok(info) = audio::info(path) {
        let wave = audio::peaks(path, PEAK_COLUMNS).map_err(|e| LibraryError::Unreadable(e.to_string()))?;
        let codec = match info.encoding {
            audio::Encoding::Pcm => "WAV",
            audio::Encoding::Float => "WAV float",
        };
        return Ok(Analysis {
            duration: info.duration(),
            format: describe(codec, info.sample_rate, info.channels, Some(info.bits_per_sample)),
            sample_rate: info.sample_rate,
            channels: info.channels,
            peaks: wave.columns,
        });
    }
    let probe = transfer::find_program("ffprobe").ok_or(LibraryError::MissingTool("ffprobe"))?;
    let output = platform::command(probe)
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| LibraryError::Io(tr!("cannot run ffprobe: {error}", error = e)))?;
    if !output.status.success() {
        return Err(LibraryError::Unreadable(tr!("this file is not an audio file ffmpeg can read")));
    }
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| LibraryError::Unreadable(tr!("ffprobe gave an answer that cannot be read")))?;
    let stream = json
        .get("streams")
        .and_then(|s| s.as_array())
        .and_then(|s| s.iter().find(|s| s.get("codec_type").and_then(|t| t.as_str()) == Some("audio")))
        .ok_or_else(|| LibraryError::Unreadable(tr!("the file has no audio")))?;
    let text = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let rate: u32 = text(stream, "sample_rate").and_then(|r| r.parse().ok()).unwrap_or(0);
    let channels =
        stream.get("channels").and_then(|c| c.as_u64()).and_then(|c| u16::try_from(c).ok()).unwrap_or(0);
    let bits = text(stream, "bits_per_raw_sample")
        .or_else(|| text(stream, "bits_per_sample"))
        .and_then(|b| b.parse::<u16>().ok());
    let duration = json
        .get("format")
        .and_then(|f| text(f, "duration"))
        .or_else(|| text(stream, "duration"))
        .and_then(|d| d.parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d >= 0.0)
        .unwrap_or(0.0);
    let codec = text(stream, "codec_name").unwrap_or_else(|| "audio".into());
    let peaks = decoded_peaks(path)?;
    Ok(Analysis {
        duration,
        format: describe(&codec, rate, channels, bits),
        sample_rate: rate,
        channels,
        peaks,
    })
}

/// Overview of a sound ffmpeg decodes (8 kHz, mono, read through a pipe).
fn decoded_peaks(path: &Path) -> Result<Vec<(f32, f32)>, LibraryError> {
    let ffmpeg = transfer::find_program("ffmpeg").ok_or(LibraryError::MissingTool("ffmpeg"))?;
    let mut child = platform::command(ffmpeg)
        .args(["-hide_banner", "-nostdin", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar", &PEAK_RATE.to_string(), "-f", "f32le", "pipe:1"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| LibraryError::Io(tr!("cannot run ffmpeg: {error}", error = e)))?;
    let mut samples: Vec<f32> = Vec::new();
    if let Some(out) = child.stdout.take() {
        let limit = u64::from(PEAK_RATE) * PEAK_SECONDS * 4;
        let mut reader = out.take(limit);
        let mut buffer = vec![0u8; 1 << 16];
        let mut carry: Vec<u8> = Vec::new();
        loop {
            let n = reader.read(&mut buffer).map_err(|e| LibraryError::Io(e.to_string()))?;
            if n == 0 {
                break;
            }
            carry.extend_from_slice(&buffer[..n]);
            let whole = carry.len() / 4 * 4;
            samples.extend(
                carry[..whole]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
            );
            carry.drain(..whole);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    if samples.is_empty() {
        return Err(LibraryError::Unreadable(tr!("the file has no audio")));
    }
    let columns = PEAK_COLUMNS.min(samples.len());
    let mut out = vec![(0f32, 0f32); columns];
    for (i, s) in samples.iter().enumerate() {
        let c = (i as u128 * columns as u128 / samples.len() as u128) as usize;
        let s = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 };
        let cell = &mut out[c.min(columns - 1)];
        cell.0 = cell.0.min(s);
        cell.1 = cell.1.max(s);
    }
    Ok(out)
}

/// What a preview plays: the part between the envelope points with its fades, at `speed`, with
/// the loudness step when asked. The same steps, in the same order, as the sound sent to a pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewSettings {
    /// Start, end of fade in, start of fade out and stop, as fractions of the file.
    pub points: [f64; 4],
    pub speed: Speed,
    pub loudness: Option<Loudness>,
}

impl Default for PreviewSettings {
    fn default() -> Self {
        PreviewSettings { points: [0.0, 0.0, 1.0, 1.0], speed: Speed::NORMAL, loudness: None }
    }
}

/// Writes the preview of `source` into `dir` and returns the file to play.
pub fn prepare_preview(
    source: &Path,
    settings: &PreviewSettings,
    dir: &Path,
) -> Result<PathBuf, LibraryError> {
    let failed =
        |e: &dyn fmt::Display| LibraryError::Io(tr!("cannot prepare the preview: {error}", error = e));
    fs::create_dir_all(dir).map_err(|e| failed(&e))?;
    let readable = audio::info(source).is_ok();
    let base = if readable {
        source.to_path_buf()
    } else {
        let converted = dir.join(PREVIEW_CONVERTED);
        transfer::render(source, &converted, None).map_err(|e| LibraryError::Unreadable(e.to_string()))?;
        converted
    };
    let process = !settings.speed.is_normal() || settings.loudness.is_some();
    let cut = dir.join(if process { PREVIEW_CUT } else { PREVIEW_FILE });
    match audio::write_section(&base, settings.points, &cut) {
        Ok(0) => {
            return Err(LibraryError::Unreadable(tr!(
                "start and stop are at the same place: nothing to play"
            )));
        }
        Ok(_) => {}
        Err(e) => return Err(failed(&e)),
    }
    if !process {
        return Ok(cut);
    }
    let output = dir.join(PREVIEW_FILE);
    let render = RenderSettings { speed: settings.speed, loudness: settings.loudness };
    transfer::render_with(&cut, &output, &render).map_err(|e| LibraryError::Unreadable(e.to_string()))?;
    Ok(output)
}

/// The program that plays previews, when there is one.
pub fn player() -> Option<PathBuf> {
    crate::platform::player()
}

/// Starts playing `file`; the caller stops it with `kill`.
pub fn play(program: &Path, file: &Path) -> io::Result<Child> {
    crate::pages::trim::preview_command(program, file).spawn()
}
