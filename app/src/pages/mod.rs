//! Pages that read the console tree and send edits. Each page owns one module and one
//! `ui/pages/*.slint` file with its own global.

use std::rc::Rc;

use opencaster_protocol::{Change, Node};

use crate::AppWindow;

pub mod channels;
pub mod mixes;
pub mod pads;
pub mod recordings;
pub mod settings;
pub mod trim;

/// Turns the current console tree into the writes to send. Runs on the connection thread.
pub type EditFn = Box<dyn FnOnce(&Node) -> Vec<Change> + Send>;

/// Queues an edit for the console.
pub type Editor = Rc<dyn Fn(EditFn)>;

pub fn apply_all(ui: &AppWindow, tree: &Node) {
    channels::apply(ui, tree);
    pads::apply(ui, tree);
    mixes::apply(ui, tree);
    settings::apply(ui, tree);
    recordings::apply(ui, tree);
}

pub fn wire_all(ui: &AppWindow, edit: &Editor) {
    channels::wire(ui, edit.clone());
    pads::wire(ui, edit.clone());
    mixes::wire(ui, edit.clone());
    settings::wire(ui, edit.clone());
    recordings::wire(ui, edit.clone());
}
