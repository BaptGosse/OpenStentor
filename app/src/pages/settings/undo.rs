//! Undo and redo for the console settings changed from this page. The settings of OpenStentor
//! itself are not here: they are not written to the console.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use openstentor_device::settings::MIN_SCREEN_BRIGHTNESS;
use openstentor_i18n::tr;
use openstentor_protocol::{Change, Node, Value};
use slint::ComponentHandle;

use crate::pages::history::History;
use crate::pages::{Editor, channels};
use crate::window::At;
use crate::{AppWindow, SettingsPage, ToastKind, Ui};

/// The properties that hold a brightness. The console goes dark below [`MIN_SCREEN_BRIGHTNESS`].
const BRIGHTNESS: [&str; 4] =
    ["hwScreenBrightness", "screenBrightness", "inactiveButtonsBrightness", "activeButtonsBrightness"];

/// The history of the page, one per window.
#[derive(Default)]
struct Held {
    history: Arc<Mutex<History>>,
}

/// The writes that put back what `changes` overwrite, as the console holds it in `tree`. `None` when
/// any of them cannot be put back: the property is not in `tree`, the change is not a plain value, or
/// the value held is a brightness the console goes dark at.
pub fn inverse(tree: &Node, changes: &[Change]) -> Option<Vec<Change>> {
    let mut back: Vec<Change> = Vec::new();
    for change in changes {
        let Change::PropertyChanged { path, name, .. } = change else { return None };
        if back
            .iter()
            .any(|c| matches!(c, Change::PropertyChanged { path: p, name: n, .. } if p == path && n == name))
        {
            continue;
        }
        let current = tree.at(path)?.prop(name)?;
        if BRIGHTNESS.contains(&name.as_str()) && current.as_i64()? < i64::from(MIN_SCREEN_BRIGHTNESS) {
            return None;
        }
        if matches!(current, Value::Void | Value::Undefined) {
            return None;
        }
        back.push(Change::PropertyChanged { path: path.clone(), name: name.clone(), value: current.clone() });
    }
    back.reverse();
    Some(back)
}

/// Remembers `changes`, about to be sent on `tree`, as a step of `history`. Does nothing when
/// they cannot be taken back. Returns whether a step was recorded or extended.
fn remember(
    history: &mut History,
    tree: &Node,
    key: &str,
    label: &str,
    changes: &[Change],
    now: Instant,
) -> bool {
    if changes.is_empty() {
        return false;
    }
    let Some(back) = inverse(tree, changes) else { return false };
    history.record(key, label, changes.to_vec(), back, now);
    true
}

/// Sends the writes of this page and remembers how to take them back.
#[derive(Clone)]
pub struct Recorder {
    history: Arc<Mutex<History>>,
    edit: Editor,
}

impl Recorder {
    pub fn new(at: &impl At, edit: &Editor) -> Self {
        Recorder { history: history(at), edit: edit.clone() }
    }

    /// Sends the writes `make` gives. Those made with the same `key` soon after each other are one
    /// step, named `label`. A write that cannot be taken back is sent and not remembered.
    pub fn send(
        &self,
        key: &'static str,
        label: String,
        make: impl FnOnce(&Node) -> Vec<Change> + Send + 'static,
    ) {
        let history = self.history.clone();
        (self.edit)(Box::new(move |tree| {
            let changes = make(tree);
            if let Ok(mut h) = history.lock() {
                remember(&mut h, tree, key, &label, &changes, Instant::now());
            }
            changes
        }));
    }
}

fn history(at: &impl At) -> Arc<Mutex<History>> {
    at.state::<Held>().borrow().history.clone()
}

/// Shows whether a step can be taken back or made again, and which.
pub fn chrome(ui: &AppWindow) {
    let (undo, redo) = history(ui)
        .lock()
        .map_or((None, None), |h| (h.undo_label().map(str::to_string), h.redo_label().map(str::to_string)));
    let page = ui.global::<SettingsPage>();
    page.set_can_undo(undo.is_some());
    page.set_can_redo(redo.is_some());
    page.set_undo_text(undo.map(|a| tr!("Undo: {action}", action = a)).unwrap_or_default().into());
    page.set_redo_text(redo.map(|a| tr!("Redo: {action}", action = a)).unwrap_or_default().into());
}

/// Takes the last step back, or makes it again, through the same writes that set the values. The
/// page shows the values at once, since the console does not answer a write.
pub fn step(ui: &AppWindow, edit: &Editor, undo: bool) {
    let taken = history(ui).lock().ok().and_then(|mut h| if undo { h.undo() } else { h.redo() });
    let Some((changes, label)) = taken else { return };
    if changes.is_empty() {
        return;
    }
    if let Some(tree) = channels::last_tree(ui) {
        let mut after = Some(tree);
        for change in &changes {
            openstentor_protocol::apply(&mut after, change);
        }
        if let Some(after) = after {
            super::apply(ui, &after);
        }
    }
    edit(Box::new(move |_| changes));
    let said =
        if undo { tr!("Undone: {label}", label = label) } else { tr!("Redone: {label}", label = label) };
    ui.global::<Ui>().invoke_notify(ToastKind::Info, said.into());
    chrome(ui);
}

