//! Local copies of pad sounds, so that the pad editor can draw them.
//!
//! `index.json` in the cache folder maps a pad index to the local audio file of the sound that pad
//! plays: the converted file sent by OpenStentor, the source itself when it needed no conversion,
//! or a copy read from the console. An entry is trusted only while the pad still points at the
//! same `padFilePath` and the local file still has the recorded size.
//!
//! Once the speed of a pad sound has been changed, the entry also names the original sound,
//! kept in `pad-N.original.wav`, so that every new speed is rendered from it rather than from an
//! earlier rendering.

use openstentor_i18n::tr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::transfer::{self, Error, Loudness, RenderSettings, Speed};

pub const INDEX_FILE: &str = "index.json";

/// A pad sound rendered at another speed.
#[derive(Clone, Debug, PartialEq)]
pub struct Rendering {
    /// Local copy of the sound as it was before any speed change.
    pub original: PathBuf,
    /// Speed of `audio` relative to `original`.
    pub speed: Speed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Local audio file.
    pub audio: PathBuf,
    /// Name of the file the sound came from.
    pub source_name: String,
    /// Size of `audio` in bytes when recorded.
    pub size: u64,
    /// `padFilePath` of the pad when recorded.
    pub file_path: String,
    /// Set once the speed of the sound has been changed.
    pub rendering: Option<Rendering>,
    /// Loudness normalisation applied to `audio`, a step of the same pipeline as the speed.
    pub loudness: Option<Loudness>,
}

impl Entry {
    /// Speed of `audio` relative to the original sound.
    pub fn speed(&self) -> Speed {
        self.rendering.as_ref().map_or(Speed::NORMAL, |r| r.speed)
    }

    /// The steps `audio` went through since the original sound.
    pub fn settings(&self) -> RenderSettings {
        RenderSettings { speed: self.speed(), loudness: self.loudness }
    }

    /// The sound to render a new speed from: the original when known, never an earlier
    /// rendering.
    pub fn speed_source(&self) -> &Path {
        self.rendering.as_ref().map_or(self.audio.as_path(), |r| r.original.as_path())
    }
}

/// Local file holding the sound of pad `pad_index` (`pad-N.wav`, `N` = index + 1).
pub fn pad_file(dir: &Path, pad_index: i32) -> PathBuf {
    dir.join(format!("pad-{}.wav", i64::from(pad_index) + 1))
}

/// Local copy of the original sound of pad `pad_index`, made the first time its speed changes.
pub fn original_file(dir: &Path, pad_index: i32) -> PathBuf {
    dir.join(format!("pad-{}.original.wav", i64::from(pad_index) + 1))
}

/// File a new speed of pad `pad_index` is rendered to: one of two files, never `current`, so that
/// a failed rendering leaves the sound the pad plays untouched.
pub fn speed_file(dir: &Path, pad_index: i32, current: &Path) -> PathBuf {
    let n = i64::from(pad_index) + 1;
    let first = dir.join(format!("pad-{n}.speed-a.wav"));
    if first == current { dir.join(format!("pad-{n}.speed-b.wav")) } else { first }
}

fn read_index(dir: &Path) -> Map<String, Value> {
    fs::read_to_string(dir.join(INDEX_FILE))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| v.get("pads").and_then(Value::as_object).cloned())
        .unwrap_or_default()
}

fn rendering(value: &Value) -> Option<Rendering> {
    let original = value.get("original")?.as_str().filter(|s| !s.is_empty())?;
    let factor = value.get("speed").and_then(Value::as_f64).unwrap_or(1.0);
    let keep_pitch = value.get("keep_pitch").and_then(Value::as_bool).unwrap_or(true);
    Some(Rendering { original: PathBuf::from(original), speed: Speed::new(factor, keep_pitch) })
}

fn entry(value: &Value) -> Option<Entry> {
    Some(Entry {
        audio: PathBuf::from(value.get("audio")?.as_str()?),
        source_name: value.get("source_name").and_then(Value::as_str).unwrap_or_default().to_string(),
        size: value.get("size")?.as_u64()?,
        file_path: value.get("file_path")?.as_str()?.to_string(),
        rendering: rendering(value),
        loudness: value.get("loudness_target").and_then(Value::as_f64).map(|target| {
            Loudness::new(target, value.get("loudness_peak").and_then(Value::as_f64).unwrap_or(f64::NAN))
        }),
    })
}

/// The recorded entry of a pad, whether still valid or not.
pub fn lookup(dir: &Path, pad_index: i32) -> Option<Entry> {
    read_index(dir).get(&pad_index.to_string()).and_then(entry)
}

