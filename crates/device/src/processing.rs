//! Channel, master, ducker and effect processing: one descriptor per parameter, typed reads and
//! clamped writes.
//!
//! Most values are stored as a position between 0 and 1, and the console screen shows them in a
//! unit through a curve (and rounds them in its own way). [`Curve`] converts both ways, exactly
//! as `docs/protocol/values.md` (section 5) describes, so a value typed by the user lands on the
//! stored number that the console would show as that value. The shapes to draw (EQ, compressor,
//! gate, de-esser) are in [`crate::response`].

use openstentor_i18n::{decimal, decimal_signed, tr, tr_noop};
use openstentor_protocol::{Change, Node, Value};

use crate::codes::Certainty;
use crate::inputs::MicrophoneType;

/// Where a parameter lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// A `CHANNEL` node.
    Channel,
    /// The `MASTERCHANNEL` node.
    Master,
    /// The `DUCKER` node.
    Ducker,
    /// An `EFFECTS_PARAMETERS` node, found by `effectsIdx`.
    Effects,
}

/// How the console groups processing screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    General,
    Simple,
    Advanced,
    Master,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    General,
    Pan,
    Simple,
    Hpf,
    NoiseGate,
    DeEsser,
    Compressor,
    Eq,
    Aphex,
    Compellor,
    MasterDelay,
    Ducker,
    Reverb,
    Echo,
    PitchShift,
    Distortion,
    Robot,
    VoiceDisguise,
}

impl Section {
    /// In console order.
    pub const ALL: [Section; 18] = [
        Section::General,
        Section::Pan,
        Section::Simple,
        Section::Hpf,
        Section::NoiseGate,
        Section::DeEsser,
        Section::Compressor,
        Section::Eq,
        Section::Aphex,
        Section::Compellor,
        Section::MasterDelay,
        Section::Ducker,
        Section::Reverb,
        Section::Echo,
        Section::PitchShift,
        Section::Distortion,
        Section::Robot,
        Section::VoiceDisguise,
    ];

    pub fn mode(self) -> Mode {
        match self {
            Section::General | Section::Pan => Mode::General,
            Section::Simple => Mode::Simple,
            Section::Hpf
            | Section::NoiseGate
            | Section::DeEsser
            | Section::Compressor
            | Section::Eq
            | Section::Aphex => Mode::Advanced,
            _ => Mode::Master,
        }
    }

    pub fn scope(self) -> Scope {
        match self {
            Section::Compellor | Section::MasterDelay => Scope::Master,
            Section::Ducker => Scope::Ducker,
            Section::Reverb
            | Section::Echo
            | Section::PitchShift
            | Section::Distortion
            | Section::Robot
            | Section::VoiceDisguise => Scope::Effects,
            _ => Scope::Channel,
        }
    }

    /// The switch that turns the whole section on or off.
    pub fn switch(self) -> Option<&'static str> {
        match self {
            Section::Pan => Some("channelPanOn"),
            Section::Hpf => Some("hpfOn"),
            Section::NoiseGate => Some("noiseGateOn"),
            Section::DeEsser => Some("deesserOn"),
            Section::Compressor => Some("compressorOn"),
            Section::Eq => Some("eqOn"),
            Section::Aphex => Some("aphexOn"),
            Section::Compellor => Some("masterCompellorOn"),
            Section::MasterDelay => Some("masterDelayOn"),
            Section::Reverb => Some("reverbOn"),
            Section::Echo => Some("echoOn"),
            Section::PitchShift => Some("pitchShiftOn"),
            Section::Distortion => Some("distortionOn"),
            Section::Robot => Some("robotOn"),
            Section::VoiceDisguise => Some("voiceDisguiseOn"),
            Section::General | Section::Simple | Section::Ducker => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Section::General => tr_noop!("Processing"),
            Section::Pan => tr_noop!("Pan"),
            Section::Simple => tr_noop!("Simple"),
            Section::Hpf => tr_noop!("High-pass filter"),
            Section::NoiseGate => tr_noop!("Noise gate"),
            Section::DeEsser => tr_noop!("De-esser"),
            Section::Compressor => tr_noop!("Compressor"),
            Section::Eq => tr_noop!("EQ"),
            Section::Aphex => tr_noop!("APHEX"),
            Section::Compellor => tr_noop!("Compellor"),
            Section::MasterDelay => tr_noop!("Output delay"),
            Section::Ducker => tr_noop!("Ducker"),
            Section::Reverb => tr_noop!("Reverb"),
            Section::Echo => tr_noop!("Echo"),
            Section::PitchShift => tr_noop!("Pitch shift"),
            Section::Distortion => tr_noop!("Distortion"),
            Section::Robot => tr_noop!("Robot"),
            Section::VoiceDisguise => tr_noop!("Voice disguise"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Bool,
    Float,
    Int,
}

/// Unit of the display value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    None,
    Percent,
    Db,
    DbPerOctave,
    Hz,
    Ms,
    Seconds,
    Ratio,
    Semitones,
    /// A choice among a few positions, counted from 1.
    Position,
}

impl Unit {
    pub fn symbol(self) -> &'static str {
        match self {
            Unit::None | Unit::Position => "",
            Unit::Percent => "%",
            Unit::Db => "dB",
            Unit::DbPerOctave => "dB/oct",
            Unit::Hz => "Hz",
            Unit::Ms => "ms",
            Unit::Seconds => "s",
            Unit::Ratio => ":1",
            Unit::Semitones => "st",
        }
    }
}

/// How a stored value becomes the number the console shows, and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// `min + (max - min) * x`.
    Linear { min: f64, max: f64 },
    /// [`Curve::Linear`] rounded to a multiple of `step` from `min`.
    LinearStep { min: f64, max: f64, step: f64 },
    /// Linear, with `x` rounded to 1 % first: the console's own rounding.
    Gain { min: f64, max: f64 },
    /// `min + (max - min) * x * x`.
    Square { min: f64, max: f64 },
    /// `min * (max / min) ^ x`.
    Log { min: f64, max: f64 },
    /// `-(100 - round(100 * sqrt(1 - x)))` dB.
    Range,
    /// `2 * (round(100 x) - 50)` percent, negative to the left.
    Pan,
    /// The stored number is the displayed one.
    Stored,
    /// The stored number times `factor` (seconds shown as milliseconds).
    Scaled { factor: f64 },
    /// Evenly spaced positions: position `i` (from 0) is stored as `i * step` and shown as `i + 1`.
    Steps { count: u32, step: f64 },
}

fn round_to(value: f64, step: f64) -> f64 {
    if step > 0.0 { (value / step).round() * step } else { value }
}

impl Curve {
    /// The shown value for a stored `x`.
    pub fn to_display(self, x: f64) -> f64 {
        match self {
            Curve::Linear { min, max } => min + (max - min) * x,
            Curve::LinearStep { min, max, step } => min + round_to((max - min) * x, step),
            Curve::Gain { min, max } => min + (max - min) * (100.0 * x).round() / 100.0,
            Curve::Square { min, max } => min + (max - min) * x * x,
            Curve::Log { min, max } => min * (max / min).powf(x),
            Curve::Range => -(100.0 - (100.0 * (1.0 - x).max(0.0).sqrt()).round()),
            Curve::Pan => 2.0 * ((100.0 * x).round() - 50.0),
            Curve::Stored => x,
            Curve::Scaled { factor } => x * factor,
            Curve::Steps { count, step } => {
                let last = f64::from(count.saturating_sub(1));
                let index = if step > 0.0 { (x / step).round().clamp(0.0, last) } else { 0.0 };
                index + 1.0
            }
        }
    }

