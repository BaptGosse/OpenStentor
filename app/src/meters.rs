//! Audio level meters computed from the console's USB audio.
//!
//! The console sends no levels over its control interface, so they are measured on the audio it
//! streams to the computer. On Linux the capture goes through PipeWire: [`find_captures`] reads
//! `pw-dump` to find the console's capture nodes and [`Meters`] records one of them with
//! `pw-record --raw`. On Windows and macOS `platform` reads the same channels through the sound
//! system and recognises the console with [`kind_from_name`].
//!
//! # Channel layout
//!
//! USB 1 exposes two capture PCMs. Device 0 is always a stereo pair; device 1 depends on the
//! multitrack mode, which the console advertises through its USB product id.
//!
//! | Product id     | Device 1 channels | Layout                                                        |
//! |----------------|-------------------|---------------------------------------------------------------|
//! | 0x0094, 0x0092 | 20                | main L/R, faders 1 to 6 L/R, virtual faders 1 to 3 L/R        |
//! | 0x0095, 0x0093 | 20                | Duo: main L/R, faders 1 to 4 L/R, virtual faders 1 to 5 L/R   |
//! | 0x0072, 0x0030 | 16                | main L/R, combos 1 to 4 (mono), Bluetooth, smart pads, system, chat, USB 2 (stereo) |
//! | 0x0037, 0x0078 | 2                 | main L/R                                                      |
//! | 0x0050, 0x0079 | 2                 | Duo: main L/R                                                 |
//!
//! The Duo's 20 channels are read from the ALSA UCM profile `RODECaster-Duo-Multitrack-Capture`
//! (`alsa-ucm-conf`), never checked on a real Duo. Its 16-channel layout, if the Duo has one
//! (ids 0x0073 and 0x004f), is not documented: it is shown as unknown channels. Both models have
//! 20 channels, so the product id and not the channel count tells them apart.
//!
//! The 20-channel layout (firmware 1.7.3 and later) follows faders, not sources: the source on
//! each fader comes from the console state. It was checked on a console running firmware 1.7.7:
//! main and the fader carrying music move together, mono microphones arrive with identical left
//! and right samples, unassigned faders are digital silence. The 16-channel layout comes from the
//! ALSA UCM profile and was not checked on hardware. Device 0 carries a stereo mix that contains
//! the programme (music was audible on it); it is assumed to be the USB 1 chat send. USB 2
//! (product id 0x0026) is a separate sound card with one stereo capture.

use std::time::Duration;

use openstentor_device::place::{Owner, Place, Thing};
use openstentor_device::{discovery, layout};
use serde_json::Value;

/// Level shown for silence, in dBFS.
pub const FLOOR_DB: f32 = -90.0;

/// Converts a linear amplitude to dBFS, clamped to [`FLOOR_DB`].
pub fn to_db(linear: f32) -> f32 {
    if linear > 0.0 { (20.0 * linear.log10()).max(FLOOR_DB) } else { FLOOR_DB }
}

/// Raw sample encoding, little endian.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFormat {
    F32,
    S16,
    S24,
    S32,
}

impl SampleFormat {
    /// Bytes per sample.
    pub fn bytes(self) -> usize {
        match self {
            SampleFormat::S16 => 2,
            SampleFormat::S24 => 3,
            SampleFormat::F32 | SampleFormat::S32 => 4,
        }
    }

    /// Name understood by `pw-record --format`.
    pub fn pipewire_name(self) -> &'static str {
        match self {
            SampleFormat::F32 => "f32",
            SampleFormat::S16 => "s16",
            SampleFormat::S24 => "s24",
            SampleFormat::S32 => "s32",
        }
    }

    /// Parses a SPA format name such as `S32LE` or `F32P`.
    pub fn from_spa(name: &str) -> Option<SampleFormat> {
        let name = name.to_ascii_uppercase();
        let base = name.strip_suffix('P').unwrap_or(&name);
        let base = base.strip_suffix("LE").unwrap_or(base);
        match base {
            "F32" => Some(SampleFormat::F32),
            "S16" => Some(SampleFormat::S16),
            "S24" => Some(SampleFormat::S24),
            "S32" => Some(SampleFormat::S32),
            _ => None,
        }
    }
}

/// Decodes little-endian samples to floats in [-1, 1], appending to `out`; a trailing partial
/// sample is ignored.
pub fn decode(format: SampleFormat, bytes: &[u8], out: &mut Vec<f32>) {
    let chunks = bytes.chunks_exact(format.bytes());
    out.reserve(chunks.len());
    match format {
        SampleFormat::F32 => out.extend(chunks.map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))),
        SampleFormat::S16 => {
            out.extend(chunks.map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) / 32_768.0))
        }
        SampleFormat::S24 => {
            out.extend(chunks.map(|c| (i32::from_le_bytes([0, c[0], c[1], c[2]]) >> 8) as f32 / 8_388_608.0))
        }
        SampleFormat::S32 => out.extend(
            chunks
                .map(|c| (f64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]])) / 2_147_483_648.0) as f32),
        ),
    }
}

/// Peak and mean square of one channel over a block, both linear.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockLevel {
    pub peak: f32,
    pub mean_square: f32,
}

/// Measures each channel of interleaved `samples`; a trailing partial frame is ignored.
pub fn measure(samples: &[f32], channels: usize) -> Vec<BlockLevel> {
    if channels == 0 {
        return Vec::new();
    }
    let mut peak = vec![0f32; channels];
    let mut sum = vec![0f64; channels];
    let frames = samples.chunks_exact(channels);
    let count = frames.len();
    for frame in frames {
        for (c, &s) in frame.iter().enumerate() {
            let s = if s.is_finite() { s } else { 0.0 };
            peak[c] = peak[c].max(s.abs());
            sum[c] += f64::from(s) * f64::from(s);
        }
    }
    peak.into_iter()
        .zip(sum)
        .map(|(peak, sum)| BlockLevel {
            peak,
            mean_square: if count == 0 { 0.0 } else { (sum / count as f64) as f32 },
        })
        .collect()
}

