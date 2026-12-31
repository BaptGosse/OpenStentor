//! Where each fader strip lives in the state tree, and the writes that change it.
//!
//! A strip is a fader (`PHYSICALINTERFACE/FADER`), the channel at the same position (`CHANNEL`)
//! and the block of `MIX` nodes of the channel's source: one per output, each holding
//! `"level|anchor"` (see [`crate::level`]). The anchor follows the hardware fader; the level is
//! what is heard.
//!
//! Virtual faders are moved by writing `faderLevel`; the console then updates the block.
//! Physical faders cannot be moved. Their level can be set from the software only through
//! [`Detach`], behind [`Capability::PhysicalLevel`], which is off until it has been checked on a
//! console: writing `mixLevelWithAnchor` on a linked cell cut the sound.

use std::collections::BTreeMap;

use openstentor_protocol::value::Reader;
use openstentor_protocol::{Change, Node, Value};

use crate::guard::{Capabilities, Capability, Danger, Permit, Refusal};
use crate::layout::Layout;
use crate::level::{self, Anchored};
use crate::mixes::{self, CellState};

pub use crate::level::parse_mix;

/// Faders with a physical slider on a Pro II; the following ones are virtual. A Duo has four:
/// use [`Layout::physical_faders`] to know.
pub const PHYSICAL_FADERS: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub index: usize,
    pub is_virtual: bool,
    pub fader: Vec<usize>,
    pub channel: Option<Vec<usize>>,
    pub source: Option<i64>,
    pub mixes: Vec<Vec<usize>>,
}

pub fn strips(tree: &Node) -> Vec<Strip> {
    let Some((panel_path, panel)) = tree.find("PHYSICALINTERFACE") else { return Vec::new() };
    let layout = Layout::of(tree);
    let channels: Vec<usize> = tree.children_named("CHANNEL").map(|(i, _)| i).collect();
    let mixes: Vec<usize> = tree.children_named("MIX").map(|(i, _)| i).collect();
    let outputs = layout.outputs;

    panel
        .children_named("FADER")
        .enumerate()
        .map(|(index, (fader_index, _))| {
            let channel = channels.get(index).copied();
            let source = channel
                .and_then(|c| tree.children.get(c))
                .and_then(|c| c.prop("channelInputSource"))
                .and_then(Value::as_i64);
            let block = source.and_then(|s| usize::try_from(s).ok()).map(|s| s * outputs);
            let strip_mixes = block
                .filter(|_| outputs > 0)
                .and_then(|b| mixes.get(b..b + outputs))
                .map(|m| m.iter().map(|i| vec![*i]).collect())
                .unwrap_or_default();
            let mut fader = panel_path.clone();
            fader.push(fader_index);
            Strip {
                index,
                is_virtual: layout.is_virtual(index),
                fader,
                channel: channel.map(|c| vec![c]),
                source,
                mixes: strip_mixes,
            }
        })
        .collect()
}

impl Strip {
    /// Whether the interface may offer to move this strip: always for a virtual fader, only with
    /// [`Capability::PhysicalLevel`] for a physical one.
    pub fn can_set_level(&self, capabilities: &Capabilities) -> bool {
        self.is_virtual || (!self.mixes.is_empty() && capabilities.has(Capability::PhysicalLevel))
    }
}

/// `(level, anchor)` of the strip's main output, if the console has a mix block for it.
pub fn mix_level(tree: &Node, strip: &Strip) -> Option<(f32, f32)> {
    let cell = Anchored::from_node(tree.at(strip.mixes.first()?)?)?;
    Some((cell.level, cell.anchor))
}

/// Writes that set a virtual strip to `position` (0 to 1) by moving its fader. A physical strip
/// gets no write here: see [`Detach`].
pub fn level_writes(tree: &Node, strip: &Strip, position: f32) -> Vec<Change> {
    if !strip.is_virtual {
        return Vec::new();
    }
    let max = tree
        .at(&strip.fader)
        .and_then(|f| f.prop("faderMax"))
        .and_then(Value::as_i64)
        .filter(|m| *m > 0)
        .unwrap_or(level::FADER_STEPS);
    vec![Change::PropertyChanged {
        path: strip.fader.clone(),
        name: "faderLevel".into(),
        value: Value::Int(level::fader_value(f64::from(position), max)),
    }]
}

