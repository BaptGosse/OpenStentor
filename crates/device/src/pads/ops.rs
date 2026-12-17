//! Copying, moving, swapping, clearing and duplicating pads, each with its inverse.
//!
//! A pad is captured as a [`PadContent`]: every known `PAD` property except its index and its
//! live state (`padActive`, `padProgress`), the properties of its `EFFECTS_PARAMETERS` node and
//! the audio files it refers to. Properties this crate does not know are not copied.
//!
//! Files. The console keeps the files of pad `padIdx` in `pads/<padIdx + 1>/` and nothing in the
//! known captures points elsewhere, so a pad moved to another slot gets its own copy of its
//! file in the new folder rather than a `padFilePath` into its old one: clearing or replacing the
//! old pad cannot then break the new one, whatever the console does with the old folder. A copy
//! reuses an identical file already in the folder. Nothing here deletes a file, but whether the
//! console deletes the sound of a pad that goes away is not known: [`Plan::files_left`] names those
//! sounds, so that a copy is kept first, and [`Plan::keeping`] makes the undo use the copies. Pads
//! that need no file copy (every type but sound, and a pad whose file already sits in its own
//! folder) are edited without entering transfer mode.
//!
//! Replacing a pad by one of the same type edits its properties in place; a different type
//! removes the node and adds a new one.

use openstentor_i18n::tr;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use openstentor_protocol::{Change, Node, Value, apply};

use super::{
    BANKS, Grid, NewPad, PadType, base_block, effects_block, effects_parameters, new_effects_properties,
    new_pad_properties, remount_pad_storage_write, set, soundpads, storage_slot_of, type_block,
};

/// Properties never copied: the index, which is the slot, and the live state.
const LIVE: [&str; 3] = ["padIdx", "padActive", "padProgress"];
/// Properties holding the path of an audio file.
pub const FILE_PROPERTIES: [&str; 2] = ["padFilePath", "padMixerCensorFilePath"];

/// Where the audio file of a pad comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileSource {
    /// A path as the console sees it (`/Application/emmc-data/pads/N/file`).
    Console(String),
    /// A file on this computer.
    Local(PathBuf),
}

/// A file to put in the folder of pad `to_pad`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileCopy {
    pub source: FileSource,
    pub to_pad: i32,
}

/// What a pad holds, apart from its slot.
#[derive(Clone, Debug, PartialEq)]
pub struct PadContent {
    /// Known `PAD` properties in the console's order, without the file paths.
    pub properties: Vec<(String, Value)>,
    /// Known `EFFECTS_PARAMETERS` properties without `effectsIdx`; only effect pads carry them.
    pub effects: Vec<(String, Value)>,
    /// File properties (`padFilePath`, `padMixerCensorFilePath`) that are not empty.
    pub files: Vec<(String, FileSource)>,
}

impl PadContent {
    /// What is written for a new pad.
    pub fn new(pad: &NewPad) -> PadContent {
        let written = type_block(&[], pad);
        let value = |property: &str| {
            written.iter().rev().find_map(|c| match c {
                Change::PropertyChanged { name, value, .. } if name == property => Some(value.clone()),
                _ => None,
            })
        };
        let copied = |name: &str| {
            !LIVE.contains(&name) && !FILE_PROPERTIES.contains(&name) && name != "padTriggerControl"
        };
        PadContent {
            properties: new_pad_properties(pad.index)
                .into_iter()
                .filter(|(name, _)| copied(name))
                .map(|(name, default)| (name.to_string(), value(name).unwrap_or(default)))
                .collect(),
            effects: Vec::new(),
            files: Vec::new(),
        }
    }

    pub fn prop(&self, name: &str) -> Option<&Value> {
        self.properties.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    pub fn kind(&self) -> PadType {
        PadType::from_raw(
            self.prop("padType").and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok()).unwrap_or(0),
        )
    }