/// The local audio of a pad that plays `file_path`, if it is known and unchanged.
pub fn find(dir: &Path, pad_index: i32, file_path: &str) -> Option<PathBuf> {
    let e = lookup(dir, pad_index)?;
    let size = fs::metadata(&e.audio).ok().filter(|m| m.is_file())?.len();
    (!file_path.is_empty() && e.file_path == file_path && e.size == size).then_some(e.audio)
}

/// Records the local audio of a pad; the index file is rewritten in place.
pub fn record(
    dir: &Path,
    pad_index: i32,
    audio: &Path,
    source_name: &str,
    file_path: &str,
) -> io::Result<()> {
    record_rendered(dir, pad_index, audio, source_name, file_path, None)
}

/// Like [`record`], for a sound rendered at another speed from an original.
pub fn record_rendered(
    dir: &Path,
    pad_index: i32,
    audio: &Path,
    source_name: &str,
    file_path: &str,
    rendering: Option<&Rendering>,
) -> io::Result<()> {
    record_pipeline(dir, pad_index, audio, source_name, file_path, rendering, None)
}

/// Like [`record_rendered`], also noting the loudness normalisation the sound went through.
pub fn record_pipeline(
    dir: &Path,
    pad_index: i32,
    audio: &Path,
    source_name: &str,
    file_path: &str,
    rendering: Option<&Rendering>,
    loudness: Option<Loudness>,
) -> io::Result<()> {
    let size = fs::metadata(audio)?.len();
    fs::create_dir_all(dir)?;
    let mut pads = read_index(dir);
    let mut value = json!({
        "audio": audio.to_string_lossy(),
        "source_name": source_name,
        "size": size,
        "file_path": file_path,
    });
    if let (Some(r), Some(fields)) = (rendering, value.as_object_mut()) {
        fields.insert("original".into(), json!(r.original.to_string_lossy()));
        fields.insert("speed".into(), json!(r.speed.factor));
        fields.insert("keep_pitch".into(), json!(r.speed.keep_pitch));
    }
    if let (Some(l), Some(fields)) = (loudness, value.as_object_mut()) {
        fields.insert("loudness_target".into(), json!(l.target_lufs));
        fields.insert("loudness_peak".into(), json!(l.true_peak_db));
    }
    pads.insert(pad_index.to_string(), value);
    let text = serde_json::to_string_pretty(&json!({ "pads": pads })).map_err(io::Error::other)?;
    fs::write(dir.join(INDEX_FILE), text)
}

/// The original sound of `entry`, copied to [`original_file`] the first time. Fails when the
/// sound has been rendered at another speed and its original is gone.
pub fn keep_original(dir: &Path, pad_index: i32, entry: &Entry) -> Result<PathBuf, Error> {
    let source = entry.speed_source();
    if !source.is_file() {
        return Err(Error::Io(tr!(
            "the original sound ({file}) is no longer on this computer: load the waveform from the console \
             again or assign the sound file again",
            file = source.display()
        )));
    }
    let target = original_file(dir, pad_index);
    if source == target {
        return Ok(target);
    }
    fs::create_dir_all(dir)
        .map_err(|e| Error::Io(tr!("cannot create {file}: {error}", file = dir.display(), error = e)))?;
    fs::copy(source, &target).map_err(|e| {
        Error::Io(tr!(
            "cannot copy {source} to {target}: {error}",
            source = source.display(),
            target = target.display(),
            error = e
        ))
    })?;
    Ok(target)
}

/// A pad sound ready to be sent after a render.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeedRender {
    pub audio: PathBuf,
    pub source_name: String,
    pub rendering: Rendering,
    pub loudness: Option<Loudness>,
}

fn render_from(
    dir: &Path,
    pad_index: i32,
    original: PathBuf,
    current: &Path,
    source_name: String,
    settings: RenderSettings,
) -> Result<SpeedRender, Error> {
    let in_console_format =
        transfer::wav_format(&original).ok().flatten().is_some_and(|f| f.is_console_format());
    let audio = if settings.is_identity() && in_console_format {
        original.clone()
    } else {
        let output = speed_file(dir, pad_index, current);
        transfer::render_with(&original, &output, &settings)?;
        output
    };
    Ok(SpeedRender {
        audio,
        source_name,
        rendering: Rendering { original, speed: settings.speed },
        loudness: settings.loudness,
    })
}

/// Renders the sound of pad `pad_index` through `settings`, always from the original sound. With
/// no step at all the original itself is used when it is already in the console format.
pub fn render_settings(dir: &Path, pad_index: i32, settings: RenderSettings) -> Result<SpeedRender, Error> {
    let entry = lookup(dir, pad_index)
        .ok_or_else(|| Error::Io(tr!("there is no copy of this pad's sound on this computer").into()))?;
    let original = keep_original(dir, pad_index, &entry)?;
    render_from(dir, pad_index, original, &entry.audio, entry.source_name, settings)
}

