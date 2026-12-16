//! Mixes and outputs: the source × output matrix (`MIX`), mix-minus per output (`MIXMINUSES`),
//! headphone outputs (`HEADPHONE`), monitor and Bluetooth outputs (`OUTPUT`), the ducker
//! (`DUCKER`), emergency mute (`EMERGENCYMUTE`), Streamer X mixes (`STREAMERXMIXPRESET`,
//! `STREAMERXSTREAMMIX`, `AUDIO.activeStreamerXMixPreset`) and the RØDECaster sync mirror
//! (`RCSYNCMIX`, `RCSYNCMIXMINUES`).
//!
//! `MIX` nodes come in one block per input source, in `inputId` order, with one node per output.
//! On firmware 1.7.7 there are 30 sources × 13 outputs. Each node holds `"level|anchor"`: the
//! anchor follows the hardware fader, the level is what the output receives. A negative level
//! reads as "off" (an unassigned source holds `-1|0`); its magnitude is the stored level.
//!
//! Writing `mixLevelWithAnchor` of a physical channel cut the sound on a real console until
//! the fader was released, so this module never builds such writes: every level here is
//! read-only. Writes are only offered for switches and settings that are not channel levels;
//! none of them has been checked on hardware yet.

use opencaster_protocol::{Change, Node, Value};

use crate::controls::parse_mix;
use crate::inputs;
use crate::processing::Confidence;

/// Outputs per source on firmware 1.7.7.
pub const OUTPUTS: usize = 13;

/// Assumed range of `DUCKER.duckerDepth`, in dB. Only `-9.0` has been observed.
pub const DUCKER_DEPTH_DB: (f64, f64) = (-30.0, 0.0);

/// What one column of the matrix is believed to feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputInfo {
    pub index: usize,
    pub name: &'static str,
    pub short: &'static str,
    pub confidence: Confidence,
}

/// Output names, inferred from the order of `PAD.padMixerBackChannel*` (Mic2, Mic3, Mic4,
/// Usb1Comms, Usb2Main, Bluetooth, CallMe1 to 3) and from the default `MIXMINUSES` pattern
/// (mix-minus on 6 and 8 to 12). The thirteenth output is not identified.
pub const OUTPUT_INFO: [OutputInfo; OUTPUTS] = [
    info(0, "Main", "Main", Confidence::Low),
    info(1, "Headphones 1", "HP 1", Confidence::Medium),
    info(2, "Headphones 2", "HP 2", Confidence::Medium),
    info(3, "Headphones 3", "HP 3", Confidence::Medium),
    info(4, "Headphones 4", "HP 4", Confidence::Medium),
    info(5, "USB 1 Main", "USB 1", Confidence::Low),
    info(6, "USB 1 Chat", "Chat", Confidence::Medium),
    info(7, "USB 2", "USB 2", Confidence::Medium),
    info(8, "Bluetooth", "BT", Confidence::Medium),
    info(9, "Call 1", "Call 1", Confidence::Medium),
    info(10, "Call 2", "Call 2", Confidence::Medium),
    info(11, "Call 3", "Call 3", Confidence::Medium),
    info(12, "Output 13", "Out 13", Confidence::None),
];

const fn info(index: usize, name: &'static str, short: &'static str, confidence: Confidence) -> OutputInfo {
    OutputInfo { index, name, short, confidence }
}

/// Name of output `index`; outputs beyond the known 13 get a generic name.
pub fn output_info(index: usize) -> OutputInfo {
    OUTPUT_INFO.get(index).copied().unwrap_or(OutputInfo {
        index,
        name: "Output",
        short: "Out",
        confidence: Confidence::None,
    })
}

