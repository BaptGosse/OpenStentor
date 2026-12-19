//! Edits that give a source its own level on an output.
//!
//! Such an edit asks the console to take the cell off its fader, then writes the level. The console
//! answers a moment later, and a level that arrives before the answer lands on a cell that still
//! follows its fader: on a physical channel, the write that cut the sound of a real console. So an
//! edit is sent up to the first level whose cell is not free yet, and the rest of it waits for the
//! answer, in order.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use openstentor_device::Event;
use openstentor_device::guard::{Danger, Permit};
use openstentor_device::level::Anchored;
use openstentor_protocol::{Change, Node, Value};

use crate::pages::Gesture;

const LEVEL: &str = "mixLevelWithAnchor";
const REQUESTS: [&str; 2] = ["mixLinkRequest", "mixUnlinkRequest"];
/// Time after which an edit whose cell was not freed is given up.
const PATIENCE: Duration = Duration::from_secs(1);
/// Time after which a cell that is free counts as answered: the console may not repeat what it had
/// already said.
const SILENCE: Duration = Duration::from_millis(300);

/// What is left of an edit.
#[derive(Debug)]
pub(crate) struct Held {
    rest: VecDeque<Change>,
    dangers: Vec<Danger>,
    /// Cells asked to follow or leave their fader, not freed since.
    asked: Vec<Vec<usize>>,
    since: Instant,
    gesture: Option<Gesture>,
}

/// What to do now with an edit.
#[derive(Debug, PartialEq)]
pub(crate) enum Next {
    Send(Change),
    Wait,
    Done,
    GiveUp,
}

impl Held {
    /// The consent to write a level on a cell that follows its fader is never used: no level is
    /// written before its cell is free.
    pub(crate) fn new(changes: Vec<Change>, dangers: Vec<Danger>) -> Held {
        Held {
            rest: changes.into(),
            dangers: dangers.into_iter().filter(|d| *d != Danger::CellLevel).collect(),
            asked: Vec::new(),
            since: Instant::now(),
            gesture: None,
        }
    }

    pub(crate) fn step_of(mut self, gesture: Option<Gesture>) -> Held {
        self.gesture = gesture;
        self
    }

    pub(crate) fn gesture(&self) -> Option<Gesture> {
        self.gesture
    }

    pub(crate) fn permits(&self) -> Vec<Permit> {
        self.dangers.iter().copied().map(Permit::grant).collect()
    }

    /// Takes note of what the console said.
    pub(crate) fn hear(&mut self, events: &[Event]) {
        for event in events {
            match event {
                Event::FullSync => self.asked.clear(),
                Event::Changed(Change::PropertyChanged { path, name, value: Value::Bool(false) })
                    if name == "mixLink" =>
                {
                    self.asked.retain(|asked| asked != path);
                }
                _ => {}
            }
        }
    }

    /// The next step on `tree`, the console as it is now. A level is written with the position its
    /// fader has at that moment.
    pub(crate) fn next(&mut self, tree: &Node) -> Next {
        let Some(change) = self.rest.front_mut() else { return Next::Done };
        if let Change::PropertyChanged { path, name, value } = change {
            if name == LEVEL {
                let cell = tree.at(path);
                let free = cell.and_then(|c| c.prop("mixLink")).and_then(Value::as_bool) == Some(false);
                let answered = !self.asked.contains(path) || self.since.elapsed() >= SILENCE;
                if !free || !answered {
                    return if self.since.elapsed() >= PATIENCE { Next::GiveUp } else { Next::Wait };
                }
                let wanted = value.as_str().and_then(Anchored::parse);
                if let (Some(wanted), Some(now)) = (wanted, cell.and_then(Anchored::from_node)) {
                    *value = now.with_level(wanted.level).value();
                }
            } else if REQUESTS.contains(&name.as_str()) {
                self.asked.push(path.clone());
                self.since = Instant::now();
            }
        }
        self.rest.pop_front().map_or(Next::Done, Next::Send)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(linked: bool, level: &str) -> Node {
        let mut cell = Node::new("MIX");
        cell.set("mixLink", Value::Bool(linked));
        cell.set(LEVEL, Value::String(level.into()));
        let mut root = Node::new("Rodecaster");
        root.children.push(cell);
        root
    }

    fn write(name: &str, value: Value) -> Change {
        Change::PropertyChanged { path: vec![0], name: name.into(), value }
    }

    fn link(value: bool) -> Event {
        Event::Changed(write("mixLink", Value::Bool(value)))
    }

    #[test]
    fn im7_a_level_waits_for_its_cell_and_takes_the_fader_position_of_that_moment() {
        let (ask, level) =
            (write("mixUnlinkRequest", Value::Bool(true)), write(LEVEL, Value::String("0.3|0.5".into())));
        let mode = write("outputMixMinus", Value::Int(2));
        let mut held = Held::new(vec![ask.clone(), level, mode.clone()], vec![Danger::CellLevel]);
        assert!(held.permits().is_empty());
        assert_eq!(held.next(&cell(true, "0.5|0.5")), Next::Send(ask));
        assert_eq!(held.next(&cell(true, "0.5|0.5")), Next::Wait);
        held.hear(&[link(false)]);
        let moved = cell(false, "0.6|0.6");
        assert_eq!(held.next(&moved), Next::Send(write(LEVEL, Value::String("0.3|0.6".into()))));
        assert_eq!(held.next(&moved), Next::Send(mode));
        assert_eq!(held.next(&moved), Next::Done);
    }

    #[test]
    fn im7_a_cell_that_was_free_before_the_requests_is_not_taken_for_the_answer() {
        let changes = vec![
            write("mixLinkRequest", Value::Bool(true)),
            write("mixUnlinkRequest", Value::Bool(true)),
            write(LEVEL, Value::String("0.3|0.5".into())),
        ];
        let mut held = Held::new(changes, Vec::new());
        let free = cell(false, "0.5|0.5");
        assert!(matches!(held.next(&free), Next::Send(_)) && matches!(held.next(&free), Next::Send(_)));
        assert_eq!(held.next(&free), Next::Wait);
        held.hear(&[link(true)]);
        assert_eq!(held.next(&free), Next::Wait, "it follows its fader again, the second answer is missing");
        held.hear(&[link(false)]);
        assert!(matches!(held.next(&free), Next::Send(_)));
    }

    #[test]
    fn im7_a_cell_that_is_never_freed_gets_no_level() {
        let mut held = Held::new(vec![write(LEVEL, Value::String("0.3|0.5".into()))], Vec::new());
        held.since = Instant::now().checked_sub(PATIENCE).expect("a moment ago");
        assert_eq!(held.next(&cell(true, "0.5|0.5")), Next::GiveUp);
    }
}
