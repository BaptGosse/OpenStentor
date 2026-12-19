//! Mixes and outputs: the source × output matrix (`MIX`), the mode of each output (`MIXMINUSES`),
//! headphone outputs (`HEADPHONE`), monitor and Bluetooth outputs (`OUTPUT`), the ducker
//! (`DUCKER`), emergency mute (`EMERGENCYMUTE`), Streamer X mixes (`STREAMERXMIXPRESET`,
//! `STREAMERXSTREAMMIX`, `AUDIO.activeStreamerXMixPreset`) and the RØDECaster sync mirror
//! (`RCSYNCMIX`, `RCSYNCMIXMINUES`).
//!
//! `MIX` nodes come in one block per input source, in `inputId` order, with one node per output
//! (13 on firmware 1.7.7, see [`OutputKind`]). Each node holds `"level|anchor"` (see
//! [`crate::level::Anchored`]): the anchor is the position of the fader, the level is what the
//! output receives. A level below zero is an offset that ends below zero, heard as silence.
//!
//! A cell is linked (it follows the fader), unlinked (its level is its own) or disabled (the
//! source is left out of the output). One button cycles a cell through those three states:
//! [`cell_cycle_writes`] gives the requests of one press. A custom cell has no audible effect unless
//! its output is in custom mode.

use openstentor_i18n::{tr, tr_noop};
use openstentor_protocol::{Change, Node, Value};

use crate::codes::{Certainty, Coded, coded_enum};
use crate::controls::trigger_change;
use crate::inputs;
use crate::level::Anchored;
use crate::mix_profiles::heard;

/// Outputs per source on firmware 1.7.7.
pub const OUTPUTS: usize = 13;

/// Range of `DUCKER.duckerDepth` offered, in dB. The console accepts lower values.
pub const DUCKER_DEPTH_DB: (f64, f64) = (-12.0, 0.0);

/// Half a step of a fader: levels closer than that are the same one.
pub const HALF_STEP: f32 = 0.5 / 127.0;

/// What the rounding of the console can change in a level.
const ROUNDING: f32 = 1e-5;

/// Step of the ducker depth, in dB.
pub const DUCKER_STEP_DB: f64 = 0.1;

coded_enum! {
    /// `outputMixMinus`: what an output plays.
    pub enum OutputMode {
        0 => MainMix, tr_noop!("Main mix"), Confirmed;
        1 => MixMinus, tr_noop!("Mix-minus"), Confirmed;
        2 => Custom, tr_noop!("Custom mix"), Confirmed;
    }
}

coded_enum! {
    /// `outputMultiMode`: USB 1 multitrack, with the standard or the expanded USB 1 input.
    pub enum MultitrackMode {
        0 => Off, tr_noop!("Off"), Confirmed;
        1 => PreFader, tr_noop!("Pre-fader"), Confirmed;
        2 => PostFader, tr_noop!("Post-fader"), Confirmed;
        3 => OffExpanded, tr_noop!("Off, expanded inputs"), Confirmed;
        4 => PreFaderExpanded, tr_noop!("Pre-fader, expanded inputs"), Confirmed;
        5 => PostFaderExpanded, tr_noop!("Post-fader, expanded inputs"), Confirmed;
    }
}

impl MultitrackMode {
    pub fn is_expanded(self) -> bool {
        matches!(self.code(), 3..=5)
    }

    pub fn is_pre_fader(self) -> bool {
        matches!(self.code(), 1 | 4)
    }
}

coded_enum! {
    /// `recordingMultitrackMode`: tracks recorded one by one.
    pub enum RecordingMultitrack {
        0 => Off, tr_noop!("Off"), Confirmed;
        1 => PreFader, tr_noop!("Pre-fader"), Confirmed;
        2 => PostFader, tr_noop!("Post-fader"), Confirmed;
    }
}

coded_enum! {
    /// `headphoneType`.
    pub enum HeadphoneType {
        0 => Nth100, "RØDE NTH-100", Confirmed;
        1 => HighSensitivity, tr_noop!("High sensitivity"), Confirmed;
        2 => LowSensitivity, tr_noop!("Low sensitivity"), Confirmed;
    }
}

/// What one column of the matrix feeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputKind {
    /// Headphones 1 to 4 (a Duo has the first two and keeps the numbering).
    Headphones(u8),
    Monitor,
    Recording,
    Bluetooth,
    Usb1,
    Usb1Chat,
    Usb2,
    /// CallMe 1 to 3.
    CallMe(u8),
    /// An output beyond the 13 known ones.
    Other(usize),
}

impl OutputKind {
    pub fn from_index(index: usize) -> OutputKind {
        match index {
            0..=3 => OutputKind::Headphones(index as u8 + 1),
            4 => OutputKind::Monitor,
            5 => OutputKind::Recording,
            6 => OutputKind::Bluetooth,
            7 => OutputKind::Usb1,
            8 => OutputKind::Usb1Chat,
            9 => OutputKind::Usb2,
            10..=12 => OutputKind::CallMe(index as u8 - 9),
            other => OutputKind::Other(other),
        }
    }

    pub fn index(self) -> usize {
        match self {
            OutputKind::Headphones(n) => usize::from(n) - 1,
            OutputKind::Monitor => 4,
            OutputKind::Recording => 5,
            OutputKind::Bluetooth => 6,
            OutputKind::Usb1 => 7,
            OutputKind::Usb1Chat => 8,
            OutputKind::Usb2 => 9,
            OutputKind::CallMe(n) => usize::from(n) + 9,
            OutputKind::Other(i) => i,
        }
    }

    pub fn certainty(self) -> Certainty {
        match self {
            OutputKind::CallMe(2 | 3) => Certainty::Likely,
            OutputKind::Other(_) => Certainty::Unknown,
            _ => Certainty::Confirmed,
        }
    }

    /// Name of the person or the place that listens, in plain words and in the language in force.
    pub fn plain_name(self) -> String {
        match self {
            OutputKind::Headphones(n) => tr!("Headphones {number}", number = n),
            OutputKind::Monitor => tr!("Speakers"),
            OutputKind::Recording => tr!("Recording"),
            OutputKind::Bluetooth => tr!("Bluetooth"),
            OutputKind::Usb1 => tr!("Computer"),
            OutputKind::Usb1Chat => tr!("Chat"),
            OutputKind::Usb2 => tr!("Second computer"),
            OutputKind::CallMe(n) => tr!("Caller {number}", number = n),
            OutputKind::Other(i) => tr!("Output {number}", number = i + 1),
        }
    }

    /// What the person or the place that listens hears, in one sentence, in the language in force.
    /// Recording is the stereo mix the console writes; separate tracks do not follow this output.
    pub fn purpose(self) -> String {
        match self {
            OutputKind::Headphones(n) => tr!(
                "What comes out of headphone socket {number} of the console, not of headphones connected to the computer.",
                number = n
            ),
            OutputKind::Monitor => tr!("Heard in the room, through the speakers."),
            OutputKind::Recording => tr!("The stereo mix that the console records on its card."),
            OutputKind::Bluetooth => tr!("Heard by the phone connected over Bluetooth, so by a caller."),
            OutputKind::Usb1 => {
                tr!("Sent to the computer on USB 1: what OBS, a stream or a recorder there receives.")
            }
            OutputKind::Usb1Chat => {
                tr!("Sent to the call program on the computer: what your remote guest hears.")
            }
            OutputKind::Usb2 => tr!("Sent to the computer on USB 2."),
            OutputKind::CallMe(n) => tr!("Heard by the guest of call {number}.", number = n),
            OutputKind::Other(_) => String::new(),
        }
    }

    /// [`OutputKind::plain_name`] in few letters, to print under the key of the output.
    pub fn key_name(self) -> String {
        match self {
            OutputKind::Recording => tr!("under an output key" => "Recording"),
            OutputKind::Monitor => tr!("under an output key" => "Speakers"),
            other => other.plain_name(),
        }
    }

    /// Whether the output leads to someone or something that is also a source, so that it can
    /// leave that source out to avoid echo.
    pub fn supports_mix_minus(self) -> bool {
        matches!(
            self,
            OutputKind::Bluetooth
                | OutputKind::Usb1
                | OutputKind::Usb1Chat
                | OutputKind::Usb2
                | OutputKind::CallMe(_)
        )
    }

    /// The source a mix-minus output leaves out: the one that comes from the same place. Likely:
    /// inferred from the defaults of the console, not observed.
    pub fn echo_source(self) -> Option<i64> {
        match self {
            OutputKind::Usb1 => Some(7),
            OutputKind::Usb1Chat => Some(8),
            OutputKind::Usb2 => Some(9),
            OutputKind::Bluetooth => Some(10),
            OutputKind::CallMe(n) => Some(15 + i64::from(n)),
            _ => None,
        }
    }

