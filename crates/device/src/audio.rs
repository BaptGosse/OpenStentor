//! Reading WAV files: format, duration, a peak overview for drawing, and trimmed extracts.
//!
//! Handles PCM at 8, 16, 24 and 32 bits and IEEE float at 32 and 64 bits, plain or
//! `WAVE_FORMAT_EXTENSIBLE`, with any extra chunks (`bext`, `JUNK`, `LIST`) around the samples.

use openstentor_i18n::tr;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

const PCM: u16 = 1;
const FLOAT: u16 = 3;
const EXTENSIBLE: u16 = 0xFFFE;
const BLOCK_FRAMES: usize = 16_384;

/// Number of columns of the overview drawn in the pad editor.
pub const OVERVIEW_COLUMNS: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Pcm,
    Float,
}

/// Layout of the samples of a WAV file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WavInfo {
    pub encoding: Encoding,
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub data_offset: u64,
    pub data_len: u64,
}

impl WavInfo {
    pub fn block_align(&self) -> u64 {
        u64::from(self.channels) * u64::from(self.bits_per_sample / 8)
    }

    pub fn frames(&self) -> u64 {
        self.data_len.checked_div(self.block_align()).unwrap_or(0)
    }

    pub fn duration(&self) -> f64 {
        if self.sample_rate == 0 { 0.0 } else { self.frames() as f64 / f64::from(self.sample_rate) }
    }

    fn supported(&self) -> bool {
        self.channels > 0
            && self.sample_rate > 0
            && match self.encoding {
                Encoding::Pcm => matches!(self.bits_per_sample, 8 | 16 | 24 | 32),
                Encoding::Float => matches!(self.bits_per_sample, 32 | 64),
            }
    }
}

fn invalid(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_string())
}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// Reads the header of a RIFF/WAVE stream. A `data` size of 0, `0xFFFFFFFF` or past the end of
/// the stream (files written while recording) stands for "up to the end".
pub fn read_info<R: Read + Seek>(reader: &mut R) -> io::Result<WavInfo> {
    let total = reader.seek(SeekFrom::End(0))?;
    reader.seek(SeekFrom::Start(0))?;
    let mut header = [0u8; 12];
    reader.read_exact(&mut header).map_err(|_| invalid(&tr!("not a WAV file")))?;
    if &header[..4] != b"RIFF" || &header[8..] != b"WAVE" {
        return Err(invalid(&tr!("not a WAV file")));
    }
    let mut format: Option<(Encoding, u16, u32, u16)> = None;
    let mut pos = 12u64;
    loop {
        let mut chunk = [0u8; 8];
        if reader.read_exact(&mut chunk).is_err() {
            return Err(invalid(&tr!("the WAV file has no samples")));
        }
        pos += 8;
        let size = u64::from(u32_at(&chunk, 4));
        match &chunk[..4] {
            b"fmt " => {
                if size < 16 {
                    return Err(invalid(&tr!("the WAV format chunk is too short")));
                }
                let mut fmt = vec![0u8; size.min(64) as usize];
                reader.read_exact(&mut fmt)?;
                let mut tag = u16_at(&fmt, 0);
                if tag == EXTENSIBLE && fmt.len() >= 26 {
                    tag = u16_at(&fmt, 24);
                }
                let encoding = match tag {
                    PCM => Encoding::Pcm,
                    FLOAT => Encoding::Float,
                    _ => return Err(invalid(&tr!("the WAV file is compressed"))),
                };
                format = Some((encoding, u16_at(&fmt, 2), u32_at(&fmt, 4), u16_at(&fmt, 14)));
                let next = pos + size + (size & 1);
                reader.seek(SeekFrom::Start(next))?;
                pos = next;
            }
            b"data" => {
                let (encoding, channels, sample_rate, bits_per_sample) =
                    format.ok_or_else(|| invalid(&tr!("the WAV file has no format chunk")))?;
                let left = total.saturating_sub(pos);
                let data_len =
                    if size == 0 || size == u64::from(u32::MAX) || size > left { left } else { size };
                let info =
                    WavInfo { encoding, channels, sample_rate, bits_per_sample, data_offset: pos, data_len };
                if !info.supported() {
                    return Err(invalid(&tr!("this WAV sample format is not supported")));
                }
                return Ok(info);
            }
            _ => {
                let next = pos + size + (size & 1);
                if next > total {
                    return Err(invalid(&tr!("the WAV file has no samples")));
                }
                reader.seek(SeekFrom::Start(next))?;
                pos = next;
            }
        }
    }
}