/// Meter behaviour over time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ballistics {
    /// Fall rate of the displayed peak, in dB per second; the rise is instant.
    pub peak_release_db_per_s: f32,
    /// Integration time constant of the RMS reading.
    pub rms_time_constant: Duration,
    /// How long the peak hold marker stays before falling.
    pub hold: Duration,
    /// Fall rate of the peak hold marker once the hold time is over, in dB per second.
    pub hold_release_db_per_s: f32,
    /// Linear sample magnitude counted as a clip.
    pub clip_level: f32,
    /// How long the clip indicator stays lit after the last clipped sample.
    pub clip_hold: Duration,
}

impl Default for Ballistics {
    fn default() -> Self {
        Ballistics {
            peak_release_db_per_s: 20.0,
            rms_time_constant: Duration::from_millis(300),
            hold: Duration::from_millis(1500),
            hold_release_db_per_s: 15.0,
            clip_level: 0.999,
            clip_hold: Duration::from_secs(2),
        }
    }
}

/// What a meter shows, in dBFS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub peak_db: f32,
    pub rms_db: f32,
    pub hold_db: f32,
    pub clip: bool,
}

impl Level {
    /// Silence.
    pub const SILENT: Level = Level { peak_db: FLOOR_DB, rms_db: FLOOR_DB, hold_db: FLOOR_DB, clip: false };

    /// Loudest of two readings, used to show a stereo pair on one meter.
    pub fn max(self, other: Level) -> Level {
        Level {
            peak_db: self.peak_db.max(other.peak_db),
            rms_db: self.rms_db.max(other.rms_db),
            hold_db: self.hold_db.max(other.hold_db),
            clip: self.clip || other.clip,
        }
    }

    /// Position of `db` on a meter scale from `floor_db` (0) to 0 dBFS (1).
    pub fn fraction(db: f32, floor_db: f32) -> f32 {
        if floor_db >= 0.0 { 0.0 } else { ((db - floor_db) / -floor_db).clamp(0.0, 1.0) }
    }
}

impl Default for Level {
    fn default() -> Self {
        Level::SILENT
    }
}

/// Ballistics state of one channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelMeter {
    peak_db: f32,
    mean_square: f32,
    hold_db: f32,
    hold_left: Duration,
    clip_left: Duration,
}

impl Default for ChannelMeter {
    fn default() -> Self {
        ChannelMeter {
            peak_db: FLOOR_DB,
            mean_square: 0.0,
            hold_db: FLOOR_DB,
            hold_left: Duration::ZERO,
            clip_left: Duration::ZERO,
        }
    }
}

impl ChannelMeter {
    /// Applies a block measured over `elapsed`.
    pub fn update(&mut self, block: BlockLevel, elapsed: Duration, ballistics: &Ballistics) {
        let dt = elapsed.as_secs_f32();
        let block_db = to_db(block.peak);

        let fallen = self.peak_db - ballistics.peak_release_db_per_s * dt;
        self.peak_db = block_db.max(fallen).max(FLOOR_DB);

        let tau = ballistics.rms_time_constant.as_secs_f32();
        let alpha = if tau > 0.0 { 1.0 - (-dt / tau).exp() } else { 1.0 };
        self.mean_square += (block.mean_square - self.mean_square) * alpha;

        if block_db >= self.hold_db {
            self.hold_db = block_db;
            self.hold_left = ballistics.hold;
        } else if self.hold_left >= elapsed {
            self.hold_left -= elapsed;
        } else {
            let falling = (elapsed - self.hold_left).as_secs_f32();
            self.hold_left = Duration::ZERO;
            self.hold_db = (self.hold_db - ballistics.hold_release_db_per_s * falling).max(block_db);
        }
        self.hold_db = self.hold_db.max(self.peak_db);

        if block.peak >= ballistics.clip_level {
            self.clip_left = ballistics.clip_hold;
        } else {
            self.clip_left = self.clip_left.saturating_sub(elapsed);
        }
    }

    /// Current reading.
    pub fn level(&self) -> Level {
        Level {
            peak_db: self.peak_db,
            rms_db: to_db(self.mean_square.max(0.0).sqrt()),
            hold_db: self.hold_db,
            clip: !self.clip_left.is_zero(),
        }
    }

    /// Turns the clip indicator off.
    pub fn reset_clip(&mut self) {
        self.clip_left = Duration::ZERO;
    }
}

/// Meters for every channel of an interleaved stream.
#[derive(Clone, Debug, PartialEq)]
pub struct MeterBank {
    channels: Vec<ChannelMeter>,
    rate: u32,
    ballistics: Ballistics,
}

impl MeterBank {
    pub fn new(channels: usize, rate: u32, ballistics: Ballistics) -> MeterBank {
        MeterBank { channels: vec![ChannelMeter::default(); channels], rate: rate.max(1), ballistics }
    }

    pub fn channels(&self) -> usize {
        self.channels.len()
    }

    /// Feeds interleaved samples, cut into blocks of at most 10 ms.
    pub fn process(&mut self, samples: &[f32]) {
        let width = self.channels.len();
        if width == 0 {
            return;
        }
        let block_frames = (self.rate as usize / 100).max(1);
        let whole = samples.len() / width * width;
        for block in samples[..whole].chunks(block_frames * width) {
            let elapsed = Duration::from_secs_f64((block.len() / width) as f64 / f64::from(self.rate));
            for (meter, level) in self.channels.iter_mut().zip(measure(block, width)) {
                meter.update(level, elapsed, &self.ballistics);
            }
        }
    }

    /// Lets time pass without audio, so that readings fall when the stream stalls.
    pub fn idle(&mut self, elapsed: Duration) {
        for meter in &mut self.channels {
            meter.update(BlockLevel::default(), elapsed, &self.ballistics);
        }
    }

    pub fn levels(&self) -> Vec<Level> {
        self.channels.iter().map(ChannelMeter::level).collect()
    }

    pub fn reset_clips(&mut self) {
        self.channels.iter_mut().for_each(ChannelMeter::reset_clip);
    }
}

/// What a capture channel carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    MainMix,
    /// Physical fader, from 1.
    Fader(u8),
    /// Virtual fader, from 1.
    VirtualFader(u8),
    /// Combo input, from 1 (16-channel layout only).
    Combo(u8),
    Bluetooth,
    SmartPads,
    System,
    Chat,
    Usb2,
    /// Stereo mix on the USB 1 chat interface (device 0).
    ChatSend,
    /// Stereo capture of the USB 2 port.
    Secondary,
    /// Channel of an unknown layout, from 0.
    Unknown(u16),
}

