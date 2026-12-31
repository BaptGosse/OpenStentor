//! Commands, results and events of the automation interface. Nothing here depends on how they
//! travel: the same values are used on the local socket, WebSocket, OSC and in the command line.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// Version of the interface; it only grows when something is removed or changes meaning.
pub const VERSION: u32 = 1;

/// A channel, by position (1 to 9: the six faders, then the three virtual ones) or by name
/// (`"V2"`, the name given to the channel, `"Combo 1"`; case does not matter). A number always
/// means the position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChannelRef {
    Number(u32),
    Name(String),
}

impl std::fmt::Display for ChannelRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChannelRef::Number(n) => write!(f, "{n}"),
            ChannelRef::Name(s) => f.write_str(s),
        }
    }
}

impl From<u32> for ChannelRef {
    fn from(number: u32) -> Self {
        ChannelRef::Number(number)
    }
}

impl From<&str> for ChannelRef {
    fn from(text: &str) -> Self {
        text.trim().parse().map_or_else(|_| ChannelRef::Name(text.trim().to_string()), ChannelRef::Number)
    }
}

/// Something that is picked in a list: by number, or by name (case does not matter). What a number
/// means depends on the list: the position from 1 for a destination of radio streaming, the identity
/// of a mix for a mix. A number always means that, never a name made of digits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Pick {
    Number(u32),
    Name(String),
}

impl std::fmt::Display for Pick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Pick::Number(n) => write!(f, "{n}"),
            Pick::Name(s) => f.write_str(s),
        }
    }
}

impl From<&str> for Pick {
    fn from(text: &str) -> Self {
        text.trim().parse().map_or_else(|_| Pick::Name(text.trim().to_string()), Pick::Number)
    }
}

fn default_velocity() -> u8 {
    100
}

fn default_duration() -> u32 {
    100
}

