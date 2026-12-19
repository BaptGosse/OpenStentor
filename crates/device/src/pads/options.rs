//! Typed options of every pad type.
//!
//! A property whose meaning is established gets a typed field and a typed write. The others are
//! listed as [`Unknown`] (raw value, never written by this crate): enumerations whose labels were
//! not decoded, internal state, and any property of the node this crate does not know at all.
//!
//! Meanings follow `docs/protocol/values.md` (section 6): confirmed, decoded or likely values get
//! a name; `padType` 7 (Icecast) and the few properties marked unknown stay raw.

use openstentor_protocol::{Change, Node, Value};

use super::{
    BackChannel, Envelope, Pad, PadType, PlayMode, double, effects_parameters, envelope_writes, find_pad,
    gain_write, loop_write, new_effects_properties, new_pad_properties, play_mode_write, replay_write, set,
};

pub use super::{CALL_ME as CALL_TYPE, ICECAST as ICECAST_TYPE};

/// `padEffectTriggerMode`, `padMixerTriggerMode`, `padTriggerMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerMode {
    Momentary,
    Latching,
    Other(i32),
}

impl TriggerMode {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => TriggerMode::Momentary,
            1 => TriggerMode::Latching,
            other => TriggerMode::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            TriggerMode::Momentary => 0,
            TriggerMode::Latching => 1,
            TriggerMode::Other(raw) => raw,
        }
    }
}

/// `padMixerMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixerAction {
    Censor,
    TrashTalk,
    Fade,
    BackChannel,
    Ducking,
    Other(i32),
}

impl MixerAction {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => MixerAction::Censor,
            1 => MixerAction::TrashTalk,
            2 => MixerAction::Fade,
            3 => MixerAction::BackChannel,
            4 => MixerAction::Ducking,
            other => MixerAction::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            MixerAction::Censor => 0,
            MixerAction::TrashTalk => 1,
            MixerAction::Fade => 2,
            MixerAction::BackChannel => 3,
            MixerAction::Ducking => 4,
            MixerAction::Other(raw) => raw,
        }
    }
}

/// `padTriggerSend`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerSend {
    OnPress,
    OnRelease,
    OnBoth,
    Other(i32),
}

impl TriggerSend {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => TriggerSend::OnPress,
            1 => TriggerSend::OnRelease,
            2 => TriggerSend::OnBoth,
            other => TriggerSend::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            TriggerSend::OnPress => 0,
            TriggerSend::OnRelease => 1,
            TriggerSend::OnBoth => 2,
            TriggerSend::Other(raw) => raw,
        }
    }
}

/// `padTriggerType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerType {
    ControlChange,
    Note,
    Other(i32),
}

impl TriggerType {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => TriggerType::ControlChange,
            1 => TriggerType::Note,
            other => TriggerType::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            TriggerType::ControlChange => 0,
            TriggerType::Note => 1,
            TriggerType::Other(raw) => raw,
        }
    }
}

/// `padRCVSyncPadType`: what a video pad does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncAction {
    /// Video input 1 to 6.
    Input(u8),
    /// Media A to G, as 1 to 7.
    Media(u8),
    /// Scene A to G, as 1 to 7.
    Scene(u8),
    /// Overlay A to G, as 1 to 7.
    Overlay(u8),
    FadeToBlack,
    AutoTransition,
    Cut,
    Other(i32),
}

impl SyncAction {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0..=5 => SyncAction::Input(raw as u8 + 1),
            6..=12 => SyncAction::Media(raw as u8 - 5),
            13..=19 => SyncAction::Scene(raw as u8 - 12),
            20..=26 => SyncAction::Overlay(raw as u8 - 19),
            27 => SyncAction::FadeToBlack,
            28 => SyncAction::AutoTransition,
            29 => SyncAction::Cut,
            other => SyncAction::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            SyncAction::Input(n) => i32::from(n.clamp(1, 6)) - 1,
            SyncAction::Media(n) => i32::from(n.clamp(1, 7)) + 5,
            SyncAction::Scene(n) => i32::from(n.clamp(1, 7)) + 12,
            SyncAction::Overlay(n) => i32::from(n.clamp(1, 7)) + 19,
            SyncAction::FadeToBlack => 27,
            SyncAction::AutoTransition => 28,
            SyncAction::Cut => 29,
            SyncAction::Other(raw) => raw,
        }
    }
}

