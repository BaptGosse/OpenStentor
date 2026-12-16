//! Where each fader strip lives in the state tree, and the writes that change it.
//!
//! A strip is a fader (`PHYSICALINTERFACE/FADER`), the channel at the same position (`CHANNEL`)
//! and the block of `MIX` nodes of the channel's source: one per output, each holding
//! `"level|anchor"`. The anchor follows the hardware fader; the level is what is heard.
//! Virtual faders are moved by writing `faderLevel`; the console then updates the block.
//! Physical faders cannot be moved, so their level is written to every linked output instead.

use opencaster_protocol::{Change, Node, Value};

/// Faders with a physical slider; the following ones are virtual.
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
    let channels: Vec<usize> = tree.children_named("CHANNEL").map(|(i, _)| i).collect();
    let sources = tree.children_named("INPUTSOURCE").count();
    let mixes: Vec<usize> = tree.children_named("MIX").map(|(i, _)| i).collect();
    let outputs = mixes.len().checked_div(sources).unwrap_or(0);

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
                is_virtual: index >= PHYSICAL_FADERS,
                fader,
                channel: channel.map(|c| vec![c]),
                source,
                mixes: strip_mixes,
            }
        })
        .collect()
}

/// Parses `"level|anchor"`.
pub fn parse_mix(text: &str) -> Option<(f32, f32)> {
    let (level, anchor) = text.split_once('|')?;
    Some((level.trim().parse().ok()?, anchor.trim().parse().ok()?))
}

fn format_number(v: f32) -> String {
    let text = format!("{v:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-" { "0".into() } else { text.into() }
}

/// `(level, anchor)` of the strip's main output, if the console has a mix block for it.
pub fn mix_level(tree: &Node, strip: &Strip) -> Option<(f32, f32)> {
    let text = tree.at(strip.mixes.first()?)?.prop("mixLevelWithAnchor")?.as_str()?;
    parse_mix(text)
}

/// Writes that set the strip to `level` (0 to 1).
pub fn level_writes(tree: &Node, strip: &Strip, level: f32) -> Vec<Change> {
    let level = level.clamp(0.0, 1.0);
    let fader = tree.at(&strip.fader);
    if strip.is_virtual || strip.mixes.is_empty() {
        let max =
            fader.and_then(|f| f.prop("faderMax")).and_then(Value::as_i64).filter(|m| *m > 0).unwrap_or(127);
        return vec![Change::PropertyChanged {
            path: strip.fader.clone(),
            name: "faderLevel".into(),
            value: Value::Int((level * max as f32).round() as i32),
        }];
    }
    strip
        .mixes
        .iter()
        .filter_map(|path| {
            let mix = tree.at(path)?;
            if mix.prop("mixLink").and_then(Value::as_bool) == Some(false) {
                return None;
            }
            let anchor = mix.prop("mixLevelWithAnchor").and_then(Value::as_str).and_then(parse_mix)?.1;
            Some(Change::PropertyChanged {
                path: path.clone(),
                name: "mixLevelWithAnchor".into(),
                value: Value::String(format!("{}|{}", format_number(level), format_number(anchor))),
            })
        })
        .collect()
}

/// Writes that put every linked output of a physical strip back on its hardware fader position.
pub fn realign_writes(tree: &Node, strip: &Strip) -> Vec<Change> {
    strip
        .mixes
        .iter()
        .filter_map(|path| {
            let mix = tree.at(path)?;
            let (level, anchor) =
                mix.prop("mixLevelWithAnchor").and_then(Value::as_str).and_then(parse_mix)?;
            if (level - anchor).abs() < 1e-6 {
                return None;
            }
            let text = format_number(anchor);
            Some(Change::PropertyChanged {
                path: path.clone(),
                name: "mixLevelWithAnchor".into(),
                value: Value::String(format!("{text}|{text}")),
            })
        })
        .collect()
}

/// A momentary button on the front panel, pressed then released.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Smart pad, by global index (bank × 8 + slot).
    Pad(usize),
    /// Listen button of a physical strip.
    Listen(usize),
}