/// One `MIX` (or `RCSYNCMIX`) node.
#[derive(Clone, Debug, PartialEq)]
pub struct MixCell {
    pub path: Vec<usize>,
    pub output: usize,
    /// Raw level of `mixLevelWithAnchor`. Read-only.
    pub level: Option<f32>,
    /// Hardware fader anchor of `mixLevelWithAnchor`. Read-only.
    pub anchor: Option<f32>,
    /// `mixLink`: the output follows the fader. Read-only (the console uses request flags).
    pub linked: bool,
    /// `mixMute`.
    pub muted: bool,
    /// `mixDisabled`.
    pub disabled: bool,
}

impl MixCell {
    fn from_node(path: Vec<usize>, output: usize, node: &Node) -> MixCell {
        let parsed = node.prop("mixLevelWithAnchor").and_then(Value::as_str).and_then(parse_mix);
        MixCell {
            path,
            output,
            level: parsed.map(|p| p.0),
            anchor: parsed.map(|p| p.1),
            linked: flag(node, "mixLink").unwrap_or(true),
            muted: flag(node, "mixMute").unwrap_or(false),
            disabled: flag(node, "mixDisabled").unwrap_or(false),
        }
    }

    /// Whether the output receives the source: a positive level, not muted, not disabled.
    pub fn audible(&self) -> bool {
        self.level.is_some_and(|l| l > 0.0) && !self.muted && !self.disabled
    }

    /// Stored level, 0 to 1, whatever its sign.
    pub fn magnitude(&self) -> f32 {
        self.level.map(|l| l.abs().clamp(0.0, 1.0)).unwrap_or(0.0)
    }

    /// A negative level: the output is off for this source.
    pub fn off(&self) -> bool {
        self.level.is_some_and(|l| l < 0.0)
    }
}

/// The `MIX` block of one input source.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceMix {
    pub source: i64,
    pub cells: Vec<MixCell>,
}

/// Outputs per source: `MIX` nodes divided by `INPUTSOURCE` nodes, 0 when it does not divide.
pub fn outputs_per_source(tree: &Node) -> usize {
    let sources = tree.children_named("INPUTSOURCE").count();
    let mixes = tree.children_named("MIX").count();
    match mixes.checked_div(sources) {
        Some(n) if n * sources == mixes => n,
        _ => 0,
    }
}

/// The `MIX` blocks, one per source in `inputId` order.
pub fn matrix(tree: &Node) -> Vec<SourceMix> {
    block_matrix(tree, "MIX", outputs_per_source(tree))
}

fn block_matrix(tree: &Node, name: &str, outputs: usize) -> Vec<SourceMix> {
    if outputs == 0 {
        return Vec::new();
    }
    let nodes: Vec<(usize, &Node)> = tree.children_named(name).collect();
    nodes
        .chunks_exact(outputs)
        .enumerate()
        .map(|(source, block)| SourceMix {
            source: source as i64,
            cells: block
                .iter()
                .enumerate()
                .map(|(output, (i, node))| MixCell::from_node(vec![*i], output, node))
                .collect(),
        })
        .collect()
}

/// Path of the `MIX` node of `source` on `output`.
pub fn mix_path(tree: &Node, source: i64, output: usize) -> Option<Vec<usize>> {
    let outputs = outputs_per_source(tree);
    if output >= outputs {
        return None;
    }
    let source = usize::try_from(source).ok()?;
    tree.children_named("MIX").nth(source * outputs + output).map(|(i, _)| vec![i])
}

/// `MIXMINUSES.outputMixMinus` of one output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MixMinus {
    pub path: Vec<usize>,
    pub output: usize,
    pub enabled: bool,
}

fn mix_minus_list(tree: &Node, name: &str) -> Vec<MixMinus> {
    tree.children_named(name)
        .enumerate()
        .map(|(output, (i, node))| MixMinus {
            path: vec![i],
            output,
            enabled: node.prop("outputMixMinus").and_then(as_switch).unwrap_or(false),
        })
        .collect()
}

pub fn mix_minuses(tree: &Node) -> Vec<MixMinus> {
    mix_minus_list(tree, "MIXMINUSES")
}