pub fn info(path: &Path) -> io::Result<WavInfo> {
    read_info(&mut File::open(path)?)
}

/// One sample as a value between -1 and 1.
fn sample(encoding: Encoding, bits: u16, b: &[u8]) -> f32 {
    match (encoding, bits) {
        (Encoding::Pcm, 8) => (f32::from(b[0]) - 128.0) / 128.0,
        (Encoding::Pcm, 16) => f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_768.0,
        (Encoding::Pcm, 24) => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8_388_608.0,
        (Encoding::Pcm, 32) => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2_147_483_648.0,
        (Encoding::Float, 32) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        (Encoding::Float, 64) => f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) as f32,
        _ => 0.0,
    }
}

/// Calls `f(frame index, samples of the frame)` for frames `first..last`.
fn for_each_frame<R: Read + Seek>(
    reader: &mut R,
    info: &WavInfo,
    first: u64,
    last: u64,
    mut f: impl FnMut(u64, &[f32]),
) -> io::Result<()> {
    let block = info.block_align();
    let last = last.min(info.frames());
    if block == 0 || first >= last {
        return Ok(());
    }
    reader.seek(SeekFrom::Start(info.data_offset + first * block))?;
    let width = usize::from(info.bits_per_sample / 8);
    let channels = usize::from(info.channels);
    let mut bytes = vec![0u8; BLOCK_FRAMES * block as usize];
    let mut frame = vec![0f32; channels];
    let mut index = first;
    while index < last {
        let count = (last - index).min(BLOCK_FRAMES as u64) as usize;
        let buf = &mut bytes[..count * block as usize];
        reader.read_exact(buf)?;
        for raw in buf.chunks_exact(block as usize) {
            for (c, value) in frame.iter_mut().enumerate() {
                *value = sample(info.encoding, info.bits_per_sample, &raw[c * width..(c + 1) * width]);
            }
            f(index, &frame);
            index += 1;
        }
    }
    Ok(())
}

/// Peak overview of a sound: per column, the lowest and highest sample of any channel.
#[derive(Clone, Debug, PartialEq)]
pub struct Waveform {
    pub sample_rate: u32,
    pub channels: u16,
    pub frames: u64,
    pub columns: Vec<(f32, f32)>,
}

impl Waveform {
    pub fn duration(&self) -> f64 {
        if self.sample_rate == 0 { 0.0 } else { self.frames as f64 / f64::from(self.sample_rate) }
    }
}

/// Splits the frames into at most `columns` equal parts and keeps the extremes of each.
pub fn peaks_of<R: Read + Seek>(reader: &mut R, columns: usize) -> io::Result<Waveform> {
    let info = read_info(reader)?;
    let frames = info.frames();
    let count = (columns as u64).min(frames) as usize;
    let mut out = vec![(0f32, 0f32); count];
    if count > 0 {
        for_each_frame(reader, &info, 0, frames, |i, samples| {
            let column = ((u128::from(i) * count as u128) / u128::from(frames)) as usize;
            let cell = &mut out[column.min(count - 1)];
            for &s in samples {
                let s = if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 };
                cell.0 = cell.0.min(s);
                cell.1 = cell.1.max(s);
            }
        })?;
    }
    Ok(Waveform { sample_rate: info.sample_rate, channels: info.channels, frames, columns: out })
}