/// Writes that press and release `button`, as if pushed on the console.
///
/// The pad buttons are the eight pads of the bank shown on the console, so pressing a pad of
/// another bank first selects that bank.
pub fn press_writes(tree: &Node, button: Button) -> Vec<Change> {
    let Some((panel_path, panel)) = tree.find("PHYSICALINTERFACE") else { return Vec::new() };
    let mut writes = Vec::new();
    let (node, index, property) = match button {
        Button::Pad(i) => {
            let (bank, slot) = (i / crate::pads::PADS_PER_BANK, i % crate::pads::PADS_PER_BANK);
            if bank >= crate::pads::BANKS {
                return Vec::new();
            }
            if crate::pads::selected_bank(tree) != Some(bank)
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
    writes.extend([true, false].into_iter().map(|pressed| Change::PropertyChanged {
        path: path.clone(),
        name: property.into(),
        value: Value::Bool(pressed),
    }));
    writes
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
        for _ in 0..8 {
            let mut f = Node::new("FADER");
            f.set("faderMax", Value::Int(127));
            f.set("faderLevel", Value::Int(0));
            panel.children.push(f);
        }
        root.children.push(panel);
        for source in 0..8 {
            let mut c = Node::new("CHANNEL");
            c.set("channelInputSource", Value::Int(7 - source));
            root.children.push(c);
        }
        for id in 0..8 {
            let mut s = Node::new("INPUTSOURCE");
            s.set("inputId", Value::Int(id));
            root.children.push(s);
        }
        for i in 0..16 {
            let mut m = Node::new("MIX");
            m.set("mixLink", Value::Bool(i % 2 == 0 || i < 14));
            m.set("mixLevelWithAnchor", Value::String("0.25|0.5".into()));
            root.children.push(m);
        }
        root
    }

    #[test]
    fn strips_locate_faders_channels_and_mix_blocks() {
        let tree = tree();
        let strips = strips(&tree);
        assert_eq!(strips.len(), 8);
        assert_eq!(strips[0].fader, vec![0, 1]);
        assert_eq!(strips[0].channel, Some(vec![1]));
        assert_eq!(strips[0].source, Some(7));
        assert_eq!(strips[0].mixes, vec![vec![31], vec![32]]);
        assert!(strips[6].is_virtual && !strips[5].is_virtual);
        assert_eq!(mix_level(&tree, &strips[0]), Some((0.25, 0.5)));
    }

    #[test]
    fn physical_levels_keep_each_anchor_and_skip_unlinked_outputs() {
        let tree = tree();
        let strip = &strips(&tree)[0];
        let writes = level_writes(&tree, strip, 0.75);
        assert_eq!(
            writes,
            vec![Change::PropertyChanged {
                path: vec![31],
                name: "mixLevelWithAnchor".into(),
                value: Value::String("0.75|0.5".into()),
            }]
        );
    }

    #[test]
    fn virtual_levels_move_the_fader() {
        let tree = tree();
        let strip = &strips(&tree)[6];
        assert_eq!(
            level_writes(&tree, strip, 2.0),
            vec![Change::PropertyChanged {
                path: vec![0, 7],
                name: "faderLevel".into(),
                value: Value::Int(127),
            }]
        );
    }

    #[test]
    fn mute_targets_the_channel() {
        let tree = tree();
        let strip = &strips(&tree)[2];
        assert_eq!(
            mute_write(strip, true),
            Some(Change::PropertyChanged {
                path: vec![3],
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
                path: vec![0, 11],
                name: "padButtonPressed".into(),
                value: Value::Bool(true)
            }
        );
        assert_eq!(
            press_writes(&tree, Button::Listen(0))[1],
            Change::PropertyChanged {
                path: vec![0, 12],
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
        assert!(matches!(&other_bank[1], Change::PropertyChanged { path, .. } if path == &vec![0, 10]));
    }

    #[test]
    fn numbers_match_the_console_format() {
        assert_eq!(parse_mix("-0.992126|0.433071"), Some((-0.992126, 0.433071)));
        assert_eq!(format_number(0.472_441), "0.472441");
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(1.0), "1");
        assert_eq!(parse_mix("nope"), None);
    }
}
