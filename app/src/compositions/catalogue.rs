//! The one catalogue of what a step can do, with the parameters each kind takes. The editor of
//! the page works on `(Kind, values)`: [`to_task`] makes the step of it and [`of_task`] gives it back.
//! A step that the editor cannot show (a program, a key, a command written in a file) is of kind
//! [`Kind::Other`] and is kept as it is.

use openstentor_i18n::{self as i18n, tr, tr_noop};

use super::{MAX_WAIT_MS, Task};
use crate::api::midi::Action;
use crate::api::obs::Toggle;
use crate::api::types::{ChannelRef, Command, Pick};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mute,
    Unmute,
    FaderLevel,
    PressPad,
    SelectBank,
    RecordStart,
    RecordPause,
    RecordResume,
    RecordStop,
    Marker,
    ObsScene,
    ObsFade,
    ObsTake,
    ObsCut,
    ObsSource,
    ObsMute,
    ObsVolume,
    ObsMedia,
    ObsStudio,
    ObsRecording,
    ObsStreaming,
    ObsReplay,
    ObsScreenshot,
    ObsVirtualCam,
    RadioStart,
    RadioStop,
    LanOutput,
    MixLevel,
    MixMute,
    MixIn,
    PlaySound,
    StopSounds,
    Wait,
    Confirm,
    /// A step the editor cannot show as fields.
    Other,
}

/// The families of the picker, in order.
pub const GROUPS: [&str; 6] = [
    tr_noop!("Console"),
    tr_noop!("OBS"),
    tr_noop!("Radio and network"),
    tr_noop!("Mixes"),
    tr_noop!("This computer"),
    tr_noop!("Sequence"),
];

const CONSOLE: &[Kind] = &[
    Kind::Mute,
    Kind::Unmute,
    Kind::FaderLevel,
    Kind::PressPad,
    Kind::SelectBank,
    Kind::RecordStart,
    Kind::RecordPause,
    Kind::RecordResume,
    Kind::RecordStop,
    Kind::Marker,
];
const OBS: &[Kind] = &[
    Kind::ObsScene,
    Kind::ObsFade,
    Kind::ObsTake,
    Kind::ObsCut,
    Kind::ObsSource,
    Kind::ObsMute,
    Kind::ObsVolume,
    Kind::ObsMedia,
    Kind::ObsStudio,
    Kind::ObsRecording,
    Kind::ObsStreaming,
    Kind::ObsReplay,
    Kind::ObsScreenshot,
    Kind::ObsVirtualCam,
];
const BROADCAST: &[Kind] = &[Kind::RadioStart, Kind::RadioStop, Kind::LanOutput];
const MIXES: &[Kind] = &[Kind::MixLevel, Kind::MixMute, Kind::MixIn];
const COMPUTER: &[Kind] = &[Kind::PlaySound, Kind::StopSounds];
const SEQUENCE: &[Kind] = &[Kind::Wait, Kind::Confirm];

/// The kinds of the family `group`, counted from 0.
pub fn kinds_of(group: usize) -> &'static [Kind] {
    [CONSOLE, OBS, BROADCAST, MIXES, COMPUTER, SEQUENCE].get(group).copied().unwrap_or(&[])
}

impl Kind {
    /// The family of the picker the kind is in, `None` for [`Kind::Other`].
    pub fn group(self) -> Option<usize> {
        (0..GROUPS.len()).find(|g| kinds_of(*g).contains(&self))
    }

    pub fn position(self) -> Option<usize> {
        kinds_of(self.group()?).iter().position(|k| *k == self)
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Mute => tr_noop!("Mute a channel"),
            Kind::Unmute => tr_noop!("Unmute a channel"),
            Kind::FaderLevel => tr_noop!("Set a virtual fader"),
            Kind::PressPad => tr_noop!("Press a pad"),
            Kind::SelectBank => tr_noop!("Select a pad bank"),
            Kind::RecordStart => tr_noop!("Start recording"),
            Kind::RecordPause => tr_noop!("Pause recording"),
            Kind::RecordResume => tr_noop!("Resume recording"),
            Kind::RecordStop => tr_noop!("Stop recording"),
            Kind::Marker => tr_noop!("Drop a marker"),
            Kind::ObsScene => tr_noop!("Switch OBS to a scene"),
            Kind::ObsFade => tr_noop!("Fade OBS to a scene"),
            Kind::ObsTake => tr_noop!("Take the preview on air in OBS"),
            Kind::ObsCut => tr_noop!("Cut to the preview in OBS"),
            Kind::ObsSource => tr_noop!("Show or hide a source in OBS"),
            Kind::ObsMute => tr_noop!("Mute or unmute a source in OBS"),
            Kind::ObsVolume => tr_noop!("Set the volume of a source in OBS"),
            Kind::ObsMedia => tr_noop!("Restart a media in OBS"),
            Kind::ObsStudio => tr_noop!("Turn studio mode on or off in OBS"),
            Kind::ObsRecording => tr_noop!("Start or stop recording in OBS"),
            Kind::ObsStreaming => tr_noop!("Start or stop streaming in OBS"),
            Kind::ObsReplay => tr_noop!("Save the replay buffer of OBS"),
            Kind::ObsScreenshot => tr_noop!("Take a screenshot in OBS"),
            Kind::ObsVirtualCam => tr_noop!("Start or stop the virtual camera of OBS"),
            Kind::RadioStart => tr_noop!("Start the radio stream"),
            Kind::RadioStop => tr_noop!("Stop the radio stream"),
            Kind::LanOutput => tr_noop!("Turn an output of the local network on or off"),
            Kind::MixLevel => tr_noop!("Set the level of a channel in a mix"),
            Kind::MixMute => tr_noop!("Mute a channel in a mix"),
            Kind::MixIn => tr_noop!("Put a channel in or out of a mix"),
            Kind::PlaySound => tr_noop!("Play a sound of the soundboard"),
            Kind::StopSounds => tr_noop!("Stop all sounds of this computer"),
            Kind::Wait => tr_noop!("Wait"),
            Kind::Confirm => tr_noop!("Ask before going on"),
            Kind::Other => tr_noop!("Another action"),
        }
    }
}