    /// The modes the output offers, in the order of the console's menu.
    pub fn modes(self) -> &'static [OutputMode] {
        if self.supports_mix_minus() {
            &[OutputMode::MainMix, OutputMode::MixMinus, OutputMode::Custom]
        } else {
            &[OutputMode::MainMix, OutputMode::Custom]
        }
    }

    pub fn is_headphones(self) -> bool {
        matches!(self, OutputKind::Headphones(_))
    }
}

/// Name of one column of the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputInfo {
    pub index: usize,
    pub kind: OutputKind,
    pub name: &'static str,
    pub short: &'static str,
    pub certainty: Certainty,
}

const NAMES: [(&str, &str); OUTPUTS] = [
    ("Headphones 1", "HP 1"),
    ("Headphones 2", "HP 2"),
    ("Headphones 3", "HP 3"),
    ("Headphones 4", "HP 4"),
    ("Monitor", "Mon"),
    ("Recording", "Rec"),
    ("Bluetooth", "BT"),
    ("USB 1", "USB 1"),
    ("USB 1 chat", "Chat"),
    ("USB 2", "USB 2"),
    ("CallMe 1", "Call 1"),
    ("CallMe 2", "Call 2"),
    ("CallMe 3", "Call 3"),
];

/// Name of output `index`; outputs beyond the known 13 get a generic name.
pub fn output_info(index: usize) -> OutputInfo {
    let kind = OutputKind::from_index(index);
    let (name, short) = NAMES.get(index).copied().unwrap_or(("Output", "Out"));
    OutputInfo { index, kind, name, short, certainty: kind.certainty() }
}

/// Which of the outputs the console has, for a layout (a Duo lacks headphones 3 and 4).
pub fn available_outputs(layout: &crate::layout::Layout) -> Vec<OutputInfo> {
    (0..layout.outputs).filter(|i| layout.has_output(*i)).map(output_info).collect()
}

/// State of one cell of the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellState {
    /// Follows the fader (`mixLink`).
    Linked,
    /// Has its own level.
    Unlinked,
    /// The source is left out of this output (`mixDisabled`).
    Disabled,
}

impl CellState {
    pub fn label(self) -> &'static str {
        match self {
            CellState::Linked => tr_noop!("Follows the fader"),
            CellState::Unlinked => tr_noop!("Own level"),
            CellState::Disabled => tr_noop!("Off"),
        }
    }

    /// [`CellState::label`] in the language in force, for the screen.
    pub fn shown(self) -> String {
        openstentor_i18n::translate("", self.label())
    }

    /// The state after one press of the cell's button.
    pub fn next(self) -> CellState {
        match self {
            CellState::Linked => CellState::Unlinked,
            CellState::Unlinked => CellState::Disabled,
            CellState::Disabled => CellState::Linked,
        }
    }
}

/// State of a `MIX` (or `RCSYNCMIX`) node: disabled wins, then unlinked; a missing `mixLink` is
/// linked.
pub fn cell_state(node: &Node) -> CellState {
    if flag(node, "mixDisabled") == Some(true) {
        CellState::Disabled
    } else if flag(node, "mixLink") == Some(false) {
        CellState::Unlinked
    } else {
        CellState::Linked
    }
}

/// One `MIX` (or `RCSYNCMIX`) node.
#[derive(Clone, Debug, PartialEq)]
pub struct MixCell {
    pub path: Vec<usize>,
    pub output: usize,
    /// `mixLevelWithAnchor`; `None` when missing or unreadable.
    pub value: Option<Anchored>,
    pub state: CellState,
    /// `mixMute`.
    pub muted: bool,
}

impl MixCell {
    fn from_node(path: Vec<usize>, output: usize, node: &Node) -> MixCell {
        MixCell {
            path,
            output,
            value: Anchored::from_node(node),
            state: cell_state(node),
            muted: flag(node, "mixMute").unwrap_or(false),
        }
    }

    pub fn linked(&self) -> bool {
        self.state == CellState::Linked
    }

    pub fn disabled(&self) -> bool {
        self.state == CellState::Disabled
    }

    /// Level the output receives, 0 to 1 (silence is 0), for drawing.
    pub fn position(&self) -> f32 {
        self.value.map_or(0.0, Anchored::position)
    }

    /// Level in decibels, `-inf` for silence.
    pub fn db(&self) -> f64 {
        self.value.map_or(f64::NEG_INFINITY, Anchored::db)
    }

    /// The level is zero or below: nothing is heard whatever the other flags say.
    pub fn silent(&self) -> bool {
        self.value.is_none_or(Anchored::silent)
    }

    /// Whether the output receives the source: audible level, not muted, not disabled.
    pub fn audible(&self) -> bool {
        !self.silent() && !self.muted && !self.disabled()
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
pub struct OutputRouting {
    pub path: Vec<usize>,
    pub output: usize,
    pub mode: Option<OutputMode>,
}

/// Former name of [`OutputRouting`].
pub type MixMinus = OutputRouting;

impl OutputRouting {
    pub fn is_mix_minus(&self) -> bool {
        self.mode == Some(OutputMode::MixMinus)
    }

    pub fn is_custom(&self) -> bool {
        self.mode == Some(OutputMode::Custom)
    }
}

fn routing_list(tree: &Node, name: &str) -> Vec<OutputRouting> {
    tree.children_named(name)
        .enumerate()
        .map(|(output, (i, node))| OutputRouting {
            path: vec![i],
            output,
            mode: node.prop("outputMixMinus").and_then(Value::as_i64).map(OutputMode::from_code),
        })
        .collect()
}

pub fn mix_minuses(tree: &Node) -> Vec<OutputRouting> {
    routing_list(tree, "MIXMINUSES")
}

/// Mode of output `output`.
pub fn output_mode(tree: &Node, output: usize) -> Option<OutputMode> {
    tree.children_named("MIXMINUSES")
        .nth(output)?
        .1
        .prop("outputMixMinus")?
        .as_i64()
        .map(OutputMode::from_code)
}

/// One `HEADPHONE` node.
#[derive(Clone, Debug, PartialEq)]
pub struct Headphone {
    pub path: Vec<usize>,
    pub index: usize,
    pub kind: Option<HeadphoneType>,
    /// `headphoneColour` as `0xAARRGGBB`.
    pub colour: Option<u32>,
    /// Position of the matching knob, 0 to 1 (`POT.potLevel` over `potMax`, likely).
    pub knob: Option<f64>,
}

pub fn headphones(tree: &Node) -> Vec<Headphone> {
    let pots: Vec<f64> = tree
        .find("PHYSICALINTERFACE")
        .map(|(_, panel)| {
            panel
                .children_named("POT")
                .map(|(_, pot)| {
                    let level = number(pot, "potLevel").unwrap_or(0.0);
                    let max = number(pot, "potMax").filter(|m| *m > 0.0).unwrap_or(127.0);
                    (level / max).clamp(0.0, 1.0)
                })
                .collect()
        })
        .unwrap_or_default();
    let present = crate::layout::Layout::of(tree).headphones;
    tree.children_named("HEADPHONE")
        .enumerate()
        .take(present)
        .map(|(index, (i, node))| Headphone {
            path: vec![i],
            index,
            kind: HeadphoneType::read(node, "headphoneType"),
            colour: node.prop("headphoneColour").and_then(Value::as_str).and_then(inputs::parse_colour),
            knob: pots.get(index).copied(),
        })
        .collect()
}

/// Monitor (speaker) output, from `OUTPUT.outputMon*`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Monitor {
    /// `outputMonLevel`, 0 to 1.
    pub level: Option<f64>,
    pub muted: Option<bool>,
    /// Mute the monitors while a microphone is live (setting).
    pub auto_mute: Option<bool>,
    /// The auto-mute is currently in effect.
    pub auto_mute_active: Option<bool>,
    /// `outputMonFixed`. Read-only: writing it can open the speakers.
    pub fixed: Option<bool>,
}

/// Bluetooth output, from `OUTPUT.outputBT*`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BluetoothOut {
    /// `outputBTLevel`, 0 to 1.
    pub level: Option<f64>,
    pub muted: Option<bool>,
    pub auto_mute: Option<bool>,
    pub auto_mute_active: Option<bool>,
}

/// The `OUTPUT` node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outputs {
    pub path: Option<Vec<usize>>,
    pub monitor: Monitor,
    pub bluetooth: BluetoothOut,
    pub multitrack: Option<MultitrackMode>,
    pub multitrack_bypass: Option<bool>,
    /// `outputPrefader`: solo is heard before the fader.
    pub prefader: Option<bool>,
    pub recording_multitrack: Option<RecordingMultitrack>,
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
        multitrack: MultitrackMode::read(node, "outputMultiMode"),
        multitrack_bypass: flag(node, "outputMultiBypass"),
        prefader: flag(node, "outputPrefader"),
        recording_multitrack: RecordingMultitrack::read(node, "recordingMultitrackMode"),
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
    pub mix_minuses: Vec<OutputRouting>,
    /// `RCSYNCMIX` blocks, one per sync source, `mix_minuses.len()` outputs each.
    pub blocks: Vec<SourceMix>,
    /// `SYSTEM.rcSyncState`.
    pub state: Option<i64>,
}