/// The cells that [`Detach`] unlinked, kept by whoever sent its writes. Nothing in the state of the
/// console tells them from the own levels of a custom mix, which stay in their cells, unheard, when
/// the output plays the main mix. So only what is remembered here is ever given back to a fader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detached(BTreeMap<usize, Vec<Vec<usize>>>);

impl Detached {
    pub fn remember(&mut self, strip: &Strip, cells: &[Vec<usize>]) {
        let known = self.0.entry(strip.index).or_default();
        for cell in cells {
            if !known.contains(cell) {
                known.push(cell.clone());
            }
        }
    }

    fn cells<'a>(&'a self, tree: &'a Node, strip: usize) -> impl Iterator<Item = &'a Vec<usize>> {
        let unlinked = |path: &&Vec<usize>| {
            tree.at(path).is_some_and(|cell| mixes::cell_state(cell) == CellState::Unlinked)
        };
        self.0.get(&strip).into_iter().flatten().filter(unlinked)
    }

    /// Whether the strip can be given back to its fader.
    pub fn holds(&self, tree: &Node, strip: usize) -> bool {
        self.cells(tree, strip).next().is_some()
    }

    /// Writes that put every cell of the strip that is still detached at `position` (0 to 1),
    /// keeping its anchor. They need no permit: a cell that is not linked takes a level freely.
    /// Used while a drag goes on after the first move unlinked the cells.
    pub fn level_writes(&self, tree: &Node, strip: usize, position: f32) -> Vec<Change> {
        let position = position.clamp(0.0, 1.0);
        self.cells(tree, strip)
            .filter_map(|path| {
                let at = Anchored::from_node(tree.at(path)?)?;
                Some(Change::PropertyChanged {
                    path: path.clone(),
                    name: "mixLevelWithAnchor".into(),
                    value: at.with_level(position).value(),
                })
            })
            .collect()
    }

    /// Gives the strip back to its fader: `mixLinkRequest` on the cells that are still detached, and
    /// nothing else. No level is ever written to a cell that follows its fader: that write cut the
    /// sound of a real console.
    pub fn hand_back(&mut self, tree: &Node, strip: usize) -> Vec<Change> {
        let writes = self
            .cells(tree, strip)
            .map(|path| trigger_change(tree, path, "mixLinkRequest", Value::Bool(true)))
            .collect();
        self.0.remove(&strip);
        writes
    }
}

/// The outputs of a physical strip whose stored level is not the one of its fader, with that
/// level: own levels of custom mixes, heard or not, and offsets. To be read, never to be undone
/// without asking.
pub fn cells_apart(tree: &Node, strip: &Strip) -> Vec<(usize, CellState, f32)> {
    if strip.is_virtual {
        return Vec::new();
    }
    let apart = |(output, path): (usize, &Vec<usize>)| {
        let cell = tree.at(path)?;
        let (state, at) = (mixes::cell_state(cell), Anchored::from_node(cell)?);
        let differs = state == CellState::Unlinked || (state == CellState::Linked && !at.follows_fader());
        differs.then_some((output, state, at.level))
    };
    strip.mixes.iter().enumerate().filter_map(apart).collect()
}

/// A physical strip whose cells were unlinked from software, to set their level. Hold it for the
/// whole gesture: it holds the consent of the guard, and [`Detach::finish`] must be sent at the
/// end to give the strip back to its fader.
#[must_use = "send `finish()` to hand the strip back to its fader"]
#[derive(Debug)]
pub struct Detach {
    cells: Vec<Vec<usize>>,
    _permit: Permit,
}

impl Detach {
    /// Unlinks every linked, enabled cell of `strip`. Fails unless [`Capability::PhysicalLevel`]
    /// is on and the strip is physical. Returns the writes to send.
    pub fn begin(
        tree: &Node,
        strip: &Strip,
        capabilities: &Capabilities,
    ) -> Result<(Detach, Vec<Change>), Refusal> {
        capabilities.require(Capability::PhysicalLevel)?;
        if strip.is_virtual {
            return Err(Refusal::NotPhysical);
        }
        let cells: Vec<Vec<usize>> = strip
            .mixes
            .iter()
            .filter(|path| tree.at(path).is_some_and(|cell| mixes::cell_state(cell) == CellState::Linked))
            .cloned()
            .collect();
        let unlink = cells
            .iter()
            .map(|path| trigger_change(tree, path, "mixUnlinkRequest", Value::Bool(true)))
            .collect();
        Ok((Detach { cells, _permit: Permit::grant(Danger::CellLevel) }, unlink))
    }