/// One `HEADPHONE` node. No headphone level is stored in the tree: the knobs are physical.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headphone {
    pub path: Vec<usize>,
    pub index: usize,
    /// Raw `headphoneType`. Read-only, meaning unknown (0 observed).
    pub kind: Option<i64>,
    /// `headphoneColour` as `0xAARRGGBB`.
    pub colour: Option<u32>,
}

pub fn headphones(tree: &Node) -> Vec<Headphone> {
    tree.children_named("HEADPHONE")
        .enumerate()
        .map(|(index, (i, node))| Headphone {
            path: vec![i],
            index,
            kind: node.prop("headphoneType").and_then(Value::as_i64),
            colour: node.prop("headphoneColour").and_then(Value::as_str).and_then(inputs::parse_colour),
        })
        .collect()
}

/// Monitor (speaker) output, from `OUTPUT.outputMon*`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Monitor {
    /// `outputMonLevel`, 0 to 1. Read-only: set by the monitor knob.
    pub level: Option<f64>,
    pub muted: Option<bool>,
    /// Mute the monitors while a microphone is live (setting).
    pub auto_mute: Option<bool>,
    /// The auto-mute is currently in effect. Read-only.
    pub auto_mute_active: Option<bool>,
    /// `outputMonFixed`. Read-only: a fixed level could be loud.
    pub fixed: Option<bool>,
}

/// Bluetooth output, from `OUTPUT.outputBT*`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BluetoothOut {
    /// `outputBTLevel`, 0 to 1.
    pub level: Option<f64>,
    pub muted: Option<bool>,
    pub auto_mute: Option<bool>,
    /// Read-only.
    pub auto_mute_active: Option<bool>,
}

/// The `OUTPUT` node. Multitrack and recording settings are read-only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outputs {
    pub path: Option<Vec<usize>>,
    pub monitor: Monitor,
    pub bluetooth: BluetoothOut,
    pub multitrack_mode: Option<i64>,
    pub multitrack_bypass: Option<bool>,
    pub prefader: Option<bool>,
    pub recording_multitrack_mode: Option<i64>,
    pub recording_compression_quality: Option<i64>,
    pub recording_processing_bypass: Option<bool>,
}

pub fn outputs(tree: &Node) -> Outputs {
    let Some((path, node)) = child(tree, "OUTPUT") else { return Outputs::default() };
    Outputs {
        path: Some(path),
        monitor: Monitor {
            level: number(node, "outputMonLevel"),
            muted: flag(node, "outputMonMute"),
            auto_mute: flag(node, "outputMonAutoMute"),
            auto_mute_active: flag(node, "outputMonAutoMuteActive"),
            fixed: flag(node, "outputMonFixed"),
        },
        bluetooth: BluetoothOut {
            level: number(node, "outputBTLevel"),
            muted: flag(node, "outputBTMute"),
            auto_mute: flag(node, "outputBTAutoMute"),
            auto_mute_active: flag(node, "outputBTAutoMuteActive"),
        },
        multitrack_mode: node.prop("outputMultiMode").and_then(Value::as_i64),
        multitrack_bypass: flag(node, "outputMultiBypass"),
        prefader: flag(node, "outputPrefader"),
        recording_multitrack_mode: node.prop("recordingMultitrackMode").and_then(Value::as_i64),
        recording_compression_quality: node.prop("recordingCompressionQuality").and_then(Value::as_i64),
        recording_processing_bypass: flag(node, "recordingProcessingBypass"),
    }
}

/// `DUCKER.duckerDepth`, in dB.
pub fn ducker_depth(tree: &Node) -> Option<f64> {
    number(child(tree, "DUCKER")?.1, "duckerDepth")
}

/// `EMERGENCYMUTE.emergencyMuteActive`. Read-only: switching it cuts every output.
pub fn emergency_mute(tree: &Node) -> Option<bool> {
    flag(child(tree, "EMERGENCYMUTE")?.1, "emergencyMuteActive")
}

