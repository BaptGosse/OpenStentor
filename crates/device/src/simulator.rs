use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use openstentor_protocol::usb::{self, REPORT_ID_IN, REPORT_SIZE, Reassembler};
use openstentor_protocol::{Change, Node, Value, apply, decode, encode};
use serde_json::Value as Json;

mod quirks;
mod reader;

pub use self::quirks::Quirks;
pub use self::reader::SimulatedReader;

use crate::controls::{self, Strip};
use crate::layout::{Layout, Model};
use crate::level::{Anchored, FADER_STEPS};
use crate::mixes;
use crate::place::{Doubt, Owner, Thing};
use crate::recordings::{self, RecorderState};
use crate::transfer::{self, Storage, Volume, VolumeKind};
use crate::transport::Transport;

/// State of a RØDECaster Pro II on firmware 1.7.7, reduced to numbers, booleans and invented
/// strings by `tools/sanitize_state.py`.
const FIXTURE: &str = include_str!("../fixtures/rodecaster-pro-ii-1.7.7.json");

/// Where the sliders of the physical faders stand in [`SimulatedConsole::realistic`], in steps of a
/// fader. Like a real console, the simulated one leaves their `faderLevel` at 0: their place only shows
/// in the anchors of the source they play.
const SLIDERS: [i32; controls::PHYSICAL_FADERS] = [96, 84, 78, 70, 58, 64];

/// `faderLevel` of the two faders that are physical on a Pro II and virtual on a Duo.
const DUO_VIRTUAL_LEVELS: [i32; 2] = [50, 72];

/// `PADBUTTON` nodes of a Duo: six pads in each of the eight banks.
const DUO_PAD_BUTTONS: usize = 48;

/// Listen buttons of a Duo: one for each physical fader.
const DUO_LISTEN_BUTTONS: usize = 4;

/// `padIdx` of the first factory video pad of a Duo (42 user pads before it), and of a Pro II.
const DUO_FIRST_VIDEO_PAD: i64 = 42;
const PRO_II_FIRST_VIDEO_PAD: i64 = 56;

/// `channelInputSource` of the ten channels of a Duo, after the default assignment of its guide:
/// two inputs, Bluetooth, smart pads, USB 1, USB 1 chat, USB 2, then the Game and Music virtual
/// devices, one free channel.
const DUO_SOURCES: [i32; 10] = [0, 1, 10, 11, 7, 8, 9, 12, 13, -1];

/// Strip whose outputs are set apart from its hardware fader in [`SimulatedConsole::realistic`].
const OFFSET_STRIP: usize = 4;
const OFFSET_LEVEL: f32 = 0.25;

/// Playing time of a sound pad.
const PAD_LENGTH: Duration = Duration::from_secs(3);
const TICK: Duration = Duration::from_millis(100);

/// `(name, storageVolumeState, storageVolumeRecDestination)` of the volumes in
/// [`SimulatedConsole::realistic`], as read on a console with an SD card inserted.
const VOLUMES: [(&str, &str, bool); 3] = [
    ("SD card", "128171769856|128151715840|1|1|1", true),
    ("USB", "0|0|0|0|0", false),
    ("Internal", "5277638656|5241630720|0|1|1", false),
];

/// `(created_ms, duration_s)` of the recordings on the SD card of [`SimulatedConsole::realistic`].
const RECORDINGS: [(i64, f64); 3] =
    [(1_793_134_512_000, 7.44333), (1_793_480_290_000, 1843.2), (1_793_793_600_000, 3121.5)];

const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// An in-memory console that speaks the real protocol: it answers the name request,
/// sends a full sync when a session opens and applies property writes without echoing them,
/// like the real console.
pub struct SimulatedConsole {
    pub name: String,
    pub tree: Option<Node>,
    pub received: Vec<Change>,
    session_open: bool,
    playing: Vec<(Vec<usize>, Instant)>,
    last_tick: Option<Instant>,
    inbound: Reassembler,
    outbound: VecDeque<Vec<u8>>,
    volume: Option<SimulatedVolume>,
    card: Option<SimulatedVolume>,
    recording_since: Option<Instant>,
    markers: usize,
    /// Where the player stands: seconds at `since`, and whether it runs.
    player: Option<PlayerClock>,
    /// Where each physical fader stands, from 0 to 1.
    sliders: Vec<f32>,
    /// Behaviour of a real console that is off by default.
    pub quirks: Quirks,
    /// What the console did by itself and has not told yet.
    late: Vec<(Instant, Change)>,
}

/// The position of the simulated player, which runs from `since` while it plays.
#[derive(Clone, Copy, Debug)]
struct PlayerClock {
    from_s: f64,
    since: Option<Instant>,
}

impl PlayerClock {
    fn at(&self, now: Instant) -> f64 {
        self.from_s + self.since.map_or(0.0, |s| now.saturating_duration_since(s).as_secs_f64())
    }
}

#[derive(Debug, Default)]
struct VolumeState {
    exposed: bool,
    mounted: bool,
    remounts: usize,
    ejected_while_mounted: usize,
}

/// A folder standing for the console's pad storage: it is reachable only while the console is in
/// transfer mode, like the USB volume of the real console.
#[derive(Clone, Debug)]
pub struct SimulatedVolume {
    root: PathBuf,
    state: Arc<Mutex<VolumeState>>,
    mode: i32,
}

impl SimulatedVolume {
    /// Uses `root` as the volume, creating `root/pads` when missing.
    pub fn new(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(root.join(transfer::PADS_DIR))?;
        Ok(SimulatedVolume { root, state: Arc::default(), mode: transfer::TRANSFER_ON })
    }

    /// Uses `root` as the SD card: exposed in transfer mode 1, holding `RODECaster/<folder>/` for
    /// each recording of [`SimulatedConsole::realistic`], with short real WAV files.
    pub fn card(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        std::fs::create_dir_all(root.join(crate::sdcard::RECORDINGS_DIR))?;
        let card = SimulatedVolume { root, state: Arc::default(), mode: transfer::TRANSFER_SD };
        card.seed_recordings()?;
        Ok(card)
    }

