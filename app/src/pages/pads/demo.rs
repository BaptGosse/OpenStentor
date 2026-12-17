//! States of the page that a screenshot cannot reach on its own, chosen with the environment
//! variable `OPENSTENTOR_PADS_STATE` (words separated by commas) in demo mode: `record`, `recording`
//! and `recorded` open the panel that records a sound, start a take, and stop it; `selected` keeps
//! the pad of `OPENSTENTOR_SELECT_PAD` after the console has told which bank it shows.

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, ModelRc, VecModel};

use super::{record, session};
use crate::pages::pads::Sender;
use crate::{AppWindow, BoardStep, ImportRow, PadConfirm, PadsPage, SessionItem, UnderTest, UnusedRow};

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn item(name: &str, target: &str, state: i32, progress: f32, message: &str, remedy: &str) -> SessionItem {
    SessionItem {
        name: name.into(),
        target: target.into(),
        state,
        progress,
        message: message.into(),
        remedy: remedy.into(),
    }
}

/// How long a picture has to wait for the states named in the variable to be reached.
pub fn settle() -> Duration {
    let states = std::env::var("OPENSTENTOR_PADS_STATE").unwrap_or_default();
    if states.split(',').any(|s| s.trim() == "recorded") {
        Duration::from_millis(3000)
    } else if states.split(',').any(|s| s.trim().starts_with("soundboard")) {
        Duration::from_millis(900)
    } else if states.split(',').any(|s| s.trim() == "selected") {
        Duration::from_millis(900)
    } else {
        Duration::ZERO
    }
}

