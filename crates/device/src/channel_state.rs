//! What can be moved from one channel to another, or back: the processing of a channel as a list
//! of values, the writes that restore a list, and the inverse of any group of writes.

use openstentor_protocol::{Change, Node};

use crate::processing::{self, Kind, ParamValue, Scope, Section, Simple};

/// Raw values by property name, in the order they are written.
pub type Values = Vec<(String, ParamValue)>;

/// Every processor a channel has that a person tunes: what "copy this channel" carries. Pan is a
/// place in the mix, not a sound, so it stays out.
pub const SOUND_SECTIONS: [Section; 13] = [
    Section::Simple,
    Section::Hpf,
    Section::NoiseGate,
    Section::DeEsser,
    Section::Compressor,
    Section::Eq,
    Section::Aphex,
    Section::Reverb,
    Section::Echo,
    Section::PitchShift,
    Section::Distortion,
    Section::Robot,
    Section::VoiceDisguise,
];

/// Properties of the console's own preset slot.
pub const PRESET: &str = "channelCurrentFxPreset";
/// Which of the console's two editors the channel is in.
pub const EDITOR: &str = "channelAdvancedProcessing";

fn is_channel_scoped(section: Section) -> bool {
    matches!(section.scope(), Scope::Channel | Scope::Effects)
}

/// The values of `sections` on the channel at `channel`; what the console does not report is left
/// out.
pub fn capture(tree: &Node, channel: usize, sections: &[Section]) -> Values {
    let mut values = Values::new();
    for section in sections.iter().copied().filter(|s| is_channel_scoped(*s)) {
        let Some(path) = processing::scope_path(tree, section.scope(), channel) else { continue };
        let Some(node) = tree.at(&path) else { continue };
        for param in processing::section_params(section) {
            if let Some(value) = param.read(node) {
                values.push((param.name.to_string(), param.coerce(value)));
            }
        }
    }
    if let Some(path) = processing::scope_path(tree, Scope::Channel, channel)
        && let Some(node) = tree.at(&path)
        && let Some(value) = processing::param(EDITOR).and_then(|p| p.read(node))
    {
        values.push((EDITOR.to_string(), value));
    }
    values
}

/// Like [`capture`], with the console's own preset slot, for a straight copy of a channel.
pub fn capture_with_preset(tree: &Node, channel: usize, sections: &[Section]) -> Values {
    let mut values = capture(tree, channel, sections);
    if let Some(path) = processing::scope_path(tree, Scope::Channel, channel)
        && let Some(node) = tree.at(&path)
        && let Some(value) = processing::param(PRESET).and_then(|p| p.read(node))
    {
        values.push((PRESET.to_string(), value));
    }
    values
}

/// The writes that bring the channel at `channel` to `values`, skipping what already matches.
/// Names that are not channel properties are ignored. The preset slot is written last; when the
/// values do not carry one, a change makes it "none", as the console itself does.
pub fn restore(tree: &Node, channel: usize, values: &[(String, ParamValue)]) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut preset: Option<ParamValue> = None;
    for (name, value) in values {
        let Some(param) = processing::param(name) else { continue };
        if !is_channel_scoped(param.section) && param.section != Section::General {
            continue;
        }
        if param.name == PRESET {
            preset = Some(*value);
            continue;
        }
        if matches!(param.name, "channelBypassProcessing") {
            continue;
        }
        let Some(path) = processing::scope_path(tree, param.scope(), channel) else { continue };
        let Some(node) = tree.at(&path) else { continue };
        let target = param.coerce(*value);
        if param.read(node).map(|c| param.coerce(c)) == Some(target) {
            continue;
        }
        changes.push(processing::set(&path, param, target));
    }
    if let Some(param) = processing::param(PRESET)
        && let Some(path) = processing::scope_path(tree, Scope::Channel, channel)
        && let Some(node) = tree.at(&path)
    {
        let wanted = param.coerce(preset.unwrap_or(ParamValue::Int(-1)));
        let current = param.read(node).map(|c| param.coerce(c));
        if (!changes.is_empty() || preset.is_some()) && current != Some(wanted) {
            changes.push(processing::set(&path, param, wanted));
        }
    }
    changes
}

/// The writes that give the section's values their factory setting. Switches stay as they are.
pub fn reset(tree: &Node, channel: usize, section: Section) -> Vec<Change> {
    if section == Section::Simple {
        let Some(path) = processing::scope_path(tree, Scope::Channel, channel) else { return Vec::new() };
        let factory = processing::param("channelDepth").map_or(0.6, |p| p.default);
        let writes =
            processing::simple_writes(&path, Simple { depth: factory, sparkle: factory, punch: factory });
        return writes.into_iter().filter(|c| differs(tree, c)).collect();
    }
    let Some(path) = processing::scope_path(tree, section.scope(), channel) else { return Vec::new() };
    processing::section_params(section)
        .filter(|p| p.kind != Kind::Bool)
        .map(|p| processing::set(&path, p, p.default_value()))
        .filter(|c| differs(tree, c))
        .collect()
}

