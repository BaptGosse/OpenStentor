//! Input sources (`INPUTSOURCE`) and the writes that set them up.
//!
//! The console has 30 input sources, identified by `inputId` (0 to 29, see [`Source`]). Each
//! `CHANNEL`, in fader order, plays one of them through `channelInputSource` (`-1` when it plays
//! nothing). Preamp settings live on the source, not on the channel. Inputs are always located
//! by `inputId`, never by position among the root's children.

use openstentor_i18n::{tr, tr_noop};
use std::ops::RangeInclusive;

use openstentor_protocol::{Change, Node, Value};

use crate::codes::{Certainty, Coded, coded_enum};
use crate::controls::Strip;
use crate::guard::{Plan, Risk};
use crate::layout::Layout;

/// Number of input sources.
pub const INPUT_SOURCES: i64 = 30;

/// Combo inputs (XLR and jack) on the rear panel of a Pro II, ids `0..COMBO_INPUTS`.
pub const COMBO_INPUTS: i64 = 4;

/// Value of `channelInputSource` for a channel that plays no source.
pub const NO_SOURCE: i64 = -1;

/// Microphone preamp gain range, in dB, one step per integer. The upper bound is the published
/// preamp range.
pub const MICROPHONE_GAIN_DB: RangeInclusive<i32> = 0..=76;

/// Range of `inputDigitalGain` seen on a console, in dB. The limits themselves are not known.
pub const DIGITAL_GAIN_OBSERVED_DB: RangeInclusive<i32> = -12..=25;

/// Gain the console sets on the instrument input when the type becomes Instrument.
pub const INSTRUMENT_GAIN_DB: i32 = 20;

/// A gain increase of at least this many dB is announced as a [`Risk`].
pub const GAIN_CONFIRM_DB: i32 = 6;

/// `inputPower` and `inputType` of a source without preamp.
pub const NOT_APPLICABLE: i64 = -1;

coded_enum! {
    /// `inputMicrophoneType`: the setting the user chooses. `inputType` follows from it.
    pub enum MicrophoneType {
        0 => LineIn, tr_noop!("Line in"), Confirmed;
        1 => Instrument, tr_noop!("Instrument"), Confirmed;
        2 => Dynamic, tr_noop!("Dynamic"), Confirmed;
        3 => Condenser, tr_noop!("Condenser"), Confirmed;
        4 => PodMic, "PodMic", Confirmed;
        5 => Broadcaster, "Broadcaster", Confirmed;
        6 => Procaster, "Procaster", Confirmed;
        7 => Nt1, "NT1", Confirmed;
        8 => Nt1A, "NT1-A", Confirmed;
        9 => Re20, "RE20", Confirmed;
        10 => Sm7b, "SM7B", Confirmed;
        /// Set by the console for a paired transmitter, never offered.
        11 => Wireless, tr_noop!("Wireless"), Confirmed;
    }
}

impl MicrophoneType {
    /// The types the user may choose, in menu order.
    pub const OFFERED: [MicrophoneType; 11] = [
        MicrophoneType::LineIn,
        MicrophoneType::Instrument,
        MicrophoneType::Dynamic,
        MicrophoneType::Condenser,
        MicrophoneType::PodMic,
        MicrophoneType::Broadcaster,
        MicrophoneType::Procaster,
        MicrophoneType::Nt1,
        MicrophoneType::Nt1A,
        MicrophoneType::Re20,
        MicrophoneType::Sm7b,
    ];

    /// Preamp gain the console applies when this type is chosen (confirmed). Line in leaves the
    /// gain alone and Instrument uses [`INSTRUMENT_GAIN_DB`] on its own gain.
    pub fn preset_gain_db(self) -> Option<i32> {
        match self {
            MicrophoneType::Dynamic => Some(45),
            MicrophoneType::Condenser => Some(25),
            MicrophoneType::PodMic => Some(50),
            MicrophoneType::Broadcaster => Some(27),
            MicrophoneType::Procaster => Some(50),
            MicrophoneType::Nt1 => Some(30),
            MicrophoneType::Nt1A => Some(31),
            MicrophoneType::Re20 => Some(51),
            MicrophoneType::Sm7b => Some(55),
            _ => None,
        }
    }

    /// Condenser microphones need phantom power, and use the second set of depth, sparkle and
    /// punch of an effect preset.
    pub fn is_condenser(self) -> bool {
        matches!(
            self,
            MicrophoneType::Condenser
                | MicrophoneType::Broadcaster
                | MicrophoneType::Nt1
                | MicrophoneType::Nt1A
        )
    }

    /// Whether the user may choose it.
    pub fn is_offered(self) -> bool {
        Self::OFFERED.contains(&self)
    }
}

coded_enum! {
    /// `inputType`: the signal path the console derived from the microphone type. Never written.
    pub enum SignalPath {
        -1 => None, tr_noop!("No preamp"), Confirmed;
        0 => Microphone, tr_noop!("Microphone"), Confirmed;
        1 => Instrument, tr_noop!("Instrument"), Confirmed;
        2 => Line, tr_noop!("Line"), Confirmed;
        3 => Wireless, tr_noop!("Wireless"), Confirmed;
    }
}

coded_enum! {
    /// `inputPower`: 48 V phantom power.
    pub enum Phantom {
        -1 => Unavailable, tr_noop!("Not available"), Confirmed;
        0 => Off, tr_noop!("Off"), Confirmed;
        1 => On, "48 V", Confirmed;
    }
}

coded_enum! {
    /// `txGainAssist` of a wireless transmitter.
    pub enum GainAssist {
        0 => Auto, tr_noop!("Auto"), Decoded;
        1 => Dynamic, tr_noop!("Dynamic"), Decoded;
        2 => Off, tr_noop!("Off"), Decoded;
    }
}

coded_enum! {
    /// `txDeviceType`: the model of a paired wireless transmitter.
    pub enum TransmitterModel {
        -1 => None, tr_noop!("None"), Confirmed;
        0 => WirelessGoII, "Wireless GO II", Likely;
        1 => WirelessPro, "Wireless PRO", Likely;
        2 => WirelessMe, "Wireless ME", Likely;
        3 => InterviewPro, "Interview PRO", Likely;
        4 => WirelessGo, "Wireless GO", Likely;
    }
}

/// What an input id is. Ids 0 to 3 are the combo inputs; the others follow the table of
/// `docs/protocol/values.md`, section 2.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// No source on the channel (`-1`).
    None,
    /// Combo input 1 to 4, stored as 0 to 3. On a Duo, input 2 is the headset input.
    Combo(u8),
    /// Stereo pair of inputs 1+2, 2+3 or 3+4, stored as 4 to 6 (first input 1 to 3). Only the
    /// first is valid on a Duo.
    Pair(u8),
    /// USB 1 main (System when virtual devices are on).
    Usb1,
    Usb1Chat,
    Usb2,
    Bluetooth,
    Pads,
    /// Virtual devices: Game, Music, A, B (1 to 4, ids 12 to 15).
    Virtual(u8),
    /// CallMe 1 to 3, stored as 16 to 18.
    CallMe(u8),
    /// Wireless transmitter 1 or 2, stored as 19 and 20.
    Wireless(u8),
    /// Channel 1 to 9 of a paired RØDECaster Video, stored as 21 to 29.
    Video(u8),
    Unknown(i64),
}

