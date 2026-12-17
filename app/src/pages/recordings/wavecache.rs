//! The waveform of a recording file, computed once and kept in the cache folder: reading a long
//! file to draw it is slow, and the same file is opened again and again.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use openstentor_device::audio::Waveform;
use serde::{Deserialize, Serialize};

/// Bumped when the picture drawn from the columns changes meaning.
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Stored {
    version: u32,
    sample_rate: u32,
    channels: u16,
    frames: u64,
    columns: Vec<(f32, f32)>,
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// The cache file of the sound kept in `files`: its name follows the place, size and date of each
/// of them, so that a sound that changed is read again.
pub fn entry(cache: &Path, files: &[PathBuf]) -> Option<PathBuf> {
    let mut identity = Vec::with_capacity(files.len());
    for path in files {
        let meta = fs::metadata(path).ok()?;
        let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        identity.push(format!("{}|{}|{modified}", path.display(), meta.len()));
    }
    Some(cache.join(format!("{:016x}.json", fnv(identity.join("\n").as_bytes()))))
}

pub fn load(cache: &Path, files: &[PathBuf]) -> Option<Waveform> {
    let text = fs::read_to_string(entry(cache, files)?).ok()?;
    let stored: Stored = serde_json::from_str(&text).ok()?;
    (stored.version == VERSION && !stored.columns.is_empty()).then_some(Waveform {
        sample_rate: stored.sample_rate,
        channels: stored.channels,
        frames: stored.frames,
        columns: stored.columns,
    })
}

/// Keeps `wave`; a cache that cannot be written is not a failure.
pub fn store(cache: &Path, files: &[PathBuf], wave: &Waveform) {
    let Some(file) = entry(cache, files) else { return };
    let stored = Stored {
        version: VERSION,
        sample_rate: wave.sample_rate,
        channels: wave.channels,
        frames: wave.frames,
        columns: wave
            .columns
            .iter()
            .map(|(l, h)| ((l * 1000.0).round() / 1000.0, (h * 1000.0).round() / 1000.0))
            .collect(),
    };
    let Ok(text) = serde_json::to_string(&stored) else { return };
    if fs::create_dir_all(cache).is_err() {
        return;
    }
    let partial = file.with_extension("new");
    if fs::write(&partial, text).is_ok() {
        let _ = fs::rename(&partial, &file);
    }
}

/// The waveform of the sound kept in `files`: from the cache, or read now and kept.
pub fn peaks(cache: Option<&Path>, files: &[PathBuf], columns: usize) -> std::io::Result<Waveform> {
    if let Some(found) = cache.and_then(|c| load(c, files)) {
        return Ok(found);
    }
    let wave = openstentor_device::audio::peaks_joined(files, columns)?;
    if let Some(cache) = cache {
        store(cache, files, &wave);
    }
    Ok(wave)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::simulator::demo_recording;

    #[test]
    fn a_waveform_is_read_once_then_found_in_the_cache() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (cache, wav) = (dir.path().join("cache"), [dir.path().join("a.wav")]);
        fs::write(&wav[0], demo_recording(2, 1.0, 4)).expect("wav");
        assert!(load(&cache, &wav).is_none());
        let first = peaks(Some(&cache), &wav, 100).expect("peaks");
        assert!(entry(&cache, &wav).expect("entry").is_file());
        let again = load(&cache, &wav).expect("cached");
        assert_eq!((again.frames, again.columns.len()), (first.frames, first.columns.len()));
        assert!((again.columns[10].1 - first.columns[10].1).abs() < 0.001);
    }

    #[test]
    fn a_file_that_changed_is_not_taken_for_the_one_that_was_cached() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (cache, wav) = (dir.path().join("cache"), [dir.path().join("a.wav")]);
        fs::write(&wav[0], demo_recording(2, 1.0, 4)).expect("wav");
        peaks(Some(&cache), &wav, 100).expect("peaks");
        fs::write(&wav[0], demo_recording(2, 2.0, 4)).expect("longer");
        assert!(load(&cache, &wav).is_none());
        assert!(peaks(None, &[dir.path().join("missing.wav")], 10).is_err());
    }

    #[test]
    fn a_sound_that_goes_on_in_a_second_file_is_another_entry() {
        let dir = tempfile::tempdir().expect("temp dir");
        let cache = dir.path().join("cache");
        let files = [dir.path().join("a.wav"), dir.path().join("a part 2.wav")];
        for file in &files {
            fs::write(file, demo_recording(2, 1.0, 4)).expect("wav");
        }
        let first = peaks(Some(&cache), &files[..1], 100).expect("peaks");
        assert!(load(&cache, &files).is_none());
        let both = peaks(Some(&cache), &files, 100).expect("peaks");
        assert_eq!(both.frames, 2 * first.frames);
        assert_eq!(load(&cache, &files).map(|w| w.frames), Some(both.frames));
        fs::write(&files[1], demo_recording(2, 2.0, 4)).expect("longer");
        assert!(load(&cache, &files).is_none(), "the second file counts too");
        assert!(load(&cache, &files[..1]).is_some());
    }
}