/// What can be asked. Serialised as `{"method": "...", "params": {...}}`, which is also the
/// body of a JSON-RPC 2.0 request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "method", content = "params")]
pub enum Command {
    #[serde(rename = "api.version")]
    Version,
    /// The consoles, with the names to give in `console`.
    #[serde(rename = "consoles.list")]
    Consoles,
    #[serde(rename = "state.get")]
    State,
    #[serde(rename = "channels.list")]
    Channels,
    #[serde(rename = "pads.list")]
    Pads,
    #[serde(rename = "recordings.list")]
    Recordings,
    #[serde(rename = "shows.list")]
    Shows,
    #[serde(rename = "recorder.get")]
    Recorder,
    #[serde(rename = "channel.mute")]
    ChannelMute { channel: ChannelRef, muted: bool },
    /// Physical channels only: the listen button.
    #[serde(rename = "channel.listen")]
    ChannelListen { channel: ChannelRef, on: bool },
    /// Virtual faders only, `level` from 0 to 1.
    #[serde(rename = "channel.level")]
    ChannelLevel { channel: ChannelRef, level: f32 },
    /// Presses a pad; `bank` and `pad` count from 1.
    #[serde(rename = "pad.press")]
    PadPress { bank: u8, pad: u8 },
    /// One edge of a pad that plays only while held: `down` presses it, the release comes with
    /// `down: false`. Refused for the pads that a single press serves.
    #[serde(rename = "pad.hold")]
    PadHold { bank: u8, pad: u8, down: bool },
    /// Saves the sound of a pad to this computer, whole or cut at its limits; `bank` and `pad`
    /// count from 1. The sound is read from the console when this computer has no copy of it.
    #[serde(rename = "pad.save")]
    PadSave {
        bank: u8,
        pad: u8,
        #[serde(default)]
        cut: bool,
        /// Folder to save into instead of the default one; refused from the network.
        #[serde(default)]
        output: Option<PathBuf>,
    },
    #[serde(rename = "bank.select")]
    BankSelect { bank: u8 },
    #[serde(rename = "bank.step")]
    BankStep { step: i8 },
    #[serde(rename = "recorder.start")]
    RecorderStart,
    #[serde(rename = "recorder.pause")]
    RecorderPause,
    #[serde(rename = "recorder.resume")]
    RecorderResume,
    #[serde(rename = "recorder.stop")]
    RecorderStop,
    #[serde(rename = "recorder.marker")]
    RecorderMarker,
    /// Plays the recording `uid` of the card on the console, or resumes it when it is paused.
    #[serde(rename = "recording.play")]
    RecordingPlay { uid: i64 },
    /// Pauses what the console plays. `uid`, when given, must be the recording it plays.
    #[serde(rename = "recording.pause")]
    RecordingPause {
        #[serde(default)]
        uid: Option<i64>,
    },
    #[serde(rename = "recording.resume")]
    RecordingResume {
        #[serde(default)]
        uid: Option<i64>,
    },
    /// Stops the player and unloads its recording.
    #[serde(rename = "recording.stop")]
    RecordingStop {
        #[serde(default)]
        uid: Option<i64>,
    },
    /// Moves what the console plays to `seconds` from its start.
    #[serde(rename = "recording.seek")]
    RecordingSeek {
        #[serde(default)]
        uid: Option<i64>,
        seconds: f64,
    },
    /// Deletes recordings from the card of the console, one at a time. Local socket only; needs
    /// `confirm: true`: it cannot be undone.
    #[serde(rename = "recording.delete")]
    RecordingDelete {
        uids: Vec<i64>,
        #[serde(default)]
        confirm: bool,
    },
    #[serde(rename = "show.save")]
    ShowSave {
        #[serde(default)]
        include_credentials: bool,
        /// Folder to save into instead of the shows folder; refused from the network.
        #[serde(default)]
        output: Option<PathBuf>,
    },
    #[serde(rename = "param.list")]
    ParamList,
    #[serde(rename = "param.get")]
    ParamGet { name: String },
    #[serde(rename = "param.set")]
    ParamSet { name: String, value: Json },
    /// Developers only: reads a property of the console's state tree, local socket only.
    #[serde(rename = "raw.get")]
    RawGet {
        path: Vec<usize>,
        name: String,
        #[serde(default, rename = "unsafe")]
        allow_unsafe: bool,
    },
    /// Developers only: writes any property, local socket only, `unsafe` must be `true`.
    #[serde(rename = "raw.set")]
    RawSet {
        path: Vec<usize>,
        name: String,
        value: Json,
        #[serde(default, rename = "unsafe")]
        allow_unsafe: bool,
    },
    /// Plays a note on the console's MIDI port (channel 1 to 16).
    #[serde(rename = "midi.note")]
    MidiNote {
        channel: u8,
        note: u8,
        #[serde(default = "default_velocity")]
        velocity: u8,
        #[serde(default = "default_duration")]
        duration_ms: u32,
    },
    /// Brings the application window to the front.
    #[serde(rename = "app.show")]
    AppShow,
    /// The tiles of the soundboard of this computer, page by page.
    #[serde(rename = "sounds.list")]
    Sounds,
    /// Presses the tile of the soundboard called `name`, whatever the case; a tile that plays while
    /// held plays to its end.
    #[serde(rename = "sound.play")]
    SoundPlay { name: String },
    /// Stops the tile called `name`, or every sound of this computer without `name`.
    #[serde(rename = "sound.stop")]
    SoundStop {
        #[serde(default)]
        name: Option<String>,
    },
    /// OBS: the connection, the scenes, the one on air and the one in preview, studio mode.
    #[serde(rename = "obs.state")]
    ObsState,
    /// Puts `scene` on air, or in preview when studio mode is on.
    #[serde(rename = "obs.scene")]
    ObsScene { scene: String },
    /// Studio mode: takes the preview on air with the transition chosen in the settings.
    #[serde(rename = "obs.transition")]
    ObsTransition,
    #[serde(rename = "obs.studio")]
    ObsStudio { on: bool },
    /// Radio streaming: every destination, in words and as a code.
    #[serde(rename = "streaming.state")]
    StreamingState,
    /// Starts the stream to every destination, or to one when none is on air yet.
    #[serde(rename = "streaming.start")]
    StreamingStart {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        destination: Option<Pick>,
    },
    /// Stops the stream to every destination, or to one.
    #[serde(rename = "streaming.stop")]
    StreamingStop {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        destination: Option<Pick>,
    },
    /// The outputs that share the sound on the local network.
    #[serde(rename = "lan.state")]
    LanState,
    /// The HTTP stream of Simple mode.
    #[serde(rename = "lan.share")]
    LanShare { on: bool },
    /// One output by name: `http`, `rtp`, `rtsp`, `ndi`, `vban-send` or `vban-receive`.
    #[serde(rename = "lan.output")]
    LanOutput { name: String, on: bool },
    /// The mixes made on this computer, with their channels.
    #[serde(rename = "mixes.list")]
    Mixes,
    /// Changes one channel of a mix: `channel` is its position in the mix (from 1), its source
    /// (`fader-1`) or its name. At least one of the three values is needed.
    #[serde(rename = "mix.strip")]
    MixStrip {
        mix: Pick,
        channel: ChannelRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level_db: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        muted: Option<bool>,
        #[serde(default, rename = "in", skip_serializing_if = "Option::is_none")]
        in_mix: Option<bool>,
    },
    /// Makes a virtual channel: a mix with the channels and the effects of `start` (`microphones`,
    /// `microphones-and-pads`, `everything` or `empty`, which is what it is without it).
    #[serde(rename = "mix.create")]
    MixCreate {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        offer: Option<bool>,
    },
    /// Chooses the channels that go in a mix; the others are taken out.
    #[serde(rename = "mix.channels")]
    MixChannels { mix: Pick, channels: Vec<ChannelRef> },
    /// Changes one effect of a mix: on or off, its settings by name, its place in the chain from 1. At
    /// least one of them is needed.
    #[serde(rename = "mix.effect")]
    MixEffect {
        mix: Pick,
        effect: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<bool>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        settings: BTreeMap<String, f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        place: Option<u32>,
    },
    /// Makes a mix a microphone for other software, or stops.
    #[serde(rename = "mix.offer")]
    MixOffer { mix: Pick, on: bool },
    /// The compositions kept on this computer, and the one that runs.
    #[serde(rename = "compositions.list")]
    Compositions,
    /// Runs a composition by its `id` or its `name`, whatever the case. It runs away from the
    /// request, which answers when it has started; its progress is the `compositions` topic.
    #[serde(rename = "composition.run")]
    CompositionRun {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// Stops the composition that runs, after the step it is on.
    #[serde(rename = "composition.stop")]
    CompositionStop,
    /// Answers the question a composition asks before it goes on.
    #[serde(rename = "composition.answer")]
    CompositionAnswer { yes: bool },
    #[serde(rename = "events.subscribe")]
    Subscribe(SubscribeParams),
    #[serde(rename = "events.unsubscribe")]
    Unsubscribe,
}

impl Command {
    /// True for commands that change the console or the world around it.
    pub fn is_write(&self) -> bool {
        !matches!(
            self,
            Command::Version
                | Command::Consoles
                | Command::State
                | Command::Channels
                | Command::Pads
                | Command::Recordings
                | Command::Shows
                | Command::Recorder
                | Command::Sounds
                | Command::ObsState
                | Command::StreamingState
                | Command::LanState
                | Command::Mixes
                | Command::Compositions
                | Command::ParamList
                | Command::ParamGet { .. }
                | Command::RawGet { .. }
                | Command::Subscribe(_)
                | Command::Unsubscribe
        )
    }
}

impl Command {
    /// True for commands whose effect is lost for good on the wrong console: with several of them
    /// connected, they have to name theirs.
    pub fn cannot_be_undone(&self) -> bool {
        matches!(
            self,
            Command::RecorderStart
                | Command::RecorderPause
                | Command::RecorderResume
                | Command::RecorderStop
                | Command::RecordingDelete { .. }
                | Command::ParamSet { .. }
                | Command::RawSet { .. }
        )
    }
}

/// One console of `consoles.list`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConsoleEntry {
    /// Position from 1, as in the switcher of the window.
    pub number: u32,
    pub name: String,
    pub model: String,
    /// Identity that does not change with the name, the port or the USB mode; only given on the
    /// local socket.
    pub key: Option<String>,
    /// As in [`ConnectionInfo::state`].
    pub state: String,
    /// Used by requests that name no console.
    pub shown: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubscribeParams {
    /// Empty means every topic except `meters`.
    #[serde(default)]
    pub topics: Vec<Topic>,
    /// Only events about these channels; empty means all.
    #[serde(default)]
    pub channels: Vec<ChannelRef>,
    /// Meter events per second (1 to 30); only used with the `meters` topic.
    #[serde(default)]
    pub meters_hz: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    Connection,
    Channel,
    Pad,
    Bank,
    Recorder,
    Meters,
    Obs,
    Streaming,
    Lan,
    Mixes,
    Compositions,
}

impl Topic {
    pub const ALL: [Topic; 11] = [
        Topic::Connection,
        Topic::Channel,
        Topic::Pad,
        Topic::Bank,
        Topic::Recorder,
        Topic::Meters,
        Topic::Obs,
        Topic::Streaming,
        Topic::Lan,
        Topic::Mixes,
        Topic::Compositions,
    ];

