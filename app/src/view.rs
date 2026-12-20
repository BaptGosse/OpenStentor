//! What the interface shows, computed from the console state tree.

use std::collections::HashMap;

use openstentor_device::channel_names::ChannelNames;
use openstentor_device::controls;
use openstentor_device::inputs::Source;
use openstentor_device::layout::Layout;
use openstentor_protocol::{Node, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct StripState {
    pub label: String,
    /// What the channel is called: the name given to it, else the name of its source; empty
    /// without a source.
    pub name: String,
    /// The name is one the person gave.
    pub given: bool,
    /// Whether the source is a combo input or a pair of them.
    pub mic: bool,
    /// `0xRRGGBB`, or `None` when the source has no colour.
    pub colour: Option<u32>,
    /// Level heard, from 0 to 1.
    pub level: f32,
    /// Position of the hardware fader, from 0 to 1, for physical faders.
    pub anchor: Option<f32>,
    /// The level heard is not the one of the fader.
    pub detached: bool,
    /// OpenStentor unlinked it from its fader and can give it back: see
    /// [`Backend::state`](crate::backend::Backend::state).
    pub can_hand_back: bool,
    pub muted: bool,
    pub listening: bool,
    pub is_virtual: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PadState {
    pub label: String,
    /// Index in the console's 12-colour pad palette.
    pub colour: Option<u8>,
    pub assigned: bool,
    pub active: bool,
    /// Playback position, from 0 to 1.
    pub progress: f32,
    /// Plays only while pressed: a sound pad in hold mode, or a momentary effect.
    pub hold: bool,
    /// Stays on after the press and has no playback position: an effect, mixer or trigger pad.
    pub latched: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsoleState {
    pub device: String,
    pub firmware: Option<String>,
    pub show: String,
    pub strips: Vec<StripState>,
    pub bank: usize,
    pub pads: Vec<PadState>,
    /// The whole console state, for pages that need more than the summary above.
    pub tree: Option<std::sync::Arc<Node>>,
    /// The behaviour under test that is switched on for this console.
    pub capabilities: openstentor_device::Capabilities,
}

/// The pads of the selected bank: eight on a Pro II, six on a Duo.
pub fn pads(tree: &Node) -> (usize, Vec<PadState>) {
    let bank = openstentor_device::pads::selected_bank(tree).unwrap_or(0);
    (bank, pads_of_bank(tree, bank))
}

/// The eight pads of one bank, counted from 0.
pub fn pads_of_bank(tree: &Node, bank: usize) -> Vec<PadState> {
    use openstentor_device::pads::{self, PadColour, PadType};
    let banks = pads::banks(tree);
    let slots = banks.into_iter().find(|b| b.index == bank).map(|b| b.slots);
    let per_bank = pads::Grid::of(tree).per_bank();
    (0..per_bank)
        .map(|slot| {
            let pad = slots.as_ref().and_then(|s| s.get(slot)).and_then(Option::as_ref);
            let default = pads::default_colour((bank * per_bank + slot) as i32);
            let colour = match pad.map(|p| p.colour()) {
                Some(PadColour::Palette(i)) => Some(i),
                Some(_) => None,
                None => u8::try_from(default).ok(),
            };
            PadState {
                label: pad.map(|p| p.name.clone()).unwrap_or_default(),
                colour,
                assigned: pad.is_some(),
                active: pad.is_some_and(|p| p.active),
                progress: pad.map_or(0.0, |p| p.progress.clamp(0.0, 1.0) as f32),
                hold: pad.is_some_and(is_hold),
                latched: pad.is_some_and(|p| p.active && !matches!(p.kind, PadType::Sound)),
            }
        })
        .collect()
}

/// Whether the pad plays only while its key is down: `padEffectTriggerMode` and `padMixerTriggerMode` 0
/// are momentary.
pub fn is_hold(pad: &openstentor_device::pads::Pad) -> bool {
    use openstentor_device::pads::{PadType, PlayMode};
    match pad.kind {
        PadType::Sound => pad.play_mode == PlayMode::Hold,
        PadType::Effect => pad.effect_trigger_mode == 0,
        PadType::Mixer => pad.mixer.trigger_mode == 0,
        _ => false,
    }
}

/// Parses an `AARRGGBB` colour; black means "no colour" on the console.
pub fn parse_colour(argb: &str) -> Option<u32> {
    let rgb = u32::from_str_radix(argb.trim(), 16).ok()? & 0x00ff_ffff;
    (rgb != 0).then_some(rgb)
}

pub fn strips(tree: &Node) -> Vec<StripState> {
    strips_named(tree, &ChannelNames::default())
}

/// The strips, each called by the name given to its channel when there is one.
pub fn strips_named(tree: &Node, names: &ChannelNames) -> Vec<StripState> {
    let colours: HashMap<i64, Option<u32>> = tree
        .children_named("INPUTSOURCE")
        .filter_map(|(_, n)| {
            let id = n.prop("inputId")?.as_i64()?;
            Some((id, n.prop("inputColour").and_then(Value::as_str).and_then(parse_colour)))
        })
        .collect();

    let layout = Layout::of(tree);
    let physical = layout.physical_faders;
    controls::strips(tree)
        .iter()
        .map(|strip| {
            let fader = tree.at(&strip.fader);
            let max = fader
                .and_then(|f| f.prop("faderMax"))
                .and_then(Value::as_i64)
                .filter(|m| *m > 0)
                .unwrap_or(127);
            let fader_level = fader.and_then(|f| f.prop("faderLevel")).and_then(Value::as_i64).unwrap_or(0)
                as f32
                / max as f32;
            let mix = controls::mix_level(tree, strip);
            let channel = strip.channel.as_ref().and_then(|c| tree.at(c));
            let i = strip.index;
            let source = strip.source.map(Source::from_id).filter(|s| *s != Source::None);
            StripState {
                label: if strip.is_virtual { format!("V{}", i - physical + 1) } else { (i + 1).to_string() },
                name: source
                    .map(|s| names.name(tree, i).map_or_else(|| s.shown_on(&layout), str::to_string))
                    .unwrap_or_default(),
                given: source.is_some_and(|_| names.name(tree, i).is_some()),
                mic: source.is_some_and(Source::is_microphone_input),
                detached: mix
                    .is_some_and(|(level, anchor)| !strip.is_virtual && (level - anchor).abs() > 0.02),
                can_hand_back: false,
                colour: strip.source.and_then(|s| colours.get(&s).copied().flatten()),
                level: mix.map_or(fader_level, |(level, _)| level).clamp(0.0, 1.0),
                anchor: mix.filter(|_| !strip.is_virtual).map(|(_, anchor)| anchor.clamp(0.0, 1.0)),
                muted: channel
                    .and_then(|c| c.prop("channelOutputMute"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                listening: channel
                    .and_then(|c| c.prop("channelCueEnable"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                is_virtual: strip.is_virtual,
            }
        })
        .collect()
}

pub fn show_name(tree: &Node) -> String {
    tree.find("CURRENTSHOW")
        .and_then(|(_, n)| n.prop("currentShowName"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;

    #[test]
    fn a_mixer_pad_in_momentary_mode_acts_only_while_held() {
        use openstentor_device::pads::{PadType, pads};
        let tree = SimulatedConsole::sample().tree.expect("sample tree");
        let Some(mut pad) = pads(&tree).into_iter().find(|p| p.kind == PadType::Mixer) else {
            let mut pad = pads(&tree).into_iter().next().expect("a pad");
            pad.kind = PadType::Mixer;
            pad.mixer.trigger_mode = 0;
            assert!(is_hold(&pad));
            pad.mixer.trigger_mode = 1;
            assert!(!is_hold(&pad));
            return;
        };
        pad.mixer.trigger_mode = 0;
        assert!(is_hold(&pad), "momentary");
        pad.mixer.trigger_mode = 1;
        assert!(!is_hold(&pad), "latching");
    }

    #[test]
    fn colours() {
        assert_eq!(parse_colour("ffd43580"), Some(0xd43580));
        assert_eq!(parse_colour("ff000000"), None);
        assert_eq!(parse_colour("nope"), None);
    }

    #[test]
    fn strips_follow_faders_channels_and_sources() {
        let console = SimulatedConsole::sample();
        let tree = console.tree.expect("sample tree");
        let strips = strips(&tree);
        assert_eq!(strips.len(), 9);
        assert_eq!(strips[0].label, "1");
        assert_eq!(strips[6].label, "V1");
        assert!(strips[6].is_virtual && !strips[5].is_virtual);
        assert_eq!(strips[0].name, Source::Combo(1).name());
        assert_eq!(strips[0].colour, Some(0xd43580));
        assert_eq!(strips[8].colour, None);
        assert!(strips[1].muted && !strips[0].muted);
        assert!((strips[8].level - 64.0 / 127.0).abs() < f32::EPSILON);
        assert_eq!(strips[5].level, 0.0, "a physical fader without its outputs says nothing of its place");
        assert_eq!(show_name(&tree), "Studio");
    }

    #[test]
    fn a_channel_is_called_by_its_given_name_while_it_plays_the_source_the_name_was_given_for() {
        let mut tree = SimulatedConsole::sample().tree.expect("sample tree");
        let mut names = ChannelNames::default();
        assert!(names.set(&tree, 0, "Alice"));
        let strips = strips_named(&tree, &names);
        assert_eq!((strips[0].name.as_str(), strips[0].given), ("Alice", true));
        assert!(!strips[1].given);
        assert_eq!(strips[1].name, Source::from_id(1).name());
        let (i, _) = tree.children_named("CHANNEL").next().expect("channel");
        tree.children[i].set("channelInputSource", Value::Int(1));
        let strips = strips_named(&tree, &names);
        assert!(!strips[0].given);
        assert_ne!(strips[0].name, "Alice");
        assert_eq!(super::strips(&tree)[0].name, strips[0].name);
    }

    #[test]
    fn physical_levels_come_from_the_source_mix_block() {
        let mut tree = SimulatedConsole::sample().tree.expect("sample tree");
        let sources = tree.children_named("INPUTSOURCE").count();
        for i in 0..sources * 2 {
            let mut mix = Node::new("MIX");
            let level = if i == 2 { "-1.2|0.25" } else { "0.75|0.75" };
            mix.set("mixLevelWithAnchor", Value::String(level.into()));
            tree.children.push(mix);
        }
        let strips = strips(&tree);
        assert_eq!(strips[1].level, 0.0, "a level below the bottom is shown at the bottom");
        assert_eq!(strips[1].anchor, Some(0.25));
        assert!((strips[0].level - 0.75).abs() < 1e-6);
    }

    #[test]
    fn empty_tree_gives_no_strip() {
        assert!(strips(&Node::new("Rodecaster")).is_empty());
        assert_eq!(show_name(&Node::new("Rodecaster")), "");
    }
}