    /// The cells this gesture unlinked.
    pub fn cells(&self) -> &[Vec<usize>] {
        &self.cells
    }

    /// Writes that put the output of every unlinked cell at `position` (0 to 1), each with the
    /// anchor last received for it.
    pub fn write(&self, tree: &Node, position: f32) -> Vec<Change> {
        let position = position.clamp(0.0, 1.0);
        self.cells
            .iter()
            .filter_map(|path| {
                let at = Anchored::from_node(tree.at(path)?)?;
                Some(Change::PropertyChanged {
                    path: path.clone(),
                    name: "mixLevelWithAnchor".into(),
                    value: at.with_level(position).value(),
                })
            })
            .collect()
    }

    /// `mixLinkRequest` on the same cells: the level returns to the fader.
    pub fn finish(self, tree: &Node) -> Vec<Change> {
        self.cells
            .iter()
            .map(|path| trigger_change(tree, path, "mixLinkRequest", Value::Bool(true)))
            .collect()
    }
}

/// The whole sequence for one level: unlink, write, relink. The permit must be kept until the
/// writes were sent.
#[derive(Debug)]
#[must_use = "send the changes, then drop the permit"]
pub struct LevelSequence {
    pub changes: Vec<Change>,
    pub permit: Permit,
}

/// Unlink, `level|anchor`, link, as one list of writes.
pub fn physical_level_sequence(
    tree: &Node,
    strip: &Strip,
    position: f32,
    capabilities: &Capabilities,
) -> Result<LevelSequence, Refusal> {
    let (detach, mut changes) = Detach::begin(tree, strip, capabilities)?;
    changes.extend(detach.write(tree, position));
    changes.extend(
        detach.cells.iter().map(|path| trigger_change(tree, path, "mixLinkRequest", Value::Bool(true))),
    );
    Ok(LevelSequence { changes, permit: Permit::grant(Danger::CellLevel) })
}

fn encoded(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    value.write(&mut out);
    out
}

/// The flag of a trigger value, if it holds one.
pub fn trigger_flag(value: &Value) -> Option<bool> {
    let Value::Binary(bytes) = value else { return None };
    let mut reader = Reader::new(bytes);
    reader.value().ok()?;
    reader.value().ok()?.as_bool()
}

/// The request held by a trigger value.
pub fn trigger_request(value: &Value) -> Option<Value> {
    let Value::Binary(bytes) = value else { return None };
    Reader::new(bytes).value().ok()
}

/// A trigger: the request, then a boolean that flips at every message, so that two equal
/// requests differ. `previous` is the value currently stored; with none, the flag is true.
pub fn trigger_value(request: &Value, previous: Option<&Value>) -> Value {
    let flag = previous.and_then(trigger_flag).is_none_or(|f| !f);
    let mut bytes = encoded(request);
    bytes.extend(encoded(&Value::Bool(flag)));
    Value::Binary(bytes)
}

/// The write of a trigger property of the node at `path`, flipping the flag stored in `tree`.
pub fn trigger_change(tree: &Node, path: &[usize], name: &str, request: Value) -> Change {
    let previous = tree.at(path).and_then(|n| n.prop(name));
    Change::PropertyChanged {
        path: path.to_vec(),
        name: name.into(),
        value: trigger_value(&request, previous),
    }
}

/// A momentary button on the front panel, pressed then released.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Smart pad, by global index (bank × pads per bank + slot: 8 on a Pro II, 6 on a Duo).
    Pad(usize),
    /// Listen button of a physical strip.
    Listen(usize),
}

/// Writes that press and release `button`, as if pushed on the console.
///
/// The pad buttons are the pads of the bank shown on the console, so pressing a pad of
/// another bank first selects that bank.
pub fn press_writes(tree: &Node, button: Button) -> Vec<Change> {
    edge_writes(tree, button, &[true, false])
}

/// The write for one edge of `button`: its press when `down`, its release otherwise. A hold pad
/// plays between the two, so the interface sends them as the mouse button goes down and up.
pub fn hold_writes(tree: &Node, button: Button, down: bool) -> Vec<Change> {
    edge_writes(tree, button, &[down])
}