pub fn rc_sync(tree: &Node) -> RcSync {
    let mix_minuses = routing_list(tree, "RCSYNCMIXMINUES");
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
    pub mix_minuses: Vec<OutputRouting>,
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

fn property(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

/// The requests that leave `from`, one press of the cell button.
fn leave(tree: &Node, path: &[usize], from: CellState) -> Vec<Change> {
    match from {
        CellState::Linked => vec![trigger_change(tree, path, "mixUnlinkRequest", Value::Bool(true))],
        CellState::Unlinked => vec![property(path, "mixDisabled", Value::Bool(true))],
        CellState::Disabled => vec![
            trigger_change(tree, path, "mixLinkRequest", Value::Bool(true)),
            property(path, "mixDisabled", Value::Bool(false)),
        ],
    }
}

/// One press of a cell's button: linked to unlinked (`mixUnlinkRequest`), unlinked to disabled
/// (`mixDisabled` true), disabled to linked (`mixLinkRequest`, then `mixDisabled` false).
pub fn cell_cycle_writes(tree: &Node, source: i64, output: usize) -> Vec<Change> {
    let Some(path) = mix_path(tree, source, output) else { return Vec::new() };
    let Some(node) = tree.at(&path) else { return Vec::new() };
    leave(tree, &path, cell_state(node))
}

/// The presses needed to bring a cell to `target`, at most two. Nothing when it is there. An
/// unlinked cell goes back to its fader with the one request that hands it back.
pub fn cell_state_writes(tree: &Node, source: i64, output: usize, target: CellState) -> Vec<Change> {
    let Some(path) = mix_path(tree, source, output) else { return Vec::new() };
    let Some(node) = tree.at(&path) else { return Vec::new() };
    let mut state = cell_state(node);
    if state == CellState::Unlinked && target == CellState::Linked {
        return vec![trigger_change(tree, &path, "mixLinkRequest", Value::Bool(true))];
    }
    let mut writes = Vec::new();
    while state != target {
        writes.extend(leave(tree, &path, state));
        state = state.next();
    }
    writes
}

/// Sets the level of an unlinked cell of a custom mix to `position` (0 to 1), keeping its anchor.
/// `None` unless the cell exists and has its own level.
pub fn cell_level_write(tree: &Node, source: i64, output: usize, position: f32) -> Option<Change> {
    let path = mix_path(tree, source, output)?;
    let node = tree.at(&path)?;
    if cell_state(node) != CellState::Unlinked {
        return None;
    }
    let at = Anchored::from_node(node)?;
    Some(property(&path, "mixLevelWithAnchor", at.with_level(position.clamp(0.0, 1.0)).value()))
}

/// Writes to send in order, with the consent some of them need.
#[derive(Clone, Debug, Default, PartialEq)]
#[must_use]
pub struct MixEdit {
    pub changes: Vec<Change>,
    /// A cell gets its own level in the same batch as the request that unlinks it. Whoever sends the
    /// batch waits for the console to unlink the cell before the level, or the guard needs
    /// [`crate::guard::Danger::CellLevel`] held meanwhile.
    pub cell_levels: bool,
}

impl MixEdit {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// The consents to hold while the writes are sent.
    pub fn dangers(&self) -> Vec<crate::guard::Danger> {
        if self.cell_levels { vec![crate::guard::Danger::CellLevel] } else { Vec::new() }
    }

    fn of(changes: Vec<Change>) -> MixEdit {
        MixEdit { changes, cell_levels: false }
    }
}

/// Gives a cell its own level: unlinks it if needed, then writes `position` (0 to 1) with the
/// anchor kept. Only for an output in custom mode: elsewhere the level would have no effect and
/// would set a physical channel apart from its fader.
pub fn cell_level_edit(tree: &Node, source: i64, output: usize, position: f32) -> Option<MixEdit> {
    if output_mode(tree, output) != Some(OutputMode::Custom) || !position.is_finite() {
        return None;
    }
    let path = mix_path(tree, source, output)?;
    let at = Anchored::from_node(tree.at(&path)?)?;
    let mut changes = cell_state_writes(tree, source, output, CellState::Unlinked);
    changes.push(property(&path, "mixLevelWithAnchor", at.with_level(position.clamp(0.0, 1.0)).value()));
    Some(MixEdit { changes, cell_levels: true })
}

/// Turns a source on in an output of custom mode (it follows its fader again) or off (left out).
/// Nothing for another mode and nothing when the cell is already there.
pub fn cell_power_edit(tree: &Node, source: i64, output: usize, on: bool) -> Option<MixEdit> {
    if output_mode(tree, output) != Some(OutputMode::Custom) {
        return None;
    }
    let path = mix_path(tree, source, output)?;
    let state = cell_state(tree.at(&path)?);
    let target = match (on, state) {
        (true, CellState::Disabled) => CellState::Linked,
        (false, CellState::Disabled) => return None,
        (true, _) => return None,
        (false, _) => CellState::Disabled,
    };
    Some(MixEdit::of(cell_state_writes(tree, source, output, target)))
}

/// Gives a cell back to its fader, in a custom mix.
pub fn cell_follow_edit(tree: &Node, source: i64, output: usize) -> Option<MixEdit> {
    if output_mode(tree, output) != Some(OutputMode::Custom) {
        return None;
    }
    let edit = MixEdit::of(cell_state_writes(tree, source, output, CellState::Linked));
    (!edit.is_empty()).then_some(edit)
}

/// Turns a source on or off on an output, whatever its mode. Outside custom mode the output first
/// becomes a custom mix that plays what it played, so the other sources are left as they are.
pub fn source_power_edit(tree: &Node, source: i64, output: usize, on: bool) -> Option<MixEdit> {
    if output_mode(tree, output) == Some(OutputMode::Custom) {
        return cell_power_edit(tree, source, output, on);
    }
    let mut memo = effective_memo(tree, output)?;
    let cell = memo.cells.iter_mut().find(|c| c.source == source)?;
    let target = if on { CellState::Linked } else { CellState::Disabled };
    if cell.state == target {
        return None;
    }
    cell.state = target;
    cell.level = None;
    Some(restore_edit(tree, &memo))
}

/// One cell, as it was or as it should be.
#[derive(Clone, Debug, PartialEq)]
pub struct CellMemo {
    pub source: i64,
    pub state: CellState,
    /// `level` of `mixLevelWithAnchor`, kept for an unlinked cell only.
    pub level: Option<f32>,
    /// Position of the fader when that level was read; none for a level that stands by itself.
    pub anchor: Option<f32>,
}

impl CellMemo {
    /// A cell that follows its fader or is off.
    pub fn plain(source: i64, state: CellState) -> CellMemo {
        CellMemo { source, state, level: None, anchor: None }
    }

    /// Whether `now` is this own level within `step`: the same level, or the same distance from
    /// the fader, which is what stays when the fader moves.
    fn keeps(&self, now: Anchored, step: f32) -> bool {
        let Some(level) = self.level else { return false };
        (now.level - level).abs() < step
            || self.anchor.is_some_and(|anchor| (now.offset() - (level - anchor)).abs() < step)
    }

    /// Whether `now`, as [`output_memo`] reads it, is still this cell. A fader that moved does not
    /// count.
    pub fn holds(&self, now: &CellMemo) -> bool {
        let level = match (self.level, now.level) {
            (Some(_), Some(level)) => {
                self.keeps(Anchored::new(level, now.anchor.unwrap_or(level)), HALF_STEP)
            }
            (was, is) => was == is,
        };
        self.source == now.source && self.state == now.state && level
    }
}

/// An output with its mode and cells: what a group of edits changes, to put back or to copy.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputMemo {
    pub output: usize,
    pub mode: Option<OutputMode>,
    pub cells: Vec<CellMemo>,
}

/// An output as stored.
pub fn output_memo(tree: &Node, output: usize) -> Option<OutputMemo> {
    let outputs = outputs_per_source(tree);
    if output >= outputs {
        return None;
    }
    let cells = matrix(tree)
        .iter()
        .filter_map(|block| {
            let cell = block.cells.get(output)?;
            let own = cell.value.filter(|_| cell.state == CellState::Unlinked);
            Some(CellMemo {
                source: block.source,
                state: cell.state,
                level: own.map(|v| v.level),
                anchor: own.map(|v| v.anchor),
            })
        })
        .collect();
    Some(OutputMemo { output, mode: output_mode(tree, output), cells })
}

/// An output as it is heard, written as a custom mix: what the main mix, a mix-minus or a custom
/// mix plays, cell by cell.
pub fn effective_memo(tree: &Node, output: usize) -> Option<OutputMemo> {
    let mut memo = output_memo(tree, output)?;
    let echo = OutputKind::from_index(output).echo_source();
    match memo.mode {
        Some(OutputMode::Custom) => {}
        Some(OutputMode::MixMinus) => {
            for cell in &mut memo.cells {
                let state = if Some(cell.source) == echo { CellState::Disabled } else { CellState::Linked };
                *cell = CellMemo::plain(cell.source, state);
            }
        }
        _ => {
            for cell in &mut memo.cells {
                *cell = CellMemo::plain(cell.source, CellState::Linked);
            }
        }
    }
    memo.mode = Some(OutputMode::Custom);
    Some(memo)
}

/// Puts an output back as `memo` says: its mode, then each cell, then the own level of the
/// unlinked ones. An output that starts to play its own mix does it last, once the cells are right:
/// it would be heard with the mix that was kept in them otherwise. An own level that only went along
/// with its fader is left alone; one that has to be written is written as it was heard.
pub fn restore_edit(tree: &Node, memo: &OutputMemo) -> MixEdit {
    let mut edit = MixEdit::default();
    let mut mode = memo
        .mode
        .filter(|m| output_mode(tree, memo.output) != Some(*m))
        .and_then(|m| output_mode_write(tree, memo.output, m));
    if memo.mode != Some(OutputMode::Custom) {
        edit.changes.extend(mode.take());
    }
    for cell in &memo.cells {
        let Some(path) = mix_path(tree, cell.source, memo.output) else { continue };
        edit.changes.extend(cell_state_writes(tree, cell.source, memo.output, cell.state));
        let Some(node) = tree.at(&path) else { continue };
        if let (CellState::Unlinked, Some(level), Some(at)) =
            (cell.state, cell.level, Anchored::from_node(node))
            && (cell_state(node) != CellState::Unlinked || !cell.keeps(at, ROUNDING))
        {
            edit.changes.push(property(&path, "mixLevelWithAnchor", at.with_level(level).value()));
            edit.cell_levels = true;
        }
    }
    edit.changes.extend(mode);
    edit
}

/// The console once it has carried out `changes`, which it does not only by storing them: a cell
/// that is asked to follow its fader or to leave it does so.
pub fn carried_out(tree: &Node, changes: &[Change]) -> Node {
    let mut after = Some(tree.clone());
    for change in changes {
        openstentor_protocol::apply(&mut after, change);
        let Change::PropertyChanged { path, name, .. } = change else { continue };
        let linked = match name.as_str() {
            "mixLinkRequest" => true,
            "mixUnlinkRequest" => false,
            _ => continue,
        };
        if let Some(cell) = after.as_mut().and_then(|t| t.at_mut(path)) {
            cell.set("mixLink", Value::Bool(linked));
            if linked && let Some(at) = Anchored::from_node(cell) {
                cell.set("mixLevelWithAnchor", Anchored::new(at.anchor, at.anchor).value());
            }
        }
    }
    after.unwrap_or_default()
}

impl OutputMemo {
    /// Whether the output is still like this on `tree`: same mode, same cells, and own levels that
    /// differ by less than half a step of a fader or went along with their fader.
    pub fn holds(&self, tree: &Node) -> bool {
        let Some(now) = output_memo(tree, self.output) else { return false };
        now.mode == self.mode
            && now.cells.len() == self.cells.len()
            && self.cells.iter().zip(&now.cells).all(|(was, is)| was.holds(is))
    }
}

/// Whether an output plays a source, at any level.
pub fn source_on(tree: &Node, source: i64, output: usize) -> bool {
    effective_memo(tree, output)
        .is_some_and(|memo| memo.cells.iter().any(|c| c.source == source && c.state != CellState::Disabled))
}

/// The source that comes from `output`, when that output starts to play it between `before` and
/// `after`, two states of the console: whoever is there starts to hear themselves.
pub fn starts_echo(before: &Node, after: &Node, output: usize) -> Option<i64> {
    let echo = OutputKind::from_index(output).echo_source()?;
    let own = |tree: &Node| heard(tree, output).into_iter().find(|(source, _)| *source == echo);
    let ((_, now), (_, then)) = (own(before)?, own(after)?);
    now.starts(then).then_some(echo)
}

/// Turns the source that comes from the output of `memo` off when that output does not play it now,
/// whatever its mode: whoever is there would start to hear themselves. Gives that source.
pub fn keep_echo_out(tree: &Node, memo: &mut OutputMemo) -> Option<i64> {
    let echo = OutputKind::from_index(memo.output).echo_source()?;
    let after = carried_out(tree, &restore_edit(tree, memo).changes);
    starts_echo(tree, &after, memo.output)?;
    let cell = memo.cells.iter_mut().find(|c| c.source == echo)?;
    *cell = CellMemo::plain(echo, CellState::Disabled);
    Some(echo)
}

/// What output `to` is to play to copy output `from`, with the source that [`keep_echo_out`] turned
/// off.
pub fn copy_memo(tree: &Node, from: usize, to: usize) -> Option<(OutputMemo, Option<i64>)> {
    if from == to {
        return None;
    }
    let mut memo = effective_memo(tree, from)?;
    output_memo(tree, to)?;
    memo.output = to;
    for cell in &mut memo.cells {
        cell.anchor = None;
    }
    let echo = keep_echo_out(tree, &mut memo);
    Some((memo, echo))
}

/// Makes output `to` play what output `from` plays, as a custom mix.
pub fn copy_output_edit(tree: &Node, from: usize, to: usize) -> Option<MixEdit> {
    copy_memo(tree, from, to).map(|(memo, _)| restore_edit(tree, &memo))
}

/// An output whose cells all follow their fader again and that keeps its mode, with the source that
/// [`keep_echo_out`] turned off.
pub fn reset_memo(tree: &Node, output: usize) -> Option<(OutputMemo, Option<i64>)> {
    let mut memo = output_memo(tree, output)?;
    memo.mode = None;
    for cell in &mut memo.cells {
        *cell = CellMemo::plain(cell.source, CellState::Linked);
    }
    let echo = keep_echo_out(tree, &mut memo);
    Some((memo, echo))
}

/// Makes every cell of an output follow its fader again; the output keeps its mode.
pub fn reset_output_edit(tree: &Node, output: usize) -> Option<MixEdit> {
    reset_memo(tree, output).map(|(memo, _)| restore_edit(tree, &memo))
}

/// Writes `mode` to output `output`, keeping the number kind the console stores.
pub fn output_mode_write(tree: &Node, output: usize, mode: OutputMode) -> Option<Change> {
    if matches!(mode, OutputMode::Unknown(_)) {
        return None;
    }
    let (i, node) = tree.children_named("MIXMINUSES").nth(output)?;
    let value = match node.prop("outputMixMinus") {
        Some(Value::Double(_)) => Value::Double(mode.code() as f64),
        Some(Value::Int64(_)) => Value::Int64(mode.code()),
        _ => mode.value(),
    };
    Some(property(&[i], "outputMixMinus", value))
}

/// Switches an output between the main mix and mix-minus (a custom mix goes back to the main mix).
pub fn mix_minus_toggle(tree: &Node, output: usize) -> Option<Change> {
    let mode = if output_mode(tree, output) == Some(OutputMode::MixMinus) {
        OutputMode::MainMix
    } else {
        OutputMode::MixMinus
    };
    output_mode_write(tree, output, mode)
}

/// Sets the type of headphones plugged into `index`, announcing the types that raise the output.
pub fn headphone_type_plan(tree: &Node, index: usize, kind: HeadphoneType) -> Option<crate::guard::Plan> {
    if matches!(kind, HeadphoneType::Unknown(_)) {
        return None;
    }
    if index >= crate::layout::Layout::of(tree).headphones {
        return None;
    }
    let (i, _) = tree.children_named("HEADPHONE").nth(index)?;
    let risks = if kind == HeadphoneType::HighSensitivity {
        vec![crate::guard::Risk::LouderHeadphones { output: index }]
    } else {
        Vec::new()
    };
    Some(crate::guard::Plan { changes: vec![property(&[i], "headphoneType", kind.value())], risks })
}

/// Switches of the `OUTPUT` node that may be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputSwitch {
    MonitorMute,
    MonitorAutoMute,
    BluetoothMute,
    BluetoothAutoMute,
    /// `outputPrefader`: solo is heard before the fader.
    SoloPrefader,
}

