//! Restoring a saved show: the ordered writes that bring the console back to the show, and
//! what has to be done by hand or cannot be restored.
//!
//! Nodes are matched by name and position (the n-th `CHANNEL` of the show against the n-th
//! `CHANNEL` of the console); pads and pad effects are matched by `padIdx` and `effectsIdx`.
//! Live state, credentials, network settings and identity are never written. Physical fader
//! levels are never written either: the console follows the hardware fader, so the faders
//! that differ are reported with the position to set by hand.

use opencaster_protocol::{Change, Node, Value, apply};

use crate::controls::{self, PHYSICAL_FADERS, Strip};
use crate::pads::{self, NewPad, Pad, PadType};
use crate::snapshot::{Show, is_sensitive};

/// Fader positions closer than this are considered equal (half a fader step).
const FADER_TOLERANCE: f32 = 0.5 / 127.0;
const VALUE_WIDTH: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Channels,
    Processing,
    Mixes,
    Pads,
    Screen,
    Other,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Channels,
        Category::Processing,
        Category::Mixes,
        Category::Pads,
        Category::Screen,
        Category::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Channels => "Channels and inputs",
            Category::Processing => "Processing",
            Category::Mixes => "Mixes and outputs",
            Category::Pads => "Pads",
            Category::Screen => "Screen and buttons",
            Category::Other => "Other settings",
        }
    }
}

/// One user-visible change and the writes that make it.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub category: Category,
    pub description: String,
    pub changes: Vec<Change>,
}

/// A physical fader whose position differs from the show; levels are fractions (0 to 1).
#[derive(Clone, Debug, PartialEq)]
pub struct FaderMove {
    pub strip: usize,
    pub label: String,
    pub current: f32,
    pub target: f32,
}

