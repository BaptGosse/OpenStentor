//! A read-only view of the status of the daemon. What is missing takes its default and names that
//! are not known read as `Unknown`, so that older and newer daemons stay usable.

use std::collections::BTreeMap;

use serde::de::{Deserialize, Deserializer};
use serde_json::Value;

use crate::types::*;

/// The whole status.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub daemon_version: String,
    /// Each mixer by its serial number, or why it could not be read.
    pub mixers: BTreeMap<String, Result<Mixer, String>>,
    pub files: Files,
}

impl Status {
    pub fn from_value(status: &Value) -> Status {
        let daemon_version = status.pointer("/config/daemon_version").and_then(Value::as_str);
        let mixers = status.get("mixers").and_then(Value::as_object);
        Status {
            daemon_version: daemon_version.unwrap_or_default().to_string(),
            mixers: mixers
                .into_iter()
                .flatten()
                .map(|(serial, mixer)| (serial.clone(), Mixer::deserialize(mixer).map_err(|e| e.to_string())))
                .collect(),
            files: status.get("files").and_then(|f| Files::deserialize(f).ok()).unwrap_or_default(),
        }
    }

    /// The mixer with this serial number, when it could be read.
    pub fn mixer(&self, serial: &str) -> Option<&Mixer> {
        self.mixers.get(serial).and_then(|m| m.as_ref().ok())
    }
}

/// What the daemon keeps on the disk.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Files {
    pub profiles: Vec<String>,
    pub mic_profiles: Vec<String>,
    pub presets: Vec<String>,
    /// Sample files by their path below the samples folder.
    pub samples: BTreeMap<String, SampleFile>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct SampleFile {
    pub name: String,
    pub gain_pct: u8,
}

/// One GoXLR.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Mixer {
    pub hardware: Hardware,
    #[serde(deserialize_with = "known")]
    pub fader_status: BTreeMap<FaderName, Fader>,
    pub mic_status: Mic,
    pub levels: Levels,
    /// Whether each input goes to each output. See [`Mixer::routed`].
    #[serde(deserialize_with = "routes")]
    pub router: BTreeMap<InputDevice, BTreeMap<OutputDevice, bool>>,
    pub cough_button: CoughButton,
    /// Absent on a Mini.
    pub effects: Option<Effects>,
    /// Absent on a Mini.
    pub sampler: Option<Sampler>,
    pub settings: Settings,
    #[serde(deserialize_with = "known")]
    pub button_down: BTreeMap<Button, bool>,
    pub profile_name: String,
    pub mic_profile_name: String,
}

impl Mixer {
    pub fn device_type(&self) -> DeviceType {
        self.hardware.device_type
    }

    pub fn serial(&self) -> &str {
        &self.hardware.serial_number
    }

    /// The firmware version, as `1.5.0.0`.
    pub fn firmware(&self) -> String {
        let parts = self.hardware.versions.firmware.iter().flatten().map(u32::to_string);
        parts.collect::<Vec<_>>().join(".")
    }

    /// The volume of a channel, from 0 to 255.
    pub fn volume(&self, channel: ChannelName) -> u8 {
        self.levels.volumes.get(&channel).copied().unwrap_or_default()
    }

    pub fn routed(&self, input: InputDevice, output: OutputDevice) -> bool {
        self.router.get(&input).and_then(|o| o.get(&output)).copied().unwrap_or(false)
    }