fn edge_writes(tree: &Node, button: Button, edges: &[bool]) -> Vec<Change> {
    let Some((panel_path, panel)) = tree.find("PHYSICALINTERFACE") else { return Vec::new() };
    let mut writes = Vec::new();
    let (node, index, property) = match button {
        Button::Pad(i) => {
            let Some((bank, slot)) =
                i32::try_from(i).ok().and_then(|i| crate::pads::Grid::of(tree).slot_of(i))
            else {
                return Vec::new();
            };
            if edges.contains(&true)
                && crate::pads::selected_bank(tree) != Some(bank)
                && let Some(change) = crate::pads::selected_bank_write(tree, bank)
            {
                writes.push(change);
            }
            ("PADBUTTON", slot, "padButtonPressed")
        }
        Button::Listen(i) => ("SOLOMUTEBUTTON", i, "soloPressed"),
    };
    let Some((child, _)) = panel.children_named(node).nth(index) else { return Vec::new() };
    let mut path = panel_path;
    path.push(child);
    writes.extend(edges.iter().map(|pressed| Change::PropertyChanged {
        path: path.clone(),
        name: property.into(),
        value: Value::Bool(*pressed),
    }));
    writes
}

fn is_listening(tree: &Node, strip: &Strip) -> bool {
    strip
        .channel
        .as_ref()
        .and_then(|c| tree.at(c))
        .and_then(|c| c.prop("channelCueEnable"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// The physical strips in listen mode (`channelCueEnable`): the headphones and the speakers play
/// these channels instead of their mix. Likely, not yet confirmed on every output: see
/// `docs/protocol/values.md`.
pub fn listened(tree: &Node) -> Vec<usize> {
    strips(tree).iter().filter(|s| !s.is_virtual && is_listening(tree, s)).map(|s| s.index).collect()
}

/// The presses of the listen buttons that bring each of `wanted` to `on`. A strip that is already
/// there, a virtual one and any strip not listed are left alone.
pub fn listen_writes(tree: &Node, wanted: &[usize], on: bool) -> Vec<Change> {
    let all = strips(tree);
    wanted
        .iter()
        .filter_map(|i| all.get(*i))
        .filter(|s| !s.is_virtual && is_listening(tree, s) != on)
        .flat_map(|s| press_writes(tree, Button::Listen(s.index)))
        .collect()
}

pub fn mute_write(strip: &Strip, muted: bool) -> Option<Change> {
    Some(Change::PropertyChanged {
        path: strip.channel.clone()?,
        name: "channelOutputMute".into(),
        value: Value::Bool(muted),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Node {
        let mut root = Node::new("Rodecaster");
        let mut panel = Node::new("PHYSICALINTERFACE");
        panel.children.push(Node::new("POT"));
        for _ in 0..9 {
            let mut f = Node::new("FADER");
            f.set("faderMax", Value::Int(127));
            f.set("faderLevel", Value::Int(0));
            panel.children.push(f);
        }
        root.children.push(panel);
        let mut system = Node::new("SYSTEM");
        system.set("boardType", Value::Int(0));
        root.children.push(system);
        for source in 0..9 {
            let mut c = Node::new("CHANNEL");
            c.set("channelInputSource", Value::Int(8 - source));
            root.children.push(c);
        }
        for id in 0..9 {
            let mut s = Node::new("INPUTSOURCE");
            s.set("inputId", Value::Int(id));
            root.children.push(s);
        }
        for _ in 0..18 {
            let mut m = Node::new("MIX");
            m.set("mixLink", Value::Bool(true));
            m.set("mixDisabled", Value::Bool(false));
            m.set("mixLevelWithAnchor", Value::String("0.25|0.5".into()));
            root.children.push(m);
        }
        for _ in 0..2 {
            let mut m = Node::new("MIXMINUSES");
            m.set("outputMixMinus", Value::Int(0));
            root.children.push(m);
        }
        root
    }

    fn first_mix(tree: &Node) -> usize {
        tree.children_named("MIX").next().map(|(i, _)| i).expect("mix")
    }

    #[test]
    fn strips_locate_faders_channels_and_mix_blocks() {
        let tree = tree();
        let strips = strips(&tree);
        assert_eq!(strips.len(), 9);
        assert_eq!(strips[0].fader, vec![0, 1]);
        assert_eq!(strips[0].channel, Some(vec![2]));
        assert_eq!(strips[0].source, Some(8));
        let base = first_mix(&tree);
        assert_eq!(strips[8].source, Some(0));
        assert_eq!(strips[8].mixes, vec![vec![base], vec![base + 1]]);
        assert!(strips[6].is_virtual && !strips[5].is_virtual);
        assert_eq!(mix_level(&tree, &strips[8]), Some((0.25, 0.5)));
    }

    #[test]
    fn a_duo_has_four_sliders() {
        let mut tree = tree();
        tree.children[1].set("boardType", Value::Int(1));
        let strips = strips(&tree);
        assert!(!strips[3].is_virtual && strips[4].is_virtual);
    }

    #[test]
    fn virtual_levels_move_the_fader_and_physical_ones_write_nothing() {
        let tree = tree();
        let strips = strips(&tree);
        assert_eq!(
            level_writes(&tree, &strips[6], 2.0),
            vec![Change::PropertyChanged {
                path: vec![0, 7],
                name: "faderLevel".into(),
                value: Value::Int(127)
            }]
        );
        let physical = &strips[0];
        assert!(level_writes(&tree, physical, 0.5).is_empty());
        assert!(!physical.can_set_level(&Capabilities::none()));
        assert!(physical.can_set_level(&Capabilities::none().with(Capability::PhysicalLevel)));
        assert!(strips[6].can_set_level(&Capabilities::none()));
    }

    #[test]
    fn triggers_hold_the_request_and_a_flag_that_flips() {
        let first = trigger_value(&Value::Bool(true), None);
        assert_eq!(first, Value::Binary(vec![0x01, 0x01, 0x02, 0x01, 0x01, 0x02]));
        assert_eq!(trigger_flag(&first), Some(true));
        let second = trigger_value(&Value::Bool(true), Some(&first));
        assert_eq!(trigger_flag(&second), Some(false));
        assert_ne!(first, second);
        assert_eq!(trigger_flag(&trigger_value(&Value::Bool(true), Some(&second))), Some(true));
        assert_eq!(trigger_request(&second), Some(Value::Bool(true)));
        let seek = trigger_value(&Value::Int(-3), None);
        assert_eq!(trigger_request(&seek), Some(Value::Int(-3)));
        assert_eq!(trigger_flag(&Value::Binary(Vec::new())), None);
        assert_eq!(trigger_flag(&Value::Int(1)), None);
        let fresh = trigger_value(&Value::Bool(true), Some(&Value::Binary(Vec::new())));
        assert_eq!(trigger_flag(&fresh), Some(true));
    }

    #[test]
    fn the_physical_sequence_is_unlink_then_level_then_link() {
        let tree = tree();
        let strip = &strips(&tree)[0];
        assert_eq!(strip.mixes.len(), 2);
        let off = Capabilities::none();
        assert_eq!(
            Detach::begin(&tree, strip, &off).map(|_| ()),
            Err(Refusal::CapabilityOff(Capability::PhysicalLevel))
        );
        let on = Capabilities::none().with(Capability::PhysicalLevel);
        let sequence = physical_level_sequence(&tree, strip, 0.4, &on).expect("sequence");
        let names: Vec<&str> = sequence
            .changes
            .iter()
            .map(|c| match c {
                Change::PropertyChanged { name, .. } => name.as_str(),
                _ => "",
            })
            .collect();
        assert_eq!(
            names,
            [
                "mixUnlinkRequest",
                "mixUnlinkRequest",
                "mixLevelWithAnchor",
                "mixLevelWithAnchor",
                "mixLinkRequest",
                "mixLinkRequest"
            ]
        );
        assert!(
            matches!(&sequence.changes[2], Change::PropertyChanged { value: Value::String(t), .. } if t == "0.4|0.5")
        );
        let virtual_strip = &strips(&tree)[6];
        assert_eq!(Detach::begin(&tree, virtual_strip, &on).map(|_| ()), Err(Refusal::NotPhysical));
    }

    #[test]
    fn a_drag_unlinks_once_writes_many_times_and_hands_back() {
        let tree = tree();
        let strip = &strips(&tree)[0];
        let on = Capabilities::none().with(Capability::PhysicalLevel);
        let (detach, unlink) = Detach::begin(&tree, strip, &on).expect("begin");
        assert_eq!(unlink.len(), 2);
        assert_eq!(detach.cells().len(), 2);
        let guard_tree = tree.clone();
        for change in detach.write(&guard_tree, 0.9) {
            assert_eq!(crate::guard::check(Some(&guard_tree), &change), Ok(()), "{change:?}");
        }
        assert_eq!(detach.write(&tree, 3.0).len(), 2);
        let back = detach.finish(&tree);
        assert_eq!(back.len(), 2);
        assert!(
            back.iter()
                .all(|c| matches!(c, Change::PropertyChanged { name, .. } if name == "mixLinkRequest"))
        );
    }

    /// What the console does with a link or unlink request.
    fn answer(tree: &mut Node, changes: &[Change]) {
        for change in changes {
            let Change::PropertyChanged { path, name, .. } = change else { continue };
            let linked = match name.as_str() {
                "mixLinkRequest" => true,
                "mixUnlinkRequest" => false,
                _ => continue,
            };
            tree.at_mut(path).expect("cell").set("mixLink", Value::Bool(linked));
        }
    }

    #[test]
    fn im6_only_what_was_detached_here_is_given_back_and_by_a_link_request() {
        let mut tree = tree();
        let strip = strips(&tree)[0].clone();
        let mut detached = Detached::default();
        tree.at_mut(&strip.mixes[1]).expect("cell").set("mixLink", Value::Bool(false));
        assert!(!detached.holds(&tree, 0), "the unheard level of a custom mix is not a detached fader");
        assert!(detached.hand_back(&tree, 0).is_empty());
        assert!(detached.level_writes(&tree, 0, 0.9).is_empty());

        let on = Capabilities::none().with(Capability::PhysicalLevel);
        let (detach, unlink) = Detach::begin(&tree, &strip, &on).expect("begin");
        assert_eq!(detach.cells(), [strip.mixes[0].clone()], "the other cell was not linked");
        detached.remember(&strip, detach.cells());
        assert!(!detached.holds(&tree, 0), "the console has not unlinked it yet");
        answer(&mut tree, &unlink);
        assert!(detached.holds(&tree, 0) && !detached.holds(&tree, 1));
        let levels = detached.level_writes(&tree, 0, 0.9);
        assert_eq!(levels.len(), 1);
        assert_eq!(crate::guard::check(Some(&tree), &levels[0]), Ok(()), "no permit is needed");

        let back = detached.hand_back(&tree, 0);
        assert_eq!(back.len(), 1);
        assert!(
            matches!(&back[0], Change::PropertyChanged { path, name, .. } if *path == strip.mixes[0] && name == "mixLinkRequest")
        );
        answer(&mut tree, &back);
        assert!(!detached.holds(&tree, 0));
        let own = tree.at(&strip.mixes[1]).expect("cell");
        assert_eq!(mixes::cell_state(own), CellState::Unlinked, "the own level is still there");
    }

    #[test]
    fn im6_cells_apart_from_the_fader_are_only_told() {
        let mut tree = tree();
        let strip = strips(&tree)[0].clone();
        tree.at_mut(&strip.mixes[1]).expect("cell").set("mixLink", Value::Bool(false));
        assert_eq!(
            cells_apart(&tree, &strip),
            [(0, CellState::Linked, 0.25), (1, CellState::Unlinked, 0.25)]
        );
        tree.at_mut(&strip.mixes[0])
            .expect("cell")
            .set("mixLevelWithAnchor", Value::String("0.5|0.5".into()));
        assert_eq!(cells_apart(&tree, &strip).len(), 1);
        assert!(cells_apart(&tree, &strips(&tree)[6]).is_empty(), "a virtual fader is never apart");
    }

    #[test]
    fn mute_targets_the_channel() {
        let tree = tree();
        let strip = &strips(&tree)[2];
        assert_eq!(
            mute_write(strip, true),
            Some(Change::PropertyChanged {
                path: vec![4],
                name: "channelOutputMute".into(),
                value: Value::Bool(true),
            })
        );
    }

    #[test]
    fn presses_are_a_press_then_a_release() {
        let mut tree = tree();
        for _ in 0..3 {
            tree.children[0].children.push(Node::new("PADBUTTON"));
        }
        tree.children[0].children.push(Node::new("SOLOMUTEBUTTON"));
        let pad = press_writes(&tree, Button::Pad(2));
        assert_eq!(pad.len(), 2);
        assert_eq!(
            pad[0],
            Change::PropertyChanged {
                path: vec![0, 12],
                name: "padButtonPressed".into(),
                value: Value::Bool(true)
            }
        );
        assert_eq!(
            press_writes(&tree, Button::Listen(0))[1],
            Change::PropertyChanged {
                path: vec![0, 13],
                name: "soloPressed".into(),
                value: Value::Bool(false)
            }
        );
        assert!(press_writes(&tree, Button::Pad(64)).is_empty());

        let mut gui = Node::new("GUI");
        gui.set("selectedBank", Value::Int(0));
        tree.children.push(gui);
        let other_bank = press_writes(&tree, Button::Pad(8 + 1));
        assert_eq!(other_bank.len(), 3);
        assert!(
            matches!(&other_bank[0], Change::PropertyChanged { name, value: Value::Int(1), .. } if name == "selectedBank")
        );
        assert!(matches!(&other_bank[1], Change::PropertyChanged { path, .. } if path == &vec![0, 11]));
    }

    #[test]
    fn a_hold_sends_one_edge_at_a_time() {
        let mut tree = tree();
        for _ in 0..3 {
            tree.children[0].children.push(Node::new("PADBUTTON"));
        }
        let mut gui = Node::new("GUI");
        gui.set("selectedBank", Value::Int(0));
        tree.children.push(gui);
        let down = hold_writes(&tree, Button::Pad(2), true);
        let up = hold_writes(&tree, Button::Pad(2), false);
        assert_eq!(down.len(), 1);
        assert_eq!(up.len(), 1);
        assert!(matches!(&down[0], Change::PropertyChanged { value: Value::Bool(true), .. }));
        assert!(matches!(&up[0], Change::PropertyChanged { value: Value::Bool(false), .. }));
        let other_bank = hold_writes(&tree, Button::Pad(8 + 1), true);
        assert_eq!(other_bank.len(), 2, "the bank is brought to the front before the press");
        assert_eq!(hold_writes(&tree, Button::Pad(8 + 1), false).len(), 1, "a release never changes bank");
    }

    #[test]
    fn a_drag_goes_on_through_the_cells_it_already_unlinked() {
        let mut tree = tree();
        let strip = strips(&tree)[0].clone();
        let path = strip.mixes[1].clone();
        let mut detached = Detached::default();
        detached.remember(&strip, std::slice::from_ref(&path));
        assert!(detached.level_writes(&tree, 0, 0.3).is_empty(), "the console has not unlinked it yet");
        tree.at_mut(&path).expect("cell").set("mixLink", Value::Bool(false));
        let writes = detached.level_writes(&tree, 0, 0.3);
        assert_eq!(writes.len(), 1);
        assert!(matches!(&writes[0], Change::PropertyChanged { path: p, name, value: Value::String(t) }
                if *p == path && name == "mixLevelWithAnchor" && t == "0.3|0.5"));
        assert_eq!(crate::guard::check(Some(&tree), &writes[0]), Ok(()), "an unlinked cell needs no permit");
    }

    fn with_listen_buttons(mut tree: Node, cued: &[usize]) -> Node {
        for _ in 0..9 {
            let mut b = Node::new("SOLOMUTEBUTTON");
            b.set("soloPressed", Value::Bool(false));
            tree.children[0].children.push(b);
        }
        for strip in cued {
            tree.children[2 + strip].set("channelCueEnable", Value::Bool(true));
        }
        tree
    }

    #[test]
    fn listen_mode_is_read_from_the_physical_channels_only() {
        let tree = with_listen_buttons(tree(), &[1, 3, 7]);
        assert_eq!(listened(&tree), vec![1, 3]);
        assert!(listened(&self::tree()).is_empty());
    }

    #[test]
    fn listen_off_presses_the_buttons_of_the_listened_channels_only() {
        let tree = with_listen_buttons(tree(), &[1, 3]);
        let writes = listen_writes(&tree, &listened(&tree), false);
        let pressed: Vec<(&Vec<usize>, bool)> = writes
            .iter()
            .map(|c| match c {
                Change::PropertyChanged { path, name, value } => {
                    assert_eq!(name, "soloPressed");
                    (path, value.as_bool().expect("flag"))
                }
                other => panic!("unexpected write {other:?}"),
            })
            .collect();
        assert_eq!(
            pressed,
            vec![(&vec![0, 11], true), (&vec![0, 11], false), (&vec![0, 13], true), (&vec![0, 13], false)]
        );
        assert!(listen_writes(&tree, &[0, 2, 6], false).is_empty(), "nothing else is touched");
        assert!(listen_writes(&tree, &[1], true).is_empty(), "already listening");
        assert_eq!(
            listen_writes(&tree, &[0, 1], true).len(),
            2,
            "listening again presses the ones that are off"
        );
    }
}
