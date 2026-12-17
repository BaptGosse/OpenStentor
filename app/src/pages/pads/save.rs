//! Saving the sound of a pad, of a bank or of the board to this computer, from the Pads page.
//!
//! The session of the console does the work ([`crate::pad_save`]); this part asks where the files
//! go, shows the progress while sounds are read from the console, and tells the result.

use openstentor_i18n::tr;
use std::path::PathBuf;

use slint::ComponentHandle;

use super::moves::pad_words;
use super::picker::Request;
use super::session::{self, Kind, Running};
use crate::pad_save::{self, Outcome, Saved, Target};
use crate::pages::ToastOwner;
use crate::pages::pads::Sender;
use crate::window::At;
use crate::worker::Command;
use crate::{AppWindow, ToastKind, Ui};

/// The action of the message that tells a save is done.
/// The button of the message that offers to show the folder.
pub fn open_folder_action() -> String {
    tr!("Open folder")
}

#[derive(Default)]
struct State {
    /// The folder of the last save that wrote a file.
    last: Option<PathBuf>,
}

fn with<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

fn toast(ui: &AppWindow, kind: ToastKind, text: &str) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn what(ui: &AppWindow, target: Target) -> String {
    match target {
        Target::Pad(index) => tr!("the sound of {pad}", pad = pad_words(session::grid(ui), index)),
        Target::Bank(bank) => tr!("the sounds of bank {bank}", bank = bank + 1),
        Target::All => tr!("the sounds of the whole board"),
    }
}

/// Asks for the folder, then saves `target`. Without a file dialog the sounds go to the default
/// folder, a new one named after the bank or the board when there are several.
pub fn start(ui: &AppWindow, send: &Sender, target: Target, cut: bool) {
    if session::is_busy(ui) {
        toast(
            ui,
            ToastKind::Warning,
            &tr!("Another transfer is running. Wait for it to end, then try again."),
        );
        return;
    }
    let base = pad_save::default_folder();
    let Some(picker) = session::picker(ui) else {
        return begin(ui, send, target, cut, pad_save::folder_for(target, &base));
    };
    let (weak, send) = (ui.as_weak(), send.clone());
    std::thread::spawn(move || {
        let start = pad_save::existing_part(&base);
        let Some(folder) = picker.ask_one(&Request::PadSounds { start }) else { return };
        let _ = weak.upgrade_in_event_loop(move |ui| begin(&ui, &send, target, cut, folder));
    });
}

fn begin(ui: &AppWindow, send: &Sender, target: Target, cut: bool, folder: PathBuf) {
    let id = session::next_id(ui);
    let title = tr!("Reading {what} from the console", what = what(ui, target));
    let running = Running::new(id, Kind::Save, title, "", "");
    let request = pad_save::Request { id, target, cut, folder };
    session::start(ui, send, running, Vec::new(), Command::SavePadSounds(request));
}

/// What the session answered: the files written, or why none was.
pub fn on_saved(ui: &AppWindow, id: u64, result: Result<Saved, String>) {
    session::release(ui, id);
    match result {
        Err(why) => {
            let text = tr!("Not saved: {why}. {remedy}", why = why, remedy = session::remedy(&why));
            toast(ui, ToastKind::Error, &text);
        }
        Ok(saved) => {
            let kind = match saved.outcome() {
                Outcome::Done => ToastKind::Success,
                Outcome::Partly => ToastKind::Warning,
                Outcome::Nothing => ToastKind::Error,
            };
            let text = saved.message();
            if saved.files.is_empty() {
                return toast(ui, kind, &text);
            }
            with(ui, |s| s.last = Some(saved.folder.clone()));
            crate::pages::notify_action(ui, ToastOwner::Pads, kind, &text, &open_folder_action());
            session::refresh_waveform(ui);
        }
    }
}

/// `Open folder` on the message of a save.
pub fn open_folder(ui: &AppWindow) {
    let Some(folder) = with(ui, |s| s.last.clone()) else { return };
    if let Err(e) = crate::paths::open_folder(&folder) {
        toast(
            ui,
            ToastKind::Error,
            &tr!("{file} could not be opened: {error}", file = folder.display(), error = e),
        );
    }
}
