//! Channel and master processing: the parameter table, typed reads and clamped writes.
//!
//! Every `CHANNEL` child of the root carries its own processing chain; `MASTERCHANNEL` carries
//! the Compellor and the output delay. Most values are normalized positions (0 to 1) whose
//! mapping to the units shown on the console screen is not documented. Display conversions are
//! only offered where a curve could be inferred from real state dumps, each with a
//! [`Confidence`], and none of them has been checked against the console yet (`verified`).

use opencaster_protocol::{Change, Node, Value};

/// Where a parameter lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    Channel,
    Master,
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
}

impl Section {
    /// In console order.
    pub const ALL: [Section; 11] = [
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
            Section::Compellor | Section::MasterDelay => Mode::Master,
        }
    }

    pub fn scope(self) -> Scope {
        match self.mode() {
            Mode::Master => Scope::Master,
            _ => Scope::Channel,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Section::General => "Processing",
            Section::Pan => "Pan",
            Section::Simple => "Simple",
            Section::Hpf => "High-pass filter",
            Section::NoiseGate => "Noise gate",
            Section::DeEsser => "De-esser",
            Section::Compressor => "Compressor",
            Section::Eq => "EQ",
            Section::Aphex => "APHEX",
            Section::Compellor => "Compellor",
            Section::MasterDelay => "Output delay",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Bool,
    Float,
    Int,
}

/// Unit of the display value. `Unknown` means only the raw value is meaningful.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    None,
    Percent,
    Db,
    DbPerOctave,
    Hz,
    Ms,
    Ratio,
    Unknown,
}

impl Unit {
    pub fn symbol(self) -> &'static str {
        match self {
            Unit::None | Unit::Unknown => "",
            Unit::Percent => "%",
            Unit::Db => "dB",
            Unit::DbPerOctave => "dB/oct",
            Unit::Hz => "Hz",
            Unit::Ms => "ms",
            Unit::Ratio => ":1",
        }
    }
}

/// Mapping from the raw position, normalized over `[min, max]`, to the display value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// No display conversion known.
    Unknown,
    /// The raw value is shown as is.
    Identity,
    Linear {
        min: f64,
        max: f64,
    },
    /// `display = min + (max - min) * n^(1 / skew)`, as a JUCE `NormalisableRange` with a skew.
    Skewed {
        min: f64,
        max: f64,
        skew: f64,
    },
    /// Evenly spaced positions, one per value.
    Steps(&'static [f64]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Confidence {
    None,
    Low,
    Medium,
    High,
}

/// One processing property of the state tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Param {
    pub name: &'static str,
    pub section: Section,
    pub kind: Kind,
    pub min: f64,
    pub max: f64,
    /// Value observed on channels left at factory settings, not a documented default.
    pub default: Option<f64>,
    pub unit: Unit,
    pub curve: Curve,
    pub confidence: Confidence,
    /// True once the conversion has been checked against the console screen.
    pub verified: bool,
    pub note: &'static str,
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
        ParamValue::Float(v as f64)
    }
}

impl From<i64> for ParamValue {
    fn from(v: i64) -> Self {
        ParamValue::Int(v)
    }
}

impl From<i32> for ParamValue {
    fn from(v: i32) -> Self {
        ParamValue::Int(v as i64)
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
            ParamValue::Int(i) => Value::Int(i.clamp(i32::MIN as i64, i32::MAX as i64) as i32),
        }
    }
}

const STEPS_HPF_SLOPE: &[f64] = &[6.0, 12.0, 18.0, 24.0];
const NORMALIZED: &str = "Normalized position; display curve unknown.";
const SQRT_SHAPE: &str = "Normalized position; observed values are square roots of simple fractions, so a \
     skewed range (skew 0.5) is likely, but its bounds are unknown.";

const fn flag(name: &'static str, section: Section, default: bool, note: &'static str) -> Param {
    Param {
        name,
        section,
        kind: Kind::Bool,
        min: 0.0,
        max: 1.0,
        default: Some(if default { 1.0 } else { 0.0 }),
        unit: Unit::None,
        curve: Curve::Identity,
        confidence: Confidence::High,
        verified: false,
        note,
    }
}

const fn unknown(name: &'static str, section: Section, default: f64, note: &'static str) -> Param {
    Param {
        name,
        section,
        kind: Kind::Float,
        min: 0.0,
        max: 1.0,
        default: Some(default),
        unit: Unit::Unknown,
        curve: Curve::Unknown,
        confidence: Confidence::None,
        verified: false,
        note,
    }
}

