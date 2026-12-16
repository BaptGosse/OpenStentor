//! Pages that read the console tree and send edits. Each page owns one module and one
//! `ui/pages/*.slint` file with its own global.

use std::cell::RefCell;
use std::rc::Rc;

use opencaster_protocol::{Change, Node};
use slint::ComponentHandle;

use crate::{AppWindow, ToastKind, Ui};

pub mod app_settings;
pub mod channels;
pub mod computer;
pub mod files;
pub mod midi_bindings;
pub mod mixes;
pub mod pads;
pub mod recordings;
pub mod settings;
pub mod settings_index;
pub mod shows;
pub mod trim;

/// The pages that offer an action on a message, such as `Undo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastOwner {
    Channels,
    Pads,
    Shows,
}

type ToastHandler = Rc<dyn Fn(&AppWindow)>;

#[derive(Default)]
struct Toasts {
    last: Option<ToastOwner>,
    handlers: Vec<(ToastOwner, ToastHandler)>,
}

thread_local! {
    static TOASTS: RefCell<Toasts> = RefCell::new(Toasts::default());
}

/// Shows a message with an action button that only `owner` answers.
pub fn notify_action(ui: &AppWindow, owner: ToastOwner, kind: ToastKind, text: &str, action: &str) {
    TOASTS.with_borrow_mut(|t| t.last = Some(owner));
    ui.global::<Ui>().invoke_notify_action(kind, text.into(), action.into());
}

/// Runs `handler` when the button of a message offered by `owner` is pressed. The window has one
/// such callback: the pages share it here.
pub fn on_toast_action(ui: &AppWindow, owner: ToastOwner, handler: impl Fn(&AppWindow) + 'static) {
    let first = TOASTS.with_borrow_mut(|t| {
        t.handlers.push((owner, Rc::new(handler)));
        t.handlers.len() == 1
    });
    if !first {
        return;
    }
    let weak = ui.as_weak();
    ui.global::<Ui>().on_toast_activated(move || {
        let Some(ui) = weak.upgrade() else { return };
        let handlers: Vec<ToastHandler> = TOASTS.with_borrow(|t| {
            t.handlers.iter().filter(|(o, _)| Some(*o) == t.last).map(|(_, h)| h.clone()).collect()
        });
        for handler in handlers {
            handler(&ui);
        }
    });
}

/// Turns the current console tree into the writes to send. Runs on the connection thread.
pub type EditFn = Box<dyn FnOnce(&Node) -> Vec<Change> + Send>;

/// Queues an edit for the console.
pub type Editor = Rc<dyn Fn(EditFn)>;

/// Like [`EditFn`], with the consents the writes need while they are sent.
pub type GuardedEditFn =
    Box<dyn FnOnce(&Node) -> (Vec<Change>, Vec<opencaster_device::guard::Danger>) + Send>;

/// Queues a guarded edit for the console.
pub type GuardedEditor = Rc<dyn Fn(GuardedEditFn)>;

pub fn apply_all(ui: &AppWindow, tree: &Node) {
    channels::apply(ui, tree);
    pads::apply(ui, tree);
    mixes::apply(ui, tree);
    settings::apply(ui, tree);
    recordings::apply(ui, tree);
    computer::apply(ui, tree);
}

pub fn wire_all(ui: &AppWindow, edit: &Editor) {
    channels::wire(ui, edit.clone());
    pads::wire(ui, edit.clone());
    settings::wire(ui, edit.clone());
    recordings::wire(ui, edit.clone());
}

/// Wires the pages whose edits hold consents.
pub fn wire_guarded(ui: &AppWindow, edit: &GuardedEditor) {
    mixes::wire(ui, edit.clone());
}
