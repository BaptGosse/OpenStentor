//! What a real console does by itself and what can happen to it while the computer writes. Each
//! behaviour is off by default and turned on by the tests that depend on it.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use openstentor_protocol::{Change, Node, Value, apply, encode};

use super::SimulatedConsole;
use crate::controls::parse_mix;
use crate::pads;
use crate::restore::classify::{gain_of_type, type_sets_phantom};

#[derive(Clone, Debug, Default)]
pub struct Quirks {
    /// Removing an effect pad removes its `EFFECTS_PARAMETERS`.
    pub removes_pad_effects: bool,
    /// Choosing a microphone type sets the gain of the type, and phantom power on a Duo.
    pub types_set_gain: bool,
    /// Any change of the processing of a channel clears its effect preset.
    pub edits_clear_preset: bool,
    /// Writing the fixed level of the monitor output unmutes it.
    pub fixed_level_unmutes: bool,
    /// `mixLinkRequest` and `mixUnlinkRequest` link and free the cells of the mix matrix, and a
    /// level written with an outdated anchor lands elsewhere.
    pub follows_mix_requests: bool,
    /// What the console does by itself is told to the computer this much later.
    pub lag: Duration,
    /// Every write is ignored.
    pub ignores_writes: bool,
    /// Writes of these properties are ignored.
    pub ignored: BTreeSet<String>,
    /// Changes made on the console once it has received this many writes.
    pub script: BTreeMap<usize, Vec<Change>>,
}

impl Quirks {
    /// Everything that was observed on a real console.
    pub fn real() -> Quirks {
        Quirks {
            removes_pad_effects: true,
            types_set_gain: true,
            edits_clear_preset: true,
            fixed_level_unmutes: true,
            follows_mix_requests: true,
            ..Quirks::default()
        }
    }
}

impl SimulatedConsole {
    pub fn with_quirks(mut self, quirks: Quirks) -> Self {
        self.quirks = quirks;
        self
    }

    /// A console without an SD card: `recordState` is 3, not a recording.
    pub fn without_card(mut self) -> Self {
        if let Some(tree) = self.tree.as_mut()
            && let Some((path, _)) = tree.find("RECORDER")
            && let Some(recorder) = tree.at_mut(&path)
        {
            recorder.set("recordState", Value::Int(3));
        }
        self
    }

    pub(super) fn ignores(&self, change: &Change) -> bool {
        self.quirks.ignores_writes
            || matches!(change, Change::PropertyChanged { name, .. } if self.quirks.ignored.contains(name))
    }

    /// The node a write is about to remove or change.
    pub(super) fn before(&self, change: &Change) -> Option<Node> {
        let tree = self.tree.as_ref()?;
        match change {
            Change::ChildRemoved { path, index } => tree.at(path)?.children.get(*index).cloned(),
            Change::PropertyChanged { path, .. } => {
                tree.at(path).map(|n| Node { children: Vec::new(), ..n.clone() })
            }
            _ => None,
        }
    }

    /// A change the console makes by itself, told to the computer after the lag.
    fn by_itself(&mut self, change: Change) {
        if self.quirks.lag.is_zero() {
            return self.change(change);
        }
        apply(&mut self.tree, &change);
        self.late.push((Instant::now() + self.quirks.lag, change));
    }

    /// Tells the computer the changes that are due, or all of them.
    pub(super) fn deliver_late(&mut self, now: Option<Instant>) {
        while self.late.first().is_some_and(|(due, _)| now.is_none_or(|now| *due <= now)) {
            let (_, change) = self.late.remove(0);
            if self.session_open {
                self.queue(&encode(&change));
            }
        }
    }

    pub(super) fn play_script(&mut self) {
        let due: Vec<usize> =
            self.quirks.script.range(..=self.received.len()).map(|(after, _)| *after).collect();
        for after in due {
            for change in self.quirks.script.remove(&after).unwrap_or_default() {
                self.change(change);
            }
        }
    }