    /// True for the topics about the application and not about a console: they must be asked for,
    /// and are never part of "everything".
    pub fn is_application(self) -> bool {
        matches!(self, Topic::Obs | Topic::Streaming | Topic::Lan | Topic::Mixes | Topic::Compositions)
    }

    /// The topics about a console, meters included.
    pub fn console_bits() -> u16 {
        Topic::ALL.iter().filter(|t| !t.is_application()).fold(0, |mask, t| mask | t.bit())
    }

    /// The topics a subscription gets when it names none: those of the console, without the meters.
    pub fn default_bits() -> u16 {
        Topic::console_bits() & !Topic::Meters.bit()
    }

    pub fn name(self) -> &'static str {
        match self {
            Topic::Connection => "connection",
            Topic::Channel => "channel",
            Topic::Pad => "pad",
            Topic::Bank => "bank",
            Topic::Recorder => "recorder",
            Topic::Meters => "meters",
            Topic::Obs => "obs",
            Topic::Streaming => "streaming",
            Topic::Lan => "lan",
            Topic::Mixes => "mixes",
            Topic::Compositions => "compositions",
        }
    }

    pub fn from_name(name: &str) -> Option<Topic> {
        Topic::ALL.into_iter().find(|t| t.name() == name)
    }

    pub fn bit(self) -> u16 {
        1 << (self as u8)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChannelInfo {
    /// Position from 1; 7 to 9 are the virtual faders.
    pub channel: u8,
    pub label: String,
    /// What the channel plays, such as "Combo 1".
    pub name: String,
    /// The name the person gave to the channel on this computer; absent when there is none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(rename = "virtual")]
    pub is_virtual: bool,
    pub muted: bool,
    pub listening: bool,
    /// Level heard, from 0 to 1.
    pub level: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PadSlotInfo {
    pub pad: u8,
    pub name: String,
    pub assigned: bool,
    pub active: bool,
    /// Index in the console's 12-colour pad palette, from 0.
    #[serde(default)]
    pub colour: Option<u8>,
    /// Plays only while pressed: use `pad.hold`.
    #[serde(default)]
    pub hold: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PadBankInfo {
    pub bank: u8,
    pub slots: Vec<PadSlotInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PadInfo {
    pub bank: u8,
    pub pad: u8,
    pub kind: String,
    pub name: String,
    pub active: bool,
    pub file: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecorderInfo {
    /// `idle`, `recording`, `paused`, `unavailable` or `unknown`.
    pub state: String,
    pub elapsed_ms: i64,
    pub destination: Option<String>,
    pub remaining_s: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConnectionInfo {
    /// `searching`, `protection_needed`, `connecting`, `connected`, `demo`, `unsupported` or `failed`.
    pub state: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConsoleInfo {
    pub device: String,
    pub firmware: Option<String>,
    pub show: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateInfo {
    pub api_version: u32,
    pub connection: ConnectionInfo,
    pub console: ConsoleInfo,
    pub channels: Vec<ChannelInfo>,
    pub pads: PadBankInfo,
    pub recorder: RecorderInfo,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VolumeInfo {
    pub kind: String,
    pub present: bool,
    pub capacity: u64,
    pub free: u64,
    pub destination: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecordingInfo {
    pub uid: Option<i64>,
    pub name: String,
    pub created_ms: Option<i64>,
    pub duration_s: Option<f64>,
    pub folder: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecordingsInfo {
    pub volumes: Vec<VolumeInfo>,
    pub recorder: RecorderInfo,
    pub recordings: Vec<RecordingInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShowEntry {
    pub name: String,
    pub exported_at: Option<String>,
    pub firmware: Option<String>,
    pub credentials_removed: bool,
    pub file: String,
    /// Full path, only given on the local socket.
    pub path: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MeterInfo {
    pub peak_db: f32,
    pub rms_db: f32,
    pub clip: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetersInfo {
    pub channels: Vec<MeterInfo>,
    pub main: MeterInfo,
}

/// Where OBS stands, as `obs.state` and the `obs` topic tell it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObsInfo {
    /// `off` (the application does not follow OBS), `connecting`, `connected` or `down`.
    pub state: String,
    pub connected: bool,
    /// Why OBS cannot be reached, when `state` is `down`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    pub scenes: Vec<String>,
    pub program: Option<String>,
    pub preview: Option<String>,
    pub studio: bool,
    pub recording: bool,
    pub streaming: bool,
}

/// One destination of radio streaming.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DestinationInfo {
    /// Position from 1, the number `streaming.stop` takes.
    pub index: u32,
    pub name: String,
    /// `icecast`, `shoutcast1` or `shoutcast2`.
    pub kind: String,
    /// `off`, `incomplete`, `connecting`, `live`, `retrying`, `failed` or `stopped`.
    pub code: String,
    /// The same, in words.
    pub state: String,
    pub live: bool,
    pub trouble: bool,
    /// Address of the server, without any password; only given on the local socket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
}

/// Radio streaming, as `streaming.state` and the `streaming` topic tell it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreamingInfo {
    /// `off`, `starting`, `on` or `ended`.
    pub code: String,
    pub state: String,
    /// The stream is starting or on.
    pub running: bool,
    /// At least one destination is live.
    pub on_air: bool,
    pub destinations: Vec<DestinationInfo>,
}

/// One output that shares the sound on the local network.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LanOutputInfo {
    pub name: String,
    pub label: String,
    /// Turned on in the settings.
    pub on: bool,
    /// Serving or sending now; an output that is on can fail to start, `text` says why.
    pub running: bool,
    pub text: String,
    /// Where to listen; absent when there is none, or when it holds the private key (local socket only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub who: String,
    /// The address holds a private key: it is left out on the network.
    #[serde(default)]
    pub private: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listeners: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packets: Option<u64>,
}

/// Sharing on the local network, as `lan.state` and the `lan` topic tell it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LanInfo {
    /// The HTTP stream of Simple mode is on.
    pub sharing: bool,
    pub outputs: Vec<LanOutputInfo>,
}

/// One channel of a mix on this computer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixStripInfo {
    /// Position in the mix, from 1.
    pub channel: u32,
    /// `fader-1`, `main`, `chat`…
    pub source: String,
    pub name: String,
    #[serde(rename = "in")]
    pub in_mix: bool,
    pub muted: bool,
    pub level_db: f32,
    pub pan: f32,
    /// Added after the effects of the mix, as it is.
    #[serde(default)]
    pub around: bool,
}

/// One effect of a mix, in the order the sound goes through them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixEffectInfo {
    /// `noise-reduction`, `gate`…
    pub effect: String,
    pub on: bool,
    pub settings: BTreeMap<String, f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixInfo {
    pub id: u32,
    pub name: String,
    pub stereo: bool,
    pub limiter: bool,
    pub offer: bool,
    /// What to choose as the microphone in other programs, while it is offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub microphone: Option<String>,
    /// How long the effects hold the sound back.
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default)]
    pub effects: Vec<MixEffectInfo>,
    pub channels: Vec<MixStripInfo>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MixesInfo {
    pub mixes: Vec<MixInfo>,
}

/// Something that happened, pushed to subscribers as the `event` notification.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "topic", rename_all = "snake_case")]
pub enum Event {
    Connection(ConnectionInfo),
    /// Sent with the whole channel state when any part of it changes.
    Channel(ChannelInfo),
    Pad {
        bank: u8,
        pad: u8,
        name: String,
        active: bool,
    },
    Bank {
        bank: u8,
    },
    Recorder(RecorderInfo),
    Meters(MetersInfo),
    /// Sent with the whole state of OBS when any part of it changes.
    Obs(ObsInfo),
    Streaming(StreamingInfo),
    Lan(LanInfo),
    Mixes(MixesInfo),
    /// A composition starts, goes through a step, waits for an answer, fails or ends.
    Composition(CompositionInfo),
}

impl Event {
    pub fn topic(&self) -> Topic {
        match self {
            Event::Connection(_) => Topic::Connection,
            Event::Channel(_) => Topic::Channel,
            Event::Pad { .. } => Topic::Pad,
            Event::Bank { .. } => Topic::Bank,
            Event::Recorder(_) => Topic::Recorder,
            Event::Meters(_) => Topic::Meters,
            Event::Obs(_) => Topic::Obs,
            Event::Streaming(_) => Topic::Streaming,
            Event::Lan(_) => Topic::Lan,
            Event::Mixes(_) => Topic::Mixes,
            Event::Composition(_) => Topic::Compositions,
        }
    }

    /// Channel number the event is about, if any.
    pub fn channel(&self) -> Option<u8> {
        match self {
            Event::Channel(c) => Some(c.channel),
            _ => None,
        }
    }
}

/// How far a composition has come.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompositionInfo {
    pub id: u32,
    pub name: String,
    /// `started`, `step`, `waiting`, `failed`, `done`, `stopped` or `declined`.
    pub state: String,
    /// The step it is on, from 1; 0 before the first.
    pub step: u32,
    pub steps: u32,
    /// What the step does, or what went wrong, in words.
    pub text: String,
}

/// One composition of `compositions.list`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompositionEntry {
    pub id: u32,
    pub name: String,
    /// Index in the 12-colour pad palette, from 0.
    pub colour: u8,
    pub steps: u32,
    pub running: bool,
}

/// The answer to `compositions.list`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompositionsInfo {
    pub compositions: Vec<CompositionEntry>,
    /// What the running one is doing, when one runs.
    pub running: Option<CompositionInfo>,
}

/// A documented named parameter, as listed by `param.list`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParamDoc {
    pub name: String,
    pub kind: String,
    pub writable: bool,
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn commands_use_the_method_and_params_shape() {
        let c: Command = serde_json::from_value(json!({
            "method": "channel.mute", "params": { "channel": "V2", "muted": true }
        }))
        .expect("parse");
        assert_eq!(c, Command::ChannelMute { channel: ChannelRef::Name("V2".into()), muted: true });
        let back = serde_json::to_value(&c).expect("serialize");
        assert_eq!(back, json!({ "method": "channel.mute", "params": { "channel": "V2", "muted": true } }));
        assert_eq!(
            serde_json::to_value(Command::State).expect("serialize"),
            json!({ "method": "state.get" })
        );
    }

    #[test]
    fn channels_are_numbers_or_names() {
        assert_eq!(ChannelRef::from("3"), ChannelRef::Number(3));
        assert_eq!(ChannelRef::from(" Combo 1 "), ChannelRef::Name("Combo 1".into()));
        let c: ChannelRef = serde_json::from_value(json!(4)).expect("number");
        assert_eq!(c, ChannelRef::Number(4));
    }

    #[test]
    fn events_carry_their_topic() {
        let e = Event::Bank { bank: 2 };
        assert_eq!(serde_json::to_value(&e).expect("serialize"), json!({ "topic": "bank", "bank": 2 }));
        let back: Event = serde_json::from_value(
            json!({ "topic": "pad", "bank": 1, "pad": 3, "name": "x", "active": true }),
        )
        .expect("parse");
        assert_eq!(back.topic(), Topic::Pad);
    }

    #[test]
    fn topic_bits_are_distinct() {
        let all = Topic::ALL.iter().fold(0u16, |m, t| m | t.bit());
        assert_eq!(all.count_ones() as usize, Topic::ALL.len());
        assert_eq!(Topic::from_name("meters"), Some(Topic::Meters));
        assert_eq!(Topic::from_name("streaming"), Some(Topic::Streaming));
        assert_eq!(Topic::from_name("nothing"), None);
    }

    #[test]
    fn the_topics_of_the_application_are_not_in_everything() {
        let console = Topic::default_bits();
        for topic in Topic::ALL {
            let wanted = !topic.is_application() && topic != Topic::Meters;
            assert_eq!(console & topic.bit() != 0, wanted, "{}", topic.name());
        }
    }

    #[test]
    fn the_commands_of_the_broadcast_side_use_their_names() {
        let command = |text: &str| serde_json::from_str::<Command>(text).expect("parse");
        assert_eq!(command(r#"{"method":"obs.state"}"#), Command::ObsState);
        assert_eq!(
            command(r#"{"method":"obs.scene","params":{"scene":"Intro"}}"#),
            Command::ObsScene { scene: "Intro".into() }
        );
        assert_eq!(
            command(r#"{"method":"obs.studio","params":{"on":true}}"#),
            Command::ObsStudio { on: true }
        );
        assert_eq!(
            command(r#"{"method":"streaming.stop","params":{}}"#),
            Command::StreamingStop { destination: None }
        );
        assert_eq!(
            command(r#"{"method":"streaming.start","params":{"destination":2}}"#),
            Command::StreamingStart { destination: Some(Pick::Number(2)) }
        );
        assert_eq!(
            command(r#"{"method":"lan.output","params":{"name":"rtsp","on":false}}"#),
            Command::LanOutput { name: "rtsp".into(), on: false }
        );
        let strip =
            command(r#"{"method":"mix.strip","params":{"mix":"Radio","channel":"fader-1","in":false}}"#);
        assert_eq!(
            strip,
            Command::MixStrip {
                mix: Pick::Name("Radio".into()),
                channel: ChannelRef::Name("fader-1".into()),
                level_db: None,
                muted: None,
                in_mix: Some(false),
            }
        );
        assert_eq!(
            serde_json::to_value(&strip).expect("serialize"),
            json!({ "method": "mix.strip", "params": { "mix": "Radio", "channel": "fader-1", "in": false } })
        );
        assert!(!Command::ObsState.is_write() && !Command::Mixes.is_write());
        assert!(Command::ObsTransition.is_write() && Command::LanShare { on: true }.is_write());
    }

    #[test]
    fn the_commands_of_the_virtual_channels_use_their_names() {
        let command = |text: &str| serde_json::from_str::<Command>(text).expect("parse");
        assert_eq!(
            command(r#"{"method":"mix.create","params":{"start":"microphones","offer":true}}"#),
            Command::MixCreate { start: Some("microphones".into()), name: None, offer: Some(true) }
        );
        assert_eq!(
            command(r#"{"method":"mix.channels","params":{"mix":"Voices","channels":[2,"fader-3"]}}"#),
            Command::MixChannels {
                mix: Pick::Name("Voices".into()),
                channels: vec![ChannelRef::Number(2), ChannelRef::Name("fader-3".into())],
            }
        );
        let effect = command(
            r#"{"method":"mix.effect","params":{"mix":1,"effect":"gate","on":true,"settings":{"threshold":-45.0}}}"#,
        );
        assert_eq!(
            effect,
            Command::MixEffect {
                mix: Pick::Number(1),
                effect: "gate".into(),
                on: Some(true),
                settings: BTreeMap::from([("threshold".to_string(), -45.0)]),
                place: None,
            }
        );
        assert_eq!(
            command(r#"{"method":"mix.offer","params":{"mix":1,"on":false}}"#),
            Command::MixOffer { mix: Pick::Number(1), on: false }
        );
        assert!(effect.is_write());
    }

    #[test]
    fn a_pick_is_a_number_or_a_name() {
        assert_eq!(Pick::from("2"), Pick::Number(2));
        assert_eq!(Pick::from(" Main radio "), Pick::Name("Main radio".into()));
    }

    #[test]
    fn the_events_of_the_application_carry_their_topic() {
        let event = Event::Mixes(MixesInfo::default());
        assert_eq!(
            serde_json::to_value(&event).expect("serialize"),
            json!({ "topic": "mixes", "mixes": [] })
        );
        assert_eq!(event.topic(), Topic::Mixes);
        let obs: Event = serde_json::from_value(json!({
            "topic": "obs", "state": "connected", "connected": true, "scenes": ["A"], "program": "A",
            "preview": null, "studio": false, "recording": false, "streaming": false
        }))
        .expect("parse");
        assert_eq!(obs.topic(), Topic::Obs);
    }
}