/// `padSIPCallSlot` (likely): which call slot a quick dial pad uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallSlot {
    Slot1,
    Slot2,
    Slot3,
    DropCall,
    FirstFree,
    Other(i32),
}

impl CallSlot {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => CallSlot::Slot1,
            1 => CallSlot::Slot2,
            2 => CallSlot::Slot3,
            3 => CallSlot::DropCall,
            4 => CallSlot::FirstFree,
            other => CallSlot::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            CallSlot::Slot1 => 0,
            CallSlot::Slot2 => 1,
            CallSlot::Slot3 => 2,
            CallSlot::DropCall => 3,
            CallSlot::FirstFree => 4,
            CallSlot::Other(raw) => raw,
        }
    }
}

/// A property whose meaning is not established.
#[derive(Clone, Debug, PartialEq)]
pub struct Unknown {
    pub name: String,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SoundOptions {
    /// The labels of play modes 1 and 2 are unverified.
    pub play_mode: PlayMode,
    pub looped: bool,
    pub replay: bool,
    pub gain_db: f64,
    pub envelope: Envelope,
    pub file_path: String,
    pub unknown: Vec<Unknown>,
}

/// The reverb sizes the console offers: `reverbModel` is 0, 0.2, 0.4, 0.6 or 0.8. What each size is
/// called is not known.
pub const REVERB_SIZES: usize = 5;

/// The robot voices the console offers: `robotMix` is 0, 1/3 or 2/3. What each voice is called is
/// not known.
pub const ROBOT_VOICES: usize = 3;

/// The position of a `reverbModel` value among the sizes, counted from 0.
pub fn reverb_size(model: f64) -> usize {
    ((model * 5.0).round().max(0.0) as usize).min(REVERB_SIZES - 1)
}

/// The `reverbModel` value of size `size`, the nearest single precision number the console reports.
pub fn reverb_model(size: usize) -> f64 {
    f64::from(size.min(REVERB_SIZES - 1) as f32 / 5.0)
}

/// The position of a `robotMix` value among the voices, counted from 0.
pub fn robot_voice(mix: f64) -> usize {
    ((mix * 3.0).round().max(0.0) as usize).min(ROBOT_VOICES - 1)
}

/// The `robotMix` value of voice `voice`.
pub fn robot_mix(voice: usize) -> f64 {
    f64::from(voice.min(ROBOT_VOICES - 1) as f32 / 3.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reverb {
    pub on: bool,
    pub mix: f64,
    pub low_cut: f64,
    pub high_cut: f64,
    /// Position of `reverbModel` among [`REVERB_SIZES`].
    pub size: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echo {
    pub on: bool,
    pub low_cut: f64,
    pub high_cut: f64,
    pub delay: f64,
    pub mix: f64,
    pub decay: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitchShift {
    pub on: bool,
    pub semitones: f64,
}

/// `distortion*`: the megaphone effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Megaphone {
    pub on: bool,
    pub intensity: f64,
}

/// An effect pad: what its `EFFECTS_PARAMETERS` node says. Knobs are fractions (0 to 1) except the
/// pitch, in semitones.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectsOptions {
    pub reverb: Reverb,
    pub echo: Echo,
    pub pitch_shift: PitchShift,
    pub megaphone: Megaphone,
    pub robot_on: bool,
    /// Position of `robotMix` among [`ROBOT_VOICES`].
    pub robot_voice: usize,
    /// `robotLevel`, 0 to 1. Its meaning is a guess: it is shown and the pad editor never changes it.
    pub robot_level: f64,
    pub voice_disguise_on: bool,
    /// Source id the effect applies to: 0 to 3 inputs, 19 and 20 wireless.
    pub input: i32,
    pub trigger_mode: TriggerMode,
    /// What no field covers.
    pub unknown: Vec<Unknown>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MixerOptions {
    pub fade_in_seconds: f64,
    pub fade_out_seconds: f64,
    pub fade_exclude_host: bool,
    pub back_channel: BackChannel,
    pub censor_custom: bool,
    pub censor_file_path: String,
    pub action: MixerAction,
    pub trigger_mode: TriggerMode,
    /// Gain of the censor beep in dB, -24 to 0.
    pub gain_db: f64,
    pub unknown: Vec<Unknown>,
}

/// The MIDI message of a trigger pad.
#[derive(Clone, Debug, PartialEq)]
pub struct TriggerOptions {
    /// False: the console's default control for the slot.
    pub custom: bool,
    pub control: i32,
    pub channel: i32,
    pub on: i32,
    pub off: i32,
    pub mode: TriggerMode,
    pub send: TriggerSend,
    pub kind: TriggerType,
    pub unknown: Vec<Unknown>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CallOptions {
    pub phone_book_entry: i32,
    pub call_slot: CallSlot,
    /// Flash state and lock.
    pub unknown: Vec<Unknown>,
}

/// A video sync pad.
#[derive(Clone, Debug, PartialEq)]
pub struct SyncOptions {
    pub action: SyncAction,
    pub unknown: Vec<Unknown>,
}

/// An Icecast stream pad: its properties are not known.
#[derive(Clone, Debug, PartialEq)]
pub struct IcecastOptions {
    pub unknown: Vec<Unknown>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PadOptions {
    Empty,
    Sound(SoundOptions),
    Effects(EffectsOptions),
    Mixer(MixerOptions),
    Trigger(TriggerOptions),
    Call(CallOptions),
    Sync(SyncOptions),
    Icecast(IcecastOptions),
    /// A type this crate has no options for; every property is listed raw.
    Other {
        kind: i32,
        unknown: Vec<Unknown>,
    },
}

impl PadOptions {
    /// The properties of this pad whose meaning is not established.
    pub fn unknown(&self) -> &[Unknown] {
        match self {
            PadOptions::Empty => &[],
            PadOptions::Sound(o) => &o.unknown,
            PadOptions::Effects(o) => &o.unknown,
            PadOptions::Mixer(o) => &o.unknown,
            PadOptions::Trigger(o) => &o.unknown,
            PadOptions::Call(o) => &o.unknown,
            PadOptions::Sync(o) => &o.unknown,
            PadOptions::Icecast(o) => &o.unknown,
            PadOptions::Other { unknown, .. } => unknown,
        }
    }
}

fn raw(node: &Node, names: &[&str]) -> Vec<Unknown> {
    names
        .iter()
        .filter_map(|n| node.prop(n).map(|v| Unknown { name: (*n).to_string(), value: v.clone() }))
        .collect()
}

/// Properties of the node that no field of this crate covers.
fn unrecognised(node: &Node, index: i32) -> Vec<Unknown> {
    let known: Vec<&str> = new_pad_properties(index).into_iter().map(|(k, _)| k).collect();
    node.props
        .iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| Unknown { name: k.clone(), value: v.clone() })
        .collect()
}

fn flag(node: &Node, key: &str, default: bool) -> bool {
    node.prop(key).and_then(Value::as_bool).unwrap_or(default)
}

/// The typed options of pad `index`, or `None` when the slot has no `PAD` node.
pub fn options(tree: &Node, index: i32) -> Option<PadOptions> {
    let pad = find_pad(tree, index)?;
    let (_, list) = tree.find("SOUNDPADS")?;
    let (_, node) = list
        .children_named("PAD")
        .find(|(_, n)| n.prop("padIdx").and_then(Value::as_i64) == Some(i64::from(index)))?;
    let mut extra = unrecognised(node, index);
    let mut with = |mut unknown: Vec<Unknown>| {
        unknown.append(&mut extra);
        unknown
    };
    Some(match pad.kind {
        PadType::Empty => PadOptions::Empty,
        PadType::Sound => PadOptions::Sound(SoundOptions {
            play_mode: pad.play_mode,
            looped: pad.looped,
            replay: pad.replay,
            gain_db: pad.gain,
            envelope: pad.envelope,
            file_path: pad.file_path.clone(),
            unknown: with(Vec::new()),
        }),
        PadType::Effect => {
            let fx = effects_parameters(tree, index)
                .map(|(_, n)| n.clone())
                .unwrap_or_else(|| Node::new("EFFECTS_PARAMETERS"));
            let d = |k: &str, default: f64| double(&fx, k, default);
            let default = |k: &str| match new_effects_properties(index).into_iter().find(|(n, _)| *n == k) {
                Some((_, Value::Double(v))) => v,
                _ => 0.0,
            };
            let knob = |k: &str| d(k, default(k));
            let unknown = Vec::new();
            PadOptions::Effects(EffectsOptions {
                reverb: Reverb {
                    on: flag(&fx, "reverbOn", false),
                    mix: knob("reverbMix"),
                    low_cut: knob("reverbLowCut"),
                    high_cut: knob("reverbHighCut"),
                    size: reverb_size(knob("reverbModel")),
                },
                echo: Echo {
                    on: flag(&fx, "echoOn", false),
                    low_cut: knob("echoLowCut"),
                    high_cut: knob("echoHighCut"),
                    delay: knob("echoDelay"),
                    mix: knob("echoMix"),
                    decay: knob("echoDecay"),
                },
                pitch_shift: PitchShift {
                    on: flag(&fx, "pitchShiftOn", false),
                    semitones: knob("pitchShiftSemitones"),
                },
                megaphone: Megaphone {
                    on: flag(&fx, "distortionOn", false),
                    intensity: knob("distortionIntensity"),
                },
                robot_on: flag(&fx, "robotOn", false),
                robot_voice: robot_voice(knob("robotMix")),
                robot_level: knob("robotLevel"),
                voice_disguise_on: flag(&fx, "voiceDisguiseOn", false),
                input: pad.effect_input,
                trigger_mode: TriggerMode::from_raw(pad.effect_trigger_mode),
                unknown: with(unknown),
            })
        }
        PadType::Mixer => PadOptions::Mixer(MixerOptions {
            fade_in_seconds: pad.mixer.fade_in_seconds,
            fade_out_seconds: pad.mixer.fade_out_seconds,
            fade_exclude_host: pad.mixer.fade_exclude_host,
            back_channel: pad.mixer.back_channel,
            censor_custom: pad.mixer.censor_custom,
            censor_file_path: pad.mixer.censor_file_path.clone(),
            action: MixerAction::from_raw(pad.mixer.mode),
            trigger_mode: TriggerMode::from_raw(pad.mixer.trigger_mode),
            gain_db: pad.gain,
            unknown: with(Vec::new()),
        }),
        PadType::Trigger => PadOptions::Trigger(TriggerOptions {
            custom: pad.trigger.custom,
            control: pad.trigger.control,
            channel: pad.trigger.channel,
            on: pad.trigger.on,
            off: pad.trigger.off,
            mode: TriggerMode::from_raw(pad.trigger.mode),
            send: TriggerSend::from_raw(pad.trigger.send),
            kind: TriggerType::from_raw(pad.trigger.kind),
            unknown: with(Vec::new()),
        }),
        PadType::Video => PadOptions::Sync(SyncOptions {
            action: SyncAction::from_raw(pad.rcv_sync_pad_type),
            unknown: with(Vec::new()),
        }),
        PadType::Other(ICECAST_TYPE) => PadOptions::Icecast(IcecastOptions { unknown: with(Vec::new()) }),
        PadType::Other(CALL_TYPE) => PadOptions::Call(CallOptions {
            phone_book_entry: pad.sip.phone_book_entry,
            call_slot: CallSlot::from_raw(pad.sip.call_slot),
            unknown: with(raw(node, &["padSIPFlashState", "padSIPQdLock"])),
        }),
        PadType::Other(kind) => PadOptions::Other { kind, unknown: with(raw(node, &[])) },
    })
}

/// A write refused because the pad is not of the type the options belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongType {
    pub expected: PadType,
    pub found: PadType,
}

impl std::fmt::Display for WrongType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "these options belong to {:?} pads, this pad is {:?}", self.expected, self.found)
    }
}

impl std::error::Error for WrongType {}

fn expect(pad: &Pad, kind: PadType) -> Result<(), WrongType> {
    if pad.kind == kind { Ok(()) } else { Err(WrongType { expected: kind, found: pad.kind }) }
}

/// Fields of a sound pad to change; `None` leaves the field alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundEdit {
    pub play_mode: Option<PlayMode>,
    pub looped: Option<bool>,
    pub replay: Option<bool>,
    pub gain_db: Option<f64>,
    pub envelope: Option<Envelope>,
}

