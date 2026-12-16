//! Turns the difference between the console and a show into a [`Plan`].
//!
//! Nodes are matched by identity: inputs by `inputId`, pads by `padIdx`, pad effects by
//! `effectsIdx`, presets by `fxPresetIdx`, mixes by (source, output). The others, which have no
//! identity of their own, are matched by position and only as far as both sides have nodes.

use opencaster_protocol::{Change, Node, Value, apply};

use super::classify::{self, Danger, NodeRule, Verdict};
use super::labels::{format_value, pad_label, property_label, switch_label};
use super::{
    Category, FaderMove, FirmwareMismatch, ItemRef, NotRestorable, Options, Plan, Selection, Stage, Step,
};
use crate::controls::{self, PHYSICAL_FADERS, Strip};
use crate::inputs::{self, MICROPHONE_GAIN_DB};
use crate::mixes;
use crate::pads::{self, NewPad, PadType};
use crate::processing::{self, Kind};
use crate::snapshot::Show;

/// Fader positions closer than this are considered equal (half a fader step).
const FADER_TOLERANCE: f32 = 0.5 / 127.0;
const NOT_APPLICABLE: i64 = -1;
const NEEDS_PREAMP: &[&str] = &["inputPower", "inputMicrophoneType"];
/// `inputMicrophoneType` the console sets by itself for wireless transmitters; never offered.
const WIRELESS_TYPE: i64 = 11;

struct Where {
    title: String,
    items: Vec<ItemRef>,
    category: Category,
    stage: Stage,
    /// Added in front of the property name, for rows that belong to two things (a source on an
    /// output).
    prefix: Option<String>,
}

pub(super) struct Builder<'a> {
    pub show: &'a Show,
    pub options: &'a Options,
    pub selection: &'a Selection,
    pub work: Option<Node>,
    pub plan: Plan,
    channels_of_input: Vec<(i64, usize)>,
}

fn pretty(name: &str) -> &str {
    match name {
        "CHANNEL" => "Channels",
        "INPUTSOURCE" => "Inputs",
        "EFFECTS_PARAMETERS" => "Effects",
        "MASTERCHANNEL" => "Master",
        "DUCKER" => "Ducker",
        "FXPRESETS" | "FXPRESET" => "Effect presets",
        "MIX" => "Mixes",
        "RCSYNCMIX" => "Sync mixes",
        "MIXMINUSES" => "Mix-minus",
        "RCSYNCMIXMINUES" => "Sync mix-minus",
        "STREAMERXMIXPRESET" => "Streamer X presets",
        "STREAMERXSTREAMMIX" => "Streamer X mixes",
        "OUTPUT" => "Outputs",
        "HEADPHONE" => "Headphones",
        "AUDIO" => "Audio",
        "SOUNDPADS" | "PAD" => "Pads",
        "PADEFFECTS" => "Pad effects",
        "GUI" => "Screen",
        "THEME" => "Theme",
        "SYSTEM" => "System",
        other => other,
    }
}

fn key_property(name: &str) -> Option<&'static str> {
    match name {
        "PAD" => Some("padIdx"),
        "EFFECTS_PARAMETERS" => Some("effectsIdx"),
        "INPUTSOURCE" => Some("inputId"),
        "FXPRESET" => Some("fxPresetIdx"),
        _ => None,
    }
}

fn key_of(node: &Node) -> Option<i64> {
    node.prop(key_property(&node.name)?).and_then(Value::as_i64)
}

fn has_duplicate_keys(nodes: &[(usize, &Node)]) -> bool {
    let mut keys: Vec<i64> = nodes.iter().filter_map(|(_, n)| key_of(n)).collect();
    let total = keys.len();
    keys.sort_unstable();
    keys.dedup();
    keys.len() != total
}

fn firmware_of(tree: &Node) -> Option<String> {
    let (_, system) = tree.find("SYSTEM")?;
    system.prop("systemFirmwareVersion").and_then(Value::as_str).map(str::to_string)
}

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

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Double(x), Value::Double(y)) => (x - y).abs() < 1e-9 || (x.is_nan() && y.is_nan()),
        _ => a == b,
    }
}