/// One meter's worth of channels in a capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    pub source: Source,
    pub left: usize,
    /// Second channel of a stereo track.
    pub right: Option<usize>,
}

impl Track {
    pub fn stereo(source: Source, left: usize) -> Track {
        Track { source, left, right: Some(left + 1) }
    }

    pub fn mono(source: Source, channel: usize) -> Track {
        Track { source, left: channel, right: None }
    }

    /// Combined reading of the track's channels, silent when they are out of range.
    pub fn level(&self, levels: &[Level]) -> Level {
        let left = levels.get(self.left).copied().unwrap_or_default();
        match self.right.and_then(|r| levels.get(r)) {
            Some(right) => left.max(*right),
            None => left,
        }
    }
}

/// Role of a console capture node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureKind {
    /// USB 1 device 1: main mix, plus per-fader or per-input tracks in multitrack mode.
    Multitrack,
    /// USB 1 device 0: the chat send.
    Chat,
    /// USB 2 port.
    Secondary,
}

/// A console capture node found in PipeWire.
#[derive(Clone, Debug, PartialEq)]
pub struct Capture {
    /// `node.name`, used as the `pw-record --target`.
    pub node_name: String,
    pub description: String,
    pub kind: CaptureKind,
    /// USB product id, such as 0x0094.
    pub product_id: Option<u16>,
    pub channels: usize,
    /// Channel positions such as `AUX0` or `FL`, one per channel when known.
    pub positions: Vec<String>,
    pub rate: u32,
    /// Native sample format of the node, when advertised.
    pub native_format: Option<SampleFormat>,
    /// `device.sysfs.path` of its sound card.
    pub sysfs: Option<String>,
}

/// The node of the made-up console, which no sound system has.
const DEMO_NODE: &str = "alsa_input.demo";

impl Capture {
    /// The multitrack input of the made-up console of the demo.
    pub fn demo(duo: bool) -> Capture {
        Capture {
            node_name: DEMO_NODE.into(),
            description: "RØDECaster".into(),
            kind: CaptureKind::Multitrack,
            product_id: Some(if duo { 0x0095 } else { 0x0094 }),
            channels: 20,
            positions: (0..20).map(|c| format!("AUX{c}")).collect(),
            rate: 48_000,
            native_format: None,
            sysfs: None,
        }
    }

    /// Its sound is made up: no program may be asked to record it, it would take another input.
    pub fn is_demo(&self) -> bool {
        self.node_name == DEMO_NODE
    }

    /// Where its sound card is plugged in.
    pub fn place(&self) -> Option<Place> {
        let path = self.sysfs.as_deref()?.trim_start_matches('/');
        Place::in_sysfs(std::path::Path::new("/sys"), path)
    }

    /// Meters to show for this capture, in console order.
    pub fn tracks(&self) -> Vec<Track> {
        tracks_for(self.kind, self.channels, self.product_id)
    }
}

/// Whether `product_id` is one of the Duo's.
pub fn is_duo(product_id: Option<u16>) -> bool {
    product_id.and_then(discovery::usb_id).is_some_and(|k| k.model == discovery::Model::Duo)
}

/// Faders and virtual faders of the console behind `product_id` (a Pro II when it is not known).
pub fn fader_counts(product_id: Option<u16>) -> (usize, usize) {
    let model = product_id.and_then(discovery::usb_id).and_then(|k| k.model.board());
    let physical = model.and_then(layout::Model::physical_faders).unwrap_or(6);
    let virtuals = model.and_then(layout::Model::virtual_faders).unwrap_or(3);
    (physical, virtuals)
}

/// Channel layout of a capture of `kind` with `channels` channels on a Pro II.
pub fn tracks(kind: CaptureKind, channels: usize) -> Vec<Track> {
    tracks_for(kind, channels, None)
}

/// Channel layout of a capture of `kind` with `channels` channels on the console behind
/// `product_id`.
pub fn tracks_for(kind: CaptureKind, channels: usize, product_id: Option<u16>) -> Vec<Track> {
    match (kind, channels, is_duo(product_id)) {
        (CaptureKind::Multitrack, 20, _) => {
            let (faders, virtuals) = fader_counts(product_id);
            let mut t = vec![Track::stereo(Source::MainMix, 0)];
            t.extend((1..=faders as u8).map(|f| Track::stereo(Source::Fader(f), 2 * usize::from(f))));
            t.extend((1..=virtuals as u8).map(|f| {
                Track::stereo(Source::VirtualFader(f), 2 * (1 + faders) + 2 * (usize::from(f) - 1))
            }));
            t
        }
        (CaptureKind::Multitrack, 16, false) => {
            let mut t = vec![Track::stereo(Source::MainMix, 0)];
            t.extend((1..=4u8).map(|c| Track::mono(Source::Combo(c), 1 + usize::from(c))));
            let stereo = [Source::Bluetooth, Source::SmartPads, Source::System, Source::Chat, Source::Usb2];
            t.extend(stereo.into_iter().enumerate().map(|(i, s)| Track::stereo(s, 6 + 2 * i)));
            t
        }
        (CaptureKind::Multitrack, 2, _) => vec![Track::stereo(Source::MainMix, 0)],
        (CaptureKind::Chat, 2, _) => vec![Track::stereo(Source::ChatSend, 0)],
        (CaptureKind::Secondary, 2, _) => vec![Track::stereo(Source::Secondary, 0)],
        _ => (0..channels)
            .step_by(2)
            .map(|c| Track {
                source: Source::Unknown(u16::try_from(c).unwrap_or(u16::MAX)),
                left: c,
                right: (c + 1 < channels).then_some(c + 1),
            })
            .collect(),
    }
}

const VENDOR: &str = "USB19f7:";

/// The second sound card of a console (USB 2): the Pro II's `0x0026` and the Duo's `0x004e`.
fn is_usb2(product_id: u16) -> bool {
    discovery::usb_id(product_id).is_some_and(|k| k.mode == discovery::UsbMode::SecondPort)
}