/// Forgets every step: they are made of places in the tree of one console.
pub fn forget(ui: &AppWindow) {
    if let Ok(mut h) = history(ui).lock() {
        h.clear();
    }
    chrome(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::history::{DEPTH, GROUP_WINDOW};
    use std::time::Duration;

    fn tree(brightness: i32) -> Node {
        let mut gui = Node::new("GUI");
        gui.set("autoBrightness", Value::Int(0));
        gui.set("inactiveButtonsBrightness", Value::Int(brightness));
        let mut root = Node::new("ROOT");
        root.children.push(gui);
        root
    }

    fn write(name: &str, v: i32) -> Vec<Change> {
        vec![Change::PropertyChanged { path: vec![0], name: name.into(), value: Value::Int(v) }]
    }

    #[test]
    fn a_write_is_recorded_with_the_value_the_console_holds() {
        let mut h = History::default();
        let t = Instant::now();
        assert!(remember(&mut h, &tree(40), "a", "A", &write("autoBrightness", 1), t));
        assert_eq!(h.undo_label(), Some("A"));
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("autoBrightness", 0)));
        assert_eq!(h.redo().map(|(c, _)| c), Some(write("autoBrightness", 1)));
    }

    #[test]
    fn a_gesture_is_one_step_back_to_where_it_started() {
        let mut h = History::default();
        let t = Instant::now();
        remember(&mut h, &tree(40), "b", "B", &write("inactiveButtonsBrightness", 41), t);
        remember(
            &mut h,
            &tree(41),
            "b",
            "B",
            &write("inactiveButtonsBrightness", 42),
            t + Duration::from_millis(50),
        );
        remember(
            &mut h,
            &tree(42),
            "b",
            "B",
            &write("inactiveButtonsBrightness", 43),
            t + Duration::from_millis(90),
        );
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("inactiveButtonsBrightness", 40)));
        assert!(h.undo_label().is_none());
        assert_eq!(h.redo().map(|(c, _)| c), Some(write("inactiveButtonsBrightness", 43)));
    }

    #[test]
    fn a_pause_or_another_setting_starts_a_new_step() {
        let mut h = History::default();
        let t = Instant::now();
        remember(&mut h, &tree(40), "a", "A", &write("autoBrightness", 1), t);
        remember(
            &mut h,
            &tree(40),
            "b",
            "B",
            &write("inactiveButtonsBrightness", 50),
            t + Duration::from_millis(10),
        );
        remember(&mut h, &tree(50), "b", "B", &write("inactiveButtonsBrightness", 60), t + GROUP_WINDOW * 3);
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("inactiveButtonsBrightness", 50)));
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("inactiveButtonsBrightness", 40)));
        assert_eq!(h.undo().map(|(c, _)| c), Some(write("autoBrightness", 0)));
        assert!(h.undo().is_none());
    }

    #[test]
    fn a_write_with_an_unknown_inverse_is_not_recorded() {
        let mut h = History::default();
        let t = Instant::now();
        assert!(!remember(&mut h, &tree(40), "a", "A", &write("lang", 1), t), "property not held");
        assert!(!remember(&mut h, &tree(0), "b", "B", &write("inactiveButtonsBrightness", 50), t), "dark");
        let wrong_path =
            vec![Change::PropertyChanged { path: vec![7], name: "x".into(), value: Value::Int(1) }];
        assert!(!remember(&mut h, &tree(40), "c", "C", &wrong_path, t), "node not held");
        let not_a_value = vec![Change::ChildRemoved { path: vec![], index: 0 }];
        assert!(!remember(&mut h, &tree(40), "d", "D", &not_a_value, t));
        assert!(!remember(&mut h, &tree(40), "e", "E", &[], t));
        assert!(h.undo_label().is_none());
    }

    #[test]
    fn one_unknown_property_among_several_leaves_the_whole_write_unrecorded() {
        let mut both = write("autoBrightness", 1);
        both.extend(write("lang", 1));
        assert!(inverse(&tree(40), &both).is_none());
        assert_eq!(inverse(&tree(40), &write("autoBrightness", 1)), Some(write("autoBrightness", 0)));
    }

    #[test]
    fn a_new_change_forgets_what_was_undone() {
        let mut h = History::default();
        let t = Instant::now();
        remember(&mut h, &tree(40), "a", "A", &write("autoBrightness", 1), t);
        h.undo();
        assert!(h.redo_label().is_some());
        remember(&mut h, &tree(40), "b", "B", &write("inactiveButtonsBrightness", 50), t);
        assert!(h.redo_label().is_none());
    }

    #[test]
    fn the_depth_is_bounded() {
        let mut h = History::default();
        let t = Instant::now();
        let keys: Vec<String> = (0..DEPTH + 5).map(|i| i.to_string()).collect();
        for key in &keys {
            remember(&mut h, &tree(40), key, "S", &write("autoBrightness", 1), t);
        }
        let mut steps = 0;
        while h.undo().is_some() {
            steps += 1;
        }
        assert_eq!(steps, DEPTH);
    }

    #[test]
    fn a_cleared_history_has_nothing_to_give() {
        let mut h = History::default();
        remember(&mut h, &tree(40), "a", "A", &write("autoBrightness", 1), Instant::now());
        h.clear();
        assert!(h.undo_label().is_none() && h.undo().is_none() && h.redo().is_none());
    }
}