    /// The stored value that shows as `display`. Out-of-range input is clamped by the caller.
    pub fn from_display(self, display: f64) -> f64 {
        match self {
            Curve::Linear { min, max } => (display - min) / (max - min),
            Curve::LinearStep { min, max, step } => round_to(display - min, step) / (max - min),
            Curve::Gain { min, max } => (100.0 * (display - min) / (max - min)).round() / 100.0,
            Curve::Square { min, max } => ((display - min) / (max - min)).max(0.0).sqrt(),
            Curve::Log { min, max } => (display.max(min) / min).ln() / (max / min).ln(),
            Curve::Range => {
                let remaining = (100.0 + display.clamp(-100.0, 0.0)).round() / 100.0;
                1.0 - remaining * remaining
            }
            Curve::Pan => ((display / 2.0 + 50.0).round()) / 100.0,
            Curve::Stored => display,
            Curve::Scaled { factor } => display / factor,
            Curve::Steps { count, step } => {
                let last = f64::from(count.saturating_sub(1));
                (display.round() - 1.0).clamp(0.0, last) * step
            }
        }
    }

    /// Lowest and highest shown values.
    pub fn display_range(self, stored: (f64, f64)) -> (f64, f64) {
        match self {
            Curve::Linear { min, max }
            | Curve::LinearStep { min, max, .. }
            | Curve::Gain { min, max }
            | Curve::Square { min, max }
            | Curve::Log { min, max } => (min, max),
            Curve::Range => (-100.0, 0.0),
            Curve::Pan => (-100.0, 100.0),
            Curve::Stored => stored,
            Curve::Scaled { factor } => (stored.0 * factor, stored.1 * factor),
            Curve::Steps { count, .. } => (1.0, f64::from(count)),
        }
    }

    /// Whether the shown value moves in separate steps rather than continuously.
    pub fn step(self) -> Option<f64> {
        match self {
            Curve::LinearStep { step, .. } => Some(step),
            Curve::Steps { .. } => Some(1.0),
            Curve::Gain { min, max } => Some((max - min) / 100.0),
            Curve::Pan => Some(2.0),
            _ => None,
        }
    }
}

/// One processing property of the state tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Param {
    pub name: &'static str,
    pub section: Section,
    pub kind: Kind,
    /// Range of the stored number.
    pub min: f64,
    pub max: f64,
    /// The stored value of the untouched channels of a console.
    pub default: f64,
    pub unit: Unit,
    pub curve: Curve,
    /// Digits to show after the decimal point.
    pub decimals: u8,
    /// The switch of this parameter alone (an EQ band), when there is one.
    pub switch: Option<&'static str>,
    pub certainty: Certainty,
}

const fn flag(name: &'static str, section: Section, default: bool, certainty: Certainty) -> Param {
    Param {
        name,
        section,
        kind: Kind::Bool,
        min: 0.0,
        max: 1.0,
        default: if default { 1.0 } else { 0.0 },
        unit: Unit::None,
        curve: Curve::Stored,
        decimals: 0,
        switch: None,
        certainty,
    }
}

const fn value(
    name: &'static str,
    section: Section,
    curve: Curve,
    unit: Unit,
    decimals: u8,
    default: f64,
    certainty: Certainty,
) -> Param {
    Param {
        name,
        section,
        kind: Kind::Float,
        min: 0.0,
        max: 1.0,
        default,
        unit,
        curve,
        decimals,
        switch: None,
        certainty,
    }
}

impl Param {
    const fn on(self, switch: &'static str) -> Param {
        Param { switch: Some(switch), ..self }
    }

    const fn stored(self, min: f64, max: f64) -> Param {
        Param { min, max, ..self }
    }

    const fn int(self) -> Param {
        Param { kind: Kind::Int, ..self }
    }
}

use Certainty::{Confirmed as C, Decoded as D, Likely as L, Unknown as U};
use Section as S;

const GAIN_60: Curve = Curve::Gain { min: -60.0, max: 0.0 };
const GAIN_9: Curve = Curve::Gain { min: 0.0, max: 9.0 };
const GAIN_EQ: Curve = Curve::Gain { min: -12.0, max: 12.0 };
const PERCENT: Curve = Curve::Linear { min: 0.0, max: 100.0 };
const Q: Curve = Curve::Linear { min: 0.1, max: 10.0 };

