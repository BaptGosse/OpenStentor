//! Turns the difference between the console and a show into a [`Plan`].
//!
//! Nodes are matched by identity: inputs by `inputId`, pads by `padIdx`, pad effects by
//! `effectsIdx`, presets by `fxPresetIdx`, mixes by (source, output). The others, which have no
//! identity of their own, are matched by position and only as far as both sides have nodes.
//!
//! `work` is the console as it will be once the structure steps are done, including what the
//! console does by itself after them.

use openstentor_i18n::{t, tr, tr_noop};
use std::collections::{BTreeMap, BTreeSet};

use openstentor_protocol::{Node, Value, apply};

use super::classify::{self, Danger, NodeRule, Verdict};
use super::labels::{self, format_value, pad_label, property_label};
use super::ranges;
use super::target::{Target, Write, is_linked, key_of, owns_file};
use super::{
    Category, FaderMove, FirmwareMismatch, ItemRef, NotRestorable, Options, Plan, References, Selection,
    Stage, Step,
};
use crate::controls::{self, Strip};
use crate::inputs;
use crate::layout::{Layout, Model};
use crate::level;
use crate::mixes;
use crate::pads::{self, NewPad, PadType};
use crate::snapshot::Show;

/// Fader positions closer than this are considered equal (half a fader step).
const FADER_TOLERANCE: f32 = 0.5 / 127.0;
const NOT_APPLICABLE: i64 = -1;
const NO_SOURCE: i64 = -1;
const NEEDS_PREAMP: &[&str] = &["inputPower", "inputMicrophoneType"];
/// `outputMixMinus` of an output with a mix of its own.
const CUSTOM_MIX: i64 = 2;
/// `inputMicrophoneType` the console sets by itself for wireless transmitters; never offered.
const WIRELESS_TYPE: i64 = 11;

struct Where {
    title: String,
    /// What the title is about without a qualifier: the pad, for the effects of a pad.
    owner: String,
    items: Vec<ItemRef>,
    category: Category,
    stage: Stage,
    /// Added in front of the property name, for rows that belong to two things (a source on an
    /// output).
    prefix: Option<String>,
    /// Dangers of every change of this thing, on top of those of the change itself.
    dangers: Vec<Danger>,
}

impl Where {
    fn new(title: impl Into<String>, items: Vec<ItemRef>, category: Category, stage: Stage) -> Where {
        let title = title.into();
        Where { owner: title.clone(), title, items, category, stage, prefix: None, dangers: Vec::new() }
    }
}

/// Settings the console overwrites by itself when `changed` is written, so that they have to be
/// written after it even when they are already right.
fn reset_by(node: &str, changed: &str) -> &'static [&'static str] {
    match (node, changed) {
        ("INPUTSOURCE", "inputMicrophoneType") => {
            &["inputMicrophoneGain", "inputInstrumentGain", "inputPower"]
        }
        ("PAD", "padTriggerCustom") => {
            &["padTriggerControl", "padTriggerChannel", "padTriggerOn", "padTriggerOff"]
        }
        ("OUTPUT", "outputMonFixed") => &["outputMonMute"],
        ("CHANNEL", "channelOutputMute" | "channelTalkbackEnable" | "channelCurrentFxPreset") => &[],
        ("CHANNEL", _) => &["channelCurrentFxPreset"],
        _ => &[],
    }
}

/// Writing order inside one node: what resets other settings first, the preset last, because any
/// other value of the channel clears it.
fn rank(property: &str) -> u8 {
    match property {
        "inputMicrophoneType" | "padTriggerCustom" | "outputMonFixed" => 0,
        "channelCurrentFxPreset" => 2,
        _ => 1,
    }
}

/// Sources made of two combo inputs. Their channels are emptied before the pair goes on the first
/// one.
const STEREO_PAIRS: std::ops::RangeInclusive<i64> = 4..=6;

/// Combo inputs a source uses: a stereo pair uses two of them.
fn inputs_of(source: i64) -> [i64; 2] {
    match source {
        4 => [0, 1],
        5 => [1, 2],
        6 => [2, 3],
        other => [other, other],
    }
}

fn overlap(a: i64, b: i64) -> bool {
    a >= 0 && b >= 0 && inputs_of(a).iter().any(|i| inputs_of(b).contains(i))
}

pub(super) struct Builder<'a> {
    pub show: &'a Show,
    pub options: &'a Options,
    pub selection: &'a Selection,
    pub work: Option<Node>,
    pub plan: Plan,
    references: &'a References,
    /// Sliders of the console.
    physical: usize,
    /// Faders of the console, virtual ones included; the channels after them keep their plain number.
    faders: usize,
    grid: pads::Grid,
    channels_of_input: Vec<(i64, usize)>,
    /// Outputs whose custom levels wait for the user's agreement: switching them to their custom
    /// mix waits too, otherwise they would play levels the show does not have.
    held_outputs: BTreeSet<usize>,
}

