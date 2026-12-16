//! What a restore writes to.
//!
//! A path in the console tree is only valid for an instant: a pad removed on the console shifts
//! the ones after it. A planned write therefore never holds a path. It holds a [`Target`], the
//! identity of the node, and [`Write::compile`] is the only way to turn it into a message: it
//! looks the node up in the tree as it is at that moment and fails when it is not there.

use openstentor_protocol::{Change, Node, Value};

use super::classify::{self, Verdict};
use super::ranges;
use crate::controls::{self, parse_mix};
use crate::pads::{self, NewPad, PadType};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum By {
    /// The value of the property that identifies this kind of node.
    Key(&'static str, i64),
    /// Nodes without identity: the position among the nodes of this kind, as long as there are
    /// as many of them as when the write was planned.
    Nth { nth: usize, of: usize },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Locator {
    node: String,
    by: By,
    /// `padType` of a pad: another pad in the same slot is not the same target.
    kind: Option<i64>,
}

/// The identity of a node of the console tree.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Target(Vec<Locator>);

/// The property that identifies nodes of this kind among their siblings.
pub(super) fn key_property(node: &str) -> Option<&'static str> {
    match node {
        "PAD" => Some("padIdx"),
        "EFFECTS_PARAMETERS" => Some("effectsIdx"),
        "INPUTSOURCE" => Some("inputId"),
        "FXPRESET" => Some("fxPresetIdx"),
        _ => None,
    }
}

pub(super) fn key_of(node: &Node) -> Option<i64> {
    node.prop(key_property(&node.name)?).and_then(Value::as_i64)
}

fn kind_of(node: &Node) -> Option<i64> {
    if node.name == "PAD" { node.prop("padType").and_then(Value::as_i64) } else { None }
}

impl Locator {
    fn of(parent: &Node, index: usize) -> Option<Locator> {
        let node = parent.children.get(index)?;
        let by = match key_property(&node.name) {
            Some(property) => By::Key(property, key_of(node)?),
            None => {
                let mut same = parent.children_named(&node.name);
                By::Nth {
                    nth: same.position(|(i, _)| i == index)?,
                    of: parent.children_named(&node.name).count(),
                }
            }
        };
        let locator = Locator { node: node.name.clone(), by, kind: kind_of(node) };
        (locator.find(parent) == Some(index)).then_some(locator)
    }

    fn find(&self, parent: &Node) -> Option<usize> {
        match self.by {
            By::Key(_, key) => {
                let mut found = parent.children_named(&self.node).filter(|(_, n)| key_of(n) == Some(key));
                let (index, node) = found.next()?;
                (found.next().is_none() && (self.kind.is_none() || kind_of(node) == self.kind))
                    .then_some(index)
            }
            By::Nth { nth, of } => {
                if parent.children_named(&self.node).count() != of {
                    return None;
                }
                parent.children_named(&self.node).nth(nth).map(|(i, _)| i)
            }
        }
    }
}

impl Target {
    /// The identity of the node at `path`; `None` when it cannot be told from its siblings.
    pub(super) fn of(tree: &Node, path: &[usize]) -> Option<Target> {
        let mut node = tree;
        let mut out = Vec::with_capacity(path.len());
        for index in path {
            out.push(Locator::of(node, *index)?);
            node = node.children.get(*index)?;
        }
        Some(Target(out))
    }

    /// Where the node is now.
    pub fn resolve(&self, tree: &Node) -> Option<Vec<usize>> {
        let mut node = tree;
        let mut path = Vec::with_capacity(self.0.len());
        for locator in &self.0 {
            let index = locator.find(node)?;
            path.push(index);
            node = node.children.get(index)?;
        }
        Some(path)
    }

    pub fn node<'n>(&self, tree: &'n Node) -> Option<&'n Node> {
        tree.at(&self.resolve(tree)?)
    }
}

/// One thing a restore does to the console.
#[derive(Clone, Debug, PartialEq)]
pub enum Write {
    Set {
        target: Target,
        property: String,
        value: Value,
    },
    /// Removes a pad of that type that owns no file.
    RemovePad {
        index: i32,
        kind: PadType,
    },
    /// Creates a pad in an empty slot.
    AddPad(NewPad),
    /// Asks the console to free a cell of the mix matrix from its fader.
    Unlink(Target),
    /// Asks the console to make a cell follow its fader again.
    Relink(Target),
    /// Level of a cell that does not follow its fader.
    CellLevel {
        cell: Target,
        level: f32,
    },
}

/// Why a write cannot be sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// The console no longer has what the write was planned for.
    Gone,
    /// The write is on no list; it should never have been planned.
    Forbidden(String),
}

/// True when removing the pad would lose a file that a show does not hold.
pub(super) fn owns_file(tree: &Node, pad: &pads::Pad) -> bool {
    tree.at(&pad.path).is_none_or(|n| {
        pads::ops::FILE_PROPERTIES
            .iter()
            .any(|k| n.prop(k).and_then(Value::as_str).is_some_and(|path| !path.is_empty()))
    })
}