/// Every processing property, channel ones first, in console order.
pub static PARAMS: &[Param] = &[
    flag("channelAdvancedProcessing", S::General, false, C),
    flag("channelBypassProcessing", S::General, false, C),
    value("channelCurrentFxPreset", S::General, Curve::Stored, Unit::None, 0, -1.0, C)
        .stored(-1.0, 255.0)
        .int(),
    flag("channelPanOn", S::Pan, true, D),
    value("channelPan", S::Pan, Curve::Pan, Unit::Percent, 0, 0.5, D).on("channelPanOn"),
    value("channelPanL", S::Pan, Curve::Pan, Unit::Percent, 0, 0.0, D).on("channelPanOn"),
    value("channelPanR", S::Pan, Curve::Pan, Unit::Percent, 0, 1.0, D).on("channelPanOn"),
    value("channelDepth", S::Simple, PERCENT, Unit::Percent, 0, 0.6, D),
    value("channelSparkle", S::Simple, PERCENT, Unit::Percent, 0, 0.6, D),
    value("channelPunch", S::Simple, PERCENT, Unit::Percent, 0, 0.6, D),
    flag("hpfOn", S::Hpf, true, C),
    value(
        "hpfFrequency",
        S::Hpf,
        Curve::Square { min: 20.0, max: 200.0 },
        Unit::Hz,
        0,
        0.527_046_276_694_729_9,
        C,
    )
    .on("hpfOn"),
    value(
        "hpfSlope",
        S::Hpf,
        Curve::LinearStep { min: 6.0, max: 24.0, step: 6.0 },
        Unit::DbPerOctave,
        0,
        1.0 / 3.0,
        C,
    )
    .on("hpfOn"),
    flag("hpfHigherOn", S::Hpf, false, U),
    flag("hpfLowerOn", S::Hpf, false, U),
    flag("noiseGateOn", S::NoiseGate, true, C),
    value("noiseGateThreshold", S::NoiseGate, GAIN_60, Unit::Db, 1, 0.25, C).on("noiseGateOn"),
    value("noiseGateAttack", S::NoiseGate, Curve::Log { min: 0.1, max: 1000.0 }, Unit::Ms, 1, 0.619_28, C)
        .on("noiseGateOn"),
    value("noiseGateHold", S::NoiseGate, Curve::Log { min: 50.0, max: 2000.0 }, Unit::Ms, 0, 0.0, C)
        .on("noiseGateOn"),
    value("noiseGateRelease", S::NoiseGate, Curve::Log { min: 50.0, max: 2000.0 }, Unit::Ms, 0, 0.375_804, C)
        .on("noiseGateOn"),
    value("noiseGateRange", S::NoiseGate, Curve::Range, Unit::Db, 0, 0.301_662, C).on("noiseGateOn"),
    value("noiseGateHysteresis", S::NoiseGate, Curve::Linear { min: 0.0, max: 1.0 }, Unit::None, 2, 0.2, C)
        .on("noiseGateOn"),
    flag("deesserOn", S::DeEsser, true, C),
    value("deesserThreshold", S::DeEsser, GAIN_60, Unit::Db, 1, 2.0 / 3.0, C).on("deesserOn"),
    value("deesserRatio", S::DeEsser, Curve::Square { min: 1.0, max: 10.0 }, Unit::Ratio, 1, 0.471_404_5, C)
        .on("deesserOn"),
    value("deesserAttack", S::DeEsser, Curve::Log { min: 0.1, max: 10.0 }, Unit::Ms, 1, 0.422_549, C)
        .on("deesserOn"),
    value("deesserRelease", S::DeEsser, Curve::Log { min: 50.0, max: 2000.0 }, Unit::Ms, 0, 0.389_03, C)
        .on("deesserOn"),
    value("deesserFrequency", S::DeEsser, Curve::Log { min: 1000.0, max: 8000.0 }, Unit::Hz, 0, 0.755_929, C)
        .on("deesserOn"),
    value("deesserGain", S::DeEsser, GAIN_9, Unit::Db, 1, 0.0, C).on("deesserOn"),
    flag("compressorOn", S::Compressor, true, C),
    value("compressorThreshold", S::Compressor, GAIN_60, Unit::Db, 1, 2.0 / 3.0, C).on("compressorOn"),
    value(
        "compressorRatio",
        S::Compressor,
        Curve::Square { min: 1.5, max: 4.5 },
        Unit::Ratio,
        1,
        0.408_248_3,
        C,
    )
    .on("compressorOn"),
    value("compressorAttack", S::Compressor, Curve::Log { min: 0.1, max: 10.0 }, Unit::Ms, 1, 0.422_549, C)
        .on("compressorOn"),
    value("compressorRelease", S::Compressor, Curve::Log { min: 5.0, max: 200.0 }, Unit::Ms, 1, 0.389_03, C)
        .on("compressorOn"),
    value("compressorGain", S::Compressor, GAIN_9, Unit::Db, 1, 0.222_222, C).on("compressorOn"),
    flag("eqOn", S::Eq, true, C),
    flag("eqLowOn", S::Eq, true, C),
    value("eqLowShelf", S::Eq, Curve::Square { min: 20.0, max: 200.0 }, Unit::Hz, 0, 2.0 / 3.0, C)
        .on("eqLowOn"),
    value("eqLowGain", S::Eq, GAIN_EQ, Unit::Db, 1, 0.5, C).on("eqLowOn"),
    value("eqLowQ", S::Eq, Q, Unit::None, 1, 0.020_202, D).on("eqLowOn"),
    flag("eqMidOn", S::Eq, true, C),
    value("eqMidBell", S::Eq, Curve::Square { min: 200.0, max: 2000.0 }, Unit::Hz, 0, 1.0 / 3.0, C)
        .on("eqMidOn"),
    value("eqMidGain", S::Eq, GAIN_EQ, Unit::Db, 1, 0.5, C).on("eqMidOn"),
    value("eqMidQ", S::Eq, Q, Unit::None, 1, 0.040_404, D).on("eqMidOn"),
    flag("eqHighOn", S::Eq, true, C),
    value("eqHighBell", S::Eq, Curve::Square { min: 2000.0, max: 12_000.0 }, Unit::Hz, 0, 0.894_427, C)
        .on("eqHighOn"),
    value("eqHighGain", S::Eq, GAIN_EQ, Unit::Db, 1, 0.5, C).on("eqHighOn"),
    value("eqHighQ", S::Eq, Q, Unit::None, 1, 0.020_202, D).on("eqHighOn"),
    flag("aphexOn", S::Aphex, true, C),
    value("aphexBBTune", S::Aphex, Curve::Square { min: 60.0, max: 312.0 }, Unit::Hz, 0, 0.345_033, C)
        .on("aphexOn"),
    value("aphexBBDrive", S::Aphex, PERCENT, Unit::Percent, 0, 0.55, C).on("aphexOn"),
    value("aphexAETune", S::Aphex, Curve::Square { min: 600.0, max: 5000.0 }, Unit::Hz, 0, 0.811_844, C)
        .on("aphexOn"),
    value("aphexAEMix", S::Aphex, PERCENT, Unit::Percent, 0, 0.55, C).on("aphexOn"),
    flag("masterCompellorOn", S::Compellor, true, D),
    value("masterCompellorThreshold", S::Compellor, GAIN_60, Unit::Db, 1, 0.67, D).on("masterCompellorOn"),
    value("masterCompellorAttack", S::Compellor, Curve::Log { min: 0.1, max: 10.0 }, Unit::Ms, 1, 0.5, D)
        .on("masterCompellorOn"),
    value("masterCompellorRelease", S::Compellor, Curve::Log { min: 5.0, max: 200.0 }, Unit::Ms, 1, 0.38, D)
        .on("masterCompellorOn"),
    value("masterCompellorGain", S::Compellor, GAIN_9, Unit::Db, 1, 0.22, D).on("masterCompellorOn"),
    flag("masterDelayOn", S::MasterDelay, false, C),
    value("masterDelaySeconds", S::MasterDelay, Curve::Scaled { factor: 1000.0 }, Unit::Ms, 1, 0.0, C)
        .stored(0.0, 2.0)
        .on("masterDelayOn"),
    value("duckerDepth", S::Ducker, Curve::Stored, Unit::Db, 1, -9.0, D).stored(-12.0, 0.0),
    flag("reverbOn", S::Reverb, false, C),
    value("reverbMix", S::Reverb, Curve::Linear { min: 0.0, max: 1.0 }, Unit::None, 2, 0.5, D).on("reverbOn"),
    value("reverbModel", S::Reverb, Curve::Steps { count: 5, step: 0.2 }, Unit::Position, 0, 0.6, C)
        .on("reverbOn"),
    value("reverbLowCut", S::Reverb, Curve::Square { min: 20.0, max: 500.0 }, Unit::Hz, 0, 0.666_146, D)
        .on("reverbOn"),
    value(
        "reverbHighCut",
        S::Reverb,
        Curve::Square { min: 1000.0, max: 20_000.0 },
        Unit::Hz,
        0,
        0.333_325,
        D,
    )
    .on("reverbOn"),
    flag("echoOn", S::Echo, false, C),
    value("echoMix", S::Echo, Curve::Linear { min: 0.0, max: 1.0 }, Unit::None, 2, 0.5, D).on("echoOn"),
    value("echoDecay", S::Echo, Curve::Linear { min: 0.0, max: 1.0 }, Unit::None, 2, 0.5, D).on("echoOn"),
    value("echoDelay", S::Echo, Curve::Linear { min: 0.0, max: 1.0 }, Unit::Seconds, 3, 0.165, L)
        .on("echoOn"),
    value("echoLowCut", S::Echo, Curve::Square { min: 20.0, max: 500.0 }, Unit::Hz, 0, 0.5, D).on("echoOn"),
    value("echoHighCut", S::Echo, Curve::Square { min: 1000.0, max: 20_000.0 }, Unit::Hz, 0, 0.5, D)
        .on("echoOn"),
    flag("pitchShiftOn", S::PitchShift, false, C),
    value("pitchShiftSemitones", S::PitchShift, Curve::Stored, Unit::Semitones, 0, 7.0, C)
        .stored(-12.0, 12.0)
        .on("pitchShiftOn"),
    flag("distortionOn", S::Distortion, false, C),
    value(
        "distortionIntensity",
        S::Distortion,
        Curve::Steps { count: 10, step: 1.0 / 9.0 },
        Unit::Position,
        0,
        0.7,
        C,
    )
    .on("distortionOn"),
    flag("robotOn", S::Robot, false, C),
    value("robotMix", S::Robot, Curve::Steps { count: 3, step: 1.0 / 3.0 }, Unit::Position, 0, 0.0, C)
        .on("robotOn"),
    value("robotLevel", S::Robot, Curve::Linear { min: 0.0, max: 1.0 }, Unit::None, 2, 0.0, U).on("robotOn"),
    flag("voiceDisguiseOn", S::VoiceDisguise, false, C),
];