fn differs(tree: &Node, change: &Change) -> bool {
    let Change::PropertyChanged { path, name, value } = change else { return true };
    tree.at(path).and_then(|n| n.prop(name)) != Some(value)
}

const MICROPHONE_TYPE: &str = "inputMicrophoneType";
/// What the console sets by itself on an input when a microphone type is chosen.
const SET_BY_TYPE: [&str; 3] = ["inputMicrophoneGain", "inputInstrumentGain", "inputPower"];
/// Value of `inputPower` on an input without phantom power.
const NOT_APPLICABLE: i64 = -1;

/// The writes that undo `changes`, in the order to send them. A write whose property the tree
/// does not hold cannot be undone and is left out.
///
/// The console answers a microphone type with the gain of that type, so a type goes back first,
/// then the gains and the phantom power of its input as they are in `tree`, whether `changes`
/// touched them or not.
pub fn inverse(tree: &Node, changes: &[Change]) -> Vec<Change> {
    let mut undo: Vec<Change> = Vec::new();
    let mut seen: Vec<(&[usize], &str)> = Vec::new();
    for change in changes {
        let Change::PropertyChanged { path, name, .. } = change else { continue };
        if seen.iter().any(|(p, n)| *p == path.as_slice() && *n == name.as_str()) {
            continue;
        }
        let Some(current) = tree.at(path).and_then(|n| n.prop(name)) else { continue };
        seen.push((path.as_slice(), name.as_str()));
        undo.push(Change::PropertyChanged { path: path.clone(), name: name.clone(), value: current.clone() });
    }
    undo.reverse();
    types_first(tree, undo)
}

