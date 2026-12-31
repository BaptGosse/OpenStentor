//! The VBAN audio protocol of VB-Audio: a 28-byte header, then interleaved samples, in one UDP packet.
//!
//! Layout, every number little-endian: bytes 0 to 3 `VBAN`; byte 4 the sub-protocol (bits 5 to 7,
//! 0 for audio) and the sample rate index (bits 0 to 4); byte 5 the samples per channel in the
//! packet minus one; byte 6 the channels minus one; byte 7 the codec (bits 4 to 7, 0 for PCM) and
//! the data format (bits 0 to 2); bytes 8 to 23 the stream name, padded with zeros; bytes 24 to 27
//! the frame counter. Only the audio sub-protocol with PCM is handled.

use std::fmt;

pub const MAGIC: [u8; 4] = *b"VBAN";
pub const HEADER_LEN: usize = 28;
pub const NAME_LEN: usize = 16;
pub const DEFAULT_PORT: u16 = 6980;
/// Most samples per channel in one packet.
pub const MAX_SAMPLES: usize = 256;
/// Most bytes of audio in one packet.
pub const MAX_DATA: usize = 1436;

/// The sample rates, by their index in byte 4.
pub const RATES: [u32; 21] = [
    6_000, 12_000, 24_000, 48_000, 96_000, 192_000, 384_000, 8_000, 16_000, 32_000, 64_000, 128_000, 256_000,
    512_000, 11_025, 22_050, 44_100, 88_200, 176_400, 352_800, 705_600,
];

pub fn rate_index(rate: u32) -> Option<u8> {
    RATES.iter().position(|r| *r == rate).map(|i| i as u8)
}

pub fn rate_of(index: u8) -> Option<u32> {
    RATES.get(usize::from(index)).copied()
}

/// How one sample is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    U8 = 0,
    I16 = 1,
    I24 = 2,
    I32 = 3,
    F32 = 4,
    F64 = 5,
}

impl Format {
    pub fn from_bits(bits: u8) -> Option<Format> {
        Some(match bits {
            0 => Format::U8,
            1 => Format::I16,
            2 => Format::I24,
            3 => Format::I32,
            4 => Format::F32,
            5 => Format::F64,
            _ => return None,
        })
    }

    pub fn bytes(self) -> usize {
        match self {
            Format::U8 => 1,
            Format::I16 => 2,
            Format::I24 => 3,
            Format::I32 | Format::F32 => 4,
            Format::F64 => 8,
        }
    }
}

/// Why a packet is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    TooShort,
    BadMagic,
    /// Text, serial or service packets.
    NotAudio,
    /// A compressed codec.
    NotPcm,
    BadRate,
    BadFormat,
    /// Fewer bytes of audio than the header says.
    Truncated,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::TooShort => "packet too short",
            Error::BadMagic => "not a VBAN packet",
            Error::NotAudio => "not an audio packet",
            Error::NotPcm => "not PCM",
            Error::BadRate => "unknown sample rate",
            Error::BadFormat => "unknown sample format",
            Error::Truncated => "audio shorter than announced",
        })
    }
}

/// The header of an audio packet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub rate_index: u8,
    /// Samples per channel, 1 to 256.
    pub samples: usize,
    /// 1 to 256.
    pub channels: usize,
    pub format: Format,
    pub name: String,
    pub counter: u32,
}

/// A stream name as it travels: at most 16 bytes, cut on a character.
pub fn name_bytes(name: &str) -> [u8; NAME_LEN] {
    let mut end = name.len().min(NAME_LEN);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = [0u8; NAME_LEN];
    out[..end].copy_from_slice(&name.as_bytes()[..end]);
    out
}

