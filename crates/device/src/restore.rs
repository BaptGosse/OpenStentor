//! Restoring a saved show: the ordered writes that bring the console back to the show, what has
//! to be done by hand, what cannot be restored, and the engine that sends the writes.
//!
//! A restore is a [`Plan`]: steps grouped in [`Stage`]s (structure first, then inputs,
//! processing, mixes, pads and settings), each step naming what it changes in words. Only what
//! the table of [`ranges`] holds is ever written, with the values it allows; dangerous changes
//! (phantom power, large gain increases, anything that suddenly gets louder, custom mix levels)
//! are kept apart and off unless the user opts in. Nodes are matched by identity (`inputId`,
//! `padIdx`, `effectsIdx`…), so a show made on another layout or firmware restores what it has in
//! common with the console. A show of the other model of console is first made into one of this
//! model.
//!
//! A step never holds a path of the console tree, only the identity of its target
//! ([`target::Target`]), looked up again right before each message.
//!
//! [`execute::run`] sends a plan at a gentle pace after saving a safety backup, one stage at a
//! time, and after each stage asks the console for a fresh full state to compare with the show:
//! the console does not echo our writes, so this is the only proof that they were applied.
//! Physical fader levels are never written: the console follows the hardware fader, so the
//! faders that differ are reported with the position to set by hand.

pub mod classify;
pub mod console;
pub mod execute;
pub mod labels;
pub mod ranges;
pub mod target;

mod across;
mod build;

use openstentor_i18n::{t, tr, tr_noop};
use std::collections::{BTreeMap, BTreeSet};

use openstentor_protocol::{Node, Value};

use self::build::Builder;
pub use self::classify::{Danger, Denied, Verdict};
pub use self::labels::pad_label;
pub use self::target::{Target, Write};
use crate::guard::{Capabilities, Capability};
use crate::pads::{self, Pad};
use crate::snapshot::Show;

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

    pub fn label(self) -> String {
        match self {
            Category::Channels => tr!("Channels and inputs"),
            Category::Processing => tr!("Processing"),
            Category::Mixes => tr!("Mixes and outputs"),
            Category::Pads => tr!("Pads"),
            Category::Screen => tr!("Screen and buttons"),
            Category::Other => tr!("Other settings"),
        }
    }
}

/// The order in which a restore writes. Each stage is checked against the console before the
/// next one starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    /// Pads added, removed or changed in type, and which source each channel plays.
    Structure,
    Inputs,
    Processing,
    Mixes,
    Pads,
    Settings,
}

impl Stage {
    pub const ALL: [Stage; 6] =
        [Stage::Structure, Stage::Inputs, Stage::Processing, Stage::Mixes, Stage::Pads, Stage::Settings];

    /// The name of the stage, to translate with [`Stage::shown`].
    pub fn label(self) -> &'static str {
        match self {
            Stage::Structure => tr_noop!("Structure"),
            Stage::Inputs => tr_noop!("Inputs"),
            Stage::Processing => tr_noop!("Processing"),
            Stage::Mixes => tr_noop!("Mixes"),
            Stage::Pads => tr_noop!("Pads"),
            Stage::Settings => tr_noop!("Settings"),
        }
    }

    /// [`Stage::label`] in the language in force.
    pub fn shown(self) -> String {
        t(self.label())
    }
}

/// Something a restore can be limited to: one channel, one pad bank…
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemRef {
    /// A channel (fader strip), counted from 0.
    Channel(usize),
    /// An input source by `inputId`.
    Input(i64),
    /// A pad by `padIdx`.
    Pad(i32),
    /// A pad bank, counted from 0.
    Bank(usize),
    /// A mix output by column.
    Output(usize),
    Headphone(usize),
    /// Effects of one `effectsIdx`.
    Effects(i32),
    Master,
    Ducker,
    Screen,
    System,
    Other(String),
}