    pub(super) fn react_quirks(&mut self, change: &Change, before: Option<&Node>) {
        let Some(tree) = self.tree.as_ref() else { return };
        let Some(before) = before else { return };
        let set = |path: &[usize], name: &str, value: Value| Change::PropertyChanged {
            path: path.to_vec(),
            name: name.into(),
            value,
        };
        let mut own = Vec::new();
        match change {
            Change::ChildRemoved { .. } if self.quirks.removes_pad_effects && before.name == "PAD" => {
                let index = before.prop("padIdx").and_then(Value::as_i64).and_then(|i| i32::try_from(i).ok());
                let effect = before.prop("padType").and_then(Value::as_i64) == Some(2);
                if effect
                    && let Some((path, _)) = index.and_then(|i| pads::effects_parameters(tree, i))
                    && let Some((child, list)) = path.split_last()
                {
                    own.push(Change::ChildRemoved { path: list.to_vec(), index: *child });
                }
            }
            Change::PropertyChanged { path, name, value } => match (before.name.as_str(), name.as_str()) {
                ("INPUTSOURCE", "inputMicrophoneType") if self.quirks.types_set_gain => {
                    if let Some((gain, db)) = gain_of_type(value.as_i64().unwrap_or(-1)) {
                        own.push(set(path, gain, Value::Int(db as i32)));
                    }
                    if type_sets_phantom(tree) {
                        let condenser = matches!(value.as_i64(), Some(3 | 5 | 7 | 8));
                        own.push(set(path, "inputPower", Value::Int(i32::from(condenser))));
                    }
                }
                ("CHANNEL", "channelCurrentFxPreset" | "channelOutputMute" | "channelInputSource") => {}
                ("CHANNEL", _) if self.quirks.edits_clear_preset => {
                    own.push(set(path, "channelCurrentFxPreset", Value::Int(-1)));
                }
                ("OUTPUT", "outputMonFixed") if self.quirks.fixed_level_unmutes => {
                    own.push(set(path, "outputMonMute", Value::Bool(false)));
                }
                ("MIX", _) if self.quirks.follows_mix_requests => {
                    let anchor = before
                        .prop("mixLevelWithAnchor")
                        .and_then(Value::as_str)
                        .and_then(parse_mix)
                        .map_or(0.0, |(_, anchor)| anchor);
                    match name.as_str() {
                        "mixUnlinkRequest" => own.push(set(path, "mixLink", Value::Bool(false))),
                        "mixLinkRequest" => {
                            own.push(set(path, "mixLink", Value::Bool(true)));
                            own.push(set(path, "mixLevelWithAnchor", super::mix_text(anchor, anchor)));
                        }
                        "mixLevelWithAnchor" => {
                            let written = value.as_str().and_then(parse_mix);
                            let free = before.prop("mixLink").and_then(Value::as_bool) == Some(false);
                            if let Some((level, from)) = written
                                && (!free || (from - anchor).abs() > 1e-4)
                            {
                                own.push(set(path, name, super::mix_text(level - from + anchor, anchor)));
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            _ => {}
        }
        for change in own {
            self.by_itself(change);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;

    fn session(quirks: Quirks) -> Session<SimulatedConsole> {
        let mut session = Session::new(SimulatedConsole::realistic().with_quirks(quirks));
        session.start().expect("start");
        session.wait_full_sync(Duration::from_secs(1)).expect("sync");
        session
    }

    fn effects(tree: Option<&Node>, index: i32) -> bool {
        tree.is_some_and(|t| pads::effects_parameters(t, index).is_some())
    }

    #[test]
    fn the_effects_of_a_removed_pad_go_away_later_and_by_themselves() {
        let mut s = session(Quirks { lag: Duration::from_millis(30), ..Quirks::real() });
        let tree = s.tree().expect("tree");
        let pad = pads::find_pad(tree, 8).expect("effect pad");
        for change in pads::clear_pad_writes(tree, &pad).expect("writes") {
            s.send_change(change).expect("send");
        }
        assert!(effects(s.tree(), 8), "not told yet");
        std::thread::sleep(Duration::from_millis(40));
        s.drain(Duration::from_millis(5)).expect("drain");
        assert!(!effects(s.tree(), 8));
        let console = s.transport_mut().tree.clone();
        assert_eq!(s.tree(), console.as_ref());
    }

    #[test]
    fn ignored_writes_leave_the_console_as_it_was() {
        let mut s = session(Quirks { ignores_writes: true, ..Quirks::default() });
        let before = s.transport_mut().tree.clone();
        let (path, _) = s.tree().and_then(|t| t.find("GUI")).expect("gui");
        s.set_property(path, "screenBrightness", Value::Int(90)).expect("send");
        assert_eq!(s.transport_mut().tree, before);
        assert_ne!(s.tree(), before.as_ref(), "the mirror believes the write");
    }

    #[test]
    fn a_scripted_change_happens_after_its_number_of_writes() {
        let mut s = session(Quirks::default());
        let (path, _) = s.tree().and_then(|t| t.find("SOUNDPADS")).expect("pads");
        let removal = Change::ChildRemoved { path: path.clone(), index: 0 };
        s.transport_mut().quirks.script.insert(1, vec![removal]);
        let count = |t: Option<&Node>| t.and_then(|t| t.at(&path)).map(|n| n.children.len());
        let before = count(s.tree()).expect("pads");
        let (gui, _) = s.tree().and_then(|t| t.find("GUI")).expect("gui");
        s.set_property(gui, "screenBrightness", Value::Int(90)).expect("send");
        s.drain(Duration::from_millis(5)).expect("drain");
        assert_eq!(count(s.tree()), Some(before - 1));
    }
}