/// The name as it reads on the other side, cut as [`name_bytes`] cuts it.
pub fn wire_name(name: &str) -> String {
    let bytes = name_bytes(name);
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(NAME_LEN);
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

impl Header {
    pub fn rate(&self) -> Option<u32> {
        rate_of(self.rate_index)
    }

    /// Bytes of audio that follow the header.
    pub fn data_len(&self) -> usize {
        self.samples * self.channels * self.format.bytes()
    }

    /// Appends the 28 bytes. Values out of range are cut to what the fields can hold.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&MAGIC);
        out.push(self.rate_index & 0x1F);
        out.push((self.samples.clamp(1, MAX_SAMPLES) - 1) as u8);
        out.push((self.channels.clamp(1, 256) - 1) as u8);
        out.push(self.format as u8);
        out.extend_from_slice(&name_bytes(&self.name));
        out.extend_from_slice(&self.counter.to_le_bytes());
    }

    /// Reads a packet: the header and the audio that follows it, cut to what the header announces.
    pub fn decode(packet: &[u8]) -> Result<(Header, &[u8]), Error> {
        if packet.len() < HEADER_LEN {
            return Err(Error::TooShort);
        }
        if packet[..4] != MAGIC {
            return Err(Error::BadMagic);
        }
        if packet[4] & 0xE0 != 0 {
            return Err(Error::NotAudio);
        }
        if packet[7] & 0xF0 != 0 {
            return Err(Error::NotPcm);
        }
        let rate_index = packet[4] & 0x1F;
        rate_of(rate_index).ok_or(Error::BadRate)?;
        let format = Format::from_bits(packet[7] & 0x07).ok_or(Error::BadFormat)?;
        let end = packet[8..24].iter().position(|b| *b == 0).unwrap_or(NAME_LEN);
        let header = Header {
            rate_index,
            samples: usize::from(packet[5]) + 1,
            channels: usize::from(packet[6]) + 1,
            format,
            name: String::from_utf8_lossy(&packet[8..8 + end]).into_owned(),
            counter: u32::from_le_bytes([packet[24], packet[25], packet[26], packet[27]]),
        };
        let data = &packet[HEADER_LEN..];
        let len = header.data_len();
        if data.len() < len {
            return Err(Error::Truncated);
        }
        Ok((header, &data[..len]))
    }
}

/// Most samples per channel a packet of this shape can hold.
pub fn max_samples(channels: usize, format: Format) -> usize {
    (MAX_DATA / (channels.max(1) * format.bytes())).clamp(1, MAX_SAMPLES)
}

/// Writes samples in `-1.0..=1.0` as `format`, little-endian.
pub fn pack(format: Format, samples: &[f32], out: &mut Vec<u8>) {
    out.reserve(samples.len() * format.bytes());
    for s in samples {
        let s = s.clamp(-1.0, 1.0);
        match format {
            Format::U8 => out.push((s * 127.0 + 128.0).round() as u8),
            Format::I16 => out.extend_from_slice(&((s * 32_767.0).round() as i16).to_le_bytes()),
            Format::I24 => {
                let v = (s * 8_388_607.0).round() as i32;
                out.extend_from_slice(&v.to_le_bytes()[..3]);
            }
            Format::I32 => {
                let v = (f64::from(s) * 2_147_483_647.0).round() as i32;
                out.extend_from_slice(&v.to_le_bytes());
            }
            Format::F32 => out.extend_from_slice(&s.to_le_bytes()),
            Format::F64 => out.extend_from_slice(&f64::from(s).to_le_bytes()),
        }
    }
}

/// A sample that can be played: a number that is not finite is silence, and the rest is held
/// between -1 and 1.
pub fn sane(sample: f32) -> f32 {
    if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 }
}

/// Reads little-endian samples of `format`; a trailing partial sample is ignored. Whatever the
/// sender wrote, every sample comes out finite and between -1 and 1.
pub fn unpack(format: Format, bytes: &[u8], out: &mut Vec<f32>) {
    let chunks = bytes.chunks_exact(format.bytes());
    out.reserve(chunks.len());
    for c in chunks {
        out.push(sane(match format {
            Format::U8 => (f32::from(c[0]) - 128.0) / 128.0,
            Format::I16 => f32::from(i16::from_le_bytes([c[0], c[1]])) / 32_768.0,
            Format::I24 => (i32::from_le_bytes([0, c[0], c[1], c[2]]) >> 8) as f32 / 8_388_608.0,
            Format::I32 => (f64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]])) / 2_147_483_648.0) as f32,
            Format::F32 => f32::from_le_bytes([c[0], c[1], c[2], c[3]]),
            Format::F64 => {
                let wide = f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
                if wide.is_finite() { wide.clamp(-1.0, 1.0) as f32 } else { 0.0 }
            }
        }));
    }
}

/// Cuts a flow of interleaved samples into packets of one stream.
pub struct Sender {
    name: String,
    rate_index: u8,
    channels: usize,
    format: Format,
    frame: usize,
    counter: u32,
    pending: Vec<f32>,
}

impl Sender {
    /// `None` when `rate` has no index or there are no channels. `frame` is the samples per channel
    /// of a packet, cut to what a packet can hold.
    pub fn new(name: &str, rate: u32, channels: usize, format: Format, frame: usize) -> Option<Sender> {
        if channels == 0 || channels > 256 {
            return None;
        }
        Some(Sender {
            name: wire_name(name),
            rate_index: rate_index(rate)?,
            channels,
            format,
            frame: frame.clamp(1, max_samples(channels, format)),
            counter: 0,
            pending: Vec::new(),
        })
    }

    pub fn frame(&self) -> usize {
        self.frame
    }

