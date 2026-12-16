//! Writing WAV files while audio is still arriving, so that the file on disk is valid at any time.
//!
//! The header is written first and rewritten about once a second, with the data flushed to disk
//! each time: after a crash or a power cut the file holds everything up to the last second, and any
//! player opens it. [`repair`] fixes a file whose header was not updated for the last moments.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::audio::Encoding;

pub const HEADER_LEN: u64 = 44;
/// Bytes of audio after which a recording continues in a new file: a WAV chunk size is 32 bits.
pub const MAX_DATA_BYTES: u64 = 3_800_000_000;
/// How often the header and the data are made durable.
pub const SYNC_EVERY: Duration = Duration::from_secs(1);

/// A canonical 44-byte header for PCM (integer or float) audio with `data_len` bytes of samples.
pub fn pcm_header(encoding: Encoding, channels: u16, sample_rate: u32, bits: u16, data_len: u64) -> [u8; 44] {
    let data = u32::try_from(data_len).unwrap_or(u32::MAX - 36).min(u32::MAX - 36);
    let block = channels.saturating_mul(bits / 8);
    let tag: u16 = if encoding == Encoding::Float { 3 } else { 1 };
    let mut h = [0u8; 44];
    h[..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36 + data).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&tag.to_le_bytes());
    h[22..24].copy_from_slice(&channels.to_le_bytes());
    h[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    h[28..32].copy_from_slice(&sample_rate.saturating_mul(u32::from(block)).to_le_bytes());
    h[32..34].copy_from_slice(&block.to_le_bytes());
    h[34..36].copy_from_slice(&bits.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data.to_le_bytes());
    h
}

/// Converts one sample to 24-bit little endian, clipping beyond full scale.
pub fn push_pcm24(sample: f32, out: &mut Vec<u8>) {
    let v = if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 };
    let n = (v * 8_388_607.0).round() as i32;
    out.extend_from_slice(&n.to_le_bytes()[..3]);
}

/// A 24-bit PCM file that grows.
#[derive(Debug)]
pub struct WavWriter {
    file: File,
    path: PathBuf,
    channels: u16,
    sample_rate: u32,
    data_len: u64,
    synced_len: u64,
    last_sync: Instant,
}

impl WavWriter {
    /// Creates `path`, which must not exist yet, with an empty but valid header.
    pub fn create(path: &Path, channels: u16, sample_rate: u32) -> io::Result<WavWriter> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        file.write_all(&pcm_header(Encoding::Pcm, channels, sample_rate, 24, 0))?;
        file.sync_all()?;
        Ok(WavWriter {
            file,
            path: path.to_path_buf(),
            channels,
            sample_rate,
            data_len: 0,
            synced_len: 0,
            last_sync: Instant::now(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Bytes of samples written so far.
    pub fn data_len(&self) -> u64 {
        self.data_len
    }

    pub fn frames(&self) -> u64 {
        self.data_len / u64::from(self.channels.max(1) * 3)
    }

    /// Whether `more` bytes still fit in this file.
    pub fn has_room(&self, more: u64) -> bool {
        self.data_len + more <= MAX_DATA_BYTES
    }

    /// Appends interleaved 24-bit samples; whole frames only.
    pub fn write(&mut self, samples: &[u8]) -> io::Result<()> {
        self.file.write_all(samples)?;
        self.data_len += samples.len() as u64;
        if self.last_sync.elapsed() >= SYNC_EVERY {
            self.sync()?;
        }
        Ok(())
    }

    /// Rewrites the header for the data written so far and makes everything durable.
    pub fn sync(&mut self) -> io::Result<()> {
        if self.data_len != self.synced_len {
            let header = pcm_header(Encoding::Pcm, self.channels, self.sample_rate, 24, self.data_len);
            self.file.seek(SeekFrom::Start(0))?;
            self.file.write_all(&header)?;
            self.file.seek(SeekFrom::End(0))?;
            self.synced_len = self.data_len;
        }
        self.file.sync_data()?;
        self.last_sync = Instant::now();
        Ok(())
    }

    /// Writes the final header and closes the file. Returns the number of audio bytes.
    pub fn finish(mut self) -> io::Result<u64> {
        self.sync()?;
        Ok(self.data_len)
    }
}

/// Fixes a file whose header does not cover everything that was written, as after a crash. Returns
/// whether the header was changed. Only 44-byte headers of 24-bit PCM, as written here, are touched.
pub fn repair(path: &Path) -> io::Result<bool> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let mut header = [0u8; 44];
    file.read_exact(&mut header)?;
    let tag = u16::from_le_bytes([header[20], header[21]]);
    if &header[..4] != b"RIFF" || &header[36..40] != b"data" || tag != 1 || header[34] != 24 {
        return Ok(false);
    }
    let channels = u16::from_le_bytes([header[22], header[23]]);
    let rate = u32::from_le_bytes([header[24], header[25], header[26], header[27]]);
    let declared = u64::from(u32::from_le_bytes([header[40], header[41], header[42], header[43]]));
    let block = u64::from(channels) * 3;
    let actual = file.metadata()?.len().saturating_sub(HEADER_LEN);
    let actual = actual - actual % block.max(1);
    if declared == actual || block == 0 {
        return Ok(false);
    }
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&pcm_header(Encoding::Pcm, channels, rate, 24, actual))?;
    file.sync_all()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio;

    fn frames(n: usize, channels: usize) -> Vec<u8> {
        let mut out = Vec::new();
        for i in 0..n * channels {
            push_pcm24(((i % 100) as f32 / 100.0) - 0.5, &mut out);
        }
        out
    }

    #[test]
    fn a_file_is_valid_as_soon_as_it_is_created() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.wav");
        let writer = WavWriter::create(&path, 2, 48_000).expect("create");
        let info = audio::info(&path).expect("header");
        assert_eq!((info.channels, info.sample_rate, info.bits_per_sample), (2, 48_000, 24));
        assert_eq!(info.frames(), 0);
        assert!(WavWriter::create(&path, 2, 48_000).is_err(), "an existing file is never overwritten");
        drop(writer);
    }

