//! "Is this source heard on that output, and if not, why?" computed from the console's state.
//!
//! [`check`] walks the path of the sound from the source to the output and stops at the first
//! thing that silences it. [`Fix::edit`] gives the writes of the button that removes that thing, so
//! that after the fix the next call names the next cause, if any.
//!
//! What is established: channel mute, fader position, the three cell states, the output mode, the
//! monitor and Bluetooth mutes and the emergency mute. What is likely only: which source a
//! mix-minus output leaves out, and that listening to a channel silences the other channels in the
//! headphones and speakers. A report that rests on one of those says so in
//! [`Signal::certainty`].

use openstentor_i18n::{self as i18n, tr};
use openstentor_protocol::{Change, Node, Value};

use crate::channel_names::ChannelNames;
use crate::codes::Certainty;
use crate::controls::{self, Button, Strip};
use crate::guard::Danger;
use crate::inputs::{self, Source};
use crate::layout::Layout;
use crate::level::{self, Anchored};
use crate::mixes::{self, CellState, MixEdit, OutputKind, OutputMode, OutputSwitch};

/// What stops a source from being heard on an output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Emergency mute: every output is silent.
    EmergencyMute,
    /// The console reports no mix for this source and output.
    NotReported,
    /// No channel carries the source.
    SourceWithoutFader,
    /// The channel of fader `strip` is muted.
    ChannelMuted { strip: usize },
    /// The fader `strip` is all the way down.
    FaderDown { strip: usize },
    /// The fader is up but the level of the cell sits below zero.
    LevelBelowZero { strip: usize },
    /// The source is cut from this output only.
    CutHere,
    /// The source is left out of this output.
    OffHere,
    /// The output is in custom mode and the own level of the cell is at silence.
    OwnLevelSilent,
    /// The output is muted.
    OutputMuted(OutputSwitch),
    /// The output is muted while a microphone is live.
    OutputAutoMuted(OutputSwitch),
    /// Every headphone output is turned off.
    HeadphonesOff,
    /// The output is a mix-minus and this source is the one it leaves out.
    LeftOutAgainstEcho,
    /// Another channel is being listened to, and the headphones and speakers play only that.
    ListeningElsewhere,
}

impl Cause {
    /// A few words, for a row of a list.
    pub fn short(self) -> String {
        match self {
            Cause::EmergencyMute => tr!("Emergency mute"),
            Cause::NotReported => tr!("Not reported"),
            Cause::SourceWithoutFader => tr!("Not on a fader"),
            Cause::ChannelMuted { .. } => tr!("Channel muted"),
            Cause::FaderDown { .. } => tr!("Fader down"),
            Cause::LevelBelowZero { .. } => tr!("Level below zero"),
            Cause::CutHere => tr!("Cut here"),
            Cause::OffHere => tr!("Off here"),
            Cause::OwnLevelSilent => tr!("Own level at zero"),
            Cause::OutputMuted(_) => tr!("Output muted"),
            Cause::OutputAutoMuted(_) => tr!("Muted by a live mic"),
            Cause::HeadphonesOff => tr!("Headphones off"),
            Cause::LeftOutAgainstEcho => tr!("Left out against echo"),
            Cause::ListeningElsewhere => tr!("Listening elsewhere"),
        }
    }
}

/// The action that removes a cause, as a button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fix {
    UnmuteChannel {
        strip: usize,
    },
    /// Brings a virtual fader to 0 dB. A physical fader cannot be moved from here.
    RaiseVirtualFader {
        strip: usize,
    },
    /// A source that was left out follows its fader again.
    TurnOn,
    /// Stops cutting the source from this output.
    StopCutting,
    /// Gives the own level of the cell 0 dB.
    RaiseOwnLevel,
    UnmuteOutput(OutputSwitch),
    /// Switches the auto-mute of the output off.
    KeepOutputOpen(OutputSwitch),
    /// The output plays the main mix again.
    HearEverything,
    /// Stops listening to the given strips.
    StopListening {
        strips: Vec<usize>,
    },
    /// Puts the source on a free fader, where it may be heard as soon as it arrives: it is planned and
    /// asked about as any change of source, with [`choose`](crate::arrange::choose).
    PutOnChannel {
        channel: usize,
    },
}

impl Fix {
    /// What the button says.
    pub fn label(&self) -> String {
        match self {
            Fix::UnmuteChannel { .. } => tr!("Unmute channel"),
            Fix::RaiseVirtualFader { .. } => tr!("Raise to 0 dB"),
            Fix::TurnOn => tr!("Turn on here"),
            Fix::StopCutting => tr!("Stop cutting"),
            Fix::RaiseOwnLevel => tr!("Set to 0 dB"),
            Fix::UnmuteOutput(OutputSwitch::MonitorMute) => tr!("Unmute speakers"),
            Fix::UnmuteOutput(_) => tr!("Unmute output"),
            Fix::KeepOutputOpen(_) => tr!("Turn auto-mute off"),
            Fix::HearEverything => tr!("Hear everything"),
            Fix::StopListening { .. } => tr!("Stop listening"),
            Fix::PutOnChannel { .. } => tr!("Put it on a fader"),
        }
    }