/// Finds the console capture nodes in `pw-dump` output, multitrack first.
///
/// For each sound card and PCM device the node with the most channels is kept, so that the full
/// multitrack node wins over the stereo nodes WirePlumber splits from it.
pub fn discover(pw_dump: &str) -> Result<Vec<Capture>, serde_json::Error> {
    let objects: Vec<Value> = serde_json::from_str(pw_dump)?;
    let devices: Vec<(u64, &Value)> = objects
        .iter()
        .filter(|o| o["type"] == "PipeWire:Interface:Device")
        .filter_map(|o| Some((o["id"].as_u64()?, &o["info"]["props"])))
        .collect();

    let mut found: Vec<(i64, i64, Capture)> = Vec::new();
    for object in objects.iter().filter(|o| o["type"] == "PipeWire:Interface:Node") {
        let props = &object["info"]["props"];
        if !props["media.class"].as_str().unwrap_or_default().starts_with("Audio/Source") {
            continue;
        }
        let device = props["device.id"]
            .as_u64()
            .and_then(|id| devices.iter().find(|(d, _)| *d == id))
            .map(|(_, d)| *d);
        let Some(product_id) = product_id(props).or_else(|| device.and_then(product_id)) else {
            continue;
        };
        let Some(node_name) = props["node.name"].as_str() else { continue };
        let format = object["info"]["params"]["EnumFormat"].get(0).unwrap_or(&Value::Null);
        let positions = positions(&props["audio.position"])
            .or_else(|| positions(&format["position"]))
            .unwrap_or_default();
        let channels = number(&props["audio.channels"])
            .or_else(|| number(&format["channels"]))
            .and_then(|c| usize::try_from(c).ok())
            .unwrap_or(positions.len());
        if channels == 0 {
            continue;
        }
        let pcm = number(&props["alsa.device"]).or_else(|| pcm_device(props["api.alsa.path"].as_str()));
        let card = number(&props["api.alsa.pcm.card"])
            .or_else(|| number(&props["alsa.card"]))
            .or_else(|| device.and_then(|d| number(&d["api.alsa.card"])))
            .unwrap_or(-1);
        let kind = if is_usb2(product_id) {
            CaptureKind::Secondary
        } else if pcm == Some(0) {
            CaptureKind::Chat
        } else {
            CaptureKind::Multitrack
        };
        let rate = number(&props["audio.rate"]).or_else(|| number(&format["rate"]));
        let capture = Capture {
            node_name: node_name.to_owned(),
            description: props["node.description"].as_str().unwrap_or(node_name).to_owned(),
            kind,
            product_id: Some(product_id),
            channels,
            positions,
            rate: rate.and_then(|r| u32::try_from(r).ok()).unwrap_or(48_000),
            native_format: format["format"]
                .as_str()
                .or_else(|| props["audio.format"].as_str())
                .and_then(SampleFormat::from_spa),
            sysfs: device
                .and_then(|d| d["device.sysfs.path"].as_str())
                .or_else(|| props["device.sysfs.path"].as_str())
                .map(str::to_owned),
        };
        let pcm = pcm.unwrap_or(-1);
        match found.iter_mut().find(|(c, p, other)| *c == card && *p == pcm && other.kind == kind) {
            Some(entry) if entry.2.channels < capture.channels => entry.2 = capture,
            Some(_) => {}
            None => found.push((card, pcm, capture)),
        }
    }
    let rank = |k: CaptureKind| match k {
        CaptureKind::Multitrack => 0,
        CaptureKind::Chat => 1,
        CaptureKind::Secondary => 2,
    };
    found.sort_by_key(|(card, _, c)| (rank(c.kind), *card));
    Ok(found.into_iter().map(|(_, _, c)| c).collect())
}

fn product_id(props: &Value) -> Option<u16> {
    if let Some(components) = props["alsa.components"].as_str() {
        let start = components.find(VENDOR)? + VENDOR.len();
        return u16::from_str_radix(components.get(start..start + 4)?, 16).ok();
    }
    let vendor = props["device.vendor.id"].as_str()?;
    if !vendor.eq_ignore_ascii_case("0x19f7") {
        return None;
    }
    let product = props["device.product.id"].as_str()?;
    u16::from_str_radix(product.trim_start_matches("0x").trim_start_matches("0X"), 16).ok()
}

fn number(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse().ok(),
        Value::Object(o) => o.get("default").and_then(number),
        _ => None,
    }
}

fn pcm_device(path: Option<&str>) -> Option<i64> {
    path?.rsplit_once(',')?.1.parse().ok()
}

fn positions(value: &Value) -> Option<Vec<String>> {
    let list: Vec<String> = match value {
        Value::Array(items) => items.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        Value::String(s) => s
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => return None,
    };
    (!list.is_empty()).then_some(list)
}

/// Role of a sound device from the name Windows or macOS gives it, `None` when it is not one of
/// the console's: `RODECaster Pro II Main Stereo`, `RODECaster Pro II Chat`.
pub fn kind_from_name(name: &str) -> Option<CaptureKind> {
    let name = name.to_lowercase().replace('ø', "o");
    if !name.contains("rodecaster") {
        None
    } else if name.contains("chat") {
        Some(CaptureKind::Chat)
    } else if name.contains("secondary") || name.contains("usb 2") {
        Some(CaptureKind::Secondary)
    } else {
        Some(CaptureKind::Multitrack)
    }
}

/// The capture nodes of one console. Without it, those of the only console there is.
pub fn captures_of(owner: Option<&Owner>) -> std::io::Result<Vec<Capture>> {
    let found = find_captures()?;
    let Some(owner) = owner else {
        let card = found.first().map(|c| c.sysfs.clone());
        let alone = found.iter().all(|c| Some(&c.sysfs) == card.as_ref());
        return Ok(if alone { found } else { Vec::new() });
    };
    let things: Vec<Thing> = found.iter().map(|c| Thing::at(c.place())).collect();
    let own = owner.own(&things).unwrap_or_default();
    Ok(found.into_iter().enumerate().filter(|(i, _)| own.contains(i)).map(|(_, c)| c).collect())
}