const fn known(
    name: &'static str,
    section: Section,
    default: f64,
    unit: Unit,
    curve: Curve,
    confidence: Confidence,
    note: &'static str,
) -> Param {
    Param {
        name,
        section,
        kind: Kind::Float,
        min: 0.0,
        max: 1.0,
        default: Some(default),
        unit,
        curve,
        confidence,
        verified: false,
        note,
    }
}

const PAN: Curve = Curve::Linear { min: -100.0, max: 100.0 };
const PERCENT: Curve = Curve::Linear { min: 0.0, max: 100.0 };
const EQ_GAIN: Curve = Curve::Linear { min: -20.0, max: 20.0 };
const EQ_GAIN_NOTE: &str =
    "0.5 is 0 dB with good confidence (flat channels hold exactly 0.5); the +/-20 dB span is assumed.";
const RATIO: Curve = Curve::Skewed { min: 1.0, max: 10.0, skew: 0.5 };
const RATIO_NOTE: &str = "Observed values are sqrt(1/6) and sqrt(2/9), which give 2.5:1 and 3:1 over 1:1 to \
     10:1 with skew 0.5; the 10:1 bound is assumed.";

use Section as S;

/// Every processing property, channel ones first, in console order.
pub static PARAMS: &[Param] = &[
    flag("channelAdvancedProcessing", S::General, false, "Advanced mode instead of Simple mode."),
    flag("channelBypassProcessing", S::General, false, "Bypasses the whole processing chain."),
    Param {
        name: "channelCurrentFxPreset",
        section: S::General,
        kind: Kind::Int,
        min: -1.0,
        max: 255.0,
        default: Some(-1.0),
        unit: Unit::None,
        curve: Curve::Identity,
        confidence: Confidence::Medium,
        verified: false,
        note: "Index of an FXPRESETS entry (fxPresetIdx), -1 for none. Upper bound unknown.",
    },
    flag("channelPanOn", S::Pan, true, ""),
    known(
        "channelPan",
        S::Pan,
        0.5,
        Unit::Percent,
        PAN,
        Confidence::Medium,
        "-100 is full left, 100 full right.",
    ),
    known("channelPanL", S::Pan, 0.0, Unit::Percent, PAN, Confidence::Low, "Left leg of a stereo source."),
    known("channelPanR", S::Pan, 1.0, Unit::Percent, PAN, Confidence::Low, "Right leg of a stereo source."),
    known("channelDepth", S::Simple, 0.6, Unit::Percent, PERCENT, Confidence::Low, "Shown scale assumed."),
    known("channelSparkle", S::Simple, 0.6, Unit::Percent, PERCENT, Confidence::Low, "Shown scale assumed."),
    known("channelPunch", S::Simple, 0.6, Unit::Percent, PERCENT, Confidence::Low, "Shown scale assumed."),
    flag("hpfOn", S::Hpf, true, ""),
    unknown("hpfFrequency", S::Hpf, 0.527_046, SQRT_SHAPE),
    Param {
        name: "hpfSlope",
        section: S::Hpf,
        kind: Kind::Float,
        min: 0.0,
        max: 1.0,
        default: Some(1.0 / 3.0),
        unit: Unit::DbPerOctave,
        curve: Curve::Steps(STEPS_HPF_SLOPE),
        confidence: Confidence::Low,
        verified: false,
        note: "Observed at exactly 1/3, which suggests four positions; 6 to 24 dB/oct assumed.",
    },
    flag("hpfHigherOn", S::Hpf, false, "Meaning unknown, probably a range extension."),
    flag("hpfLowerOn", S::Hpf, false, "Meaning unknown, probably a range extension."),
    flag("noiseGateOn", S::NoiseGate, true, ""),
    unknown("noiseGateThreshold", S::NoiseGate, 0.25, NORMALIZED),
    unknown("noiseGateAttack", S::NoiseGate, 0.619_28, NORMALIZED),
    unknown("noiseGateHold", S::NoiseGate, 0.0, NORMALIZED),
    unknown("noiseGateRelease", S::NoiseGate, 0.375_804, NORMALIZED),
    unknown("noiseGateRange", S::NoiseGate, 0.3, NORMALIZED),
    unknown("noiseGateHysteresis", S::NoiseGate, 0.2, NORMALIZED),
    flag("deesserOn", S::DeEsser, true, ""),
    unknown("deesserThreshold", S::DeEsser, 2.0 / 3.0, NORMALIZED),
    known("deesserRatio", S::DeEsser, 0.471_404_5, Unit::Ratio, RATIO, Confidence::Low, RATIO_NOTE),
    unknown("deesserAttack", S::DeEsser, 0.422_549, NORMALIZED),
    unknown("deesserRelease", S::DeEsser, 0.389_03, NORMALIZED),
    unknown("deesserFrequency", S::DeEsser, 0.755_929, SQRT_SHAPE),
    unknown("deesserGain", S::DeEsser, 0.0, NORMALIZED),
    flag("compressorOn", S::Compressor, true, ""),
    unknown("compressorThreshold", S::Compressor, 2.0 / 3.0, NORMALIZED),
    known("compressorRatio", S::Compressor, 0.408_248_3, Unit::Ratio, RATIO, Confidence::Low, RATIO_NOTE),
    unknown("compressorAttack", S::Compressor, 0.422_549, NORMALIZED),
    unknown("compressorRelease", S::Compressor, 0.389_03, NORMALIZED),
    unknown("compressorGain", S::Compressor, 0.222_222, "Make-up gain; display curve unknown."),
    flag("eqOn", S::Eq, true, ""),
    flag("eqLowOn", S::Eq, true, ""),
    unknown("eqLowShelf", S::Eq, 2.0 / 3.0, "Probably the low shelf frequency; display curve unknown."),
    known("eqLowGain", S::Eq, 0.5, Unit::Db, EQ_GAIN, Confidence::Low, EQ_GAIN_NOTE),
    unknown("eqLowQ", S::Eq, 0.020_202, NORMALIZED),
    flag("eqMidOn", S::Eq, true, ""),
    unknown("eqMidBell", S::Eq, 1.0 / 3.0, "Probably the mid bell frequency; display curve unknown."),
    known("eqMidGain", S::Eq, 0.5, Unit::Db, EQ_GAIN, Confidence::Low, EQ_GAIN_NOTE),
    unknown("eqMidQ", S::Eq, 0.040_404, NORMALIZED),
    flag("eqHighOn", S::Eq, true, ""),
    unknown("eqHighBell", S::Eq, 0.894_427, SQRT_SHAPE),
    known("eqHighGain", S::Eq, 0.5, Unit::Db, EQ_GAIN, Confidence::Low, EQ_GAIN_NOTE),
    unknown("eqHighQ", S::Eq, 0.020_202, NORMALIZED),
    flag("aphexOn", S::Aphex, true, ""),
    unknown("aphexBBTune", S::Aphex, 0.345_033, "Big Bottom tune; display curve unknown."),
    unknown("aphexBBDrive", S::Aphex, 0.55, "Big Bottom drive; display curve unknown."),
    unknown("aphexAETune", S::Aphex, 0.811_844, "Aural Exciter tune; display curve unknown."),
    unknown("aphexAEMix", S::Aphex, 0.55, "Aural Exciter mix; display curve unknown."),
    flag("masterCompellorOn", S::Compellor, true, ""),
    unknown("masterCompellorThreshold", S::Compellor, 0.67, NORMALIZED),
    unknown("masterCompellorAttack", S::Compellor, 0.5, NORMALIZED),
    unknown("masterCompellorRelease", S::Compellor, 0.38, NORMALIZED),
    unknown("masterCompellorGain", S::Compellor, 0.22, NORMALIZED),
    flag("masterDelayOn", S::MasterDelay, false, ""),
    known(
        "masterDelaySeconds",
        S::MasterDelay,
        0.0,
        Unit::Ms,
        Curve::Linear { min: 0.0, max: 1000.0 },
        Confidence::Medium,
        "The name says seconds, shown here in milliseconds; the 1 s upper bound is assumed.",
    ),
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

impl Param {
    pub fn scope(&self) -> Scope {
        self.section.scope()
    }

    pub fn has_display(&self) -> bool {
        !matches!(self.curve, Curve::Unknown)
    }

    pub fn default_value(&self) -> Option<ParamValue> {
        self.default.map(|d| self.coerce(ParamValue::Float(d)))
    }

    /// Clamps to the range and converts to the stored kind.
    pub fn coerce(&self, value: ParamValue) -> ParamValue {
        match self.kind {
            Kind::Bool => ParamValue::Bool(value.as_bool()),
            Kind::Int => {
                let v = value.as_f64();
                let v = if v.is_nan() { self.default.unwrap_or(self.min) } else { v };
                ParamValue::Int(v.round().clamp(self.min, self.max) as i64)
            }
            Kind::Float => ParamValue::Float(self.clamp(value.as_f64())),
        }
    }

    pub fn clamp(&self, raw: f64) -> f64 {
        if raw.is_nan() { self.default.unwrap_or(self.min) } else { raw.clamp(self.min, self.max) }
    }

    fn normalize(&self, raw: f64) -> f64 {
        let span = self.max - self.min;
        if span <= 0.0 { 0.0 } else { (self.clamp(raw) - self.min) / span }
    }

    fn denormalize(&self, n: f64) -> f64 {
        self.clamp(self.min + n.clamp(0.0, 1.0) * (self.max - self.min))
    }

    /// Display value for a raw value, if the curve is known.
    pub fn to_display(&self, raw: f64) -> Option<f64> {
        let n = self.normalize(raw);
        match self.curve {
            Curve::Unknown => None,
            Curve::Identity => Some(self.clamp(raw)),
            Curve::Linear { min, max } => Some(min + (max - min) * n),
            Curve::Skewed { min, max, skew } => Some(min + (max - min) * n.powf(1.0 / skew)),
            Curve::Steps(steps) => {
                let last = steps.len().checked_sub(1)?;
                let index = (n * last as f64).round() as usize;
                steps.get(index.min(last)).copied()
            }
        }
    }

    /// Raw value for a display value, clamped, if the curve is known.
    pub fn from_display(&self, display: f64) -> Option<f64> {
        if display.is_nan() {
            return None;
        }
        match self.curve {
            Curve::Unknown => None,
            Curve::Identity => Some(self.clamp(display)),
            Curve::Linear { min, max } => {
                let span = max - min;
                (span != 0.0).then(|| self.denormalize((display - min) / span))
            }
            Curve::Skewed { min, max, skew } => {
                let span = max - min;
                (span != 0.0).then(|| self.denormalize(((display - min) / span).clamp(0.0, 1.0).powf(skew)))
            }
            Curve::Steps(steps) => {
                let last = steps.len().checked_sub(1)?;
                let index = steps
                    .iter()
                    .enumerate()
                    .min_by(|a, b| (a.1 - display).abs().total_cmp(&(b.1 - display).abs()))?
                    .0;
                Some(if last == 0 { self.min } else { self.denormalize(index as f64 / last as f64) })
            }
        }
    }

    /// The stored value of this parameter in a `CHANNEL` or `MASTERCHANNEL` node.
    pub fn read(&self, node: &Node) -> Option<ParamValue> {
        let value = node.prop(self.name)?;
        Some(match self.kind {
            Kind::Bool => ParamValue::Bool(value.as_bool()?),
            Kind::Int => ParamValue::Int(value.as_i64()?),
            Kind::Float => ParamValue::Float(value.as_f64()?),
        })
    }

    /// Display value read from a node, if present and the curve is known.
    pub fn read_display(&self, node: &Node) -> Option<f64> {
        self.to_display(self.read(node)?.as_f64())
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

/// Write of a display value; `None` when the parameter has no known curve.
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Simple {
    pub depth: f64,
    pub sparkle: f64,
    pub punch: f64,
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

/// Raw processing values of one channel. Missing properties take the table default.
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelProcessing {
    pub advanced: bool,
    pub bypass: bool,
    /// `fxPresetIdx` of the active preset, -1 for none.
    pub fx_preset: i64,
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

/// Raw processing values of `MASTERCHANNEL`. Missing properties take the table default.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterProcessing {
    pub compellor: Compellor,
    pub delay_on: bool,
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
                p.default_value().unwrap_or(ParamValue::Float(p.min))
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
        fx_preset: r.i("channelCurrentFxPreset"),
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
            node.set(p.name, p.default_value().expect(p.name).to_value());
        }
        node
    }

    #[test]
    fn table_is_consistent() {
        let mut names = HashSet::new();
        for p in PARAMS {
            assert!(names.insert(p.name), "duplicate {}", p.name);
            assert!(p.min < p.max, "{}", p.name);
            assert!(!p.verified, "{} marked verified", p.name);
            let d = p.default.expect(p.name);
            assert!((p.min..=p.max).contains(&d), "{}", p.name);
            assert_eq!(p.has_display(), p.unit != Unit::Unknown, "{}", p.name);
            if p.curve == Curve::Unknown {
                assert_eq!(p.confidence, Confidence::None, "{}", p.name);
            }
            if p.kind == Kind::Bool {
                assert_eq!(p.curve, Curve::Identity, "{}", p.name);
            }
            let prefix_ok = match p.scope() {
                Scope::Master => p.name.starts_with("master"),
                Scope::Channel => !p.name.starts_with("master"),
            };
            assert!(prefix_ok, "{}", p.name);
        }
        assert_eq!(scope_params(Scope::Channel).count(), 53);
        assert_eq!(scope_params(Scope::Master).count(), 7);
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
        assert_eq!(p("masterCompellorGain").section, Section::Compellor);
        assert_eq!(p("eqMidQ").section, Section::Eq);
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
    fn display_round_trips() {
        for p in PARAMS.iter().filter(|p| p.kind == Kind::Float && p.has_display()) {
            for i in 0..=20 {
                let raw = p.min + (p.max - p.min) * i as f64 / 20.0;
                let shown = p.to_display(raw).expect(p.name);
                let back = p.from_display(shown).expect(p.name);
                if let Curve::Steps(_) = p.curve {
                    assert!(close(p.to_display(back).expect(p.name), shown), "{} at {raw}", p.name);
                } else {
                    assert!(close(back, raw), "{} at {raw}: {back}", p.name);
                }
            }
        }
    }

    #[test]
    fn inferred_values_match_the_dump() {
        assert!(close(p("eqHighGain").to_display(0.5).expect("gain"), 0.0));
        assert!(close(p("eqHighGain").to_display(0.5875).expect("gain"), 3.5));
        assert!(close(p("compressorRatio").to_display(0.408_248_3).expect("ratio"), 2.5));
        assert!(close(p("deesserRatio").to_display(0.471_404_5).expect("ratio"), 3.0));
        assert_eq!(p("hpfSlope").to_display(1.0 / 3.0), Some(12.0));
        assert_eq!(p("hpfSlope").from_display(13.0), Some(1.0 / 3.0));
        assert!(close(p("channelPan").to_display(0.5).expect("pan"), 0.0));
        assert!(close(p("masterDelaySeconds").to_display(0.25).expect("delay"), 250.0));
        assert_eq!(p("compressorAttack").to_display(0.4), None);
        assert_eq!(p("compressorAttack").from_display(10.0), None);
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
        assert_eq!(
            set(&path, p("hpfOn"), false),
            Change::PropertyChanged { path: vec![3], name: "hpfOn".into(), value: Value::Bool(false) }
        );
        assert!(set_named(&path, "nope", 1.0).is_none());
        assert_eq!(set_named(&path, "eqMidGain", 0.25), Some(set(&path, p("eqMidGain"), 0.25)));
    }

    #[test]
    fn display_writes() {
        let path = [1];
        assert_eq!(set_display(&path, p("eqLowGain"), 40.0), Some(set(&path, p("eqLowGain"), 1.0)));
        assert_eq!(set_display(&path, p("eqLowGain"), -10.0), Some(set(&path, p("eqLowGain"), 0.25)));
        assert_eq!(
            set_display(&path, p("compressorRatio"), 0.5),
            Some(set(&path, p("compressorRatio"), 0.0))
        );
        assert_eq!(set_display(&path, p("noiseGateRange"), 3.0), None);
        assert_eq!(set_display(&path, p("eqLowGain"), f64::NAN), None);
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
        assert_eq!(ch.fx_preset, 2);
        assert!(!ch.compressor.on);
        assert_eq!(ch.simple.depth, 1.0);
        assert_eq!(ch.eq.low.frequency, 2.0 / 3.0);
        assert!(close(ch.hpf.slope, 1.0 / 3.0));
    }

    #[test]
    fn missing_properties_fall_back_to_defaults() {
        let mut node = Node::new("CHANNEL");
        node.set("hpfOn", Value::Bool(false));
        let ch = read_channel(&node);
        assert!(!ch.hpf.on);
        assert_eq!(ch.missing.len(), 52);
        assert_eq!(ch.fx_preset, -1);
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
    fn paths_locate_channels_and_master() {
        let mut root = Node::new("Rodecaster");
        root.children.push(Node::new("PHYSICALINTERFACE"));
        for _ in 0..10 {
            root.children.push(Node::new("CHANNEL"));
        }
        root.children.push(Node::new("MASTERCHANNEL"));
        let channels = channel_paths(&root);
        assert_eq!(channels.len(), 10);
        assert_eq!(channels[0], vec![1]);
        assert_eq!(master_path(&root), Some(vec![11]));
    }
}