/// Part of the show that is left as it is on the console.
#[derive(Clone, Debug, PartialEq)]
pub struct NotRestorable {
    pub what: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FirmwareMismatch {
    pub show: String,
    pub console: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub steps: Vec<Step>,
    pub faders: Vec<FaderMove>,
    pub not_restorable: Vec<NotRestorable>,
    pub firmware: Option<FirmwareMismatch>,
    /// Credentials blanked when the show was saved.
    pub redacted: usize,
}

impl Plan {
    /// Every write, in the order to send them.
    pub fn changes(&self) -> Vec<Change> {
        self.steps.iter().flat_map(|s| s.changes.iter().cloned()).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn count(&self, category: Category) -> usize {
        self.steps.iter().filter(|s| s.category == category).count()
    }

    pub fn in_category(&self, category: Category) -> impl Iterator<Item = &Step> {
        self.steps.iter().filter(move |s| s.category == category)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Write,
    Skip,
    Report(&'static str),
}

/// Top-level nodes that hold settings, with their category. Every other node is skipped.
fn top_category(name: &str) -> Option<Category> {
    Some(match name {
        "CHANNEL" | "INPUTSOURCE" => Category::Channels,
        "EFFECTS_PARAMETERS" | "MASTERCHANNEL" | "DUCKER" | "FXPRESETS" => Category::Processing,
        "MIX" | "RCSYNCMIX" | "MIXMINUSES" | "RCSYNCMIXMINUES" | "STREAMERXMIXPRESET"
        | "STREAMERXSTREAMMIX" | "OUTPUT" | "HEADPHONE" | "AUDIO" => Category::Mixes,
        "SOUNDPADS" | "PADEFFECTS" => Category::Pads,
        "GUI" | "THEME" => Category::Screen,
        "SYSTEM" => Category::Other,
        _ => return None,
    })
}

/// User preferences of `SYSTEM`; the rest of the node is identity, live state or requests.
const SYSTEM_SETTINGS: &[&str] = &[
    "systemMidiControl",
    "systemDateTimezone",
    "systemDateTimeDaylightSavings",
    "systemDateTimeOnHome",
    "systemDateTime24h",
    "systemHapticSetting",
    "systemRecButtonSetting",
];

const FILE_REASON: &str = "the file it points to is not stored in the show";

fn rule(node: &str, property: &str) -> Rule {
    let lower = property.to_ascii_lowercase();
    let transient = ["request", "requested"].iter().any(|s| lower.ends_with(s))
        || ["meter", "pressed", "firmware", "update", "progress"].iter().any(|w| lower.contains(w));
    if is_sensitive(property) || transient {
        return Rule::Skip;
    }
    match (node, property) {
        (_, "mixLevelWithAnchor") => Rule::Skip,
        ("MIX" | "RCSYNCMIX", "mixLink") => Rule::Report("output linking is changed on the console"),
        ("CHANNEL", "channelCueEnable" | "channelWirelessMute") => Rule::Skip,
        ("OUTPUT", "outputMonLevel") => Rule::Skip,
        ("OUTPUT", p) if p.ends_with("Active") => Rule::Skip,
        ("AUDIO", p) => {
            if p == "activeStreamerXMixPreset" {
                Rule::Write
            } else {
                Rule::Skip
            }
        }
        ("GUI", "screenTouched" | "padActiveEdit") => Rule::Skip,
        ("SYSTEM", p) => {
            if SYSTEM_SETTINGS.contains(&p) {
                Rule::Write
            } else {
                Rule::Skip
            }
        }
        ("INPUTSOURCE", "inputId")
        | ("PAD", "padIdx" | "padActive")
        | ("EFFECTS_PARAMETERS", "effectsIdx")
        | ("FXPRESET", "fxPresetIdx") => Rule::Skip,
        ("PAD", "padFilePath" | "padMixerCensorFilePath") => Rule::Report(FILE_REASON),
        _ => Rule::Write,
    }
}

fn pretty(name: &str) -> &str {
    match name {
        "CHANNEL" => "Channel",
        "INPUTSOURCE" => "Input",
        "EFFECTS_PARAMETERS" => "Effects",
        "MASTERCHANNEL" => "Master",
        "DUCKER" => "Ducker",
        "FXPRESETS" => "Effect presets",
        "FXPRESET" => "Preset",
        "MIX" => "Mix",
        "RCSYNCMIX" => "Sync mix",
        "MIXMINUSES" => "Mix-minus",
        "RCSYNCMIXMINUES" => "Sync mix-minus",
        "STREAMERXMIXPRESET" => "Streamer X preset",
        "STREAMERXSTREAMMIX" => "Streamer X mix",
        "OUTPUT" => "Outputs",
        "HEADPHONE" => "Headphones",
        "AUDIO" => "Audio",
        "SOUNDPADS" => "Pads",
        "PADEFFECTS" => "Pad effects",
        "GUI" => "Screen",
        "THEME" => "Theme",
        "SYSTEM" => "System",
        other => other,
    }
}

fn show_value(v: &Value) -> String {
    match v {
        Value::Bool(b) => if *b { "on" } else { "off" }.into(),
        Value::Int(i) => i.to_string(),
        Value::Int64(i) => i.to_string(),
        Value::Double(d) => {
            let text = format!("{d:.3}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if text.is_empty() || text == "-0" { "0".into() } else { text.into() }
        }
        Value::String(s) if s.chars().count() > VALUE_WIDTH => {
            format!("\"{}…\"", s.chars().take(VALUE_WIDTH).collect::<String>())
        }
        Value::String(s) => format!("\"{s}\""),
        Value::Void | Value::Undefined => "none".into(),
        Value::Array(_) | Value::Binary(_) => "data".into(),
    }
}

fn pad_label(index: i32, name: &str) -> String {
    let number = i64::from(index) + 1;
    if name.is_empty() { format!("Pad {number}") } else { format!("Pad {number} \"{name}\"") }
}

fn key_of(node: &Node) -> Option<i64> {
    let key = match node.name.as_str() {
        "PAD" => "padIdx",
        "EFFECTS_PARAMETERS" => "effectsIdx",
        _ => return None,
    };
    node.prop(key).and_then(Value::as_i64)
}

fn keyed(parent: &str, child: &str) -> bool {
    matches!((parent, child), ("SOUNDPADS", "PAD") | ("PADEFFECTS", "EFFECTS_PARAMETERS"))
}

fn has_duplicate_keys(node: &Node) -> bool {
    let mut keys: Vec<i64> = node.children.iter().filter_map(key_of).collect();
    let total = keys.len();
    keys.sort_unstable();
    keys.dedup();
    keys.len() != total
}

fn firmware_of(tree: &Node) -> Option<String> {
    let (_, system) = tree.find("SYSTEM")?;
    system.prop("systemFirmwareVersion").and_then(Value::as_str).map(str::to_string)
}

/// Names of the children of `node`, each once, in order of first appearance.
fn child_names(node: &Node) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for c in &node.children {
        if !names.contains(&c.name.as_str()) {
            names.push(&c.name);
        }
    }
    names
}

fn heard_level(tree: &Node, strip: &Strip) -> Option<f32> {
    if let Some((level, _)) = controls::mix_level(tree, strip) {
        return Some(level);
    }
    let fader = tree.at(&strip.fader)?;
    let max = fader.prop("faderMax").and_then(Value::as_i64).filter(|m| *m > 0).unwrap_or(127);
    Some(fader.prop("faderLevel")?.as_i64()? as f32 / max as f32)
}

struct Builder<'a> {
    show: &'a Show,
    work: Option<Node>,
    plan: Plan,
}

impl Builder<'_> {
    fn skip(&mut self, what: impl Into<String>, reason: impl Into<String>) {
        self.plan.not_restorable.push(NotRestorable { what: what.into(), reason: reason.into() });
    }

    fn structural(&mut self, description: String, changes: Vec<Change>) {
        for change in &changes {
            apply(&mut self.work, change);
        }
        self.plan.steps.push(Step { category: Category::Pads, description, changes });
    }

    fn pads(&mut self) -> bool {
        let show = self.show;
        let Some(work) = self.work.as_ref() else { return false };
        let (Some((_, saved_list)), Some((_, live_list))) =
            (show.tree.find("SOUNDPADS"), work.find("SOUNDPADS"))
        else {
            return false;
        };
        let duplicates = has_duplicate_keys(saved_list) || has_duplicate_keys(live_list);
        let live = pads::pads(work);
        if duplicates {
            self.skip("Pads", "two pads share the same position");
            return false;
        }
        let saved = pads::pads(&show.tree);

        for old in live.iter().filter(|l| !saved.iter().any(|s| s.index == l.index)) {
            let label = pad_label(old.index, &old.name);
            if old.kind == PadType::Sound {
                self.skip(label, "not in the show; kept so that its sound file is not deleted");
                continue;
            }
            let Some(current) = self.work.as_ref().and_then(|w| pads::find_pad(w, old.index)) else {
                continue;
            };
            let writes = self.work.as_ref().and_then(|w| pads::clear_pad_writes(w, &current));
            if let Some(writes) = writes {
                self.structural(format!("{label}: remove"), writes);
            }
        }

        for new in &saved {
            let label = pad_label(new.index, &new.name);
            let old = live.iter().find(|l| l.index == new.index);
            if old.is_some_and(|o| o.kind == new.kind) {
                continue;
            }
            if new.kind == PadType::Sound {
                self.skip(label, "a sound pad cannot be created without its sound file");
                continue;
            }
            if old.is_some_and(|o| o.kind == PadType::Sound) {
                self.skip(label, "replacing a sound pad would delete its sound file");
                continue;
            }
            if matches!(new.kind, PadType::Other(_)) {
                self.skip(label, "unknown pad type");
                continue;
            }
            let pad = NewPad { index: new.index, kind: new.kind, name: new.name.clone(), colour: new.colour };
            let Some(work) = self.work.as_ref() else { continue };
            let writes = match pads::find_pad(work, new.index) {
                Some(current) => pads::replace_pad_writes(work, &current, &pad),
                None => pads::create_pad_writes(work, &pad),
            };
            match writes {
                Some(writes) => {
                    let verb = if old.is_some() { "change type" } else { "add" };
                    self.structural(format!("{label}: {verb}"), writes);
                }
                None => self.skip(label, "the console refused the pad position"),
            }
        }
        true
    }

    fn faders(&mut self, live: &Node) {
        let show = self.show;
        let saved_strips = controls::strips(&show.tree);
        let live_strips = controls::strips(live);
        if saved_strips.is_empty() || live_strips.is_empty() {
            return;
        }
        if saved_strips.len() != live_strips.len() {
            self.skip("Faders", "the console and the show have a different number of faders");
            return;
        }
        for (saved, current) in saved_strips.iter().zip(&live_strips) {
            if saved.is_virtual {
                let level =
                    |tree: &Node, s: &Strip| tree.at(&s.fader).and_then(|f| f.prop("faderLevel")).cloned();
                let (Some(target), Some(now)) = (level(&show.tree, saved), level(live, current)) else {
                    continue;
                };
                if target != now {
                    let number = saved.index + 1 - PHYSICAL_FADERS;
                    self.plan.steps.push(Step {
                        category: Category::Channels,
                        description: format!(
                            "Virtual fader V{number}: faderLevel {} → {}",
                            show_value(&now),
                            show_value(&target)
                        ),
                        changes: vec![Change::PropertyChanged {
                            path: current.fader.clone(),
                            name: "faderLevel".into(),
                            value: target,
                        }],
                    });
                }
                continue;
            }
            let (Some(target), Some(now)) = (heard_level(&show.tree, saved), heard_level(live, current))
            else {
                continue;
            };
            if (target - now).abs() > FADER_TOLERANCE {
                self.plan.faders.push(FaderMove {
                    strip: saved.index,
                    label: format!("Fader {}", saved.index + 1),
                    current: now,
                    target,
                });
            }
        }
    }

    fn redacted(&self, node: &str, property: &str) -> bool {
        self.show.redacted.iter().any(|r| r.split_once('.') == Some((node, property)))
    }

    fn properties(&mut self, saved: &Node, live: &Node, path: &[usize], label: &str, category: Category) {
        for (key, value) in &saved.props {
            if self.redacted(&saved.name, key) {
                continue;
            }
            let current = live.prop(key);
            match rule(&saved.name, key) {
                Rule::Skip => {}
                Rule::Report(reason) => {
                    if current.is_some_and(|c| c != value) {
                        self.skip(format!("{label}: {key}"), reason);
                    }
                }
                Rule::Write => match current {
                    None => self.skip(format!("{label}: {key}"), "this console does not have this setting"),
                    Some(c) if c == value => {}
                    Some(c) => self.plan.steps.push(Step {
                        category,
                        description: format!("{label}: {key} {} → {}", show_value(c), show_value(value)),
                        changes: vec![Change::PropertyChanged {
                            path: path.to_vec(),
                            name: key.clone(),
                            value: value.clone(),
                        }],
                    }),
                },
            }
        }
    }

    fn walk(&mut self, saved: &Node, live: &Node, path: &[usize], label: &str, category: Category) {
        self.properties(saved, live, path, label, category);
        if saved.name == "SYSTEM" {
            return;
        }
        for name in child_names(saved) {
            if keyed(&saved.name, name) {
                self.walk_keyed(saved, live, path, name, category);
                continue;
            }
            let saved_children: Vec<&Node> = saved.children_named(name).map(|(_, n)| n).collect();
            let live_children: Vec<(usize, &Node)> = live.children_named(name).collect();
            let child_label = |i: usize| {
                let base = pretty(name);
                let own =
                    if saved_children.len() > 1 { format!("{base} {}", i + 1) } else { base.to_string() };
                if label.is_empty() { own } else { format!("{label} › {own}") }
            };
            if saved_children.len() != live_children.len() {
                let what = if label.is_empty() {
                    pretty(name).to_string()
                } else {
                    format!("{label} › {}", pretty(name))
                };
                self.skip(
                    what,
                    format!(
                        "the show has {} and the console {}; the layout differs",
                        saved_children.len(),
                        live_children.len()
                    ),
                );
                continue;
            }
            for (i, (s, (index, l))) in saved_children.iter().zip(&live_children).enumerate() {
                let mut child_path = path.to_vec();
                child_path.push(*index);
                self.walk(s, l, &child_path, &child_label(i), category);
            }
        }
    }

    fn walk_keyed(&mut self, saved: &Node, live: &Node, path: &[usize], name: &str, category: Category) {
        if has_duplicate_keys(saved) || has_duplicate_keys(live) {
            return;
        }
        for (_, s) in saved.children_named(name) {
            let Some(key) = key_of(s) else { continue };
            let Some((index, l)) = live.children_named(name).find(|(_, l)| key_of(l) == Some(key)) else {
                continue;
            };
            let index_i32 = i32::try_from(key).unwrap_or(-1);
            let label = match name {
                "PAD" => {
                    let pad_name = s.prop("padName").and_then(Value::as_str).unwrap_or_default();
                    pad_label(index_i32, pad_name)
                }
                _ => format!("{} effects", pad_label(index_i32, "")),
            };
            let mut child_path = path.to_vec();
            child_path.push(index);
            self.walk(s, l, &child_path, &label, category);
        }
    }

    fn top_level(&mut self, live: &Node, pads_ok: bool) {
        let show = self.show;
        let saved_root = &show.tree;
        for name in child_names(saved_root) {
            let Some(category) = top_category(name) else { continue };
            if category == Category::Pads && !pads_ok {
                continue;
            }
            let saved_children: Vec<&Node> = saved_root.children_named(name).map(|(_, n)| n).collect();
            let live_children: Vec<(usize, &Node)> = live.children_named(name).collect();
            if saved_children.len() != live_children.len() {
                self.skip(
                    pretty(name),
                    format!(
                        "the show has {} and the console {}; the layout differs",
                        saved_children.len(),
                        live_children.len()
                    ),
                );
                continue;
            }
            let many = saved_children.len() > 1;
            for (i, (s, (index, l))) in saved_children.iter().zip(&live_children).enumerate() {
                let label =
                    if many { format!("{} {}", pretty(name), i + 1) } else { pretty(name).to_string() };
                self.walk(s, l, &[*index], &label, category);
            }
        }
    }
}

/// The writes that turn `live` into the show, in order, with what has to be done by hand.
/// `console_firmware` defaults to the version reported in the console tree.
pub fn plan(live: &Node, show: &Show, console_firmware: Option<&str>) -> Plan {
    let mut builder = Builder { show, work: Some(live.clone()), plan: Plan::default() };
    builder.plan.redacted = show.redacted.len();
    let show_firmware = show.firmware.clone().or_else(|| firmware_of(&show.tree));
    let live_firmware = console_firmware.map(str::to_string).or_else(|| firmware_of(live));
    if let (Some(show), Some(console)) = (show_firmware, live_firmware)
        && show != console
    {
        builder.plan.firmware = Some(FirmwareMismatch { show, console });
    }
    if show.tree.name != live.name {
        builder.skip("Show", "the show was saved from a different kind of device");
        return builder.plan;
    }
    let pads_ok = builder.pads();
    let Some(work) = builder.work.clone() else { return builder.plan };
    builder.faders(&work);
    builder.top_level(&work, pads_ok);
    builder.plan
}

/// A `PAD` node with the properties of a new pad and the index, type, name and colour of `pad`.
pub fn pad_node(pad: &Pad) -> Node {
    let mut node = Node::new("PAD");
    for (k, v) in pads::new_pad_properties(pad.index) {
        node.set(k, v);
    }
    node.set("padType", Value::Int(pad.kind.raw()));
    node.set("padName", Value::String(pad.name.clone()));
    node.set("padColourIndex", Value::Int(pad.colour));
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;
    use crate::snapshot::ExportOptions;

    fn live() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn show_of(tree: &Node) -> Show {
        Show::from_tree(tree, "Test", Some("1.7.7"), ExportOptions::default())
    }

    fn set(tree: &mut Node, node: &str, nth: usize, key: &str, value: Value) {
        let index = tree.children_named(node).nth(nth).map(|(i, _)| i).expect("node");
        tree.children[index].set(key, value);
    }

    fn pads_node(tree: &mut Node) -> &mut Node {
        let (path, _) = tree.find("SOUNDPADS").expect("pads");
        tree.at_mut(&path).expect("pads")
    }

    #[test]
    fn a_show_of_the_same_state_plans_nothing() {
        let tree = live();
        let plan = plan(&tree, &show_of(&tree), Some("1.7.7"));
        assert!(plan.is_empty(), "{:?}", plan.steps.first());
        assert!(plan.faders.is_empty());
        assert!(plan.not_restorable.is_empty(), "{:?}", plan.not_restorable);
        assert!(plan.firmware.is_none());
        assert!(plan.redacted > 0);
    }

    #[test]
    fn settings_are_planned_with_category_and_description() {
        let tree = live();
        let mut saved = tree.clone();
        set(&mut saved, "CHANNEL", 2, "compressorOn", Value::Bool(false));
        set(&mut saved, "MASTERCHANNEL", 0, "masterDelayOn", Value::Bool(true));
        set(&mut saved, "GUI", 0, "screenDimAfterSeconds", Value::Int(60));
        set(&mut saved, "THEME", 0, "themeId", Value::Int(1));
        set(&mut saved, "SYSTEM", 0, "systemHapticSetting", Value::Int(0));
        set(&mut saved, "HEADPHONE", 1, "headphoneType", Value::Int(2));
        let before = tree.children_named("CHANNEL").nth(2).and_then(|(_, c)| c.prop("compressorOn").cloned());
        let plan = plan(&tree, &show_of(&saved), None);
        assert_eq!(plan.steps.len(), 6, "{:#?}", plan.steps);
        assert_eq!(plan.count(Category::Channels), 1);
        assert_eq!(plan.count(Category::Processing), 1);
        assert_eq!(plan.count(Category::Mixes), 1);
        assert_eq!(plan.count(Category::Screen), 2);
        assert_eq!(plan.count(Category::Other), 1);
        let channel = plan.in_category(Category::Channels).next().expect("step");
        assert_eq!(
            channel.description,
            format!("Channel 3: compressorOn {} → off", show_value(&before.expect("prop")))
        );
        assert!(plan.steps.iter().any(|s| s.description == "Headphones 2: headphoneType 0 → 2"));
    }

    #[test]
    fn live_state_identity_network_and_credentials_are_never_written() {
        let tree = live();
        let mut saved = tree.clone();
        set(&mut saved, "NETWORK", 0, "wifiSSID", Value::String("elsewhere".into()));
        set(&mut saved, "NETWORK", 0, "staticIpSet", Value::Bool(true));
        set(&mut saved, "SYSTEM", 0, "systemSerialNumber", Value::String("YY".into()));
        set(&mut saved, "SYSTEM", 0, "transferModeType", Value::Int(2));
        set(&mut saved, "SYSTEM", 0, "remountPadStorage", Value::Bool(true));
        set(&mut saved, "SYSTEM", 0, "osUpdateAvailable", Value::Bool(true));
        set(&mut saved, "RECORDER", 0, "recordState", Value::Int(1));
        set(&mut saved, "OAUTH", 0, "hasValidToken", Value::Bool(true));
        set(&mut saved, "BUILD", 0, "buildGuiVersion", Value::String("9".into()));
        set(&mut saved, "GUI", 0, "screenTouched", Value::Bool(true));
        set(&mut saved, "GUI", 0, "broadcastMeters", Value::Bool(true));
        set(&mut saved, "CHANNEL", 0, "channelCueEnable", Value::Bool(true));
        set(&mut saved, "MIX", 3, "mixLinkRequest", Value::Bool(true));
        set(&mut saved, "MIX", 3, "mixLevelWithAnchor", Value::String("0.1|0.1".into()));
        set(&mut saved, "SIPADVANCED", 0, "icecastBitrate", Value::Int(1));
        set(&mut saved, "OUTPUT", 0, "outputMonLevel", Value::Double(0.9));
        let (panel, _) = saved.find("PHYSICALINTERFACE").expect("panel");
        let panel = saved.at_mut(&panel).expect("panel");
        for child in &mut panel.children {
            for (k, v) in &mut child.props {
                match (k.as_str(), &v) {
                    ("meterPeakL" | "potLevel", _) => *v = Value::Double(0.5),
                    ("padButtonPressed" | "soloPressed", _) => *v = Value::Bool(true),
                    _ => {}
                }
            }
        }
        let pads = pads_node(&mut saved);
        pads.children[0].set("padActive", Value::Bool(true));
        pads.children[0].set("padProgress", Value::Double(0.5));
        let plan = plan(&tree, &show_of(&saved), Some("1.7.7"));
        assert!(plan.is_empty(), "{:#?}", plan.steps);
        assert!(plan.faders.is_empty());
    }

    #[test]
    fn redacted_properties_are_left_alone() {
        let tree = live();
        let mut saved = tree.clone();
        set(&mut saved, "GUI", 0, "lang", Value::String("fr".into()));
        let mut show = show_of(&saved);
        show.redacted.push("GUI.lang".into());
        assert!(plan(&tree, &show, None).is_empty());
    }

    #[test]
    fn physical_faders_are_reported_and_virtual_faders_written() {
        let tree = live();
        let mut console = SimulatedConsole::new("Test", tree.clone());
        console.move_fader(0, 32);
        console.move_fader(7, 10);
        let moved = console.tree.expect("tree");
        let plan = plan(&moved, &show_of(&tree), None);
        assert_eq!(plan.faders.len(), 1);
        let fader = &plan.faders[0];
        assert_eq!((fader.strip, fader.label.as_str()), (0, "Fader 1"));
        assert!((fader.current - 32.0 / 127.0).abs() < 1e-4);
        assert!((fader.target - 96.0 / 127.0).abs() < 1e-4);
        assert_eq!(plan.steps.len(), 1, "{:#?}", plan.steps);
        let step = &plan.steps[0];
        assert_eq!(step.description, "Virtual fader V2: faderLevel 10 → 82");
        assert!(plan.changes().iter().all(|c| !matches!(
            c,
            Change::PropertyChanged { name, .. } if name == "mixLevelWithAnchor"
        )));
    }

    #[test]
    fn the_offset_strip_targets_what_was_heard() {
        let tree = live();
        let strip = controls::strips(&tree)[4].clone();
        let heard = heard_level(&tree, &strip).expect("level");
        assert!((heard - 0.25).abs() < 1e-4);
    }

    #[test]
    fn firmware_mismatch_is_reported() {
        let tree = live();
        let mut show = show_of(&tree);
        show.firmware = Some("1.6.0".into());
        let plan = plan(&tree, &show, Some("1.7.7"));
        assert_eq!(plan.firmware, Some(FirmwareMismatch { show: "1.6.0".into(), console: "1.7.7".into() }));
        show.firmware = None;
        assert!(super::plan(&tree, &show, None).firmware.is_none());
    }

    #[test]
    fn layout_differences_are_not_restorable() {
        let tree = live();
        let mut saved = tree.clone();
        let extra = saved.children_named("HEADPHONE").next().map(|(_, n)| n.clone()).expect("headphone");
        let mut changed = extra.clone();
        changed.set("headphoneType", Value::Int(3));
        saved.children.push(changed);
        let plan = plan(&tree, &show_of(&saved), None);
        assert!(plan.is_empty());
        assert_eq!(plan.not_restorable.len(), 1);
        assert_eq!(plan.not_restorable[0].what, "Headphones");
    }

    #[test]
    fn pads_are_added_removed_or_reported() {
        let tree = live();
        let all = pads::pads(&tree);
        let sound = all.iter().find(|p| p.kind == PadType::Sound).expect("sound pad").clone();
        let other = all.iter().find(|p| p.kind != PadType::Sound).expect("other pad").clone();
        let free: Vec<i32> =
            (0..pads::PAD_COUNT as i32).filter(|i| !all.iter().any(|p| p.index == *i)).take(2).collect();

        let mut saved = tree.clone();
        let list = pads_node(&mut saved);
        list.children.retain(|p| {
            let idx = p.prop("padIdx").and_then(Value::as_i64);
            idx != Some(i64::from(sound.index)) && idx != Some(i64::from(other.index))
        });
        let mut trigger = pads::parse_pad(&Node::new("PAD"), vec![]);
        trigger.index = free[0];
        trigger.kind = PadType::Trigger;
        trigger.name = "Scene".into();
        trigger.colour = 3;
        let mut node = pad_node(&trigger);
        node.set("padTriggerControl", Value::Int(77));
        list.children.push(node);
        let mut new_sound = trigger.clone();
        new_sound.index = free[1];
        new_sound.kind = PadType::Sound;
        list.children.push(pad_node(&new_sound));

        let plan = plan(&tree, &show_of(&saved), None);
        let descriptions: Vec<&str> = plan.steps.iter().map(|s| s.description.as_str()).collect();
        assert!(descriptions.contains(&format!("{}: remove", pad_label(other.index, &other.name)).as_str()));
        assert!(descriptions.contains(&format!("{}: add", pad_label(free[0], "Scene")).as_str()));
        assert!(
            descriptions.contains(
                &format!("{}: padTriggerControl {} → 77", pad_label(free[0], "Scene"), free[0]).as_str()
            ),
            "{descriptions:#?}"
        );
        let reported: Vec<&str> = plan.not_restorable.iter().map(|n| n.what.as_str()).collect();
        assert!(reported.contains(&pad_label(sound.index, &sound.name).as_str()), "{reported:?}");
        assert!(reported.contains(&pad_label(free[1], "Scene").as_str()));
        assert!(plan.steps.iter().all(|s| s.category == Category::Pads));
    }
}