pub fn param(name: &str) -> Option<&'static Param> {
    PARAMS.iter().find(|p| p.name == name)
}

pub fn section_params(section: Section) -> impl Iterator<Item = &'static Param> {
    PARAMS.iter().filter(move |p| p.section == section)
}

pub fn scope_params(scope: Scope) -> impl Iterator<Item = &'static Param> {
    PARAMS.iter().filter(move |p| p.section.scope() == scope)
}

/// A raw value, typed as the console stores it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamValue {
    Bool(bool),
    Float(f64),
    Int(i64),
}

impl From<bool> for ParamValue {
    fn from(v: bool) -> Self {
        ParamValue::Bool(v)
    }
}

impl From<f64> for ParamValue {
    fn from(v: f64) -> Self {
        ParamValue::Float(v)
    }
}

impl From<f32> for ParamValue {
    fn from(v: f32) -> Self {
        ParamValue::Float(f64::from(v))
    }
}

impl From<i64> for ParamValue {
    fn from(v: i64) -> Self {
        ParamValue::Int(v)
    }
}

impl From<i32> for ParamValue {
    fn from(v: i32) -> Self {
        ParamValue::Int(i64::from(v))
    }
}

impl ParamValue {
    pub fn as_f64(self) -> f64 {
        match self {
            ParamValue::Bool(b) => f64::from(u8::from(b)),
            ParamValue::Float(f) => f,
            ParamValue::Int(i) => i as f64,
        }
    }

    pub fn as_bool(self) -> bool {
        match self {
            ParamValue::Bool(b) => b,
            ParamValue::Float(f) => f >= 0.5,
            ParamValue::Int(i) => i != 0,
        }
    }

    pub fn to_value(self) -> Value {
        match self {
            ParamValue::Bool(b) => Value::Bool(b),
            ParamValue::Float(f) => Value::Double(f),
            ParamValue::Int(i) => Value::Int(i.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32),
        }
    }
}

impl Param {
    pub fn scope(&self) -> Scope {
        self.section.scope()
    }

    /// Simple, advanced or master group of the screen this parameter belongs to.
    pub fn mode(&self) -> Mode {
        self.section.mode()
    }

    pub fn default_value(&self) -> ParamValue {
        self.coerce(ParamValue::Float(self.default))
    }

    /// What the factory value shows as.
    pub fn default_display(&self) -> f64 {
        self.to_display(self.default)
    }

    /// Clamps to the range and converts to the stored kind.
    pub fn coerce(&self, value: ParamValue) -> ParamValue {
        match self.kind {
            Kind::Bool => ParamValue::Bool(value.as_bool()),
            Kind::Int => {
                let v = value.as_f64();
                let v = if v.is_nan() { self.default } else { v };
                ParamValue::Int(v.round().clamp(self.min, self.max) as i64)
            }
            Kind::Float => ParamValue::Float(self.clamp(value.as_f64())),
        }
    }

    pub fn clamp(&self, raw: f64) -> f64 {
        if raw.is_nan() { self.default } else { raw.clamp(self.min, self.max) }
    }

    /// The shown value for a stored one, with the console's rounding.
    pub fn to_display(&self, raw: f64) -> f64 {
        self.curve.to_display(self.clamp(raw))
    }

    /// The stored value that shows as `display`, clamped to the range of the parameter.
    pub fn from_display(&self, display: f64) -> Option<f64> {
        if display.is_nan() {
            return None;
        }
        let (low, high) = self.display_range();
        let stored = self.curve.from_display(display.clamp(low, high));
        Some(self.clamp(stored))
    }

    /// Lowest and highest shown values.
    pub fn display_range(&self) -> (f64, f64) {
        self.curve.display_range((self.min, self.max))
    }

    /// The shown value as text, in the language in use, with its unit: `-19.8 dB`, `2.0:1`, `+3.0 dB`.
    pub fn format(&self, raw: f64) -> String {
        let shown = self.to_display(raw);
        let digits = usize::from(self.decimals);
        let zero = (shown * 10f64.powi(i32::from(self.decimals))).round() == 0.0;
        let shown = if zero { 0.0 } else { shown };
        let number = if self.unit == Unit::Db && !zero {
            decimal_signed(shown, digits)
        } else {
            decimal(shown, digits)
        };
        match self.unit {
            Unit::None | Unit::Position => number,
            Unit::Ratio => format!("{number}:1"),
            Unit::Percent => tr!("{percent}%", percent = number),
            unit => format!("{number} {}", unit.symbol()),
        }
    }

    /// Reads a typed value such as `-19,8`, `2 dB`, `+3dB`, `70 Hz`, `1.5k`, `2.5:1`, `40%`. The
    /// unit is optional and ignored, except `k` which multiplies by 1000. Returns the stored
    /// value, clamped.
    pub fn parse(&self, text: &str) -> Option<f64> {
        let text = text.trim().to_lowercase().replace(',', ".").replace('\u{2212}', "-");
        let end =
            text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))).unwrap_or(text.len());
        let number: f64 = text[..end].parse().ok()?;
        let scale = if text[end..].trim_start().starts_with('k') { 1000.0 } else { 1.0 };
        self.from_display(number * scale)
    }

    /// The stored value of this parameter in a node.
    pub fn read(&self, node: &Node) -> Option<ParamValue> {
        let value = node.prop(self.name)?;
        Some(match self.kind {
            Kind::Bool => ParamValue::Bool(value.as_bool()?),
            Kind::Int => ParamValue::Int(value.as_i64()?),
            Kind::Float => ParamValue::Float(value.as_f64()?),
        })
    }

    /// Shown value read from a node, if present.
    pub fn read_display(&self, node: &Node) -> Option<f64> {
        Some(self.to_display(self.read(node)?.as_f64()))
    }
}

/// Write of `value` to `param` on the node at `path`, clamped and converted to its kind.
pub fn set(path: &[usize], param: &Param, value: impl Into<ParamValue>) -> Change {
    Change::PropertyChanged {
        path: path.to_vec(),
        name: param.name.into(),
        value: param.coerce(value.into()).to_value(),
    }
}

/// Write of a shown value; `None` for a number that is not a number.
pub fn set_display(path: &[usize], param: &Param, display: f64) -> Option<Change> {
    Some(set(path, param, param.from_display(display)?))
}

/// [`set`] by property name; `None` for a name missing from [`PARAMS`].
pub fn set_named(path: &[usize], name: &str, value: impl Into<ParamValue>) -> Option<Change> {
    Some(set(path, param(name)?, value))
}

/// Paths of the `CHANNEL` children of the root, in order.
pub fn channel_paths(tree: &Node) -> Vec<Vec<usize>> {
    tree.children_named("CHANNEL").map(|(i, _)| vec![i]).collect()
}

pub fn master_path(tree: &Node) -> Option<Vec<usize>> {
    tree.children_named("MASTERCHANNEL").map(|(i, _)| vec![i]).next()
}

pub fn ducker_path(tree: &Node) -> Option<Vec<usize>> {
    tree.children_named("DUCKER").map(|(i, _)| vec![i]).next()
}