pub fn sound_writes(pad: &Pad, edit: &SoundEdit) -> Result<Vec<Change>, WrongType> {
    expect(pad, PadType::Sound)?;
    let mut out = Vec::new();
    if let Some(mode) = edit.play_mode.filter(|m| *m != pad.play_mode) {
        out.push(play_mode_write(pad, mode));
    }
    if let Some(on) = edit.looped.filter(|v| *v != pad.looped) {
        out.push(loop_write(pad, on));
    }
    if let Some(on) = edit.replay.filter(|v| *v != pad.replay) {
        out.push(replay_write(pad, on));
    }
    if let Some(gain) = edit.gain_db.filter(|g| *g != pad.gain) {
        out.extend(gain_write(pad, gain));
    }
    if let Some(envelope) = edit.envelope {
        out.extend(envelope_writes(pad, envelope));
    }
    Ok(out)
}

/// Fields of an effect pad's parameters to change. Knobs are clamped to 0..=1, the pitch to
/// -12..=12 semitones; a non-finite value is ignored.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectsEdit {
    pub reverb_on: Option<bool>,
    pub reverb_mix: Option<f64>,
    pub reverb_low_cut: Option<f64>,
    pub reverb_high_cut: Option<f64>,
    pub echo_on: Option<bool>,
    pub echo_low_cut: Option<f64>,
    pub echo_high_cut: Option<f64>,
    pub echo_delay: Option<f64>,
    pub echo_mix: Option<f64>,
    pub echo_decay: Option<f64>,
    pub pitch_shift_on: Option<bool>,
    pub pitch_shift_semitones: Option<f64>,
    pub megaphone_on: Option<bool>,
    pub megaphone_intensity: Option<f64>,
    pub robot_on: Option<bool>,
    /// Position among [`REVERB_SIZES`]; written as `reverbModel`.
    pub reverb_size: Option<usize>,
    /// Position among [`ROBOT_VOICES`]; written as `robotMix`.
    pub robot_voice: Option<usize>,
    pub voice_disguise_on: Option<bool>,
}