/// Renders the sound of pad `pad_index` at `speed`, always from the original sound, keeping
/// the loudness normalisation it already has.
pub fn render_speed(dir: &Path, pad_index: i32, speed: Speed) -> Result<SpeedRender, Error> {
    let loudness = lookup(dir, pad_index).and_then(|e| e.loudness);
    render_settings(dir, pad_index, RenderSettings { speed, loudness })
}

/// Prepares a new sound file for pad `pad_index` through `settings`: the file converted to the
/// console format becomes the pad's original, and what is sent is rendered from it.
pub fn render_new(
    dir: &Path,
    pad_index: i32,
    source: &Path,
    settings: RenderSettings,
) -> Result<SpeedRender, Error> {
    let prepared = transfer::prepare_audio(source, dir, pad_index)?;
    fs::create_dir_all(dir)
        .map_err(|e| Error::Io(tr!("cannot create {file}: {error}", file = dir.display(), error = e)))?;
    let original = original_file(dir, pad_index);
    if prepared != original {
        fs::copy(&prepared, &original).map_err(|e| {
            Error::Io(tr!(
                "cannot copy {prepared} to {original}: {error}",
                prepared = prepared.display(),
                original = original.display(),
                error = e
            ))
        })?;
    }
    let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    render_from(dir, pad_index, original, &pad_file(dir, pad_index), name, settings)
}