/// What a parameter is picked from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    /// A channel of the console, counted from 1.
    Channel,
    /// A virtual fader of the console: 7 to 9.
    Virtual,
    Number {
        min: f64,
        max: f64,
        step: f64,
        decimals: i32,
        unit: &'static str,
    },
    /// A scene of OBS, typed or picked from the ones OBS lists.
    Scene,
    Text {
        placeholder: &'static str,
    },
    /// One of a fixed list of `(value, label)`.
    Fixed(&'static [(&'static str, &'static str)]),
    Mix,
    Tile,
}

#[derive(Clone, Copy, Debug)]
pub struct Param {
    pub label: &'static str,
    pub input: Input,
    pub default: &'static str,
}

const SHOW: &[(&str, &str)] =
    &[("on", tr_noop!("Show")), ("off", tr_noop!("Hide")), ("flip", tr_noop!("Toggle"))];
const MUTE: &[(&str, &str)] =
    &[("on", tr_noop!("Mute")), ("off", tr_noop!("Unmute")), ("flip", tr_noop!("Toggle"))];
const ON_OFF: &[(&str, &str)] = &[("on", tr_noop!("On")), ("off", tr_noop!("Off"))];
const MIX_MUTED: &[(&str, &str)] = &[("on", tr_noop!("Muted")), ("off", tr_noop!("Not muted"))];
const MIX_IN: &[(&str, &str)] = &[("on", tr_noop!("In the mix")), ("off", tr_noop!("Out of the mix"))];
const LAN: &[(&str, &str)] = &[
    ("http", tr_noop!("HTTP stream")),
    ("rtp", tr_noop!("RTP stream")),
    ("rtsp", tr_noop!("RTSP stream")),
    ("ndi", tr_noop!("NDI audio")),
    ("vban-send", tr_noop!("VBAN intercom, send")),
    ("vban-receive", tr_noop!("VBAN intercom, receive")),
];

const BANK: Input = Input::Number { min: 1.0, max: 8.0, step: 1.0, decimals: 0, unit: "" };
const SCENE: Param = Param { label: tr_noop!("Scene"), input: Input::Scene, default: "" };
const SOURCE: Param = Param {
    label: tr_noop!("Source"),
    input: Input::Text { placeholder: tr_noop!("The name, as OBS shows it") },
    default: "",
};
const CHANNEL: Param = Param { label: tr_noop!("Channel"), input: Input::Channel, default: "1" };
const MIX: Param = Param { label: tr_noop!("Mix"), input: Input::Mix, default: "" };
const IN_MIX: Param = Param {
    label: tr_noop!("Channel of the mix"),
    input: Input::Text { placeholder: tr_noop!("Its position, its source or its name") },
    default: "",
};

