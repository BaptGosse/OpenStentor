//! The markers of a recording file: the cue points of a WAV file and their labels.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use openstentor_device::audio;
use openstentor_i18n::tr;

/// A place of a recording that was marked.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub seconds: f64,
    /// The label written in the file; empty when it has none.
    pub label: String,
}

impl Marker {
    /// What to call it: its label, or "Marker 3".
    pub fn name(&self, number: usize) -> String {
        if self.label.trim().is_empty() {
            tr!("Marker {n}", n = number)
        } else {
            self.label.trim().to_string()
        }
    }
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn parse<R: Read + Seek>(reader: &mut R) -> io::Result<Vec<Marker>> {
    let sound = audio::read_info(reader).ok();
    let total = reader.seek(SeekFrom::End(0))?;
    reader.seek(SeekFrom::Start(12))?;
    let (mut rate, mut points, mut labels) = (0u32, Vec::<(u32, u32)>::new(), Vec::<(u32, String)>::new());
    let mut pos = 12u64;
    while pos + 8 <= total {
        let mut head = [0u8; 8];
        reader.read_exact(&mut head)?;
        let mut size = u64::from(u32_at(&head, 4).unwrap_or(0));
        if let Some(sound) = sound.filter(|s| s.data_offset == pos + 8) {
            size = sound.data_len;
        }
        let next = pos + 8 + size + (size & 1);
        match &head[..4] {
            b"fmt " if size >= 8 => {
                let mut fmt = [0u8; 8];
                reader.read_exact(&mut fmt)?;
                rate = u32_at(&fmt, 4).unwrap_or(0);
            }
            b"cue " if size <= 1 << 20 => {
                let mut body = vec![0u8; size as usize];
                reader.read_exact(&mut body)?;
                let count = u32_at(&body, 0).unwrap_or(0) as usize;
                for i in 0..count.min(4096) {
                    let at = 4 + i * 24;
                    if let (Some(id), Some(offset)) = (u32_at(&body, at), u32_at(&body, at + 20)) {
                        points.push((id, offset));
                    }
                }
            }
            b"LIST" if (4..=1 << 20).contains(&size) => {
                let mut body = vec![0u8; size as usize];
                reader.read_exact(&mut body)?;
                if body.starts_with(b"adtl") {
                    let mut at = 4;
                    while at + 8 <= body.len() {
                        let len = u32_at(&body, at + 4).unwrap_or(0) as usize;
                        if &body[at..at + 4] == b"labl"
                            && let (Some(id), Some(text)) =
                                (u32_at(&body, at + 8), body.get(at + 12..at + 8 + len))
                        {
                            let text = text.split(|b| *b == 0).next().unwrap_or_default();
                            labels.push((id, String::from_utf8_lossy(text).into_owned()));
                        }
                        at += 8 + len + (len & 1);
                    }
                }
            }
            _ => {}
        }
        if next <= pos {
            break;
        }
        reader.seek(SeekFrom::Start(next))?;
        pos = next;
    }
    if rate == 0 {
        return Ok(Vec::new());
    }
    let mut out: Vec<Marker> = points
        .into_iter()
        .map(|(id, offset)| Marker {
            seconds: f64::from(offset) / f64::from(rate),
            label: labels.iter().find(|(l, _)| *l == id).map(|(_, t)| t.clone()).unwrap_or_default(),
        })
        .collect();
    out.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
    Ok(out)
}

/// The markers written in a WAV file, in time order; none when it has none or cannot be read.
pub fn read(path: &Path) -> Vec<Marker> {
    let Ok(file) = File::open(path) else { return Vec::new() };
    let mut reader = BufReader::new(file);
    let mut tag = [0u8; 12];
    if reader.read_exact(&mut tag).is_err()
        || !matches!(&tag[..4], b"RIFF" | b"RF64" | b"BW64")
        || &tag[8..] != b"WAVE"
    {
        return Vec::new();
    }
    parse(&mut reader).unwrap_or_default()
}

/// The markers of a sound kept in several files, each given with its length, in seconds of the
/// whole sound.
pub fn read_all(files: &[(PathBuf, f64)]) -> Vec<Marker> {
    let mut start = 0.0;
    let mut out = Vec::new();
    for (file, length) in files {
        out.extend(
            read(file)
                .into_iter()
                .filter(|m| m.seconds < *length)
                .map(|m| Marker { seconds: start + m.seconds, ..m }),
        );
        start += length;
    }
    out
}

/// `wav` with `markers` (seconds and label) written after its samples, as the cue points that
/// players and editors read. `rate` is the sample rate of the file.
pub fn with_markers(mut wav: Vec<u8>, rate: u32, markers: &[(f64, &str)]) -> Vec<u8> {
    let mut cue = (markers.len() as u32).to_le_bytes().to_vec();
    let mut list = b"adtl".to_vec();
    for (i, (seconds, label)) in markers.iter().enumerate() {
        let id = i as u32 + 1;
        let frame = (seconds * f64::from(rate)) as u32;
        for word in [id, frame] {
            cue.extend_from_slice(&word.to_le_bytes());
        }
        cue.extend_from_slice(b"data");
        for word in [0u32, 0, frame] {
            cue.extend_from_slice(&word.to_le_bytes());
        }
        let mut text = label.as_bytes().to_vec();
        text.push(0);
        list.extend_from_slice(b"labl");
        list.extend_from_slice(&(4 + text.len() as u32).to_le_bytes());
        list.extend_from_slice(&id.to_le_bytes());
        list.extend_from_slice(&text);
        if text.len() % 2 == 1 {
            list.push(0);
        }
    }
    for (id, body) in [(b"cue ", cue), (b"LIST", list)] {
        wav.extend_from_slice(id);
        wav.extend_from_slice(&(body.len() as u32).to_le_bytes());
        wav.extend_from_slice(&body);
        if body.len() % 2 == 1 {
            wav.push(0);
        }
    }
    let size = (wav.len() - 8) as u32;
    wav[4..8].copy_from_slice(&size.to_le_bytes());
    wav
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::simulator::demo_recording;

    #[test]
    fn markers_written_after_the_samples_are_read_back_with_their_labels() {
        let dir = tempfile::tempdir().expect("temp dir");
        let wav = with_markers(demo_recording(2, 2.0, 1), 48_000, &[(1.5, "Guest"), (0.5, ""), (1.0, "Ad")]);
        let path = dir.path().join("a.wav");
        std::fs::write(&path, wav).expect("write");
        let found = read(&path);
        assert_eq!(found.iter().map(|m| m.seconds).collect::<Vec<_>>(), [0.5, 1.0, 1.5]);
        assert_eq!(found.iter().map(|m| m.label.as_str()).collect::<Vec<_>>(), ["", "Ad", "Guest"]);
        assert_eq!(found[0].name(1), "Marker 1");
        assert_eq!(found[2].name(3), "Guest");
        assert_eq!(openstentor_device::audio::info(&path).expect("info").frames(), 96_000);
    }

    #[test]
    fn the_markers_of_a_second_file_count_from_the_start_of_the_first() {
        let dir = tempfile::tempdir().expect("temp dir");
        let files = [(dir.path().join("a.wav"), 2.0), (dir.path().join("b.wav"), 1.0)];
        let marked = |seconds, at: &[(f64, &str)]| with_markers(demo_recording(2, seconds, 1), 48_000, at);
        std::fs::write(&files[0].0, marked(2.0, &[(1.5, "Guest"), (5.0, "past the end")])).expect("write");
        std::fs::write(&files[1].0, marked(1.0, &[(0.25, "Ad")])).expect("write");
        let found = read_all(&files);
        assert_eq!(found.iter().map(|m| m.seconds).collect::<Vec<_>>(), [1.5, 2.25]);
        assert_eq!(found[1].label, "Ad");
    }

    #[test]
    fn markers_are_found_after_samples_whose_size_is_told_elsewhere() {
        let dir = tempfile::tempdir().expect("temp dir");
        let plain = demo_recording(2, 1.0, 1);
        let samples = (plain.len() - 44) as u64;
        let marked = with_markers(plain, 48_000, &[(0.5, "Here")]);
        let mut long = b"RF64\xff\xff\xff\xffWAVEds64".to_vec();
        long.extend_from_slice(&28u32.to_le_bytes());
        for word in [72 + samples, samples, samples / 6] {
            long.extend_from_slice(&word.to_le_bytes());
        }
        long.extend_from_slice(&0u32.to_le_bytes());
        long.extend_from_slice(&marked[12..40]);
        long.extend_from_slice(&u32::MAX.to_le_bytes());
        long.extend_from_slice(&marked[44..]);
        let path = dir.path().join("long.wav");
        std::fs::write(&path, long).expect("write");
        assert_eq!(read(&path), [Marker { seconds: 0.5, label: "Here".into() }]);
    }

    #[test]
    fn a_file_without_markers_or_not_a_wav_gives_none() {
        let dir = tempfile::tempdir().expect("temp dir");
        let plain = dir.path().join("plain.wav");
        std::fs::write(&plain, demo_recording(1, 1.0, 2)).expect("write");
        assert!(read(&plain).is_empty());
        let other = dir.path().join("other.wav");
        std::fs::write(&other, b"not a wav file at all").expect("write");
        assert!(read(&other).is_empty());
        assert!(read(&dir.path().join("missing.wav")).is_empty());
    }
}