impl Source {
    pub fn from_id(id: i64) -> Source {
        match id {
            NO_SOURCE => Source::None,
            0..=3 => Source::Combo(id as u8 + 1),
            4..=6 => Source::Pair(id as u8 - 3),
            7 => Source::Usb1,
            8 => Source::Usb1Chat,
            9 => Source::Usb2,
            10 => Source::Bluetooth,
            11 => Source::Pads,
            12..=15 => Source::Virtual(id as u8 - 11),
            16..=18 => Source::CallMe(id as u8 - 15),
            19 | 20 => Source::Wireless(id as u8 - 18),
            21..=29 => Source::Video(id as u8 - 20),
            other => Source::Unknown(other),
        }
    }

    pub fn id(self) -> i64 {
        match self {
            Source::None => NO_SOURCE,
            Source::Combo(n) => i64::from(n) - 1,
            Source::Pair(n) => i64::from(n) + 3,
            Source::Usb1 => 7,
            Source::Usb1Chat => 8,
            Source::Usb2 => 9,
            Source::Bluetooth => 10,
            Source::Pads => 11,
            Source::Virtual(n) => i64::from(n) + 11,
            Source::CallMe(n) => i64::from(n) + 15,
            Source::Wireless(n) => i64::from(n) + 18,
            Source::Video(n) => i64::from(n) + 20,
            Source::Unknown(id) => id,
        }
    }

    pub fn certainty(self) -> Certainty {
        match self {
            Source::Virtual(3 | 4) | Source::Video(_) => Certainty::Decoded,
            Source::Unknown(_) => Certainty::Unknown,
            _ => Certainty::Confirmed,
        }
    }

    /// Whether the source is a combo input or a pair of them.
    pub fn is_microphone_input(self) -> bool {
        matches!(self, Source::Combo(_) | Source::Pair(_))
    }

    /// Name on the console's screen.
    pub fn name(self) -> String {
        match self {
            Source::None => "None".into(),
            Source::Combo(n) => format!("Input {n}"),
            Source::Pair(n) => format!("Inputs {n}+{}", n + 1),
            Source::Usb1 => "USB 1".into(),
            Source::Usb1Chat => "USB 1 chat".into(),
            Source::Usb2 => "USB 2".into(),
            Source::Bluetooth => "Bluetooth".into(),
            Source::Pads => "Sound pads".into(),
            Source::Virtual(1) => "Game".into(),
            Source::Virtual(2) => "Music".into(),
            Source::Virtual(3) => "Virtual A".into(),
            Source::Virtual(4) => "Virtual B".into(),
            Source::Virtual(n) => format!("Virtual {n}"),
            Source::CallMe(n) => format!("CallMe {n}"),
            Source::Wireless(n) => format!("Wireless {n}"),
            Source::Video(n) => format!("Video channel {n}"),
            Source::Unknown(id) => format!("Source {}", id + 1),
        }
    }

    /// [`Source::name`] in the language in force, for the screen. The names of the virtual
    /// channels (Game, Music, Virtual A and B) are the console's own and stay as they are.
    pub fn shown(self) -> String {
        match self {
            Source::None => tr!("None"),
            Source::Combo(n) => tr!("Input {number}", number = n),
            Source::Pair(n) => tr!("Inputs {first}+{second}", first = n, second = n + 1),
            Source::Usb1 => tr!("USB 1"),
            Source::Usb1Chat => tr!("USB 1 chat"),
            Source::Usb2 => tr!("USB 2"),
            Source::Bluetooth => tr!("Bluetooth"),
            Source::Pads => tr!("Sound pads"),
            Source::Wireless(n) => tr!("Wireless {number}", number = n),
            Source::Video(n) => tr!("Video channel {number}", number = n),
            Source::Unknown(id) => tr!("Source {number}", number = id + 1),
            other => other.name(),
        }
    }

    /// [`Source::shown`], with the headset input of a Duo named as such.
    pub fn shown_on(self, layout: &Layout) -> String {
        match self {
            Source::Combo(2) if layout.model == crate::layout::Model::Duo => tr!("Headset"),
            other => other.shown(),
        }
    }

    /// [`Source::name`], with the headset input of a Duo named as such.
    pub fn name_on(self, layout: &Layout) -> String {
        match self {
            Source::Combo(2) if layout.model == crate::layout::Model::Duo => "Headset".into(),
            other => other.name(),
        }
    }

    /// Whether the console of `layout` has this source: a Duo has two combo inputs and only the
    /// first stereo pair.
    pub fn exists_on(self, layout: &Layout) -> bool {
        match self {
            Source::Combo(n) => usize::from(n) <= layout.combo_inputs,
            Source::Pair(n) => usize::from(n) < layout.combo_inputs,
            Source::Unknown(_) => false,
            _ => true,
        }
    }
}

/// A human name for an input id, and how sure the mapping is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLabel {
    pub text: String,
    pub certainty: Certainty,
}

/// Name of an input id, from the id alone.
pub fn source_label(id: i64) -> SourceLabel {
    let source = Source::from_id(id);
    SourceLabel { text: source.name(), certainty: source.certainty() }
}

/// The name of an input id in the language in force, for the screen.
pub fn source_shown(id: i64) -> String {
    Source::from_id(id).shown()
}

/// A typed view of one `INPUTSOURCE` node. Missing properties are `None`.
#[derive(Clone, PartialEq)]
pub struct Input {
    pub path: Vec<usize>,
    pub id: i64,
    /// `inputColour` as `0xAARRGGBB`.
    pub colour: Option<u32>,
    pub digital_gain: Option<i64>,
    pub instrument_gain: Option<i64>,
    pub microphone_gain: Option<i64>,
    pub power: Option<Phantom>,
    pub signal_path: Option<SignalPath>,
    pub phase_flip: Option<bool>,
    pub microphone_type: Option<MicrophoneType>,
    /// Serial number of a paired wireless transmitter. Sensitive: hidden from `Debug`.
    pub wireless_serial: Option<String>,
    pub sip_call_slot: Option<i64>,
    /// `inputRcvAudioSourceType`: audio source of a paired video unit. Codes unknown.
    pub receiver_source_type: Option<i64>,
}