    pub fn name(&self) -> String {
        self.prop("padName").and_then(Value::as_str).unwrap_or_default().to_string()
    }

    pub fn file(&self, property: &str) -> Option<&FileSource> {
        self.files.iter().find(|(k, _)| k == property).map(|(_, f)| f)
    }
}

/// The content of one slot after an operation; `None` is an empty slot.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub index: i32,
    pub content: Option<PadContent>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PadOperation {
    /// `to` becomes a copy of `from`, whatever it held.
    Copy {
        from: i32,
        to: i32,
    },
    /// `to` becomes a copy of `from`, which is emptied.
    Move {
        from: i32,
        to: i32,
    },
    Swap {
        a: i32,
        b: i32,
    },
    /// Removes the pad.
    Clear {
        index: i32,
    },
    /// The slot becomes this new pad, without any sound, whatever it held.
    Make(NewPad),
    /// Copies `from` into `to` (an empty slot), or into the first free slot after `from`.
    Duplicate {
        from: i32,
        to: Option<i32>,
    },
    /// Puts every placement back, each independently. The inverse of every other operation.
    Restore {
        placements: Vec<Placement>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpError {
    OutOfRange(i32),
    /// The pad to copy, move or clear does not exist.
    Empty(i32),
    SameSlot,
    Occupied(i32),
    NoFreeSlot,
    NoSoundpads,
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpError::OutOfRange(i) => f.write_str(&tr!("there is no pad {i}", i = i)),
            OpError::Empty(i) => {
                f.write_str(&tr!("pad {value} has nothing in it", value = i64::from(*i) + 1))
            }
            OpError::SameSlot => f.write_str(&tr!("the source and the destination are the same pad")),
            OpError::Occupied(i) => f.write_str(&tr!("pad {value} is not empty", value = i64::from(*i) + 1)),
            OpError::NoFreeSlot => f.write_str(&tr!("every pad is in use")),
            OpError::NoSoundpads => f.write_str(&tr!("the console state has no SOUNDPADS node")),
        }
    }
}

impl std::error::Error for OpError {}

fn pad_node(tree: &Node, index: i32) -> Option<(Vec<usize>, usize, &Node)> {
    let (list_path, list) = soundpads(tree)?;
    list.children_named("PAD")
        .find(|(_, n)| n.prop("padIdx").and_then(Value::as_i64) == Some(i64::from(index)))
        .map(|(i, n)| (list_path, i, n))
}

/// The content of pad `index`, or `None` when the slot has no `PAD` node.
pub fn capture(tree: &Node, index: i32) -> Option<PadContent> {
    let (_, _, node) = pad_node(tree, index)?;
    let custom = node.prop("padTriggerCustom").and_then(Value::as_bool).unwrap_or(false);
    let mut properties = Vec::new();
    let mut files = Vec::new();
    for (name, default) in new_pad_properties(index) {
        if LIVE.contains(&name) {
            continue;
        }
        if FILE_PROPERTIES.contains(&name) {
            if let Some(path) = node.prop(name).and_then(Value::as_str).filter(|p| !p.is_empty()) {
                files.push((name.to_string(), FileSource::Console(path.to_string())));
            }
            continue;
        }
        if name == "padTriggerControl" && !custom {
            continue;
        }
        properties.push((name.to_string(), node.prop(name).cloned().unwrap_or(default)));
    }
    let is_effect = node.prop("padType").and_then(Value::as_i64) == Some(2);
    let effects = effects_parameters(tree, index)
        .filter(|_| is_effect)
        .map(|(_, n)| {
            new_effects_properties(index)
                .into_iter()
                .filter(|(k, _)| *k != "effectsIdx")
                .map(|(k, default)| (k.to_string(), n.prop(k).cloned().unwrap_or(default)))
                .collect()
        })
        .unwrap_or_default();
    Some(PadContent { properties, effects, files })
}

