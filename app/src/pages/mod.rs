//! Pages that read the console tree and send edits. Each page owns one module and one
//! `ui/pages/*.slint` file with its own global.

use openstentor_i18n::tr;
use std::collections::BTreeSet;
use std::rc::Rc;

use openstentor_protocol::{Change, Node};
use slint::ComponentHandle;

use crate::window::At;
use crate::{AppWindow, RecordingsPage, ToastKind, Ui};

pub mod app_settings;
pub mod channels;
pub mod compositions;
pub mod computer;
pub mod computer_sources;
pub mod files;
pub mod guide;
pub mod history;
pub mod midi_bindings;
pub mod mixes;
pub mod mixes_strips;
pub mod pad_actions;
pub mod pads;
pub mod recordings;
pub mod settings;
pub mod settings_index;
pub mod shows;
pub mod trim;
pub mod virtual_channels;

/// The pages that offer an action on a message, such as `Undo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastOwner {
    Console,
    Channels,
    Pads,
    Mixes,
    Shows,
    /// The desk, for what happens on a console that is not shown.
    Desk,
}

/// The button of a message that can be taken back.
pub fn undo_action() -> String {
    tr!("Undo")
}

type ToastHandler = Rc<dyn Fn(&AppWindow)>;

#[derive(Default)]
struct Toasts {
    last: Option<ToastOwner>,
    handlers: Vec<(ToastOwner, ToastHandler)>,
}

/// Shows a message with an action button that only `owner` answers.
pub fn notify_action(ui: &AppWindow, owner: ToastOwner, kind: ToastKind, text: &str, action: &str) {
    ui.state::<Toasts>().borrow_mut().last = Some(owner);
    ui.global::<Ui>().invoke_notify_action(kind, text.into(), action.into());
}

/// Runs `handler` when the button of a message offered by `owner` is pressed. The window has one
/// such callback: the pages share it here.
pub fn on_toast_action(ui: &AppWindow, owner: ToastOwner, handler: impl Fn(&AppWindow) + 'static) {
    let toasts = ui.state::<Toasts>();
    {
        let mut toasts = toasts.borrow_mut();
        toasts.handlers.retain(|(o, _)| *o != owner);
        toasts.handlers.push((owner, Rc::new(handler)));
    }
    let weak = ui.as_weak();
    ui.global::<Ui>().on_toast_activated(move || {
        let Some(ui) = weak.upgrade() else { return };
        let handlers: Vec<ToastHandler> = {
            let toasts = ui.state::<Toasts>();
            let t = toasts.borrow();
            t.handlers.iter().filter(|(o, _)| Some(*o) == t.last).map(|(_, h)| h.clone()).collect()
        };
        for handler in handlers {
            handler(&ui);
        }
    });
}

/// Turns the current console tree into the writes to send. Runs on the connection thread.
pub type EditFn = Box<dyn FnOnce(&Node) -> Vec<Change> + Send>;

/// Queues an edit for the console.
pub type Editor = Rc<dyn Fn(EditFn)>;

/// Takes the whole state that the console gave again, or `None` when it did not answer. Runs on the
/// connection thread.
pub type ReadFn = Box<dyn FnOnce(Option<&Node>) + Send>;

/// Asks the console for its whole state. What is known of it here after an edit is what was asked of it:
/// it never answers a write.
pub type Reader = Rc<dyn Fn(ReadFn)>;

/// Like [`EditFn`], with the consents the writes need while they are sent.
pub type GuardedEditFn =
    Box<dyn FnOnce(&Node) -> (Vec<Change>, Vec<openstentor_device::guard::Danger>) + Send>;

/// What an edit is a step of. Once a step is given up, those of the same gesture that wait behind it
/// go with it: they would be given up in their turn, or count on what it was to leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// The level of a source on an output.
    Level { source: i64, output: usize },
    /// The level of a physical strip.
    Strip(usize),
    /// Taking a step back.
    Undo,
}

/// A guarded edit that is made when its turn comes.
pub struct GuardedEdit {
    pub make: GuardedEditFn,
    pub gesture: Option<Gesture>,
}

impl GuardedEdit {
    /// A step of a drag: it sets a level, whatever the steps before it would have set.
    pub fn is_drag(&self) -> bool {
        matches!(self.gesture, Some(Gesture::Level { .. }))
    }

    /// Whether it leaves nothing of `before`, which is not sent yet.
    pub fn replaces(&self, before: &GuardedEdit) -> bool {
        self.is_drag() && self.gesture == before.gesture
    }
}