fn types_first(tree: &Node, undo: Vec<Change>) -> Vec<Change> {
    let named = |change: &Change, names: &[&str]| matches!(change, Change::PropertyChanged { name, .. } if names.contains(&name.as_str()));
    let (types, rest): (Vec<Change>, Vec<Change>) =
        undo.into_iter().partition(|c| named(c, &[MICROPHONE_TYPE]));
    if types.is_empty() {
        return rest;
    }
    let mut out = Vec::new();
    let mut inputs: Vec<Vec<usize>> = Vec::new();
    for change in types {
        let Change::PropertyChanged { path, .. } = &change else { continue };
        let path = path.clone();
        out.push(change);
        let Some(input) = tree.at(&path) else { continue };
        for name in SET_BY_TYPE {
            if let Some(value) = input.prop(name).filter(|v| v.as_i64() != Some(NOT_APPLICABLE)) {
                out.push(Change::PropertyChanged {
                    path: path.clone(),
                    name: name.into(),
                    value: value.clone(),
                });
            }
        }
        inputs.push(path);
    }
    out.extend(rest.into_iter().filter(|c| {
        let Change::PropertyChanged { path, .. } = c else { return true };
        !(inputs.contains(path) && named(c, &SET_BY_TYPE))
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;
    use openstentor_protocol::{Value, apply};

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn run(tree: &mut Node, change: &Change) {
        let mut root = Some(std::mem::take(tree));
        assert!(apply(&mut root, change));
        *tree = root.unwrap_or_default();
    }

    fn value(tree: &Node, channel: usize, name: &str) -> Option<Value> {
        let param = processing::param(name)?;
        let path = processing::scope_path(tree, param.scope(), channel)?;
        tree.at(&path)?.prop(name).cloned()
    }

    #[test]
    fn a_channel_carries_every_tuned_processor() {
        let tree = tree();
        let values = capture(&tree, 0, &SOUND_SECTIONS);
        let names: Vec<&str> = values.iter().map(|(n, _)| n.as_str()).collect();
        for name in
            ["channelDepth", "hpfOn", "eqMidGain", "compressorThreshold", "reverbMix", "aphexAEMix", EDITOR]
        {
            assert!(names.contains(&name), "{name}");
        }
        assert!(!names.contains(&"channelPan") && !names.contains(&"channelBypassProcessing"));
    }

    #[test]
    fn pasting_onto_another_channel_copies_the_values_and_clears_the_preset() {
        let mut tree = tree();
        let path = processing::scope_path(&tree, Scope::Channel, 0).expect("path");
        let node = tree.at_mut(&path).expect("node");
        node.set("eqMidGain", Value::Double(0.9));
        node.set("compressorOn", Value::Bool(false));
        let target = processing::scope_path(&tree, Scope::Channel, 1).expect("path 1");
        tree.at_mut(&target).expect("node 1").set(PRESET, Value::Int(1));
        let values = capture(&tree, 0, &SOUND_SECTIONS);
        let changes = restore(&tree, 1, &values);
        assert!(!changes.is_empty());
        let Change::PropertyChanged { name, .. } = changes.last().expect("last") else { panic!() };
        assert_eq!(name, PRESET);
        for change in &changes {
            run(&mut tree, change);
        }
        assert_eq!(value(&tree, 1, "eqMidGain"), Some(Value::Double(0.9)));
        assert_eq!(value(&tree, 1, "compressorOn"), Some(Value::Bool(false)));
        assert_eq!(value(&tree, 1, PRESET), Some(Value::Int(-1)));
        assert!(restore(&tree, 1, &values).is_empty(), "a second paste changes nothing");
    }

    #[test]
    fn a_copy_that_carries_its_preset_writes_it_last() {
        let tree = tree();
        let source = processing::scope_path(&tree, Scope::Channel, 0).expect("path 0");
        let carried = tree.at(&source).and_then(|n| n.prop(PRESET)).cloned().expect("preset of channel 0");
        assert_ne!(carried, Value::Int(0));
        let values = capture_with_preset(&tree, 0, &[Section::Eq]);
        let mut other = tree.clone();
        let path = processing::scope_path(&other, Scope::Channel, 1).expect("path");
        other.at_mut(&path).expect("node").set("eqLowGain", Value::Double(0.1));
        other.at_mut(&path).expect("node").set(PRESET, Value::Int(0));
        let changes = restore(&other, 1, &values);
        let Change::PropertyChanged { name, value, .. } = changes.last().expect("last") else { panic!() };
        assert_eq!(name, PRESET);
        assert_eq!(*value, carried);
    }

    #[test]
    fn effects_follow_the_channel_not_the_position_in_the_tree() {
        let mut tree = tree();
        let fx = processing::effects_path(&tree, 0).expect("fx");
        tree.at_mut(&fx).expect("node").set("reverbMix", Value::Double(0.9));
        let values = capture(&tree, 0, &[Section::Reverb]);
        let changes = restore(&tree, 2, &values);
        let target = processing::effects_path(&tree, 2).expect("fx 2");
        assert!(changes.iter().any(|c| matches!(c, Change::PropertyChanged { path, name, .. } if *path == target && name == "reverbMix")));
    }

    #[test]
    fn reset_gives_the_factory_values_and_keeps_the_switch() {
        let mut tree = tree();
        let path = processing::scope_path(&tree, Scope::Channel, 0).expect("path");
        let node = tree.at_mut(&path).expect("node");
        node.set("eqHighGain", Value::Double(0.9));
        node.set("eqOn", Value::Bool(false));
        let changes = reset(&tree, 0, Section::Eq);
        assert!(changes.iter().all(|c| !matches!(c, Change::PropertyChanged { name, .. } if name == "eqOn")));
        for change in &changes {
            run(&mut tree, change);
        }
        assert_eq!(value(&tree, 0, "eqHighGain"), Some(Value::Double(0.5)));
        assert_eq!(value(&tree, 0, "eqOn"), Some(Value::Bool(false)));
        assert!(reset(&tree, 0, Section::Eq).is_empty());
    }

    /// What a console does with a write: a microphone type brings its own gain.
    fn obey(tree: &mut Node, change: &Change) {
        run(tree, change);
        let Change::PropertyChanged { path, name, value } = change else { return };
        if name == MICROPHONE_TYPE
            && let Some((property, gain)) =
                crate::restore::classify::gain_of_type(value.as_i64().unwrap_or(-1))
        {
            tree.at_mut(path).expect("input").set(property, Value::Int(gain as i32));
        }
    }

    #[test]
    fn im1_undoing_a_microphone_type_brings_the_gain_back_and_never_more() {
        use crate::codes::Coded;
        use crate::inputs::{self, MicrophoneType};
        let mut start = tree();
        let path = inputs::input(&start, 0).expect("input").path;
        let input = start.at_mut(&path).expect("input");
        input.set(MICROPHONE_TYPE, MicrophoneType::Dynamic.value());
        input.set("inputMicrophoneGain", Value::Int(30));
        input.set("inputInstrumentGain", Value::Int(7));
        input.set("inputPower", Value::Int(1));
        let before = start.at(&path).cloned();
        for kind in [MicrophoneType::Condenser, MicrophoneType::LineIn, MicrophoneType::Instrument] {
            let plan = inputs::microphone_type_plan(&start, 0, kind).expect("plan");
            let undo = inverse(&start, &plan.changes);
            let names: Vec<&str> = undo
                .iter()
                .filter_map(|c| match c {
                    Change::PropertyChanged { name, .. } => Some(name.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(names, [&[MICROPHONE_TYPE][..], &SET_BY_TYPE[..]].concat(), "{kind:?}");
            let mut console = start.clone();
            plan.changes.iter().for_each(|c| obey(&mut console, c));
            undo.iter().for_each(|c| obey(&mut console, c));
            assert_eq!(console.at(&path).cloned(), before, "{kind:?}");
        }
    }

    #[test]
    fn inverse_restores_the_old_values_in_reverse_order() {
        let mut tree = tree();
        let path = processing::scope_path(&tree, Scope::Channel, 0).expect("path");
        let before = tree.clone();
        let changes = vec![
            processing::set_named(&path, "eqLowGain", 0.9).expect("change"),
            processing::set_named(&path, "eqLowGain", 0.2).expect("change"),
            processing::set_named(&path, "hpfOn", false).expect("change"),
        ];
        let undo = inverse(&tree, &changes);
        assert_eq!(undo.len(), 2, "one inverse per property");
        for change in &changes {
            run(&mut tree, change);
        }
        assert_ne!(tree, before);
        for change in &undo {
            run(&mut tree, change);
        }
        assert_eq!(tree, before);
    }
}