/// Result of planning an operation: groups of placements applied all together or not at all, and
/// the operation that puts the slots back as they are now.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub groups: Vec<Vec<Placement>>,
    pub inverse: PadOperation,
}

/// Writes of a plan once its files are in place.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanWrites {
    pub changes: Vec<Change>,
    /// Slots written.
    pub applied: Vec<i32>,
    /// Slots of the groups left out because a file they need is missing.
    pub skipped: Vec<i32>,
}

fn restore_of(tree: &Node, indices: &[i32]) -> PadOperation {
    PadOperation::Restore {
        placements: indices.iter().map(|&index| Placement { index, content: capture(tree, index) }).collect(),
    }
}

fn check(tree: &Node, index: i32) -> Result<(), OpError> {
    Grid::of(tree).slot_of(index).map(|_| ()).ok_or(OpError::OutOfRange(index))
}

fn first_free(tree: &Node, from: i32) -> Option<i32> {
    let free = |i: i32| match capture(tree, i) {
        None => true,
        Some(c) => c.kind() == PadType::Empty && c.files.is_empty(),
    };
    let count = Grid::of(tree).count() as i32;
    (1..count).map(|step| (from + step) % count).find(|&i| free(i))
}

/// Plans `operation` on `tree`.
pub fn plan(tree: &Node, operation: &PadOperation) -> Result<Plan, OpError> {
    soundpads(tree).ok_or(OpError::NoSoundpads)?;
    let source = |index: i32| -> Result<PadContent, OpError> {
        check(tree, index)?;
        capture(tree, index).ok_or(OpError::Empty(index))
    };
    let single = |index: i32, content: Option<PadContent>| Placement { index, content };
    match operation {
        PadOperation::Copy { from, to } | PadOperation::Duplicate { from, to: Some(to) } => {
            let content = source(*from)?;
            check(tree, *to)?;
            if from == to {
                return Err(OpError::SameSlot);
            }
            if matches!(operation, PadOperation::Duplicate { .. })
                && capture(tree, *to).is_some_and(|c| c.kind() != PadType::Empty || !c.files.is_empty())
            {
                return Err(OpError::Occupied(*to));
            }
            Ok(Plan { groups: vec![vec![single(*to, Some(content))]], inverse: restore_of(tree, &[*to]) })
        }
        PadOperation::Duplicate { from, to: None } => {
            let to = first_free(tree, *from).ok_or(OpError::NoFreeSlot)?;
            plan(tree, &PadOperation::Duplicate { from: *from, to: Some(to) })
        }
        PadOperation::Move { from, to } => {
            let content = source(*from)?;
            check(tree, *to)?;
            if from == to {
                return Err(OpError::SameSlot);
            }
            Ok(Plan {
                groups: vec![vec![single(*to, Some(content)), single(*from, None)]],
                inverse: restore_of(tree, &[*from, *to]),
            })
        }
        PadOperation::Swap { a, b } => {
            check(tree, *a)?;
            check(tree, *b)?;
            if a == b {
                return Err(OpError::SameSlot);
            }
            let (ca, cb) = (capture(tree, *a), capture(tree, *b));
            if ca.is_none() && cb.is_none() {
                return Err(OpError::Empty(*a));
            }
            Ok(Plan {
                groups: vec![vec![single(*a, cb), single(*b, ca)]],
                inverse: restore_of(tree, &[*a, *b]),
            })
        }
        PadOperation::Clear { index } => {
            source(*index)?;
            Ok(Plan { groups: vec![vec![single(*index, None)]], inverse: restore_of(tree, &[*index]) })
        }
        PadOperation::Make(pad) => {
            check(tree, pad.index)?;
            Ok(Plan {
                groups: vec![vec![single(pad.index, Some(PadContent::new(pad)))]],
                inverse: restore_of(tree, &[pad.index]),
            })
        }
        PadOperation::Restore { placements } => {
            let mut seen = BTreeSet::new();
            for p in placements {
                check(tree, p.index)?;
                if !seen.insert(p.index) {
                    return Err(OpError::SameSlot);
                }
            }
            let indices: Vec<i32> = placements.iter().map(|p| p.index).collect();
            Ok(Plan {
                groups: placements.iter().cloned().map(|p| vec![p]).collect(),
                inverse: restore_of(tree, &indices),
            })
        }
    }
}