    /// Writes the recordings of the demo card that are missing: a stereo mix for each, and tracks
    /// in a `Multitrack` folder for the second one. Existing files are left alone.
    pub fn seed_recordings(&self) -> io::Result<usize> {
        let mut written = 0;
        for (i, (created, duration)) in RECORDINGS.into_iter().enumerate() {
            let uid = i as i64 + 1;
            let dir = self.root.join(crate::sdcard::RECORDINGS_DIR).join(recording_folder(uid, created));
            let seconds = duration.min(DEMO_RECORDING_SECONDS);
            let mut files: Vec<(&str, u16, u32)> = vec![("Stereo Mix.wav", 2, 0)];
            if uid == 2 {
                files.extend([
                    ("Multitrack/Mic 1.wav", 1, 1),
                    ("Multitrack/Mic 2.wav", 1, 2),
                    ("Multitrack/Music.wav", 2, 3),
                ]);
            }
            for (name, channels, seed) in files {
                let path = dir.join(name);
                if path.exists() {
                    continue;
                }
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&path, demo_recording(channels, seconds, uid as u32 * 10 + seed))?;
                written += 1;
            }
        }
        Ok(written)
    }

    fn state(&self) -> MutexGuard<'_, VolumeState> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// True while the console is in transfer mode.
    pub fn is_exposed(&self) -> bool {
        self.state().exposed
    }

    pub fn is_mounted(&self) -> bool {
        self.state().mounted
    }

    /// Number of `remountPadStorage` requests received.
    pub fn remounts(&self) -> usize {
        self.state().remounts
    }

    /// Times the console left transfer mode while the computer still had the volume mounted.
    pub fn ejected_while_mounted(&self) -> usize {
        self.state().ejected_while_mounted
    }

    /// The file a `padFilePath` refers to.
    pub fn file(&self, console_path: &str) -> Option<PathBuf> {
        transfer::volume_file(&self.root, console_path)
    }

    /// Writes a short synthetic sound for every sound pad of `tree` whose file is missing.
    /// Existing files are left alone. Returns the number of files written.
    pub fn seed_sounds(&self, tree: &Node) -> io::Result<usize> {
        let mut written = 0;
        for pad in crate::pads::pads(tree) {
            if pad.kind != crate::pads::PadType::Sound {
                continue;
            }
            let Some(path) = self.file(&pad.file_path) else { continue };
            if path.exists() {
                continue;
            }
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&path, demo_sound(pad.index.max(0) as u32))?;
            written += 1;
        }
        Ok(written)
    }

    /// The transfer mode that exposes this volume.
    pub fn mode(&self) -> i32 {
        self.mode
    }

    /// Mounts the volume when the console exposes it; it stays valid while it is both.
    fn mount(&self) -> Option<Volume> {
        {
            let mut state = self.state();
            if !state.exposed {
                return None;
            }
            state.mounted = true;
        }
        let this = self.clone();
        Some(Volume::new(self.root.clone(), move || {
            let state = this.state();
            let there = state.exposed && state.mounted;
            there.then_some(()).ok_or_else(|| transfer::Error::Replaced(this.root.clone()))
        }))
    }

    /// Lends the volume to the computer or takes it back, as the console does when its transfer mode
    /// changes.
    pub fn set_exposed(&self, exposed: bool) {
        let mut state = self.state();
        if !exposed && state.exposed && state.mounted {
            state.ejected_while_mounted += 1;
            state.mounted = false;
        }
        state.exposed = exposed;
    }

    fn remount(&self) {
        self.state().remounts += 1;
    }
}