/// Source and trigger mode of an effect pad (properties of the `PAD` node).
pub fn effect_target_writes(
    pad: &Pad,
    input: Option<i32>,
    trigger_mode: Option<TriggerMode>,
) -> Result<Vec<Change>, WrongType> {
    expect(pad, PadType::Effect)?;
    let mut out = Vec::new();
    if let Some(v) = input.map(|v| v.max(0)).filter(|v| *v != pad.effect_input) {
        out.push(set(&pad.path, "padEffectInput", Value::Int(v)));
    }
    if let Some(v) = trigger_mode.map(TriggerMode::raw).filter(|v| *v != pad.effect_trigger_mode) {
        out.push(set(&pad.path, "padEffectTriggerMode", Value::Int(v)));
    }
    Ok(out)
}

pub fn effects_writes(tree: &Node, pad_index: i32, edit: &EffectsEdit) -> Result<Vec<Change>, WrongType> {
    let pad =
        find_pad(tree, pad_index).ok_or(WrongType { expected: PadType::Effect, found: PadType::Empty })?;
    expect(&pad, PadType::Effect)?;
    let Some((path, node)) = effects_parameters(tree, pad_index) else { return Ok(Vec::new()) };
    let knob = |v: Option<f64>| v.filter(|v| v.is_finite()).map(|v| Value::Double(v.clamp(0.0, 1.0)));
    let semitones =
        edit.pitch_shift_semitones.filter(|v| v.is_finite()).map(|v| Value::Double(v.clamp(-12.0, 12.0)));
    let on = |v: Option<bool>| v.map(Value::Bool);
    let size = edit
        .reverb_size
        .filter(|size| node.prop("reverbModel").and_then(Value::as_f64).map(reverb_size) != Some(*size))
        .map(|size| Value::Double(reverb_model(size)));
    let voice = edit
        .robot_voice
        .filter(|voice| node.prop("robotMix").and_then(Value::as_f64).map(robot_voice) != Some(*voice))
        .map(|voice| Value::Double(robot_mix(voice)));
    let wanted: [(&str, Option<Value>); 18] = [
        ("reverbOn", on(edit.reverb_on)),
        ("reverbMix", knob(edit.reverb_mix)),
        ("reverbLowCut", knob(edit.reverb_low_cut)),
        ("reverbHighCut", knob(edit.reverb_high_cut)),
        ("echoOn", on(edit.echo_on)),
        ("echoLowCut", knob(edit.echo_low_cut)),
        ("echoHighCut", knob(edit.echo_high_cut)),
        ("echoDelay", knob(edit.echo_delay)),
        ("echoMix", knob(edit.echo_mix)),
        ("echoDecay", knob(edit.echo_decay)),
        ("pitchShiftOn", on(edit.pitch_shift_on)),
        ("pitchShiftSemitones", semitones),
        ("distortionOn", on(edit.megaphone_on)),
        ("distortionIntensity", knob(edit.megaphone_intensity)),
        ("robotOn", on(edit.robot_on)),
        ("voiceDisguiseOn", on(edit.voice_disguise_on)),
        ("reverbModel", size),
        ("robotMix", voice),
    ];
    Ok(wanted
        .into_iter()
        .filter_map(|(name, value)| Some((name, value?)))
        .filter(|(name, value)| node.prop(name) != Some(value))
        .map(|(name, value)| set(&path, name, value))
        .collect())
}