/// The capture nodes of every console. The demo has the made-up one only: it never looks at a real console.
pub fn find_captures() -> std::io::Result<Vec<Capture>> {
    captures_for(crate::paths::is_demo())
}

fn captures_for(demo: bool) -> std::io::Result<Vec<Capture>> {
    if demo { Ok(vec![Capture::demo(false)]) } else { system_captures() }
}

/// Runs `pw-dump` and reads the capture nodes of every console in its answer.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn system_captures() -> std::io::Result<Vec<Capture>> {
    use std::process::{Command, Stdio};
    let output = Command::new("pw-dump").stdin(Stdio::null()).stderr(Stdio::null()).output()?;
    if !output.status.success() {
        return Err(std::io::Error::other(format!("pw-dump failed: {}", output.status)));
    }
    discover(&String::from_utf8_lossy(&output.stdout)).map_err(std::io::Error::other)
}

/// The sound devices of every console, read through the sound system, multitrack first.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn system_captures() -> std::io::Result<Vec<Capture>> {
    crate::platform::captures()
}

pub use runner::{FrameCallback, Live, Meters, Snapshot};

mod runner {
    use std::io::{self, Read};
    use std::process::{Child, ChildStdout, Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use super::{Ballistics, Capture, Level, MeterBank, SampleFormat, decode};

    const FRAME: Duration = Duration::from_millis(33);
    const STALE: Duration = Duration::from_millis(100);
    const LATENCY_FRAMES: u32 = 1024;

    /// Latest readings of a running capture.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Snapshot {
        /// One reading per capture channel.
        pub levels: Vec<Level>,
        /// Frames measured since the start.
        pub frames: u64,
        /// False once the recorder has exited.
        pub running: bool,
    }

    /// Called from the reader thread with fresh readings.
    pub type FrameCallback = Box<dyn FnMut(&Snapshot) + Send>;

    /// The readings of a capture, fed by the thread that receives the audio.
    pub struct Live {
        bank: MeterBank,
        frames: u64,
        running: bool,
        updated: Instant,
        idled: Duration,
    }

    impl Live {
        pub fn new(channels: usize, rate: u32, ballistics: Ballistics) -> Live {
            Live {
                bank: MeterBank::new(channels, rate, ballistics),
                frames: 0,
                running: true,
                updated: Instant::now(),
                idled: Duration::ZERO,
            }
        }

        /// Measures interleaved samples.
        pub fn feed(&mut self, samples: &[f32]) {
            self.bank.process(samples);
            self.frames += (samples.len() / self.bank.channels().max(1)) as u64;
            self.updated = Instant::now();
            self.idled = Duration::ZERO;
        }

        /// No more audio will come.
        pub fn end(&mut self) {
            self.running = false;
        }

        /// Latest readings; they fall to silence when no audio arrives.
        pub fn snapshot(&mut self) -> Snapshot {
            let age = self.updated.elapsed();
            if age > STALE {
                self.bank.idle(age.saturating_sub(self.idled));
                self.idled = age;
            }
            Snapshot { levels: self.bank.levels(), frames: self.frames, running: self.running }
        }
    }

    /// Records audio with `pw-record` and keeps its meters up to date.
    ///
    /// The recorder is killed when the value is dropped.
    pub struct Meters {
        child: Child,
        shared: Arc<Mutex<Live>>,
        stop: Arc<AtomicBool>,
        thread: Option<JoinHandle<()>>,
    }

    impl Meters {
        /// Starts recording `capture`.
        pub fn start(capture: &Capture, ballistics: Ballistics) -> io::Result<Meters> {
            Meters::start_with(capture, ballistics, None)
        }

        /// Starts recording `capture`; `on_frame` is called from the reader thread at most every
        /// 33 ms while audio flows, and once more when the recorder exits.
        pub fn start_with(
            capture: &Capture,
            ballistics: Ballistics,
            on_frame: Option<FrameCallback>,
        ) -> io::Result<Meters> {
            Meters::from_command(
                pw_record(capture),
                capture.channels,
                capture.rate,
                SampleFormat::F32,
                ballistics,
                on_frame,
            )
        }