pub(super) fn is_linked(cell: &Node) -> bool {
    cell.prop("mixLink").and_then(Value::as_bool).unwrap_or(true)
}

fn decimal(v: f32) -> String {
    let text = format!("{v:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-" || text == "-0" { "0".into() } else { text.into() }
}

/// A request of the mix matrix: two booleans, the second one different from the last time so that
/// two requests in a row are two changes.
fn trigger(cell: &Node, property: &str) -> Value {
    let request = |flag: u8| Value::Binary(vec![1, 1, 2, 1, 1, flag]);
    if cell.prop(property) == Some(&request(2)) { request(3) } else { request(2) }
}

impl Write {
    /// Roughly how many messages the write takes, for the progress.
    pub fn messages(&self) -> usize {
        match self {
            Write::AddPad(pad) => {
                pads::new_pad_properties(pad.index).len() + pads::new_effects_properties(pad.index).len() + 5
            }
            _ => 1,
        }
    }

    pub(super) fn target(&self) -> Option<&Target> {
        match self {
            Write::Set { target, .. } | Write::Unlink(target) | Write::Relink(target) => Some(target),
            Write::CellLevel { cell, .. } => Some(cell),
            Write::RemovePad { .. } | Write::AddPad(_) => None,
        }
    }

    /// The messages that do it on `tree`, the console as it is now. Those of [`Write::AddPad`]
    /// follow each other: each one has to be placed again with [`place`] before it is sent.
    pub fn compile(&self, tree: &Node) -> Result<Vec<Change>, Blocked> {
        let set = |path: Vec<usize>, name: &str, value: Value| {
            vec![Change::PropertyChanged { path, name: name.to_string(), value }]
        };
        let cell = |target: &Target, linked: bool| {
            let path = target.resolve(tree).ok_or(Blocked::Gone)?;
            let node = tree.at(&path).ok_or(Blocked::Gone)?;
            if node.name != "MIX" {
                return Err(Blocked::Forbidden(format!("a mix level of {}", node.name)));
            }
            if is_linked(node) != linked {
                return Err(Blocked::Gone);
            }
            Ok((path, node))
        };
        match self {
            Write::Set { target, property, value } => {
                let path = target.resolve(tree).ok_or(Blocked::Gone)?;
                let node = tree.at(&path).ok_or(Blocked::Gone)?;
                let allowed = match node.name.as_str() {
                    "FADER" => {
                        property == "faderLevel"
                            && controls::strips(tree).iter().any(|s| s.is_virtual && s.fader == path)
                    }
                    name => classify::classify(name, property) == Verdict::Write,
                };
                if !allowed
                    || classify::is_forbidden(property)
                    || ranges::check(&node.name, property, value).is_err()
                {
                    return Err(Blocked::Forbidden(format!("{}.{property}", node.name)));
                }
                Ok(set(path, property, value.clone()))
            }
            Write::RemovePad { index, kind } => {
                let pad = pads::find_pad(tree, *index).filter(|p| p.kind == *kind).ok_or(Blocked::Gone)?;
                if *kind == PadType::Sound || owns_file(tree, &pad) {
                    return Err(Blocked::Forbidden("a pad that owns a sound file".into()));
                }
                pads::clear_pad_writes(tree, &pad).ok_or(Blocked::Gone)
            }
            Write::AddPad(pad) if pad.kind == PadType::Sound => {
                Err(Blocked::Forbidden("a sound pad without its file".into()))
            }
            Write::AddPad(pad) => pads::create_pad_writes(tree, pad).ok_or(Blocked::Gone),
            Write::Unlink(target) => {
                let (path, node) = cell(target, true)?;
                Ok(set(path, "mixUnlinkRequest", trigger(node, "mixUnlinkRequest")))
            }
            Write::Relink(target) => {
                let (path, node) = cell(target, false)?;
                Ok(set(path, "mixLinkRequest", trigger(node, "mixLinkRequest")))
            }
            Write::CellLevel { cell: target, level } => {
                let (path, node) = cell(target, false)?;
                let anchor = node
                    .prop("mixLevelWithAnchor")
                    .and_then(Value::as_str)
                    .and_then(parse_mix)
                    .map(|(_, anchor)| anchor)
                    .filter(|a| a.is_finite())
                    .ok_or(Blocked::Gone)?;
                if !level.is_finite() {
                    return Err(Blocked::Forbidden("a mix level that is not a number".into()));
                }
                let text = format!("{}|{}", decimal(level.clamp(-1.0, 1.0)), decimal(anchor));
                Ok(set(path, "mixLevelWithAnchor", Value::String(text)))
            }
        }
    }
}

/// Places one message of a pad being created on `tree`, the console as it is now: a node is
/// appended where its list ends, and a property goes to the node of this pad, which has no
/// identity until `padIdx` or `effectsIdx` is written. `None` when the node is gone.
pub(super) fn place(tree: &Node, pad_index: i32, change: Change) -> Option<Change> {
    let append = |list: &str, node: Node| {
        let (path, parent) = tree.find(list)?;
        Some(Change::ChildAdded { path, index: parent.children.len(), node })
    };
    let own = |list: &str, node: &str| {
        let (mut path, parent) = tree.find(list)?;
        let key = i64::from(pad_index);
        let only = |wanted: Option<i64>| {
            let mut found = parent.children_named(node).filter(|(_, n)| key_of(n) == wanted);
            found.next().filter(|_| found.next().is_none()).map(|(i, _)| i)
        };
        path.push(only(Some(key)).or_else(|| only(None))?);
        Some(path)
    };
    match change {
        Change::ChildAdded { node, .. } if node.name == "PAD" => append("SOUNDPADS", node),
        Change::ChildAdded { node, .. } => append("PADEFFECTS", node),
        Change::PropertyChanged { name, value, .. } => {
            let path = if name.starts_with("pad") {
                own("SOUNDPADS", "PAD")?
            } else {
                own("PADEFFECTS", "EFFECTS_PARAMETERS")?
            };
            Some(Change::PropertyChanged { path, name, value })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn pad_path(tree: &Node, index: i32) -> Vec<usize> {
        pads::find_pad(tree, index).expect("pad").path
    }

    #[test]
    fn b4_a_target_follows_its_node_when_the_ones_before_it_go_away() {
        let mut tree = tree();
        let path = pad_path(&tree, 9);
        let target = Target::of(&tree, &path).expect("target");
        assert_eq!(target.resolve(&tree), Some(path.clone()));
        let (list, _) = tree.find("SOUNDPADS").expect("pads");
        tree.at_mut(&list).expect("pads").children.remove(0);
        let moved = target.resolve(&tree).expect("still there");
        assert_eq!(moved, pad_path(&tree, 9));
        assert_ne!(moved, path);
    }

    #[test]
    fn b4_a_target_that_is_gone_or_became_something_else_is_not_found() {
        let mut tree = tree();
        let path = pad_path(&tree, 9);
        let target = Target::of(&tree, &path).expect("target");
        tree.at_mut(&path).expect("pad").set("padType", Value::Int(4));
        assert_eq!(target.resolve(&tree), None, "another type of pad");
        let (index, list) = path.split_last().expect("path");
        tree.at_mut(list).expect("pads").children.remove(*index);
        assert_eq!(target.resolve(&tree), None, "no pad");

        let channel = tree.children_named("CHANNEL").nth(2).map(|(i, _)| i).expect("channel");
        let target = Target::of(&tree, &[channel]).expect("target");
        tree.children.remove(channel);
        assert_eq!(target.resolve(&tree), None, "another number of channels");
    }

    #[test]
    fn nothing_outside_the_table_can_be_compiled() {
        let tree = tree();
        let at = |name: &str, nth: usize| {
            let index = tree.children_named(name).nth(nth).map(|(i, _)| i).expect("node");
            Target::of(&tree, &[index]).expect("target")
        };
        let write = |target: Target, property: &str, value: Value| {
            Write::Set { target, property: property.into(), value }.compile(&tree)
        };
        assert!(write(at("GUI", 0), "screenBrightness", Value::Int(100)).is_ok());
        for blocked in [
            write(at("GUI", 0), "screenBrightness", Value::Int(0)),
            write(at("OUTPUT", 0), "outputMultiMode", Value::Int(0)),
            write(at("MIX", 0), "mixLevelWithAnchor", Value::String("1|1".into())),
            write(at("SYSTEM", 0), "transferModeType", Value::Int(2)),
            Write::RemovePad { index: 0, kind: PadType::Sound }.compile(&tree),
        ] {
            assert!(matches!(blocked, Err(Blocked::Forbidden(_))), "{blocked:?}");
        }
        let faders = controls::strips(&tree);
        let level = |strip: usize| {
            let target = Target::of(&tree, &faders[strip].fader).expect("target");
            write(target, "faderLevel", Value::Int(10))
        };
        assert!(matches!(level(0), Err(Blocked::Forbidden(_))), "a physical fader");
        assert!(level(7).is_ok());
    }

    #[test]
    fn i1_the_level_of_a_linked_cell_is_never_written() {
        let mut tree = tree();
        let index = tree.children_named("MIX").nth(1).map(|(i, _)| i).expect("cell");
        let cell = Target::of(&tree, &[index]).expect("target");
        let level = Write::CellLevel { cell: cell.clone(), level: 0.5 };
        assert_eq!(level.compile(&tree), Err(Blocked::Gone));
        assert!(Write::Unlink(cell.clone()).compile(&tree).is_ok());
        tree.children[index].set("mixLink", Value::Bool(false));
        tree.children[index].set("mixLevelWithAnchor", Value::String("0.2|0.75".into()));
        let Ok(writes) = level.compile(&tree) else { panic!("the cell is free") };
        assert_eq!(
            writes,
            vec![Change::PropertyChanged {
                path: vec![index],
                name: "mixLevelWithAnchor".into(),
                value: Value::String("0.5|0.75".into())
            }],
            "the anchor is the current one"
        );
        assert_eq!(crate::guard::check(Some(&tree), &writes[0]), Ok(()), "the guard agrees");
        assert_eq!(Write::Unlink(cell).compile(&tree), Err(Blocked::Gone));
    }
}