impl ItemRef {
    /// A stable text form, for files.
    pub fn key(&self) -> String {
        match self {
            ItemRef::Channel(n) => format!("channel:{n}"),
            ItemRef::Input(n) => format!("input:{n}"),
            ItemRef::Pad(n) => format!("pad:{n}"),
            ItemRef::Bank(n) => format!("bank:{n}"),
            ItemRef::Output(n) => format!("output:{n}"),
            ItemRef::Headphone(n) => format!("headphone:{n}"),
            ItemRef::Effects(n) => format!("effects:{n}"),
            ItemRef::Master => "master".into(),
            ItemRef::Ducker => "ducker".into(),
            ItemRef::Screen => "screen".into(),
            ItemRef::System => "system".into(),
            ItemRef::Other(name) => format!("other:{name}"),
        }
    }

    pub fn parse(key: &str) -> Option<ItemRef> {
        let (kind, rest) = key.split_once(':').map_or((key, ""), |(k, r)| (k, r));
        Some(match kind {
            "channel" => ItemRef::Channel(rest.parse().ok()?),
            "input" => ItemRef::Input(rest.parse().ok()?),
            "pad" => ItemRef::Pad(rest.parse().ok()?),
            "bank" => ItemRef::Bank(rest.parse().ok()?),
            "output" => ItemRef::Output(rest.parse().ok()?),
            "headphone" => ItemRef::Headphone(rest.parse().ok()?),
            "effects" => ItemRef::Effects(rest.parse().ok()?),
            "master" => ItemRef::Master,
            "ducker" => ItemRef::Ducker,
            "screen" => ItemRef::Screen,
            "system" => ItemRef::System,
            "other" => ItemRef::Other(rest.to_string()),
            _ => return None,
        })
    }
}

/// The one thing a change is listed under, among all it touches: a channel rather than the input
/// it plays, an output rather than the sources mixed into it.
pub fn subject(category: Category, items: &[ItemRef]) -> Option<&ItemRef> {
    let channel = || items.iter().find(|i| matches!(i, ItemRef::Channel(_)));
    let first = (category == Category::Channels).then(channel).flatten();
    first.or_else(|| items.first())
}

/// What part of a show to restore. Empty sets mean no restriction, so the default restores
/// everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub categories: BTreeSet<Category>,
    /// Everything that touches one of these.
    pub items: BTreeSet<ItemRef>,
    /// Only what is listed under one of these (see [`subject`]).
    pub subjects: BTreeSet<(Category, ItemRef)>,
}

impl Selection {
    pub fn all() -> Selection {
        Selection::default()
    }

    pub fn of_category(category: Category) -> Selection {
        Selection::all().with_category(category)
    }

    pub fn of_item(item: ItemRef) -> Selection {
        Selection::all().with_item(item)
    }

    pub fn of_items(items: impl IntoIterator<Item = ItemRef>) -> Selection {
        Selection { items: items.into_iter().collect(), ..Selection::default() }
    }

    /// Exactly the changes listed under `subjects`: nothing when there are none.
    pub fn of_subjects(subjects: impl IntoIterator<Item = (Category, ItemRef)>) -> Selection {
        let subjects: BTreeSet<(Category, ItemRef)> = subjects.into_iter().collect();
        if subjects.is_empty() {
            Selection::touched(&[])
        } else {
            Selection { subjects, ..Selection::default() }
        }
    }

    /// What an undo covers: the items a restore touched. When it touched nothing the selection
    /// matches nothing, instead of everything.
    pub fn touched(items: &[ItemRef]) -> Selection {
        if items.is_empty() {
            Selection::of_item(ItemRef::Other("nothing was touched".into()))
        } else {
            Selection::of_items(items.iter().cloned())
        }
    }

    pub fn with_category(mut self, category: Category) -> Selection {
        self.categories.insert(category);
        self
    }

    pub fn with_item(mut self, item: ItemRef) -> Selection {
        self.items.insert(item);
        self
    }

    pub fn is_all(&self) -> bool {
        self.categories.is_empty() && self.items.is_empty() && self.subjects.is_empty()
    }

    /// Whether a step of `category` that belongs to `items` is part of the selection.
    pub fn allows(&self, category: Category, items: &[ItemRef]) -> bool {
        (self.categories.is_empty() || self.categories.contains(&category))
            && (self.items.is_empty() || items.iter().any(|i| self.items.contains(i)))
            && (self.subjects.is_empty()
                || subject(category, items).is_some_and(|s| self.subjects.contains(&(category, s.clone()))))
    }
}