impl OutputSwitch {
    pub fn property(self) -> &'static str {
        match self {
            OutputSwitch::MonitorMute => "outputMonMute",
            OutputSwitch::MonitorAutoMute => "outputMonAutoMute",
            OutputSwitch::BluetoothMute => "outputBTMute",
            OutputSwitch::BluetoothAutoMute => "outputBTAutoMute",
            OutputSwitch::SoloPrefader => "outputPrefader",
        }
    }
}

pub fn output_switch_write(tree: &Node, switch: OutputSwitch, on: bool) -> Option<Change> {
    let (path, node) = child(tree, "OUTPUT")?;
    let name = switch.property();
    Some(Change::PropertyChanged { path, name: name.into(), value: switch_value(node.prop(name), on) })
}

pub fn output_switch_toggle(tree: &Node, switch: OutputSwitch) -> Option<Change> {
    let on = flag(child(tree, "OUTPUT")?.1, switch.property()).unwrap_or(false);
    output_switch_write(tree, switch, !on)
}

/// Bluetooth output level, 0 to 1.
pub fn bluetooth_level_write(tree: &Node, level: f64) -> Option<Change> {
    let (path, _) = child(tree, "OUTPUT")?;
    let level = if level.is_finite() { level.clamp(0.0, 1.0) } else { return None };
    Some(Change::PropertyChanged { path, name: "outputBTLevel".into(), value: Value::Double(level) })
}