/// Queues a guarded edit for the console.
pub type GuardedEditor = Rc<dyn Fn(GuardedEdit)>;

pub fn apply_all(ui: &AppWindow, tree: &Node) {
    channels::apply(ui, tree);
    pads::apply(ui, tree);
    mixes::apply(ui, tree);
    settings::apply(ui, tree);
    recordings::apply(ui, tree);
    computer::apply(ui, tree);
    virtual_channels::apply(ui, tree);
    guide::apply(ui, tree);
}

/// The link to the console changed: forgets every undo, question and value that was about the
/// console as it was. The order of its nodes depends on the unit, the firmware and the USB mode, and
/// it may have been changed by hand since.
pub fn forget_console(ui: &AppWindow) {
    crate::gui::forget(ui);
    channels::forget(ui);
    settings::forget(ui);
    mixes::forget(ui);
    pads::session::forget(ui);
    guide::forget(ui);
}

/// The window now shows this console: lists that another console may have changed are read again.
pub fn shown(ui: &AppWindow) {
    pads::sounds::shown(ui);
    if let Some(home) = rode_home(ui) {
        shows::refresh(ui, &home.shows);
        own_mixes(ui);
        virtual_channels::shown(ui);
    }
}

/// The mixes of this computer become those of the console of this window, read from its folder and kept
/// there. Nothing happens when they already are, nor for a mixer that is not a RØDE console: the mixes
/// stay with the last one shown.
pub fn own_mixes(ui: &AppWindow) {
    if let Some(home) = rode_home(ui) {
        crate::softmix::shared().use_folder(&home.config);
    }
}

/// The folders of the RØDE console of this window, or of the seat that waits for one.
fn rode_home(ui: &AppWindow) -> Option<crate::consoles::Home> {
    let session = ui.session();
    let seat = session.seat().filter(|s| s.kind().family() == crate::mixer::Family::Rode)?;
    Some(seat.home())
}

/// Buttons of the console held down with the mouse on its drawing.
#[derive(Default)]
struct Held {
    /// Slots of the bank shown.
    pads: BTreeSet<usize>,
    record: bool,
}

/// Notes that a pad of the drawing went down or up.
pub fn pad_held(at: &impl At, slot: usize, down: bool) {
    let held = at.state::<Held>();
    let pads = &mut held.borrow_mut().pads;
    if down {
        pads.insert(slot);
    } else {
        pads.remove(&slot);
    }
}

/// Notes that the record button of the drawing went down or up.
pub fn record_held(at: &impl At, down: bool) {
    at.state::<Held>().borrow_mut().record = down;
}

/// This console leaves the screen: what only makes sense while somebody looks at it ends, and what
/// the mouse holds is released, since the mouse button will go up on another console.
pub fn hidden(ui: &AppWindow) {
    channels::hidden(ui);
    let held = std::mem::take(&mut *ui.state::<Held>().borrow_mut());
    for slot in held.pads {
        ui.invoke_pad_held(i32::try_from(slot).unwrap_or(-1), false);
    }
    if held.record {
        ui.global::<RecordingsPage>().invoke_record_held(false);
    }
}

/// Whose message is on the screen of this window.
pub fn toast_owner(ui: &AppWindow) -> Option<ToastOwner> {
    ui.state::<Toasts>().borrow().last
}

pub fn wire_all(ui: &AppWindow, edit: &Editor) {
    channels::wire(ui, edit.clone());
    pads::wire(ui, edit.clone());
    settings::wire(ui, edit.clone());
    wire_app(ui, edit);
    recordings::wire(ui, edit.clone());
    guide::wire(ui);
}

/// Wires the pages of the application, which every window offers whatever its mixer: OBS, the radio
/// and the compositions. The pads OBS makes are written through `edit`.
pub fn wire_app(ui: &AppWindow, edit: &Editor) {
    app_settings::wire_obs(ui, edit.clone());
    app_settings::wire_streaming(ui);
    compositions::wire(ui);
}

/// Wires the pages that compare what they wrote with what the console has.
pub fn wire_reader(ui: &AppWindow, reader: &Reader) {
    channels::wire_reader(ui, reader);
}

/// Wires the pages whose edits hold consents.
pub fn wire_guarded(ui: &AppWindow, edit: &Editor, guarded: &GuardedEditor) {
    mixes::wire(ui, edit.clone(), guarded.clone());
    recordings::wire_guarded(ui, guarded.clone());
}