/// What became of a cell of the mix matrix.
enum Cell {
    Same,
    Planned,
    Held,
    /// Differs, on an output that does not use its custom mix in the show.
    Unheard,
}

/// The name of a channel counted from 0, with the number the interface gives it on a console with
/// `physical` sliders.
fn channel_name(index: usize, physical: usize, faders: usize) -> String {
    match index.checked_sub(physical) {
        Some(n) if index < faders => tr!("Channel V{channel}", channel = n + 1),
        _ => tr!("Channel {channel}", channel = index + 1),
    }
}

/// The model of a layout with what differs between models, for the person to compare.
pub(super) fn describe_model(layout: &Layout) -> String {
    let model = layout.model.shown();
    let faders = layout.physical_faders;
    match layout.model {
        Model::Unknown(_) => tr!("{model}, {faders} faders, pads unknown", model = model, faders = faders),
        _ => tr!(
            "{model}, {faders} faders and {pads} pads per bank",
            model = model,
            faders = faders,
            pads = layout.pads_per_bank
        ),
    }
}

fn pretty(name: &str) -> String {
    let text = match name {
        "CHANNEL" => tr_noop!("Channels"),
        "INPUTSOURCE" => tr_noop!("Inputs"),
        "EFFECTS_PARAMETERS" => tr_noop!("Effects"),
        "MASTERCHANNEL" => tr_noop!("Master"),
        "DUCKER" => tr_noop!("Ducker"),
        "FXPRESETS" | "FXPRESET" => tr_noop!("Effect presets"),
        "MIX" => tr_noop!("Mixes"),
        "RCSYNCMIX" => tr_noop!("Sync mixes"),
        "MIXMINUSES" => tr_noop!("Mix-minus"),
        "RCSYNCMIXMINUES" => tr_noop!("Sync mix-minus"),
        "STREAMERXMIXPRESET" => tr_noop!("Streamer X presets"),
        "STREAMERXSTREAMMIX" => tr_noop!("Streamer X mixes"),
        "OUTPUT" => tr_noop!("Outputs"),
        "HEADPHONE" => tr_noop!("Headphones"),
        "AUDIO" => tr_noop!("Audio"),
        "SOUNDPADS" | "PAD" => tr_noop!("Pads"),
        "PADEFFECTS" => tr_noop!("Pad effects"),
        "GUI" => tr_noop!("Screen"),
        "THEME" => tr_noop!("Theme"),
        "SYSTEM" => tr_noop!("System"),
        other => return other.to_string(),
    };
    t(text)
}

/// "Input 2, 3": the things of one kind that the show has and the console has not.
fn listed(name: &str, list: &str) -> String {
    match name {
        "INPUTSOURCE" => tr!("Input {list}", list = list),
        "EFFECTS_PARAMETERS" => tr!("Effects {list}", list = list),
        "PAD" => tr!("Pad {list}", list = list),
        "FXPRESET" => tr!("Preset {list}", list = list),
        other => format!("{other} {list}"),
    }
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

/// The level of a physical strip. Without a source there is none: the fader itself always reads 0.
fn heard_level(tree: &Node, strip: &Strip) -> Option<f32> {
    controls::mix_level(tree, strip).map(|(level, _)| level)
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Double(x), Value::Double(y)) => (x - y).abs() < 1e-9 || (x.is_nan() && y.is_nan()),
        _ => a == b,
    }
}