/// Ducker depth in dB, clamped to [`DUCKER_DEPTH_DB`] and rounded to [`DUCKER_STEP_DB`].
pub fn ducker_depth_write(tree: &Node, db: f64) -> Option<Change> {
    let (path, _) = child(tree, "DUCKER")?;
    if !db.is_finite() {
        return None;
    }
    let db = (db.clamp(DUCKER_DEPTH_DB.0, DUCKER_DEPTH_DB.1) / DUCKER_STEP_DB).round() * DUCKER_STEP_DB;
    let db = (db * 10.0).round() / 10.0;
    Some(Change::PropertyChanged { path, name: "duckerDepth".into(), value: Value::Double(db) })
}

/// Selects a Streamer X preset; `None` for an empty slot.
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

/// Fixed level on the monitor output. Both directions can open the speakers, so the plan always
/// carries the risk; the write needs [`crate::guard::Danger::LoudOutput`].
pub fn monitor_fixed_plan(tree: &Node, fixed: bool) -> Option<crate::guard::Plan> {
    let (path, node) = child(tree, "OUTPUT")?;
    if flag(node, "outputMonFixed") == Some(fixed) {
        return None;
    }
    Some(crate::guard::Plan {
        changes: vec![Change::PropertyChanged {
            path,
            name: "outputMonFixed".into(),
            value: switch_value(node.prop("outputMonFixed"), fixed),
        }],
        risks: vec![crate::guard::Risk::OpensSpeakers { fixed }],
    })
}

/// USB 1 multitrack mode. The console leaves the USB bus and comes back, so the plan carries the
/// risk; the write needs [`crate::guard::Danger::UsbReenumerate`]. `None` when it is the mode
/// already in use.
pub fn multitrack_plan(tree: &Node, mode: MultitrackMode) -> Option<crate::guard::Plan> {
    if matches!(mode, MultitrackMode::Unknown(_)) {
        return None;
    }
    let (path, node) = child(tree, "OUTPUT")?;
    let current = node.prop("outputMultiMode");
    if current.and_then(Value::as_i64) == Some(mode.code()) {
        return None;
    }
    Some(crate::guard::Plan {
        changes: vec![Change::PropertyChanged {
            path,
            name: "outputMultiMode".into(),
            value: coded_value(current, mode.code()),
        }],
        risks: vec![crate::guard::Risk::UsbReconnect],
    })
}

/// How the recording keeps its tracks.
pub fn recording_multitrack_write(tree: &Node, mode: RecordingMultitrack) -> Option<Change> {
    if matches!(mode, RecordingMultitrack::Unknown(_)) {
        return None;
    }
    let (path, node) = child(tree, "OUTPUT")?;
    Some(Change::PropertyChanged {
        path,
        name: "recordingMultitrackMode".into(),
        value: coded_value(node.prop("recordingMultitrackMode"), mode.code()),
    })
}

/// Tracks without processing, for the pre-fader modes.
pub fn multitrack_bypass_write(tree: &Node, on: bool) -> Option<Change> {
    let (path, node) = child(tree, "OUTPUT")?;
    Some(Change::PropertyChanged {
        path,
        name: "outputMultiBypass".into(),
        value: switch_value(node.prop("outputMultiBypass"), on),
    })
}

/// Whether a Streamer X is the device behind the tree. Likely: it has 10 cells per source instead
/// of 13, which no other device was seen with.
pub fn streamer_x_present(tree: &Node) -> bool {
    outputs_per_source(tree) == 10
}