impl std::fmt::Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let serial = self.wireless_serial.as_deref().map(|s| if s.is_empty() { "" } else { "<hidden>" });
        f.debug_struct("Input")
            .field("path", &self.path)
            .field("id", &self.id)
            .field("colour", &self.colour.map(format_colour))
            .field("digital_gain", &self.digital_gain)
            .field("instrument_gain", &self.instrument_gain)
            .field("microphone_gain", &self.microphone_gain)
            .field("power", &self.power)
            .field("signal_path", &self.signal_path)
            .field("phase_flip", &self.phase_flip)
            .field("microphone_type", &self.microphone_type)
            .field("wireless_serial", &serial)
            .field("sip_call_slot", &self.sip_call_slot)
            .field("receiver_source_type", &self.receiver_source_type)
            .finish()
    }
}

impl Input {
    /// Parses an `INPUTSOURCE` node found at `path`. `None` if it is not one or has no `inputId`.
    pub fn from_node(path: Vec<usize>, node: &Node) -> Option<Input> {
        if node.name != "INPUTSOURCE" {
            return None;
        }
        let int = |key: &str| node.prop(key).and_then(Value::as_i64);
        Some(Input {
            path,
            id: int("inputId")?,
            colour: node.prop("inputColour").and_then(Value::as_str).and_then(parse_colour),
            digital_gain: int("inputDigitalGain"),
            instrument_gain: int("inputInstrumentGain"),
            microphone_gain: int("inputMicrophoneGain"),
            power: Phantom::read(node, "inputPower"),
            signal_path: SignalPath::read(node, "inputType"),
            phase_flip: node.prop("inputPhaseFlip").and_then(Value::as_bool),
            microphone_type: MicrophoneType::read(node, "inputMicrophoneType"),
            wireless_serial: node.prop("inputWirelessSN").and_then(Value::as_str).map(str::to_string),
            sip_call_slot: int("inputSipCallSlot"),
            receiver_source_type: int("inputRcvAudioSourceType"),
        })
    }

    pub fn source(&self) -> Source {
        Source::from_id(self.id)
    }

    pub fn is_combo(&self) -> bool {
        matches!(self.source(), Source::Combo(_))
    }

    /// Whether the source has phantom power at all (`inputPower` present and not `-1`).
    pub fn phantom_available(&self) -> bool {
        matches!(self.power, Some(p) if p != Phantom::Unavailable)
    }

    pub fn phantom_on(&self) -> bool {
        self.power == Some(Phantom::On)
    }

    /// Whether the source has a preamp (`inputType` present and not `-1`).
    pub fn has_preamp(&self) -> bool {
        matches!(self.signal_path, Some(p) if p != SignalPath::None)
    }

    /// Call slot (0 to 2) of a call source.
    pub fn call_slot(&self) -> Option<i64> {
        self.sip_call_slot.filter(|s| *s >= 0)
    }

    pub fn label(&self) -> SourceLabel {
        source_label(self.id)
    }
}