impl<'a> Builder<'a> {
    pub fn new(
        live: &Node,
        show: &'a Show,
        options: &'a Options,
        selection: &'a Selection,
        references: &'a References,
    ) -> Self {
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
            references,
            physical: Layout::of(live).physical_faders,
            faders: Layout::of(live).faders(),
            grid: pads::Grid::of(live),
            channels_of_input,
            held_outputs: BTreeSet::new(),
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

    /// Adds a step, to the safe ones or to those that wait for the user; true for the former.
    fn push(
        &mut self,
        w: &Where,
        label: &str,
        (from, to): (String, String),
        writes: Vec<Write>,
        mut dangers: Vec<Danger>,
    ) -> bool {
        dangers.extend(&w.dangers);
        dangers.sort_unstable();
        dangers.dedup();
        let safe = dangers.iter().all(|d| self.options.allows(*d));
        let step = Step {
            category: w.category,
            stage: w.stage,
            description: labels::sentence(&w.title, &labels::change(label, &from, &to)),
            title: w.title.clone(),
            owner: w.owner.clone(),
            label: label.to_string(),
            from,
            to,
            items: w.items.clone(),
            dangers,
            writes,
        };
        if safe {
            self.plan.steps.push(step)
        } else {
            self.plan.dangerous.push(step)
        }
        safe
    }

    /// Adds a change of the pad board and applies it to `work`, with the effects the console
    /// removes by itself together with an effect pad.
    fn structural(&mut self, w: &Where, what: &str, writes: Vec<Write>) -> bool {
        let mut work = self.work.clone();
        for write in &writes {
            let Some(Ok(changes)) = work.as_ref().map(|tree| write.compile(tree)) else { return false };
            for change in &changes {
                apply(&mut work, change);
            }
            if let Write::RemovePad { index, kind: PadType::Effect } = write
                && let Some(tree) = work.as_mut()
                && let Some((path, _)) = pads::effects_parameters(tree, *index)
                && let Some((child, list)) = path.split_last()
                && let Some(list) = tree.at_mut(list)
            {
                list.children.remove(*child);
            }
        }
        self.work = work;
        self.plan.steps.push(Step {
            category: w.category,
            stage: Stage::Structure,
            description: labels::sentence(&w.title, what),
            title: w.title.clone(),
            owner: w.owner.clone(),
            label: what.to_string(),
            from: String::new(),
            to: String::new(),
            items: w.items.clone(),
            dangers: Vec::new(),
            writes,
        });
        true
    }

    fn input_channels(&self, id: i64) -> Vec<usize> {
        self.channels_of_input.iter().filter(|(i, _)| *i == id).map(|(_, k)| *k).collect()
    }

    fn input_name(&self, id: i64) -> String {
        match self.input_channels(id).first() {
            Some(k) => channel_name(*k, self.physical, self.faders),
            None => inputs::source_shown(id),
        }
    }

    fn pad_where(&self, index: i32, name: &str, stage: Stage, effects: bool) -> Where {
        let mut items = vec![ItemRef::Pad(index)];
        if let Some((bank, _)) = self.grid.slot_of(index) {
            items.push(ItemRef::Bank(bank));
        }
        let pad = pad_label(index, name);
        if effects {
            let mut w = Where::new(tr!("{pad} effects", pad = pad), items, Category::Pads, stage);
            w.owner = pad;
            w
        } else {
            Where::new(pad, items, Category::Pads, stage)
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
            self.skip(t(tr_noop!("Pads")), tr!("two pads share the same position"));
            return false;
        }
        let live = pads::pads(work);
        let saved = pads::pads(&show.tree);

        for old in live.iter().filter(|l| !saved.iter().any(|s| s.index == l.index)) {
            let w = self.pad_where(old.index, &old.name, Stage::Structure, false);
            if !self.selected(&w) {
                continue;
            }
            if old.kind == PadType::Sound || self.keeps_file(old.index) {
                self.skip(w.title, tr!("not in the show; kept so that its sound file is not deleted"));
                continue;
            }
            if !self.structural(
                &w,
                &tr!("Removed"),
                vec![Write::RemovePad { index: old.index, kind: old.kind }],
            ) {
                self.skip(w.title, tr!("the pad could not be told from the others"));
            }
        }

        for new in &saved {
            let w = self.pad_where(new.index, &new.name, Stage::Structure, false);
            let old = live.iter().find(|l| l.index == new.index);
            if old.is_some_and(|o| o.kind == new.kind) || !self.selected(&w) {
                continue;
            }
            if new.kind == PadType::Sound {
                let reason = if show.sound_for(new.index).is_some() {
                    tr!("its sound is stored in the show; add it from the pad page, which sends the file")
                } else {
                    tr!("a sound pad cannot be created without its sound file")
                };
                self.skip(w.title, reason);
                continue;
            }
            if old.is_some_and(|o| o.kind == PadType::Sound || self.keeps_file(o.index)) {
                self.skip(w.title, tr!("replacing a sound pad would delete its sound file"));
                continue;
            }
            if matches!(new.kind, PadType::Other(_)) {
                self.skip(w.title, tr!("unknown pad type"));
                continue;
            }
            let pad = NewPad { index: new.index, kind: new.kind, name: new.name.clone(), colour: new.colour };
            let mut writes = Vec::new();
            if let Some(old) = old {
                writes.push(Write::RemovePad { index: old.index, kind: old.kind });
            }
            writes.push(Write::AddPad(pad));
            let verb = if old.is_some() { tr!("Type changed") } else { tr!("Added") };
            if !self.structural(&w, &verb, writes) {
                self.skip(w.title, tr!("the pad cannot be created at this position"));
            }
        }
        true
    }

    fn keeps_file(&self, pad_index: i32) -> bool {
        self.work
            .as_ref()
            .and_then(|w| pads::find_pad(w, pad_index).map(|p| owns_file(w, &p)))
            .unwrap_or(true)
    }

    /// Mutes a channel that the show has muted, ahead of everything else, so that the source it is
    /// about to get is not heard.
    fn mute_first(&mut self, w: &Where, path: usize) {
        const MUTE: &str = "channelOutputMute";
        let Some(work) = self.work.as_ref() else { return };
        let Some(target) = Target::of(work, &[path]) else { return };
        let write = Write::Set { target, property: MUTE.into(), value: Value::Bool(true) };
        let Ok(changes) = write.compile(work) else { return };
        for change in &changes {
            apply(&mut self.work, change);
        }
        let label = property_label("CHANNEL", MUTE);
        let words = (format_value(MUTE, &Value::Bool(false)), format_value(MUTE, &Value::Bool(true)));
        self.push(w, &label, words, vec![write], Vec::new());
    }

    /// Which source each channel plays. A source is never on two channels, not even for an
    /// instant: the channels that give one up are emptied first. When a channel outside the
    /// selection plays the source, the assignment is refused.
    ///
    /// Another source can be heard at once, a microphone for example. The channels that the show has
    /// muted are muted before; when one is left that is not, the sources wait for the user's
    /// agreement, all together, since they depend on each other.
    fn sources(&mut self) {
        const SOURCE: &str = "channelInputSource";
        struct Slot {
            path: usize,
            now: i64,
            wanted: i64,
        }
        let show = self.show;
        let Some(live) = self.work.clone() else { return };
        let saved: Vec<Option<Value>> =
            show.tree.children_named("CHANNEL").map(|(_, c)| c.prop(SOURCE).cloned()).collect();
        let physical = self.physical;
        let faders = self.faders;
        let place = |k: usize| {
            Where::new(
                channel_name(k, physical, faders),
                vec![ItemRef::Channel(k)],
                Category::Channels,
                Stage::Structure,
            )
        };
        let mut slots: Vec<Slot> = Vec::new();
        for (k, (path, channel)) in live.children_named("CHANNEL").enumerate() {
            let now = channel.prop(SOURCE).and_then(Value::as_i64).unwrap_or(NO_SOURCE);
            let mut wanted = now;
            let w = place(k);
            if let Some(Some(value)) = saved.get(k)
                && self.selected(&w)
                && value.as_i64() != Some(now)
            {
                match ranges::check("CHANNEL", SOURCE, value) {
                    Ok(()) => wanted = value.as_i64().unwrap_or(now),
                    Err(reason) => self.skip(labels::titled(&w.title, &tr!("Source")), reason),
                }
            }
            slots.push(Slot { path, now, wanted });
        }
        while let Some((k, other)) = slots.iter().enumerate().find_map(|(k, slot)| {
            let taken = |(j, o): &(usize, &Slot)| *j != k && overlap(o.wanted, slot.wanted);
            (slot.wanted != slot.now).then(|| slots.iter().enumerate().find(taken))?.map(|(j, _)| (k, j))
        }) {
            slots[k].wanted = slots[k].now;
            self.skip(
                labels::titled(&channel_name(k, physical, faders), &tr!("Source")),
                tr!(
                    "{channel} already plays it, and a source cannot be on two channels",
                    channel = channel_name(other, physical, faders)
                ),
            );
        }
        let muted = |channel: Option<&Node>| {
            channel.and_then(|c| c.prop("channelOutputMute")).and_then(Value::as_bool) == Some(true)
        };
        let mut heard = false;
        for (k, slot) in slots.iter().enumerate().filter(|(_, s)| s.wanted != s.now && s.wanted >= 0) {
            if muted(live.children.get(slot.path)) {
                continue;
            }
            if muted(show.tree.children_named("CHANNEL").nth(k).map(|(_, c)| c)) {
                self.mute_first(&place(k), slot.path);
            } else {
                heard = true;
            }
        }
        let dangers = if heard { vec![Danger::Louder] } else { Vec::new() };
        let assign = |builder: &mut Self, k: usize, path: usize, from: i64, to: i64| {
            let text = |v: i64| format_value(SOURCE, &Value::Int(v as i32));
            let Some(target) = Target::of(&live, &[path]) else { return };
            let write = Write::Set { target, property: SOURCE.into(), value: Value::Int(to as i32) };
            builder.push(&place(k), &tr!("Source"), (text(from), text(to)), vec![write], dangers.clone());
        };
        let mut freed = BTreeSet::new();
        for (k, slot) in slots.iter().enumerate().filter(|(_, s)| s.wanted != s.now && s.now >= 0) {
            let needed = slots
                .iter()
                .enumerate()
                .any(|(j, o)| j != k && o.wanted != o.now && overlap(o.wanted, slot.now));
            let to_pair = STEREO_PAIRS.contains(&slot.wanted);
            if slot.wanted < 0 || needed || to_pair {
                assign(self, k, slot.path, slot.now, NO_SOURCE);
                freed.insert(k);
            }
        }
        for (k, slot) in slots.iter().enumerate().filter(|(_, s)| s.wanted != s.now && s.wanted >= 0) {
            let from = if freed.contains(&k) { NO_SOURCE } else { slot.now };
            assign(self, k, slot.path, from, slot.wanted);
        }
    }

    fn faders(&mut self, live: &Node) {
        let show = self.show;
        let saved_strips = controls::strips(&show.tree);
        let live_strips = controls::strips(live);
        if saved_strips.is_empty() || live_strips.is_empty() {
            return;
        }
        if saved_strips.len() != live_strips.len() {
            self.skip(
                t(tr_noop!("Faders")),
                tr!("the console and the show have a different number of faders"),
            );
            return;
        }
        for (saved, current) in saved_strips.iter().zip(&live_strips) {
            let w = Where::new(
                channel_name(saved.index, self.physical, self.faders),
                vec![ItemRef::Channel(saved.index)],
                Category::Channels,
                Stage::Mixes,
            );
            if !self.selected(&w) {
                continue;
            }
            if saved.is_virtual != current.is_virtual {
                self.skip(
                    labels::titled(&w.title, &tr!("Level")),
                    tr!("its fader is not of the same kind on this console"),
                );
                continue;
            }
            if saved.is_virtual {
                let level =
                    |tree: &Node, s: &Strip| tree.at(&s.fader).and_then(|f| f.prop("faderLevel")).cloned();
                let (Some(target), Some(now)) = (level(&show.tree, saved), level(live, current)) else {
                    continue;
                };
                if target != now {
                    if let Err(reason) = ranges::check("FADER", "faderLevel", &target) {
                        self.skip(labels::titled(&w.title, &tr!("Level")), reason);
                        continue;
                    }
                    let (Some(node), Some(at)) = (live.at(&current.fader), Target::of(live, &current.fader))
                    else {
                        continue;
                    };
                    let dangers = classify::risks(live, node, "faderLevel", &now, &target);
                    let words = (format_value("faderLevel", &now), format_value("faderLevel", &target));
                    let write = Write::Set { target: at, property: "faderLevel".into(), value: target };
                    self.push(&w, &tr!("Level"), words, vec![write], dangers);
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
                    label: tr!("Fader {fader}", fader = saved.index + 1),
                    current: now,
                    target,
                });
            }
        }
    }