fn invalid(property: &str, value: &Value) -> Option<&'static str> {
    if let Value::Double(d) = value
        && !d.is_finite()
    {
        return Some("the show holds a value that is not a number");
    }
    let n = value.as_f64()?;
    if let Some(p) = processing::param(property)
        && p.kind != Kind::Bool
        && (n < p.min - 1e-9 || n > p.max + 1e-9)
    {
        return Some("the value is outside the range the console accepts");
    }
    if property == "inputMicrophoneGain" && !MICROPHONE_GAIN_DB.contains(&(n.round() as i32)) {
        return Some("the gain is outside the range of the preamp");
    }
    None
}

impl<'a> Builder<'a> {
    pub fn new(live: &Node, show: &'a Show, options: &'a Options, selection: &'a Selection) -> Self {
        let channels_of_input = show
            .tree
            .children_named("CHANNEL")
            .enumerate()
            .filter_map(|(k, (_, c))| Some((c.prop("channelInputSource")?.as_i64()?, k)))
            .filter(|(id, _)| *id >= 0)
            .collect();
        Builder {
            show,
            options,
            selection,
            work: Some(live.clone()),
            plan: Plan::default(),
            channels_of_input,
        }
    }

    fn skip(&mut self, what: impl Into<String>, reason: impl Into<String>) {
        self.plan.not_restorable.push(NotRestorable {
            what: what.into(),
            reason: reason.into(),
            unclassified: false,
        });
    }

    fn unclassified(&mut self, what: impl Into<String>, reason: impl Into<String>) {
        self.plan.not_restorable.push(NotRestorable {
            what: what.into(),
            reason: reason.into(),
            unclassified: true,
        });
    }

    fn selected(&self, w: &Where) -> bool {
        self.selection.allows(w.category, &w.items)
    }

    fn push(
        &mut self,
        w: &Where,
        label: &str,
        from: String,
        to: String,
        changes: Vec<Change>,
        danger: Option<Danger>,
    ) {
        let step = Step {
            category: w.category,
            stage: w.stage,
            description: format!("{} · {label} {from} → {to}", w.title),
            title: w.title.clone(),
            label: label.to_string(),
            from,
            to,
            items: w.items.clone(),
            danger,
            changes,
        };
        match danger {
            Some(d) if !self.options.allows(d) => self.plan.dangerous.push(step),
            _ => self.plan.steps.push(step),
        }
    }

    fn structural(&mut self, w: &Where, what: &str, changes: Vec<Change>) {
        for change in &changes {
            apply(&mut self.work, change);
        }
        self.plan.steps.push(Step {
            category: w.category,
            stage: Stage::Structure,
            description: format!("{}: {what}", w.title),
            title: w.title.clone(),
            label: what.to_string(),
            from: String::new(),
            to: String::new(),
            items: w.items.clone(),
            danger: None,
            changes,
        });
    }

    fn input_channels(&self, id: i64) -> Vec<usize> {
        self.channels_of_input.iter().filter(|(i, _)| *i == id).map(|(_, k)| *k).collect()
    }

    fn input_name(&self, id: i64) -> String {
        match self.input_channels(id).first() {
            Some(k) => format!("Channel {}", k + 1),
            None => inputs::source_label(id).text,
        }
    }

    fn pad_where(&self, index: i32, name: &str, stage: Stage, suffix: &str) -> Where {
        let mut items = vec![ItemRef::Pad(index)];
        if let Some((bank, _)) = pads::slot_of(index) {
            items.push(ItemRef::Bank(bank));
        }
        Where {
            title: format!("{}{suffix}", pad_label(index, name)),
            items,
            category: Category::Pads,
            stage,
            prefix: None,
        }
    }