impl Plan {
    /// Files to put on the console before [`Plan::writes`]: those that are not already in the
    /// folder of the pad that needs them.
    pub fn file_copies(&self) -> Vec<FileCopy> {
        let mut out = BTreeSet::new();
        for placement in self.groups.iter().flatten() {
            let Some(content) = &placement.content else { continue };
            for (_, source) in &content.files {
                if !in_own_folder(source, placement.index) {
                    out.insert(FileCopy { source: source.clone(), to_pad: placement.index });
                }
            }
        }
        out.into_iter().collect()
    }

    /// The sounds that pads play now and will not play once the plan is carried out, as
    /// `(padIdx, path on the console)`.
    pub fn files_left(&self, tree: &Node) -> Vec<(i32, String)> {
        let mut out = Vec::new();
        for placement in self.groups.iter().flatten() {
            let Some((_, _, node)) = pad_node(tree, placement.index) else { continue };
            for property in FILE_PROPERTIES {
                let path = node.prop(property).and_then(Value::as_str).unwrap_or_default();
                let stays = placement.content.as_ref().and_then(|c| c.file(property))
                    == Some(&FileSource::Console(path.to_string()));
                if storage_slot_of(path).is_some() && !stays {
                    out.push((placement.index, path.to_string()));
                }
            }
        }
        out
    }

    /// The same plan, whose undo takes these sounds from their copy on this computer. The copy is
    /// only sent when the folder of the pad no longer holds the same file.
    pub fn keeping(mut self, kept: &BTreeMap<String, PathBuf>) -> Plan {
        if let PadOperation::Restore { placements } = &mut self.inverse {
            let files = placements.iter_mut().filter_map(|p| p.content.as_mut()).flat_map(|c| &mut c.files);
            for (_, source) in files {
                if let FileSource::Console(path) = source
                    && let Some(copy) = kept.get(path)
                {
                    *source = FileSource::Local(copy.clone());
                }
            }
        }
        self
    }

    /// Slots the plan changes.
    pub fn slots(&self) -> Vec<i32> {
        self.groups.iter().flatten().map(|p| p.index).collect()
    }

    /// The next effect pad to remove before [`Plan::writes`] is asked, with the write that does it.
    ///
    /// The console drops the effects of such a pad by itself, a moment later, and the effects of the
    /// other pads move up one place. When the plan writes effects after that, their place is only
    /// known once the console has done it: send this write, wait until
    /// [`effects_parameters`] finds nothing for the pad, ask again, and then ask for the writes on
    /// the state that is there.
    pub fn effect_giving_way(
        &self,
        tree: &Node,
        placed: &BTreeMap<FileCopy, String>,
    ) -> Option<(i32, Change)> {
        let ready = |group: &&Vec<Placement>| group.iter().all(|p| resolve_files(p, placed).is_some());
        let order: Vec<&Placement> = self.groups.iter().filter(ready).flatten().collect();
        let makes_effects = |p: &&Placement| p.content.as_ref().is_some_and(|c| c.kind() == PadType::Effect);
        order.iter().enumerate().find_map(|(n, placement)| {
            let (path, index, node) = pad_node(tree, placement.index)?;
            let gives_way = PadType::from_raw(super::int(node, "padType", 0)) == PadType::Effect
                && !makes_effects(placement)
                && order[n + 1..].iter().any(makes_effects);
            gives_way.then_some((placement.index, Change::ChildRemoved { path, index }))
        })
    }

