//! Undo and redo for the changes made from a page. Each page owns its own history. A gesture that
//! sends many writes, such as dragging a slider, is one step.

use std::time::{Duration, Instant};

use openstentor_device::arrange::Arrangement;
use openstentor_protocol::Change;

/// Writes of one key made within this time of each other are one step.
pub const GROUP_WINDOW: Duration = Duration::from_millis(1500);

/// Steps kept.
pub const DEPTH: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub key: String,
    pub label: String,
    pub forward: Vec<Change>,
    pub inverse: Vec<Change>,
    /// The arrangements before and after, when the step arranged the faders. Such a step holds no
    /// writes: the ones that lead back are made from the console as it is when they are asked for.
    pub faders: Option<(Arrangement, Arrangement)>,
    pub at: Instant,
}

#[derive(Debug, Default)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
}

impl History {
    /// Records a change: `forward` as sent and `inverse` as read before it. Same key as the last
    /// step, soon after, extends it: the oldest inverse is kept and the newest forward replaces
    /// the earlier one.
    pub fn record(
        &mut self,
        key: &str,
        label: &str,
        forward: Vec<Change>,
        inverse: Vec<Change>,
        now: Instant,
    ) {
        if forward.is_empty() {
            return;
        }
        self.redo.clear();
        if let Some(last) = self.undo.last_mut()
            && last.key == key
            && now.saturating_duration_since(last.at) <= GROUP_WINDOW
        {
            last.forward = forward;
            last.at = now;
            return;
        }
        self.push(Step { key: key.into(), label: label.into(), forward, inverse, faders: None, at: now });
    }

    /// Records an arrangement of the faders, from `before` to `after`.
    pub fn record_faders(&mut self, label: &str, before: Arrangement, after: Arrangement, now: Instant) {
        self.redo.clear();
        self.push(Step {
            key: "faders".into(),
            label: label.into(),
            forward: Vec::new(),
            inverse: Vec::new(),
            faders: Some((before, after)),
            at: now,
        });
    }

    fn push(&mut self, step: Step) {
        self.undo.push(step);
        if self.undo.len() > DEPTH {
            self.undo.remove(0);
        }
    }

    /// When the next step back, or again, arranges the faders: the arrangement it counts on and the one
    /// it leads to.
    pub fn faders(&self, undo: bool) -> Option<(&Arrangement, &Arrangement)> {
        if undo {
            self.undo.last()?.faders.as_ref().map(|(before, after)| (after, before))
        } else {
            self.redo.last()?.faders.as_ref().map(|(before, after)| (before, after))
        }
    }

    /// Forgets the arrangements of the faders between `a` and `b`, whatever the way: the console is in
    /// neither of them.
    pub fn forget_faders(&mut self, a: &Arrangement, b: &Arrangement) {
        let other = |step: &Step| {
            step.faders.as_ref().is_none_or(|(x, y)| !((x == a && y == b) || (x == b && y == a)))
        };
        self.undo.retain(other);
        self.redo.retain(other);
    }