    /// The writes of the button, from the current state. Empty when there is nothing to do, and for
    /// [`Fix::PutOnChannel`], which is never written without its plan.
    pub fn edit(&self, tree: &Node, source: i64, output: usize) -> MixEdit {
        let plain = |changes: Vec<Change>| MixEdit { changes, cell_levels: false };
        match self {
            Fix::UnmuteChannel { strip } => plain(
                controls::strips(tree)
                    .get(*strip)
                    .and_then(|s| controls::mute_write(s, false))
                    .into_iter()
                    .collect(),
            ),
            Fix::RaiseVirtualFader { strip } => plain(
                controls::strips(tree)
                    .get(*strip)
                    .map(|s| controls::level_writes(tree, s, level::UNITY_POSITION as f32))
                    .unwrap_or_default(),
            ),
            Fix::TurnOn => plain(mixes::cell_state_writes(tree, source, output, CellState::Linked)),
            Fix::StopCutting => {
                plain(mixes::mix_mute_write(tree, source, output, false).into_iter().collect())
            }
            Fix::RaiseOwnLevel => {
                mixes::cell_level_edit(tree, source, output, level::UNITY_POSITION as f32).unwrap_or_default()
            }
            Fix::UnmuteOutput(switch) => {
                plain(mixes::output_switch_write(tree, mute_of(*switch), false).into_iter().collect())
            }
            Fix::KeepOutputOpen(switch) => {
                plain(mixes::output_switch_write(tree, auto_mute_of(*switch), false).into_iter().collect())
            }
            Fix::HearEverything => {
                plain(mixes::output_mode_write(tree, output, OutputMode::MainMix).into_iter().collect())
            }
            Fix::StopListening { strips } => {
                let mut changes = Vec::new();
                for strip in strips {
                    changes.extend(controls::press_writes(tree, Button::Listen(*strip)));
                }
                plain(changes)
            }
            Fix::PutOnChannel { .. } => MixEdit::default(),
        }
    }

    /// The consents to hold while the writes are sent.
    pub fn dangers(&self) -> Vec<Danger> {
        match self {
            Fix::RaiseOwnLevel => vec![Danger::CellLevel],
            _ => Vec::new(),
        }
    }
}

fn mute_of(switch: OutputSwitch) -> OutputSwitch {
    match switch {
        OutputSwitch::BluetoothMute | OutputSwitch::BluetoothAutoMute => OutputSwitch::BluetoothMute,
        _ => OutputSwitch::MonitorMute,
    }
}

fn auto_mute_of(switch: OutputSwitch) -> OutputSwitch {
    match switch {
        OutputSwitch::BluetoothMute | OutputSwitch::BluetoothAutoMute => OutputSwitch::BluetoothAutoMute,
        _ => OutputSwitch::MonitorAutoMute,
    }
}

/// The answer for one source on one output.
#[derive(Clone, Debug, PartialEq)]
pub struct Signal {
    pub heard: bool,
    /// What silences it, when it is not heard.
    pub cause: Option<Cause>,
    /// The button that removes the cause, when there is one.
    pub fix: Option<Fix>,
    /// Level on the output, in decibels, when it is heard.
    pub level_db: Option<f64>,
    /// How sure the report is: likely when it rests on an inference.
    pub certainty: Certainty,
    /// A full sentence, ready to show.
    pub sentence: String,
    /// What the console does not do from here, when the cause has no button.
    pub hint: Option<String>,
    /// Something worth knowing although the source is heard (or on top of the cause).
    pub note: Option<String>,
}

impl Signal {
    /// A few words for a row: the level when heard, the cause otherwise.
    pub fn short(&self) -> String {
        match (self.heard, self.level_db, self.cause) {
            (true, Some(db), _) => level::format_db(db),
            (true, None, _) => tr!("Heard"),
            (false, _, Some(cause)) => cause.short(),
            (false, _, None) => tr!("Silent"),
        }
    }
}

/// Name of fader `index`: "Fader 3", "Virtual 1".
pub fn fader_name(layout: &Layout, index: usize) -> String {
    if layout.is_virtual(index) {
        tr!("Virtual {number}", number = index - layout.physical_faders + 1)
    } else {
        tr!("Fader {fader}", fader = index + 1)
    }
}

fn source_name(layout: &Layout, source: i64) -> String {
    Source::from_id(source).shown_on(layout)
}

fn flag(node: &Node, key: &str) -> Option<bool> {
    node.prop(key).and_then(Value::as_bool)
}

fn silent(cause: Cause, fix: Option<Fix>, certainty: Certainty, sentence: String) -> Signal {
    Signal {
        heard: false,
        cause: Some(cause),
        fix,
        level_db: None,
        certainty,
        sentence,
        hint: None,
        note: None,
    }
}

fn with_hint(mut signal: Signal, hint: impl Into<String>) -> Signal {
    signal.hint = Some(hint.into());
    signal
}

/// Whether `source` is heard on `output`, and the first reason it is not. Reads the tree once per
/// call; use [`Reading`] to ask about many pairs.
pub fn check(tree: &Node, source: i64, output: usize) -> Signal {
    Reading::new(tree).check(source, output)
}

/// What is read from the tree to answer about any source and output.
pub struct Reading<'a> {
    tree: &'a Node,
    layout: Layout,
    matrix: Vec<mixes::SourceMix>,
    strips: Vec<Strip>,
    modes: Vec<Option<OutputMode>>,
    outputs: mixes::Outputs,
    emergency: bool,
    headphones_off: bool,
    cued: Vec<usize>,
    muted: Vec<usize>,
    free_channel: Option<usize>,
    names: ChannelNames,
}