    /// The buttons being pressed.
    pub fn buttons_held(&self) -> impl Iterator<Item = Button> + '_ {
        self.button_down.iter().filter(|(_, down)| **down).map(|(button, _)| *button)
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Hardware {
    pub serial_number: String,
    pub device_type: DeviceType,
    pub versions: Versions,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Versions {
    pub firmware: Vec<Option<u32>>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Fader {
    pub channel: ChannelName,
    /// What the mute button of the fader mutes.
    pub mute_type: MuteFunction,
    pub mute_state: MuteState,
    /// The small screen above the fader, absent on a Mini.
    pub scribble: Option<Scribble>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Scribble {
    pub file_name: Option<String>,
    pub bottom_text: Option<String>,
    pub left_text: Option<String>,
    pub inverted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Levels {
    pub submix_supported: bool,
    /// What the headphones play.
    pub output_monitor: OutputDevice,
    #[serde(deserialize_with = "known")]
    pub volumes: BTreeMap<ChannelName, u8>,
    /// Present while submixes are on.
    pub submix: Option<Submixes>,
    /// Level of the bleep, in dB.
    pub bleep: i8,
    pub deess: u8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Submixes {
    #[serde(deserialize_with = "known")]
    pub inputs: BTreeMap<ChannelName, Submix>,
    /// Which mix each output plays.
    #[serde(deserialize_with = "known")]
    pub outputs: BTreeMap<OutputDevice, Mix>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Submix {
    pub volume: u8,
    /// The volume of mix B follows the one of the channel, keeping `ratio`.
    pub linked: bool,
    pub ratio: f64,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct CoughButton {
    /// Pressed once to mute and once to unmute, rather than held.
    pub is_toggle: bool,
    pub mute_type: MuteFunction,
    pub state: MuteState,
}

/// The microphone and its processing.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Mic {
    pub mic_type: MicrophoneType,
    #[serde(deserialize_with = "known")]
    pub mic_gains: BTreeMap<MicrophoneType, u16>,
    pub noise_gate: NoiseGate,
    pub compressor: Compressor,
    /// The ten bands of the GoXLR.
    pub equaliser: Equaliser,
    /// The six bands of the Mini.
    pub equaliser_mini: EqualiserMini,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct NoiseGate {
    pub enabled: bool,
    pub threshold: i8,
    pub attenuation: u8,
    pub attack: GateTimes,
    pub release: GateTimes,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Compressor {
    pub threshold: i8,
    pub ratio: CompressorRatio,
    pub attack: CompressorAttackTime,
    pub release: CompressorReleaseTime,
    pub makeup_gain: i8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Equaliser {
    #[serde(deserialize_with = "known")]
    pub gain: BTreeMap<EqFrequencies, i8>,
    #[serde(deserialize_with = "known")]
    pub frequency: BTreeMap<EqFrequencies, f32>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct EqualiserMini {
    #[serde(deserialize_with = "known")]
    pub gain: BTreeMap<MiniEqFrequencies, i8>,
    #[serde(deserialize_with = "known")]
    pub frequency: BTreeMap<MiniEqFrequencies, f32>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Effects {
    pub is_enabled: bool,
    pub active_preset: EffectBankPresets,
    #[serde(deserialize_with = "known")]
    pub preset_names: BTreeMap<EffectBankPresets, String>,
    pub current: ActiveEffects,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct ActiveEffects {
    pub reverb: Reverb,
    pub echo: Echo,
    pub pitch: Pitch,
    pub gender: Gender,
    pub megaphone: Megaphone,
    pub robot: Robot,
    pub hard_tune: HardTune,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Reverb {
    pub style: ReverbStyle,
    pub amount: u8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Echo {
    pub style: EchoStyle,
    pub amount: u8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Pitch {
    pub style: PitchStyle,
    pub amount: i8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Gender {
    pub style: GenderStyle,
    pub amount: i8,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Megaphone {
    pub is_enabled: bool,
    pub style: MegaphoneStyle,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Robot {
    pub is_enabled: bool,
    pub style: RobotStyle,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct HardTune {
    pub is_enabled: bool,
    pub style: HardTuneStyle,
    pub source: HardTuneSource,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Sampler {
    pub active_bank: SampleBank,
    #[serde(deserialize_with = "banks")]
    pub banks: BTreeMap<SampleBank, BTreeMap<SampleButtons, SamplerButton>>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct SamplerButton {
    pub function: SamplePlaybackMode,
    pub order: SamplePlayOrder,
    pub samples: Vec<Sample>,
    pub is_playing: bool,
    pub is_recording: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Sample {
    pub name: String,
    pub start_pct: f32,
    pub stop_pct: f32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lock_faders: bool,
    /// In milliseconds.
    pub mute_hold_duration: u16,
    /// Muting the voice chat also mutes the microphone sent to it.
    pub vc_mute_also_mute_cm: bool,
    pub enable_monitor_with_fx: bool,
}

type Nested<A, B, V> = BTreeMap<A, BTreeMap<B, V>>;

/// Reads a map and leaves out the entry of an `Unknown` name.
fn known<'de, D, K, V>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
where
    D: Deserializer<'de>,
    K: Ord + Default + Deserialize<'de>,
    V: Deserialize<'de>,
{
    let mut map = BTreeMap::<K, V>::deserialize(deserializer)?;
    map.remove(&K::default());
    Ok(map)
}

fn nested<'de, D, A, B, V>(deserializer: D) -> Result<Nested<A, B, V>, D::Error>
where
    D: Deserializer<'de>,
    A: Ord + Default + Deserialize<'de>,
    B: Ord + Default + Deserialize<'de>,
    V: Deserialize<'de>,
{
    let mut map: Nested<A, B, V> = known(deserializer)?;
    for inner in map.values_mut() {
        inner.remove(&B::default());
    }
    Ok(map)
}

fn routes<'de, D: Deserializer<'de>>(d: D) -> Result<Nested<InputDevice, OutputDevice, bool>, D::Error> {
    nested(d)
}

fn banks<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Nested<SampleBank, SampleButtons, SamplerButton>, D::Error> {
    nested(d)
}