/// `SYSTEM.disableAllHeadphoneOutputs`. Read-only.
pub fn headphones_disabled(tree: &Node) -> Option<bool> {
    flag(child(tree, "SYSTEM")?.1, "disableAllHeadphoneOutputs")
}

/// One `STREAMERXMIXPRESET` slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamerPreset {
    pub path: Vec<usize>,
    pub index: usize,
    pub name: String,
    pub created: bool,
}

/// Streamer X mix: presets, the active one, and one send level per source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamerX {
    pub presets: Vec<StreamerPreset>,
    /// `AUDIO.activeStreamerXMixPreset`.
    pub active_preset: Option<i64>,
    /// `STREAMERXSTREAMMIX.streammixmixLevel` per source, in `inputId` order. Read-only.
    pub levels: Vec<f64>,
}

pub fn streamer_x(tree: &Node) -> StreamerX {
    StreamerX {
        presets: tree
            .children_named("STREAMERXMIXPRESET")
            .enumerate()
            .map(|(index, (i, node))| StreamerPreset {
                path: vec![i],
                index,
                name: node.prop("streamerXPresetName").and_then(Value::as_str).unwrap_or_default().to_owned(),
                created: flag(node, "streamerXPresetCreated").unwrap_or(false),
            })
            .collect(),
        active_preset: child(tree, "AUDIO").and_then(|(_, n)| n.prop("activeStreamerXMixPreset")?.as_i64()),
        levels: tree
            .children_named("STREAMERXSTREAMMIX")
            .map(|(_, n)| number(n, "streammixmixLevel").unwrap_or(0.0))
            .collect(),
    }
}

/// The RØDECaster sync mirror of the matrix, used when two consoles are linked. Read-only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RcSync {
    /// One per sync output (`RCSYNCMIXMINUES`, spelled as on the console).
    pub mix_minuses: Vec<MixMinus>,
    /// `RCSYNCMIX` blocks, one per sync source, `mix_minuses.len()` outputs each.
    pub blocks: Vec<SourceMix>,
    /// `SYSTEM.rcSyncState`.
    pub state: Option<i64>,
}

pub fn rc_sync(tree: &Node) -> RcSync {
    let mix_minuses = mix_minus_list(tree, "RCSYNCMIXMINUES");
    let outputs = mix_minuses.len();
    let count = tree.children_named("RCSYNCMIX").count();
    let blocks = if outputs > 0 && count.is_multiple_of(outputs) {
        block_matrix(tree, "RCSYNCMIX", outputs)
    } else {
        Vec::new()
    };
    RcSync {
        mix_minuses,
        blocks,
        state: child(tree, "SYSTEM").and_then(|(_, n)| n.prop("rcSyncState")?.as_i64()),
    }
}

/// Everything this module reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mixes {
    pub matrix: Vec<SourceMix>,
    pub mix_minuses: Vec<MixMinus>,
    pub headphones: Vec<Headphone>,
    pub outputs: Outputs,
    pub ducker_depth: Option<f64>,
    pub emergency_mute: Option<bool>,
    pub headphones_disabled: Option<bool>,
    pub streamer_x: StreamerX,
    pub rc_sync: RcSync,
}

pub fn read(tree: &Node) -> Mixes {
    Mixes {
        matrix: matrix(tree),
        mix_minuses: mix_minuses(tree),
        headphones: headphones(tree),
        outputs: outputs(tree),
        ducker_depth: ducker_depth(tree),
        emergency_mute: emergency_mute(tree),
        headphones_disabled: headphones_disabled(tree),
        streamer_x: streamer_x(tree),
        rc_sync: rc_sync(tree),
    }
}

/// Mutes `source` on `output` (`mixMute`). Not a level: the stored level is left alone.
/// Unverified on hardware.
pub fn mix_mute_write(tree: &Node, source: i64, output: usize, muted: bool) -> Option<Change> {
    let path = mix_path(tree, source, output)?;
    Some(Change::PropertyChanged { path, name: "mixMute".into(), value: Value::Bool(muted) })
}