pub fn peaks(path: &Path, columns: usize) -> io::Result<Waveform> {
    peaks_of(&mut BufReader::new(File::open(path)?), columns)
}

/// Calls `f` with the samples of each frame of a WAV file, from the frame `first` to the last one.
pub fn read_frames(path: &Path, first: u64, mut f: impl FnMut(&[f32])) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(path)?);
    let info = read_info(&mut reader)?;
    for_each_frame(&mut reader, &info, first, info.frames(), |_, samples| f(samples))
}

/// Trim and fade points in frames, ordered `start ≤ fade_in ≤ fade_out ≤ stop`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section {
    pub start: u64,
    pub fade_in: u64,
    pub fade_out: u64,
    pub stop: u64,
}

impl Section {
    /// Frames of fractions of a file of `frames` frames; the points are put in order.
    pub fn from_fractions(frames: u64, points: [f64; 4]) -> Section {
        let mut at = points.map(|p| {
            let p = if p.is_finite() { p.clamp(0.0, 1.0) } else { 0.0 };
            (p * frames as f64).round() as u64
        });
        for i in 1..4 {
            at[i] = at[i].max(at[i - 1]);
        }
        Section { start: at[0], fade_in: at[1], fade_out: at[2], stop: at[3] }
    }

    /// Linear gain of frame `i`: rising from `start` to `fade_in`, falling from `fade_out` to `stop`.
    pub fn gain(&self, i: u64) -> f32 {
        if i < self.start || i >= self.stop {
            0.0
        } else if i < self.fade_in {
            (i - self.start) as f32 / (self.fade_in - self.start) as f32
        } else if i >= self.fade_out {
            (self.stop - i) as f32 / (self.stop - self.fade_out) as f32
        } else {
            1.0
        }
    }
}