/// Fields of a mixer pad to change.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixerEdit {
    pub fade_in_seconds: Option<f64>,
    pub fade_out_seconds: Option<f64>,
    pub fade_exclude_host: Option<bool>,
    pub censor_custom: Option<bool>,
    pub back_channel: Option<BackChannel>,
    pub action: Option<MixerAction>,
    pub trigger_mode: Option<TriggerMode>,
    /// Censor beep gain, clamped to -24..=0 dB.
    pub gain_db: Option<f64>,
}

pub fn mixer_writes(pad: &Pad, edit: &MixerEdit) -> Result<Vec<Change>, WrongType> {
    expect(pad, PadType::Mixer)?;
    let seconds = |v: Option<f64>| v.filter(|v| v.is_finite()).map(|v| Value::Double(v.clamp(0.0, 5.0)));
    let mut wanted: Vec<(&str, Value)> = Vec::new();
    wanted.extend(seconds(edit.fade_in_seconds).map(|v| ("padMixerFadeInSeconds", v)));
    wanted.extend(seconds(edit.fade_out_seconds).map(|v| ("padMixerFadeOutSeconds", v)));
    wanted.extend(edit.fade_exclude_host.map(|v| ("padMixerFadeExcludeHost", Value::Bool(v))));
    wanted.extend(edit.censor_custom.map(|v| ("padMixerCensorCustom", Value::Bool(v))));
    wanted.extend(edit.action.map(|a| ("padMixerMode", Value::Int(a.raw()))));
    wanted.extend(edit.trigger_mode.map(|m| ("padMixerTriggerMode", Value::Int(m.raw()))));
    wanted.extend(
        edit.gain_db.filter(|g| g.is_finite()).map(|g| ("padGain", Value::Double(g.clamp(-24.0, 0.0)))),
    );
    if let Some(b) = edit.back_channel {
        wanted.extend([
            ("padMixerBackChannelMic2", Value::Bool(b.mic2)),
            ("padMixerBackChannelMic3", Value::Bool(b.mic3)),
            ("padMixerBackChannelMic4", Value::Bool(b.mic4)),
            ("padMixerBackChannelUsb1Comms", Value::Bool(b.usb1_comms)),
            ("padMixerBackChannelUsb2Main", Value::Bool(b.usb2_main)),
            ("padMixerBackChannelBluetooth", Value::Bool(b.bluetooth)),
            ("padMixerBackChannelCallMe1", Value::Bool(b.call_me1)),
            ("padMixerBackChannelCallMe2", Value::Bool(b.call_me2)),
            ("padMixerBackChannelCallMe3", Value::Bool(b.call_me3)),
        ]);
    }
    let current = current_values(pad, &wanted.iter().map(|(k, _)| *k).collect::<Vec<_>>());
    Ok(wanted
        .into_iter()
        .filter(|(name, value)| current.iter().find(|(k, _)| k == name).map(|(_, v)| v) != Some(value))
        .map(|(name, value)| set(&pad.path, name, value))
        .collect())
}