/// Flips `mixMute` of `source` on `output`, from the current tree.
pub fn mix_mute_toggle(tree: &Node, source: i64, output: usize) -> Option<Change> {
    let path = mix_path(tree, source, output)?;
    let muted = flag(tree.at(&path)?, "mixMute").unwrap_or(false);
    mix_mute_write(tree, source, output, !muted)
}

/// Turns mix-minus on or off for `output`, keeping the stored value kind (`0`/`1` observed).
/// Unverified on hardware.
pub fn mix_minus_write(tree: &Node, output: usize, enabled: bool) -> Option<Change> {
    let (i, node) = tree.children_named("MIXMINUSES").nth(output)?;
    Some(Change::PropertyChanged {
        path: vec![i],
        name: "outputMixMinus".into(),
        value: switch_value(node.prop("outputMixMinus"), enabled),
    })
}

pub fn mix_minus_toggle(tree: &Node, output: usize) -> Option<Change> {
    let enabled = mix_minuses(tree).get(output)?.enabled;
    mix_minus_write(tree, output, !enabled)
}

/// Switches of the `OUTPUT` node that may be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputSwitch {
    MonitorMute,
    MonitorAutoMute,
    BluetoothMute,
    BluetoothAutoMute,
}

impl OutputSwitch {
    pub fn property(self) -> &'static str {
        match self {
            OutputSwitch::MonitorMute => "outputMonMute",
            OutputSwitch::MonitorAutoMute => "outputMonAutoMute",
            OutputSwitch::BluetoothMute => "outputBTMute",
            OutputSwitch::BluetoothAutoMute => "outputBTAutoMute",
        }
    }
}

/// Unverified on hardware.
pub fn output_switch_write(tree: &Node, switch: OutputSwitch, on: bool) -> Option<Change> {
    let (path, node) = child(tree, "OUTPUT")?;
    let name = switch.property();
    Some(Change::PropertyChanged { path, name: name.into(), value: switch_value(node.prop(name), on) })
}

pub fn output_switch_toggle(tree: &Node, switch: OutputSwitch) -> Option<Change> {
    let on = flag(child(tree, "OUTPUT")?.1, switch.property()).unwrap_or(false);
    output_switch_write(tree, switch, !on)
}

/// Bluetooth output level, 0 to 1. An output level with no physical control, unlike the
/// monitor level. Unverified on hardware.
pub fn bluetooth_level_write(tree: &Node, level: f64) -> Option<Change> {
    let (path, _) = child(tree, "OUTPUT")?;
    let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { return None };
    Some(Change::PropertyChanged { path, name: "outputBTLevel".into(), value: Value::Double(level) })
}

/// Ducker depth in dB, clamped to [`DUCKER_DEPTH_DB`]. Unverified on hardware.
pub fn ducker_depth_write(tree: &Node, db: f64) -> Option<Change> {
    let (path, _) = child(tree, "DUCKER")?;
    if !db.is_finite() {
        return None;
    }
    let db = db.clamp(DUCKER_DEPTH_DB.0, DUCKER_DEPTH_DB.1).round();
    Some(Change::PropertyChanged { path, name: "duckerDepth".into(), value: Value::Double(db) })
}

/// Selects a Streamer X preset; `None` for an empty slot. Unverified on hardware.
pub fn streamer_preset_write(tree: &Node, index: usize) -> Option<Change> {
    let preset = streamer_x(tree).presets.into_iter().nth(index).filter(|p| p.created)?;
    let (path, node) = child(tree, "AUDIO")?;
    let value = match node.prop("activeStreamerXMixPreset") {
        Some(Value::Int64(_)) => Value::Int64(preset.index as i64),
        Some(Value::Double(_)) => Value::Double(preset.index as f64),
        _ => Value::Int(i32::try_from(preset.index).ok()?),
    };
    Some(Change::PropertyChanged { path, name: "activeStreamerXMixPreset".into(), value })
}