impl<'a> Reading<'a> {
    pub fn new(tree: &'a Node) -> Reading<'a> {
        let strips = controls::strips(tree);
        let flagged = |key: &str| -> Vec<usize> {
            strips
                .iter()
                .filter(|s| {
                    s.channel.as_ref().and_then(|c| tree.at(c)).and_then(|c| flag(c, key)) == Some(true)
                })
                .map(|s| s.index)
                .collect()
        };
        Reading {
            tree,
            layout: Layout::of(tree),
            matrix: mixes::matrix(tree),
            modes: mixes::mix_minuses(tree).into_iter().map(|m| m.mode).collect(),
            outputs: mixes::outputs(tree),
            emergency: mixes::emergency_mute(tree) == Some(true),
            headphones_off: mixes::headphones_disabled(tree) == Some(true),
            cued: flagged("channelCueEnable"),
            muted: flagged("channelOutputMute"),
            free_channel: strips
                .iter()
                .find(|s| s.channel.is_some() && s.source.is_none_or(|s| s == inputs::NO_SOURCE))
                .map(|s| s.index),
            strips,
            names: ChannelNames::default(),
        }
    }

    /// Calls the sources by the names the person gave to their channels.
    #[must_use]
    pub fn with_names(mut self, names: &ChannelNames) -> Reading<'a> {
        self.names = names.clone();
        self
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The mix cell of `source` on `output`.
    pub fn cell(&self, source: i64, output: usize) -> Option<&mixes::MixCell> {
        self.matrix.iter().find(|b| b.source == source)?.cells.get(output)
    }

    /// Every source the console has a mix block for, in `inputId` order.
    pub fn sources(&self) -> impl Iterator<Item = i64> + '_ {
        self.matrix.iter().map(|b| b.source)
    }

    /// The fader strips, in console order.
    pub fn strips(&self) -> &[Strip] {
        &self.strips
    }

    /// Channels listened to, as strip indices.
    pub fn listened(&self) -> &[usize] {
        &self.cued
    }

    /// Mode of `output`.
    pub fn mode(&self, output: usize) -> Option<OutputMode> {
        self.modes.get(output).copied().flatten()
    }

    /// Name of a source: its label, or the console's name for the id.
    pub fn source_name(&self, source: i64) -> String {
        match self.names.for_source(self.tree, source) {
            Some(name) => name.to_string(),
            None => source_name(&self.layout, source),
        }
    }

    /// The faders that carry `source`, in console order.
    pub fn strips_of(&self, source: i64) -> impl Iterator<Item = &Strip> {
        self.strips.iter().filter(move |s| s.source == Some(source))
    }

    pub fn check(&self, source: i64, output: usize) -> Signal {
        let kind = OutputKind::from_index(output);
        let out_name = kind.plain_name();
        let src_name = self.source_name(source);
        let sure = Certainty::Confirmed;

        if self.emergency {
            let s = silent(
                Cause::EmergencyMute,
                None,
                sure,
                tr!("Nothing is heard on any output: emergency mute is on.").into(),
            );
            return with_hint(s, tr!("Release it with the emergency mute button on the console."));
        }
        let cell = self.matrix.iter().find(|b| b.source == source).and_then(|b| b.cells.get(output)).cloned();
        let Some(cell) = cell else {
            return silent(
                Cause::NotReported,
                None,
                Certainty::Unknown,
                tr!(
                    "The console does not report how {src_name} reaches {out_name}.",
                    src_name = src_name,
                    out_name = out_name
                ),
            );
        };

        let mode = self.mode(output);
        let custom = mode == Some(OutputMode::Custom);
        let strips: Vec<&Strip> = self.strips_of(source).collect();
        let own = cell.state == CellState::Unlinked && custom;

        if strips.is_empty() && cell.silent() && !own {
            let fix = self.free_channel.map(|channel| Fix::PutOnChannel { channel });
            return silent(
                Cause::SourceWithoutFader,
                fix,
                sure,
                tr!(
                    "{src_name} is not on a fader, so nothing of it reaches {out_name}.",
                    src_name = src_name,
                    out_name = out_name
                ),
            );
        }
        if let Some(strip) = strips.iter().find(|s| self.muted.contains(&s.index)) {
            let fader = fader_name(&self.layout, strip.index);
            return silent(
                Cause::ChannelMuted { strip: strip.index },
                Some(Fix::UnmuteChannel { strip: strip.index }),
                sure,
                tr!(
                    "{src_name} is muted: the channel on {fader} is muted.",
                    src_name = src_name,
                    fader = fader
                ),
            );
        }
        if mode == Some(OutputMode::MixMinus) && kind.echo_source() == Some(source) {
            return silent(
                Cause::LeftOutAgainstEcho,
                Some(Fix::HearEverything),
                Certainty::Likely,
                tr!(
                    "{out_name} leaves {src_name} out on purpose, so that nobody hears their own voice back.",
                    out_name = out_name,
                    src_name = src_name
                ),
            );
        }
        if cell.disabled() {
            let s = silent(
                Cause::OffHere,
                custom.then_some(Fix::TurnOn),
                sure,
                tr!("{src_name} is left out of {out_name}.", src_name = src_name, out_name = out_name),
            );
            return if custom {
                s
            } else {
                with_hint(
                    s,
                    tr!(
                        "Give {out_name} its own choice of sources to turn {src_name} back on there.",
                        out_name = out_name,
                        src_name = src_name
                    ),
                )
            };
        }
        if cell.muted {
            return silent(
                Cause::CutHere,
                Some(Fix::StopCutting),
                sure,
                tr!("{src_name} is cut from {out_name} only.", src_name = src_name, out_name = out_name),
            );
        }

        let anchor = cell.value.map(|v| v.anchor);
        if !own
            && let (Some(anchor), Some(strip)) = (anchor, strips.first())
            && level::position_to_db(f64::from(anchor)) == f64::NEG_INFINITY
        {
            let fader = fader_name(&self.layout, strip.index);
            let fix = strip.is_virtual.then_some(Fix::RaiseVirtualFader { strip: strip.index });
            let s = silent(
                Cause::FaderDown { strip: strip.index },
                fix,
                sure,
                tr!("{src_name} is silent: {fader} is all the way down.", src_name = src_name, fader = fader),
            );
            return if strip.is_virtual {
                s
            } else {
                with_hint(
                    s,
                    tr!(
                        "Raise {fader} on the console: a physical fader cannot be moved from here.",
                        fader = fader
                    ),
                )
            };
        }
        if cell.silent() {
            if own {
                return silent(
                    Cause::OwnLevelSilent,
                    Some(Fix::RaiseOwnLevel),
                    sure,
                    tr!(
                        "{out_name} has its own level for {src_name} and it is turned all the way down.",
                        out_name = out_name,
                        src_name = src_name
                    ),
                );
            }
            let strip = strips.first().map_or(0, |s| s.index);
            let s = silent(
                Cause::LevelBelowZero { strip },
                None,
                sure,
                tr!(
                    "{src_name} is silent on {out_name}: its level in this mix sits below zero.",
                    src_name = src_name,
                    out_name = out_name
                ),
            );
            return with_hint(s, tr!("Move its fader a little to bring it back."));
        }
        if let Some(s) = self.output_side(kind, &out_name, &strips) {
            return s;
        }

        let heard_db = match (cell.state, custom) {
            (CellState::Unlinked, false) => anchor.map_or(cell.db(), |a| Anchored::new(a, a).db()),
            _ => cell.db(),
        };
        let mut certainty = sure;
        if (mode == Some(OutputMode::MixMinus) && kind.echo_source().is_some())
            || kind.certainty() == Certainty::Likely
        {
            certainty = Certainty::Likely;
        }
        let note = (cell.state == CellState::Unlinked && !custom).then(|| {
            tr!("{src_name} has its own level in {out_name}, but {out_name} does not play a custom mix, so that level is not used.", src_name = src_name, out_name = out_name)
        });
        Signal {
            heard: true,
            cause: None,
            fix: None,
            level_db: Some(heard_db),
            certainty,
            sentence: tr!(
                "{src_name} is heard on {out_name} at {level}.",
                src_name = src_name,
                out_name = out_name,
                level = level::format_db(heard_db)
            ),
            hint: None,
            note,
        }
    }