impl Storage for SimulatedVolume {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, transfer::Error> {
        let deadline = Instant::now() + timeout;
        loop {
            if cancelled() {
                return Err(transfer::Error::Cancelled);
            }
            if let Some(volume) = self.mount() {
                return Ok(volume);
            }
            if Instant::now() >= deadline {
                return Err(transfer::Error::VolumeNotFound);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn detach(&mut self) -> Result<(), transfer::Error> {
        self.state().mounted = false;
        Ok(())
    }

    fn release(&mut self) -> Result<(), transfer::Error> {
        self.detach()
    }
}

/// The disks of a simulated computer: the volumes of every simulated console, each with where it
/// is plugged in. Storage made from them follows the rules of a real computer, so that one console
/// can be mistaken for another as easily. Clones share the same disks.
#[derive(Clone, Debug, Default)]
pub struct SimulatedDisks {
    disks: Arc<Mutex<Vec<(Thing, SimulatedVolume)>>>,
}

impl SimulatedDisks {
    /// Adds a volume, visible while its console exposes it.
    pub fn add(&self, thing: Thing, volume: SimulatedVolume) {
        self.disks.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((thing, volume));
    }

    /// The storage of `owner`, found among all the disks.
    pub fn storage(&self, owner: Owner, kind: VolumeKind) -> SimulatedStorage {
        SimulatedStorage { disks: self.clone(), owner, kind, attached: None }
    }

    fn exposed(&self, kind: VolumeKind) -> Vec<(Thing, SimulatedVolume)> {
        let disks = self.disks.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        disks.iter().filter(|(_, v)| v.mode() == kind.mode() && v.is_exposed()).cloned().collect()
    }
}

/// The storage of one simulated console. See [`SimulatedDisks`].
#[derive(Debug)]
pub struct SimulatedStorage {
    disks: SimulatedDisks,
    owner: Owner,
    kind: VolumeKind,
    attached: Option<SimulatedVolume>,
}

impl Storage for SimulatedStorage {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, transfer::Error> {
        let deadline = Instant::now() + timeout;
        let mut doubt = None;
        loop {
            if cancelled() {
                return Err(transfer::Error::Cancelled);
            }
            let mut exposed = self.disks.exposed(self.kind);
            let things: Vec<Thing> = exposed.iter().map(|(thing, _)| thing.clone()).collect();
            match self.owner.own(&things).map(|own| own.first().copied()) {
                Ok(Some(i)) => {
                    let (thing, disk) = exposed.swap_remove(i);
                    if let Some(volume) = disk.mount() {
                        self.attached = Some(disk);
                        let (owner, kind) = (self.owner.clone(), self.kind);
                        let root = volume.root()?.to_path_buf();
                        return Ok(Volume::new(root, move || {
                            volume.root()?;
                            owner
                                .claim(&thing)
                                .map(|_| ())
                                .map_err(|doubt| transfer::Error::NotOwned { volume: kind, doubt })
                        }));
                    }
                }
                Ok(None) => doubt = None,
                Err(d) => doubt = Some(d),
            }
            if Instant::now() >= deadline {
                return Err(doubt.map_or(transfer::Error::VolumeNotFound, |doubt| {
                    transfer::Error::NotOwned { volume: self.kind, doubt }
                }));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn detach(&mut self) -> Result<(), transfer::Error> {
        match self.attached.take() {
            Some(mut volume) => volume.detach(),
            None => Ok(()),
        }
    }

    fn release(&mut self) -> Result<(), transfer::Error> {
        let (things, volumes): (Vec<Thing>, Vec<SimulatedVolume>) =
            self.disks.exposed(self.kind).into_iter().filter(|(_, volume)| volume.is_mounted()).unzip();
        let own = match self.owner.own(&things) {
            Err(Doubt::OtherConsole | Doubt::Gone) => Vec::new(),
            own => own.map_err(|doubt| transfer::Error::NotOwned { volume: self.kind, doubt })?,
        };
        self.attached = None;
        own.into_iter().filter_map(|i| volumes.get(i).cloned()).try_for_each(|mut volume| volume.detach())
    }
}

/// A WAV file in the console format, 1.5 to 3.5 seconds long, whose shape depends on `seed`.
pub fn demo_sound(seed: u32) -> Vec<u8> {
    let rate = transfer::SAMPLE_RATE as f32;
    let seconds = 1.5 + (seed % 5) as f32 * 0.5;
    let frames = (seconds * rate) as usize;
    let mut noise = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    let pitch = 110.0 * (1.0 + (seed % 7) as f32 * 0.25);
    let mut data = Vec::with_capacity(frames * 6);
    for i in 0..frames {
        let t = i as f32 / rate;
        let shape = match seed % 3 {
            0 => (t * 3.0).min(1.0) * (1.0 - t / seconds),
            1 => (-t * 2.5).exp(),
            _ => 0.5 + 0.5 * (t * 6.0).sin().abs() * (1.0 - t / seconds),
        };
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let grain = (noise >> 8) as f32 / 16_777_216.0 - 0.5;
        let tone = (t * pitch * std::f32::consts::TAU).sin();
        let value = (shape * (0.7 * tone + 0.3 * grain) * 0.9).clamp(-1.0, 1.0);
        let sample = ((value * 8_388_607.0) as i32).to_le_bytes();
        for _ in 0..2 {
            data.extend_from_slice(&sample[..3]);
        }
    }
    let mut out = transfer::wav_header(data.len() as u32).to_vec();
    out.extend_from_slice(&data);
    out
}

fn int(v: i32) -> Value {
    Value::Int(v)
}

fn text(s: &str) -> Value {
    Value::String(s.to_string())
}

fn node(name: &str, props: Vec<(&str, Value)>) -> Node {
    Node {
        name: name.into(),
        props: props.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        children: vec![],
    }
}

fn from_fixture(json: &Json) -> Node {
    let mut node = Node::new(json.get("n").and_then(Json::as_str).unwrap_or_default());
    for entry in json.get("p").and_then(Json::as_array).into_iter().flatten() {
        let (Some(key), Some(raw)) = (entry.get(0).and_then(Json::as_str), entry.get(1)) else { continue };
        let value = match raw {
            Json::Bool(b) => Value::Bool(*b),
            Json::Number(n) => match n.as_i64().and_then(|i| i32::try_from(i).ok()) {
                Some(i) => Value::Int(i),
                None => Value::Double(n.as_f64().unwrap_or_default()),
            },
            Json::String(s) => Value::String(s.clone()),
            _ => Value::Binary(Vec::new()),
        };
        node.props.push((key.to_string(), value));
    }
    for child in json.get("c").and_then(Json::as_array).into_iter().flatten() {
        node.children.push(from_fixture(child));
    }
    node
}

/// `(year, month, day)` of a day counted from the Unix epoch.
fn civil_date(days: i64) -> (i64, usize, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month as usize, day)
}

fn mix_bits(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Folder of a recording on the SD card, such as `2 - 31 Oct 2026`.
fn recording_folder(uid: i64, created_ms: i64) -> String {
    let (year, month, day) = civil_date(created_ms.div_euclid(86_400_000));
    format!("{uid} - {day} {} {year}", MONTHS[(month + 11) % 12])
}

/// Longest audio file written to the demo card, in seconds.
const DEMO_RECORDING_SECONDS: f64 = 6.0;

/// A WAV file of `channels` channels, 24 bits at 48 kHz, `seconds` long: a few notes over noise.
pub fn demo_recording(channels: u16, seconds: f64, seed: u32) -> Vec<u8> {
    let rate = transfer::SAMPLE_RATE as f64;
    let frames = (seconds.max(0.5) * rate) as usize;
    let mut noise = seed.wrapping_mul(2_654_435_761).wrapping_add(7);
    let pitch = 140.0 * (1.0 + (seed % 5) as f64 * 0.3);
    let mut data = Vec::with_capacity(frames * usize::from(channels) * 3);
    for i in 0..frames {
        let t = i as f64 / rate;
        let swell = (0.5 + 0.5 * (t * 1.7 + f64::from(seed)).sin()).powi(2);
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let grain = f64::from(noise >> 8) / 16_777_216.0 - 0.5;
        for c in 0..channels {
            let tone = (t * pitch * (1.0 + f64::from(c) * 0.01) * std::f64::consts::TAU).sin();
            let v = (swell * (0.6 * tone + 0.15 * grain)).clamp(-1.0, 1.0);
            let sample = ((v * 8_388_607.0) as i32).to_le_bytes();
            data.extend_from_slice(&sample[..3]);
        }
    }
    let mut out = crate::wavwriter::pcm_header(
        crate::audio::Encoding::Pcm,
        channels,
        transfer::SAMPLE_RATE,
        24,
        data.len() as u64,
    )
    .to_vec();
    out.extend_from_slice(&data);
    out
}

/// A `RECORDING` node shaped like the console's, in a dated folder of the SD card.
fn recording_node(uid: i64, created_ms: i64, duration_s: f64) -> Node {
    let uuid = format!("{:016x}{:016x}", mix_bits(uid as u64), mix_bits(created_ms as u64));
    let folder = recording_folder(uid, created_ms);
    let content = format!(
        "Recording {uid}|{uuid}|/Application/sd-card-mount/RODECaster/{folder}/Stereo Mix.wav||{created_ms}|{duration_s:.5}|1|1|0|0|0|1|1|0"
    );
    node("RECORDING", vec![("recordingContent", text(&content)), ("recordingUID", int(uid as i32))])
}

/// `storageVolumeState` with `bytes` fewer free bytes, other fields unchanged.
fn consume(state: &str, bytes: u64) -> Option<String> {
    let mut parts: Vec<String> = state.split('|').map(str::to_string).collect();
    let free: u64 = parts.get(1)?.trim().parse().ok()?;
    parts[1] = free.saturating_sub(bytes).to_string();
    Some(parts.join("|"))
}

fn seed_storage(root: &mut Node) {
    if let Some((path, _)) = root.find("SYSTEM")
        && let Some(sys) = root.at_mut(&path)
    {
        sys.set("lastRecordingID", int(RECORDINGS.len() as i32));
        let volumes: Vec<usize> = sys.children_named("STORAGEVOLUME").map(|(i, _)| i).collect();
        for (index, (name, state, destination)) in volumes.into_iter().zip(VOLUMES) {
            let volume = &mut sys.children[index];
            volume.set("storageVolumeName", text(name));
            volume.set("storageVolumeState", text(state));
            volume.set("storageVolumeRecDestination", Value::Bool(destination));
        }
    }
    if let Some((path, _)) = root.find("RECORDER")
        && let Some(recorder) = root.at_mut(&path)
    {
        recorder.set("recordState", int(0));
        recorder.set("requestRecordState", int(3));
    }
    if let Some((path, _)) = root.find("RECORDINGS")
        && let Some(list) = root.at_mut(&path)
    {
        for (i, (created, duration)) in RECORDINGS.into_iter().enumerate() {
            list.children.push(recording_node(i as i64 + 1, created, duration));
        }
        list.set("recordingTotalCount", int(RECORDINGS.len() as i32));
        list.set("recordingTotalDuration", Value::Double(RECORDINGS.iter().map(|(_, d)| d).sum()));
    }
}

fn make_duo(root: &mut Node) {
    if let Some((path, _)) = root.find("SYSTEM")
        && let Some(system) = root.at_mut(&path)
    {
        system.set("boardType", int(1));
        system.set("systemName", text("RODECaster Duo"));
    }
    let channels: Vec<usize> = root.children_named("CHANNEL").map(|(i, _)| i).collect();
    for (index, source) in channels.into_iter().zip(DUO_SOURCES) {
        root.children[index].set("channelInputSource", int(source));
    }
    if let Some((path, _)) = root.find("PHYSICALINTERFACE")
        && let Some(panel) = root.at_mut(&path)
    {
        let (mut pots, mut buttons, mut listens) = (0, 0, 0);
        panel.children.retain(|n| match n.name.as_str() {
            "POT" => {
                pots += 1;
                pots <= 2
            }
            "PADBUTTON" => {
                buttons += 1;
                buttons <= DUO_PAD_BUTTONS
            }
            "SOLOMUTEBUTTON" => {
                listens += 1;
                listens <= DUO_LISTEN_BUTTONS
            }
            _ => true,
        });
    }
    if let Some((path, _)) = root.find("SOUNDPADS")
        && let Some(pads) = root.at_mut(&path)
    {
        pads.children.retain_mut(|pad| {
            let Some(index) = pad.prop("padIdx").and_then(Value::as_i64) else { return true };
            if index < DUO_FIRST_VIDEO_PAD {
                return true;
            }
            let moved = index - PRO_II_FIRST_VIDEO_PAD;
            if (0..(DUO_PAD_BUTTONS as i64 - DUO_FIRST_VIDEO_PAD)).contains(&moved) {
                pad.set("padIdx", int((DUO_FIRST_VIDEO_PAD + moved) as i32));
                return true;
            }
            false
        });
    }
}

/// Place of a slider from its steps.
fn slider(steps: i32) -> f32 {
    steps as f32 / FADER_STEPS as f32
}

/// Position of a virtual fader.
fn fader_position(tree: &Node, strip: &Strip) -> f32 {
    let fader = tree.at(&strip.fader);
    let read = |name: &str| fader.and_then(|f| f.prop(name)).and_then(Value::as_i64);
    let max = read("faderMax").filter(|m| *m > 0).unwrap_or(127);
    read("faderLevel").unwrap_or(0) as f32 / max as f32
}

fn number(v: f32) -> String {
    let text = format!("{v:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-" || text == "-0" { "0".into() } else { text.into() }
}

fn mix_text(level: f32, anchor: f32) -> Value {
    Value::String(format!("{}|{}", number(level), number(anchor)))
}

/// `padIdx` of the MIDI trigger pad of the demonstration: first pad of the third bank.
const DEMO_TRIGGER_PAD: i64 = 16;

/// What a demonstration console says about its transmitters, network, phone and calls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DemoScene {
    /// Nothing more than the console itself.
    #[default]
    Quiet,
    /// Two transmitters, Ethernet and Wi-Fi, a phone, three busy call lines.
    Connected,
    /// A transmitter that is away and none paired, no network, a phone paired but not connected.
    Offline,
    /// Wi-Fi on and refused, no phone paired.
    WifiRefused,
}

impl DemoScene {
    pub fn from_name(name: &str) -> Option<DemoScene> {
        match name.trim().to_ascii_lowercase().as_str() {
            "quiet" => Some(DemoScene::Quiet),
            "connected" => Some(DemoScene::Connected),
            "offline" => Some(DemoScene::Offline),
            "wifi-refused" => Some(DemoScene::WifiRefused),
            _ => None,
        }
    }

    /// The scene named by `OPENSTENTOR_DEMO_SCENE`: `quiet` (the default), `connected`, `offline` or `wifi-refused`.
    pub fn from_env() -> DemoScene {
        std::env::var("OPENSTENTOR_DEMO_SCENE")
            .ok()
            .and_then(|name| Self::from_name(&name))
            .unwrap_or_default()
    }
}

impl SimulatedConsole {
    /// A console with this state. Its physical faders stand where the sources they play say.
    pub fn new(name: impl Into<String>, tree: Node) -> Self {
        let sliders = controls::strips(&tree)
            .iter()
            .filter(|strip| !strip.is_virtual)
            .map(|strip| controls::mix_level(&tree, strip).map_or(0.0, |(_, anchor)| anchor))
            .collect();
        SimulatedConsole {
            name: name.into(),
            tree: Some(tree),
            received: Vec::new(),
            session_open: false,
            playing: Vec::new(),
            last_tick: None,
            inbound: Reassembler::default(),
            outbound: VecDeque::new(),
            volume: None,
            card: None,
            recording_since: None,
            markers: 0,
            player: None,
            sliders,
            quirks: Quirks::default(),
            late: Vec::new(),
        }
    }

    /// Gives the console a pad storage volume, exposed while in transfer mode.
    pub fn with_volume(mut self, volume: SimulatedVolume) -> Self {
        self.volume = Some(volume);
        self
    }

    pub fn volume(&self) -> Option<&SimulatedVolume> {
        self.volume.as_ref()
    }

    /// Gives the console an SD card, exposed while in transfer mode 1.
    pub fn with_card(mut self, card: SimulatedVolume) -> Self {
        self.card = Some(card);
        self
    }

    pub fn card(&self) -> Option<&SimulatedVolume> {
        self.card.as_ref()
    }

    /// A console that is found in this transfer mode, as after a crash of the application.
    pub fn lending(mut self, mode: i32) -> Self {
        if let Some(system) = self.tree.as_mut().and_then(|t| {
            let (path, _) = t.find("SYSTEM")?;
            t.at_mut(&path)
        }) {
            system.set("transferModeType", int(mode));
        }
        self.expose(mode);
        self
    }

    fn expose(&self, mode: i32) {
        for volume in self.volume.iter().chain(self.card.iter()) {
            volume.set_exposed(mode == volume.mode());
        }
    }

    /// Makes the running recording `by` older, as if it had been started that much earlier. Unlike a
    /// [`SimulatedConsole::tick`] in the future, the next reading does not undo it.
    pub fn age_recording(&mut self, by: Duration) {
        if let Some(earlier) = self.recording_since.and_then(|since| since.checked_sub(by)) {
            self.recording_since = Some(earlier);
        }
    }

    /// Markers requested since the console started.
    pub fn markers(&self) -> usize {
        self.markers
    }

    /// A small console with the same layout as a RØDECaster Pro II, including fake secrets.
    pub fn sample() -> Self {
        let mut panel = node("PHYSICALINTERFACE", vec![("onOffSw", int(1))]);
        for level in [0, 0, 0, 0, 0, 0, 0, 50, 64] {
            panel.children.push(node(
                "FADER",
                vec![("faderMin", int(0)), ("faderMax", int(127)), ("faderLevel", int(level))],
            ));
        }
        let mut root = Node::new("Rodecaster");
        root.children.push(panel);
        root.children.push(node("GUI", vec![("selectedBank", int(0)), ("screenDimAfterSeconds", int(0))]));
        for i in 0..9 {
            root.children.push(node(
                "CHANNEL",
                vec![("channelInputSource", int(i)), ("channelOutputMute", Value::Bool(i == 1))],
            ));
        }
        let colours = [
            "ffd43580", "ffffe600", "ff00c0e0", "fffdba0e", "ffdd1919", "ff7000ff", "ff0047ff", "ff00cbf8",
            "ff000000",
        ];
        for (id, colour) in colours.into_iter().enumerate() {
            root.children.push(node(
                "INPUTSOURCE",
                vec![
                    ("inputId", int(id as i32)),
                    ("inputColour", text(colour)),
                    ("inputWirelessSN", text("TX000000")),
                ],
            ));
        }
        let mut pads = Node::new("SOUNDPADS");
        for (i, name) in ["Applause", "Airhorn"].iter().enumerate() {
            pads.children.push(node(
                "PAD",
                vec![("padIdx", int(i as i32)), ("padName", text(name)), ("padColourIndex", int(i as i32))],
            ));
        }
        root.children.push(pads);
        root.children.push(node(
            "CURRENTSHOW",
            vec![
                ("currentShowName", text("Studio")),
                ("currentShowUUID", text("00000000000000000000000000000001")),
            ],
        ));
        root.children.push(node(
            "NETWORK",
            vec![("wifiSSID", text("home-network")), ("wifiPSK", text("not-a-real-key"))],
        ));
        root.children.push(node("SYSTEM", vec![("systemSerialNumber", text("XX0000000"))]));
        SimulatedConsole::new("Simulated RØDECaster", root)
    }

    /// A console shaped like a RØDECaster Pro II on firmware 1.7.7: same node types, counts
    /// and order, every property, consistent mix blocks and fake secrets, plus an SD card
    /// holding a few recordings.
    pub fn realistic() -> Self {
        Self::shaped_like(Model::ProII)
    }

    /// Puts two outputs of the demo console on a custom mix, so that every state of a cell shows:
    /// Headphones 2 hears Music at its own level without Game, Recording is made without Game.
    pub fn with_demo_mixes(mut self) -> Self {
        for output in [1, 5] {
            let write = self
                .tree
                .as_ref()
                .and_then(|t| mixes::output_mode_write(t, output, mixes::OutputMode::Custom));
            if let Some(change) = write {
                apply(&mut self.tree, &change);
            }
        }
        let Some(tree) = self.tree.as_mut() else { return self };
        let cells: [(i64, usize, &str, f32); 3] =
            [(12, 1, "mixDisabled", 0.0), (13, 1, "mixLink", 0.35), (12, 5, "mixDisabled", 0.0)];
        for (source, output, key, level) in cells {
            let Some(path) = mixes::mix_path(tree, source, output) else { continue };
            let Some(node) = tree.at_mut(&path) else { continue };
            if key == "mixDisabled" {
                node.set(key, Value::Bool(true));
            } else {
                let anchor = Anchored::from_node(node).map_or(0.5, |a| a.anchor);
                node.set(key, Value::Bool(false));
                node.set("mixLevelWithAnchor", Anchored::new(level, anchor).value());
            }
        }
        self
    }

    /// Gives the demonstration console something to say about its transmitters, its network, its
    /// phone and its calls, so that each state of the pages can be seen. The values are made up:
    /// the scales of the signal figures are not established.
    pub fn with_demo_connections(mut self, scene: DemoScene) -> Self {
        if scene == DemoScene::Quiet {
            return self;
        }
        let Some(tree) = self.tree.as_mut() else { return self };
        let tx = |tree: &mut Node, nth: usize, props: Vec<(&str, Value)>| {
            if let Some(radio) = tree.children.iter_mut().find(|n| n.name == "RADIO")
                && let Some(slot) = radio.children.iter_mut().filter(|n| n.name == "RADIOTX").nth(nth)
            {
                for (key, value) in props {
                    slot.set(key, value);
                }
            }
        };
        let put = |tree: &mut Node, name: &str, props: Vec<(&str, Value)>| {
            if let Some(n) = tree.children.iter_mut().find(|n| n.name == name) {
                for (key, value) in props {
                    n.set(key, value);
                }
            }
        };
        let duo = Layout::of(tree).model == Model::Duo;
        let plays: &[(usize, i32)] = if duo { &[(2, 19)] } else { &[(2, 19), (9, 20)] };
        let channels: Vec<usize> =
            tree.children.iter().enumerate().filter(|(_, n)| n.name == "CHANNEL").map(|(i, _)| i).collect();
        for (nth, source) in plays {
            if let Some(index) = channels.get(*nth) {
                tree.children[*index].set("channelInputSource", int(*source));
            }
            let Some(place) = self.sliders.get(*nth).copied() else { continue };
            let Some(strip) = controls::strips(tree).into_iter().nth(*nth) else { continue };
            for path in &strip.mixes {
                if let Some(mix) = tree.at_mut(path) {
                    mix.set("mixLevelWithAnchor", mix_text(place, place));
                }
            }
        }
        let flag = Value::Bool;
        match scene {
            DemoScene::Quiet => {}
            DemoScene::Connected => {
                if let Some(pads) = tree.children.iter_mut().find(|n| n.name == "SOUNDPADS")
                    && let Some(pad) = pads
                        .children
                        .iter_mut()
                        .find(|p| p.prop("padIdx").and_then(Value::as_i64) == Some(DEMO_TRIGGER_PAD))
                {
                    pad.set("padType", int(4));
                    pad.set("padName", text("Jingle"));
                    pad.set("padColourIndex", int(5));
                    pad.set("padTriggerCustom", flag(true));
                    pad.set("padTriggerControl", int(40));
                }
                tx(
                    tree,
                    0,
                    vec![
                        ("txDeviceType", int(1)),
                        ("txConnected", flag(true)),
                        ("txBatteryLevel", int(80)),
                        ("txSignalQuality", int(3)),
                        ("txRssi", int(-52)),
                        ("txRecord", flag(true)),
                        ("txDeviceSN", text("DEMO-TX-0001")),
                    ],
                );
                tx(
                    tree,
                    1,
                    vec![
                        ("txDeviceType", int(0)),
                        ("txConnected", flag(true)),
                        ("txBatteryLevel", int(12)),
                        ("txSignalQuality", int(2)),
                        ("txRssi", int(-71)),
                        ("txRemoteMute", flag(true)),
                        ("txDeviceSN", text("DEMO-TX-0002")),
                    ],
                );
                put(
                    tree,
                    "NETWORK",
                    vec![
                        ("wiredConnected", flag(true)),
                        ("wifi", flag(true)),
                        ("btConnectedAddress", text("00:00:5E:00:53:01")),
                        ("btPairedNumber1", text("00:00:5E:00:53:01")),
                        ("btVisible", flag(false)),
                    ],
                );
                let states = [
                    r#"{"state":"Active","reason":""}"#,
                    r#"{"state":"Connecting","reason":""}"#,
                    r#"{"state":"Expiring","reason":""}"#,
                ];
                for (nth, state) in states.into_iter().enumerate() {
                    if let Some(slot) = tree.children.iter_mut().filter(|n| n.name == "SIPCALLSLOTS").nth(nth)
                    {
                        slot.set("sipSlotCallState", text(state));
                        if nth == 0 {
                            slot.set("sipSlotCallQuality", int(4));
                            slot.set("sipSlotCallJitter", Value::Double(8.5));
                            slot.set("sipSlotCallBitrate", Value::Double(64000.0));
                            slot.set("sipSlotCallPacketLoss", Value::Double(0.5));
                            slot.set("sipSlotCallIsHost", flag(true));
                        }
                    }
                }
            }
            DemoScene::Offline | DemoScene::WifiRefused => {
                tx(
                    tree,
                    0,
                    vec![
                        ("txDeviceType", int(0)),
                        ("txConnected", flag(false)),
                        ("txDeviceSN", text("DEMO-TX-0001")),
                    ],
                );
                let refused = scene == DemoScene::WifiRefused;
                put(
                    tree,
                    "NETWORK",
                    vec![
                        ("wiredConnected", flag(false)),
                        ("wifi", flag(refused)),
                        ("wifiIpAddress", text("")),
                        ("ipAddress", text("")),
                        ("wifiIncorrectPSK", flag(refused)),
                        ("btConnectedAddress", text("")),
                        ("btPairedNumber1", text(if refused { "" } else { "00:00:5E:00:53:01" })),
                    ],
                );
                put(tree, "SIPCALLING", vec![("sipCallHostingEnabled", flag(false))]);
            }
        }
        self
    }

    /// The same console shaped like a RØDECaster Duo: `boardType` 1, its name, four sliders with
    /// their listen buttons and five virtual faders, two headphone knobs, six pads per bank with
    /// the factory video pads last, and the channels of its default assignment. The node counts
    /// of the tree stay those of the Pro II (four `HEADPHONE` nodes: the engine counts from the
    /// model) and the storage is the Pro II's; both are assumptions, nobody here owns a Duo.
    pub fn duo() -> Self {
        Self::shaped_like(Model::Duo)
    }

    fn shaped_like(model: Model) -> Self {
        let json: Json = serde_json::from_str(FIXTURE).expect("simulator fixture is valid JSON");
        let mut root = from_fixture(&json);
        if model == Model::Duo {
            make_duo(&mut root);
        }
        let physical = model.physical_faders().unwrap_or(controls::PHYSICAL_FADERS);
        if let Some((path, _)) = root.find("PHYSICALINTERFACE")
            && let Some(panel) = root.at_mut(&path)
        {
            let faders: Vec<usize> = panel.children_named("FADER").map(|(i, _)| i).collect();
            for (index, level) in faders.iter().copied().skip(physical).zip(DUO_VIRTUAL_LEVELS) {
                if model == Model::Duo {
                    panel.children[index].set("faderLevel", Value::Int(level));
                }
            }
        }
        if let Some((path, _)) = root.find("GUI")
            && let Some(gui) = root.at_mut(&path)
        {
            gui.set("selectedBank", Value::Int(0));
        }
        let sliders: Vec<f32> = SLIDERS.into_iter().take(physical).map(slider).collect();
        for strip in controls::strips(&root) {
            let anchor = match sliders.get(strip.index) {
                Some(place) if !strip.is_virtual => *place,
                _ => fader_position(&root, &strip),
            };
            let level = if strip.index == OFFSET_STRIP && !strip.is_virtual { OFFSET_LEVEL } else { anchor };
            for path in &strip.mixes {
                if let Some(mix) = root.at_mut(path) {
                    mix.set("mixLevelWithAnchor", mix_text(level, anchor));
                }
            }
        }
        seed_storage(&mut root);
        let name = if model == Model::Duo { "Simulated RØDECaster Duo" } else { "Simulated RØDECaster" };
        SimulatedConsole { sliders, ..SimulatedConsole::new(name, root) }
    }

    /// Moves fader `index` by hand: the console reports every linked output of its strip, level and
    /// anchor alike, and the fader itself only when it is virtual.
    pub fn move_fader(&mut self, index: usize, level: i32) {
        let Some(strip) = self.tree.as_ref().and_then(|t| controls::strips(t).into_iter().nth(index)) else {
            return;
        };
        if strip.is_virtual {
            self.change(Change::PropertyChanged {
                path: strip.fader.clone(),
                name: "faderLevel".into(),
                value: Value::Int(level),
            });
        } else if let Some(place) = self.sliders.get_mut(index) {
            *place = slider(level);
        }
        self.follow_fader(&strip);
    }

    /// Where the fader of `strip` stands, which the console knows even when it does not tell.
    fn position(&self, strip: &Strip) -> f32 {
        if strip.is_virtual {
            self.tree.as_ref().map_or(0.0, |tree| fader_position(tree, strip))
        } else {
            self.sliders.get(strip.index).copied().unwrap_or(0.0)
        }
    }

    /// Advances playing sound pads and the recorder to `now`, stopping pads that reached
    /// their end. Time never goes back: after a tick in the future, the console waits for the clock.
    pub fn tick(&mut self, now: Instant) {
        let now = self.last_tick.map_or(now, |last| last.max(now));
        self.last_tick = Some(now);
        if let Some(since) = self.recording_since
            && let Some((path, _)) = self.tree.as_ref().and_then(|t| t.find("RECORDER"))
        {
            let ms = now.saturating_duration_since(since).as_millis();
            self.set(&path, "recordTimeMs", int(i32::try_from(ms).unwrap_or(i32::MAX)));
        }
        self.tick_player(now);
        let playing = std::mem::take(&mut self.playing);
        for (path, started) in playing {
            let progress = now.saturating_duration_since(started).as_secs_f64() / PAD_LENGTH.as_secs_f64();
            if progress >= 1.0 {
                self.set(&path, "padActive", Value::Bool(false));
                self.set(&path, "padProgress", Value::Double(0.0));
            } else {
                self.set(&path, "padProgress", Value::Double(progress));
                self.playing.push((path, started));
            }
        }
    }

    fn set(&mut self, path: &[usize], name: &str, value: Value) {
        self.change(Change::PropertyChanged { path: path.to_vec(), name: name.into(), value });
    }

    fn follow_fader(&mut self, strip: &Strip) {
        let Some(tree) = self.tree.as_ref() else { return };
        let position = self.position(strip);
        let linked: Vec<(Vec<usize>, f32)> = strip
            .mixes
            .iter()
            .filter_map(|p| {
                let cell = tree.at(p)?;
                if cell.prop("mixLink").and_then(Value::as_bool) == Some(false) {
                    return None;
                }
                let offset = Anchored::from_node(cell).map_or(0.0, Anchored::offset);
                Some((p.clone(), offset))
            })
            .collect();
        for (path, offset) in linked {
            self.set(&path, "mixLevelWithAnchor", Anchored::new(position + offset, position).value());
        }
    }

    fn react_mix(&mut self, path: &[usize], name: &str, value: &Value) {
        if !matches!(name, "mixUnlinkRequest" | "mixLinkRequest" | "mixLevelWithAnchor") {
            return;
        }
        let Some(tree) = self.tree.as_ref() else { return };
        let Some(cell) = tree.at(path).filter(|n| n.name == "MIX") else { return };
        let linked = cell.prop("mixLink").and_then(Value::as_bool) != Some(false);
        let stored = Anchored::from_node(cell);
        let anchor = controls::strips(tree)
            .iter()
            .find(|s| s.mixes.iter().any(|m| m == path))
            .map(|s| self.position(s));
        let written = value.as_str().and_then(Anchored::parse);
        match name {
            "mixUnlinkRequest" => self.set(path, "mixLink", Value::Bool(false)),
            "mixLinkRequest" => {
                self.set(path, "mixLink", Value::Bool(true));
                if let Some(a) = anchor.or(stored.map(|c| c.anchor)) {
                    self.set(path, "mixLevelWithAnchor", Anchored::new(a, a).value());
                }
            }
            _ => {
                let (Some(written), Some(a)) = (written, anchor) else { return };
                let level = if linked { a + written.offset() } else { written.level };
                self.set(path, "mixLevelWithAnchor", Anchored::new(level, a).value());
            }
        }
    }

    fn react_system(&mut self, path: &[usize], name: &str, value: &Value) {
        let Some(tree) = self.tree.as_ref() else { return };
        if tree.find("SYSTEM").map(|(p, _)| p).as_deref() != Some(path) {
            return;
        }
        match name {
            "transferModeType" => {
                self.expose(value.as_i64().and_then(|v| i32::try_from(v).ok()).unwrap_or_default());
            }
            "remountPadStorage" if value.as_bool() == Some(true) => {
                if let Some(volume) = &self.volume {
                    volume.remount();
                }
                self.set(path, "remountPadStorage", Value::Bool(false));
            }
            _ => {}
        }
    }

    fn show_player(&mut self, position_s: f64, duration_s: Option<f64>) {
        let Some((path, _)) = self.tree.as_ref().and_then(|t| t.find("PLAYER")) else { return };
        let progress = duration_s.filter(|d| *d > 0.0).map_or(0.0, |d| (position_s / d).clamp(0.0, 1.0));
        self.set(&path, "playerCurrentPositionTime", Value::Double(position_s));
        self.set(&path, "playerProgress", Value::Double(progress));
    }

    fn tick_player(&mut self, now: Instant) {
        let Some(clock) = self.player.filter(|c| c.since.is_some()) else { return };
        let Some(tree) = self.tree.as_ref() else { return };
        let duration = recordings::loaded_recording(tree).and_then(|r| r.duration_s);
        let position = clock.at(now);
        if duration.is_some_and(|d| position >= d) {
            self.player = Some(PlayerClock { from_s: 0.0, since: None });
            if let Some((path, _)) = tree.find("PLAYER") {
                self.set(&path, "playerState", int(0));
            }
            self.show_player(0.0, duration);
        } else {
            self.show_player(position, duration);
        }
    }

    fn react_player(&mut self, path: &[usize], name: &str, value: &Value) {
        let Some(tree) = self.tree.as_ref() else { return };
        if tree.find("PLAYER").map(|(p, _)| p).as_deref() != Some(path) {
            return;
        }
        let duration = recordings::loaded_recording(tree).and_then(|r| r.duration_s);
        let loaded = recordings::player(tree).path.is_some();
        let now = Instant::now();
        match name {
            "playerFilePath" => {
                self.player = value
                    .as_str()
                    .filter(|p| !p.is_empty())
                    .map(|_| PlayerClock { from_s: 0.0, since: None });
                self.show_player(0.0, duration);
            }
            "playerState" if loaded => {
                let here = self.player.map_or(0.0, |c| c.at(now));
                match value.as_i64() {
                    Some(2) => self.player = Some(PlayerClock { from_s: here, since: Some(now) }),
                    Some(1) => self.player = Some(PlayerClock { from_s: here, since: None }),
                    Some(0) => {
                        self.player = Some(PlayerClock { from_s: 0.0, since: None });
                        self.show_player(0.0, duration);
                    }
                    _ => {}
                }
            }
            "playerJumpToSample" if loaded => {
                let Some(sample) = controls::trigger_request(value).and_then(|v| v.as_i64()) else { return };
                let target =
                    (sample.max(0) as f64 / recordings::SAMPLE_RATE).min(duration.unwrap_or(f64::MAX));
                let running = self.player.is_some_and(|c| c.since.is_some());
                self.player = Some(PlayerClock { from_s: target, since: running.then_some(now) });
                self.show_player(target, duration);
            }
            _ => {}
        }
    }

    fn react_recordings(&mut self, path: &[usize], name: &str, value: &Value) {
        if name != "requestDeleteUID" {
            return;
        }
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((list_path, list)) = tree.find("RECORDINGS") else { return };
        if list_path != path {
            return;
        }
        let Some(uid) = value.as_i64().filter(|u| *u > 0) else { return };
        let Some(index) = list.children.iter().position(|c| {
            c.name == "RECORDING" && c.prop("recordingUID").and_then(Value::as_i64) == Some(uid)
        }) else {
            return;
        };
        let totals = recordings::totals(tree);
        let gone = recordings::recordings(tree).into_iter().find(|r| r.uid == Some(uid));
        let duration = gone.as_ref().and_then(|r| r.duration_s).unwrap_or(0.0);
        let was_loaded = gone.is_some_and(|r| r.path.is_some() && r.path == recordings::player(tree).path);
        self.change(Change::ChildRemoved { path: list_path.clone(), index });
        self.set(&list_path, "recordingTotalCount", int((totals.count.unwrap_or(1) - 1).max(0) as i32));
        self.set(
            &list_path,
            "recordingTotalDuration",
            Value::Double((totals.duration_s.unwrap_or(0.0) - duration).max(0.0)),
        );
        if was_loaded {
            self.player = None;
        }
    }

    fn react_recorder(&mut self, path: &[usize], name: &str, value: &Value) {
        let Some(tree) = self.tree.as_ref() else { return };
        let at = |node: &str| tree.find(node).map(|(p, _)| p);
        match name {
            "recButtonPressed"
                if value.as_bool() == Some(true) && at("RECBUTTON").as_deref() == Some(path) =>
            {
                self.toggle_recording();
            }
            "requestRecordState" if at("RECORDER").as_deref() == Some(path) => match value.as_i64() {
                Some(0) => self.stop_recording(),
                Some(1) if self.recording_since.is_some() => self.toggle_recording(),
                Some(2) if self.recording_since.is_none() => self.toggle_recording(),
                _ => {}
            },
            "requestDropMarker"
                if value.as_bool() == Some(true) && at("RECORDER").as_deref() == Some(path) =>
            {
                if self.recording_since.is_some() {
                    self.markers += 1;
                }
                self.set(path, "requestDropMarker", int(0));
            }
            _ => {}
        }
    }

    fn toggle_recording(&mut self) {
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((path, _)) = tree.find("RECORDER") else { return };
        let recorder = recordings::recorder(tree);
        match recorder.state {
            RecorderState::Recording => {
                self.recording_since = None;
                self.set(&path, "recordState", int(1));
            }
            RecorderState::Paused => {
                let done = Duration::from_millis(u64::try_from(recorder.elapsed_ms).unwrap_or(0));
                self.recording_since = Some(Instant::now().checked_sub(done).unwrap_or_else(Instant::now));
                self.set(&path, "recordState", int(2));
            }
            _ if recorder.destination.is_some() => {
                self.recording_since = Some(Instant::now());
                self.set(&path, "recordTimeMs", int(0));
                self.set(&path, "recordState", int(2));
            }
            _ => {}
        }
    }

    fn stop_recording(&mut self) {
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((path, _)) = tree.find("RECORDER") else { return };
        let recorder = recordings::recorder(tree);
        self.set(&path, "requestRecordState", int(3));
        if !recorder.state.is_running() {
            return;
        }
        let since = self.recording_since.take();
        let elapsed = since.map_or(0, |s| i64::try_from(s.elapsed().as_millis()).unwrap_or(i64::MAX));
        self.set(&path, "recordState", int(0));
        self.set(&path, "recordTimeMs", int(0));
        self.add_recording(recorder.elapsed_ms.max(elapsed), recorder.bytes_per_second.unwrap_or(0));
    }

    fn add_recording(&mut self, elapsed_ms: i64, bytes_per_second: u64) {
        let Some(tree) = self.tree.as_ref() else { return };
        let (Some((list_path, list)), Some((sys_path, sys))) = (tree.find("RECORDINGS"), tree.find("SYSTEM"))
        else {
            return;
        };
        let last = recordings::recordings(tree).iter().filter_map(|r| r.uid).max().unwrap_or(0);
        let uid = sys.prop("lastRecordingID").and_then(Value::as_i64).unwrap_or(0).max(last) + 1;
        let totals = recordings::totals(tree);
        let duration = elapsed_ms as f64 / 1000.0;
        let created = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
        let index = list.children.len();
        let volume = recordings::destination(tree).and_then(|v| {
            let state = tree.at(&v.path)?.prop("storageVolumeState")?.as_str()?;
            Some((v.path, consume(state, (duration * bytes_per_second as f64) as u64)?))
        });
        self.change(Change::ChildAdded {
            path: list_path.clone(),
            index,
            node: recording_node(uid, created, duration),
        });
        self.set(&list_path, "recordingTotalCount", int(totals.count.unwrap_or(0) as i32 + 1));
        self.set(
            &list_path,
            "recordingTotalDuration",
            Value::Double(totals.duration_s.unwrap_or(0.0) + duration),
        );
        self.set(&sys_path, "lastRecordingID", int(uid as i32));
        if let Some((path, state)) = volume {
            self.set(&path, "storageVolumeState", Value::String(state));
        }
    }

    fn react(&mut self, change: &Change) {
        let Change::PropertyChanged { path, name, value } = change else { return };
        self.react_system(path, name, value);
        self.react_recorder(path, name, value);
        self.react_player(path, name, value);
        self.react_recordings(path, name, value);
        self.react_mix(path, name, value);
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((panel_path, panel)) = tree.find("PHYSICALINTERFACE") else { return };
        if path.len() != panel_path.len() + 1 || !path.starts_with(&panel_path) {
            return;
        }
        let child = path[panel_path.len()];
        let position = |node: &str| panel.children_named(node).position(|(i, _)| i == child);
        match name.as_str() {
            "faderLevel" => {
                if let Some(strip) = controls::strips(tree).into_iter().find(|s| s.fader == *path)
                    && strip.is_virtual
                {
                    self.follow_fader(&strip);
                }
            }
            "padButtonPressed" if value.as_bool() == Some(true) => {
                if let Some(slot) = position("PADBUTTON") {
                    let bank = self.tree.as_ref().and_then(crate::pads::selected_bank).unwrap_or(0);
                    let per_bank = self
                        .tree
                        .as_ref()
                        .map_or(crate::pads::PADS_PER_BANK, |t| crate::pads::Grid::of(t).per_bank());
                    self.press_pad(bank * per_bank + slot);
                }
            }
            "padButtonPressed" if value.as_bool() == Some(false) => {
                if let Some(slot) = position("PADBUTTON") {
                    let bank = self.tree.as_ref().and_then(crate::pads::selected_bank).unwrap_or(0);
                    let per_bank = self
                        .tree
                        .as_ref()
                        .map_or(crate::pads::PADS_PER_BANK, |t| crate::pads::Grid::of(t).per_bank());
                    self.release_pad(bank * per_bank + slot);
                }
            }
            "soloPressed" if value.as_bool() == Some(true) => {
                if let Some(index) = position("SOLOMUTEBUTTON") {
                    self.toggle_cue(index);
                }
            }
            _ => {}
        }
    }

    fn press_pad(&mut self, index: usize) {
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((pads_path, pads)) = tree.find("SOUNDPADS") else { return };
        let Some((child, pad)) = pads
            .children_named("PAD")
            .find(|(_, p)| p.prop("padIdx").and_then(Value::as_i64) == Some(index as i64))
        else {
            return;
        };
        let mut path = pads_path;
        path.push(child);
        let active = pad.prop("padActive").and_then(Value::as_bool).unwrap_or(false);
        let sound = pad.prop("padType").and_then(Value::as_i64) == Some(1);
        let toggle = pad.prop("padPlayMode").and_then(Value::as_i64).unwrap_or(0) == 0;
        if !sound {
            self.set(&path, "padActive", Value::Bool(!active));
            return;
        }
        self.playing.retain(|(p, _)| *p != path);
        if active && toggle {
            self.set(&path, "padActive", Value::Bool(false));
            self.set(&path, "padProgress", Value::Double(0.0));
            return;
        }
        self.playing.push((path.clone(), Instant::now()));
        self.set(&path, "padActive", Value::Bool(true));
        self.set(&path, "padProgress", Value::Double(0.0));
    }

    /// A hold pad (`padPlayMode` 1) stops when its key is released.
    fn release_pad(&mut self, index: usize) {
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((pads_path, pads)) = tree.find("SOUNDPADS") else { return };
        let Some((child, pad)) = pads
            .children_named("PAD")
            .find(|(_, p)| p.prop("padIdx").and_then(Value::as_i64) == Some(index as i64))
        else {
            return;
        };
        if pad.prop("padPlayMode").and_then(Value::as_i64) != Some(1) {
            return;
        }
        let mut path = pads_path;
        path.push(child);
        self.playing.retain(|(p, _)| *p != path);
        self.set(&path, "padActive", Value::Bool(false));
        self.set(&path, "padProgress", Value::Double(0.0));
    }

    fn toggle_cue(&mut self, index: usize) {
        let Some(tree) = self.tree.as_ref() else { return };
        let Some((child, channel)) = tree.children_named("CHANNEL").nth(index) else { return };
        let cued = channel.prop("channelCueEnable").and_then(Value::as_bool).unwrap_or(false);
        self.set(&[child], "channelCueEnable", Value::Bool(!cued));
    }

    fn queue(&mut self, message: &[u8]) {
        let mut reports = usb::to_reports(message);
        for i in (0..reports.len()).step_by(REPORT_SIZE) {
            reports[i] = REPORT_ID_IN;
        }
        self.outbound.extend(reports.chunks(REPORT_SIZE).map(<[u8]>::to_vec));
    }

    /// Simulates a physical change on the console (a fader moved by hand, for example).
    pub fn change(&mut self, change: Change) {
        apply(&mut self.tree, &change);
        if self.session_open {
            self.queue(&encode(&change));
        }
    }

    pub fn is_session_open(&self) -> bool {
        self.session_open
    }

    /// Queues an arbitrary message, framed like the console would send it.
    pub fn send_raw(&mut self, message: &[u8]) {
        self.queue(message);
    }
}

impl Transport for SimulatedConsole {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        match report.first() {
            Some(&0x01) if report.get(1) == Some(&b'N') => {
                let mut reply = vec![0x02, b'A'];
                reply.extend_from_slice(self.name.as_bytes());
                reply.resize(64, 0);
                self.outbound.push_back(reply);
            }
            Some(&usb::REPORT_ID_OUT) => {
                let mut as_input = report.to_vec();
                as_input[0] = REPORT_ID_IN;
                if let Some(message) = self.inbound.push(&as_input) {
                    if message == usb::SESSION_OPEN {
                        self.session_open = true;
                        self.deliver_late(None);
                        if let Some(tree) = self.tree.clone() {
                            self.queue(&encode(&Change::FullSync(tree)));
                        }
                    } else {
                        let change =
                            decode(&message).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                        if self.ignores(&change) {
                            self.received.push(change);
                            return Ok(());
                        }
                        let before = self.before(&change);
                        apply(&mut self.tree, &change);
                        self.react(&change);
                        self.react_quirks(&change, before.as_ref());
                        self.received.push(change);
                        self.play_script();
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let now = Instant::now();
        let busy = !self.playing.is_empty() || self.recording_since.is_some();
        if busy && self.last_tick.is_none_or(|last| now.saturating_duration_since(last) >= TICK) {
            self.tick(now);
        }
        self.deliver_late(Some(now));
        let report = self.outbound.pop_front();
        if report.is_none() && !timeout.is_zero() {
            std::thread::sleep(timeout);
        }
        Ok(report)
    }
}