/// The parameters of a kind, in the order they are shown.
pub fn params(kind: Kind) -> Vec<Param> {
    match kind {
        Kind::Mute | Kind::Unmute => vec![CHANNEL],
        Kind::FaderLevel => vec![
            Param { label: tr_noop!("Virtual fader"), input: Input::Virtual, default: "7" },
            Param {
                label: tr_noop!("Level"),
                input: Input::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, unit: "%" },
                default: "75",
            },
        ],
        Kind::PressPad => vec![
            Param { label: tr_noop!("Bank"), input: BANK, default: "1" },
            Param { label: tr_noop!("Pad"), input: BANK, default: "1" },
        ],
        Kind::SelectBank => vec![Param { label: tr_noop!("Bank"), input: BANK, default: "1" }],
        Kind::ObsScene | Kind::ObsFade => vec![SCENE],
        Kind::ObsSource => vec![
            SCENE,
            SOURCE,
            Param { label: tr_noop!("What it does"), input: Input::Fixed(SHOW), default: "flip" },
        ],
        Kind::ObsMute => vec![
            Param {
                label: tr_noop!("Audio source"),
                input: Input::Text { placeholder: tr_noop!("The name, as OBS shows it") },
                default: "",
            },
            Param { label: tr_noop!("What it does"), input: Input::Fixed(MUTE), default: "flip" },
        ],
        Kind::ObsVolume => vec![
            Param {
                label: tr_noop!("Audio source"),
                input: Input::Text { placeholder: tr_noop!("The name, as OBS shows it") },
                default: "",
            },
            Param {
                label: tr_noop!("Volume"),
                input: Input::Number { min: -100.0, max: 26.0, step: 1.0, decimals: 0, unit: "dB" },
                default: "-20",
            },
        ],
        Kind::ObsMedia => vec![Param {
            label: tr_noop!("Media source"),
            input: Input::Text { placeholder: tr_noop!("The name, as OBS shows it") },
            default: "",
        }],
        Kind::ObsStudio => {
            vec![Param { label: tr_noop!("Studio mode"), input: Input::Fixed(ON_OFF), default: "on" }]
        }
        Kind::RadioStart | Kind::RadioStop => vec![Param {
            label: tr_noop!("Destination"),
            input: Input::Text { placeholder: tr_noop!("Empty for every destination") },
            default: "",
        }],
        Kind::LanOutput => vec![
            Param { label: tr_noop!("Output"), input: Input::Fixed(LAN), default: "ndi" },
            Param { label: tr_noop!("State"), input: Input::Fixed(ON_OFF), default: "on" },
        ],
        Kind::MixLevel => vec![
            MIX,
            IN_MIX,
            Param {
                label: tr_noop!("Level"),
                input: Input::Number { min: -80.0, max: 12.0, step: 1.0, decimals: 0, unit: "dB" },
                default: "-20",
            },
        ],
        Kind::MixMute => vec![
            MIX,
            IN_MIX,
            Param { label: tr_noop!("State"), input: Input::Fixed(MIX_MUTED), default: "on" },
        ],
        Kind::MixIn => {
            vec![MIX, IN_MIX, Param { label: tr_noop!("State"), input: Input::Fixed(MIX_IN), default: "off" }]
        }
        Kind::PlaySound => vec![Param { label: tr_noop!("Sound"), input: Input::Tile, default: "" }],
        Kind::Wait => vec![Param {
            label: tr_noop!("Time"),
            input: Input::Number {
                min: 0.0,
                max: f64::from(MAX_WAIT_MS),
                step: 100.0,
                decimals: 0,
                unit: "ms",
            },
            default: "1000",
        }],
        Kind::Confirm => vec![Param {
            label: tr_noop!("Question"),
            input: Input::Text { placeholder: tr_noop!("What to ask, for instance: On air?") },
            default: "",
        }],
        _ => Vec::new(),
    }
}

/// What the pickers offer that is not fixed: the things that exist now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Context {
    pub scenes: Vec<String>,
    pub mixes: Vec<String>,
    pub tiles: Vec<String>,
}

impl Context {
    /// What exists now: the scenes OBS told, the mixes of this computer, the tiles of the soundboard.
    pub fn live() -> Context {
        Context {
            scenes: crate::api::obs::live().state().scenes,
            mixes: crate::softmix::shared().list().into_iter().map(|(_, name)| name).collect(),
            tiles: crate::soundboard::snapshot().tiles().map(|t| t.name.clone()).collect(),
        }
    }
}

/// The name of channel `n` for a picker.
pub fn channel_label(n: u32) -> String {
    if n > 6 { tr!("Virtual fader {number}", number = n - 6) } else { tr!("Channel {number}", number = n) }
}

/// The values a new step of this kind starts with.
pub fn defaults(kind: Kind, context: &Context) -> Vec<String> {
    params(kind)
        .iter()
        .map(|p| match p.input {
            Input::Scene if p.default.is_empty() => context.scenes.first().cloned().unwrap_or_default(),
            Input::Mix if p.default.is_empty() => context.mixes.first().cloned().unwrap_or_default(),
            Input::Tile if p.default.is_empty() => context.tiles.first().cloned().unwrap_or_default(),
            _ => p.default.to_string(),
        })
        .collect()
}

fn value(values: &[String], at: usize) -> &str {
    values.get(at).map_or("", |v| v.trim())
}

fn number(values: &[String], at: usize, default: f64) -> f64 {
    value(values, at).parse().ok().filter(|n: &f64| n.is_finite()).unwrap_or(default)
}

fn count(values: &[String], at: usize) -> u32 {
    number(values, at, 1.0).round().clamp(1.0, 9.0) as u32
}

fn byte(values: &[String], at: usize) -> u8 {
    number(values, at, 1.0).round().clamp(1.0, 8.0) as u8
}

fn toggle(values: &[String], at: usize) -> Toggle {
    match value(values, at) {
        "on" => Toggle::On,
        "off" => Toggle::Off,
        _ => Toggle::Flip,
    }
}

fn toggle_word(toggle: Toggle) -> &'static str {
    match toggle {
        Toggle::On => "on",
        Toggle::Off => "off",
        Toggle::Flip => "flip",
    }
}

fn on(values: &[String], at: usize) -> bool {
    value(values, at) != "off"
}

fn pick(text: &str) -> Pick {
    Pick::from(text)
}

fn destination(values: &[String]) -> Option<Pick> {
    Some(value(values, 0)).filter(|v| !v.is_empty()).map(pick)
}

fn api(command: Command) -> Task {
    Task::Action { action: Action::Api { command } }
}