    /// Takes interleaved samples and returns the packets that are complete.
    pub fn push(&mut self, interleaved: &[f32]) -> Vec<Vec<u8>> {
        self.pending.extend_from_slice(interleaved);
        let step = self.frame * self.channels;
        let mut packets = Vec::new();
        let mut used = 0;
        while self.pending.len() - used >= step {
            let header = Header {
                rate_index: self.rate_index,
                samples: self.frame,
                channels: self.channels,
                format: self.format,
                name: self.name.clone(),
                counter: self.counter,
            };
            let mut packet = Vec::with_capacity(HEADER_LEN + step * self.format.bytes());
            header.encode(&mut packet);
            pack(self.format, &self.pending[used..used + step], &mut packet);
            packets.push(packet);
            self.counter = self.counter.wrapping_add(1);
            used += step;
        }
        self.pending.drain(..used);
        packets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> Header {
        Header {
            rate_index: 3,
            samples: 256,
            channels: 2,
            format: Format::I16,
            name: "Stream1".into(),
            counter: 0x0102_0304,
        }
    }

    #[test]
    fn the_header_has_the_documented_layout() {
        let mut out = Vec::new();
        header().encode(&mut out);
        assert_eq!(out.len(), HEADER_LEN);
        assert_eq!(&out[..4], b"VBAN");
        assert_eq!(out[4], 3);
        assert_eq!(out[5], 255);
        assert_eq!(out[6], 1);
        assert_eq!(out[7], 1);
        assert_eq!(&out[8..15], b"Stream1");
        assert!(out[15..24].iter().all(|b| *b == 0));
        assert_eq!(&out[24..28], &[4, 3, 2, 1]);
    }

    #[test]
    fn a_header_survives_a_round_trip() {
        for format in [Format::U8, Format::I16, Format::I24, Format::I32, Format::F32, Format::F64] {
            let h = Header { format, samples: 4, channels: 2, ..header() };
            let mut packet = Vec::new();
            h.encode(&mut packet);
            packet.extend(vec![0u8; h.data_len() + 5]);
            let (read, data) = Header::decode(&packet).expect("decoded");
            assert_eq!(read, h);
            assert_eq!(data.len(), h.data_len());
        }
    }

    #[test]
    fn a_packet_from_another_program_is_read() {
        let mut packet = b"VBAN".to_vec();
        packet.extend([0x03, 0x01, 0x01, 0x01]);
        packet.extend(b"Mic\0\0\0\0\0\0\0\0\0\0\0\0\0");
        packet.extend(7u32.to_le_bytes());
        packet.extend([0x00, 0x40, 0x00, 0xC0, 0x01, 0x00, 0x00, 0x80]);
        let (h, data) = Header::decode(&packet).expect("decoded");
        assert_eq!(
            (h.rate(), h.samples, h.channels, h.format, h.counter),
            (Some(48_000), 2, 2, Format::I16, 7)
        );
        assert_eq!(h.name, "Mic");
        let mut samples = Vec::new();
        unpack(h.format, data, &mut samples);
        assert_eq!(samples, [0.5, -0.5, 1.0 / 32_768.0, -1.0]);
    }

    #[test]
    fn bad_packets_are_refused_for_a_reason() {
        let mut ok = Vec::new();
        header().encode(&mut ok);
        ok.extend(vec![0u8; 1024]);
        assert_eq!(Header::decode(&ok[..10]), Err(Error::TooShort));
        let mut bad = ok.clone();
        bad[0] = b'X';
        assert_eq!(Header::decode(&bad), Err(Error::BadMagic));
        let mut text = ok.clone();
        text[4] |= 0x40;
        assert_eq!(Header::decode(&text), Err(Error::NotAudio));
        let mut codec = ok.clone();
        codec[7] |= 0x10;
        assert_eq!(Header::decode(&codec), Err(Error::NotPcm));
        let mut rate = ok.clone();
        rate[4] = 31;
        assert_eq!(Header::decode(&rate), Err(Error::BadRate));
        let mut format = ok.clone();
        format[7] = 6;
        assert_eq!(Header::decode(&format), Err(Error::BadFormat));
        assert_eq!(Header::decode(&ok[..HEADER_LEN + 100]), Err(Error::Truncated));
    }

    #[test]
    fn the_rate_table_matches_the_specification() {
        assert_eq!(rate_of(0), Some(6_000));
        assert_eq!(rate_of(3), Some(48_000));
        assert_eq!(rate_of(6), Some(384_000));
        assert_eq!(rate_of(7), Some(8_000));
        assert_eq!(rate_of(13), Some(512_000));
        assert_eq!(rate_of(14), Some(11_025));
        assert_eq!(rate_of(16), Some(44_100));
        assert_eq!(rate_of(20), Some(705_600));
        assert_eq!(rate_of(21), None);
        for (i, r) in RATES.iter().enumerate() {
            assert_eq!(rate_index(*r), Some(i as u8));
        }
        assert_eq!(rate_index(47_999), None);
    }

    #[test]
    fn names_are_cut_to_sixteen_bytes_on_a_character() {
        assert_eq!(wire_name("Stream1"), "Stream1");
        assert_eq!(wire_name("a very long stream name"), "a very long stre");
        assert_eq!(wire_name("ééééééééé"), "éééééééé");
        assert_eq!(name_bytes("ab")[2], 0);
    }

    #[test]
    fn samples_are_packed_as_pcm() {
        let mut out = Vec::new();
        pack(Format::I16, &[0.0, 1.0, -1.0, 2.0], &mut out);
        assert_eq!(out, [0, 0, 0xFF, 0x7F, 0x01, 0x80, 0xFF, 0x7F]);
        let mut out = Vec::new();
        pack(Format::I24, &[1.0, -1.0], &mut out);
        assert_eq!(out, [0xFF, 0xFF, 0x7F, 0x01, 0x00, 0x80]);
        let mut out = Vec::new();
        pack(Format::U8, &[0.0, 1.0, -1.0], &mut out);
        assert_eq!(out, [128, 255, 1]);
    }

    #[test]
    fn what_a_sender_writes_never_reaches_the_sound_unchecked() {
        let mut out = Vec::new();
        let floats: Vec<u8> = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 50.0, -50.0, 0.25]
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        unpack(Format::F32, &floats, &mut out);
        assert_eq!(out, [0.0, 0.0, 0.0, 1.0, -1.0, 0.25]);
        out.clear();
        let doubles: Vec<u8> = [f64::NAN, 1e300, -1e300].iter().flat_map(|s| s.to_le_bytes()).collect();
        unpack(Format::F64, &doubles, &mut out);
        assert_eq!(out, [0.0, 1.0, -1.0]);
        assert_eq!(sane(f32::NAN), 0.0);
        assert_eq!(sane(0.5), 0.5);
    }