/// Copies the pad file `console_path` from the volume mounted at `root` to `pad_file(dir, …)`,
/// overwriting the previous copy. The volume is only read.
pub fn copy_from_volume(
    root: &Path,
    console_path: &str,
    dir: &Path,
    pad_index: i32,
) -> Result<PathBuf, Error> {
    let source = transfer::volume_file(root, console_path).ok_or_else(|| {
        Error::InvalidPad(tr!(
            "{console_path} is not in the console's pad storage",
            console_path = console_path
        ))
    })?;
    if !source.is_file() {
        return Err(Error::Io(tr!("{file} was not found on the console's storage", file = source.display())));
    }
    fs::create_dir_all(dir)
        .map_err(|e| Error::Io(tr!("cannot create {file}: {error}", file = dir.display(), error = e)))?;
    let target = pad_file(dir, pad_index);
    let expected = fs::metadata(&source)
        .map_err(|e| Error::Io(tr!("cannot read {file}: {error}", file = source.display(), error = e)))?;
    let copied = fs::copy(&source, &target).map_err(|e| {
        Error::Io(tr!(
            "cannot copy {source} to {target}: {error}",
            source = source.display(),
            target = target.display(),
            error = e
        ))
    })?;
    if copied != expected.len() {
        return Err(Error::Io(tr!(
            "{file} is incomplete ({copied} of {count} bytes)",
            file = target.display(),
            copied = copied,
            count = expected.len()
        )));
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_trusted_only_while_unchanged() {
        let dir = tempfile::tempdir().expect("temp dir");
        let audio = pad_file(dir.path(), 4);
        assert!(audio.ends_with("pad-5.wav"));
        fs::write(&audio, [1u8; 10]).expect("write");
        let path = "/Application/emmc-data/pads/5/a.wav";
        record(dir.path(), 4, &audio, "a.mp3", path).expect("record");
        record(dir.path(), 7, &audio, "b.wav", "/Application/emmc-data/pads/8/b.wav").expect("record");
        assert_eq!(find(dir.path(), 4, path), Some(audio.clone()));
        assert_eq!(lookup(dir.path(), 4).map(|e| (e.source_name, e.size)), Some(("a.mp3".into(), 10)));
        assert_eq!(find(dir.path(), 4, "/Application/emmc-data/pads/5/other.wav"), None);
        assert_eq!(find(dir.path(), 3, path), None);
        fs::write(&audio, [1u8; 12]).expect("rewrite");
        assert_eq!(find(dir.path(), 4, path), None);
        fs::write(dir.path().join(INDEX_FILE), "not json").expect("write");
        assert_eq!(find(dir.path(), 7, "/Application/emmc-data/pads/8/b.wav"), None);
    }

    #[test]
    fn index_files_without_speed_fields_still_load() {
        let dir = tempfile::tempdir().expect("temp dir");
        let old = r#"{
  "pads": {
    "16": {
      "audio": "/home/user/.cache/openstentor/converted/pad-17.wav",
      "file_path": "/Application/emmc-data/pads/17/Jingle.wav",
      "size": 1234,
      "source_name": "jingle.mp3"
    }
  }
}"#;
        fs::write(dir.path().join(INDEX_FILE), old).expect("write");
        let e = lookup(dir.path(), 16).expect("entry");
        assert_eq!(e.audio, PathBuf::from("/home/user/.cache/openstentor/converted/pad-17.wav"));
        assert_eq!((e.size, e.source_name.as_str()), (1234, "jingle.mp3"));
        assert_eq!(e.rendering, None);
        assert_eq!(e.speed(), Speed::NORMAL);
        assert_eq!(e.speed_source(), e.audio.as_path());

        let audio = pad_file(dir.path(), 3);
        fs::write(&audio, [0u8; 8]).expect("write");
        record(dir.path(), 3, &audio, "a.wav", "/x").expect("record");
        assert!(lookup(dir.path(), 16).is_some(), "other entries are kept");
        let rendering = Rendering { original: original_file(dir.path(), 3), speed: Speed::new(1.5, false) };
        record_rendered(dir.path(), 3, &audio, "a.wav", "/x", Some(&rendering)).expect("record");
        let e = lookup(dir.path(), 3).expect("entry");
        assert_eq!(e.rendering, Some(rendering));
        assert_eq!(e.speed(), Speed::new(1.5, false));
    }

    #[test]
    fn new_speeds_are_rendered_from_the_original() {
        let dir = tempfile::tempdir().expect("temp dir");
        let d = dir.path();
        let first = pad_file(d, 0);
        fs::write(&first, b"original").expect("write");
        let mut entry = Entry {
            loudness: None,
            audio: first.clone(),
            source_name: "a.wav".into(),
            size: 8,
            file_path: "/p".into(),
            rendering: None,
        };
        assert_eq!(entry.speed_source(), first.as_path());
        let kept = keep_original(d, 0, &entry).expect("keep");
        assert_eq!(kept, original_file(d, 0));
        assert!(kept.ends_with("pad-1.original.wav"));
        assert_eq!(fs::read(&kept).expect("read"), b"original");

        let rendered = speed_file(d, 0, &first);
        assert!(rendered.ends_with("pad-1.speed-a.wav"));
        fs::write(&rendered, b"fast").expect("write");
        entry.audio = rendered.clone();
        entry.rendering = Some(Rendering { original: kept.clone(), speed: Speed::new(1.5, true) });
        assert_eq!(entry.speed_source(), kept.as_path());
        assert!(speed_file(d, 0, &rendered).ends_with("pad-1.speed-b.wav"));
        assert_eq!(speed_file(d, 0, &speed_file(d, 0, &rendered)), rendered);

        fs::write(&first, b"other").expect("write");
        assert_eq!(keep_original(d, 0, &entry).expect("keep"), kept);
        assert_eq!(fs::read(&kept).expect("read"), b"original", "the original is not replaced");

        entry.rendering = Some(Rendering { original: d.join("gone.wav"), speed: Speed::new(1.5, true) });
        assert!(keep_original(d, 0, &entry).is_err(), "a rendering is never taken for the original");
    }

    #[test]
    fn the_normal_speed_sends_the_original_back() {
        let dir = tempfile::tempdir().expect("temp dir");
        let d = dir.path();
        let first = pad_file(d, 2);
        let mut bytes = transfer::wav_header(12).to_vec();
        bytes.extend_from_slice(&[0; 12]);
        fs::write(&first, &bytes).expect("write");
        record(d, 2, &first, "b.mp3", "/p").expect("record");
        let render = render_speed(d, 2, Speed::NORMAL).expect("render");
        assert_eq!(render.audio, original_file(d, 2));
        assert_eq!(render.rendering, Rendering { original: original_file(d, 2), speed: Speed::NORMAL });
        assert_eq!(render.source_name, "b.mp3");
        assert_eq!(fs::read(&render.audio).expect("read"), bytes);
        assert!(render_speed(d, 5, Speed::NORMAL).is_err());
    }

    #[test]
    fn files_are_copied_from_the_volume_without_touching_it() {
        let volume = tempfile::tempdir().expect("temp dir");
        let cache = tempfile::tempdir().expect("temp dir");
        let pad_dir = volume.path().join("pads/3");
        fs::create_dir_all(&pad_dir).expect("mkdir");
        fs::write(pad_dir.join("x.wav"), b"sound").expect("write");
        let copied = copy_from_volume(volume.path(), "/Application/emmc-data/pads/3/x.wav", cache.path(), 2)
            .expect("copy");
        assert_eq!(copied, pad_file(cache.path(), 2));
        assert_eq!(fs::read(&copied).expect("read"), b"sound");
        assert_eq!(fs::read(pad_dir.join("x.wav")).expect("read"), b"sound");
        assert_eq!(fs::read_dir(&pad_dir).expect("list").count(), 1);
        assert!(
            copy_from_volume(volume.path(), "/Application/emmc-data/pads/3/y.wav", cache.path(), 2).is_err()
        );
        assert!(copy_from_volume(volume.path(), "/elsewhere/x.wav", cache.path(), 2).is_err());
    }
}
