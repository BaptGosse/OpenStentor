//! Restoring a saved show: the ordered writes that bring the console back to the show, what has
//! to be done by hand, what cannot be restored, and the engine that sends the writes.
//!
//! A restore is a [`Plan`]: steps grouped in [`Stage`]s (structure first, then inputs,
//! processing, mixes, pads and settings), each step naming what it changes in words. Only
//! properties on the allow list of [`classify`] are ever written; dangerous changes (phantom
//! power, large gain increases, louder monitoring) are kept apart and off unless the user opts
//! in. Nodes are matched by identity (`inputId`, `padIdx`, `effectsIdx`…), so a show made on
//! another layout or firmware restores what it has in common with the console.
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

mod build;

use std::collections::BTreeSet;

use opencaster_protocol::{Change, Node, Value};

use self::build::Builder;
pub use self::classify::{Danger, Denied, Verdict};
pub use self::labels::pad_label;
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

    pub fn label(self) -> &'static str {
        match self {
            Stage::Structure => "Structure",
            Stage::Inputs => "Inputs",
            Stage::Processing => "Processing",
            Stage::Mixes => "Mixes",
            Stage::Pads => "Pads",
            Stage::Settings => "Settings",
        }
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

/// What part of a show to restore. Empty sets mean no restriction, so the default restores
/// everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub categories: BTreeSet<Category>,
    pub items: BTreeSet<ItemRef>,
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
        Selection { categories: BTreeSet::new(), items: items.into_iter().collect() }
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
        self.categories.is_empty() && self.items.is_empty()
    }

    /// Whether a step of `category` that belongs to `items` is part of the selection.
    pub fn allows(&self, category: Category, items: &[ItemRef]) -> bool {
        (self.categories.is_empty() || self.categories.contains(&category))
            && (self.items.is_empty() || items.iter().any(|i| self.items.contains(i)))
    }
}

/// Which dangerous kinds of change the user agreed to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub allow: BTreeSet<Danger>,
}

impl Options {
    pub fn allowing(danger: Danger) -> Options {
        Options { allow: BTreeSet::from([danger]) }
    }

    pub fn with(mut self, danger: Danger) -> Options {
        self.allow.insert(danger);
        self
    }

    /// Every dangerous kind of change allowed; what an undo uses, since it returns to a state
    /// the console was in a moment ago.
    pub fn everything() -> Options {
        Options { allow: Danger::ALL.into_iter().collect() }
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
    /// `Channel 2 · Microphone gain 38 dB → 42 dB`.
    pub description: String,
    /// What the change belongs to: `Channel 2`.
    pub title: String,
    /// What changes: `Microphone gain`.
    pub label: String,
    pub from: String,
    pub to: String,
    pub items: Vec<ItemRef>,
    pub danger: Option<Danger>,
    pub changes: Vec<Change>,
}

impl Step {
    fn is_source_assignment(&self) -> bool {
        self.changes
            .iter()
            .any(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "channelInputSource"))
    }

    /// True for a step that frees a channel (`channelInputSource` -1); these go first, so that
    /// a source is never on two channels at once.
    fn assigns_nothing(&self) -> bool {
        self.changes.iter().any(|c| {
            matches!(c, Change::PropertyChanged { name, value, .. }
                if name == "channelInputSource" && value.as_i64() == Some(-1))
        })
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
    pub danger: Option<Danger>,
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
                danger: step.danger,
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
    Builder::new(live, show, options, selection).build(console_firmware)
}

/// Whether the console differs from the show in anything that matters (a restorable setting,
/// a dangerous one or a fader position).
pub fn differs(live: &Node, show: &Show) -> bool {
    !plan_with(live, show, None, &Options::everything(), &Selection::all()).is_identical()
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
