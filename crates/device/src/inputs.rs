//! Input sources (`INPUTSOURCE`) and the writes that set them up.
//!
//! The console has 30 input sources, identified by `inputId` (0 to 29). Each `CHANNEL`, in
//! fader order, plays one of them through `channelInputSource` (`-1` when it plays nothing).
//! Preamp settings live on the source, not on the channel. Inputs are always located by
//! `inputId`, never by position among the root's children.
//!
//! Values observed on firmware 1.7.7: `inputPower` and `inputType` are `-1` on sources with
//! no preamp, `inputPower` is `1` with phantom power on, `inputSipCallSlot` is `0` to `2` on
//! the three call sources and `-1` elsewhere.

use std::ops::RangeInclusive;

use opencaster_protocol::{Change, Node, Value};

use crate::controls::Strip;

/// Number of input sources on a RØDECaster Pro II.
pub const INPUT_SOURCES: i64 = 30;

/// Combo inputs (XLR and jack) on the rear panel, ids `0..COMBO_INPUTS`.
pub const COMBO_INPUTS: i64 = 4;

/// Value of `channelInputSource` for a channel that plays no source.
pub const NO_SOURCE: i64 = -1;

/// Microphone preamp gain range, in dB, one step per integer.
///
/// Unverified on hardware: the console stores an integer (39, 40 and 50 observed), one
/// step for each dB. The upper bound follows the published preamp gain of 76 dB.
pub const MICROPHONE_GAIN_DB: RangeInclusive<i32> = 0..=76;

/// `inputType` of a source used as a microphone input (observed with phantom power on).
pub const INPUT_TYPE_MICROPHONE: i32 = 0;

/// `inputType` and `inputPower` of a source without preamp.
pub const NOT_APPLICABLE: i64 = -1;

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
    /// Raw `inputPower`: `1` phantom on, `0` off, `-1` not available.
    pub power: Option<i64>,
    pub input_type: Option<i64>,
    pub phase_flip: Option<bool>,
    pub microphone_type: Option<i64>,
    /// Serial number of a paired wireless transmitter. Sensitive: hidden from `Debug`.
    pub wireless_serial: Option<String>,
    pub sip_call_slot: Option<i64>,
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
            .field("input_type", &self.input_type)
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
            power: int("inputPower"),
            input_type: int("inputType"),
            phase_flip: node.prop("inputPhaseFlip").and_then(Value::as_bool),
            microphone_type: int("inputMicrophoneType"),
            wireless_serial: node.prop("inputWirelessSN").and_then(Value::as_str).map(str::to_string),
            sip_call_slot: int("inputSipCallSlot"),
            receiver_source_type: int("inputRcvAudioSourceType"),
        })
    }

    pub fn is_combo(&self) -> bool {
        (0..COMBO_INPUTS).contains(&self.id)
    }

    /// Whether the source has phantom power at all (`inputPower` present and not `-1`).
    pub fn phantom_available(&self) -> bool {
        matches!(self.power, Some(p) if p != NOT_APPLICABLE)
    }

    pub fn phantom_on(&self) -> bool {
        self.power == Some(1)
    }

    /// Whether the source has a preamp (`inputType` present and not `-1`).
    pub fn has_preamp(&self) -> bool {
        matches!(self.input_type, Some(t) if t != NOT_APPLICABLE)
    }

    /// Call slot (0 to 2) of a call source.
    pub fn call_slot(&self) -> Option<i64> {
        self.sip_call_slot.filter(|s| *s >= 0)
    }

    /// Human name, using what the console itself says about the source when it can.
    pub fn label(&self) -> SourceLabel {
        match self.call_slot() {
            Some(slot) => SourceLabel { text: format!("Call {}", slot + 1), certain: true },
            None => source_label(self.id),
        }
    }
}

/// A human name for an input id, and whether the mapping is known for sure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLabel {
    pub text: String,
    /// `false` when the name is a guess or a generic placeholder.
    pub certain: bool,
}