fn child<'a>(tree: &'a Node, name: &'a str) -> Option<(Vec<usize>, &'a Node)> {
    tree.children_named(name).next().map(|(i, n)| (vec![i], n))
}

fn flag(node: &Node, key: &str) -> Option<bool> {
    node.prop(key).and_then(as_switch)
}

fn number(node: &Node, key: &str) -> Option<f64> {
    node.prop(key).and_then(Value::as_f64)
}

fn as_switch(value: &Value) -> Option<bool> {
    value.as_bool().or_else(|| value.as_i64().map(|v| v != 0))
}

fn switch_value(current: Option<&Value>, on: bool) -> Value {
    match current {
        Some(Value::Int(_)) => Value::Int(i32::from(on)),
        Some(Value::Int64(_)) => Value::Int64(i64::from(on)),
        Some(Value::Double(_)) => Value::Double(if on { 1.0 } else { 0.0 }),
        _ => Value::Bool(on),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix(text: &str) -> Node {
        let mut m = Node::new("MIX");
        m.set("mixLevelWithAnchor", Value::String(text.into()));
        m.set("mixLink", Value::Bool(true));
        m.set("mixMute", Value::Bool(false));
        m.set("mixDisabled", Value::Bool(false));
        m
    }

    fn tree() -> Node {
        let mut root = Node::new("Rodecaster");
        for id in 0..2 {
            let mut s = Node::new("INPUTSOURCE");
            s.set("inputId", Value::Int(id));
            root.children.push(s);
        }
        for i in 0..2 * OUTPUTS {
            root.children.push(mix(if i < OUTPUTS { "0.5|0.5" } else { "-1|0" }));
        }
        for i in 0..OUTPUTS {
            let mut m = Node::new("MIXMINUSES");
            m.set("outputMixMinus", Value::Int(i32::from(i == 6)));
            root.children.push(m);
        }
        root
    }

    #[test]
    fn blocks_follow_sources() {
        let tree = tree();
        assert_eq!(outputs_per_source(&tree), OUTPUTS);
        let m = matrix(&tree);
        assert_eq!(m.len(), 2);
        assert!(m[0].cells.iter().all(MixCell::audible));
        assert!(m[1].cells.iter().all(|c| c.off() && !c.audible()));
        assert_eq!(m[1].cells[3].path, vec![2 + OUTPUTS + 3]);
        assert_eq!(mix_path(&tree, 1, 3), Some(vec![2 + OUTPUTS + 3]));
        assert_eq!(mix_path(&tree, 1, OUTPUTS), None);
    }

    #[test]
    fn uneven_blocks_give_no_matrix() {
        let mut tree = tree();
        tree.children.push(mix("0|0"));
        assert_eq!(outputs_per_source(&tree), 0);
        assert!(matrix(&tree).is_empty());
    }

    #[test]
    fn mix_minus_keeps_the_integer_kind() {
        let tree = tree();
        assert!(mix_minuses(&tree)[6].enabled);
        assert_eq!(
            mix_minus_toggle(&tree, 6),
            Some(Change::PropertyChanged {
                path: vec![2 + 2 * OUTPUTS + 6],
                name: "outputMixMinus".into(),
                value: Value::Int(0)
            })
        );
    }

    #[test]
    fn names_cover_every_output() {
        assert!(OUTPUT_INFO.iter().enumerate().all(|(i, o)| o.index == i));
        assert_eq!(output_info(20).confidence, Confidence::None);
    }

    #[test]
    fn negative_levels_are_off_with_their_magnitude() {
        let cell = MixCell::from_node(vec![0], 0, &mix("-0.921266|0.503937"));
        assert!(cell.off());
        assert!((cell.magnitude() - 0.921_266).abs() < 1e-6);
    }
}