    fn output_side(&self, kind: OutputKind, out_name: &str, strips: &[&Strip]) -> Option<Signal> {
        if kind.is_headphones() && self.headphones_off {
            let s = silent(
                Cause::HeadphonesOff,
                None,
                Certainty::Confirmed,
                tr!("Every headphone output is turned off on the console.").into(),
            );
            return Some(with_hint(s, tr!("Turn them back on in the console's own settings.")));
        }
        let o = &self.outputs;
        let switches = match kind {
            OutputKind::Monitor => {
                Some((OutputSwitch::MonitorMute, o.monitor.muted, o.monitor.auto_mute_active))
            }
            OutputKind::Bluetooth => {
                Some((OutputSwitch::BluetoothMute, o.bluetooth.muted, o.bluetooth.auto_mute_active))
            }
            _ => None,
        };
        if let Some((switch, muted, auto)) = switches {
            if muted == Some(true) {
                return Some(silent(
                    Cause::OutputMuted(switch),
                    Some(Fix::UnmuteOutput(switch)),
                    Certainty::Confirmed,
                    tr!("{out_name} is muted.", out_name = out_name),
                ));
            }
            if auto == Some(true) {
                let auto_switch = auto_mute_of(switch);
                return Some(silent(
                    Cause::OutputAutoMuted(auto_switch),
                    Some(Fix::KeepOutputOpen(auto_switch)),
                    Certainty::Confirmed,
                    tr!("{out_name} is muted while a microphone is live.", out_name = out_name),
                ));
            }
        }
        if matches!(kind, OutputKind::Headphones(_) | OutputKind::Monitor)
            && !self.cued.is_empty()
            && !strips.iter().any(|s| self.cued.contains(&s.index))
        {
            let names: Vec<String> = self.cued.iter().map(|i| fader_name(&self.layout, *i)).collect();
            return Some(silent(
                Cause::ListeningElsewhere,
                Some(Fix::StopListening { strips: self.cued.clone() }),
                Certainty::Likely,
                tr!(
                    "{out_name} plays only what is being listened to, and that is {names}.",
                    out_name = out_name,
                    names = i18n::list(&names)
                ),
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use openstentor_protocol::apply;

    use super::*;
    use crate::{arrange, guard};

    const SOURCES: i64 = 14;

    fn node(name: &str, props: &[(&str, Value)]) -> Node {
        let mut n = Node::new(name);
        for (k, v) in props {
            n.set(k, v.clone());
        }
        n
    }

    /// A Pro II: six physical and three virtual faders carrying inputs 1, USB 1, USB 1 chat,
    /// Bluetooth, CallMe 1, USB 2, then Game and Music on virtual faders; the last channel is free
    /// and the other sources are on no fader.
    fn console() -> Node {
        let mut root = Node::new("Rodecaster");
        root.children.push(node("SYSTEM", &[("boardType", Value::Int(0))]));
        root.children.push(node("EMERGENCYMUTE", &[("emergencyMuteActive", Value::Bool(false))]));
        root.children.push(node(
            "OUTPUT",
            &[
                ("outputMonMute", Value::Bool(false)),
                ("outputMonAutoMute", Value::Bool(false)),
                ("outputMonAutoMuteActive", Value::Bool(false)),
                ("outputBTMute", Value::Bool(false)),
                ("outputBTAutoMute", Value::Bool(false)),
                ("outputBTAutoMuteActive", Value::Bool(false)),
            ],
        ));
        let mut panel = Node::new("PHYSICALINTERFACE");
        for _ in 0..9 {
            panel
                .children
                .push(node("FADER", &[("faderMax", Value::Int(127)), ("faderLevel", Value::Int(0))]));
        }
        root.children.push(panel);
        for source in [0, 7, 8, 10, 16, 9, 13, 12, -1] {
            root.children.push(node(
                "CHANNEL",
                &[
                    ("channelInputSource", Value::Int(source)),
                    ("channelOutputMute", Value::Bool(false)),
                    ("channelCueEnable", Value::Bool(false)),
                ],
            ));
        }
        for id in 0..SOURCES {
            root.children.push(node("INPUTSOURCE", &[("inputId", Value::Int(id as i32))]));
        }
        for output in 0..mixes::OUTPUTS {
            let mode = i32::from(matches!(output, 6 | 8..=12));
            root.children.push(node("MIXMINUSES", &[("outputMixMinus", Value::Int(mode))]));
        }
        for source in 0..SOURCES {
            let placed = [0, 7, 8, 10, 16, 9, 13, 12].contains(&source);
            for _ in 0..mixes::OUTPUTS {
                let text = if placed { "0.5|0.5" } else { "-1|0" };
                root.children.push(node(
                    "MIX",
                    &[
                        ("mixLevelWithAnchor", Value::String(text.into())),
                        ("mixLink", Value::Bool(true)),
                        ("mixMute", Value::Bool(false)),
                        ("mixDisabled", Value::Bool(false)),
                    ],
                ));
            }
        }
        root
    }

    fn set(tree: &mut Node, name: &str, nth: usize, key: &str, value: Value) {
        let (i, _) = tree.children_named(name).nth(nth).expect("node");
        tree.children[i].set(key, value);
    }

    fn set_cell(tree: &mut Node, source: i64, output: usize, key: &str, value: Value) {
        let path = mixes::mix_path(tree, source, output).expect("cell");
        tree.at_mut(&path).expect("cell").set(key, value);
    }

    fn set_output(tree: &mut Node, output: usize, mode: i32) {
        set(tree, "MIXMINUSES", output, "outputMixMinus", Value::Int(mode));
    }

    fn set_output_prop(tree: &mut Node, key: &str, value: Value) {
        set(tree, "OUTPUT", 0, key, value);
    }

    fn run(tree: &mut Node, edit: &MixEdit) {
        let mut slot = Some(tree.clone());
        for change in &edit.changes {
            assert!(apply(&mut slot, change), "{change:?}");
        }
        *tree = slot.expect("tree");
    }

    #[test]
    fn a_source_on_a_fader_is_heard_with_its_level() {
        let tree = console();
        let s = check(&tree, 0, 0);
        assert!(s.heard && s.cause.is_none() && s.fix.is_none());
        assert_eq!(s.certainty, Certainty::Confirmed);
        assert!((s.level_db.expect("level") + 6.0).abs() < 1e-6);
        assert_eq!(s.sentence, "Input 1 is heard on Headphones 1 at -6.0 dB.");
        assert_eq!(s.short(), "-6.0 dB");
    }

    #[test]
    fn emergency_mute_silences_everything_and_has_no_button() {
        let mut tree = console();
        set(&mut tree, "EMERGENCYMUTE", 0, "emergencyMuteActive", Value::Bool(true));
        for output in [0, 4, 5, 8] {
            let s = check(&tree, 0, output);
            assert_eq!(s.cause, Some(Cause::EmergencyMute));
            assert!(!s.heard && s.fix.is_none() && s.hint.is_some());
            assert_eq!(s.short(), "Emergency mute");
        }
    }

    #[test]
    fn a_muted_channel_names_its_fader_and_unmutes() {
        let mut tree = console();
        set(&mut tree, "CHANNEL", 1, "channelOutputMute", Value::Bool(true));
        let s = check(&tree, 7, 5);
        assert_eq!(s.cause, Some(Cause::ChannelMuted { strip: 1 }));
        assert!(s.sentence.contains("Fader 2"), "{}", s.sentence);
        let fix = s.fix.expect("fix");
        assert_eq!(fix.label(), "Unmute channel");
        let edit = fix.edit(&tree, 7, 5);
        run(&mut tree, &edit);
        assert!(check(&tree, 7, 5).heard);
    }

    #[test]
    fn a_physical_fader_down_has_no_button_but_says_what_to_do() {
        let mut tree = console();
        for output in 0..mixes::OUTPUTS {
            set_cell(&mut tree, 0, output, "mixLevelWithAnchor", Value::String("0|0".into()));
        }
        let s = check(&tree, 0, 0);
        assert_eq!(s.cause, Some(Cause::FaderDown { strip: 0 }));
        assert!(s.fix.is_none());
        assert!(s.hint.expect("hint").contains("Fader 1"));
    }

    #[test]
    fn a_virtual_fader_down_is_raised_to_zero_decibels() {
        let mut tree = console();
        for output in 0..mixes::OUTPUTS {
            set_cell(&mut tree, 13, output, "mixLevelWithAnchor", Value::String("0|0".into()));
        }
        let s = check(&tree, 13, 0);
        assert_eq!(s.cause, Some(Cause::FaderDown { strip: 6 }));
        assert!(s.sentence.contains("Virtual 1"), "{}", s.sentence);
        let fix = s.fix.expect("fix");
        let edit = fix.edit(&tree, 13, 0);
        assert_eq!(edit.changes.len(), 1);
        let Change::PropertyChanged { name, value, .. } = &edit.changes[0] else { panic!("write") };
        assert_eq!(name, "faderLevel");
        assert_eq!(value.as_i64(), Some(90));
    }

    #[test]
    fn a_source_without_a_fader_can_go_on_a_free_channel() {
        let mut tree = console();
        let s = check(&tree, 5, 0);
        assert_eq!(s.cause, Some(Cause::SourceWithoutFader));
        assert!(s.sentence.contains("not on a fader"));
        let fix = s.fix.clone().expect("a free channel exists");
        assert_eq!(fix, Fix::PutOnChannel { channel: 8 });
        assert!(fix.edit(&tree, 5, 0).is_empty(), "never written without its plan");
        let choice = arrange::choose(&tree, 8, Some(5)).expect("choice");
        let steps = arrange::plan(&tree, &choice.from, &choice.to).expect("plan");
        let edit = MixEdit { changes: arrange::writes(&tree, &steps), cell_levels: false };
        run(&mut tree, &edit);
        let channel = tree.children_named("CHANNEL").nth(8).expect("channel").1;
        assert_eq!(channel.prop("channelInputSource").and_then(Value::as_i64), Some(5));
        set(&mut tree, "CHANNEL", 8, "channelInputSource", Value::Int(1));
        assert_eq!(check(&tree, 6, 0).fix, None, "no free channel left");
        let at = tree.children_named("CHANNEL").last().expect("channel").0;
        tree.children.insert(at + 1, node("CHANNEL", &[("channelInputSource", Value::Int(-1))]));
        assert_eq!(check(&tree, 6, 0).fix, None, "a channel without a fader is not one");
    }

    #[test]
    fn a_cut_cell_is_uncut_by_its_button() {
        let mut tree = console();
        set_cell(&mut tree, 0, 4, "mixMute", Value::Bool(true));
        let s = check(&tree, 0, 4);
        assert_eq!(s.cause, Some(Cause::CutHere));
        assert!(s.sentence.contains("Input 1") && s.sentence.contains("Speakers"));
        assert!(check(&tree, 0, 3).heard, "other outputs are not touched");
        let edit = s.fix.expect("fix").edit(&tree, 0, 4);
        run(&mut tree, &edit);
        assert!(check(&tree, 0, 4).heard);
    }

    #[test]
    fn the_channel_mute_wins_over_the_cut_it_causes() {
        let mut tree = console();
        set(&mut tree, "CHANNEL", 0, "channelOutputMute", Value::Bool(true));
        for output in 0..mixes::OUTPUTS {
            set_cell(&mut tree, 0, output, "mixMute", Value::Bool(true));
        }
        assert_eq!(check(&tree, 0, 2).cause, Some(Cause::ChannelMuted { strip: 0 }));
    }

    #[test]
    fn a_source_left_out_of_a_custom_mix_can_be_turned_on_there_only() {
        let mut tree = console();
        set_output(&mut tree, 5, 2);
        set_cell(&mut tree, 13, 5, "mixDisabled", Value::Bool(true));
        let s = check(&tree, 13, 5);
        assert_eq!(s.cause, Some(Cause::OffHere));
        assert_eq!(s.fix, Some(Fix::TurnOn));
        assert!(check(&tree, 13, 4).heard);
        let writes = s.fix.expect("fix").edit(&tree, 13, 5);
        let names: Vec<&str> = writes
            .changes
            .iter()
            .filter_map(|c| match c {
                Change::PropertyChanged { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["mixLinkRequest", "mixDisabled"]);
    }

    #[test]
    fn a_source_off_on_an_output_that_plays_the_main_mix_says_to_give_it_a_choice() {
        let mut tree = console();
        set_cell(&mut tree, 13, 5, "mixDisabled", Value::Bool(true));
        let s = check(&tree, 13, 5);
        assert_eq!(s.cause, Some(Cause::OffHere));
        assert_eq!(s.fix, None);
        assert!(s.hint.expect("hint").contains("own choice"));
    }

    #[test]
    fn a_mix_minus_leaves_out_its_own_source_and_the_report_says_it_is_likely() {
        let tree = console();
        let s = check(&tree, 8, 8);
        assert_eq!(s.cause, Some(Cause::LeftOutAgainstEcho));
        assert_eq!(s.certainty, Certainty::Likely);
        assert!(s.sentence.contains("nobody hears their own voice back"));
        assert_eq!(s.fix, Some(Fix::HearEverything));
        let other = check(&tree, 0, 8);
        assert!(other.heard);
        assert_eq!(other.certainty, Certainty::Likely, "which source is left out is inferred");
        let mut tree = tree;
        let edit = s.fix.expect("fix").edit(&tree, 8, 8);
        run(&mut tree, &edit);
        assert!(check(&tree, 8, 8).heard);
        assert_eq!(check(&tree, 8, 8).certainty, Certainty::Confirmed);
    }

    #[test]
    fn a_mix_minus_does_not_leave_out_anything_on_an_output_without_echo_source() {
        let mut tree = console();
        set_output(&mut tree, 0, 1);
        assert!(check(&tree, 0, 0).heard);
    }

    #[test]
    fn an_own_level_at_zero_is_raised_by_the_sequence_that_needs_consent() {
        let mut tree = console();
        set_output(&mut tree, 4, 2);
        set_cell(&mut tree, 0, 4, "mixLink", Value::Bool(false));
        set_cell(&mut tree, 0, 4, "mixLevelWithAnchor", Value::String("0|0.5".into()));
        let s = check(&tree, 0, 4);
        assert_eq!(s.cause, Some(Cause::OwnLevelSilent));
        let fix = s.fix.expect("fix");
        assert_eq!(fix.dangers(), vec![Danger::CellLevel]);
        let edit = fix.edit(&tree, 0, 4);
        assert!(edit.cell_levels);
        let _permit = guard::Permit::grant(Danger::CellLevel);
        for change in &edit.changes {
            assert_eq!(guard::check(Some(&tree), change), Ok(()), "{change:?}");
        }
        run(&mut tree, &edit);
        assert!(check(&tree, 0, 4).heard);
    }

    #[test]
    fn an_own_level_on_an_output_that_is_not_custom_is_ignored_and_the_fader_decides() {
        let mut tree = console();
        set_cell(&mut tree, 0, 0, "mixLink", Value::Bool(false));
        set_cell(&mut tree, 0, 0, "mixLevelWithAnchor", Value::String("0.2|0.5".into()));
        let s = check(&tree, 0, 0);
        assert!(s.heard);
        assert!((s.level_db.expect("level") + 6.0).abs() < 1e-6, "the fader sets the level");
        assert!(s.note.expect("note").contains("does not play a custom mix"));
    }

    #[test]
    fn a_custom_mix_plays_the_own_level_of_the_cell() {
        let mut tree = console();
        set_output(&mut tree, 0, 2);
        set_cell(&mut tree, 0, 0, "mixLink", Value::Bool(false));
        set_cell(&mut tree, 0, 0, "mixLevelWithAnchor", Value::String("0.3|0.5".into()));
        let s = check(&tree, 0, 0);
        assert!(s.heard && s.note.is_none());
        assert!((s.level_db.expect("level") + 18.0).abs() < 1e-6);
    }

    #[test]
    fn a_level_below_zero_with_the_fader_up_has_no_button() {
        let mut tree = console();
        set_cell(&mut tree, 0, 3, "mixLevelWithAnchor", Value::String("-0.9|0.5".into()));
        let s = check(&tree, 0, 3);
        assert_eq!(s.cause, Some(Cause::LevelBelowZero { strip: 0 }));
        assert!(s.fix.is_none() && s.hint.is_some());
    }

    #[test]
    fn muted_speakers_and_bluetooth_are_unmuted_by_their_buttons() {
        let mut tree = console();
        set_output_prop(&mut tree, "outputMonMute", Value::Bool(true));
        set_output_prop(&mut tree, "outputBTMute", Value::Bool(true));
        for output in [4, 6] {
            let s = check(&tree, 0, output);
            assert!(matches!(s.cause, Some(Cause::OutputMuted(_))));
            let edit = s.fix.expect("fix").edit(&tree, 0, output);
            run(&mut tree, &edit);
            assert!(check(&tree, 0, output).heard, "output {output}");
        }
    }

    #[test]
    fn the_auto_mute_in_effect_can_be_switched_off() {
        let mut tree = console();
        set_output_prop(&mut tree, "outputMonAutoMute", Value::Bool(true));
        set_output_prop(&mut tree, "outputMonAutoMuteActive", Value::Bool(true));
        let s = check(&tree, 0, 4);
        assert_eq!(s.cause, Some(Cause::OutputAutoMuted(OutputSwitch::MonitorAutoMute)));
        let edit = s.fix.expect("fix").edit(&tree, 0, 4);
        let Change::PropertyChanged { name, value, .. } = &edit.changes[0] else { panic!("write") };
        assert_eq!(name, "outputMonAutoMute");
        assert_eq!(value.as_bool(), Some(false));
    }

    #[test]
    fn headphones_turned_off_on_the_console_have_no_button() {
        let mut tree = console();
        set(&mut tree, "SYSTEM", 0, "disableAllHeadphoneOutputs", Value::Bool(true));
        let s = check(&tree, 0, 1);
        assert_eq!(s.cause, Some(Cause::HeadphonesOff));
        assert!(s.fix.is_none() && s.hint.is_some());
        assert!(check(&tree, 0, 4).heard, "speakers are not headphones");
    }

    #[test]
    fn listening_to_another_channel_silences_headphones_and_speakers_only() {
        let mut tree = console();
        set(&mut tree, "CHANNEL", 1, "channelCueEnable", Value::Bool(true));
        let s = check(&tree, 0, 0);
        assert_eq!(s.cause, Some(Cause::ListeningElsewhere));
        assert_eq!(s.certainty, Certainty::Likely);
        assert!(s.sentence.contains("Fader 2"));
        assert!(check(&tree, 7, 0).heard, "the listened channel itself is heard");
        assert!(check(&tree, 0, 5).heard, "the recording is not affected");
        assert!(check(&tree, 0, 7).heard, "nor is the computer");
        assert_eq!(check(&tree, 0, 4).cause, Some(Cause::ListeningElsewhere));
        assert_eq!(s.fix, Some(Fix::StopListening { strips: vec![1] }));
    }

    #[test]
    fn stopping_to_listen_presses_the_listen_button_of_each_strip() {
        let mut tree = console();
        let mut panel = Node::new("PHYSICALINTERFACE");
        for _ in 0..9 {
            panel
                .children
                .push(node("FADER", &[("faderMax", Value::Int(127)), ("faderLevel", Value::Int(0))]));
        }
        for _ in 0..9 {
            panel.children.push(node("SOLOMUTEBUTTON", &[("soloPressed", Value::Bool(false))]));
        }
        let (i, _) = tree.children_named("PHYSICALINTERFACE").next().expect("panel");
        tree.children[i] = panel;
        set(&mut tree, "CHANNEL", 2, "channelCueEnable", Value::Bool(true));
        let fix = check(&tree, 0, 0).fix.expect("fix");
        let edit = fix.edit(&tree, 0, 0);
        let names: Vec<&str> = edit
            .changes
            .iter()
            .filter_map(|c| match c {
                Change::PropertyChanged { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["soloPressed", "soloPressed"]);
    }

    #[test]
    fn the_sentences_call_a_source_by_the_name_given_to_its_channel() {
        let tree = console();
        let mut names = ChannelNames::default();
        assert!(names.set(&tree, 1, "Alice"));
        let plain = Reading::new(&tree).check(7, 0).sentence;
        let named = Reading::new(&tree).with_names(&names).check(7, 0).sentence;
        assert!(named.contains("Alice") && !plain.contains("Alice"));
        assert_eq!(Reading::new(&tree).with_names(&names).source_name(7), "Alice");
        assert_ne!(Reading::new(&tree).with_names(&names).source_name(0), "Alice");
    }

    #[test]
    fn a_source_the_console_does_not_report_is_said_so() {
        let tree = console();
        let s = check(&tree, 99, 0);
        assert_eq!(s.cause, Some(Cause::NotReported));
        assert_eq!(s.certainty, Certainty::Unknown);
        let s = check(&Node::new("Rodecaster"), 0, 0);
        assert_eq!(s.cause, Some(Cause::NotReported));
    }

    #[test]
    fn fixing_one_cause_after_the_other_ends_with_a_heard_source() {
        let mut tree = console();
        set(&mut tree, "CHANNEL", 0, "channelOutputMute", Value::Bool(true));
        set_output_prop(&mut tree, "outputMonMute", Value::Bool(true));
        set_cell(&mut tree, 0, 4, "mixMute", Value::Bool(true));
        let mut seen = Vec::new();
        for _ in 0..6 {
            let s = check(&tree, 0, 4);
            let Some(cause) = s.cause else { break };
            seen.push(cause.short());
            let edit = s.fix.expect("each of these has a button").edit(&tree, 0, 4);
            assert!(!edit.is_empty());
            run(&mut tree, &edit);
        }
        assert_eq!(seen, ["Channel muted", "Cut here", "Output muted"]);
        assert!(check(&tree, 0, 4).heard);
    }

    #[test]
    fn every_fix_has_a_label_and_a_short_cause_has_words() {
        let fixes = [
            Fix::UnmuteChannel { strip: 0 },
            Fix::RaiseVirtualFader { strip: 6 },
            Fix::TurnOn,
            Fix::StopCutting,
            Fix::RaiseOwnLevel,
            Fix::UnmuteOutput(OutputSwitch::MonitorMute),
            Fix::UnmuteOutput(OutputSwitch::BluetoothMute),
            Fix::KeepOutputOpen(OutputSwitch::MonitorAutoMute),
            Fix::HearEverything,
            Fix::StopListening { strips: vec![0] },
            Fix::PutOnChannel { channel: 0 },
        ];
        assert!(fixes.iter().all(|f| !f.label().is_empty()));
        assert_eq!(Fix::UnmuteOutput(OutputSwitch::MonitorMute).label(), "Unmute speakers");
        assert_eq!(Cause::HeadphonesOff.short(), "Headphones off");
        assert_eq!(Cause::LeftOutAgainstEcho.short(), "Left out against echo");
    }

    #[test]
    fn a_duo_names_faders_the_same_way() {
        let mut tree = console();
        set(&mut tree, "SYSTEM", 0, "boardType", Value::Int(1));
        let layout = Layout::of(&tree);
        assert_eq!(fader_name(&layout, 0), "Fader 1");
        assert_eq!(fader_name(&layout, layout.physical_faders), "Virtual 1");
    }

    #[test]
    fn a_callme_output_beyond_the_confirmed_ones_is_reported_as_likely() {
        let tree = console();
        let s = check(&tree, 0, 11);
        assert!(s.heard);
        assert_eq!(s.certainty, Certainty::Likely);
    }

    #[test]
    fn a_source_has_the_same_name_in_a_mix_and_on_its_channel_on_a_duo_and_a_pro() {
        for tree in [
            crate::SimulatedConsole::duo().tree.expect("tree"),
            crate::SimulatedConsole::realistic().tree.expect("tree"),
        ] {
            let layout = Layout::of(&tree);
            let names = ChannelNames::default();
            let reading = Reading::new(&tree).with_names(&names);
            let count = tree.children_named("CHANNEL").count();
            for channel in 0..count {
                if let Some(source) = inputs::channel_source(&tree, channel) {
                    assert_eq!(reading.source_name(source), names.shown(&tree, &layout, channel));
                }
            }
        }
    }

    #[test]
    fn the_headset_input_of_a_duo_is_named_as_such_in_a_mix() {
        let tree = crate::SimulatedConsole::duo().tree.expect("tree");
        assert_eq!(Reading::new(&tree).source_name(Source::Combo(2).id()), "Headset");
    }
}