/// Current values of mixer properties of `pad`, by property name.
fn current_values(pad: &Pad, names: &[&str]) -> Vec<(String, Value)> {
    let m = &pad.mixer;
    let b = m.back_channel;
    let all: [(&str, Value); 16] = [
        ("padMixerFadeInSeconds", Value::Double(m.fade_in_seconds)),
        ("padMixerFadeOutSeconds", Value::Double(m.fade_out_seconds)),
        ("padMixerFadeExcludeHost", Value::Bool(m.fade_exclude_host)),
        ("padMixerCensorCustom", Value::Bool(m.censor_custom)),
        ("padMixerBackChannelMic2", Value::Bool(b.mic2)),
        ("padMixerBackChannelMic3", Value::Bool(b.mic3)),
        ("padMixerBackChannelMic4", Value::Bool(b.mic4)),
        ("padMixerBackChannelUsb1Comms", Value::Bool(b.usb1_comms)),
        ("padMixerBackChannelUsb2Main", Value::Bool(b.usb2_main)),
        ("padMixerBackChannelBluetooth", Value::Bool(b.bluetooth)),
        ("padMixerBackChannelCallMe1", Value::Bool(b.call_me1)),
        ("padMixerBackChannelCallMe2", Value::Bool(b.call_me2)),
        ("padMixerBackChannelCallMe3", Value::Bool(b.call_me3)),
        ("padMixerMode", Value::Int(m.mode)),
        ("padMixerTriggerMode", Value::Int(m.trigger_mode)),
        ("padGain", Value::Double(pad.gain)),
    ];
    all.into_iter().filter(|(k, _)| names.contains(k)).map(|(k, v)| (k.to_string(), v)).collect()
}