    /// Forgets the next step back, or again, without making it.
    pub fn discard(&mut self, undo: bool) {
        if undo {
            self.undo.pop();
        } else {
            self.redo.pop();
        }
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|s| s.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| s.label.as_str())
    }

    /// Forgets every step. They are made of places in the tree of one console, which another
    /// console, or the same one in another USB mode, does not have in the same order.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// The writes [`History::undo`] or [`History::redo`] would give.
    pub fn peek(&self, undo: bool) -> Option<&[Change]> {
        if undo {
            self.undo.last().map(|s| s.inverse.as_slice())
        } else {
            self.redo.last().map(|s| s.forward.as_slice())
        }
    }

    /// Takes the last step back: the writes to send and its label.
    pub fn undo(&mut self) -> Option<(Vec<Change>, String)> {
        let mut step = self.undo.pop()?;
        let now = Instant::now();
        step.at = now.checked_sub(GROUP_WINDOW * 2).unwrap_or(now);
        let result = (step.inverse.clone(), step.label.clone());
        self.redo.push(step);
        Some(result)
    }

    pub fn redo(&mut self) -> Option<(Vec<Change>, String)> {
        let step = self.redo.pop()?;
        let result = (step.forward.clone(), step.label.clone());
        self.undo.push(step);
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_protocol::Value;

    fn write(name: &str, v: i32) -> Vec<Change> {
        vec![Change::PropertyChanged { path: vec![1], name: name.into(), value: Value::Int(v) }]
    }

    #[test]
    fn a_gesture_is_one_step_that_goes_back_to_where_it_started() {
        let mut h = History::default();
        let t = Instant::now();
        h.record("gain", "Gain", write("g", 41), write("g", 40), t);
        h.record("gain", "Gain", write("g", 42), write("g", 41), t + Duration::from_millis(100));
        h.record("gain", "Gain", write("g", 43), write("g", 42), t + Duration::from_millis(200));
        let (back, label) = h.undo().expect("step");
        assert_eq!(label, "Gain");
        assert_eq!(back, write("g", 40));
        assert!(h.undo_label().is_none());
        let (again, _) = h.redo().expect("redo");
        assert_eq!(again, write("g", 43));
    }

    #[test]
    fn another_key_or_a_pause_starts_a_new_step() {
        let mut h = History::default();
        let t = Instant::now();
        h.record("a", "A", write("x", 1), write("x", 0), t);
        h.record("b", "B", write("y", 1), write("y", 0), t + Duration::from_millis(10));
        h.record("b", "B", write("y", 2), write("y", 1), t + Duration::from_secs(5));
        assert_eq!(h.undo_label(), Some("B"));
        h.undo();
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("y", 0)));
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("x", 0)));
        assert!(h.undo().is_none());
    }

    #[test]
    fn a_new_change_forgets_what_was_undone() {
        let mut h = History::default();
        let t = Instant::now();
        h.record("a", "A", write("x", 1), write("x", 0), t);
        h.undo();
        assert!(h.redo_label().is_some());
        h.record("b", "B", write("y", 1), write("y", 0), t);
        assert!(h.redo_label().is_none());
    }

    #[test]
    fn an_undone_step_is_not_extended_by_the_next_write() {
        let mut h = History::default();
        let t = Instant::now();
        h.record("a", "A", write("x", 1), write("x", 0), t);
        h.undo();
        h.redo();
        h.record("a", "A", write("x", 2), write("x", 1), Instant::now());
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("x", 1)));
    }

    #[test]
    fn im3_a_cleared_history_has_nothing_to_give() {
        let mut h = History::default();
        let t = Instant::now();
        h.record("a", "A", write("x", 1), write("x", 0), t);
        h.record("b", "B", write("y", 1), write("y", 0), t);
        h.undo();
        assert_eq!(h.peek(true), Some(write("x", 0).as_slice()));
        assert_eq!(h.peek(false), Some(write("y", 1).as_slice()));
        h.clear();
        assert!(h.peek(true).is_none() && h.peek(false).is_none());
        assert!(h.undo().is_none() && h.redo().is_none());
        h.record("b", "B", write("y", 2), write("y", 1), t);
        assert_eq!(h.peek(true), Some(write("y", 1).as_slice()), "a step after it is a new one");
    }

    #[test]
    fn an_arrangement_of_the_faders_holds_where_it_starts_and_ends_and_no_writes() {
        let of = |ids: &[i64]| Arrangement::from_ids(ids, 2);
        let (a, b) = (of(&[0, 1]), of(&[1, 0]));
        let mut h = History::default();
        let t = Instant::now();
        h.record("x", "X", write("x", 1), write("x", 0), t);
        h.record_faders("Faders", a.clone(), b.clone(), t);
        assert_eq!(h.faders(true), Some((&b, &a)), "from what the step left to what was before");
        assert_eq!(h.peek(true), Some([].as_slice()), "no write is ready to be sent blindly");
        assert_eq!(h.undo().map(|(changes, _)| changes.len()), Some(0));
        assert_eq!(h.faders(false), Some((&a, &b)));
        assert!(h.faders(true).is_none());
        h.redo();
        h.record_faders("Faders", b.clone(), of(&[0, -1]), t);
        h.forget_faders(&b, &a);
        assert_eq!(h.faders(true).map(|(_, to)| to.clone()), Some(b));
        h.discard(true);
        assert_eq!(h.undo_label(), Some("X"));
        h.discard(false);
        assert!(h.redo_label().is_none());
    }

    #[test]
    fn the_depth_is_bounded() {
        let mut h = History::default();
        let t = Instant::now();
        for i in 0..(DEPTH + 20) {
            h.record(&i.to_string(), "S", write("x", 1), write("x", 0), t);
        }
        assert_eq!(h.undo.len(), DEPTH);
    }
}