/// The step made of what the editor holds.
pub fn to_task(kind: Kind, values: &[String]) -> Task {
    let text = |at: usize| value(values, at).to_string();
    match kind {
        Kind::Mute => {
            api(Command::ChannelMute { channel: ChannelRef::Number(count(values, 0)), muted: true })
        }
        Kind::Unmute => {
            api(Command::ChannelMute { channel: ChannelRef::Number(count(values, 0)), muted: false })
        }
        Kind::FaderLevel => api(Command::ChannelLevel {
            channel: ChannelRef::Number(count(values, 0)),
            level: (number(values, 1, 75.0).clamp(0.0, 100.0) / 100.0) as f32,
        }),
        Kind::PressPad => api(Command::PadPress { bank: byte(values, 0), pad: byte(values, 1) }),
        Kind::SelectBank => api(Command::BankSelect { bank: byte(values, 0) }),
        Kind::RecordStart => api(Command::RecorderStart),
        Kind::RecordPause => api(Command::RecorderPause),
        Kind::RecordResume => api(Command::RecorderResume),
        Kind::RecordStop => api(Command::RecorderStop),
        Kind::Marker => api(Command::RecorderMarker),
        Kind::ObsScene => Task::Action { action: Action::ObsScene { scene: text(0) } },
        Kind::ObsFade => Task::ObsFade { scene: text(0) },
        Kind::ObsTake => Task::Action { action: Action::ObsTake },
        Kind::ObsCut => Task::ObsCut,
        Kind::ObsSource => Task::Action {
            action: Action::ObsSource { scene: text(0), source: text(1), show: toggle(values, 2) },
        },
        Kind::ObsMute => Task::Action { action: Action::ObsMute { input: text(0), mute: toggle(values, 1) } },
        Kind::ObsVolume => {
            Task::ObsVolume { input: text(0), db: number(values, 1, -20.0).clamp(-100.0, 26.0) }
        }
        Kind::ObsMedia => Task::ObsMedia { input: text(0) },
        Kind::ObsStudio => Task::ObsStudio { on: on(values, 0) },
        Kind::ObsRecording => Task::Action { action: Action::ObsRecording },
        Kind::ObsStreaming => Task::Action { action: Action::ObsStreaming },
        Kind::ObsReplay => Task::Action { action: Action::ObsReplay },
        Kind::ObsScreenshot => Task::Action { action: Action::ObsScreenshot },
        Kind::ObsVirtualCam => Task::Action { action: Action::ObsVirtualCam },
        Kind::RadioStart => api(Command::StreamingStart { destination: destination(values) }),
        Kind::RadioStop => api(Command::StreamingStop { destination: destination(values) }),
        Kind::LanOutput => api(Command::LanOutput { name: text(0), on: on(values, 1) }),
        Kind::MixLevel => api(Command::MixStrip {
            mix: pick(value(values, 0)),
            channel: ChannelRef::from(value(values, 1)),
            level_db: Some(number(values, 2, -20.0).clamp(-80.0, 12.0) as f32),
            muted: None,
            in_mix: None,
        }),
        Kind::MixMute => api(Command::MixStrip {
            mix: pick(value(values, 0)),
            channel: ChannelRef::from(value(values, 1)),
            level_db: None,
            muted: Some(on(values, 2)),
            in_mix: None,
        }),
        Kind::MixIn => api(Command::MixStrip {
            mix: pick(value(values, 0)),
            channel: ChannelRef::from(value(values, 1)),
            level_db: None,
            muted: None,
            in_mix: Some(on(values, 2)),
        }),
        Kind::PlaySound => api(Command::SoundPlay { name: text(0) }),
        Kind::StopSounds => api(Command::SoundStop { name: None }),
        Kind::Wait => {
            Task::Wait { ms: number(values, 0, 1000.0).round().clamp(0.0, f64::from(MAX_WAIT_MS)) as u32 }
        }
        Kind::Confirm => Task::Confirm { message: text(0) },
        Kind::Other => Task::Wait { ms: 0 },
    }
}

fn texts<const N: usize>(items: [String; N]) -> Vec<String> {
    items.into()
}

fn level_text(level: f32) -> String {
    format!("{}", (level.clamp(0.0, 1.0) * 100.0).round())
}

fn db_text(db: f64) -> String {
    format!("{}", db.round())
}

fn channel_number(channel: &ChannelRef) -> Option<String> {
    match channel {
        ChannelRef::Number(n) => Some(n.to_string()),
        ChannelRef::Name(_) => None,
    }
}