/// Parses `"AARRGGBB"` (case-insensitive) into `0xAARRGGBB`.
pub fn parse_colour(text: &str) -> Option<u32> {
    let text = text.trim();
    if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

/// Formats `0xAARRGGBB` like the console: eight lowercase hex digits.
pub fn format_colour(argb: u32) -> String {
    format!("{argb:08x}")
}

/// Every input source of the tree, in tree order.
pub fn inputs(tree: &Node) -> Vec<Input> {
    tree.children_named("INPUTSOURCE").filter_map(|(i, node)| Input::from_node(vec![i], node)).collect()
}

/// Path of the `INPUTSOURCE` whose `inputId` is `id`.
pub fn input_path(tree: &Node, id: i64) -> Option<Vec<usize>> {
    tree.children_named("INPUTSOURCE")
        .find(|(_, node)| node.prop("inputId").and_then(Value::as_i64) == Some(id))
        .map(|(i, _)| vec![i])
}

pub fn input(tree: &Node, id: i64) -> Option<Input> {
    let path = input_path(tree, id)?;
    Input::from_node(path.clone(), tree.at(&path)?)
}

/// Path of the `CHANNEL` at fader position `channel` (0-based).
pub fn channel_path(tree: &Node, channel: usize) -> Option<Vec<usize>> {
    tree.children_named("CHANNEL").nth(channel).map(|(i, _)| vec![i])
}

/// `channelInputSource` of the channel at `channel`, `None` if it plays nothing.
pub fn channel_source(tree: &Node, channel: usize) -> Option<i64> {
    let path = channel_path(tree, channel)?;
    tree.at(&path)?.prop("channelInputSource")?.as_i64().filter(|s| *s != NO_SOURCE)
}

/// Path of the input source played by the channel at `channel`.
pub fn channel_input_path(tree: &Node, channel: usize) -> Option<Vec<usize>> {
    input_path(tree, channel_source(tree, channel)?)
}

/// Path of the input source played by a fader strip.
pub fn strip_input_path(tree: &Node, strip: &Strip) -> Option<Vec<usize>> {
    input_path(tree, strip.source.filter(|s| *s != NO_SOURCE)?)
}

fn write(path: Vec<usize>, name: &str, value: Value) -> Change {
    Change::PropertyChanged { path, name: name.into(), value }
}

fn clamp_gain(db: i32) -> i32 {
    db.clamp(*MICROPHONE_GAIN_DB.start(), *MICROPHONE_GAIN_DB.end())
}

/// Sets the microphone gain, clamped to [`MICROPHONE_GAIN_DB`]. `None` if the input does not
/// exist or has no preamp.
pub fn microphone_gain_write(tree: &Node, id: i64, db: i32) -> Option<Change> {
    let input = input(tree, id).filter(Input::has_preamp)?;
    Some(write(input.path, "inputMicrophoneGain", Value::Int(clamp_gain(db))))
}

fn gain_risk(id: i64, from: Option<i64>, to: i64) -> Option<Risk> {
    let from = from?;
    (to - from >= i64::from(GAIN_CONFIRM_DB)).then_some(Risk::GainIncrease {
        input: id,
        from_db: from,
        to_db: to,
    })
}

/// [`microphone_gain_write`], announcing a [`Risk::GainIncrease`] when the gain rises by
/// [`GAIN_CONFIRM_DB`] or more.
pub fn microphone_gain_plan(tree: &Node, id: i64, db: i32) -> Option<Plan> {
    let change = microphone_gain_write(tree, id, db)?;
    let from = input(tree, id)?.microphone_gain;
    let risks = gain_risk(id, from, i64::from(clamp_gain(db))).into_iter().collect();
    Some(Plan { changes: vec![change], risks })
}

/// Moves the microphone gain by `delta_db` from its current value (keyboard and wheel).
/// `None` if the gain is unknown or would not change.
pub fn nudge_microphone_gain(tree: &Node, id: i64, delta_db: i32) -> Option<Change> {
    let current = input(tree, id).filter(Input::has_preamp)?.microphone_gain?;
    let low = i64::from(*MICROPHONE_GAIN_DB.start());
    let high = i64::from(*MICROPHONE_GAIN_DB.end());
    let target = current.saturating_add(i64::from(delta_db)).clamp(low, high);
    if target == current {
        return None;
    }
    microphone_gain_write(tree, id, i32::try_from(target).ok()?)
}

/// Sets the level of a line or digital source (USB, Bluetooth, chat), in dB. The limits are not
/// known: the value is kept within what was observed ([`DIGITAL_GAIN_OBSERVED_DB`]).
pub fn digital_gain_write(tree: &Node, id: i64, db: i32) -> Option<Change> {
    let input = input(tree, id).filter(|i| i.digital_gain.is_some())?;
    let db = db.clamp(*DIGITAL_GAIN_OBSERVED_DB.start(), *DIGITAL_GAIN_OBSERVED_DB.end());
    Some(write(input.path, "inputDigitalGain", Value::Int(db)))
}

/// Turns phantom power on or off. `None` if the input does not exist or has no phantom power.
pub fn phantom_power_write(tree: &Node, id: i64, on: bool) -> Option<Change> {
    let input = input(tree, id).filter(Input::phantom_available)?;
    let power = if on { Phantom::On } else { Phantom::Off };
    Some(write(input.path, "inputPower", power.value()))
}

/// [`phantom_power_write`], announcing [`Risk::PhantomPowerOn`] when it goes from off to on.
pub fn phantom_power_plan(tree: &Node, id: i64, on: bool) -> Option<Plan> {
    let change = phantom_power_write(tree, id, on)?;
    let was_on = input(tree, id)?.phantom_on();
    let risks = if on && !was_on { vec![Risk::PhantomPowerOn { input: id }] } else { Vec::new() };
    Some(Plan { changes: vec![change], risks })
}

pub fn phase_flip_write(tree: &Node, id: i64, flipped: bool) -> Option<Change> {
    let input = input(tree, id)?;
    Some(write(input.path, "inputPhaseFlip", Value::Bool(flipped)))
}

/// Chooses the microphone type, then writes the gain the console applies with it: the console
/// changes the gain on its own, so the gain is written after the type to keep both sides equal.
///
/// Line in leaves the gain alone, Instrument sets the instrument gain to [`INSTRUMENT_GAIN_DB`].
/// On a Duo the type also sets the phantom power; the plan announces it for condenser types. A
/// large gain increase is announced too. `None` for the wireless type (set by the console), a
/// missing input or a source without preamp.
pub fn microphone_type_plan(tree: &Node, id: i64, microphone_type: MicrophoneType) -> Option<Plan> {
    if microphone_type == MicrophoneType::Wireless || matches!(microphone_type, MicrophoneType::Unknown(_)) {
        return None;
    }
    let input = input(tree, id).filter(Input::has_preamp)?;
    let mut changes = vec![write(input.path.clone(), "inputMicrophoneType", microphone_type.value())];
    let mut risks = Vec::new();
    if let Some(gain) = microphone_type.preset_gain_db() {
        changes.push(write(input.path.clone(), "inputMicrophoneGain", Value::Int(gain)));
        risks.extend(gain_risk(id, input.microphone_gain, i64::from(gain)));
    }
    if microphone_type == MicrophoneType::Instrument {
        changes.push(write(input.path.clone(), "inputInstrumentGain", Value::Int(INSTRUMENT_GAIN_DB)));
    }
    if Layout::of(tree).model.type_sets_phantom() && microphone_type.is_condenser() && !input.phantom_on() {
        risks.push(Risk::PhantomPowerOn { input: id });
    }
    Some(Plan { changes, risks })
}

/// What has to be said before `changes` are sent to the console as it is in `tree`: 48 V that goes
/// on, and a gain that ends [`GAIN_CONFIRM_DB`] or more above what it is. For writes that were
/// kept, such as the steps of a history, and so were made for another moment.
pub fn risks_of(tree: &Node, changes: &[Change]) -> Vec<Risk> {
    let last = |path: &[usize], property: &str| {
        changes.iter().rev().find_map(|c| match c {
            Change::PropertyChanged { path: p, name, value } if p == path && name == property => {
                value.as_i64()
            }
            _ => None,
        })
    };
    let by_type = Layout::of(tree).model.type_sets_phantom();
    let mut risks = Vec::new();
    for input in inputs(tree) {
        let condenser = || {
            last(&input.path, "inputMicrophoneType")
                .is_some_and(|code| MicrophoneType::from_code(code).is_condenser())
        };
        let power = match last(&input.path, "inputPower") {
            Some(power) => power == 1,
            None => by_type && condenser(),
        };
        if power && !input.phantom_on() {
            risks.push(Risk::PhantomPowerOn { input: input.id });
        }
        for (property, now) in [
            ("inputMicrophoneGain", input.microphone_gain),
            ("inputInstrumentGain", input.instrument_gain),
            ("inputDigitalGain", input.digital_gain),
        ] {
            risks.extend(last(&input.path, property).and_then(|to| gain_risk(input.id, now, to)));
        }
    }
    risks
}

/// Sets the input colour from `0xAARRGGBB`.
pub fn colour_write(tree: &Node, id: i64, argb: u32) -> Option<Change> {
    let input = input(tree, id)?;
    Some(write(input.path, "inputColour", Value::String(format_colour(argb))))
}

/// Makes the channel at `channel` play input `source`, or nothing with `None`.
/// `None` if the channel does not exist or no input has that id.
pub fn channel_source_write(tree: &Node, channel: usize, source: Option<i64>) -> Option<Change> {
    let path = channel_path(tree, channel)?;
    let value = match source {
        Some(id) => {
            input_path(tree, id)?;
            i32::try_from(id).ok()?
        }
        None => NO_SOURCE as i32,
    };
    Some(write(path, "channelInputSource", Value::Int(value)))
}

/// Links two neighbouring channels into one stereo pair:
/// `-1` on both channels, then the pair's id on the lower one. `pair` is the id of a
/// [`Source::Pair`]. `None` if the channels or the pair do not exist.
pub fn pair_channels_writes(tree: &Node, lower_channel: usize, pair: i64) -> Option<Vec<Change>> {
    if !matches!(Source::from_id(pair), Source::Pair(_)) {
        return None;
    }
    Some(vec![
        channel_source_write(tree, lower_channel, None)?,
        channel_source_write(tree, lower_channel + 1, None)?,
        channel_source_write(tree, lower_channel, Some(pair))?,
    ])
}

/// What a source is, for its icon and for the controls it can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceKind {
    None,
    /// One combo input, XLR or jack.
    Microphone,
    /// Two combo inputs linked as a stereo pair.
    Stereo,
    Usb,
    Bluetooth,
    Pads,
    Virtual,
    Call,
    Wireless,
    Video,
    Unknown,
}