/// Applies the states named in the variable, if it is set.
pub fn apply(ui: &AppWindow, send: &Sender) {
    let Ok(states) = std::env::var("OPENSTENTOR_PADS_STATE") else { return };
    let page = ui.global::<PadsPage>();
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(300), move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<UnderTest>().set_board_import(true);
            ui.global::<UnderTest>().set_unused_files(true);
        }
    });
    for state in states.split(',').map(str::trim) {
        match state {
            "library" => page.set_library_open(true),
            "soundboard" | "soundboard-edit" | "soundboard-library" | "soundboard-empty" => {
                super::pc_board::demo(ui, state);
            }
            "selected" => {
                let weak = ui.as_weak();
                slint::Timer::single_shot(Duration::from_millis(400), move || {
                    if let Some(ui) = weak.upgrade() {
                        super::preselect(&ui, &ui.global::<PadsPage>());
                    }
                });
            }
            "tray" => {
                let dir = std::env::var("OPENSTENTOR_PADS_SOUNDS").unwrap_or_default();
                let files: Vec<PathBuf> =
                    (1..=8).map(|i| PathBuf::from(&dir).join(format!("send{i}.wav"))).collect();
                session::add_waiting(ui, files);
            }
            "send" => {
                let (weak, send) = (ui.as_weak(), send.clone());
                slint::Timer::single_shot(Duration::from_millis(500), move || {
                    let dir = std::env::var("OPENSTENTOR_PADS_SOUNDS").unwrap_or_default();
                    let sends = (0..3)
                        .map(|i| (16 + i, PathBuf::from(&dir).join(format!("send{}.wav", i + 1))))
                        .collect();
                    if let Some(ui) = weak.upgrade() {
                        session::begin_send(&ui, &send, sends, false);
                    }
                });
            }
            "session" => {
                page.set_session_open(true);
                page.set_session_active(true);
                page.set_session_title("Sending 5 sounds".into());
                page.set_session_stage("Copying sound 3 of 5…".into());
                page.set_session_progress(0.5);
                page.set_session_items(model(vec![
                    item("Applause.wav", "Bank 2 pad 1", 4, 1.0, "", ""),
                    item("Airhorn.wav", "Bank 2 pad 2", 4, 1.0, "Already there", ""),
                    item("Rimshot.wav", "Bank 2 pad 3", 2, 0.4, "", ""),
                    item("Sad trombone.wav", "Bank 2 pad 4", 0, 0.0, "", ""),
                    item("Ding.wav", "Bank 2 pad 5", 0, 0.0, "", ""),
                ]));
            }
            "failed" => {
                page.set_session_open(true);
                page.set_session_title("Sending 3 sounds".into());
                page.set_session_summary(
                    "1 of 3 failed. The console's storage is too full: 90.0 MB needed, 10.0 MB free.".into(),
                );
                page.set_session_failed(true);
                page.set_session_undoable(true);
                page.set_session_items(model(vec![
                    item("Applause.wav", "Bank 2 pad 1", 4, 1.0, "", ""),
                    item(
                        "Long podcast.wav",
                        "Bank 2 pad 2",
                        5,
                        0.0,
                        "The console's storage is too full: 90.0 MB needed, 10.0 MB free.",
                        "Delete unused files (Board menu) or clear pads you no longer need, then send again.",
                    ),
                    item("Ding.wav", "Bank 2 pad 3", 4, 1.0, "", ""),
                ]));
            }
            "import" => {
                page.set_board_step(BoardStep::Importing);
                page.set_import_name("show-night.osboard".into());
                page.set_import_bank_board(true);
                page.set_import_bank(2);
                page.set_import_ready(true);
                page.set_import_summary("5 pads: 3 added, 1 replaced, 1 emptied. 4 sounds, 12.4 MB.".into());
                let row = |slot: &str, action, before: &str, after: &str| ImportRow {
                    slot: slot.into(),
                    action,
                    before: before.into(),
                    after: after.into(),
                };
                page.set_import_rows(model(vec![
                    row("Bank 3 pad 1", 0, "", "Applause (sound)"),
                    row("Bank 3 pad 2", 0, "", "Airhorn (sound)"),
                    row("Bank 3 pad 3", 1, "Old jingle (sound)", "Rimshot (sound)"),
                    row("Bank 3 pad 4", 0, "", "Robot (effects)"),
                    row("Bank 3 pad 8", 2, "Outro (sound)", ""),
                ]));
            }
            "unused" => {
                page.set_board_step(BoardStep::Unused);
                page.set_unused_status("3 of 41 files are played by no pad (18.3 MB). Tick the ones to delete: nothing is deleted before you confirm.".into());
                let row = |path: &str, size: &str, chosen| UnusedRow {
                    path: path.into(),
                    folder: "".into(),
                    size: size.into(),
                    chosen,
                };
                page.set_unused_rows(model(vec![
                    row("pads/3/old-intro.wav", "12.1 MB", true),
                    row("pads/3/Sound_3.wav", "5.6 MB", true),
                    row("pads/17/test.wav", "0.6 MB", false),
                ]));
                page.set_unused_chosen(2);
                page.set_unused_total("17.7 MB".into());
            }
            "type" => {
                page.set_confirm_index(0);
                page.set_confirm_kind(2);
                page.set_confirm_loss("The pad keeps its name and colour but loses its sound, trim and fades, play mode and gain. Undo brings them back.".into());
                page.set_confirm(PadConfirm::ChangeType);
            }
            "record" | "recording" | "recorded" => {
                let steps: &[(u64, fn(&AppWindow))] = match state {
                    "record" => &[(500, record::open)],
                    "recording" => &[(500, record::open), (900, record::begin)],
                    _ => &[(500, record::open), (900, record::begin), (3600, record::stop)],
                };
                for (wait, step) in steps.iter().copied() {
                    let weak = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_millis(wait), move || {
                        if let Some(ui) = weak.upgrade() {
                            step(&ui);
                        }
                    });
                }
            }
            "fetch" => {
                let weak = ui.as_weak();
                slint::Timer::single_shot(Duration::from_millis(500), move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.global::<PadsPage>().invoke_fetch_waveform(0);
                    }
                });
            }
            _ => {}
        }
    }
}