    fn redacted(&self, node: &str, property: &str) -> bool {
        self.show.redacted.iter().any(|r| r.split_once('.') == Some((node, property)))
    }

    fn has_preset(&self, preset: i64) -> bool {
        preset < 0
            || self
                .work
                .as_ref()
                .and_then(|w| w.find("FXPRESETS"))
                .is_some_and(|(_, list)| list.children.iter().any(|p| key_of(p) == Some(preset)))
    }

    fn properties(&mut self, saved: &Node, live: &Node, path: &[usize], w: &Where) {
        if !self.selected(w) {
            return;
        }
        let Some(target) = self.work.as_ref().map(|tree| Target::of(tree, path)) else { return };
        let mut reset: BTreeSet<&'static str> = BTreeSet::new();
        let mut order: Vec<&(String, Value)> = saved.props.iter().collect();
        order.sort_by_key(|(k, _)| rank(k));
        for (key, value) in order {
            if key == "channelInputSource" || self.redacted(&saved.name, key) {
                continue;
            }
            let current = live.prop(key);
            let verdict = classify::classify(&saved.name, key);
            let label = property_label(&saved.name, key);
            let label = match &w.prefix {
                Some(prefix) => {
                    tr!("{source} {property}", source = prefix, property = labels::lowered(&label))
                }
                None => label,
            };
            let differs = current.is_some_and(|c| !values_equal(c, value));
            match verdict {
                Verdict::Deny(_) => {}
                Verdict::Report(reason) => {
                    if differs {
                        self.skip(labels::titled(&w.title, &label), t(reason));
                    }
                }
                Verdict::Unclassified => {
                    if differs {
                        self.unclassified(
                            labels::titled(&w.title, key),
                            tr!("not restored: the effect of this setting is not known"),
                        );
                    }
                }
                Verdict::Write => {
                    let what = labels::titled(&w.title, &label);
                    let Some(current) = current else {
                        self.skip(what, tr!("this console does not have this setting"));
                        continue;
                    };
                    let again = reset.contains(key.as_str()) && value.as_i64() != Some(NOT_APPLICABLE);
                    if !differs && !again {
                        continue;
                    }
                    if classify::needs(key).is_some_and(|c| !self.options.capabilities.has(c)) {
                        self.skip(what, tr!("switched off in Settings, Under test"));
                        continue;
                    }
                    if key == "inputMicrophoneType" && value.as_i64() == Some(WIRELESS_TYPE) {
                        self.skip(what, tr!("set by the console for wireless transmitters"));
                        continue;
                    }
                    if std::mem::discriminant(current) != std::mem::discriminant(value) {
                        self.skip(what, tr!("the console stores this setting differently"));
                        continue;
                    }
                    if NEEDS_PREAMP.contains(&key.as_str())
                        && (current.as_i64() == Some(NOT_APPLICABLE)
                            || value.as_i64() == Some(NOT_APPLICABLE))
                    {
                        self.skip(what, tr!("this input has no preamp on the console or in the show"));
                        continue;
                    }
                    if let Err(reason) = ranges::check(&saved.name, key, value) {
                        self.skip(what, reason);
                        continue;
                    }
                    if ranges::check(&saved.name, key, current).is_err() {
                        self.skip(
                            what,
                            tr!("the console holds a value outside the known range, which could not be put back"),
                        );
                        continue;
                    }
                    if key == "channelCurrentFxPreset" && !value.as_i64().is_some_and(|p| self.has_preset(p))
                    {
                        self.skip(what, tr!("this console does not have this effect preset"));
                        continue;
                    }
                    let Some(target) = target.clone() else {
                        self.skip(what, tr!("it cannot be told from others like it on the console"));
                        continue;
                    };
                    let before = self.references.before(live, key, current);
                    let dangers = self
                        .work
                        .as_ref()
                        .map(|tree| classify::risks(tree, live, key, before, value))
                        .unwrap_or_default();
                    let from = if again && !differs { labels::reset() } else { format_value(key, current) };
                    let write = Write::Set { target, property: key.clone(), value: value.clone() };
                    if key == "channelCurrentFxPreset" && !differs {
                        if let Some(step) = self.plan.steps.last_mut() {
                            step.writes.push(write);
                        }
                        continue;
                    }
                    if self.push(w, &label, (from, format_value(key, value)), vec![write], dangers) {
                        reset.extend(reset_by(&saved.name, key));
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
                pretty(name)
            } else {
                tr!("{parent}, {kind}", parent = parent, kind = pretty(name))
            };
            self.skip(
                what,
                tr!(
                    "the show has {saved} and the console {live}; the first {both} are restored",
                    saved = saved_nodes.len(),
                    live = live_nodes.len(),
                    both = saved_nodes.len().min(live_nodes.len())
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
    ) -> Vec<(i64, &'n Node, usize, &'n Node)> {
        let saved_nodes: Vec<(usize, &Node)> = saved.children_named(name).collect();
        let live_nodes: Vec<(usize, &Node)> = live.children_named(name).collect();
        if has_duplicate_keys(&saved_nodes) || has_duplicate_keys(&live_nodes) {
            let what = if parent.is_empty() {
                pretty(name)
            } else {
                tr!("{parent}, {kind}", parent = parent, kind = pretty(name))
            };
            self.skip(what, tr!("two of them share the same position"));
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
                listed(name, &list.join(", ")),
                tr!("the show has it but this console does not; the layout differs"),
            );
        }
        pairs
    }

    #[allow(clippy::too_many_arguments)] // one value per field of the row template; a struct would only rename them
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
            let title = if i == 0 {
                title.to_string()
            } else {
                tr!("{title} {number}", title = title, number = i + 1)
            };
            let w = Where::new(title, items.clone(), category, stage);
            self.properties(s, l, &[index], &w);
        }
    }

    fn mixes(&mut self, saved: &Node, live: &Node) {
        let blocks = |root: &Node| {
            let sources = root.children_named("INPUTSOURCE").count();
            let total = root.children_named("MIX").count();
            if sources > 0 && total.is_multiple_of(sources) { total / sources } else { 0 }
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
                    t(tr_noop!("Mixes")),
                    tr!("the show has {per_saved} outputs per source and the console {per_live}; the common ones are restored", per_saved = per_saved, per_live = per_live),
                );
            }
            let sources = saved_cells.len() / per_saved;
            let live_sources = live_cells.len() / per_live;
            if sources != live_sources {
                self.skip(
                    t(tr_noop!("Mixes")),
                    tr!("the show has {sources} sources and the console {live_sources}; the common ones are restored", sources = sources, live_sources = live_sources),
                );
            }
            for b in 0..sources.min(live_sources) {
                for o in 0..per_saved.min(per_live) {
                    let (index, l) = live_cells[b * per_live + o];
                    pairs.push((b, o, saved_cells[b * per_saved + o], index, l));
                }
            }
        }
        let mode = |root: &Node, output: usize| {
            root.children_named("MIXMINUSES")
                .nth(output)
                .and_then(|(_, n)| n.prop("outputMixMinus")?.as_i64())
        };
        let mut unheard: BTreeMap<usize, usize> = BTreeMap::new();
        for (b, o, s, index, l) in pairs {
            let id = b as i64;
            let mut items = vec![ItemRef::Output(o), ItemRef::Input(id)];
            items.extend(self.input_channels(id).into_iter().map(ItemRef::Channel));
            let mut w = Where::new(
                mixes::OutputKind::from_index(o).plain_name(),
                items,
                Category::Mixes,
                Stage::Mixes,
            );
            w.prefix = Some(self.input_name(id));
            match self.custom_cell(s, l, &[index], &w, mode(saved, o) == Some(CUSTOM_MIX)) {
                Cell::Same | Cell::Planned => {}
                Cell::Held => {
                    self.held_outputs.insert(o);
                }
                Cell::Unheard => *unheard.entry(o).or_default() += 1,
            }
            self.properties(s, l, &[index], &w);
        }
        for (output, count) in unheard {
            self.skip(
                tr!(
                    "{output}: custom levels of {count} sources",
                    output = mixes::OutputKind::from_index(output).plain_name(),
                    count = count
                ),
                tr!("the output does not use its custom mix in the show, so they are not heard"),
            );
        }
    }