    fn pads(&mut self) -> bool {
        let show = self.show;
        let Some(work) = self.work.as_ref() else { return false };
        let (Some((_, saved_list)), Some((_, live_list))) =
            (show.tree.find("SOUNDPADS"), work.find("SOUNDPADS"))
        else {
            return false;
        };
        let saved_nodes: Vec<(usize, &Node)> = saved_list.children.iter().enumerate().collect();
        let live_nodes: Vec<(usize, &Node)> = live_list.children.iter().enumerate().collect();
        if has_duplicate_keys(&saved_nodes) || has_duplicate_keys(&live_nodes) {
            self.skip("Pads", "two pads share the same position");
            return false;
        }
        let live = pads::pads(work);
        let saved = pads::pads(&show.tree);

        for old in live.iter().filter(|l| !saved.iter().any(|s| s.index == l.index)) {
            let w = self.pad_where(old.index, &old.name, Stage::Structure, "");
            if !self.selected(&w) {
                continue;
            }
            if old.kind == PadType::Sound {
                self.skip(w.title, "not in the show; kept so that its sound file is not deleted");
                continue;
            }
            let Some(current) = self.work.as_ref().and_then(|w| pads::find_pad(w, old.index)) else {
                continue;
            };
            let writes = self.work.as_ref().and_then(|w| pads::clear_pad_writes(w, &current));
            if let Some(writes) = writes {
                self.structural(&w, "remove", writes);
            }
        }

        for new in &saved {
            let w = self.pad_where(new.index, &new.name, Stage::Structure, "");
            let old = live.iter().find(|l| l.index == new.index);
            if old.is_some_and(|o| o.kind == new.kind) || !self.selected(&w) {
                continue;
            }
            if new.kind == PadType::Sound {
                let reason = if show.sound_for(new.index).is_some() {
                    "its sound is stored in the show; add it from the pad page, which sends the file"
                } else {
                    "a sound pad cannot be created without its sound file"
                };
                self.skip(w.title, reason);
                continue;
            }
            if old.is_some_and(|o| o.kind == PadType::Sound) {
                self.skip(w.title, "replacing a sound pad would delete its sound file");
                continue;
            }
            if matches!(new.kind, PadType::Other(_)) {
                self.skip(w.title, "unknown pad type");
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
                    self.structural(&w, verb, writes);
                }
                None => self.skip(w.title, "the console refused the pad position"),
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
            let w = Where {
                title: format!("Channel {}", saved.index + 1),
                items: vec![ItemRef::Channel(saved.index)],
                category: Category::Channels,
                stage: Stage::Mixes,
                prefix: None,
            };
            if !self.selected(&w) {
                continue;
            }
            if saved.is_virtual {
                let level =
                    |tree: &Node, s: &Strip| tree.at(&s.fader).and_then(|f| f.prop("faderLevel")).cloned();
                let (Some(target), Some(now)) = (level(&show.tree, saved), level(live, current)) else {
                    continue;
                };
                if target != now {
                    let number = saved.index + 1 - PHYSICAL_FADERS;
                    let w = Where { title: format!("Virtual fader V{number}"), ..w };
                    self.push(
                        &w,
                        "Level",
                        format_value("faderLevel", &now),
                        format_value("faderLevel", &target),
                        vec![Change::PropertyChanged {
                            path: current.fader.clone(),
                            name: "faderLevel".into(),
                            value: target,
                        }],
                        None,
                    );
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

    fn properties(&mut self, saved: &Node, live: &Node, path: &[usize], w: &Where) {
        if !self.selected(w) {
            return;
        }
        let mut type_planned = false;
        let mut order: Vec<&(String, Value)> = saved.props.iter().collect();
        order.sort_by_key(|(k, _)| k != "inputMicrophoneType");
        for (key, value) in order {
            if self.redacted(&saved.name, key) {
                continue;
            }
            let current = live.prop(key);
            let verdict = classify::classify(&saved.name, key);
            let label = property_label(&saved.name, key);
            let label = if matches!(value, Value::Bool(_)) { switch_label(&label) } else { label };
            let label = match &w.prefix {
                Some(prefix) => format!(
                    "{prefix} {}",
                    label
                        .chars()
                        .next()
                        .map_or(String::new(), |c| c.to_lowercase().chain(label.chars().skip(1)).collect())
                ),
                None => label,
            };
            match verdict {
                Verdict::Deny(_) => {}
                Verdict::Report(reason) => {
                    if current.is_some_and(|c| !values_equal(c, value)) {
                        self.skip(format!("{}: {key}", w.title), reason);
                    }
                }
                Verdict::Unclassified => {
                    if current.is_some_and(|c| !values_equal(c, value)) {
                        self.unclassified(
                            format!("{} · {key}", w.title),
                            "not restored: the effect of this setting is not known",
                        );
                    }
                }
                Verdict::Write | Verdict::Guarded(_) => {
                    let what = format!("{} · {label}", w.title);
                    let Some(current) = current else {
                        self.skip(what, "this console does not have this setting");
                        continue;
                    };
                    let reset_by_type =
                        type_planned && matches!(key.as_str(), "inputMicrophoneGain" | "inputInstrumentGain");
                    if values_equal(current, value) && !reset_by_type {
                        continue;
                    }
                    if key == "inputMicrophoneType" && value.as_i64() == Some(WIRELESS_TYPE) {
                        self.skip(what, "set by the console for wireless transmitters");
                        continue;
                    }
                    if std::mem::discriminant(current) != std::mem::discriminant(value) {
                        self.skip(what, "the console stores this setting differently");
                        continue;
                    }
                    if NEEDS_PREAMP.contains(&key.as_str())
                        && (current.as_i64() == Some(NOT_APPLICABLE)
                            || value.as_i64() == Some(NOT_APPLICABLE))
                    {
                        self.skip(what, "this input has no preamp on the console or in the show");
                        continue;
                    }
                    if let Some(reason) = invalid(key, value) {
                        self.skip(what, reason);
                        continue;
                    }
                    let danger = match verdict {
                        Verdict::Guarded(d) if d.raises(key, current, value) => Some(d),
                        _ => None,
                    };
                    let stage = if key == "channelInputSource" { Stage::Structure } else { w.stage };
                    let w = Where {
                        title: w.title.clone(),
                        items: w.items.clone(),
                        category: w.category,
                        stage,
                        prefix: w.prefix.clone(),
                    };
                    let from = if reset_by_type && values_equal(current, value) {
                        "reset by the microphone type".to_string()
                    } else {
                        format_value(key, current)
                    };
                    self.push(
                        &w,
                        &label,
                        from,
                        format_value(key, value),
                        vec![Change::PropertyChanged {
                            path: path.to_vec(),
                            name: key.clone(),
                            value: value.clone(),
                        }],
                        danger,
                    );
                    if key == "inputMicrophoneType" {
                        type_planned = true;
                    }
                }
            }
        }
    }

    /// Pairs the nodes of one kind that sit directly under the root, by position as far as both
    /// sides go; a difference in count is reported once.
    fn positional<'n>(
        &mut self,
        name: &'n str,
        saved: &'n Node,
        live: &'n Node,
        parent: &str,
    ) -> Vec<(usize, &'n Node, usize, &'n Node)> {
        let saved_nodes: Vec<&Node> = saved.children_named(name).map(|(_, n)| n).collect();
        let live_nodes: Vec<(usize, &Node)> = live.children_named(name).collect();
        if saved_nodes.len() != live_nodes.len() {
            let what = if parent.is_empty() {
                pretty(name).to_string()
            } else {
                format!("{parent} › {}", pretty(name))
            };
            self.skip(
                what,
                format!(
                    "the show has {} and the console {}; the first {} are restored",
                    saved_nodes.len(),
                    live_nodes.len(),
                    saved_nodes.len().min(live_nodes.len())
                ),
            );
        }
        saved_nodes
            .into_iter()
            .zip(live_nodes)
            .enumerate()
            .map(|(i, (s, (index, l)))| (i, s, index, l))
            .collect()
    }

    /// Pairs nodes of one kind by their identity property.
    fn keyed<'n>(
        &mut self,
        name: &'n str,
        saved: &'n Node,
        live: &'n Node,
        parent: &str,
        singular: &str,
    ) -> Vec<(i64, &'n Node, usize, &'n Node)> {
        let saved_nodes: Vec<(usize, &Node)> = saved.children_named(name).collect();
        let live_nodes: Vec<(usize, &Node)> = live.children_named(name).collect();
        if has_duplicate_keys(&saved_nodes) || has_duplicate_keys(&live_nodes) {
            let what = if parent.is_empty() {
                pretty(name).to_string()
            } else {
                format!("{parent} › {}", pretty(name))
            };
            self.skip(what, "two of them share the same position");
            return Vec::new();
        }
        let mut pairs = Vec::new();
        let mut missing = Vec::new();
        for (_, s) in saved_nodes {
            let Some(key) = key_of(s) else { continue };
            match live_nodes.iter().find(|(_, l)| key_of(l) == Some(key)) {
                Some((index, l)) => pairs.push((key, s, *index, *l)),
                None => missing.push(key + 1),
            }
        }
        if !missing.is_empty() {
            let list: Vec<String> = missing.iter().map(i64::to_string).collect();
            self.skip(
                format!("{singular} {}", list.join(", ")),
                "the show has it but this console does not; the layout differs",
            );
        }
        pairs
    }

    fn singleton(
        &mut self,
        name: &str,
        saved: &Node,
        live: &Node,
        title: &str,
        items: Vec<ItemRef>,
        category: Category,
        stage: Stage,
    ) {
        let pairs = self.positional(name, saved, live, "");
        for (i, s, index, l) in pairs {
            let title = if i == 0 { title.to_string() } else { format!("{title} {}", i + 1) };
            let w = Where { title, items: items.clone(), category, stage, prefix: None };
            self.properties(s, l, &[index], &w);
        }
    }

    fn mixes(&mut self, saved: &Node, live: &Node) {
        let blocks = |root: &Node| {
            let sources = root.children_named("INPUTSOURCE").count();
            let total = root.children_named("MIX").count();
            if sources > 0 && total % sources == 0 { total / sources } else { 0 }
        };
        let (per_saved, per_live) = (blocks(saved), blocks(live));
        let saved_cells: Vec<&Node> = saved.children_named("MIX").map(|(_, n)| n).collect();
        let live_cells: Vec<(usize, &Node)> = live.children_named("MIX").collect();
        let mut pairs: Vec<(usize, usize, &Node, usize, &Node)> = Vec::new();
        if per_saved == 0 || per_live == 0 {
            for (i, s, index, l) in self.positional("MIX", saved, live, "") {
                pairs.push((i / mixes::OUTPUTS.max(1), i % mixes::OUTPUTS.max(1), s, index, l));
            }
        } else {
            if per_saved != per_live {
                self.skip(
                    "Mixes",
                    format!(
                        "the show has {per_saved} outputs per source and the console {per_live}; the common ones are restored"
                    ),
                );
            }
            let sources = saved_cells.len() / per_saved;
            let live_sources = live_cells.len() / per_live;
            if sources != live_sources {
                self.skip(
                    "Mixes",
                    format!("the show has {sources} sources and the console {live_sources}; the common ones are restored"),
                );
            }
            for b in 0..sources.min(live_sources) {
                for o in 0..per_saved.min(per_live) {
                    let (index, l) = live_cells[b * per_live + o];
                    pairs.push((b, o, saved_cells[b * per_saved + o], index, l));
                }
            }
        }
        for (b, o, s, index, l) in pairs {
            let id = b as i64;
            let mut items = vec![ItemRef::Output(o), ItemRef::Input(id)];
            items.extend(self.input_channels(id).into_iter().map(ItemRef::Channel));
            let w = Where {
                title: mixes::output_info(o).name.to_string(),
                items,
                category: Category::Mixes,
                stage: Stage::Mixes,
                prefix: Some(self.input_name(id)),
            };
            self.properties(s, l, &[index], &w);
        }
    }

    fn input_sources(&mut self, saved: &Node, live: &Node) {
        for (id, s, index, l) in self.keyed("INPUTSOURCE", saved, live, "", "Input") {
            let mut items = vec![ItemRef::Input(id)];
            items.extend(self.input_channels(id).into_iter().map(ItemRef::Channel));
            let w = Where {
                title: self.input_name(id),
                items,
                category: Category::Channels,
                stage: Stage::Inputs,
                prefix: None,
            };
            self.properties(s, l, &[index], &w);
        }
    }

    fn effects(&mut self, saved: &Node, live: &Node, base: &[usize], pad_effects: bool) {
        let parent = if pad_effects { "Pad effects" } else { "" };
        for (idx, s, index, l) in self.keyed("EFFECTS_PARAMETERS", saved, live, parent, "Effects") {
            let mut path = base.to_vec();
            path.push(index);
            let index_i32 = i32::try_from(idx).unwrap_or(-1);
            let w = if pad_effects {
                self.pad_where(index_i32, "", Stage::Pads, " effects")
            } else {
                Where {
                    title: format!("Effects {}", idx + 1),
                    items: vec![ItemRef::Effects(index_i32)],
                    category: Category::Processing,
                    stage: Stage::Processing,
                    prefix: None,
                }
            };
            self.properties(s, l, &path, &w);
        }
    }

    fn pad_properties(&mut self, saved: &Node, live: &Node) {
        let (Some((saved_path, saved_list)), Some((live_path, live_list))) =
            (saved.find("SOUNDPADS"), live.find("SOUNDPADS"))
        else {
            return;
        };
        let _ = saved_path;
        for (idx, s, index, l) in self.keyed("PAD", saved_list, live_list, "", "Pad") {
            let mut path = live_path.clone();
            path.push(index);
            let name = s.prop("padName").and_then(Value::as_str).unwrap_or_default();
            let w = self.pad_where(i32::try_from(idx).unwrap_or(-1), name, Stage::Pads, "");
            self.properties(s, l, &path, &w);
        }
    }

    fn presets(&mut self, saved: &Node, live: &Node) {
        let (Some((_, saved_list)), Some((live_path, live_list))) =
            (saved.find("FXPRESETS"), live.find("FXPRESETS"))
        else {
            return;
        };
        for (idx, s, index, l) in self.keyed("FXPRESET", saved_list, live_list, "", "Preset") {
            let mut path = live_path.clone();
            path.push(index);
            let w = Where {
                title: format!("Effect preset {}", idx + 1),
                items: vec![ItemRef::Other(format!("preset {idx}"))],
                category: Category::Processing,
                stage: Stage::Processing,
                prefix: None,
            };
            self.properties(s, l, &path, &w);
        }
    }

    fn top_level(&mut self, live: &Node, pads_ok: bool) {
        let show = self.show;
        let saved = &show.tree;
        for name in child_names(saved) {
            match classify::node_rule(name) {
                NodeRule::Ignore(_) => {}
                NodeRule::Unknown => {
                    let same = saved
                        .children_named(name)
                        .map(|(_, n)| n)
                        .eq(live.children_named(name).map(|(_, n)| n));
                    if !same {
                        self.unclassified(
                            name.to_string(),
                            "not restored: this kind of setting is not known",
                        );
                    }
                }
                NodeRule::Restore => {}
            }
        }
        self.input_sources(saved, live);
        for (name, title, items, category, stage) in [
            ("CHANNEL", "Channel", Vec::new(), Category::Channels, Stage::Processing),
            ("MASTERCHANNEL", "Master", vec![ItemRef::Master], Category::Processing, Stage::Processing),
            ("DUCKER", "Ducker", vec![ItemRef::Ducker], Category::Processing, Stage::Processing),
        ] {
            if name == "CHANNEL" {
                for (i, s, index, l) in self.positional("CHANNEL", saved, live, "") {
                    let w = Where {
                        title: format!("{title} {}", i + 1),
                        items: vec![ItemRef::Channel(i)],
                        category,
                        stage,
                        prefix: None,
                    };
                    self.properties(s, l, &[index], &w);
                }
            } else {
                self.singleton(name, saved, live, title, items, category, stage);
            }
        }
        self.effects(saved, live, &[], false);
        self.presets(saved, live);
        self.mixes(saved, live);
        for (i, s, index, l) in self.positional("RCSYNCMIX", saved, live, "") {
            let w = Where {
                title: format!("Sync mix {}", i + 1),
                items: vec![ItemRef::Other("sync mixes".into())],
                category: Category::Mixes,
                stage: Stage::Mixes,
                prefix: None,
            };
            self.properties(s, l, &[index], &w);
        }
        for (i, s, index, l) in self.positional("MIXMINUSES", saved, live, "") {
            let w = Where {
                title: format!("{} mix-minus", mixes::output_info(i).name),
                items: vec![ItemRef::Output(i)],
                category: Category::Mixes,
                stage: Stage::Mixes,
                prefix: None,
            };
            self.properties(s, l, &[index], &w);
        }
        for (i, s, index, l) in self.positional("RCSYNCMIXMINUES", saved, live, "") {
            let w = Where {
                title: format!("Sync mix-minus {}", i + 1),
                items: vec![ItemRef::Other("sync mixes".into())],
                category: Category::Mixes,
                stage: Stage::Mixes,
                prefix: None,
            };
            self.properties(s, l, &[index], &w);
        }
        for (name, title) in
            [("STREAMERXMIXPRESET", "Streamer X preset"), ("STREAMERXSTREAMMIX", "Streamer X mix")]
        {
            for (i, s, index, l) in self.positional(name, saved, live, "") {
                let w = Where {
                    title: format!("{title} {}", i + 1),
                    items: vec![ItemRef::Other("streamer x".into())],
                    category: Category::Mixes,
                    stage: Stage::Mixes,
                    prefix: None,
                };
                self.properties(s, l, &[index], &w);
            }
        }
        self.singleton(
            "OUTPUT",
            saved,
            live,
            "Outputs",
            vec![ItemRef::Other("outputs".into())],
            Category::Mixes,
            Stage::Mixes,
        );
        for (i, s, index, l) in self.positional("HEADPHONE", saved, live, "") {
            let w = Where {
                title: format!("Headphones {}", i + 1),
                items: vec![ItemRef::Headphone(i)],
                category: Category::Mixes,
                stage: Stage::Mixes,
                prefix: None,
            };
            self.properties(s, l, &[index], &w);
        }
        self.singleton(
            "AUDIO",
            saved,
            live,
            "Audio",
            vec![ItemRef::Other("audio".into())],
            Category::Mixes,
            Stage::Mixes,
        );
        if pads_ok {
            self.pad_properties(saved, live);
            if let (Some((_, saved_list)), Some((live_path, live_list))) =
                (saved.find("PADEFFECTS"), live.find("PADEFFECTS"))
            {
                self.effects(saved_list, live_list, &live_path, true);
            }
        }
        self.singleton(
            "GUI",
            saved,
            live,
            "Screen",
            vec![ItemRef::Screen],
            Category::Screen,
            Stage::Settings,
        );
        self.singleton(
            "THEME",
            saved,
            live,
            "Theme",
            vec![ItemRef::Screen],
            Category::Screen,
            Stage::Settings,
        );
        self.singleton(
            "SYSTEM",
            saved,
            live,
            "System",
            vec![ItemRef::System],
            Category::Other,
            Stage::Settings,
        );
    }

    pub fn build(mut self, console_firmware: Option<&str>) -> Plan {
        let show = self.show;
        self.plan.redacted = show.redacted.len();
        let show_firmware = show.firmware.clone().or_else(|| firmware_of(&show.tree));
        let live_firmware =
            console_firmware.map(str::to_string).or_else(|| self.work.as_ref().and_then(firmware_of));
        if let (Some(show), Some(console)) = (show_firmware, live_firmware)
            && show != console
        {
            self.plan.firmware = Some(FirmwareMismatch { show, console });
        }
        if self.work.as_ref().is_none_or(|w| show.tree.name != w.name) {
            self.skip("Show", "the show was saved from a different kind of device");
            return self.plan;
        }
        let pads_ok = self.pads();
        let Some(work) = self.work.clone() else { return self.plan };
        self.faders(&work);
        self.top_level(&work, pads_ok);
        self.plan.steps.sort_by_key(|s| (s.stage, s.is_source_assignment() && !s.assigns_nothing()));
        self.plan.dangerous.sort_by_key(|s| s.stage);
        self.plan
    }
}