/// What the editor shows of a step.
pub fn of_task(task: &Task) -> (Kind, Vec<String>) {
    let other = || (Kind::Other, Vec::new());
    match task {
        Task::Wait { ms } => (Kind::Wait, texts([ms.to_string()])),
        Task::Confirm { message } => (Kind::Confirm, texts([message.clone()])),
        Task::ObsCut => (Kind::ObsCut, Vec::new()),
        Task::ObsFade { scene } => (Kind::ObsFade, texts([scene.clone()])),
        Task::ObsMedia { input } => (Kind::ObsMedia, texts([input.clone()])),
        Task::ObsVolume { input, db } => (Kind::ObsVolume, texts([input.clone(), db_text(*db)])),
        Task::ObsStudio { on } => (Kind::ObsStudio, texts([(if *on { "on" } else { "off" }).to_string()])),
        Task::Action { action } => match action {
            Action::ObsScene { scene } => (Kind::ObsScene, texts([scene.clone()])),
            Action::ObsTake => (Kind::ObsTake, Vec::new()),
            Action::ObsSource { scene, source, show } => {
                (Kind::ObsSource, texts([scene.clone(), source.clone(), toggle_word(*show).into()]))
            }
            Action::ObsMute { input, mute } => {
                (Kind::ObsMute, texts([input.clone(), toggle_word(*mute).into()]))
            }
            Action::ObsRecording => (Kind::ObsRecording, Vec::new()),
            Action::ObsStreaming => (Kind::ObsStreaming, Vec::new()),
            Action::ObsReplay => (Kind::ObsReplay, Vec::new()),
            Action::ObsScreenshot => (Kind::ObsScreenshot, Vec::new()),
            Action::ObsVirtualCam => (Kind::ObsVirtualCam, Vec::new()),
            Action::Api { command } => of_command(command).unwrap_or_else(other),
            _ => other(),
        },
    }
}

fn of_command(command: &Command) -> Option<(Kind, Vec<String>)> {
    Some(match command {
        Command::ChannelMute { channel, muted } => {
            (if *muted { Kind::Mute } else { Kind::Unmute }, texts([channel_number(channel)?]))
        }
        Command::ChannelLevel { channel, level } => {
            (Kind::FaderLevel, texts([channel_number(channel)?, level_text(*level)]))
        }
        Command::PadPress { bank, pad } => (Kind::PressPad, texts([bank.to_string(), pad.to_string()])),
        Command::BankSelect { bank } => (Kind::SelectBank, texts([bank.to_string()])),
        Command::RecorderStart => (Kind::RecordStart, Vec::new()),
        Command::RecorderPause => (Kind::RecordPause, Vec::new()),
        Command::RecorderResume => (Kind::RecordResume, Vec::new()),
        Command::RecorderStop => (Kind::RecordStop, Vec::new()),
        Command::RecorderMarker => (Kind::Marker, Vec::new()),
        Command::ObsScene { scene } => (Kind::ObsScene, texts([scene.clone()])),
        Command::ObsTransition => (Kind::ObsTake, Vec::new()),
        Command::ObsStudio { on } => (Kind::ObsStudio, texts([(if *on { "on" } else { "off" }).to_string()])),
        Command::StreamingStart { destination } => {
            (Kind::RadioStart, texts([destination.as_ref().map(ToString::to_string).unwrap_or_default()]))
        }
        Command::StreamingStop { destination } => {
            (Kind::RadioStop, texts([destination.as_ref().map(ToString::to_string).unwrap_or_default()]))
        }
        Command::LanShare { on } => {
            (Kind::LanOutput, texts(["http".into(), (if *on { "on" } else { "off" }).into()]))
        }
        Command::LanOutput { name, on } => {
            (Kind::LanOutput, texts([name.clone(), (if *on { "on" } else { "off" }).into()]))
        }
        Command::MixStrip { mix, channel, level_db, muted, in_mix } => {
            let head = [mix.to_string(), channel.to_string()];
            let with = |last: String| texts([head[0].clone(), head[1].clone(), last]);
            let word = |on: bool| (if on { "on" } else { "off" }).to_string();
            match (level_db, muted, in_mix) {
                (Some(db), None, None) => (Kind::MixLevel, with(db_text(f64::from(*db)))),
                (None, Some(m), None) => (Kind::MixMute, with(word(*m))),
                (None, None, Some(i)) => (Kind::MixIn, with(word(*i))),
                _ => return None,
            }
        }
        Command::SoundPlay { name } => (Kind::PlaySound, texts([name.clone()])),
        Command::SoundStop { name: None } => (Kind::StopSounds, Vec::new()),
        _ => return None,
    })
}

/// What is missing from a step before it can run, in words; `None` when it is complete.
pub fn problem(task: &Task) -> Option<String> {
    let (kind, values) = of_task(task);
    let empty = |at: usize| value(&values, at).is_empty();
    match kind {
        Kind::ObsScene | Kind::ObsFade if empty(0) => Some(tr!("Enter the name of the OBS scene")),
        Kind::ObsSource if empty(0) => Some(tr!("Enter the name of the OBS scene")),
        Kind::ObsSource if empty(1) => Some(tr!("Enter the name of the OBS source")),
        Kind::ObsMute | Kind::ObsVolume | Kind::ObsMedia if empty(0) => {
            Some(tr!("Enter the name of the OBS source"))
        }
        Kind::MixLevel | Kind::MixMute | Kind::MixIn if empty(0) => Some(tr!("Choose a mix")),
        Kind::MixLevel | Kind::MixMute | Kind::MixIn if empty(1) => Some(tr!("Name the channel of the mix")),
        Kind::PlaySound if empty(0) => Some(tr!("Choose the sound to play.")),
        _ => None,
    }
}