    /// The writes that carry the plan out. `placed` maps each of [`Plan::file_copies`] to the
    /// `padFilePath` of the file once on the console; a group whose file is missing is skipped.
    pub fn writes(&self, tree: &Node, placed: &BTreeMap<FileCopy, String>) -> Result<PlanWrites, OpError> {
        let mut working = Some(tree.clone());
        let mut out = PlanWrites { changes: Vec::new(), applied: Vec::new(), skipped: Vec::new() };
        let mut remount = false;
        for group in &self.groups {
            let resolved: Option<Vec<BTreeMap<String, String>>> =
                group.iter().map(|p| resolve_files(p, placed)).collect();
            let Some(resolved) = resolved else {
                out.skipped.extend(group.iter().map(|p| p.index));
                continue;
            };
            for (placement, files) in group.iter().zip(&resolved) {
                remount |= place(
                    &mut working,
                    placement.index,
                    placement.content.as_ref(),
                    files,
                    &mut out.changes,
                )?;
                out.applied.push(placement.index);
            }
        }
        if remount && let Some(change) = remount_pad_storage_write(tree) {
            out.changes.push(change);
        }
        Ok(out)
    }
}

fn in_own_folder(source: &FileSource, index: i32) -> bool {
    match source {
        FileSource::Console(path) => {
            storage_slot_of(path).is_some_and(|n| i64::from(n) == i64::from(index) + 1)
        }
        FileSource::Local(_) => false,
    }
}

fn resolve_files(
    placement: &Placement,
    placed: &BTreeMap<FileCopy, String>,
) -> Option<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    let Some(content) = &placement.content else { return Some(out) };
    for (property, source) in &content.files {
        let path = match source {
            FileSource::Console(path) if in_own_folder(source, placement.index) => path.clone(),
            _ => placed.get(&FileCopy { source: source.clone(), to_pad: placement.index })?.clone(),
        };
        out.insert(property.clone(), path);
    }
    Some(out)
}

fn emit(working: &mut Option<Node>, out: &mut Vec<Change>, change: Change) {
    apply(working, &change);
    out.push(change);
}

/// Writes that bring slot `index` to `content`. Returns true when the console has to remount its
/// storage afterwards.
fn place(
    working: &mut Option<Node>,
    index: i32,
    content: Option<&PadContent>,
    files: &BTreeMap<String, String>,
    out: &mut Vec<Change>,
) -> Result<bool, OpError> {
    let tree = working.as_ref().ok_or(OpError::NoSoundpads)?;
    let (list_path, _) = soundpads(tree).ok_or(OpError::NoSoundpads)?;
    let existing = pad_node(tree, index).map(|(path, at, node)| (path, at, node.clone()));
    let old_kind = existing.as_ref().map(|(_, _, n)| PadType::from_raw(super::int(n, "padType", 0)));
    let mut remount = old_kind == Some(PadType::Sound);
    let Some(content) = content else {
        if let Some((path, at, _)) = existing {
            emit(working, out, Change::ChildRemoved { path, index: at });
        }
        return Ok(remount);
    };

    let mut wanted: Vec<(String, Value)> = content.properties.clone();
    for property in FILE_PROPERTIES {
        let path = files.get(property).cloned().unwrap_or_default();
        wanted.push((property.to_string(), Value::String(path)));
    }
    if !wanted.iter().any(|(k, _)| k == "padTriggerControl") {
        wanted.push(("padTriggerControl".into(), Value::Int(index)));
    }
    let kind = content.kind();
    let wanted_files_changed = |node: Option<&Node>| {
        FILE_PROPERTIES.iter().any(|p| {
            let new = files.get(*p).map(String::as_str).unwrap_or_default();
            node.and_then(|n| n.prop(p)).and_then(Value::as_str).unwrap_or_default() != new
        })
    };

    let in_place = old_kind == Some(kind);
    if in_place {
        let (_, at, node) = existing.ok_or(OpError::NoSoundpads)?;
        let mut node_path = list_path.clone();
        node_path.push(at);
        remount =
            wanted_files_changed(Some(&node)) && (kind == PadType::Sound || old_kind == Some(PadType::Sound));
        for (name, value) in &wanted {
            if node.prop(name) != Some(value) {
                emit(working, out, set(&node_path, name, value.clone()));
            }
        }
    } else {
        if let Some((path, at, _)) = existing {
            emit(working, out, Change::ChildRemoved { path, index: at });
        }
        let after = working.as_ref().ok_or(OpError::NoSoundpads)?;
        let (_, list) = soundpads(after).ok_or(OpError::NoSoundpads)?;
        let child = list.children.len();
        let mut node_path = list_path.clone();
        node_path.push(child);
        for change in base_block(&list_path, child, index) {
            emit(working, out, change);
        }
        let defaults: BTreeMap<String, Value> =
            new_pad_properties(index).into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let mut order: Vec<&(String, Value)> = wanted.iter().collect();
        order.sort_by_key(|(k, _)| k != "padType");
        for (name, value) in order {
            if defaults.get(name) != Some(value) {
                emit(working, out, set(&node_path, name, value.clone()));
            }
        }
        remount |= kind == PadType::Sound || wanted_files_changed(None);
    }

    if kind == PadType::Effect {
        let current = working.as_ref().ok_or(OpError::NoSoundpads)?;
        for change in effects_block(current, index) {
            emit(working, out, change);
        }
        let current = working.as_ref().ok_or(OpError::NoSoundpads)?;
        if let Some((effects_path, node)) = effects_parameters(current, index) {
            let node = node.clone();
            for (name, value) in &content.effects {
                if node.prop(name) != Some(value) {
                    emit(working, out, set(&effects_path, name, value.clone()));
                }
            }
        }
    }
    Ok(remount)
}