    #[test]
    fn packing_then_unpacking_keeps_the_sound() {
        let samples = [0.0, 0.25, -0.25, 0.9, -0.9];
        for (format, tolerance) in [
            (Format::I16, 1e-4),
            (Format::I24, 1e-6),
            (Format::I32, 1e-7),
            (Format::F32, 0.0),
            (Format::F64, 1e-7),
            (Format::U8, 1e-2),
        ] {
            let mut bytes = Vec::new();
            pack(format, &samples, &mut bytes);
            assert_eq!(bytes.len(), samples.len() * format.bytes());
            let mut back = Vec::new();
            unpack(format, &bytes, &mut back);
            for (a, b) in samples.iter().zip(&back) {
                assert!((a - b).abs() <= tolerance, "{format:?} {a} {b}");
            }
        }
    }

    #[test]
    fn a_packet_never_holds_more_than_the_protocol_allows() {
        assert_eq!(max_samples(2, Format::I16), 256);
        assert_eq!(max_samples(2, Format::I24), 239);
        assert_eq!(max_samples(8, Format::I32), 44);
        assert!(max_samples(2, Format::F64) * 2 * 8 <= MAX_DATA);
    }

    #[test]
    fn the_sender_cuts_packets_and_counts_them() {
        let mut sender = Sender::new("Intercom", 48_000, 2, Format::I16, 256).expect("sender");
        assert!(sender.push(&[0.0; 2 * 100]).is_empty());
        let packets = sender.push(&vec![0.0; 2 * 700]);
        assert_eq!(packets.len(), 3);
        for (i, packet) in packets.iter().enumerate() {
            assert_eq!(packet.len(), HEADER_LEN + 256 * 2 * 2);
            let (h, _) = Header::decode(packet).expect("decoded");
            assert_eq!(h.counter, i as u32);
            assert_eq!(h.name, "Intercom");
            assert_eq!(h.rate(), Some(48_000));
        }
        let more = sender.push(&[0.0; 2 * 300]);
        assert_eq!(Header::decode(&more[0]).expect("decoded").0.counter, 3);
    }

    #[test]
    fn the_counter_wraps_and_the_frame_is_cut_to_fit() {
        let mut sender = Sender::new("x", 48_000, 2, Format::I24, 1000).expect("sender");
        assert_eq!(sender.frame(), 239);
        sender.counter = u32::MAX;
        let packets = sender.push(&vec![0.0; 2 * 478]);
        assert_eq!(Header::decode(&packets[0]).expect("a").0.counter, u32::MAX);
        assert_eq!(Header::decode(&packets[1]).expect("b").0.counter, 0);
        assert!(Sender::new("x", 47_000, 2, Format::I16, 256).is_none());
        assert!(Sender::new("x", 48_000, 0, Format::I16, 256).is_none());
    }
}