/// The step in a sentence, for the list and for the progress.
pub fn describe(task: &Task) -> String {
    let (kind, v) = of_task(task);
    let at = |i: usize| value(&v, i).to_string();
    let channel = |i: usize| channel_label(count(&v, i));
    let word = |list: &[(&str, &str)], i: usize| {
        list.iter().find(|(key, _)| *key == value(&v, i)).map(|(_, label)| i18n::t(label)).unwrap_or_default()
    };
    match kind {
        Kind::Mute => tr!("Mute {channel}", channel = channel(0)),
        Kind::Unmute => tr!("Unmute {channel}", channel = channel(0)),
        Kind::FaderLevel => tr!("Set {channel} to {level}%", channel = channel(0), level = at(1)),
        Kind::PressPad => tr!("Press pad {pad} of bank {bank}", pad = at(1), bank = at(0)),
        Kind::SelectBank => tr!("Select bank {bank}", bank = at(0)),
        Kind::RecordStart => tr!("Start recording"),
        Kind::RecordPause => tr!("Pause recording"),
        Kind::RecordResume => tr!("Resume recording"),
        Kind::RecordStop => tr!("Stop recording"),
        Kind::Marker => tr!("Drop a marker"),
        Kind::ObsScene => tr!("Switch OBS to {scene}", scene = at(0)),
        Kind::ObsFade => tr!("Fade OBS to {scene}", scene = at(0)),
        Kind::ObsTake => tr!("Take the preview on air in OBS"),
        Kind::ObsCut => tr!("Cut to the preview in OBS"),
        Kind::ObsSource => match toggle(&v, 2) {
            Toggle::On => tr!("Show {source} in OBS", source = at(1)),
            Toggle::Off => tr!("Hide {source} in OBS", source = at(1)),
            Toggle::Flip => tr!("Show or hide {source} in OBS", source = at(1)),
        },
        Kind::ObsMute => match toggle(&v, 1) {
            Toggle::On => tr!("Mute {source} in OBS", source = at(0)),
            Toggle::Off => tr!("Unmute {source} in OBS", source = at(0)),
            Toggle::Flip => tr!("Mute or unmute {source} in OBS", source = at(0)),
        },
        Kind::ObsVolume => tr!("Set {source} to {db} dB in OBS", source = at(0), db = at(1)),
        Kind::ObsMedia => tr!("Restart {source} in OBS", source = at(0)),
        Kind::ObsStudio => {
            if on(&v, 0) {
                tr!("Turn studio mode on in OBS")
            } else {
                tr!("Turn studio mode off in OBS")
            }
        }
        Kind::ObsRecording => tr!("Start or stop recording in OBS"),
        Kind::ObsStreaming => tr!("Start or stop streaming in OBS"),
        Kind::ObsReplay => tr!("Save the replay buffer of OBS"),
        Kind::ObsScreenshot => tr!("Take a screenshot in OBS"),
        Kind::ObsVirtualCam => tr!("Start or stop the virtual camera of OBS"),
        Kind::RadioStart if at(0).is_empty() => tr!("Start the radio stream"),
        Kind::RadioStart => tr!("Start the radio stream to {destination}", destination = at(0)),
        Kind::RadioStop if at(0).is_empty() => tr!("Stop the radio stream"),
        Kind::RadioStop => tr!("Stop the radio stream to {destination}", destination = at(0)),
        Kind::LanOutput => {
            let output = word(LAN, 0);
            if on(&v, 1) {
                tr!("Turn {output} on", output = output)
            } else {
                tr!("Turn {output} off", output = output)
            }
        }
        Kind::MixLevel => {
            tr!("Set {channel} of {mix} to {db} dB", channel = at(1), mix = at(0), db = at(2))
        }
        Kind::MixMute => {
            if on(&v, 2) {
                tr!("Mute {channel} in {mix}", channel = at(1), mix = at(0))
            } else {
                tr!("Unmute {channel} in {mix}", channel = at(1), mix = at(0))
            }
        }
        Kind::MixIn => {
            if on(&v, 2) {
                tr!("Put {channel} in {mix}", channel = at(1), mix = at(0))
            } else {
                tr!("Take {channel} out of {mix}", channel = at(1), mix = at(0))
            }
        }
        Kind::PlaySound => tr!("Play {sound}", sound = at(0)),
        Kind::StopSounds => tr!("Stop all sounds of this computer"),
        Kind::Wait => {
            let ms = number(&v, 0, 0.0);
            if ms >= 1000.0 && (ms % 100.0).abs() < f64::EPSILON {
                tr!("Wait {seconds} s", seconds = format!("{}", ms / 1000.0))
            } else {
                tr!("Wait {ms} ms", ms = format!("{ms}"))
            }
        }
        Kind::Confirm if at(0).is_empty() => tr!("Ask before going on"),
        Kind::Confirm => tr!("Ask: {question}", question = at(0)),
        Kind::Other => match task {
            Task::Action { action } => crate::pages::midi_bindings::action_summary(action),
            _ => tr!("Another action"),
        },
    }
}