/// The `EFFECTS_PARAMETERS` node whose `effectsIdx` is `index` (0 to 10 for the channels' own
/// effects), found by identity and not by position.
pub fn effects_path(tree: &Node, index: i64) -> Option<Vec<usize>> {
    tree.children_named("EFFECTS_PARAMETERS")
        .find(|(_, n)| n.prop("effectsIdx").and_then(Value::as_i64) == Some(index))
        .map(|(i, _)| vec![i])
}

/// The node a parameter of `scope` lives in. `channel` is the channel position or the effects
/// index.
pub fn scope_path(tree: &Node, scope: Scope, channel: usize) -> Option<Vec<usize>> {
    match scope {
        Scope::Channel => channel_paths(tree).into_iter().nth(channel),
        Scope::Master => master_path(tree),
        Scope::Ducker => ducker_path(tree),
        Scope::Effects => effects_path(tree, i64::try_from(channel).ok()?),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Simple {
    pub depth: f64,
    pub sparkle: f64,
    pub punch: f64,
}

/// The ten parameters that the Depth, Sparkle and Punch macros set in simple mode, as
/// `(property, stored value)`. Confirmed against a console to better than 0.002.
pub fn simple_derived(simple: Simple) -> [(&'static str, f64); 10] {
    let (d, s, p) =
        (simple.depth.clamp(0.0, 1.0), simple.sparkle.clamp(0.0, 1.0), simple.punch.clamp(0.0, 1.0));
    [
        ("eqLowGain", 0.5 + 0.125 * d),
        ("eqMidGain", 0.5 - 0.0625 * d),
        ("eqHighGain", 0.5 + 0.125 * d),
        ("aphexBBDrive", 0.9 * d),
        ("aphexAEMix", 0.9 * s),
        ("compressorThreshold", 0.766_667 - 0.266_667 * p),
        ("compressorGain", p / 3.0),
        ("deesserThreshold", 0.583_333 - 0.083_333 * p),
        ("noiseGateThreshold", 0.25 + p / 6.0),
        ("noiseGateRange", (0.13 * p).sqrt()),
    ]
}

/// Writes that apply the three macros and every parameter they drive.
pub fn simple_writes(path: &[usize], simple: Simple) -> Vec<Change> {
    let macros =
        [("channelDepth", simple.depth), ("channelSparkle", simple.sparkle), ("channelPunch", simple.punch)];
    macros
        .into_iter()
        .chain(simple_derived(simple))
        .filter_map(|(name, stored)| set_named(path, name, stored))
        .collect()
}

/// `channelCurrentFxPreset`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FxPreset {
    /// `-1`: no preset, or a preset whose values were changed since.
    Modified,
    Neutral,
    PodcastStudio,
    Broadcast,
    /// A preset the user saved, by `fxPresetIdx` (3 and more, likely).
    User(i64),
    /// A code below -1.
    Unknown(i64),
}

impl FxPreset {
    pub const KNOWN: [FxPreset; 4] =
        [FxPreset::Modified, FxPreset::Neutral, FxPreset::PodcastStudio, FxPreset::Broadcast];

    pub fn from_code(code: i64) -> FxPreset {
        match code {
            -1 => FxPreset::Modified,
            0 => FxPreset::Neutral,
            1 => FxPreset::PodcastStudio,
            2 => FxPreset::Broadcast,
            n if n >= 3 => FxPreset::User(n),
            n => FxPreset::Unknown(n),
        }
    }

    pub fn code(self) -> i64 {
        match self {
            FxPreset::Modified => -1,
            FxPreset::Neutral => 0,
            FxPreset::PodcastStudio => 1,
            FxPreset::Broadcast => 2,
            FxPreset::User(n) | FxPreset::Unknown(n) => n,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FxPreset::Modified => tr_noop!("Custom"),
            FxPreset::Neutral => tr_noop!("Neutral"),
            FxPreset::PodcastStudio => tr_noop!("Podcast Studio"),
            FxPreset::Broadcast => tr_noop!("Broadcast"),
            FxPreset::User(_) => tr_noop!("User preset"),
            FxPreset::Unknown(_) => tr_noop!("Unknown"),
        }
    }

    pub fn certainty(self) -> Certainty {
        match self {
            FxPreset::Unknown(_) => Certainty::Unknown,
            FxPreset::User(_) => Certainty::Likely,
            _ => Certainty::Confirmed,
        }
    }
}

/// Depth, sparkle and punch of a preset, which holds two sets: types 3, 5, 7 and 8 (condenser,
/// Broadcaster, NT1, NT1-A) use the second, every other type the first, and a source that is not
/// a microphone (`None`) reads 0.6 for each. Only Podcast Studio is known; the others are `None`.
pub fn preset_macros(preset: FxPreset, microphone: Option<MicrophoneType>) -> Option<Simple> {
    if preset != FxPreset::PodcastStudio {
        return None;
    }
    let (depth, sparkle, punch) = match microphone {
        None => (0.6, 0.6, 0.6),
        Some(m) if m.is_condenser() => (0.70, 0.75, 0.70),
        Some(_) => (0.75, 0.80, 0.70),
    };
    Some(Simple { depth, sparkle, punch })
}

/// Writes that apply a preset: every value first, `channelCurrentFxPreset` last. `None` for a
/// preset whose values are not known (only Podcast Studio is).
pub fn preset_writes(
    path: &[usize],
    preset: FxPreset,
    microphone: Option<MicrophoneType>,
) -> Option<Vec<Change>> {
    let mut writes = simple_writes(path, preset_macros(preset, microphone)?);
    writes.push(set_named(path, "channelCurrentFxPreset", preset.code())?);
    Some(writes)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pan {
    pub on: bool,
    pub position: f64,
    pub left: f64,
    pub right: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hpf {
    pub on: bool,
    pub frequency: f64,
    pub slope: f64,
    pub higher_on: bool,
    pub lower_on: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseGate {
    pub on: bool,
    pub threshold: f64,
    pub attack: f64,
    pub hold: f64,
    pub release: f64,
    pub range: f64,
    pub hysteresis: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeEsser {
    pub on: bool,
    pub threshold: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
    pub frequency: f64,
    pub gain: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compressor {
    pub on: bool,
    pub threshold: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
    pub gain: f64,
}

/// One EQ band; `frequency` is the `Bell` or `Shelf` property of the band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqBand {
    pub on: bool,
    pub frequency: f64,
    pub gain: f64,
    pub q: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eq {
    pub on: bool,
    pub low: EqBand,
    pub mid: EqBand,
    pub high: EqBand,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aphex {
    pub on: bool,
    pub big_bottom_tune: f64,
    pub big_bottom_drive: f64,
    pub exciter_tune: f64,
    pub exciter_mix: f64,
}

/// Stored processing values of one channel. Missing properties take the table default.
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelProcessing {
    /// False in simple mode, true in advanced mode.
    pub advanced: bool,
    pub bypass: bool,
    pub fx_preset: FxPreset,
    pub pan: Pan,
    pub simple: Simple,
    pub hpf: Hpf,
    pub gate: NoiseGate,
    pub deesser: DeEsser,
    pub compressor: Compressor,
    pub eq: Eq,
    pub aphex: Aphex,
    pub missing: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compellor {
    pub on: bool,
    pub threshold: f64,
    pub attack: f64,
    pub release: f64,
    pub gain: f64,
}

/// Stored processing values of `MASTERCHANNEL`. Missing properties take the table default.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterProcessing {
    pub compellor: Compellor,
    pub delay_on: bool,
    /// Stored in seconds.
    pub delay_seconds: f64,
    pub missing: Vec<&'static str>,
}

struct Fields<'a> {
    node: &'a Node,
    missing: Vec<&'static str>,
}

impl Fields<'_> {
    fn value(&mut self, name: &'static str) -> ParamValue {
        let Some(p) = param(name) else {
            self.missing.push(name);
            return ParamValue::Float(0.0);
        };
        match p.read(self.node) {
            Some(v) => p.coerce(v),
            None => {
                self.missing.push(name);
                p.default_value()
            }
        }
    }

    fn f(&mut self, name: &'static str) -> f64 {
        self.value(name).as_f64()
    }

    fn b(&mut self, name: &'static str) -> bool {
        self.value(name).as_bool()
    }

    fn i(&mut self, name: &'static str) -> i64 {
        match self.value(name) {
            ParamValue::Int(i) => i,
            other => other.as_f64() as i64,
        }
    }
}

/// Typed processing of a `CHANNEL` node.
pub fn read_channel(node: &Node) -> ChannelProcessing {
    let mut r = Fields { node, missing: Vec::new() };
    ChannelProcessing {
        advanced: r.b("channelAdvancedProcessing"),
        bypass: r.b("channelBypassProcessing"),
        fx_preset: FxPreset::from_code(r.i("channelCurrentFxPreset")),
        pan: Pan {
            on: r.b("channelPanOn"),
            position: r.f("channelPan"),
            left: r.f("channelPanL"),
            right: r.f("channelPanR"),
        },
        simple: Simple {
            depth: r.f("channelDepth"),
            sparkle: r.f("channelSparkle"),
            punch: r.f("channelPunch"),
        },
        hpf: Hpf {
            on: r.b("hpfOn"),
            frequency: r.f("hpfFrequency"),
            slope: r.f("hpfSlope"),
            higher_on: r.b("hpfHigherOn"),
            lower_on: r.b("hpfLowerOn"),
        },
        gate: NoiseGate {
            on: r.b("noiseGateOn"),
            threshold: r.f("noiseGateThreshold"),
            attack: r.f("noiseGateAttack"),
            hold: r.f("noiseGateHold"),
            release: r.f("noiseGateRelease"),
            range: r.f("noiseGateRange"),
            hysteresis: r.f("noiseGateHysteresis"),
        },
        deesser: DeEsser {
            on: r.b("deesserOn"),
            threshold: r.f("deesserThreshold"),
            ratio: r.f("deesserRatio"),
            attack: r.f("deesserAttack"),
            release: r.f("deesserRelease"),
            frequency: r.f("deesserFrequency"),
            gain: r.f("deesserGain"),
        },
        compressor: Compressor {
            on: r.b("compressorOn"),
            threshold: r.f("compressorThreshold"),
            ratio: r.f("compressorRatio"),
            attack: r.f("compressorAttack"),
            release: r.f("compressorRelease"),
            gain: r.f("compressorGain"),
        },
        eq: Eq {
            on: r.b("eqOn"),
            low: EqBand {
                on: r.b("eqLowOn"),
                frequency: r.f("eqLowShelf"),
                gain: r.f("eqLowGain"),
                q: r.f("eqLowQ"),
            },
            mid: EqBand {
                on: r.b("eqMidOn"),
                frequency: r.f("eqMidBell"),
                gain: r.f("eqMidGain"),
                q: r.f("eqMidQ"),
            },
            high: EqBand {
                on: r.b("eqHighOn"),
                frequency: r.f("eqHighBell"),
                gain: r.f("eqHighGain"),
                q: r.f("eqHighQ"),
            },
        },
        aphex: Aphex {
            on: r.b("aphexOn"),
            big_bottom_tune: r.f("aphexBBTune"),
            big_bottom_drive: r.f("aphexBBDrive"),
            exciter_tune: r.f("aphexAETune"),
            exciter_mix: r.f("aphexAEMix"),
        },
        missing: r.missing,
    }
}

/// Typed processing of the `MASTERCHANNEL` node.
pub fn read_master(node: &Node) -> MasterProcessing {
    let mut r = Fields { node, missing: Vec::new() };
    MasterProcessing {
        compellor: Compellor {
            on: r.b("masterCompellorOn"),
            threshold: r.f("masterCompellorThreshold"),
            attack: r.f("masterCompellorAttack"),
            release: r.f("masterCompellorRelease"),
            gain: r.f("masterCompellorGain"),
        },
        delay_on: r.b("masterDelayOn"),
        delay_seconds: r.f("masterDelaySeconds"),
        missing: r.missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn p(name: &str) -> &'static Param {
        param(name).expect(name)
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    fn defaults(name: &str, scope: Scope) -> Node {
        let mut node = Node::new(name);
        for p in scope_params(scope) {
            node.set(p.name, p.default_value().to_value());
        }
        node
    }

    #[test]
    fn table_is_consistent() {
        let mut names = HashSet::new();
        for p in PARAMS {
            assert!(names.insert(p.name), "duplicate {}", p.name);
            assert!(p.min < p.max, "{}", p.name);
            assert!((p.min..=p.max).contains(&p.default), "{}", p.name);
            if p.kind == Kind::Bool {
                assert_eq!(p.curve, Curve::Stored, "{}", p.name);
            }
            if let Some(switch) = p.switch {
                let s = param(switch).expect(switch);
                assert_eq!(s.kind, Kind::Bool, "{switch}");
                assert_eq!(s.section, p.section, "{}", p.name);
            }
            let prefix_ok = match p.scope() {
                Scope::Master => p.name.starts_with("master"),
                Scope::Channel => !p.name.starts_with("master"),
                Scope::Ducker | Scope::Effects => true,
            };
            assert!(prefix_ok, "{}", p.name);
        }
        for section in Section::ALL {
            if let Some(switch) = section.switch() {
                assert_eq!(p(switch).section, section, "{switch}");
            }
        }
    }

    #[test]
    fn sections_follow_the_console_grouping() {
        for s in Section::ALL {
            assert!(section_params(s).next().is_some(), "{s:?} empty");
        }
        let simple: Vec<_> = section_params(Section::Simple).map(|p| p.name).collect();
        assert_eq!(simple, ["channelDepth", "channelSparkle", "channelPunch"]);
        for s in [
            Section::Hpf,
            Section::NoiseGate,
            Section::DeEsser,
            Section::Compressor,
            Section::Eq,
            Section::Aphex,
        ] {
            assert_eq!(s.mode(), Mode::Advanced);
        }
        assert_eq!(Section::Compellor.scope(), Scope::Master);
        assert_eq!(Section::Reverb.scope(), Scope::Effects);
        assert_eq!(p("masterCompellorGain").section, Section::Compellor);
        assert_eq!(p("eqMidQ").section, Section::Eq);
        assert_eq!(p("eqLowGain").switch, Some("eqLowOn"));
        assert_eq!(p("compressorRatio").mode(), Mode::Advanced);
        let mut seen = Vec::new();
        for s in PARAMS.iter().map(|p| p.section) {
            if seen.last() != Some(&s) {
                assert!(!seen.contains(&s), "{s:?} not contiguous");
                seen.push(s);
            }
        }
        assert_eq!(seen, Section::ALL);
    }

    #[test]
    fn shown_values_survive_a_round_trip() {
        for p in PARAMS.iter().filter(|p| p.kind == Kind::Float) {
            for i in 0..=40 {
                let raw = p.min + (p.max - p.min) * f64::from(i) / 40.0;
                let shown = p.to_display(raw);
                let back = p.from_display(shown).expect(p.name);
                let again = p.to_display(back);
                assert!(
                    (again - shown).abs() < 1e-6 * shown.abs().max(1.0),
                    "{} at {raw}: {shown} {again}",
                    p.name
                );
            }
        }
    }

    #[test]
    fn factory_values_show_what_the_console_shows() {
        let shown = |name: &str| p(name).default_display();
        assert!(close(shown("hpfFrequency"), 70.0));
        assert_eq!(shown("hpfSlope"), 12.0);
        assert!(close(shown("compressorThreshold"), -19.8));
        assert!(close(shown("compressorRatio"), 2.0));
        assert!((shown("compressorAttack") - 0.7).abs() < 1e-3);
        assert!((shown("compressorRelease") - 21.0).abs() < 0.05);
        assert!((shown("compressorGain") - 1.98).abs() < 1e-9);
        assert!(close(shown("noiseGateThreshold"), -45.0));
        assert!((shown("noiseGateAttack") - 30.0).abs() < 0.01);
        assert!(close(shown("noiseGateHold"), 50.0));
        assert!((shown("noiseGateRelease") - 200.0).abs() < 0.01);
        assert!(close(shown("noiseGateRange"), -16.0));
        assert!(close(shown("noiseGateHysteresis"), 0.2));
        assert!(close(shown("deesserRatio"), 3.0));
        assert!((shown("deesserRelease") - 210.0).abs() < 0.1);
        assert!((shown("deesserFrequency") - 4816.0).abs() < 1.0);
        assert!(close(shown("eqLowGain"), 0.0));
        assert!(close(shown("eqLowShelf"), 100.0));
        assert!(close(shown("eqMidBell"), 400.0));
        assert!((shown("eqHighBell") - 10_000.0).abs() < 0.5);
        assert!((shown("eqLowQ") - 0.3).abs() < 1e-3 && (shown("eqMidQ") - 0.5).abs() < 1e-3);
        assert!((shown("aphexBBTune") - 90.0).abs() < 0.1);
        assert!((shown("aphexAETune") - 3500.0).abs() < 1.0);
        assert!(close(shown("aphexBBDrive"), 55.0));
        assert!(close(shown("channelPan"), 0.0));
        assert!(close(shown("channelDepth"), 60.0));
        assert!((shown("masterCompellorThreshold") + 19.8).abs() < 1e-9);
        assert!((shown("masterCompellorAttack") - 1.0).abs() < 1e-9);
        assert!((shown("masterCompellorRelease") - 20.3).abs() < 0.05);
        assert!((shown("reverbLowCut") - 233.0).abs() < 0.5);
        assert!((shown("reverbHighCut") - 3111.0).abs() < 1.0);
        assert!((shown("echoLowCut") - 140.0).abs() < 1e-9);
        assert!((shown("echoHighCut") - 5750.0).abs() < 1e-9);
    }

    #[test]
    fn the_console_rounding_is_applied() {
        assert!(close(p("compressorThreshold").to_display(0.366_667), -37.8));
        assert!(close(p("compressorThreshold").to_display(0.525), -28.2));
        assert!(close(p("eqLowGain").to_display(0.593_75), 2.16));
        assert!(close(p("channelPan").to_display(0.75), 50.0));
        assert!(close(p("channelPan").to_display(0.0), -100.0));
        assert_eq!(p("channelPan").from_display(-100.0), Some(0.0));
        assert_eq!(p("channelPan").from_display(50.0), Some(0.75));
        assert_eq!(p("hpfSlope").to_display(0.5), 18.0);
        assert_eq!(p("hpfSlope").to_display(0.3), 12.0);
    }

    #[test]
    fn eq_and_compressor_ranges_are_the_documented_ones() {
        assert_eq!(p("eqHighGain").display_range(), (-12.0, 12.0));
        assert_eq!(p("compressorRatio").display_range(), (1.5, 4.5));
        assert_eq!(p("deesserRatio").display_range(), (1.0, 10.0));
        assert_eq!(p("noiseGateRange").display_range(), (-100.0, 0.0));
        assert_eq!(p("masterDelaySeconds").display_range(), (0.0, 2000.0));
        assert_eq!(p("duckerDepth").display_range(), (-12.0, 0.0));
        assert_eq!(p("hpfSlope").curve.step(), Some(6.0));
        assert!(close(p("eqHighGain").from_display(40.0).expect("clamped"), 1.0));
        assert!(close(p("eqHighGain").from_display(-12.0).expect("min"), 0.0));
        assert!(close(p("compressorRatio").from_display(0.5).expect("clamped"), 0.0));
        assert_eq!(p("eqLowGain").from_display(f64::NAN), None);
    }

    #[test]
    fn range_converts_back_to_the_same_screen_value() {
        let range = p("noiseGateRange");
        for shown in [-100.0, -80.0, -29.0, -16.0, -13.0, 0.0] {
            let stored = range.from_display(shown).expect("range");
            assert!(close(range.to_display(stored), shown), "{shown}");
        }
    }

    #[test]
    fn stored_scaled_and_stepped_values() {
        let delay = p("masterDelaySeconds");
        assert!(close(delay.to_display(0.5), 500.0));
        assert!(close(delay.from_display(500.0).expect("delay"), 0.5));
        assert_eq!(delay.from_display(9999.0), Some(2.0));
        let pitch = p("pitchShiftSemitones");
        assert_eq!(pitch.to_display(7.0), 7.0);
        assert_eq!(pitch.from_display(-30.0), Some(-12.0));
        let reverb = p("reverbModel");
        assert_eq!(reverb.to_display(0.6), 4.0);
        assert!(close(reverb.from_display(2.0).expect("model"), 0.2));
        assert_eq!(reverb.display_range(), (1.0, 5.0));
        let robot = p("robotMix");
        assert!(close(robot.from_display(3.0).expect("robot"), 2.0 / 3.0));
        assert_eq!(p("distortionIntensity").to_display(0.7), 7.0);
    }

    #[test]
    fn values_are_written_and_read_as_text() {
        assert_eq!(p("compressorThreshold").format(2.0 / 3.0), "-19.8 dB");
        assert_eq!(p("eqLowGain").format(0.5), "0.0 dB");
        assert_eq!(p("eqLowGain").format(0.58), "+1.9 dB");
        assert_eq!(p("compressorRatio").format(0.408_248_3), "2.0:1");
        assert_eq!(p("hpfSlope").format(1.0 / 3.0), "12 dB/oct");
        assert_eq!(p("hpfFrequency").format(0.527_046), "70 Hz");
        assert_eq!(p("channelDepth").format(0.6), "60%");
        assert_eq!(p("noiseGateHysteresis").format(0.2), "0.20");
        assert_eq!(p("masterDelaySeconds").format(0.25), "250.0 ms");
        let ratio = p("compressorRatio");
        assert!(close(ratio.to_display(ratio.parse("2,5:1").expect("ratio")), 2.5));
        let threshold = p("compressorThreshold");
        assert!(close(threshold.to_display(threshold.parse("-20 dB").expect("db")), -19.8));
        assert!(close(p("hpfFrequency").to_display(p("hpfFrequency").parse("100 Hz").expect("hz")), 100.0));
        let high = p("eqHighBell");
        assert!((high.to_display(high.parse("10k").expect("khz")) - 10_000.0).abs() < 1.0);
        assert_eq!(p("hpfFrequency").parse("fast"), None);
    }

    #[test]
    fn writes_are_clamped_and_typed() {
        let path = [3];
        let value = |name: &str, v: ParamValue| match set(&path, p(name), v) {
            Change::PropertyChanged { path, value, .. } => {
                assert_eq!(path, vec![3]);
                value
            }
            other => panic!("{other:?}"),
        };
        assert_eq!(value("channelDepth", 1.7.into()), Value::Double(1.0));
        assert_eq!(value("channelDepth", (-0.2).into()), Value::Double(0.0));
        assert_eq!(value("channelDepth", f64::NAN.into()), Value::Double(0.6));
        assert_eq!(value("eqOn", 0.7.into()), Value::Bool(true));
        assert_eq!(value("eqOn", 0.into()), Value::Bool(false));
        assert_eq!(value("channelCurrentFxPreset", (-5).into()), Value::Int(-1));
        assert_eq!(value("channelCurrentFxPreset", 2.4.into()), Value::Int(2));
        assert_eq!(value("channelCurrentFxPreset", 9999.into()), Value::Int(255));
        assert_eq!(value("masterDelaySeconds", 5.0.into()), Value::Double(2.0));
        assert!(set_named(&path, "nope", 1.0).is_none());
        assert_eq!(set_named(&path, "eqMidGain", 0.25), Some(set(&path, p("eqMidGain"), 0.25)));
    }

    #[test]
    fn display_writes_land_on_the_stored_number() {
        let path = [1];
        assert_eq!(set_display(&path, p("eqLowGain"), 40.0), Some(set(&path, p("eqLowGain"), 1.0)));
        assert_eq!(set_display(&path, p("eqLowGain"), -6.0), Some(set(&path, p("eqLowGain"), 0.25)));
        assert_eq!(
            set_display(&path, p("compressorRatio"), 0.5),
            Some(set(&path, p("compressorRatio"), 0.0))
        );
        assert_eq!(set_display(&path, p("eqLowGain"), f64::NAN), None);
    }

    #[test]
    fn the_macros_drive_ten_parameters_like_the_console() {
        let derived = simple_derived(Simple { depth: 0.6, sparkle: 0.6, punch: 0.6 });
        let get = |name: &str| derived.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).expect(name);
        assert!(close(get("eqLowGain"), 0.575));
        assert!(close(get("eqMidGain"), 0.4625));
        assert!(close(get("aphexBBDrive"), 0.54));
        assert!(close(get("compressorThreshold"), 0.606_667));
        assert!(close(get("compressorGain"), 0.2));
        assert!(close(get("noiseGateThreshold"), 0.35));
        assert!(close(get("noiseGateRange"), (0.078_f64).sqrt()));
        let writes = simple_writes(&[0], Simple { depth: 1.0, sparkle: 0.0, punch: 0.0 });
        assert_eq!(writes.len(), 13);
        assert!(writes.contains(&set(&[0], p("eqLowGain"), 0.625)));
    }

    #[test]
    fn presets_hold_two_sets_chosen_by_microphone_type() {
        let preset = FxPreset::PodcastStudio;
        assert_eq!(
            preset_macros(preset, Some(MicrophoneType::Dynamic)),
            Some(Simple { depth: 0.75, sparkle: 0.80, punch: 0.70 })
        );
        assert_eq!(
            preset_macros(preset, Some(MicrophoneType::Nt1A)),
            Some(Simple { depth: 0.70, sparkle: 0.75, punch: 0.70 })
        );
        assert_eq!(preset_macros(preset, None), Some(Simple { depth: 0.6, sparkle: 0.6, punch: 0.6 }));
        assert_eq!(preset_macros(FxPreset::Broadcast, None), None);
        let writes = preset_writes(&[2], preset, Some(MicrophoneType::PodMic)).expect("known preset");
        assert!(matches!(
            writes.last(),
            Some(Change::PropertyChanged { name, value: Value::Int(1), .. }) if name == "channelCurrentFxPreset"
        ));
        assert!(preset_writes(&[2], FxPreset::Neutral, None).is_none());
    }

    #[test]
    fn preset_codes_round_trip() {
        for code in -10..20 {
            assert_eq!(FxPreset::from_code(code).code(), code);
        }
        assert_eq!(FxPreset::from_code(3), FxPreset::User(3));
        assert_eq!(FxPreset::from_code(-4), FxPreset::Unknown(-4));
        assert_eq!(FxPreset::from_code(1).label(), "Podcast Studio");
        assert_eq!(FxPreset::from_code(3).certainty(), Certainty::Likely);
    }

    #[test]
    fn reads_a_channel() {
        let mut node = defaults("CHANNEL", Scope::Channel);
        node.set("eqMidGain", Value::Double(0.25));
        node.set("channelCurrentFxPreset", Value::Int(2));
        node.set("compressorOn", Value::Bool(false));
        node.set("channelDepth", Value::Double(3.0));
        let ch = read_channel(&node);
        assert!(ch.missing.is_empty(), "{:?}", ch.missing);
        assert_eq!(ch.eq.mid.gain, 0.25);
        assert_eq!(ch.fx_preset, FxPreset::Broadcast);
        assert!(!ch.compressor.on);
        assert_eq!(ch.simple.depth, 1.0);
        assert!(close(ch.eq.low.frequency, 2.0 / 3.0));
        assert!(close(ch.hpf.slope, 1.0 / 3.0));
    }

    #[test]
    fn missing_properties_fall_back_to_defaults() {
        let mut node = Node::new("CHANNEL");
        node.set("hpfOn", Value::Bool(false));
        let ch = read_channel(&node);
        assert!(!ch.hpf.on);
        assert!(ch.missing.len() > 40);
        assert_eq!(ch.fx_preset, FxPreset::Modified);
        assert_eq!(ch.eq.high.gain, 0.5);
        let master = read_master(&Node::new("MASTERCHANNEL"));
        assert_eq!(master.missing.len(), 7);
        assert!(master.compellor.on && !master.delay_on);
    }

    #[test]
    fn reads_the_master() {
        let mut node = defaults("MASTERCHANNEL", Scope::Master);
        node.set("masterDelaySeconds", Value::Double(0.12));
        let m = read_master(&node);
        assert!(m.missing.is_empty());
        assert_eq!(m.delay_seconds, 0.12);
        assert_eq!(m.compellor.threshold, 0.67);
    }

    #[test]
    fn nodes_are_found_by_name_and_identity() {
        let mut root = Node::new("Rodecaster");
        root.children.push(Node::new("PHYSICALINTERFACE"));
        for _ in 0..10 {
            root.children.push(Node::new("CHANNEL"));
        }
        root.children.push(Node::new("MASTERCHANNEL"));
        root.children.push(Node::new("DUCKER"));
        for idx in [3, 0] {
            let mut fx = Node::new("EFFECTS_PARAMETERS");
            fx.set("effectsIdx", Value::Int(idx));
            root.children.push(fx);
        }
        let channels = channel_paths(&root);
        assert_eq!(channels.len(), 10);
        assert_eq!(channels[0], vec![1]);
        assert_eq!(master_path(&root), Some(vec![11]));
        assert_eq!(ducker_path(&root), Some(vec![12]));
        assert_eq!(effects_path(&root, 0), Some(vec![14]));
        assert_eq!(effects_path(&root, 3), Some(vec![13]));
        assert_eq!(effects_path(&root, 7), None);
        assert_eq!(scope_path(&root, Scope::Channel, 2), Some(vec![3]));
        assert_eq!(scope_path(&root, Scope::Effects, 3), Some(vec![13]));
    }
}