/// Header of a 32-bit float WAV file.
pub fn float_header(channels: u16, sample_rate: u32, data_len: u32) -> [u8; 44] {
    let block = channels * 4;
    let mut h = [0u8; 44];
    h[..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&data_len.saturating_add(36).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&FLOAT.to_le_bytes());
    h[22..24].copy_from_slice(&channels.to_le_bytes());
    h[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    h[28..32].copy_from_slice(&(sample_rate * u32::from(block)).to_le_bytes());
    h[32..34].copy_from_slice(&block.to_le_bytes());
    h[34..36].copy_from_slice(&32u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    h
}

/// Writes the frames `start..stop` of `input`, faded in and out, to `output` as a 32-bit float
/// WAV file (created or overwritten). Returns the number of frames written.
pub fn write_section(input: &Path, points: [f64; 4], output: &Path) -> io::Result<u64> {
    let mut reader = BufReader::new(File::open(input)?);
    let info = read_info(&mut reader)?;
    let section = Section::from_fractions(info.frames(), points);
    let frames = section.stop - section.start;
    let data_len = frames
        .checked_mul(u64::from(info.channels) * 4)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n <= u32::MAX - 36)
        .ok_or_else(|| invalid(&tr!("the section is too long")))?;
    let mut out = BufWriter::new(File::create(output)?);
    out.write_all(&float_header(info.channels, info.sample_rate, data_len))?;
    let mut failure = None;
    for_each_frame(&mut reader, &info, section.start, section.stop, |i, samples| {
        if failure.is_some() {
            return;
        }
        let gain = section.gain(i);
        for &s in samples {
            if let Err(e) = out.write_all(&(s * gain).to_le_bytes()) {
                failure = Some(e);
                return;
            }
        }
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    out.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(frames)
}

/// Frames `first..last` that the fractions `start` and `stop` of a file of `frames` frames stand
/// for, rounded to the nearest frame like the points of [`Section`].
pub fn cut_frames(frames: u64, start: f64, stop: f64) -> (u64, u64) {
    let section = Section::from_fractions(frames, [start, start, stop, stop]);
    (section.start, section.stop)
}

/// Header of a WAV file that has the channels, rate and depth of `info`, as PCM or as float.
fn layout_header(info: &WavInfo, data_len: u32) -> io::Result<[u8; 44]> {
    let block = u16::try_from(info.block_align()).map_err(|_| invalid(&tr!("too many channels")))?;
    let tag = match info.encoding {
        Encoding::Pcm => PCM,
        Encoding::Float => FLOAT,
    };
    let riff = data_len.saturating_add(36).saturating_add(data_len & 1);
    let mut h = [0u8; 44];
    h[..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&riff.to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&tag.to_le_bytes());
    h[22..24].copy_from_slice(&info.channels.to_le_bytes());
    h[24..28].copy_from_slice(&info.sample_rate.to_le_bytes());
    h[28..32].copy_from_slice(&info.sample_rate.saturating_mul(u32::from(block)).to_le_bytes());
    h[32..34].copy_from_slice(&block.to_le_bytes());
    h[34..36].copy_from_slice(&info.bits_per_sample.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    Ok(h)
}

/// The frames `first..last` of `input` that the fractions `start` and `stop` of its length stand
/// for. Reads the header only.
pub fn cut_range(input: &Path, start: f64, stop: f64) -> io::Result<(u64, u64)> {
    let info = info(input)?;
    Ok(cut_frames(info.frames(), start, stop))
}

/// Writes the frames between the fractions `start` and `stop` of `input` to `out` as a WAV file of
/// the same channels, rate and depth: the samples are copied as they are, with no conversion, no
/// fade and no gain. Returns the number of frames written; a cut with no frame is an error.
pub fn write_cut<W: Write>(input: &Path, start: f64, stop: f64, out: &mut W) -> io::Result<u64> {
    let mut reader = BufReader::new(File::open(input)?);
    let info = read_info(&mut reader)?;
    let (first, last) = cut_frames(info.frames(), start, stop);
    let frames = last - first;
    if frames == 0 {
        return Err(invalid(&tr!("the cut has no frame")));
    }
    let block = info.block_align();
    let data_len = frames
        .checked_mul(block)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n <= u32::MAX - 38)
        .ok_or_else(|| invalid(&tr!("the cut is too long for a WAV file")))?;
    out.write_all(&layout_header(&info, data_len)?)?;
    reader.seek(SeekFrom::Start(info.data_offset + first * block))?;
    let copied = io::copy(&mut reader.by_ref().take(u64::from(data_len)), out)?;
    if copied != u64::from(data_len) {
        return Err(invalid(&tr!("the sound file is shorter than its header says")));
    }
    if data_len % 2 == 1 {
        out.write_all(&[0])?;
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(body);
        if body.len() % 2 == 1 {
            out.push(0);
        }
        out
    }

    fn fmt(tag: u16, channels: u16, rate: u32, bits: u16) -> Vec<u8> {
        let block = channels * bits / 8;
        let mut b = Vec::new();
        b.extend_from_slice(&tag.to_le_bytes());
        b.extend_from_slice(&channels.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
        b.extend_from_slice(&block.to_le_bytes());
        b.extend_from_slice(&bits.to_le_bytes());
        b
    }

    fn wav(chunks: &[Vec<u8>]) -> Vec<u8> {
        let body: Vec<u8> = chunks.concat();
        let mut out = b"RIFF".to_vec();
        out.extend_from_slice(&(body.len() as u32 + 4).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(&body);
        out
    }

    fn s24(v: i32) -> [u8; 3] {
        let b = v.to_le_bytes();
        [b[0], b[1], b[2]]
    }

    fn console_file(frames: &[(i32, i32)]) -> Vec<u8> {
        let data: Vec<u8> = frames.iter().flat_map(|(l, r)| [s24(*l), s24(*r)].concat()).collect();
        wav(&[
            chunk(b"bext", &[7u8; 603]),
            chunk(b"JUNK", &[0u8; 28]),
            chunk(b"fmt ", &fmt(PCM, 2, 48_000, 24)),
            chunk(b"data", &data),
        ])
    }

    #[test]
    fn console_files_with_extra_chunks_are_read() {
        let bytes = console_file(&[(0, 0), (8_388_607, -8_388_608), (4_194_304, 0), (0, -4_194_304)]);
        let info = read_info(&mut Cursor::new(&bytes)).expect("info");
        assert_eq!(info.encoding, Encoding::Pcm);
        assert_eq!((info.channels, info.sample_rate, info.bits_per_sample), (2, 48_000, 24));
        assert_eq!(info.frames(), 4);
        let w = peaks_of(&mut Cursor::new(&bytes), 2).expect("peaks");
        assert_eq!(w.columns.len(), 2);
        assert!((w.columns[0].0 + 1.0).abs() < 1e-6 && (w.columns[0].1 - 1.0).abs() < 1e-6);
        assert!((w.columns[1].0 + 0.5).abs() < 1e-6 && (w.columns[1].1 - 0.5).abs() < 1e-6);
        assert!((w.duration() - 4.0 / 48_000.0).abs() < 1e-12);
    }

    #[test]
    fn other_sample_formats_are_decoded() {
        let cases: Vec<(Vec<u8>, Vec<u8>)> = vec![
            (fmt(PCM, 1, 8_000, 8), vec![0, 255]),
            (fmt(PCM, 1, 8_000, 16), [i16::MIN.to_le_bytes(), i16::MAX.to_le_bytes()].concat()),
            (fmt(PCM, 1, 8_000, 32), [i32::MIN.to_le_bytes(), i32::MAX.to_le_bytes()].concat()),
            (fmt(FLOAT, 1, 8_000, 32), [(-1f32).to_le_bytes(), 1f32.to_le_bytes()].concat()),
            (fmt(FLOAT, 1, 8_000, 64), [(-1f64).to_le_bytes(), 1f64.to_le_bytes()].concat()),
        ];
        for (format, data) in cases {
            let bytes = wav(&[chunk(b"fmt ", &format), chunk(b"data", &data)]);
            let w = peaks_of(&mut Cursor::new(&bytes), 1).expect("peaks");
            assert_eq!(w.frames, 2);
            let (lo, hi) = w.columns[0];
            assert!((lo + 1.0).abs() < 1e-2 && (hi - 1.0).abs() < 1e-2, "{format:?}: {lo} {hi}");
        }
    }

    #[test]
    fn extensible_float_and_open_ended_data_are_accepted() {
        let mut format = fmt(EXTENSIBLE, 2, 44_100, 32);
        format.extend_from_slice(&22u16.to_le_bytes());
        format.extend_from_slice(&32u16.to_le_bytes());
        format.extend_from_slice(&3u32.to_le_bytes());
        format.extend_from_slice(&FLOAT.to_le_bytes());
        format.extend_from_slice(&[0u8; 14]);
        let mut data = chunk(b"data", &[0u8; 80]);
        data[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        let bytes = wav(&[chunk(b"fmt ", &format), data]);
        let info = read_info(&mut Cursor::new(&bytes)).expect("info");
        assert_eq!(info.encoding, Encoding::Float);
        assert_eq!(info.frames(), 10);
    }

    #[test]
    fn unsupported_files_are_refused() {
        assert!(read_info(&mut Cursor::new(b"not a wav file at all")).is_err());
        let compressed = wav(&[chunk(b"fmt ", &fmt(85, 2, 48_000, 0)), chunk(b"data", &[0; 4])]);
        assert!(read_info(&mut Cursor::new(&compressed)).is_err());
        let no_data = wav(&[chunk(b"fmt ", &fmt(PCM, 2, 48_000, 16))]);
        assert!(read_info(&mut Cursor::new(&no_data)).is_err());
    }

    #[test]
    fn peaks_spread_frames_over_columns() {
        let frames: Vec<(i32, i32)> =
            (0..1000).map(|i| if i % 100 == 0 { (8_000_000, 0) } else { (0, 0) }).collect();
        let w = peaks_of(&mut Cursor::new(console_file(&frames)), 10).expect("peaks");
        assert_eq!(w.columns.len(), 10);
        assert!(
            w.columns.iter().all(|(lo, hi)| *lo == 0.0 && (*hi - 8_000_000.0 / 8_388_608.0).abs() < 1e-6)
        );
        let short = peaks_of(&mut Cursor::new(console_file(&frames[..3])), 1000).expect("peaks");
        assert_eq!(short.columns.len(), 3);
        let empty = peaks_of(&mut Cursor::new(console_file(&[])), 1000).expect("peaks");
        assert!(empty.columns.is_empty());
        assert_eq!(empty.duration(), 0.0);
    }

    #[test]
    fn sections_are_ordered_and_faded() {
        let s = Section::from_fractions(100, [0.5, 0.2, 0.9, 0.8]);
        assert_eq!(s, Section { start: 50, fade_in: 50, fade_out: 90, stop: 90 });
        let s = Section::from_fractions(100, [0.1, 0.2, 0.8, 0.9]);
        assert_eq!(s.gain(5), 0.0);
        assert_eq!(s.gain(10), 0.0);
        assert!((s.gain(15) - 0.5).abs() < 1e-6);
        assert_eq!(s.gain(50), 1.0);
        assert!((s.gain(85) - 0.5).abs() < 1e-6);
        assert_eq!(s.gain(90), 0.0);
    }

    #[test]
    fn a_section_is_written_as_float() {
        let dir = tempfile::tempdir().expect("temp dir");
        let input = dir.path().join("in.wav");
        let frames: Vec<(i32, i32)> = (0..100).map(|_| (4_194_304, -4_194_304)).collect();
        std::fs::write(&input, console_file(&frames)).expect("write");
        let output = dir.path().join("out.wav");
        let written = write_section(&input, [0.1, 0.1, 0.5, 0.5], &output).expect("section");
        assert_eq!(written, 40);
        let info = info(&output).expect("info");
        assert_eq!(
            (info.encoding, info.channels, info.bits_per_sample, info.frames()),
            (Encoding::Float, 2, 32, 40)
        );
        let w = peaks(&output, 1).expect("peaks");
        assert!((w.columns[0].0 + 0.5).abs() < 1e-6 && (w.columns[0].1 - 0.5).abs() < 1e-6);
        std::fs::write(&output, b"old content that is longer than nothing").expect("write");
        assert_eq!(write_section(&input, [0.0, 0.0, 1.0, 1.0], &output).expect("again"), 100);
        assert_eq!(super::info(&output).expect("info").frames(), 100);
    }
    #[test]
    fn a_cut_takes_the_frames_between_the_limits_and_nothing_else() {
        assert_eq!(cut_frames(203_504, 0.11, 0.60), (22_385, 122_102));
        assert_eq!(cut_frames(100, 0.0, 1.0), (0, 100));
        assert_eq!(cut_frames(100, 0.7, 0.2), (70, 70));
        assert_eq!(cut_frames(100, f64::NAN, 2.0), (0, 100));
        let dir = tempfile::tempdir().expect("temp dir");
        let input = dir.path().join("in.wav");
        let data: Vec<u8> = (0..203_504u32).flat_map(|i| (i as u16).to_le_bytes()).collect();
        std::fs::write(&input, wav(&[chunk(b"fmt ", &fmt(PCM, 1, 44_100, 16)), chunk(b"data", &data)]))
            .expect("write");
        assert_eq!(cut_range(&input, 0.11, 0.60).expect("range"), (22_385, 122_102));
        let mut out = Vec::new();
        assert_eq!(write_cut(&input, 0.11, 0.60, &mut out).expect("cut"), 99_717);
        let info = read_info(&mut Cursor::new(&out)).expect("info");
        assert_eq!(
            (info.encoding, info.channels, info.sample_rate, info.bits_per_sample, info.frames()),
            (Encoding::Pcm, 1, 44_100, 16, 99_717)
        );
        assert_eq!(out.len(), 44 + 99_717 * 2);
        assert_eq!(&out[44..46], &(22_385u16).to_le_bytes());
        assert_eq!(&out[out.len() - 2..], &(122_101u32 as u16).to_le_bytes());
    }

    #[test]
    fn a_cut_of_an_odd_length_is_padded_to_an_even_chunk() {
        let dir = tempfile::tempdir().expect("temp dir");
        let input = dir.path().join("in.wav");
        std::fs::write(
            &input,
            wav(&[chunk(b"fmt ", &fmt(PCM, 1, 8_000, 8)), chunk(b"data", &[10, 20, 30, 40, 50])]),
        )
        .expect("write");
        let mut out = Vec::new();
        assert_eq!(write_cut(&input, 0.2, 0.8, &mut out).expect("cut"), 3);
        assert_eq!(&out[44..47], &[20, 30, 40]);
        assert_eq!(out.len(), 48);
        assert_eq!(out[47], 0);
        assert_eq!(u32::from_le_bytes([out[4], out[5], out[6], out[7]]), 40);
        assert_eq!(u32::from_le_bytes([out[40], out[41], out[42], out[43]]), 3);
        assert_eq!(read_info(&mut Cursor::new(&out)).expect("info").frames(), 3);
    }

    #[test]
    fn a_cut_keeps_the_depth_the_channels_and_the_float_format() {
        let dir = tempfile::tempdir().expect("temp dir");
        let input = dir.path().join("in.wav");
        let frames: Vec<(i32, i32)> = (0..10).map(|i| (i * 1000, -i * 1000)).collect();
        std::fs::write(&input, console_file(&frames)).expect("write");
        let mut out = Vec::new();
        assert_eq!(write_cut(&input, 0.3, 0.7, &mut out).expect("cut"), 4);
        let info = read_info(&mut Cursor::new(&out)).expect("info");
        assert_eq!((info.channels, info.sample_rate, info.bits_per_sample), (2, 48_000, 24));
        assert_eq!(&out[44..50], &[s24(3000), s24(-3000)].concat()[..]);
        assert_eq!(out.len(), 44 + 4 * 6);

        let float = dir.path().join("float.wav");
        let data: Vec<u8> = [0.1f32, 0.2, 0.3, 0.4].iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(&float, wav(&[chunk(b"fmt ", &fmt(FLOAT, 2, 96_000, 32)), chunk(b"data", &data)]))
            .expect("write");
        let mut out = Vec::new();
        assert_eq!(write_cut(&float, 0.5, 1.0, &mut out).expect("cut"), 1);
        let info = read_info(&mut Cursor::new(&out)).expect("info");
        assert_eq!(
            (info.encoding, info.channels, info.sample_rate, info.bits_per_sample),
            (Encoding::Float, 2, 96_000, 32)
        );
    }

    #[test]
    fn a_cut_with_no_frame_is_refused_before_anything_is_written() {
        let dir = tempfile::tempdir().expect("temp dir");
        let input = dir.path().join("in.wav");
        std::fs::write(&input, console_file(&[(1, 1), (2, 2), (3, 3), (4, 4)])).expect("write");
        let mut out = Vec::new();
        assert!(write_cut(&input, 0.5, 0.5, &mut out).is_err());
        assert!(out.is_empty());
        assert_eq!(cut_range(&input, 0.5, 0.5).expect("range"), (2, 2));
    }
}