/// How a parameter is drawn by the page.
#[derive(Clone, Debug, PartialEq)]
pub enum Shown {
    /// Pick one of the options; `choice` is its place, -1 when the value is none of them.
    Choice {
        options: Vec<String>,
        choice: i32,
    },
    Number {
        value: f64,
        min: f64,
        max: f64,
        step: f64,
        decimals: i32,
        unit: String,
    },
    /// Typed text, with the names that can be picked instead.
    Text {
        text: String,
        placeholder: String,
        suggestions: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParamView {
    pub label: String,
    pub shown: Shown,
}

/// What the page draws for the parameters of a step.
pub fn view(kind: Kind, values: &[String], context: &Context) -> Vec<ParamView> {
    params(kind)
        .iter()
        .enumerate()
        .map(|(at, param)| {
            let current = value(values, at);
            let shown = match param.input {
                Input::Channel | Input::Virtual => {
                    let numbers: Vec<u32> =
                        if param.input == Input::Virtual { (7..=9).collect() } else { (1..=9).collect() };
                    Shown::Choice {
                        options: numbers.iter().map(|n| channel_label(*n)).collect(),
                        choice: numbers
                            .iter()
                            .position(|n| n.to_string() == current)
                            .map_or(-1, |i| i as i32),
                    }
                }
                Input::Fixed(list) => Shown::Choice {
                    options: list.iter().map(|(_, label)| i18n::t(label)).collect(),
                    choice: list.iter().position(|(key, _)| *key == current).map_or(-1, |i| i as i32),
                },
                Input::Mix => Shown::Choice {
                    options: context.mixes.clone(),
                    choice: context.mixes.iter().position(|m| m == current).map_or(-1, |i| i as i32),
                },
                Input::Tile => Shown::Choice {
                    options: context.tiles.clone(),
                    choice: context.tiles.iter().position(|m| m == current).map_or(-1, |i| i as i32),
                },
                Input::Number { min, max, step, decimals, unit } => Shown::Number {
                    value: number(values, at, min).clamp(min, max),
                    min,
                    max,
                    step,
                    decimals,
                    unit: unit.to_string(),
                },
                Input::Scene => Shown::Text {
                    text: current.to_string(),
                    placeholder: i18n::t(tr_noop!("The name of the scene, as OBS shows it")),
                    suggestions: context.scenes.clone(),
                },
                Input::Text { placeholder } => Shown::Text {
                    text: values.get(at).cloned().unwrap_or_default(),
                    placeholder: i18n::t(placeholder),
                    suggestions: Vec::new(),
                },
            };
            ParamView { label: i18n::t(param.label), shown }
        })
        .collect()
}

/// The value a choice of parameter `at` stands for.
pub fn choice_value(kind: Kind, at: usize, choice: usize, context: &Context) -> Option<String> {
    let param = *params(kind).get(at)?;
    match param.input {
        Input::Channel => (1..=9u32).nth(choice).map(|n| n.to_string()),
        Input::Virtual => (7..=9u32).nth(choice).map(|n| n.to_string()),
        Input::Fixed(list) => list.get(choice).map(|(key, _)| (*key).to_string()),
        Input::Mix => context.mixes.get(choice).cloned(),
        Input::Tile => context.tiles.get(choice).cloned(),
        Input::Scene => context.scenes.get(choice).cloned(),
        _ => None,
    }
}

/// The number written the way the editor keeps it.
pub fn number_text(number: f64, decimals: i32) -> String {
    if decimals <= 0 {
        format!("{}", number.round())
    } else {
        format!("{number:.prec$}", prec = decimals as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: [Kind; 34] = [
        Kind::Mute,
        Kind::Unmute,
        Kind::FaderLevel,
        Kind::PressPad,
        Kind::SelectBank,
        Kind::RecordStart,
        Kind::RecordPause,
        Kind::RecordResume,
        Kind::RecordStop,
        Kind::Marker,
        Kind::ObsScene,
        Kind::ObsFade,
        Kind::ObsTake,
        Kind::ObsCut,
        Kind::ObsSource,
        Kind::ObsMute,
        Kind::ObsVolume,
        Kind::ObsMedia,
        Kind::ObsStudio,
        Kind::ObsRecording,
        Kind::ObsStreaming,
        Kind::ObsReplay,
        Kind::ObsScreenshot,
        Kind::ObsVirtualCam,
        Kind::RadioStart,
        Kind::RadioStop,
        Kind::LanOutput,
        Kind::MixLevel,
        Kind::MixMute,
        Kind::MixIn,
        Kind::PlaySound,
        Kind::StopSounds,
        Kind::Wait,
        Kind::Confirm,
    ];

    fn context() -> Context {
        Context {
            scenes: vec!["Interview".into(), "Be right back".into()],
            mixes: vec!["Radio mix".into()],
            tiles: vec!["Jingle".into()],
        }
    }

    #[test]
    fn every_kind_is_in_a_family_and_has_a_label() {
        for kind in EVERY {
            assert!(kind.group().is_some(), "{kind:?}");
            assert!(kind.position().is_some(), "{kind:?}");
            assert!(!kind.label().is_empty());
        }
        let listed: usize = (0..GROUPS.len()).map(|g| kinds_of(g).len()).sum();
        assert_eq!(listed, EVERY.len());
        assert_eq!(Kind::Other.group(), None);
    }

    #[test]
    fn a_new_step_of_every_kind_comes_back_as_the_same_kind() {
        let context = context();
        for kind in EVERY {
            let values = defaults(kind, &context);
            assert_eq!(values.len(), params(kind).len(), "{kind:?}");
            let task = to_task(kind, &values);
            let (back, again) = of_task(&task);
            assert_eq!(back, kind, "{kind:?}");
            assert_eq!(to_task(back, &again), task, "{kind:?}");
        }
    }

    #[test]
    fn the_examples_of_the_owner_are_made_of_these_kinds() {
        let task = to_task(Kind::ObsScene, &["Interview".into()]);
        assert_eq!(task, Task::Action { action: Action::ObsScene { scene: "Interview".into() } });
        let task = to_task(Kind::Unmute, &["2".into()]);
        assert_eq!(
            task,
            Task::Action {
                action: Action::Api { command: Command::ChannelMute { channel: 2u32.into(), muted: false } }
            }
        );
        let task = to_task(Kind::MixLevel, &["Radio mix".into(), "Music".into(), "-20".into()]);
        assert_eq!(
            task,
            Task::Action {
                action: Action::Api {
                    command: Command::MixStrip {
                        mix: Pick::Name("Radio mix".into()),
                        channel: ChannelRef::Name("Music".into()),
                        level_db: Some(-20.0),
                        muted: None,
                        in_mix: None,
                    }
                }
            }
        );
        assert_eq!(of_task(&task).1, vec!["Radio mix", "Music", "-20"]);
    }

    #[test]
    fn numbers_are_kept_inside_their_scale() {
        assert_eq!(to_task(Kind::Wait, &["99999999".into()]), Task::Wait { ms: MAX_WAIT_MS });
        assert_eq!(to_task(Kind::Wait, &["-5".into()]), Task::Wait { ms: 0 });
        assert_eq!(to_task(Kind::Wait, &["abc".into()]), Task::Wait { ms: 1000 });
        assert_eq!(
            to_task(Kind::PressPad, &["12".into(), "0".into()]),
            api(Command::PadPress { bank: 8, pad: 1 })
        );
        assert_eq!(
            to_task(Kind::ObsVolume, &["Music".into(), "40".into()]),
            Task::ObsVolume { input: "Music".into(), db: 26.0 }
        );
    }

    #[test]
    fn a_step_that_lacks_a_name_says_what_is_missing() {
        assert!(problem(&to_task(Kind::ObsScene, &["".into()])).is_some());
        assert!(problem(&to_task(Kind::ObsScene, &["Intro".into()])).is_none());
        assert!(problem(&to_task(Kind::ObsSource, &["Intro".into(), "".into(), "on".into()])).is_some());
        assert!(problem(&to_task(Kind::MixMute, &["".into(), "1".into(), "on".into()])).is_some());
        assert!(problem(&to_task(Kind::PlaySound, &["".into()])).is_some());
        assert!(problem(&to_task(Kind::Wait, &["10".into()])).is_none());
    }

    #[test]
    fn what_the_editor_cannot_show_is_kept_as_it_is() {
        let task = Task::Action { action: Action::Shell { program: "notify-send".into(), args: vec![] } };
        assert_eq!(of_task(&task).0, Kind::Other);
        let named = Task::Action {
            action: Action::Api {
                command: Command::ChannelMute { channel: ChannelRef::Name("Combo 1".into()), muted: true },
            },
        };
        assert_eq!(of_task(&named).0, Kind::Other);
        assert!(!describe(&named).is_empty());
        assert!(problem(&task).is_none());
    }

    #[test]
    fn the_pickers_give_back_the_value_they_show() {
        let context = context();
        let shown = view(Kind::ObsSource, &["Intro".into(), "Name".into(), "off".into()], &context);
        assert_eq!(shown.len(), 3);
        match &shown[2].shown {
            Shown::Choice { options, choice } => {
                assert_eq!(options.len(), 3);
                assert_eq!(*choice, 1);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(choice_value(Kind::ObsSource, 2, 0, &context).as_deref(), Some("on"));
        assert_eq!(choice_value(Kind::Unmute, 0, 1, &context).as_deref(), Some("2"));
        assert_eq!(choice_value(Kind::FaderLevel, 0, 0, &context).as_deref(), Some("7"));
        assert_eq!(choice_value(Kind::MixMute, 0, 0, &context).as_deref(), Some("Radio mix"));
        assert_eq!(choice_value(Kind::ObsScene, 0, 1, &context).as_deref(), Some("Be right back"));
        assert_eq!(choice_value(Kind::Wait, 0, 0, &context), None);
    }

    #[test]
    fn a_description_names_what_it_acts_on() {
        assert!(describe(&to_task(Kind::ObsScene, &["Interview".into()])).contains("Interview"));
        assert!(describe(&to_task(Kind::ObsVolume, &["Music".into(), "-20".into()])).contains("-20"));
        assert!(describe(&to_task(Kind::Wait, &["1500".into()])).contains("1.5"));
    }

    #[test]
    fn a_composition_made_of_every_kind_is_written_and_read() {
        let context = context();
        let steps: Vec<Task> = EVERY.iter().map(|k| to_task(*k, &defaults(*k, &context))).collect();
        let text = serde_json::to_string(&steps).expect("written");
        let back: Vec<Task> = serde_json::from_str(&text).expect("read");
        assert_eq!(back, steps);
    }
}