/// Which dangerous kinds of change the user agreed to, and what is switched on under test.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub allow: BTreeSet<Danger>,
    /// A setting whose capability is off is reported, never written (see [`classify::needs`]).
    pub capabilities: Capabilities,
}

impl Options {
    pub fn allowing(danger: Danger) -> Options {
        Options::default().with(danger)
    }

    pub fn with(mut self, danger: Danger) -> Options {
        self.allow.insert(danger);
        self
    }

    pub fn capable(mut self, capabilities: Capabilities) -> Options {
        self.capabilities = capabilities;
        self
    }

    /// Every dangerous kind of change allowed and everything under test on, to see every difference.
    pub fn everything() -> Options {
        Options {
            allow: Danger::ALL.into_iter().collect(),
            capabilities: Capability::ALL.into_iter().fold(Capabilities::none(), Capabilities::with),
        }
    }

    /// What an undo uses: everything, since it returns to a state the console was in a moment
    /// ago, except the custom mix levels unless the restore to undo wrote some.
    pub fn undo(custom_levels: bool) -> Options {
        let mut options = Options::everything();
        if !custom_levels {
            options.allow.remove(&Danger::CustomLevels);
        }
        options
    }

    pub fn allows(&self, danger: Danger) -> bool {
        self.allow.contains(&danger)
    }
}

/// One user-visible change and the writes that make it.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub category: Category,
    pub stage: Stage,
    /// `Channel 2: microphone gain from 38 to 42 dB`.
    pub description: String,
    /// What the change belongs to: `Channel 2`.
    pub title: String,
    /// What the title is about without a qualifier: `Pad 3` for the title `Pad 3 effects`.
    pub owner: String,
    /// What changes: `Microphone gain`.
    pub label: String,
    pub from: String,
    pub to: String,
    pub items: Vec<ItemRef>,
    /// Why the step waits for the user's agreement; empty for a safe one.
    pub dangers: Vec<Danger>,
    pub writes: Vec<Write>,
}

impl Step {
    /// The change without what it belongs to: `Microphone gain from 38 to 42 dB`.
    pub fn change(&self) -> String {
        labels::change(&self.label, &self.from, &self.to)
    }

    /// What the change is listed under.
    pub fn subject(&self) -> Option<&ItemRef> {
        subject(self.category, &self.items)
    }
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
    /// True when the setting is in no list: it is reported, never written.
    pub unclassified: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FirmwareMismatch {
    pub show: String,
    pub console: String,
}

/// Differences about one thing, with the same wording as the restore preview.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffGroup {
    pub title: String,
    pub category: Category,
    pub entries: Vec<DiffEntry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiffEntry {
    pub description: String,
    pub label: String,
    pub from: String,
    pub to: String,
    pub dangers: Vec<Danger>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Safe writes, in the order to send them (stage by stage).
    pub steps: Vec<Step>,
    /// Writes that need the user's agreement first, and that are not in `steps`.
    pub dangerous: Vec<Step>,
    pub faders: Vec<FaderMove>,
    pub not_restorable: Vec<NotRestorable>,
    pub firmware: Option<FirmwareMismatch>,
    /// Credentials blanked when the show was saved.
    pub redacted: usize,
    /// For a show of another model only: the channel of the show behind each channel of the console
    /// that plays the same source, both counted from 0.
    pub other_model: Option<BTreeMap<usize, usize>>,
}

impl Plan {
    /// The channel of the show a change of channel `index` of the console comes from.
    pub fn channel_in_show(&self, index: usize) -> Option<usize> {
        match &self.other_model {
            Some(channels) => channels.get(&index).copied(),
            None => Some(index),
        }
    }

    /// Every write of the steps, in order.
    pub fn writes(&self) -> impl Iterator<Item = &Write> {
        self.steps.iter().flat_map(|s| &s.writes)
    }

    /// About how many messages the steps take.
    pub fn messages(&self) -> usize {
        self.writes().map(Write::messages).sum()
    }

    /// Everything the steps change, once each.
    pub fn items(&self) -> Vec<ItemRef> {
        let items: BTreeSet<&ItemRef> = self.steps.iter().flat_map(|s| &s.items).collect();
        items.into_iter().cloned().collect()
    }