/// Best-effort name for an input id, from the id alone.
///
/// Only the combo inputs (ids 0 to 3) are certain. Ids 16 to 18 carried call slots 0 to 2 on
/// the one console examined, so they are named after them but kept uncertain; [`Input::label`]
/// confirms them from the live tree. Every other id gets a generic `"Source N"` (1-based).
pub fn source_label(id: i64) -> SourceLabel {
    match id {
        NO_SOURCE => SourceLabel { text: "None".into(), certain: true },
        0..COMBO_INPUTS => SourceLabel { text: format!("Combo {}", id + 1), certain: true },
        16..=18 => SourceLabel { text: format!("Call {}", id - 15), certain: false },
        _ => SourceLabel { text: format!("Source {}", id + 1), certain: false },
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

/// Sets the microphone gain, clamped to [`MICROPHONE_GAIN_DB`]. `None` if the input does not
/// exist or has no preamp.
pub fn microphone_gain_write(tree: &Node, id: i64, db: i32) -> Option<Change> {
    let input = input(tree, id).filter(Input::has_preamp)?;
    let db = db.clamp(*MICROPHONE_GAIN_DB.start(), *MICROPHONE_GAIN_DB.end());
    Some(write(input.path, "inputMicrophoneGain", Value::Int(db)))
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

/// Turns phantom power on or off. `None` if the input does not exist or has no phantom power.
pub fn phantom_power_write(tree: &Node, id: i64, on: bool) -> Option<Change> {
    let input = input(tree, id).filter(Input::phantom_available)?;
    Some(write(input.path, "inputPower", Value::Int(i32::from(on))))
}

pub fn phase_flip_write(tree: &Node, id: i64, flipped: bool) -> Option<Change> {
    let input = input(tree, id)?;
    Some(write(input.path, "inputPhaseFlip", Value::Bool(flipped)))
}

/// Sets `inputMicrophoneType`, the console's microphone preset index (0, 3, 4 and 11 observed;
/// their meaning is unverified). `None` for a negative index, a missing input or no preamp.
pub fn microphone_type_write(tree: &Node, id: i64, microphone_type: i32) -> Option<Change> {
    if microphone_type < 0 {
        return None;
    }
    let input = input(tree, id).filter(Input::has_preamp)?;
    Some(write(input.path, "inputMicrophoneType", Value::Int(microphone_type)))
}

/// Sets `inputType`. Only [`INPUT_TYPE_MICROPHONE`] is identified; 2 and 3 have been observed
/// on other sources with unverified meaning. `None` for a negative code (sources without
/// preamp report `-1`), a missing input or one without preamp.
pub fn input_type_write(tree: &Node, id: i64, input_type: i32) -> Option<Change> {
    if input_type < 0 {
        return None;
    }
    let input = input(tree, id).filter(Input::has_preamp)?;
    Some(write(input.path, "inputType", Value::Int(input_type)))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn source(id: i32, power: i32, input_type: i32) -> Node {
        let mut s = Node::new("INPUTSOURCE");
        s.set("inputId", Value::Int(id));
        s.set("inputColour", Value::String("ff00cbf8".into()));
        s.set("inputMicrophoneGain", Value::Int(50));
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
        root.children.push(source(0, 1, 0));
        root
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
        assert_eq!(channel_input_path(&tree, 2), None);
        assert_eq!(channel_path(&tree, 3), None);
    }

    #[test]
    fn gain_is_clamped() {
        let tree = tree();
        let gain = |db| microphone_gain_write(&tree, 0, db);
        assert_eq!(gain(200), Some(write(vec![5], "inputMicrophoneGain", Value::Int(76))));
        assert_eq!(gain(-5), Some(write(vec![5], "inputMicrophoneGain", Value::Int(0))));
        assert_eq!(gain(39), Some(write(vec![5], "inputMicrophoneGain", Value::Int(39))));
        assert_eq!(microphone_gain_write(&tree, 7, 40), None);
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
    fn labels_stay_generic_when_unsure() {
        assert_eq!(source_label(0), SourceLabel { text: "Combo 1".into(), certain: true });
        assert_eq!(source_label(3).text, "Combo 4");
        assert_eq!(source_label(6), SourceLabel { text: "Source 7".into(), certain: false });
        assert!(!source_label(17).certain);
        assert_eq!(source_label(-1).text, "None");
    }

    #[test]
    fn debug_hides_the_wireless_serial() {
        let mut node = source(19, 0, 3);
        node.set("inputWirelessSN", Value::String("SERIAL123".into()));
        let input = Input::from_node(vec![0], &node).expect("input");
        assert_eq!(input.wireless_serial.as_deref(), Some("SERIAL123"));
        assert!(!format!("{input:?}").contains("SERIAL123"));
    }
}
