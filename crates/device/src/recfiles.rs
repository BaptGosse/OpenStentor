//! Recordings as files on this computer: the tracks of a recording folder, readable names, and
//! conversion with ffmpeg.
//!
//! The layout of a recording on the console's card is not published: every WAV file found in a
//! recording folder, at most three levels down, is a track. The stereo mix is the one named like
//! one (`Stereo Mix.wav`); a file with more than two channels is listed as it is.

use openstentor_i18n::{tr, tr_noop};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::audio;
use crate::transfer::Error;

const MAX_DEPTH: usize = 3;
const MAX_NAME: usize = 80;

/// One audio file of a recording.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// Path inside the recording folder, `/`-separated.
    pub relative: String,
    /// Name to show: the file name without its extension.
    pub title: String,
    pub size: u64,
    pub channels: u16,
    pub sample_rate: u32,
    pub bits: u16,
    pub duration_s: f64,
    pub is_mix: bool,
}

impl Track {
    /// A track with one or two channels, which a player can play as it is.
    pub fn playable(&self) -> bool {
        (1..=2).contains(&self.channels)
    }
}

fn is_wav(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"))
}

fn stem(name: &str) -> String {
    Path::new(name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Whether a file name is the stereo mix of a recording.
pub fn is_mix_name(name: &str) -> bool {
    let s = stem(name).to_ascii_lowercase();
    s == "mix" || s.ends_with(" mix") || s.starts_with("mix ") || s.contains("main mix")
}

fn walk(base: &Path, prefix: &str, depth: usize, out: &mut Vec<Track>) {
    let Ok(entries) = fs::read_dir(base.join(prefix)) else { return };
    for entry in entries.filter_map(Result::ok) {
        let Some(name) = entry.file_name().to_str().map(str::to_string) else { continue };
        if name.starts_with('.') {
            continue;
        }
        let relative = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() && depth < MAX_DEPTH {
            walk(base, &relative, depth + 1, out);
        } else if kind.is_file() && is_wav(&name) {
            let path = base.join(&relative);
            let Ok(info) = audio::info(&path) else { continue };
            out.push(Track {
                title: stem(&name),
                size: entry.metadata().map_or(0, |m| m.len()),
                channels: info.channels,
                sample_rate: info.sample_rate,
                bits: info.bits_per_sample,
                duration_s: info.duration(),
                is_mix: is_mix_name(&name),
                relative,
            });
        }
    }
}

/// The audio files of a recording folder, the stereo mix first, then by path.
pub fn scan_tracks(dir: &Path) -> Vec<Track> {
    let mut out = Vec::new();
    walk(dir, "", 1, &mut out);
    out.sort_by(|a, b| b.is_mix.cmp(&a.is_mix).then_with(|| a.relative.cmp(&b.relative)));
    out
}

/// Turns a title into a file name that every file system accepts: no separators or reserved
/// characters, no leading or trailing dot or space, at most 80 characters.
pub fn safe_name(text: &str) -> String {
    let cleaned: String =
        text.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let joined = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed: String = joined.chars().take(MAX_NAME).collect();
    let trimmed = trimmed.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if trimmed.is_empty() { "Recording".to_string() } else { trimmed.to_string() }
}

/// A name that does not exist yet in `dir`: `name`, then `name (2)`, `name (3)`.
pub fn free_name(dir: &Path, name: &str, extension: Option<&str>) -> String {
    let with = |n: &str| match extension {
        Some(e) => format!("{n}.{e}"),
        None => n.to_string(),
    };
    if !dir.join(with(name)).exists() {
        return with(name);
    }
    (2..1000)
        .map(|i| with(&format!("{name} ({i})")))
        .find(|candidate| !dir.join(candidate).exists())
        .unwrap_or_else(|| with(&format!("{name} (copy)")))
}

/// Output formats of an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Wav,
    Flac,
    Mp3,
    Aac,
    Opus,
}

impl Format {
    pub const ALL: [Format; 5] = [Format::Wav, Format::Flac, Format::Mp3, Format::Aac, Format::Opus];

    pub fn label(self) -> &'static str {
        match self {
            Format::Wav => "WAV",
            Format::Flac => "FLAC",
            Format::Mp3 => "MP3",
            Format::Aac => "AAC",
            Format::Opus => "Opus",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Format::Wav => "wav",
            Format::Flac => "flac",
            Format::Mp3 => "mp3",
            Format::Aac => "m4a",
            Format::Opus => "opus",
        }
    }

    /// The ffmpeg encoder, `None` for WAV which is copied as it is.
    fn encoder(self) -> Option<&'static str> {
        match self {
            Format::Wav => None,
            Format::Flac => Some("flac"),
            Format::Mp3 => Some("libmp3lame"),
            Format::Aac => Some("aac"),
            Format::Opus => Some("libopus"),
        }
    }

    pub fn codec_args(self) -> &'static [&'static str] {
        match self {
            Format::Wav => &["-c:a", "pcm_s24le"],
            Format::Flac => &["-c:a", "flac"],
            Format::Mp3 => &["-c:a", "libmp3lame", "-q:a", "2"],
            Format::Aac => &["-c:a", "aac", "-b:a", "192k"],
            Format::Opus => &["-c:a", "libopus", "-b:a", "128k"],
        }
    }
}

