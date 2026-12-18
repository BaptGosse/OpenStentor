//! Commands, results and events of the automation interface. Nothing here depends on how they
//! travel: the same values are used on the local socket, WebSocket, OSC and in the command line.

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
    /// Moves what the console plays to `seconds` from its start. Needs the behaviour under test
    /// `player-seek`.
    #[serde(rename = "recording.seek")]
    RecordingSeek {
        #[serde(default)]
        uid: Option<i64>,
        seconds: f64,
    },
    /// Deletes recordings from the card of the console, one at a time. Local socket only; needs the
    /// behaviour under test `delete-recordings` and `confirm: true`: it cannot be undone.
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
}

impl Topic {
    pub const ALL: [Topic; 6] =
        [Topic::Connection, Topic::Channel, Topic::Pad, Topic::Bank, Topic::Recorder, Topic::Meters];

    pub fn name(self) -> &'static str {
        match self {
            Topic::Connection => "connection",
            Topic::Channel => "channel",
            Topic::Pad => "pad",
            Topic::Bank => "bank",
            Topic::Recorder => "recorder",
            Topic::Meters => "meters",
        }
    }

    pub fn from_name(name: &str) -> Option<Topic> {
        Topic::ALL.into_iter().find(|t| t.name() == name)
    }

    pub fn bit(self) -> u8 {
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
        let all = Topic::ALL.iter().fold(0u8, |m, t| m | t.bit());
        assert_eq!(all.count_ones() as usize, Topic::ALL.len());
        assert_eq!(Topic::from_name("meters"), Some(Topic::Meters));
        assert_eq!(Topic::from_name("nothing"), None);
    }
}