    /// Compares the part of a mix cell that only requests can change: whether it follows the
    /// fader and, when it does not, its own level.
    fn custom_cell(&mut self, saved: &Node, live: &Node, path: &[usize], w: &Where, custom: bool) -> Cell {
        let heard = |n: &Node| {
            n.prop("mixLevelWithAnchor")
                .and_then(Value::as_str)
                .and_then(controls::parse_mix)
                .map(|(level, _)| level.max(0.0))
                .filter(|l| l.is_finite())
        };
        let decibels = |l: Option<f32>| {
            l.map_or_else(|| tr!("none"), |l| level::format_db(level::position_to_db(f64::from(l))))
        };
        let follows = tr!("follows the fader");
        if !self.selected(w) {
            return Cell::Same;
        }
        let (kept, free) = (is_linked(saved), !is_linked(live));
        let (wanted, now) = (heard(saved), heard(live));
        let same_level = matches!((wanted, now), (Some(a), Some(b)) if (a - b).abs() <= FADER_TOLERANCE);
        if (kept && !free) || (!kept && free && same_level) {
            return Cell::Same;
        }
        if !kept && !custom {
            return Cell::Unheard;
        }
        let label = tr!("{source} custom level", source = w.prefix.as_deref().unwrap_or_default());
        let Some(cell) = self.work.as_ref().and_then(|t| Target::of(t, path)) else { return Cell::Same };
        let (words, writes) = if kept {
            ((decibels(now), follows), vec![Write::Relink(cell)])
        } else {
            let Some(wanted_level) = wanted else {
                self.skip(labels::titled(&w.title, &label), tr!("the show holds no level for it"));
                return Cell::Same;
            };
            let set = Write::CellLevel { cell: cell.clone(), level: wanted_level };
            if free {
                ((decibels(now), decibels(wanted)), vec![set])
            } else {
                ((follows, decibels(wanted)), vec![Write::Unlink(cell), set])
            }
        };
        if self.push(w, &label, words, writes, vec![Danger::CustomLevels]) {
            Cell::Planned
        } else {
            Cell::Held
        }
    }