/// The formats a `ffmpeg -encoders` listing can produce. WAV is always there.
pub fn formats_in(encoders: &str) -> Vec<Format> {
    Format::ALL
        .into_iter()
        .filter(|f| {
            f.encoder().is_none_or(|e| encoders.lines().any(|l| l.split_whitespace().nth(1) == Some(e)))
        })
        .collect()
}

/// The formats this computer's ffmpeg can write; only WAV without ffmpeg.
pub fn available_formats(ffmpeg: Option<&Path>) -> Vec<Format> {
    let Some(ffmpeg) = ffmpeg else { return vec![Format::Wav] };
    let listing = Command::new(ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .stdin(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    formats_in(&listing)
}

/// ffmpeg arguments that write `inputs` to `output` in `format`. With `mix`, the inputs are summed
/// into one stereo file. An existing `output` is never replaced.
pub fn export_args(inputs: &[PathBuf], output: &Path, format: Format, mix: bool) -> Vec<OsString> {
    let mut args: Vec<OsString> =
        ["-hide_banner", "-loglevel", "error", "-nostdin", "-n"].iter().map(OsString::from).collect();
    for input in inputs {
        args.push("-i".into());
        args.push(input.into());
    }
    if mix && inputs.len() > 1 {
        let labels: String = (0..inputs.len()).map(|i| format!("[a{i}]")).collect();
        let prepare: String =
            (0..inputs.len()).map(|i| format!("[{i}:a]aformat=channel_layouts=stereo[a{i}];")).collect();
        let graph =
            format!("{prepare}{labels}amix=inputs={}:normalize=0,alimiter=limit=0.95[out]", inputs.len());
        args.extend(["-filter_complex", &graph, "-map", "[out]"].map(OsString::from));
    } else {
        args.extend(["-map", "0:a"].map(OsString::from));
    }
    args.push("-vn".into());
    args.extend(format.codec_args().iter().map(OsString::from));
    args.push(output.into());
    args
}

/// Writes `inputs` to `output`. One WAV to WAV is a plain copy and needs no ffmpeg.
pub fn export(
    ffmpeg: Option<&Path>,
    inputs: &[PathBuf],
    output: &Path,
    format: Format,
    mix: bool,
) -> Result<(), Error> {
    if inputs.is_empty() {
        return Err(Error::Refused(tr!("there is nothing to export").into()));
    }
    if output.exists() {
        return Err(Error::Refused(tr!("{file} already exists", file = output.display())));
    }
    if format == Format::Wav && inputs.len() == 1 {
        fs::copy(&inputs[0], output).map(|_| ()).map_err(|e| {
            Error::Io(tr!("cannot write {file}: {error}", file = output.display(), error = e))
        })?;
        return Ok(());
    }
    let ffmpeg = ffmpeg.ok_or(Error::MissingTool {
        tool: "ffmpeg",
        why: tr_noop!("it converts recordings to MP3, AAC, FLAC and Opus and mixes tracks (Fedora: sudo dnf install ffmpeg-free)"),
    })?;
    let result = Command::new(ffmpeg)
        .args(export_args(inputs, output, format, mix))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Error::Command(tr!("cannot run ffmpeg: {error}", error = e)))?;
    if result.status.success() && output.is_file() {
        Ok(())
    } else {
        Err(Error::Conversion(String::from_utf8_lossy(&result.stderr).trim().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::demo_sound;

    #[test]
    fn names_are_safe_on_every_file_system() {
        assert_eq!(safe_name("Intro: part 1/2?"), "Intro part 1 2");
        assert_eq!(safe_name("  ..hidden.. "), "hidden");
        assert_eq!(safe_name("***"), "Recording");
        assert_eq!(safe_name(&"é".repeat(200)).chars().count(), MAX_NAME);
        assert_eq!(safe_name("Épisode 4"), "Épisode 4");
    }

    #[test]
    fn existing_names_are_never_reused() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert_eq!(free_name(dir.path(), "a", Some("wav")), "a.wav");
        fs::write(dir.path().join("a.wav"), b"x").expect("file");
        assert_eq!(free_name(dir.path(), "a", Some("wav")), "a (2).wav");
        fs::write(dir.path().join("a (2).wav"), b"x").expect("file");
        assert_eq!(free_name(dir.path(), "a", Some("wav")), "a (3).wav");
        fs::create_dir(dir.path().join("d")).expect("dir");
        assert_eq!(free_name(dir.path(), "d", None), "d (2)");
    }

    #[test]
    fn tracks_are_every_wav_with_the_mix_first() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::create_dir(dir.path().join("Multitrack")).expect("dir");
        for rel in ["Multitrack/Mic 1.wav", "Stereo Mix.wav", "Multitrack/Mic 2.WAV"] {
            fs::write(dir.path().join(rel), demo_sound(3)).expect("wav");
        }
        fs::write(dir.path().join("notes.txt"), "x").expect("text");
        fs::write(dir.path().join("broken.wav"), "not a wav").expect("broken");
        fs::write(dir.path().join(".hidden.wav"), demo_sound(1)).expect("hidden");
        let tracks = scan_tracks(dir.path());
        let names: Vec<&str> = tracks.iter().map(|t| t.relative.as_str()).collect();
        assert_eq!(names, ["Stereo Mix.wav", "Multitrack/Mic 1.wav", "Multitrack/Mic 2.WAV"]);
        assert!(tracks[0].is_mix && !tracks[1].is_mix);
        assert_eq!((tracks[0].channels, tracks[0].title.as_str()), (2, "Stereo Mix"));
        assert!(tracks[0].duration_s > 1.0 && tracks[0].playable());
    }

    #[test]
    fn mixes_are_recognised_by_name() {
        assert!(is_mix_name("Stereo Mix.wav"));
        assert!(is_mix_name("Main mix.wav"));
        assert!(!is_mix_name("Mic 1.wav"));
        assert!(!is_mix_name("Mixer 3.wav"));
    }

    #[test]
    fn encoders_decide_the_formats() {
        let listing = " A....D flac                 FLAC\n A....D libmp3lame           libmp3lame MP3\n A....D aac AAC\n";
        assert_eq!(formats_in(listing), [Format::Wav, Format::Flac, Format::Mp3, Format::Aac]);
        assert_eq!(formats_in(""), [Format::Wav]);
        assert_eq!(available_formats(None), [Format::Wav]);
    }

    #[test]
    fn ffmpeg_never_overwrites_and_mixes_in_one_graph() {
        let single = export_args(&["/a.wav".into()], Path::new("/o.flac"), Format::Flac, false);
        let single: Vec<&str> = single.iter().filter_map(|a| a.to_str()).collect();
        assert!(single.contains(&"-n") && !single.contains(&"-y"));
        assert!(single.windows(2).any(|w| w == ["-c:a", "flac"]));
        let mixed = export_args(&["/a.wav".into(), "/b.wav".into()], Path::new("/o.mp3"), Format::Mp3, true);
        let mixed: Vec<&str> = mixed.iter().filter_map(|a| a.to_str()).collect();
        let graph = mixed[mixed.iter().position(|a| *a == "-filter_complex").expect("graph") + 1];
        assert!(graph.contains("amix=inputs=2:normalize=0") && graph.contains("[0:a]aformat"));
    }

    #[test]
    fn a_wav_is_copied_without_ffmpeg_and_the_target_is_kept() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (a, out) = (dir.path().join("a.wav"), dir.path().join("out.wav"));
        fs::write(&a, demo_sound(2)).expect("wav");
        export(None, std::slice::from_ref(&a), &out, Format::Wav, false).expect("copy");
        assert_eq!(fs::read(&a).expect("a"), fs::read(&out).expect("out"));
        assert!(matches!(export(None, &[a.clone()], &out, Format::Wav, false), Err(Error::Refused(_))));
        let other = dir.path().join("o.mp3");
        assert!(matches!(export(None, &[a], &other, Format::Mp3, false), Err(Error::MissingTool { .. })));
    }

    #[test]
    fn ffmpeg_converts_a_track_to_flac() {
        let Some(ffmpeg) = crate::transfer::find_program("ffmpeg") else {
            eprintln!("ffmpeg is not installed: skipped");
            return;
        };
        if !available_formats(Some(&ffmpeg)).contains(&Format::Flac) {
            return;
        }
        let dir = tempfile::tempdir().expect("temp dir");
        let (a, out) = (dir.path().join("a.wav"), dir.path().join("a.flac"));
        fs::write(&a, demo_sound(4)).expect("wav");
        export(Some(&ffmpeg), &[a], &out, Format::Flac, false).expect("convert");
        assert!(fs::metadata(&out).expect("output").len() > 1000);
    }
}