impl Source {
    pub fn kind(self) -> SourceKind {
        match self {
            Source::None => SourceKind::None,
            Source::Combo(_) => SourceKind::Microphone,
            Source::Pair(_) => SourceKind::Stereo,
            Source::Usb1 | Source::Usb1Chat | Source::Usb2 => SourceKind::Usb,
            Source::Bluetooth => SourceKind::Bluetooth,
            Source::Pads => SourceKind::Pads,
            Source::Virtual(_) => SourceKind::Virtual,
            Source::CallMe(_) => SourceKind::Call,
            Source::Wireless(_) => SourceKind::Wireless,
            Source::Video(_) => SourceKind::Video,
            Source::Unknown(_) => SourceKind::Unknown,
        }
    }

    /// Whether the source carries two channels, which are panned left and right on their own
    /// (decoded: a linked pair is hard-panned).
    pub fn is_stereo(self) -> bool {
        matches!(
            self,
            Source::Pair(_)
                | Source::Usb1
                | Source::Usb1Chat
                | Source::Usb2
                | Source::Bluetooth
                | Source::Pads
                | Source::Virtual(_)
        )
    }
}

/// What a microphone type is, which decides the controls and the advice that go with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MicrophoneFamily {
    Line,
    Instrument,
    Dynamic,
    Condenser,
    Wireless,
    Unknown,
}

impl MicrophoneType {
    /// The microphone, as a person names it. Generic types say what they are.
    pub fn model(self) -> &'static str {
        match self {
            MicrophoneType::LineIn => tr_noop!("Line in"),
            MicrophoneType::Instrument => tr_noop!("Instrument"),
            MicrophoneType::Dynamic => tr_noop!("Dynamic microphone"),
            MicrophoneType::Condenser => tr_noop!("Condenser microphone"),
            MicrophoneType::PodMic => "RØDE PodMic",
            MicrophoneType::Broadcaster => "RØDE Broadcaster",
            MicrophoneType::Procaster => "RØDE Procaster",
            MicrophoneType::Nt1 => "RØDE NT1",
            MicrophoneType::Nt1A => "RØDE NT1-A",
            MicrophoneType::Re20 => "Electro-Voice RE20",
            MicrophoneType::Sm7b => "Shure SM7B",
            MicrophoneType::Wireless => tr_noop!("Wireless transmitter"),
            MicrophoneType::Unknown(_) => tr_noop!("Unknown type"),
        }
    }

    /// [`MicrophoneType::model`] in the language in force; the names of models stay as they are printed.
    pub fn model_shown(self) -> String {
        openstentor_i18n::translate("", self.model())
    }

    pub fn family(self) -> MicrophoneFamily {
        match self {
            MicrophoneType::LineIn => MicrophoneFamily::Line,
            MicrophoneType::Instrument => MicrophoneFamily::Instrument,
            MicrophoneType::Dynamic
            | MicrophoneType::PodMic
            | MicrophoneType::Procaster
            | MicrophoneType::Re20
            | MicrophoneType::Sm7b => MicrophoneFamily::Dynamic,
            MicrophoneType::Condenser
            | MicrophoneType::Broadcaster
            | MicrophoneType::Nt1
            | MicrophoneType::Nt1A => MicrophoneFamily::Condenser,
            MicrophoneType::Wireless => MicrophoneFamily::Wireless,
            MicrophoneType::Unknown(_) => MicrophoneFamily::Unknown,
        }
    }

    /// Whether the microphone is silent without 48 V.
    pub fn needs_phantom(self) -> bool {
        self.family() == MicrophoneFamily::Condenser
    }

    /// Whether 48 V is useless on this type: dynamic microphones, instruments and line sources.
    pub fn refuses_phantom(self) -> bool {
        matches!(
            self.family(),
            MicrophoneFamily::Dynamic | MicrophoneFamily::Instrument | MicrophoneFamily::Line
        )
    }
}

/// Safe bound for the instrument gain. The console's own limits are not known.
pub const INSTRUMENT_GAIN_RANGE_DB: RangeInclusive<i32> = 0..=40;

/// The gain that sets how loud a source is, which depends on the source and the type chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GainStage {
    /// Preamp gain of a microphone type (`inputMicrophoneGain`).
    Microphone,
    /// `inputInstrumentGain` of the Instrument type.
    Instrument,
    /// `inputDigitalGain` of a Line in input (likely: the dump shows 23 and 25 dB there).
    Line,
    /// `inputDigitalGain` of a USB, Bluetooth, virtual or call source.
    Digital,
}

impl GainStage {
    pub fn property(self) -> &'static str {
        match self {
            GainStage::Microphone => "inputMicrophoneGain",
            GainStage::Instrument => "inputInstrumentGain",
            GainStage::Line | GainStage::Digital => "inputDigitalGain",
        }
    }

    pub fn range(self) -> RangeInclusive<i32> {
        match self {
            GainStage::Microphone => MICROPHONE_GAIN_DB,
            GainStage::Instrument => INSTRUMENT_GAIN_RANGE_DB,
            GainStage::Line | GainStage::Digital => DIGITAL_GAIN_OBSERVED_DB,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GainStage::Microphone | GainStage::Line | GainStage::Instrument => tr_noop!("Gain"),
            GainStage::Digital => tr_noop!("Level"),
        }
    }

    pub fn certainty(self) -> Certainty {
        match self {
            GainStage::Microphone | GainStage::Digital => Certainty::Confirmed,
            GainStage::Line => Certainty::Likely,
            GainStage::Instrument => Certainty::Decoded,
        }
    }

    /// Whether the limits of the range were established, not guessed.
    pub fn range_known(self) -> bool {
        self == GainStage::Microphone
    }
}

impl Input {
    /// The gain this source offers, from its kind and its microphone type.
    pub fn gain_stage(&self) -> Option<GainStage> {
        if self.has_preamp() {
            return match self.microphone_type {
                Some(MicrophoneType::LineIn) => self.digital_gain.map(|_| GainStage::Line),
                Some(MicrophoneType::Instrument) => self.instrument_gain.map(|_| GainStage::Instrument),
                Some(MicrophoneType::Wireless) | Some(MicrophoneType::Unknown(_)) => None,
                _ => self.microphone_gain.map(|_| GainStage::Microphone),
            };
        }
        let kind = self.source().kind();
        let usable =
            matches!(kind, SourceKind::Usb | SourceKind::Bluetooth | SourceKind::Virtual | SourceKind::Call);
        (usable && self.digital_gain.is_some()).then_some(GainStage::Digital)
    }

    /// The value of [`Input::gain_stage`].
    pub fn gain(&self) -> Option<i64> {
        match self.gain_stage()? {
            GainStage::Microphone => self.microphone_gain,
            GainStage::Instrument => self.instrument_gain,
            GainStage::Line | GainStage::Digital => self.digital_gain,
        }
    }
}

fn clamp_to(range: &RangeInclusive<i32>, db: i32) -> i32 {
    db.clamp(*range.start(), *range.end())
}

/// Sets the gain of the source's [`GainStage`], kept within its range. `None` if the source has
/// no gain.
pub fn gain_write(tree: &Node, id: i64, db: i32) -> Option<Change> {
    let input = input(tree, id)?;
    let stage = input.gain_stage()?;
    Some(write(input.path, stage.property(), Value::Int(clamp_to(&stage.range(), db))))
}

