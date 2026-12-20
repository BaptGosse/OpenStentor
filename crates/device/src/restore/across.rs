//! A show saved on the other model of console, made into a show of this one.
//!
//! A Pro II and a Duo have other faders, pads and headphones, but the same inputs, the same processing
//! and the same settings. [`adapt`] lays what both have over the state of this console: the processing
//! follows the source, whatever channel plays it. Everything else keeps the value of this console, so
//! the usual comparison has nothing to write there, and every protection of a restore still applies.

use std::collections::BTreeMap;

use openstentor_i18n::{t, tr, tr_noop};
use openstentor_protocol::{Node, Value};

use super::build::describe_model;
use super::target::key_of;
use super::{NotRestorable, ranges};
use crate::inputs::Source;
use crate::layout::{Layout, Model};
use crate::snapshot::Show;

/// The second combo input, which is the headset input of a Duo: what is plugged into it is not the
/// same thing on both models.
const HEADSET_INPUT: i64 = 1;
const PREAMP: &[&str] = &["inputMicrophoneType", "inputMicrophoneGain", "inputInstrumentGain", "inputPower"];

pub(super) struct Across {
    /// The show as this console could have saved it.
    pub show: Show,
    pub skipped: Vec<NotRestorable>,
    /// The channel of the show behind each channel of this console, both counted from 0.
    pub channels: BTreeMap<usize, usize>,
}

/// `None` for a show of the same model, and for a model this version does not know: such a show is
/// refused whole.
pub(super) fn adapt(live: &Node, show: &Show) -> Option<Across> {
    let saved = &show.tree;
    let (here, there) = (Layout::of(live), Layout::of(saved));
    let known = |layout: &Layout| matches!(layout.model, Model::ProII | Model::Duo);
    if live.name != saved.name || here.model == there.model || !known(&here) || !known(&there) {
        return None;
    }
    let mut tree = live.clone();
    for (_, theirs) in saved.children_named("INPUTSOURCE") {
        let Some(id) = key_of(theirs) else { continue };
        let source = Source::from_id(id);
        if source.exists_on(&here) && source.exists_on(&there) {
            let kept = if id == HEADSET_INPUT { PREAMP } else { &[] };
            overlay_keyed(&mut tree, theirs, id, kept);
        }
    }
    let mut channels = BTreeMap::new();
    let (mut absent, mut unheard) = (Vec::new(), Vec::new());
    for (k, (_, theirs)) in saved.children_named("CHANNEL").enumerate() {
        let Some(id) = source_of(theirs) else { continue };
        let ours = live.children_named("CHANNEL").enumerate().find(|(_, (_, c))| source_of(c) == Some(id));
        let Some((i, (index, _))) = ours else {
            let source = Source::from_id(id);
            let list = if source.exists_on(&here) { &mut unheard } else { &mut absent };
            list.push(source.shown_on(&there));
            continue;
        };
        overlay(&mut tree.children[index], theirs, &["channelInputSource"]);
        if let Some(effects) = keyed(saved, "EFFECTS_PARAMETERS", k as i64) {
            overlay_keyed(&mut tree, effects, i as i64, &[]);
        }
        channels.insert(i, k);
    }
    for name in ["MASTERCHANNEL", "DUCKER", "GUI", "SYSTEM"] {
        let ours = live.children_named(name).next().map(|(index, _)| index);
        if let (Some(index), Some((_, theirs))) = (ours, saved.children_named(name).next()) {
            overlay(&mut tree.children[index], theirs, &[]);
        }
    }
    let preamp = |root: &Node| {
        let input = keyed(root, "INPUTSOURCE", HEADSET_INPUT);
        PREAMP.iter().map(|name| input.and_then(|n| n.prop(name).cloned())).collect::<Vec<_>>()
    };
    let left = Left { absent, unheard, headset: preamp(live) != preamp(saved) };
    let show = Show {
        device: show.device.clone(),
        firmware: show.firmware.clone(),
        name: show.name.clone(),
        uuid: show.uuid.clone(),
        exported_at: show.exported_at.clone(),
        redacted: show.redacted.clone(),
        tree,
        notes: show.notes.clone(),
        tags: show.tags.clone(),
        app_version: show.app_version.clone(),
        sounds: Vec::new(),
    };
    Some(Across { show, skipped: left.told(&here, &there), channels })
}

/// What the show has and this console does not take.
struct Left {
    /// Sources this console does not have.
    absent: Vec<String>,
    /// Sources no channel of this console plays.
    unheard: Vec<String>,
    /// The microphone settings of the headset input differ.
    headset: bool,
}

impl Left {
    fn told(&self, here: &Layout, there: &Layout) -> Vec<NotRestorable> {
        let mut out = Vec::new();
        let mut skip =
            |what: String, reason: String| out.push(NotRestorable { what, reason, unclassified: false });
        skip(
            t(tr_noop!("The show")),
            tr!(
                "it was saved on another model of console: only what both models have is restored. The show: {show}. This console: {console}.",
                show = describe_model(there),
                console = describe_model(here)
            ),
        );
        if !self.absent.is_empty() {
            skip(self.absent.join(", "), tr!("this console does not have it"));
        }
        if !self.unheard.is_empty() {
            skip(
                self.unheard.join(", "),
                tr!("no channel of this console plays it: give it a channel, then compare again"),
            );
        }
        if self.headset {
            skip(
                tr!("Input {number}", number = HEADSET_INPUT + 1),
                tr!(
                    "it is the headset input of a Duo: the microphone, the gain and the 48 V stay as they are"
                ),
            );
        }
        skip(
            t(tr_noop!("Faders")),
            tr!("the two models do not have the same ones: each source stays on its channel, at its level"),
        );
        skip(t(tr_noop!("Mixes")), tr!("this console keeps its own mixes, outputs and headphones"));
        skip(
            t(tr_noop!("Pads")),
            tr!(
                "to carry them with their sounds, export the board of one console and import it on the other"
            ),
        );
        out
    }
}

fn source_of(channel: &Node) -> Option<i64> {
    channel.prop("channelInputSource").and_then(Value::as_i64).filter(|id| *id >= 0)
}

fn keyed<'n>(tree: &'n Node, name: &'n str, key: i64) -> Option<&'n Node> {
    tree.children_named(name).map(|(_, n)| n).find(|n| key_of(n) == Some(key))
}

/// Lays `theirs` over the node of the same kind whose identity is `key`.
fn overlay_keyed(tree: &mut Node, theirs: &Node, key: i64, kept: &[&str]) {
    if let Some(ours) = tree.children.iter_mut().find(|n| n.name == theirs.name && key_of(n) == Some(key)) {
        overlay(ours, theirs, kept);
    }
}

/// Copies the settings a restore may write and this console has, except those of `kept`.
fn overlay(ours: &mut Node, theirs: &Node, kept: &[&str]) {
    for (name, value) in &theirs.props {
        let writable = ranges::rule(&theirs.name, name).is_some() && !kept.contains(&name.as_str());
        if writable && ours.prop(name).is_some() {
            ours.set(name, value.clone());
        }
    }
}