/// First slot of bank `bank` that holds no pad.
pub fn first_free_in_bank(tree: &Node, bank: usize) -> Option<i32> {
    if bank >= BANKS {
        return None;
    }
    Grid::of(tree)
        .bank_indices(bank)
        .into_iter()
        .find(|&i| capture(tree, i).is_none_or(|c| c.kind() == PadType::Empty && c.files.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn applied(tree: &Node, changes: &[Change]) -> Node {
        let mut root = Some(tree.clone());
        for c in changes {
            assert!(apply(&mut root, c), "{c:?}");
        }
        root.expect("tree")
    }

    #[test]
    fn capture_skips_live_state_and_file_properties() {
        let tree = tree();
        let c = capture(&tree, 0).expect("pad 1");
        assert!(
            c.prop("padIdx").is_none() && c.prop("padActive").is_none() && c.prop("padFilePath").is_none()
        );
        assert!(c.file("padFilePath").is_some());
        assert_eq!(c.kind(), PadType::Sound);
    }

    #[test]
    fn a_trigger_control_follows_the_slot_unless_custom() {
        let tree = tree();
        let c = capture(&tree, 3).expect("pad");
        assert!(c.prop("padTriggerControl").is_none());
        let plan = plan(&tree, &PadOperation::Copy { from: 8, to: 40 }).expect("plan");
        let writes = plan.writes(&tree, &BTreeMap::new()).expect("writes");
        let after = applied(&tree, &writes.changes);
        let copy = super::super::find_pad(&after, 40).expect("copy");
        assert_eq!(copy.trigger.control, 40);
    }

    #[test]
    fn errors_are_typed() {
        let tree = tree();
        assert_eq!(plan(&tree, &PadOperation::Copy { from: 0, to: 0 }).err(), Some(OpError::SameSlot));
        assert_eq!(plan(&tree, &PadOperation::Copy { from: 64, to: 0 }).err(), Some(OpError::OutOfRange(64)));
        assert_eq!(plan(&tree, &PadOperation::Clear { index: 30 }).err(), Some(OpError::Empty(30)));
    }
}