/// [`gain_write`], announcing a [`Risk::GainIncrease`] when the gain rises by
/// [`GAIN_CONFIRM_DB`] or more.
pub fn gain_plan(tree: &Node, id: i64, db: i32) -> Option<Plan> {
    let change = gain_write(tree, id, db)?;
    let input = input(tree, id)?;
    let target = clamp_to(&input.gain_stage()?.range(), db);
    let risks = gain_risk(id, input.gain(), i64::from(target)).into_iter().collect();
    Some(Plan { changes: vec![change], risks })
}

/// Moves the gain by `delta_db` from its current value. `None` if it would not change.
pub fn nudge_gain(tree: &Node, id: i64, delta_db: i32) -> Option<Change> {
    let input = input(tree, id)?;
    let current = input.gain()?;
    let range = input.gain_stage()?.range();
    let target =
        current.saturating_add(i64::from(delta_db)).clamp(i64::from(*range.start()), i64::from(*range.end()));
    if target == current {
        return None;
    }
    gain_write(tree, id, i32::try_from(target).ok()?)
}

/// Whether the channel at `channel` can be linked with the next one into a stereo pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairOffer {
    /// `inputId` of the pair.
    pub pair: i64,
    /// First input of the pair, 1 to 3.
    pub first: u8,
    /// The next channel plays the second input, which will leave it.
    pub displaces_neighbour: bool,
}

/// The stereo pair this channel can start: it plays input `n`, the pair `n`+`n+1` exists on the
/// console and the next channel plays input `n+1` or nothing.
pub fn pair_offer(tree: &Node, channel: usize) -> Option<PairOffer> {
    let Source::Combo(n) = Source::from_id(channel_source(tree, channel)?) else { return None };
    let layout = Layout::of(tree);
    let pair = Source::Pair(n);
    if !pair.exists_on(&layout) || input_path(tree, pair.id()).is_none() {
        return None;
    }
    channel_path(tree, channel + 1)?;
    match channel_source(tree, channel + 1).map(Source::from_id) {
        None => Some(PairOffer { pair: pair.id(), first: n, displaces_neighbour: false }),
        Some(Source::Combo(m)) if m == n + 1 => {
            Some(PairOffer { pair: pair.id(), first: n, displaces_neighbour: true })
        }
        Some(_) => None,
    }
}

/// Splits the stereo pair played by `channel` into its two inputs again: the first input stays
/// on `channel` and the second goes to the next channel when it is free (likely).
/// `None` if the channel plays no pair.
pub fn unpair_channels_writes(tree: &Node, channel: usize) -> Option<Vec<Change>> {
    let Source::Pair(n) = Source::from_id(channel_source(tree, channel)?) else { return None };
    let mut changes = vec![channel_source_write(tree, channel, Some(Source::Combo(n).id()))?];
    if channel_path(tree, channel + 1).is_some()
        && channel_source(tree, channel + 1).is_none()
        && input_path(tree, Source::Combo(n + 1).id()).is_some()
    {
        changes.push(channel_source_write(tree, channel + 1, Some(Source::Combo(n + 1).id()))?);
    }
    Some(changes)
}

/// A paired wireless transmitter, from `RADIO/RADIOTX`. Serial numbers are never read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transmitter {
    pub index: usize,
    pub model: TransmitterModel,
    pub gain_assist: Option<GainAssist>,
}