    #[test]
    fn what_is_written_is_readable_after_a_sync_and_after_finish() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.wav");
        let mut writer = WavWriter::create(&path, 2, 48_000).expect("create");
        writer.write(&frames(480, 2)).expect("write");
        writer.sync().expect("sync");
        assert_eq!(audio::info(&path).expect("info").frames(), 480);
        writer.write(&frames(480, 2)).expect("write");
        assert_eq!(writer.frames(), 960);
        assert_eq!(writer.finish().expect("finish"), 960 * 6);
        assert_eq!(audio::info(&path).expect("info").frames(), 960);
    }

    #[test]
    fn a_stale_header_is_repaired_to_the_whole_frames_on_disk() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.wav");
        let mut writer = WavWriter::create(&path, 2, 48_000).expect("create");
        writer.write(&frames(100, 2)).expect("write");
        writer.sync().expect("sync");
        drop(writer);
        let mut file = OpenOptions::new().append(true).open(&path).expect("open");
        file.write_all(&frames(50, 2)).expect("more");
        file.write_all(&[1, 2]).expect("torn frame");
        drop(file);
        assert!(repair(&path).expect("repair"));
        assert_eq!(audio::info(&path).expect("info").frames(), 150);
        assert!(!repair(&path).expect("second pass"));
    }

    #[test]
    fn samples_clip_instead_of_wrapping() {
        let mut out = Vec::new();
        push_pcm24(2.0, &mut out);
        push_pcm24(-2.0, &mut out);
        push_pcm24(f32::NAN, &mut out);
        assert_eq!(out, [0xff, 0xff, 0x7f, 0x01, 0x00, 0x80, 0, 0, 0]);
    }

    #[test]
    fn headers_describe_any_channel_count() {
        let h = pcm_header(Encoding::Pcm, 20, 48_000, 24, 1200);
        assert_eq!(u16::from_le_bytes([h[22], h[23]]), 20);
        assert_eq!(u32::from_le_bytes([h[28], h[29], h[30], h[31]]), 48_000 * 60);
        assert_eq!(u16::from_le_bytes([h[32], h[33]]), 60);
        let f = pcm_header(Encoding::Float, 2, 44_100, 32, 8);
        assert_eq!(u16::from_le_bytes([f[20], f[21]]), 3);
    }
}