    fn input_sources(&mut self, saved: &Node, live: &Node) {
        for (id, s, index, l) in self.keyed("INPUTSOURCE", saved, live, "") {
            let mut items = vec![ItemRef::Input(id)];
            items.extend(self.input_channels(id).into_iter().map(ItemRef::Channel));
            let w = Where::new(self.input_name(id), items, Category::Channels, Stage::Inputs);
            self.properties(s, l, &[index], &w);
        }
    }

    fn effects(&mut self, saved: &Node, live: &Node, base: &[usize], pad_effects: bool) {
        let parent = if pad_effects { t(tr_noop!("Pad effects")) } else { String::new() };
        let of_a_pad = |n: &&Node| {
            let index = key_of(n).and_then(|i| i32::try_from(i).ok());
            !pad_effects || index.is_some_and(|i| pads::find_pad(&self.show.tree, i).is_some())
        };
        let saved =
            &Node { children: saved.children.iter().filter(of_a_pad).cloned().collect(), ..Node::new("") };
        for (idx, s, index, l) in self.keyed("EFFECTS_PARAMETERS", saved, live, &parent) {
            let mut path = base.to_vec();
            path.push(index);
            let index_i32 = i32::try_from(idx).unwrap_or(-1);
            let w = if pad_effects {
                self.pad_where(index_i32, "", Stage::Pads, true)
            } else {
                Where::new(
                    tr!("Effects {number}", number = idx + 1),
                    vec![ItemRef::Effects(index_i32)],
                    Category::Processing,
                    Stage::Processing,
                )
            };
            self.properties(s, l, &path, &w);
        }
    }