fn coded_value(current: Option<&Value>, code: i64) -> Value {
    match current {
        Some(Value::Double(_)) => Value::Double(code as f64),
        Some(Value::Int64(_)) => Value::Int64(code),
        _ => Value::Int(i32::try_from(code).unwrap_or_default()),
    }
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
    use crate::controls::{trigger_flag, trigger_request};
    use crate::guard::Risk;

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

    fn names(changes: &[Change]) -> Vec<&str> {
        changes
            .iter()
            .filter_map(|c| match c {
                Change::PropertyChanged { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn blocks_follow_sources() {
        let tree = tree();
        assert_eq!(outputs_per_source(&tree), OUTPUTS);
        let m = matrix(&tree);
        assert_eq!(m.len(), 2);
        assert!(m[0].cells.iter().all(MixCell::audible));
        assert!(m[1].cells.iter().all(|c| c.silent() && !c.audible()));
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
    fn outputs_follow_the_console_order() {
        let kinds: Vec<_> = (0..OUTPUTS).map(|i| output_info(i).kind).collect();
        assert_eq!(kinds[0], OutputKind::Headphones(1));
        assert_eq!(kinds[3], OutputKind::Headphones(4));
        assert_eq!(kinds[4], OutputKind::Monitor);
        assert_eq!(kinds[6], OutputKind::Bluetooth);
        assert_eq!(kinds[8], OutputKind::Usb1Chat);
        assert_eq!(kinds[12], OutputKind::CallMe(3));
        for i in 0..40 {
            assert_eq!(OutputKind::from_index(i).index(), i);
        }
        assert_eq!(output_info(4).name, "Monitor");
        assert_eq!(output_info(5).name, "Recording");
        assert_eq!(output_info(11).certainty, Certainty::Likely);
        assert_eq!(output_info(10).certainty, Certainty::Confirmed);
        assert_eq!(output_info(20).certainty, Certainty::Unknown);
    }

    #[test]
    fn a_negative_level_is_silence_not_a_magnitude() {
        let cell = MixCell::from_node(vec![0], 0, &mix("-0.921266|0.503937"));
        assert!(cell.silent() && !cell.audible());
        assert_eq!(cell.position(), 0.0);
        assert_eq!(cell.db(), f64::NEG_INFINITY);
        let loud = MixCell::from_node(vec![0], 0, &mix("0.5|0.5"));
        assert!((loud.db() + 6.0).abs() < 1e-6);
    }

    #[test]
    fn output_modes_are_typed_and_written_with_the_stored_kind() {
        let tree = tree();
        assert_eq!(output_mode(&tree, 6), Some(OutputMode::MixMinus));
        assert_eq!(output_mode(&tree, 0), Some(OutputMode::MainMix));
        assert_eq!(output_mode(&tree, 40), None);
        assert!(mix_minuses(&tree)[6].is_mix_minus());
        let base = 2 + 2 * OUTPUTS;
        assert_eq!(
            output_mode_write(&tree, 4, OutputMode::Custom),
            Some(Change::PropertyChanged {
                path: vec![base + 4],
                name: "outputMixMinus".into(),
                value: Value::Int(2)
            })
        );
        assert_eq!(output_mode_write(&tree, 4, OutputMode::Unknown(9)), None);
        assert_eq!(
            mix_minus_toggle(&tree, 6),
            Some(Change::PropertyChanged {
                path: vec![base + 6],
                name: "outputMixMinus".into(),
                value: Value::Int(0)
            })
        );
        assert_eq!(OutputMode::from_code(5), OutputMode::Unknown(5));
    }

    #[test]
    fn a_cell_button_cycles_linked_unlinked_disabled() {
        let mut tree = tree();
        let path = mix_path(&tree, 0, 4).expect("cell");
        let linked = cell_cycle_writes(&tree, 0, 4);
        assert_eq!(names(&linked), ["mixUnlinkRequest"]);
        let Change::PropertyChanged { value, .. } = &linked[0] else { panic!("write") };
        assert_eq!(trigger_request(value), Some(Value::Bool(true)));
        assert_eq!(trigger_flag(value), Some(true));

        tree.at_mut(&path).expect("cell").set("mixLink", Value::Bool(false));
        let unlinked = cell_cycle_writes(&tree, 0, 4);
        assert_eq!(
            unlinked,
            vec![Change::PropertyChanged {
                path: path.clone(),
                name: "mixDisabled".into(),
                value: Value::Bool(true)
            }]
        );

        tree.at_mut(&path).expect("cell").set("mixDisabled", Value::Bool(true));
        let disabled = cell_cycle_writes(&tree, 0, 4);
        assert_eq!(names(&disabled), ["mixLinkRequest", "mixDisabled"]);
        assert!(matches!(&disabled[1], Change::PropertyChanged { value: Value::Bool(false), .. }));
        assert_eq!(cell_state(tree.at(&path).expect("cell")), CellState::Disabled);
        assert!(cell_cycle_writes(&tree, 9, 4).is_empty());
    }

    #[test]
    fn a_target_state_takes_at_most_two_presses() {
        let tree = tree();
        assert!(cell_state_writes(&tree, 0, 4, CellState::Linked).is_empty());
        assert_eq!(names(&cell_state_writes(&tree, 0, 4, CellState::Unlinked)), ["mixUnlinkRequest"]);
        assert_eq!(
            names(&cell_state_writes(&tree, 0, 4, CellState::Disabled)),
            ["mixUnlinkRequest", "mixDisabled"]
        );
        assert_eq!(CellState::Linked.next().next().next(), CellState::Linked);
        let mut own = tree.clone();
        let path = mix_path(&own, 0, 4).expect("cell");
        own.at_mut(&path).expect("cell").set("mixLink", Value::Bool(false));
        assert_eq!(names(&cell_state_writes(&own, 0, 4, CellState::Linked)), ["mixLinkRequest"]);
    }

    #[test]
    fn triggers_flip_between_two_writes_of_the_same_request() {
        let mut tree = tree();
        let path = mix_path(&tree, 0, 4).expect("cell");
        let first = cell_cycle_writes(&tree, 0, 4);
        let Change::PropertyChanged { value: first_value, .. } = &first[0] else { panic!("write") };
        tree.at_mut(&path).expect("cell").set("mixUnlinkRequest", first_value.clone());
        let second = cell_cycle_writes(&tree, 0, 4);
        let Change::PropertyChanged { value: second_value, .. } = &second[0] else { panic!("write") };
        assert_ne!(first_value, second_value);
        assert_eq!(trigger_flag(second_value), Some(false));
    }

    #[test]
    fn only_an_unlinked_cell_takes_its_own_level() {
        let mut tree = tree();
        let path = mix_path(&tree, 0, 4).expect("cell");
        assert_eq!(cell_level_write(&tree, 0, 4, 0.3), None);
        tree.at_mut(&path).expect("cell").set("mixLink", Value::Bool(false));
        assert_eq!(
            cell_level_write(&tree, 0, 4, 0.3),
            Some(Change::PropertyChanged {
                path: path.clone(),
                name: "mixLevelWithAnchor".into(),
                value: Value::String("0.3|0.5".into())
            })
        );
        let write = cell_level_write(&tree, 0, 4, 7.0).expect("clamped");
        assert_eq!(crate::guard::check(Some(&tree), &write), Ok(()));
    }

    #[test]
    fn headphone_types_announce_the_louder_one() {
        let mut tree = tree();
        tree.children.push(Node::new("HEADPHONE"));
        let loud = headphone_type_plan(&tree, 0, HeadphoneType::HighSensitivity).expect("plan");
        assert_eq!(loud.risks, vec![Risk::LouderHeadphones { output: 0 }]);
        assert!(headphone_type_plan(&tree, 0, HeadphoneType::Nth100).expect("plan").is_safe());
        assert!(headphone_type_plan(&tree, 1, HeadphoneType::Nth100).is_none());
        assert_eq!(HeadphoneType::from_code(2).label(), "Low sensitivity");
    }

    #[test]
    fn the_ducker_depth_stays_within_the_app_range() {
        let mut tree = Node::new("Rodecaster");
        let mut ducker = Node::new("DUCKER");
        ducker.set("duckerDepth", Value::Double(-9.0));
        tree.children.push(ducker);
        let depth = |db| match ducker_depth_write(&tree, db) {
            Some(Change::PropertyChanged { value: Value::Double(v), .. }) => v,
            other => panic!("{other:?}"),
        };
        assert_eq!(depth(-9.04), -9.0);
        assert_eq!(depth(-30.0), -12.0);
        assert_eq!(depth(3.0), 0.0);
        assert_eq!(depth(-0.26), -0.3);
        assert!(ducker_depth_write(&tree, f64::NAN).is_none());
    }

    #[test]
    fn multitrack_modes_split_timing_and_inputs() {
        assert!(MultitrackMode::from_code(5).is_expanded());
        assert!(!MultitrackMode::from_code(5).is_pre_fader());
        assert!(MultitrackMode::from_code(4).is_pre_fader());
        assert_eq!(MultitrackMode::from_code(6), MultitrackMode::Unknown(6));
        assert_eq!(RecordingMultitrack::from_code(2).label(), "Post-fader");
    }

    #[test]
    fn a_duo_lacks_two_headphone_outputs() {
        use crate::layout::Layout;
        let mut tree = tree();
        let mut system = Node::new("SYSTEM");
        system.set("boardType", Value::Int(1));
        tree.children.push(system);
        tree.children.push(Node::new("HEADPHONE"));
        tree.children.push(Node::new("HEADPHONE"));
        let available = available_outputs(&Layout::of(&tree));
        assert_eq!(available.len(), OUTPUTS - 2);
        assert!(available.iter().all(|o| o.index != 2 && o.index != 3));
    }
    fn wide_tree(sources: usize, outputs: usize) -> Node {
        let mut root = Node::new("Rodecaster");
        for id in 0..sources {
            let mut s = Node::new("INPUTSOURCE");
            s.set("inputId", Value::Int(id as i32));
            root.children.push(s);
        }
        for _ in 0..sources * outputs {
            root.children.push(mix("0.5|0.5"));
        }
        for _ in 0..outputs {
            let mut m = Node::new("MIXMINUSES");
            m.set("outputMixMinus", Value::Int(0));
            root.children.push(m);
        }
        let mut out = Node::new("OUTPUT");
        out.set("outputMonFixed", Value::Bool(false));
        out.set("outputMultiMode", Value::Int(2));
        out.set("recordingMultitrackMode", Value::Int(1));
        out.set("outputMultiBypass", Value::Bool(false));
        root.children.push(out);
        root
    }

    fn set_mode(tree: &mut Node, output: usize, mode: i32) {
        let (i, _) = tree.children_named("MIXMINUSES").nth(output).expect("output");
        tree.children[i].set("outputMixMinus", Value::Int(mode));
    }

    fn set_cell_prop(tree: &mut Node, source: i64, output: usize, key: &str, value: Value) {
        let path = mix_path(tree, source, output).expect("cell");
        tree.at_mut(&path).expect("cell").set(key, value);
    }

    #[test]
    fn outputs_have_plain_names_modes_and_echo_sources() {
        let names: Vec<String> = (0..OUTPUTS).map(|i| OutputKind::from_index(i).plain_name()).collect();
        assert_eq!(
            names,
            [
                "Headphones 1",
                "Headphones 2",
                "Headphones 3",
                "Headphones 4",
                "Speakers",
                "Recording",
                "Bluetooth",
                "Computer",
                "Chat",
                "Second computer",
                "Caller 1",
                "Caller 2",
                "Caller 3"
            ]
        );
        assert_eq!(OutputKind::from_index(20).plain_name(), "Output 21");
        let purposes: Vec<String> = (0..OUTPUTS).map(|i| OutputKind::from_index(i).purpose()).collect();
        assert_eq!(
            purposes[0],
            "What comes out of headphone socket 1 of the console, not of headphones connected to the computer."
        );
        assert_eq!(
            purposes[3],
            "What comes out of headphone socket 4 of the console, not of headphones connected to the computer."
        );
        assert_eq!(purposes[4], "Heard in the room, through the speakers.");
        assert_eq!(purposes[5], "The stereo mix that the console records on its card.");
        assert_eq!(purposes[12], "Heard by the guest of call 3.");
        assert!(purposes.iter().all(|p| p.ends_with('.')), "{purposes:?}");
        assert!(
            (0..OUTPUTS).all(|i| purposes.iter().filter(|p| **p == purposes[i]).count() == 1),
            "each output says something of its own"
        );
        assert_eq!(OutputKind::from_index(20).purpose(), "");
        for i in 0..OUTPUTS {
            let kind = OutputKind::from_index(i);
            assert_eq!(kind.supports_mix_minus(), kind.echo_source().is_some(), "{i}");
            assert_eq!(kind.modes().contains(&OutputMode::MixMinus), kind.supports_mix_minus());
            assert!(kind.modes().contains(&OutputMode::Custom) && kind.modes()[0] == OutputMode::MainMix);
        }
        assert_eq!(OutputKind::Usb1Chat.echo_source(), Some(8));
        assert_eq!(OutputKind::Bluetooth.echo_source(), Some(10));
        assert_eq!(OutputKind::CallMe(3).echo_source(), Some(18));
        assert!(OutputKind::Headphones(2).is_headphones() && !OutputKind::Monitor.is_headphones());
    }

    #[test]
    fn an_own_level_is_written_only_in_custom_mode_through_the_unlink_sequence() {
        let mut tree = tree();
        assert!(cell_level_edit(&tree, 0, 4, 0.3).is_none(), "main mix: no effect, never written");
        let (i, _) = tree.children_named("MIXMINUSES").nth(4).expect("output");
        tree.children[i].set("outputMixMinus", Value::Int(2));
        let edit = cell_level_edit(&tree, 0, 4, 0.3).expect("custom");
        assert_eq!(names(&edit.changes), ["mixUnlinkRequest", "mixLevelWithAnchor"]);
        assert!(edit.cell_levels);
        assert_eq!(edit.dangers(), vec![crate::guard::Danger::CellLevel]);
        let level = &edit.changes[1];
        assert_eq!(
            crate::guard::check(Some(&tree), level),
            Err(crate::guard::Refusal::LinkedCell { property: "mixLevelWithAnchor".into() })
        );
        let _permit = crate::guard::Permit::grant(crate::guard::Danger::CellLevel);
        for change in &edit.changes {
            assert_eq!(crate::guard::check(Some(&tree), change), Ok(()), "{change:?}");
        }
        assert!(cell_level_edit(&tree, 0, 4, f32::NAN).is_none());
        assert!(cell_level_edit(&tree, 9, 4, 0.3).is_none());
        let path = mix_path(&tree, 0, 4).expect("cell");
        tree.at_mut(&path).expect("cell").set("mixLink", Value::Bool(false));
        assert_eq!(
            names(&cell_level_edit(&tree, 0, 4, 2.0).expect("unlinked").changes),
            ["mixLevelWithAnchor"]
        );
    }

    #[test]
    fn a_source_is_turned_on_or_off_in_a_custom_mix_only() {
        let mut tree = tree();
        assert!(cell_power_edit(&tree, 0, 4, false).is_none(), "main mix");
        let (i, _) = tree.children_named("MIXMINUSES").nth(4).expect("output");
        tree.children[i].set("outputMixMinus", Value::Int(2));
        assert!(cell_power_edit(&tree, 0, 4, true).is_none(), "already on");
        let off = cell_power_edit(&tree, 0, 4, false).expect("off");
        assert_eq!(names(&off.changes), ["mixUnlinkRequest", "mixDisabled"]);
        assert!(!off.cell_levels && off.dangers().is_empty());
        set_cell_prop(&mut tree, 0, 4, "mixDisabled", Value::Bool(true));
        assert!(cell_power_edit(&tree, 0, 4, false).is_none(), "already off");
        let on = cell_power_edit(&tree, 0, 4, true).expect("on");
        assert_eq!(names(&on.changes), ["mixLinkRequest", "mixDisabled"]);
    }

    #[test]
    fn what_an_output_hears_is_written_as_a_custom_mix() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 8, 1);
        set_mode(&mut tree, 1, 2);
        set_cell_prop(&mut tree, 3, 1, "mixDisabled", Value::Bool(true));
        let main = effective_memo(&tree, 0).expect("main");
        assert_eq!(main.mode, Some(OutputMode::Custom));
        assert_eq!(main.cells.len(), 11);
        assert!(main.cells.iter().all(|c| c.state == CellState::Linked && c.level.is_none()));
        let minus = effective_memo(&tree, 8).expect("mix-minus");
        let off: Vec<i64> =
            minus.cells.iter().filter(|c| c.state == CellState::Disabled).map(|c| c.source).collect();
        assert_eq!(off, [8], "the chat leaves its own source out");
        let own = effective_memo(&tree, 1).expect("custom");
        assert_eq!(own, OutputMemo { mode: Some(OutputMode::Custom), ..output_memo(&tree, 1).expect("raw") });
        assert_eq!(own.cells[3].state, CellState::Disabled);
        assert!(effective_memo(&tree, 40).is_none());
    }

    #[test]
    fn copying_a_column_makes_the_other_one_custom_with_the_same_cells() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 0, 2);
        set_cell_prop(&mut tree, 2, 0, "mixLink", Value::Bool(false));
        set_cell_prop(&mut tree, 2, 0, "mixLevelWithAnchor", Value::String("0.2|0.5".into()));
        set_cell_prop(&mut tree, 3, 0, "mixDisabled", Value::Bool(true));
        assert!(copy_output_edit(&tree, 0, 0).is_none());
        assert!(copy_output_edit(&tree, 0, 40).is_none());
        let edit = copy_output_edit(&tree, 0, 5).expect("copy");
        assert!(edit.cell_levels);
        assert_eq!(names(&edit.changes).iter().filter(|n| **n == "outputMixMinus").count(), 1);
        let _permit = crate::guard::Permit::grant(crate::guard::Danger::CellLevel);
        for change in &edit.changes {
            assert_eq!(crate::guard::check(Some(&tree), change), Ok(()), "{change:?}");
        }
        assert!(edit.changes.iter().any(|c| matches!(c, Change::PropertyChanged { name, value, .. }
            if name == "mixLevelWithAnchor" && value.as_str() == Some("0.2|0.5"))));
    }

    #[test]
    fn a_copy_to_an_output_in_mix_minus_keeps_its_own_source_off() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 8, 1);
        let (memo, echo) = copy_memo(&tree, 0, 8).expect("copy");
        assert_eq!(echo, Some(8));
        let after = carried_out(&tree, &copy_output_edit(&tree, 0, 8).expect("copy").changes);
        assert!(memo.holds(&after));
        let chat = output_memo(&after, 8).expect("chat");
        assert_eq!(chat.mode, Some(OutputMode::Custom));
        assert_eq!(chat.cells[8].state, CellState::Disabled);
        assert!(chat.cells.iter().all(|c| c.source == 8 || c.state == CellState::Linked));
        assert_eq!(copy_memo(&tree, 0, 5).expect("recording").1, None, "nobody talks from there");
        set_mode(&mut tree, 8, 0);
        assert_eq!(copy_memo(&tree, 0, 8).expect("main mix").1, None, "no protection to keep");
    }

    #[test]
    fn a_second_copy_to_the_same_caller_still_keeps_its_own_source_off() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 8, 1);
        let mut after = carried_out(&tree, &copy_output_edit(&tree, 0, 8).expect("copy").changes);
        assert_eq!(output_mode(&after, 8), Some(OutputMode::Custom));
        set_mode(&mut after, 0, 2);
        set_cell_prop(&mut after, 3, 0, "mixDisabled", Value::Bool(true));
        assert_eq!(copy_memo(&after, 0, 8).expect("copy").1, Some(8));
        let again = carried_out(&after, &copy_output_edit(&after, 0, 8).expect("copy").changes);
        let chat = output_memo(&again, 8).expect("chat");
        let off: Vec<i64> =
            chat.cells.iter().filter(|c| c.state == CellState::Disabled).map(|c| c.source).collect();
        assert_eq!(off, [3, 8], "the new mix, without the voice of the caller");
        set_cell_prop(&mut after, 8, 8, "mixDisabled", Value::Bool(false));
        assert_eq!(copy_memo(&after, 0, 8).expect("copy").1, None, "it was put there on purpose");
    }

    #[test]
    fn an_output_starts_to_play_its_own_source_when_it_was_off_or_silent() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 8, 2);
        let with = |disabled: bool, linked: bool, level: &str| {
            let mut tree = tree.clone();
            set_cell_prop(&mut tree, 8, 8, "mixDisabled", Value::Bool(disabled));
            set_cell_prop(&mut tree, 8, 8, "mixLink", Value::Bool(linked));
            set_cell_prop(&mut tree, 8, 8, "mixLevelWithAnchor", Value::String(level.into()));
            tree
        };
        let (off, on) = (with(true, false, "0.5|0.5"), with(false, true, "0.5|0.5"));
        let (down, quiet) = (with(false, true, "0|0"), with(false, false, "0|0.5"));
        let own = with(false, false, "0.4|0");
        for after in [&on, &down, &own, &quiet] {
            assert_eq!(starts_echo(&off, after, 8), Some(8), "it was off");
        }
        for (before, after) in [(&quiet, &on), (&down, &own)] {
            assert_eq!(starts_echo(before, after, 8), Some(8), "it was silent");
        }
        for (before, after) in [(&on, &off), (&on, &own), (&own, &on), (&down, &on), (&on, &quiet)] {
            assert_eq!(starts_echo(before, after, 8), None);
        }
        assert!(source_on(&quiet, 8, 8) && source_on(&down, 8, 8) && !source_on(&off, 8, 8));
        let mut minus = on.clone();
        set_mode(&mut minus, 8, 1);
        assert!(!source_on(&minus, 8, 8) && source_on(&minus, 3, 8));
        assert_eq!(starts_echo(&minus, &on, 8), Some(8));
        assert_eq!(starts_echo(&off, &on, 5), None, "nobody talks from the recording");
    }

    #[test]
    fn a_reset_keeps_the_own_source_of_a_caller_off() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 8, 2);
        set_cell_prop(&mut tree, 3, 8, "mixDisabled", Value::Bool(true));
        set_cell_prop(&mut tree, 8, 8, "mixDisabled", Value::Bool(true));
        assert_eq!(reset_memo(&tree, 8).expect("reset").1, Some(8));
        let after = carried_out(&tree, &reset_output_edit(&tree, 8).expect("reset").changes);
        let chat = output_memo(&after, 8).expect("chat");
        assert_eq!(chat.cells[3].state, CellState::Linked);
        assert_eq!(chat.cells[8].state, CellState::Disabled);
        set_mode(&mut tree, 8, 1);
        assert_eq!(reset_memo(&tree, 8).expect("reset").1, None, "the mode keeps it out already");
    }

    #[test]
    fn resetting_a_column_links_every_cell_and_keeps_the_mode() {
        let mut tree = wide_tree(4, OUTPUTS);
        set_mode(&mut tree, 2, 2);
        set_cell_prop(&mut tree, 1, 2, "mixDisabled", Value::Bool(true));
        set_cell_prop(&mut tree, 2, 2, "mixLink", Value::Bool(false));
        let edit = reset_output_edit(&tree, 2).expect("reset");
        assert_eq!(names(&edit.changes), ["mixLinkRequest", "mixDisabled", "mixLinkRequest"]);
        assert!(!edit.cell_levels);
        assert!(reset_output_edit(&tree, 40).is_none());
        assert!(reset_output_edit(&wide_tree(4, OUTPUTS), 0).expect("clean").is_empty());
    }

    #[test]
    fn restoring_the_memo_of_a_column_undoes_the_edits() {
        let mut tree = wide_tree(4, OUTPUTS);
        set_mode(&mut tree, 2, 2);
        set_cell_prop(&mut tree, 2, 2, "mixLink", Value::Bool(false));
        set_cell_prop(&mut tree, 2, 2, "mixLevelWithAnchor", Value::String("0.2|0.5".into()));
        let memo = output_memo(&tree, 2).expect("memo");
        let own = CellMemo { source: 2, state: CellState::Unlinked, level: Some(0.2), anchor: Some(0.5) };
        assert_eq!(memo.cells[2], own);
        assert!(restore_edit(&tree, &memo).is_empty(), "nothing changed, nothing to undo");
        let mut changed = tree.clone();
        set_mode(&mut changed, 2, 0);
        set_cell_prop(&mut changed, 2, 2, "mixLink", Value::Bool(true));
        set_cell_prop(&mut changed, 2, 2, "mixLevelWithAnchor", Value::String("0.5|0.5".into()));
        set_cell_prop(&mut changed, 0, 2, "mixDisabled", Value::Bool(true));
        let undo = restore_edit(&changed, &memo);
        assert_eq!(
            names(&undo.changes),
            ["mixLinkRequest", "mixDisabled", "mixUnlinkRequest", "mixLevelWithAnchor", "outputMixMinus"],
            "the mix is heard once it is right"
        );
        assert!(undo.cell_levels);
        assert!(memo.holds(&tree) && !memo.holds(&changed));
        assert!(memo.holds(&carried_out(&changed, &undo.changes)));
        let mut later = tree.clone();
        set_cell_prop(&mut later, 2, 2, "mixLevelWithAnchor", Value::String("0.202|0.9".into()));
        assert!(memo.holds(&later), "the fader moved, the own level did not");
        set_cell_prop(&mut later, 2, 2, "mixLevelWithAnchor", Value::String("0.6|0.9".into()));
        assert!(memo.holds(&later), "the own level went along with the fader");
        assert!(restore_edit(&later, &memo).is_empty(), "a source nobody touched is not written");
        set_cell_prop(&mut later, 2, 2, "mixLevelWithAnchor", Value::String("0.3|0.9".into()));
        assert!(!memo.holds(&later));
        assert_eq!(
            restore_edit(&later, &memo).changes,
            vec![Change::PropertyChanged {
                path: mix_path(&tree, 2, 2).expect("cell"),
                name: "mixLevelWithAnchor".into(),
                value: Value::String("0.2|0.9".into())
            }],
            "the level that was heard, wherever the fader is now"
        );
        let to_main = OutputMemo { mode: Some(OutputMode::MainMix), ..memo };
        let back = restore_edit(&tree, &to_main);
        assert_eq!(names(&back.changes), ["outputMixMinus"], "leaving the own mix comes first");
    }

    #[test]
    fn the_fixed_monitor_level_asks_for_consent_in_both_directions() {
        let tree = wide_tree(2, OUTPUTS);
        let plan = monitor_fixed_plan(&tree, true).expect("plan");
        assert_eq!(plan.risks, vec![Risk::OpensSpeakers { fixed: true }]);
        assert!(plan.risks[0].describe().contains("fixed"));
        let change = &plan.changes[0];
        assert!(matches!(
            crate::guard::check(Some(&tree), change),
            Err(crate::guard::Refusal::NeedsPermit { .. })
        ));
        let _permit = crate::guard::Permit::grant(crate::guard::Danger::LoudOutput);
        assert_eq!(crate::guard::check(Some(&tree), change), Ok(()));
        assert!(monitor_fixed_plan(&tree, false).is_none(), "already off");
        assert!(Risk::OpensSpeakers { fixed: false }.describe().contains("knob"));
    }

    #[test]
    fn a_usb_mode_change_announces_the_disconnection_and_needs_consent() {
        let tree = wide_tree(2, OUTPUTS);
        assert!(multitrack_plan(&tree, MultitrackMode::PostFader).is_none(), "the mode in use");
        assert!(multitrack_plan(&tree, MultitrackMode::Unknown(9)).is_none());
        let plan = multitrack_plan(&tree, MultitrackMode::PostFaderExpanded).expect("plan");
        assert_eq!(plan.risks, vec![Risk::UsbReconnect]);
        assert!(plan.risks[0].describe().contains("disconnects"));
        assert!(matches!(
            &plan.changes[0],
            Change::PropertyChanged { name, value: Value::Int(5), .. } if name == "outputMultiMode"
        ));
        assert!(matches!(
            crate::guard::check(Some(&tree), &plan.changes[0]),
            Err(crate::guard::Refusal::NeedsPermit { danger: crate::guard::Danger::UsbReenumerate, .. })
        ));
        let _permit = crate::guard::Permit::grant(crate::guard::Danger::UsbReenumerate);
        assert_eq!(crate::guard::check(Some(&tree), &plan.changes[0]), Ok(()));
    }

    #[test]
    fn recording_tracks_and_bypass_are_plain_writes() {
        let tree = wide_tree(2, OUTPUTS);
        let change = recording_multitrack_write(&tree, RecordingMultitrack::PostFader).expect("write");
        assert!(matches!(&change, Change::PropertyChanged { name, value: Value::Int(2), .. }
            if name == "recordingMultitrackMode"));
        assert_eq!(crate::guard::check(Some(&tree), &change), Ok(()));
        assert!(recording_multitrack_write(&tree, RecordingMultitrack::Unknown(7)).is_none());
        let bypass = multitrack_bypass_write(&tree, true).expect("write");
        assert!(matches!(&bypass, Change::PropertyChanged { name, value: Value::Bool(true), .. }
            if name == "outputMultiBypass"));
        assert!(multitrack_bypass_write(&Node::new("Rodecaster"), true).is_none());
    }

    #[test]
    fn a_streamer_x_is_the_device_with_ten_cells_per_source() {
        assert!(streamer_x_present(&wide_tree(3, 10)));
        assert!(!streamer_x_present(&wide_tree(3, OUTPUTS)));
        assert!(!streamer_x_present(&Node::new("Rodecaster")));
    }

    #[test]
    fn turning_a_source_off_on_the_main_mix_makes_a_custom_copy_without_it() {
        let mut tree = wide_tree(11, OUTPUTS);
        set_mode(&mut tree, 8, 1);
        let edit = source_power_edit(&tree, 3, 5, false).expect("edit");
        assert_eq!(names(&edit.changes).last().copied(), Some("outputMixMinus"));
        assert!(
            edit.changes
                .iter()
                .any(|c| matches!(c, Change::PropertyChanged { name, value: Value::Bool(true), .. }
            if name == "mixDisabled"))
        );
        assert!(!edit.cell_levels);
        assert!(source_power_edit(&tree, 3, 5, true).is_none(), "already heard");
        assert!(source_power_edit(&tree, 99, 5, false).is_none());
        let on = source_power_edit(&tree, 8, 8, true).expect("the echo source comes back");
        assert_eq!(names(&on.changes).last().copied(), Some("outputMixMinus"));
        assert!(source_power_edit(&tree, 8, 8, false).is_none(), "already left out");
    }

    #[test]
    fn a_cell_follows_its_fader_again_only_in_a_custom_mix() {
        let mut tree = wide_tree(3, OUTPUTS);
        assert!(cell_follow_edit(&tree, 0, 2).is_none());
        set_mode(&mut tree, 2, 2);
        assert!(cell_follow_edit(&tree, 0, 2).is_none(), "already linked");
        set_cell_prop(&mut tree, 0, 2, "mixLink", Value::Bool(false));
        assert_eq!(names(&cell_follow_edit(&tree, 0, 2).expect("edit").changes), ["mixLinkRequest"]);
    }
}