        /// Measures the raw interleaved audio that `command` writes to its standard output.
        pub fn from_command(
            mut command: Command,
            channels: usize,
            rate: u32,
            format: SampleFormat,
            ballistics: Ballistics,
            on_frame: Option<FrameCallback>,
        ) -> io::Result<Meters> {
            if channels == 0 {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "no channels to measure"));
            }
            let mut child =
                command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
            let Some(stdout) = child.stdout.take() else {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::other("recorder has no output"));
            };
            let shared = Arc::new(Mutex::new(Live::new(channels, rate, ballistics)));
            let stop = Arc::new(AtomicBool::new(false));
            let reader = Reader {
                stdout,
                channels,
                rate,
                format,
                shared: Arc::clone(&shared),
                stop: Arc::clone(&stop),
            };
            let thread = thread::spawn(move || reader.run(on_frame));
            Ok(Meters { child, shared, stop, thread: Some(thread) })
        }

        /// Latest readings; they fall to silence when no audio arrives.
        pub fn snapshot(&self) -> Snapshot {
            self.shared.lock().unwrap_or_else(PoisonError::into_inner).snapshot()
        }

        /// Turns every clip indicator off.
        pub fn reset_clips(&self) {
            self.shared.lock().unwrap_or_else(PoisonError::into_inner).bank.reset_clips();
        }

        /// False once the recorder has exited.
        pub fn is_running(&self) -> bool {
            self.shared.lock().unwrap_or_else(PoisonError::into_inner).running
        }
    }

    impl Drop for Meters {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = self.child.kill();
            let _ = self.child.wait();
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    fn pw_record(capture: &Capture) -> Command {
        let mut command = Command::new("pw-record");
        command.args([
            "--raw",
            "--target",
            &capture.node_name,
            "--rate",
            &capture.rate.to_string(),
            "--channels",
            &capture.channels.to_string(),
            "--format",
            SampleFormat::F32.pipewire_name(),
            "--latency",
            &LATENCY_FRAMES.to_string(),
        ]);
        if capture.positions.len() == capture.channels {
            command.args(["--channel-map", &capture.positions.join(",")]);
        }
        command.args([
            "-P",
            "{ application.name = \"OpenStentor\" node.name = \"openstentor-meters\" \
             media.name = \"Level meters\" node.dont-fallback = true node.dont-move = true \
             node.dont-reconnect = true stream.dont-remix = true }",
            "-",
        ]);
        command
    }

    struct Reader {
        stdout: ChildStdout,
        channels: usize,
        rate: u32,
        format: SampleFormat,
        shared: Arc<Mutex<Live>>,
        stop: Arc<AtomicBool>,
    }

    impl Reader {
        fn lock(&self) -> std::sync::MutexGuard<'_, Live> {
            self.shared.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn run(mut self, mut on_frame: Option<FrameCallback>) {
            let frame_bytes = self.channels * self.format.bytes();
            let mut buffer = vec![0u8; frame_bytes * (self.rate as usize / 100).max(1) * 4];
            let mut filled = 0;
            let mut samples = Vec::new();
            let mut last_call: Option<Instant> = None;
            while !self.stop.load(Ordering::SeqCst) {
                let n = match self.stdout.read(&mut buffer[filled..]) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                };
                filled += n;
                let whole = filled / frame_bytes * frame_bytes;
                if whole == 0 {
                    continue;
                }
                samples.clear();
                decode(self.format, &buffer[..whole], &mut samples);
                buffer.copy_within(whole..filled, 0);
                filled -= whole;
                let due = on_frame.is_some() && last_call.is_none_or(|t| t.elapsed() >= FRAME);
                let snapshot = {
                    let mut s = self.lock();
                    s.feed(&samples);
                    due.then(|| s.snapshot())
                };
                if let (Some(callback), Some(snapshot)) = (on_frame.as_mut(), snapshot) {
                    callback(&snapshot);
                    last_call = Some(Instant::now());
                }
            }
            let snapshot = {
                let mut s = self.lock();
                s.end();
                s.snapshot()
            };
            if let Some(callback) = on_frame.as_mut() {
                callback(&snapshot);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bank_after(samples: &[f32], channels: usize) -> Vec<Level> {
        let mut bank = MeterBank::new(channels, 48_000, Ballistics::default());
        bank.process(samples);
        bank.levels()
    }

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    fn block(peak: f32, mean_square: f32) -> BlockLevel {
        BlockLevel { peak, mean_square }
    }

    const MS10: Duration = Duration::from_millis(10);

    #[test]
    fn sound_devices_are_recognised_by_name() {
        assert_eq!(kind_from_name("Microphone (RODECaster Pro II Chat)"), Some(CaptureKind::Chat));
        assert_eq!(kind_from_name("RØDECaster Pro II Main Multitrack"), Some(CaptureKind::Multitrack));
        assert_eq!(kind_from_name("RODECaster Pro II Secondary"), Some(CaptureKind::Secondary));
        assert_eq!(kind_from_name("MacBook Pro Microphone"), None);
    }

    #[test]
    fn db_conversion_clamps_to_the_floor() {
        assert_eq!(to_db(1.0), 0.0);
        assert!(close(to_db(0.5), -6.0206, 1e-3));
        assert_eq!(to_db(0.0), FLOOR_DB);
        assert_eq!(to_db(-1.0), FLOOR_DB);
        assert_eq!(to_db(1e-9), FLOOR_DB);
    }

    #[test]
    fn decodes_every_format() {
        let mut out = Vec::new();
        decode(SampleFormat::S16, &[0x00, 0x80, 0xff, 0x7f, 0x00, 0x40, 0x01], &mut out);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], -1.0);
        assert!(close(out[1], 1.0, 1e-4));
        assert_eq!(out[2], 0.5);

        out.clear();
        decode(SampleFormat::S24, &[0x00, 0x00, 0x80, 0x00, 0x00, 0x40, 0xff, 0xff, 0xff], &mut out);
        assert_eq!(out[0], -1.0);
        assert_eq!(out[1], 0.5);
        assert!(close(out[2], -1.0 / 8_388_608.0, 1e-12));

        out.clear();
        decode(SampleFormat::S32, &[0, 0, 0, 0x80, 0, 0, 0, 0x40], &mut out);
        assert_eq!(out, [-1.0, 0.5]);

        out.clear();
        let mut bytes = 0.25f32.to_le_bytes().to_vec();
        bytes.extend((-0.75f32).to_le_bytes());
        decode(SampleFormat::F32, &bytes, &mut out);
        assert_eq!(out, [0.25, -0.75]);
    }

    #[test]
    fn spa_format_names() {
        assert_eq!(SampleFormat::from_spa("S32LE"), Some(SampleFormat::S32));
        assert_eq!(SampleFormat::from_spa("F32P"), Some(SampleFormat::F32));
        assert_eq!(SampleFormat::from_spa("s16le"), Some(SampleFormat::S16));
        assert_eq!(SampleFormat::from_spa("S24LE"), Some(SampleFormat::S24));
        assert_eq!(SampleFormat::from_spa("S24_32LE"), None);
        assert_eq!(SampleFormat::from_spa("U8"), None);
        assert_eq!(SampleFormat::S24.bytes(), 3);
        assert_eq!(SampleFormat::F32.pipewire_name(), "f32");
        assert_eq!(SampleFormat::S32.pipewire_name(), "s32");
    }

    #[test]
    fn measures_peak_and_rms_per_channel() {
        let samples = [0.5, 0.0, -0.5, 0.25, 0.5, 0.0, -0.5, -0.25, 0.9];
        let levels = measure(&samples, 2);
        assert_eq!(levels.len(), 2);
        assert_eq!(levels[0].peak, 0.5);
        assert!(close(levels[0].mean_square, 0.25, 1e-6));
        assert_eq!(levels[1].peak, 0.25);
        assert!(close(levels[1].mean_square, 0.03125, 1e-6));
        assert!(measure(&samples, 0).is_empty());
        assert_eq!(measure(&[], 3), vec![BlockLevel::default(); 3]);
    }

    #[test]
    fn non_finite_samples_count_as_silence() {
        let levels = measure(&[f32::NAN, f32::INFINITY, 0.5], 1);
        assert_eq!(levels[0].peak, 0.5);
    }

    #[test]
    fn full_scale_sine_reads_0_peak_and_minus_3_rms() {
        let samples: Vec<f32> =
            (0..144_000).map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin()).collect();
        let level = bank_after(&samples, 1)[0];
        assert!(close(level.peak_db, 0.0, 0.01));
        assert!(close(level.rms_db, -3.01, 0.05));
        assert_eq!(level.hold_db, level.peak_db);
    }

    #[test]
    fn silence_reads_the_floor() {
        assert_eq!(bank_after(&[0.0; 4800], 2)[1], Level::SILENT);
    }

    #[test]
    fn peak_rises_instantly_and_falls_at_the_release_rate() {
        let mut meter = ChannelMeter::default();
        let b = Ballistics::default();
        meter.update(block(1.0, 0.5), MS10, &b);
        assert_eq!(meter.level().peak_db, 0.0);
        meter.update(block(0.0, 0.0), Duration::from_millis(500), &b);
        assert!(close(meter.level().peak_db, -10.0, 1e-4));
        meter.update(block(0.5, 0.0), MS10, &b);
        assert!(close(meter.level().peak_db, -6.02, 0.01));
        meter.update(block(0.0, 0.0), Duration::from_secs(10), &b);
        assert_eq!(meter.level().peak_db, FLOOR_DB);
    }

    #[test]
    fn rms_integrates_with_the_time_constant() {
        let mut meter = ChannelMeter::default();
        let b = Ballistics::default();
        meter.update(block(1.0, 1.0), Duration::from_millis(300), &b);
        let expected = to_db((1.0 - (-1.0f32).exp()).sqrt());
        assert!(close(meter.level().rms_db, expected, 1e-3));
        for _ in 0..100 {
            meter.update(block(1.0, 1.0), Duration::from_millis(33), &b);
        }
        assert!(close(meter.level().rms_db, 0.0, 0.01));
        let instant = Ballistics { rms_time_constant: Duration::ZERO, ..b };
        meter.update(block(0.5, 0.25), MS10, &instant);
        assert!(close(meter.level().rms_db, -6.02, 0.01));
    }

    #[test]
    fn hold_waits_then_falls() {
        let mut meter = ChannelMeter::default();
        let b = Ballistics::default();
        meter.update(block(0.5, 0.0), MS10, &b);
        let top = meter.level().hold_db;
        meter.update(block(0.0, 0.0), Duration::from_millis(1000), &b);
        assert_eq!(meter.level().hold_db, top);
        assert!(meter.level().peak_db < top);
        meter.update(block(0.0, 0.0), Duration::from_millis(1000), &b);
        assert!(close(meter.level().hold_db, top - 15.0 * 0.5, 1e-3));
        meter.update(block(0.1, 0.0), Duration::from_secs(60), &b);
        assert!(close(meter.level().hold_db, -20.0, 1e-3));
    }

    #[test]
    fn hold_never_sits_below_the_peak() {
        let b = Ballistics { hold: Duration::ZERO, hold_release_db_per_s: 1000.0, ..Ballistics::default() };
        let mut meter = ChannelMeter::default();
        meter.update(block(1.0, 0.0), MS10, &b);
        meter.update(block(0.0, 0.0), Duration::from_millis(100), &b);
        let level = meter.level();
        assert!(level.hold_db >= level.peak_db);
    }

    #[test]
    fn clip_latches_for_the_clip_hold() {
        let mut meter = ChannelMeter::default();
        let b = Ballistics::default();
        meter.update(block(0.99, 0.0), MS10, &b);
        assert!(!meter.level().clip);
        meter.update(block(1.0, 0.0), MS10, &b);
        assert!(meter.level().clip);
        meter.update(block(0.0, 0.0), Duration::from_millis(1900), &b);
        assert!(meter.level().clip);
        meter.update(block(0.0, 0.0), Duration::from_millis(200), &b);
        assert!(!meter.level().clip);
        meter.update(block(1.2, 0.0), MS10, &b);
        meter.reset_clip();
        assert!(!meter.level().clip);
    }

    #[test]
    fn bank_splits_channels_and_ignores_partial_frames() {
        let mut samples = Vec::new();
        for _ in 0..960 {
            samples.extend([0.5, -1.0, 0.0]);
        }
        samples.push(1.0);
        let levels = bank_after(&samples, 3);
        assert!(close(levels[0].peak_db, -6.02, 0.01));
        assert!(!levels[0].clip);
        assert_eq!(levels[1].peak_db, 0.0);
        assert!(levels[1].clip);
        assert_eq!(levels[2], Level::SILENT);
    }

    #[test]
    fn bank_falls_while_idle_and_resets_clips() {
        let mut bank = MeterBank::new(1, 48_000, Ballistics::default());
        bank.process(&[1.0; 480]);
        assert_eq!(bank.channels(), 1);
        bank.idle(Duration::from_secs(10));
        let level = bank.levels()[0];
        assert_eq!(level.peak_db, FLOOR_DB);
        assert!(!level.clip);
        bank.process(&[1.0; 480]);
        assert!(bank.levels()[0].clip);
        bank.reset_clips();
        assert!(!bank.levels()[0].clip);
        let mut empty = MeterBank::new(0, 0, Ballistics::default());
        empty.process(&[1.0; 4]);
        assert!(empty.levels().is_empty());
    }

    #[test]
    fn ballistics_do_not_depend_on_block_size() {
        let mut fine = MeterBank::new(1, 48_000, Ballistics::default());
        let mut coarse = fine.clone();
        let mut signal = vec![0.8f32; 4800];
        signal.extend(std::iter::repeat_n(0.0, 48_000));
        for chunk in signal.chunks(160) {
            fine.process(chunk);
        }
        coarse.process(&signal);
        let (a, b) = (fine.levels()[0], coarse.levels()[0]);
        assert!(close(a.peak_db, b.peak_db, 0.01));
        assert!(close(a.rms_db, b.rms_db, 0.1));
        assert!(close(a.hold_db, b.hold_db, 0.01));
    }

    #[test]
    fn level_helpers() {
        let a = Level { peak_db: -10.0, rms_db: -20.0, hold_db: -5.0, clip: false };
        let b = Level { peak_db: -12.0, rms_db: -18.0, hold_db: -8.0, clip: true };
        assert_eq!(a.max(b), Level { peak_db: -10.0, rms_db: -18.0, hold_db: -5.0, clip: true });
        assert_eq!(Level::fraction(-45.0, -90.0), 0.5);
        assert_eq!(Level::fraction(3.0, -60.0), 1.0);
        assert_eq!(Level::fraction(-100.0, -60.0), 0.0);
        assert_eq!(Level::fraction(-10.0, 0.0), 0.0);
        assert_eq!(Level::default(), Level::SILENT);
    }

    #[test]
    fn dynamic_multitrack_layout_follows_faders() {
        let t = tracks(CaptureKind::Multitrack, 20);
        assert_eq!(t.len(), 10);
        assert_eq!(t[0], Track { source: Source::MainMix, left: 0, right: Some(1) });
        assert_eq!(t[1], Track { source: Source::Fader(1), left: 2, right: Some(3) });
        assert_eq!(t[6], Track { source: Source::Fader(6), left: 12, right: Some(13) });
        assert_eq!(t[7], Track { source: Source::VirtualFader(1), left: 14, right: Some(15) });
        assert_eq!(t[9], Track { source: Source::VirtualFader(3), left: 18, right: Some(19) });
    }

    #[test]
    fn the_duo_has_four_faders_and_five_virtual_ones_in_the_same_twenty_channels() {
        let t = tracks_for(CaptureKind::Multitrack, 20, Some(0x0095));
        assert_eq!(t.len(), 10);
        assert_eq!(t[0], Track { source: Source::MainMix, left: 0, right: Some(1) });
        assert_eq!(t[4], Track { source: Source::Fader(4), left: 8, right: Some(9) });
        assert_eq!(t[5], Track { source: Source::VirtualFader(1), left: 10, right: Some(11) });
        assert_eq!(t[9], Track { source: Source::VirtualFader(5), left: 18, right: Some(19) });
        assert_eq!(tracks_for(CaptureKind::Multitrack, 20, Some(0x0093)), t);
        assert_eq!(
            tracks_for(CaptureKind::Multitrack, 20, Some(0x0094)),
            tracks(CaptureKind::Multitrack, 20)
        );
        assert_ne!(t, tracks(CaptureKind::Multitrack, 20));
        assert_eq!(fader_counts(Some(0x0095)), (4, 5));
        assert_eq!(fader_counts(Some(0x0094)), (6, 3));
        assert_eq!(fader_counts(None), (6, 3));
    }

    #[test]
    fn a_duo_in_a_mode_without_a_documented_layout_shows_unknown_channels() {
        let t = tracks_for(CaptureKind::Multitrack, 16, Some(0x0073));
        assert!(t.iter().all(|t| matches!(t.source, Source::Unknown(_))));
        assert_eq!(tracks_for(CaptureKind::Multitrack, 2, Some(0x0079)), [Track::stereo(Source::MainMix, 0)]);
        assert!(is_usb2(0x0026) && is_usb2(0x004e) && !is_usb2(0x0094) && !is_usb2(0x0abc));
        assert!(is_duo(Some(0x004e)) && !is_duo(Some(0x0026)) && !is_duo(None));
    }

    #[test]
    fn legacy_multitrack_layout_has_mono_combos() {
        let t = tracks(CaptureKind::Multitrack, 16);
        assert_eq!(t.len(), 10);
        assert_eq!(t[1], Track { source: Source::Combo(1), left: 2, right: None });
        assert_eq!(t[4], Track { source: Source::Combo(4), left: 5, right: None });
        assert_eq!(t[5], Track { source: Source::Bluetooth, left: 6, right: Some(7) });
        assert_eq!(t[9], Track { source: Source::Usb2, left: 14, right: Some(15) });
    }

    #[test]
    fn other_layouts() {
        assert_eq!(tracks(CaptureKind::Multitrack, 2), [Track::stereo(Source::MainMix, 0)]);
        assert_eq!(tracks(CaptureKind::Chat, 2), [Track::stereo(Source::ChatSend, 0)]);
        assert_eq!(tracks(CaptureKind::Secondary, 2), [Track::stereo(Source::Secondary, 0)]);
        let odd = tracks(CaptureKind::Multitrack, 5);
        assert_eq!(odd.len(), 3);
        assert_eq!(odd[2], Track { source: Source::Unknown(4), left: 4, right: None });
    }

    #[test]
    fn track_level_combines_its_channels() {
        let loud = Level { peak_db: -1.0, rms_db: -9.0, hold_db: -1.0, clip: false };
        let levels = [Level::SILENT, loud];
        assert_eq!(Track::stereo(Source::MainMix, 0).level(&levels), loud);
        assert_eq!(Track::mono(Source::Combo(1), 0).level(&levels), Level::SILENT);
        assert_eq!(Track::stereo(Source::Fader(1), 4).level(&levels), Level::SILENT);
    }

    #[test]
    fn spa_values() {
        assert_eq!(number(&serde_json::json!({"default": 48000, "min": 1})), Some(48000));
        assert_eq!(number(&serde_json::json!("20")), Some(20));
        assert_eq!(number(&Value::Null), None);
        assert_eq!(pcm_device(Some("hw:II,1")), Some(1));
        assert_eq!(pcm_device(Some("hw:3")), None);
        assert_eq!(positions(&serde_json::json!("[ FL FR ]")), Some(vec!["FL".into(), "FR".into()]));
        assert_eq!(positions(&serde_json::json!("[AUX0,AUX1]")), Some(vec!["AUX0".into(), "AUX1".into()]));
        assert_eq!(positions(&serde_json::json!(["AUX0"])), Some(vec!["AUX0".into()]));
        assert_eq!(positions(&serde_json::json!("[]")), None);
        let device = serde_json::json!({"device.vendor.id": "0x19f7", "device.product.id": "0x0094"});
        assert_eq!(product_id(&device), Some(0x0094));
        assert_eq!(product_id(&serde_json::json!({"device.vendor.id": "0x1234"})), None);
        assert_eq!(product_id(&serde_json::json!({"alsa.components": "USB19f7:0026"})), Some(0x0026));
        assert_eq!(product_id(&serde_json::json!({"alsa.components": "USB046d:0a44"})), None);
    }
}