    /// The dangerous steps that raise `danger`.
    pub fn raising(&self, danger: Danger) -> impl Iterator<Item = &Step> {
        self.dangerous.iter().filter(move |s| s.dangers.contains(&danger))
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

    pub fn in_stage(&self, stage: Stage) -> impl Iterator<Item = &Step> {
        self.steps.iter().filter(move |s| s.stage == stage)
    }

    /// The stages that have something to write, in order.
    pub fn stages(&self) -> Vec<Stage> {
        Stage::ALL.into_iter().filter(|s| self.in_stage(*s).next().is_some()).collect()
    }

    /// Safe and dangerous differences together, grouped by what they belong to.
    pub fn groups(&self) -> Vec<DiffGroup> {
        let mut groups: Vec<DiffGroup> = Vec::new();
        for step in self.steps.iter().chain(&self.dangerous) {
            let entry = DiffEntry {
                description: step.description.clone(),
                label: step.label.clone(),
                from: step.from.clone(),
                to: step.to.clone(),
                dangers: step.dangers.clone(),
            };
            match groups.iter_mut().find(|g| g.title == step.title) {
                Some(group) => group.entries.push(entry),
                None => groups.push(DiffGroup {
                    title: step.title.clone(),
                    category: step.category,
                    entries: vec![entry],
                }),
            }
        }
        groups
    }

    /// True when nothing, not even a dangerous change or a fader, differs.
    pub fn is_identical(&self) -> bool {
        self.steps.is_empty() && self.dangerous.is_empty() && self.faders.is_empty()
    }
}

/// The writes that turn `live` into the show, in order, with what has to be done by hand.
/// `console_firmware` defaults to the version reported in the console tree.
pub fn plan(live: &Node, show: &Show, console_firmware: Option<&str>) -> Plan {
    plan_with(live, show, console_firmware, &Options::default(), &Selection::all())
}

/// Like [`plan`], limited to `selection` and with the dangerous changes `options` allows moved
/// into the steps.
pub fn plan_with(
    live: &Node,
    show: &Show,
    console_firmware: Option<&str>,
    options: &Options,
    selection: &Selection,
) -> Plan {
    plan_from(live, show, console_firmware, options, selection, &References::default())
}

/// Values the console had before this restore made it overwrite them: choosing a microphone type
/// sets a gain, and the gain written after it is judged against the one before the type.
#[derive(Clone, Debug, Default)]
struct References(BTreeMap<(i64, String), Value>);

impl References {
    fn record(&mut self, input: &Node) {
        let Some(id) = target::key_of(input) else { return };
        for name in ["inputMicrophoneGain", "inputInstrumentGain", "inputPower"] {
            if let Some(value) = input.prop(name) {
                self.0.entry((id, name.to_string())).or_insert_with(|| value.clone());
            }
        }
    }

    fn before<'v>(&'v self, node: &Node, property: &str, current: &'v Value) -> &'v Value {
        if node.name != "INPUTSOURCE" || self.0.is_empty() {
            return current;
        }
        target::key_of(node).and_then(|id| self.0.get(&(id, property.to_string()))).unwrap_or(current)
    }
}

fn plan_from(
    live: &Node,
    show: &Show,
    console_firmware: Option<&str>,
    options: &Options,
    selection: &Selection,
    references: &References,
) -> Plan {
    let Some(across) = across::adapt(live, show) else {
        return Builder::new(live, show, options, selection, references).build(console_firmware);
    };
    let mut plan = Builder::new(live, &across.show, options, selection, references).build(console_firmware);
    plan.not_restorable.splice(0..0, across.skipped);
    plan.other_model = Some(across.channels);
    plan
}

/// Whether the console differs from the show in anything that matters: a restorable setting, a
/// dangerous one, a fader position, or something known that a restore can only report.
pub fn differs(live: &Node, show: &Show) -> bool {
    let plan = plan_with(live, show, None, &Options::everything(), &Selection::all());
    !plan.is_identical() || plan.not_restorable.iter().any(|n| !n.unclassified)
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
mod tests;