/// Fields of a trigger pad's MIDI message to change: control and velocities 0..=127, channel
/// 1..=16.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerEdit {
    pub custom: Option<bool>,
    pub control: Option<i32>,
    pub channel: Option<i32>,
    pub on: Option<i32>,
    pub off: Option<i32>,
    pub mode: Option<TriggerMode>,
    pub send: Option<TriggerSend>,
    pub kind: Option<TriggerType>,
}

pub fn trigger_edit_writes(pad: &Pad, edit: &TriggerEdit) -> Result<Vec<Change>, WrongType> {
    expect(pad, PadType::Trigger)?;
    let t = pad.trigger;
    let mut out = Vec::new();
    if let Some(v) = edit.custom.filter(|v| *v != t.custom) {
        out.push(set(&pad.path, "padTriggerCustom", Value::Bool(v)));
    }
    for (name, old, new) in [
        ("padTriggerMode", t.mode, edit.mode.map(TriggerMode::raw)),
        ("padTriggerSend", t.send, edit.send.map(TriggerSend::raw)),
        ("padTriggerType", t.kind, edit.kind.map(TriggerType::raw)),
    ] {
        if let Some(v) = new.filter(|v| *v != old) {
            out.push(set(&pad.path, name, Value::Int(v)));
        }
    }
    for (name, old, new, lo, hi) in [
        ("padTriggerControl", t.control, edit.control, 0, 127),
        ("padTriggerChannel", t.channel, edit.channel, 1, 16),
        ("padTriggerOn", t.on, edit.on, 0, 127),
        ("padTriggerOff", t.off, edit.off, 0, 127),
    ] {
        if let Some(v) = new.map(|v| v.clamp(lo, hi)).filter(|v| *v != old) {
            out.push(set(&pad.path, name, Value::Int(v)));
        }
    }
    Ok(out)
}

/// The contact (entry number in the phone book) and slot of a quick dial pad.
pub fn call_writes(
    pad: &Pad,
    phone_book_entry: Option<i32>,
    call_slot: Option<CallSlot>,
) -> Result<Vec<Change>, WrongType> {
    expect(pad, PadType::Other(CALL_TYPE))?;
    let mut out = Vec::new();
    if let Some(v) = phone_book_entry.map(|v| v.max(0)).filter(|v| *v != pad.sip.phone_book_entry) {
        out.push(set(&pad.path, "padSIPPhoneBookEntry", Value::Int(v)));
    }
    if let Some(v) = call_slot.map(CallSlot::raw).filter(|v| *v != pad.sip.call_slot) {
        out.push(set(&pad.path, "padSIPCallSlot", Value::Int(v)));
    }
    Ok(out)
}

/// The action of a video sync pad.
pub fn sync_writes(pad: &Pad, action: SyncAction) -> Result<Vec<Change>, WrongType> {
    expect(pad, PadType::Video)?;
    let raw = action.raw();
    Ok(if raw == pad.rcv_sync_pad_type {
        Vec::new()
    } else {
        vec![set(&pad.path, "padRCVSyncPadType", Value::Int(raw))]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulatedConsole;

    #[test]
    fn unknown_properties_are_listed_never_written() {
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        let Some(PadOptions::Mixer(m)) = options(&tree, 15) else { panic!("a mixer pad") };
        assert_eq!(m.action, MixerAction::Ducking);
        let pad = find_pad(&tree, 15).expect("pad");
        let writes = mixer_writes(&pad, &MixerEdit { fade_out_seconds: Some(2.5), ..MixerEdit::default() })
            .expect("writes");
        assert!(
            writes.iter().all(
                |c| matches!(c, Change::PropertyChanged { name, .. } if name == "padMixerFadeOutSeconds")
            )
        );
    }
}