pub fn transmitters(tree: &Node) -> Vec<Transmitter> {
    let Some((_, radio)) = tree.find("RADIO") else { return Vec::new() };
    radio
        .children_named("RADIOTX")
        .enumerate()
        .map(|(index, (_, node))| Transmitter {
            index,
            model: TransmitterModel::read(node, "txDeviceType").unwrap_or(TransmitterModel::None),
            gain_assist: GainAssist::read(node, "txGainAssist"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(id: i32, power: i32, input_type: i32) -> Node {
        let mut s = Node::new("INPUTSOURCE");
        s.set("inputId", Value::Int(id));
        s.set("inputColour", Value::String("ff00cbf8".into()));
        s.set("inputMicrophoneGain", Value::Int(30));
        s.set("inputPower", Value::Int(power));
        s.set("inputType", Value::Int(input_type));
        s.set("inputPhaseFlip", Value::Bool(false));
        s.set("inputMicrophoneType", Value::Int(4));
        s.set("inputSipCallSlot", Value::Int(-1));
        s
    }

    fn tree() -> Node {
        let mut root = Node::new("Rodecaster");
        root.children.push(Node::new("GUI"));
        for src in [0, 7, -1] {
            let mut c = Node::new("CHANNEL");
            c.set("channelInputSource", Value::Int(src));
            root.children.push(c);
        }
        root.children.push(source(7, -1, -1));
        root.children.push(source(0, 0, 0));
        root
    }

    fn names(plan: &Plan) -> Vec<&str> {
        plan.changes
            .iter()
            .filter_map(|c| match c {
                Change::PropertyChanged { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn inputs_are_found_by_id_not_position() {
        let tree = tree();
        assert_eq!(input_path(&tree, 0), Some(vec![5]));
        assert_eq!(input_path(&tree, 7), Some(vec![4]));
        assert_eq!(input_path(&tree, 3), None);
        assert_eq!(inputs(&tree).len(), 2);
    }

    #[test]
    fn channels_map_to_their_source() {
        let tree = tree();
        assert_eq!(channel_path(&tree, 0), Some(vec![1]));
        assert_eq!(channel_input_path(&tree, 0), Some(vec![5]));
        assert_eq!(channel_input_path(&tree, 1), Some(vec![4]));
        assert_eq!(channel_source(&tree, 2), None);
        assert_eq!(channel_path(&tree, 3), None);
    }

    #[test]
    fn every_id_has_a_name_and_round_trips() {
        for id in -1..30 {
            let source = Source::from_id(id);
            assert_eq!(source.id(), id, "{id}");
            assert!(!matches!(source, Source::Unknown(_)), "{id}");
        }
        assert_eq!(Source::from_id(30), Source::Unknown(30));
        assert_eq!(Source::from_id(30).id(), 30);
        let name = |id| source_label(id).text;
        assert_eq!(name(0), "Input 1");
        assert_eq!(name(5), "Inputs 2+3");
        assert_eq!(name(7), "USB 1");
        assert_eq!(name(8), "USB 1 chat");
        assert_eq!(name(12), "Game");
        assert_eq!(name(13), "Music");
        assert_eq!(name(14), "Virtual A");
        assert_eq!(name(17), "CallMe 2");
        assert_eq!(name(20), "Wireless 2");
        assert_eq!(name(29), "Video channel 9");
        assert_eq!(source_label(14).certainty, Certainty::Decoded);
        assert_eq!(source_label(9).certainty, Certainty::Confirmed);
        assert_eq!(source_label(77).certainty, Certainty::Unknown);
    }

    #[test]
    fn a_duo_names_its_headset_and_lacks_the_other_inputs() {
        let mut tree = tree();
        let mut system = Node::new("SYSTEM");
        system.set("boardType", Value::Int(1));
        tree.children.push(system);
        let layout = Layout::of(&tree);
        assert_eq!(Source::Combo(2).name_on(&layout), "Headset");
        assert_eq!(Source::Combo(1).name_on(&layout), "Input 1");
        assert!(!Source::Combo(3).exists_on(&layout));
        assert!(Source::Pair(1).exists_on(&layout) && !Source::Pair(2).exists_on(&layout));
        assert!(Source::Usb1.exists_on(&layout));
    }

    #[test]
    fn microphone_types_have_codes_gains_and_an_open_ended_unknown() {
        assert_eq!(MicrophoneType::KNOWN.len(), 12);
        assert_eq!(MicrophoneType::from_code(10), MicrophoneType::Sm7b);
        assert_eq!(MicrophoneType::from_code(12), MicrophoneType::Unknown(12));
        assert_eq!(MicrophoneType::Unknown(12).value(), Value::Int(12));
        let gains: Vec<Option<i32>> = MicrophoneType::OFFERED.iter().map(|t| t.preset_gain_db()).collect();
        assert_eq!(
            gains,
            [
                None,
                None,
                Some(45),
                Some(25),
                Some(50),
                Some(27),
                Some(50),
                Some(30),
                Some(31),
                Some(51),
                Some(55)
            ]
        );
        assert!(!MicrophoneType::Wireless.is_offered());
        assert!(MicrophoneType::Nt1A.is_condenser() && !MicrophoneType::Sm7b.is_condenser());
    }

    #[test]
    fn typed_codes_read_from_the_tree() {
        let tree = tree();
        let combo = input(&tree, 0).expect("combo 1");
        assert_eq!(combo.microphone_type, Some(MicrophoneType::PodMic));
        assert_eq!(combo.signal_path, Some(SignalPath::Microphone));
        assert_eq!(combo.power, Some(Phantom::Off));
        assert!(combo.phantom_available() && !combo.phantom_on() && combo.has_preamp() && combo.is_combo());
        let usb = input(&tree, 7).expect("usb");
        assert!(!usb.phantom_available() && !usb.has_preamp());
        assert_eq!(SignalPath::from_code(9), SignalPath::Unknown(9));
    }

    #[test]
    fn choosing_a_type_writes_the_type_then_its_gain() {
        let tree = tree();
        let plan = microphone_type_plan(&tree, 0, MicrophoneType::Sm7b).expect("plan");
        assert_eq!(names(&plan), ["inputMicrophoneType", "inputMicrophoneGain"]);
        assert_eq!(plan.changes[1], write(vec![5], "inputMicrophoneGain", Value::Int(55)));
        assert_eq!(plan.risks, vec![Risk::GainIncrease { input: 0, from_db: 30, to_db: 55 }]);

        let line = microphone_type_plan(&tree, 0, MicrophoneType::LineIn).expect("line");
        assert_eq!(names(&line), ["inputMicrophoneType"]);
        assert!(line.is_safe());

        let instrument = microphone_type_plan(&tree, 0, MicrophoneType::Instrument).expect("instrument");
        assert_eq!(names(&instrument), ["inputMicrophoneType", "inputInstrumentGain"]);

        let lower = microphone_type_plan(&tree, 0, MicrophoneType::Condenser).expect("condenser");
        assert!(lower.is_safe(), "25 dB is below the current 30 dB");
        assert!(microphone_type_plan(&tree, 0, MicrophoneType::Wireless).is_none());
        assert!(microphone_type_plan(&tree, 0, MicrophoneType::Unknown(40)).is_none());
        assert!(microphone_type_plan(&tree, 7, MicrophoneType::Dynamic).is_none(), "no preamp");
    }

    #[test]
    fn on_a_duo_a_condenser_type_announces_phantom_power() {
        let mut tree = tree();
        let mut system = Node::new("SYSTEM");
        system.set("boardType", Value::Int(1));
        tree.children.push(system);
        let plan = microphone_type_plan(&tree, 0, MicrophoneType::Nt1).expect("plan");
        assert!(plan.risks.contains(&Risk::PhantomPowerOn { input: 0 }));
        let dynamic = microphone_type_plan(&tree, 0, MicrophoneType::Dynamic).expect("plan");
        assert!(!dynamic.risks.contains(&Risk::PhantomPowerOn { input: 0 }));
    }

    #[test]
    fn phantom_power_and_big_gain_steps_are_risks() {
        let tree = tree();
        let on = phantom_power_plan(&tree, 0, true).expect("on");
        assert_eq!(on.risks, vec![Risk::PhantomPowerOn { input: 0 }]);
        assert_eq!(on.changes, vec![write(vec![5], "inputPower", Value::Int(1))]);
        assert!(phantom_power_plan(&tree, 0, false).expect("off").is_safe());
        assert!(phantom_power_plan(&tree, 7, true).is_none());

        assert!(microphone_gain_plan(&tree, 0, 35).expect("small").is_safe());
        let big = microphone_gain_plan(&tree, 0, 60).expect("big");
        assert_eq!(big.risks, vec![Risk::GainIncrease { input: 0, from_db: 30, to_db: 60 }]);
        assert!(big.risks[0].describe().contains("30 dB"));
        let capped = microphone_gain_plan(&tree, 0, 500).expect("capped");
        assert_eq!(capped.changes, vec![write(vec![5], "inputMicrophoneGain", Value::Int(76))]);
    }

    #[test]
    fn gain_is_clamped_and_nudged() {
        let tree = tree();
        assert_eq!(
            microphone_gain_write(&tree, 0, -5),
            Some(write(vec![5], "inputMicrophoneGain", Value::Int(0)))
        );
        assert_eq!(microphone_gain_write(&tree, 7, 40), None);
        assert_eq!(
            nudge_microphone_gain(&tree, 0, -1),
            Some(write(vec![5], "inputMicrophoneGain", Value::Int(29)))
        );
        assert_eq!(nudge_microphone_gain(&tree, 7, 1), None);
    }

    #[test]
    fn pairs_are_linked_the_way_the_official_app_does() {
        let mut tree = tree();
        tree.children.push(source(4, 0, 0));
        let writes = pair_channels_writes(&tree, 0, 4).expect("pair");
        let values: Vec<_> = writes
            .iter()
            .map(|c| match c {
                Change::PropertyChanged { path, value: Value::Int(v), .. } => (path.clone(), *v),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(values, [(vec![1], -1), (vec![2], -1), (vec![1], 4)]);
        assert!(pair_channels_writes(&tree, 0, 7).is_none());
        assert!(pair_channels_writes(&tree, 2, 4).is_none());
    }

    #[test]
    fn colours_round_trip() {
        assert_eq!(parse_colour("FF00CBF8"), Some(0xff00_cbf8));
        assert_eq!(format_colour(0x0000_00ff), "000000ff");
        assert_eq!(parse_colour("ff00cb"), None);
        assert_eq!(parse_colour("ff00cbfz"), None);
        assert_eq!(parse_colour("+f00cbf8"), None);
    }

    #[test]
    fn debug_hides_the_wireless_serial() {
        let mut node = source(19, 0, 3);
        node.set("inputWirelessSN", Value::String("SERIAL123".into()));
        let input = Input::from_node(vec![0], &node).expect("input");
        assert_eq!(input.wireless_serial.as_deref(), Some("SERIAL123"));
        assert!(!format!("{input:?}").contains("SERIAL123"));
    }

    #[test]
    fn transmitters_are_read_without_their_serial() {
        let mut root = Node::new("Rodecaster");
        let mut radio = Node::new("RADIO");
        let mut tx = Node::new("RADIOTX");
        tx.set("txDeviceType", Value::Int(1));
        tx.set("txGainAssist", Value::Int(2));
        tx.set("txDeviceSN", Value::String("SERIAL123".into()));
        radio.children.push(tx);
        let mut empty = Node::new("RADIOTX");
        empty.set("txDeviceType", Value::Int(-1));
        radio.children.push(empty);
        root.children.push(radio);
        let found = transmitters(&root);
        assert_eq!(found[0].model, TransmitterModel::WirelessPro);
        assert_eq!(found[0].gain_assist, Some(GainAssist::Off));
        assert_eq!(found[1].model, TransmitterModel::None);
        assert!(!format!("{found:?}").contains("SERIAL123"));
    }
}

#[cfg(test)]
mod stage_tests {
    use super::*;
    use crate::simulator::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn set_input(tree: &mut Node, id: i64, name: &str, value: Value) {
        let path = input_path(tree, id).expect("input");
        tree.at_mut(&path).expect("node").set(name, value);
    }

    #[test]
    fn every_offered_type_has_a_distinct_readable_name() {
        let mut names: Vec<&str> = MicrophoneType::OFFERED.iter().map(|t| t.model()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), MicrophoneType::OFFERED.len());
        assert_eq!(MicrophoneType::Sm7b.model(), "Shure SM7B");
        assert!(MicrophoneType::Nt1.needs_phantom() && !MicrophoneType::Sm7b.needs_phantom());
        assert!(MicrophoneType::Re20.refuses_phantom() && !MicrophoneType::Condenser.refuses_phantom());
        assert_eq!(MicrophoneType::Condenser.needs_phantom(), MicrophoneType::Condenser.is_condenser());
    }

    #[test]
    fn sources_have_a_kind() {
        assert_eq!(Source::Combo(2).kind(), SourceKind::Microphone);
        assert_eq!(Source::Pair(1).kind(), SourceKind::Stereo);
        assert_eq!(Source::Usb1Chat.kind(), SourceKind::Usb);
        assert_eq!(Source::CallMe(1).kind(), SourceKind::Call);
        assert_eq!(Source::Video(3).kind(), SourceKind::Video);
    }

    #[test]
    fn the_gain_follows_the_source_and_its_type() {
        let mut tree = tree();
        let gain = |tree: &Node, id| input(tree, id).and_then(|i| i.gain_stage());
        set_input(&mut tree, 0, "inputMicrophoneType", Value::Int(2));
        assert_eq!(gain(&tree, 0), Some(GainStage::Microphone));
        set_input(&mut tree, 0, "inputMicrophoneType", Value::Int(0));
        set_input(&mut tree, 0, "inputType", Value::Int(2));
        assert_eq!(gain(&tree, 0), Some(GainStage::Line));
        set_input(&mut tree, 0, "inputMicrophoneType", Value::Int(1));
        assert_eq!(gain(&tree, 0), Some(GainStage::Instrument));
        set_input(&mut tree, 0, "inputMicrophoneType", Value::Int(11));
        assert_eq!(gain(&tree, 0), None);
        assert_eq!(gain(&tree, 7), Some(GainStage::Digital));
        assert_eq!(gain(&tree, 11), None, "sound pads have no input gain");
    }

    #[test]
    fn gain_writes_go_to_the_stage_property_and_stay_in_range() {
        let mut tree = tree();
        set_input(&mut tree, 0, "inputMicrophoneType", Value::Int(2));
        let Some(Change::PropertyChanged { name, value, .. }) = gain_write(&tree, 0, 200) else { panic!() };
        assert_eq!((name.as_str(), value), ("inputMicrophoneGain", Value::Int(76)));
        let Some(Change::PropertyChanged { name, value, .. }) = gain_write(&tree, 7, -50) else { panic!() };
        assert_eq!((name.as_str(), value), ("inputDigitalGain", Value::Int(-12)));
        assert!(gain_write(&tree, 11, 3).is_none());
        let plan = gain_plan(&tree, 0, 76).expect("plan");
        assert_eq!(plan.risks.len(), 1);
    }

    #[test]
    fn nudging_stops_at_the_end_of_the_range() {
        let mut tree = tree();
        set_input(&mut tree, 0, "inputMicrophoneType", Value::Int(2));
        set_input(&mut tree, 0, "inputMicrophoneGain", Value::Int(76));
        assert!(nudge_gain(&tree, 0, 1).is_none());
        assert!(nudge_gain(&tree, 0, -1).is_some());
    }

    #[test]
    fn two_neighbouring_inputs_can_be_linked_and_split_again() {
        let mut tree = tree();
        let offer = pair_offer(&tree, 0).expect("offer");
        assert_eq!((offer.pair, offer.first, offer.displaces_neighbour), (4, 1, true));
        assert!(pair_offer(&tree, 3).is_none(), "the next channel plays something else");
        let writes = pair_channels_writes(&tree, 0, offer.pair).expect("writes");
        for change in &writes {
            let mut root = Some(std::mem::take(&mut tree));
            assert!(openstentor_protocol::apply(&mut root, change));
            tree = root.unwrap_or_default();
        }
        assert_eq!(channel_source(&tree, 0), Some(4));
        assert_eq!(channel_source(&tree, 1), None);
        let split = unpair_channels_writes(&tree, 0).expect("split");
        for change in &split {
            let mut root = Some(std::mem::take(&mut tree));
            assert!(openstentor_protocol::apply(&mut root, change));
            tree = root.unwrap_or_default();
        }
        assert_eq!((channel_source(&tree, 0), channel_source(&tree, 1)), (Some(0), Some(1)));
        assert!(unpair_channels_writes(&tree, 0).is_none());
    }

    #[test]
    fn a_duo_only_offers_its_one_pair() {
        let tree = SimulatedConsole::duo().tree.expect("tree");
        let channels: Vec<Option<PairOffer>> = (0..3).map(|c| pair_offer(&tree, c)).collect();
        assert!(channels.iter().flatten().all(|o| o.first == 1));
    }
}