    fn pad_properties(&mut self, saved: &Node, live: &Node) {
        let (Some((_, saved_list)), Some((live_path, live_list))) =
            (saved.find("SOUNDPADS"), live.find("SOUNDPADS"))
        else {
            return;
        };
        for (idx, s, index, l) in self.keyed("PAD", saved_list, live_list, "") {
            let mut path = live_path.clone();
            path.push(index);
            let name = s.prop("padName").and_then(Value::as_str).unwrap_or_default();
            let w = self.pad_where(i32::try_from(idx).unwrap_or(-1), name, Stage::Pads, false);
            self.properties(s, l, &path, &w);
        }
    }

    fn presets(&mut self, saved: &Node, live: &Node) {
        let (Some((_, saved_list)), Some((live_path, live_list))) =
            (saved.find("FXPRESETS"), live.find("FXPRESETS"))
        else {
            return;
        };
        for (idx, s, index, l) in self.keyed("FXPRESET", saved_list, live_list, "") {
            let mut path = live_path.clone();
            path.push(index);
            let w = Where::new(
                tr!("Effect preset {number}", number = idx + 1),
                vec![ItemRef::Other(format!("preset {idx}"))],
                Category::Processing,
                Stage::Processing,
            );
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
                            tr!("not restored: this kind of setting is not known"),
                        );
                    }
                }
                NodeRule::Restore => {}
            }
        }
        self.input_sources(saved, live);
        for (name, title, items, category, stage) in [
            ("CHANNEL", tr_noop!("Channels"), Vec::new(), Category::Channels, Stage::Processing),
            (
                "MASTERCHANNEL",
                tr_noop!("Master"),
                vec![ItemRef::Master],
                Category::Processing,
                Stage::Processing,
            ),
            ("DUCKER", tr_noop!("Ducker"), vec![ItemRef::Ducker], Category::Processing, Stage::Processing),
        ] {
            if name == "CHANNEL" {
                for (i, s, index, l) in self.positional("CHANNEL", saved, live, "") {
                    let w = Where::new(
                        channel_name(i, self.physical, self.faders),
                        vec![ItemRef::Channel(i)],
                        category,
                        stage,
                    );
                    self.properties(s, l, &[index], &w);
                }
            } else {
                self.singleton(name, saved, live, &t(title), items, category, stage);
            }
        }
        self.effects(saved, live, &[], false);
        self.presets(saved, live);
        self.mixes(saved, live);
        for (i, s, index, l) in self.positional("RCSYNCMIX", saved, live, "") {
            let w = Where::new(
                tr!("Sync mix {number}", number = i + 1),
                vec![ItemRef::Other("sync mixes".into())],
                Category::Mixes,
                Stage::Mixes,
            );
            self.properties(s, l, &[index], &w);
        }
        for (i, s, index, l) in self.positional("MIXMINUSES", saved, live, "") {
            let mut w = Where::new(
                tr!("{output} mix-minus", output = mixes::OutputKind::from_index(i).plain_name()),
                vec![ItemRef::Output(i)],
                Category::Mixes,
                Stage::Mixes,
            );
            let to_custom = s.prop("outputMixMinus").and_then(Value::as_i64) == Some(CUSTOM_MIX);
            if to_custom && self.held_outputs.contains(&i) {
                w.dangers.push(Danger::CustomLevels);
            }
            self.properties(s, l, &[index], &w);
        }
        for (i, s, index, l) in self.positional("RCSYNCMIXMINUES", saved, live, "") {
            let w = Where::new(
                tr!("Sync mix-minus {number}", number = i + 1),
                vec![ItemRef::Other("sync mixes".into())],
                Category::Mixes,
                Stage::Mixes,
            );
            self.properties(s, l, &[index], &w);
        }
        for (name, preset) in [("STREAMERXMIXPRESET", true), ("STREAMERXSTREAMMIX", false)] {
            for (i, s, index, l) in self.positional(name, saved, live, "") {
                let number = i + 1;
                let w = Where::new(
                    if preset {
                        tr!("Streamer X preset {number}", number = number)
                    } else {
                        tr!("Streamer X mix {number}", number = number)
                    },
                    vec![ItemRef::Other("streamer x".into())],
                    Category::Mixes,
                    Stage::Mixes,
                );
                self.properties(s, l, &[index], &w);
            }
        }
        self.singleton(
            "OUTPUT",
            saved,
            live,
            &t(tr_noop!("Outputs")),
            vec![ItemRef::Other("outputs".into())],
            Category::Mixes,
            Stage::Mixes,
        );
        for (i, s, index, l) in self.positional("HEADPHONE", saved, live, "") {
            let w = Where::new(
                tr!("Headphones {number}", number = i + 1),
                vec![ItemRef::Headphone(i)],
                Category::Mixes,
                Stage::Mixes,
            );
            self.properties(s, l, &[index], &w);
        }
        self.singleton(
            "AUDIO",
            saved,
            live,
            &t(tr_noop!("Audio")),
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
            &t(tr_noop!("Screen")),
            vec![ItemRef::Screen],
            Category::Screen,
            Stage::Settings,
        );
        self.singleton(
            "THEME",
            saved,
            live,
            &t(tr_noop!("Theme")),
            vec![ItemRef::Screen],
            Category::Screen,
            Stage::Settings,
        );
        self.singleton(
            "SYSTEM",
            saved,
            live,
            &t(tr_noop!("System")),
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
            self.skip(t(tr_noop!("The show")), tr!("the show was saved from a different kind of device"));
            return self.plan;
        }
        let board =
            |tree: &Node| tree.find("SYSTEM").and_then(|(_, s)| s.prop("boardType")).and_then(Value::as_i64);
        if let (Some(theirs), Some(ours)) = (board(&show.tree), self.work.as_ref().and_then(board))
            && theirs != ours
        {
            let describe = |tree: &Node| describe_model(&Layout::of(tree));
            let (saved, current) =
                (describe(&show.tree), self.work.as_ref().map(describe).unwrap_or_default());
            self.skip(
                t(tr_noop!("The show")),
                tr!(
                    "it was saved on another model of console, so nothing of it is restored. The show: {show}. This console: {console}.",
                    show = saved,
                    console = current
                ),
            );
            return self.plan;
        }
        let pads_ok = self.pads();
        self.sources();
        let Some(work) = self.work.clone() else { return self.plan };
        self.faders(&work);
        self.top_level(&work, pads_ok);
        self.plan.steps.sort_by_key(|s| s.stage);
        self.plan.dangerous.sort_by_key(|s| s.stage);
        self.plan
    }
}
