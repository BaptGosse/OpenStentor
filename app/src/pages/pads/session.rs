//! Everything that goes through the console's storage from the Pads page: sounds sent in one
//! session, pads moved, copied, swapped and cleared, with the progress panel and the undo list.
//!
//! The state lives on the interface thread; commands go to the connection thread and the answers
//! come back through [`on_batch`] and [`on_board`].

use openstentor_i18n::{tr, trn};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use openstentor_device::pads::ops::{Placement, capture};
use openstentor_device::pads::{self, Grid, NewPad, PadType};
use openstentor_device::transfer::{self, Advice};
use openstentor_protocol::Node;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use super::drop_plan::{self, SOUND_EXTENSIONS};
use super::moves::{self, Payload, Plan, file_name, pad_label, pad_words};
use super::picker::{Picker, Request};
use crate::pages::pads::Sender;
use crate::transfers::{
    BatchReport, BatchRequest, BatchStatus, BatchUpdate, Item, ItemOutput, ItemState, SendItem, Stage,
};
use crate::window::At;
use crate::worker::Command;
use crate::{AppWindow, PadConfirm, PadsPage, SessionItem, ToastKind, Ui, WaitingSound};
use openstentor_device::pads::ops::PadOperation;

/// First id this page gives to what it sends, far from the ones the connection thread makes.
const FIRST_ID: u64 = 1_000_000;
const UNDO_DEPTH: usize = 20;

/// What a running transfer is, for the words around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Send,
    Operation,
    Import,
    Export,
    ListUnused,
    DeleteUnused,
    Undo,
    /// Sounds read from the console to be saved to this computer.
    Save,
}

#[derive(Clone, Debug, PartialEq)]
struct Line {
    name: String,
    target: String,
    state: i32,
    progress: f32,
    message: String,
    remedy: String,
}

impl Line {
    fn waiting(name: String, target: String) -> Line {
        Line { name, target, state: 0, progress: 0.0, message: String::new(), remedy: String::new() }
    }
}

/// A transfer that was started and not reported finished yet.
pub struct Running {
    pub id: u64,
    pub kind: Kind,
    pub title: String,
    /// Said once it is done; empty for nothing.
    pub done: String,
    /// Label of the undo that follows it.
    pub undo: String,
    lines: Vec<Line>,
    stage: Option<Stage>,
    panel: bool,
    cancelling: bool,
    /// Sounds taken from the waiting ones, with the pad each was sent to.
    sources: Vec<(i32, PathBuf)>,
}

impl Running {
    pub fn new(
        id: u64,
        kind: Kind,
        title: impl Into<String>,
        done: impl Into<String>,
        undo: impl Into<String>,
    ) -> Running {
        Running {
            id,
            kind,
            title: title.into(),
            done: done.into(),
            undo: undo.into(),
            lines: Vec::new(),
            stage: None,
            panel: matches!(kind, Kind::Send | Kind::Import | Kind::DeleteUnused),
            cancelling: false,
            sources: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    pub path: PathBuf,
    pub name: String,
    pub detail: String,
    pub problem: String,
}

struct Undo {
    label: String,
    operation: PadOperation,
}

struct State {
    tree: Option<Node>,
    undo: Vec<Undo>,
    waiting: Vec<Waiting>,
    running: Option<Running>,
    next_id: u64,
    picker: Option<Picker>,
    sender: Option<Sender>,
    /// Recordings that are on no pad, until the user says whether they are thrown away.
    doomed: Vec<PathBuf>,
    /// Sounds dropped on pads that have a sound, until the user says whether those are replaced.
    dropped: Option<DroppedSounds>,
}

/// Sounds dropped from outside, with the pad under the pointer.
struct DroppedSounds {
    sounds: Vec<PathBuf>,
    target: i32,
    others: Vec<String>,
}

impl Default for State {
    fn default() -> Self {
        State {
            tree: None,
            undo: Vec::new(),
            waiting: Vec::new(),
            running: None,
            next_id: FIRST_ID,
            picker: None,
            sender: None,
            doomed: Vec::new(),
            dropped: None,
        }
    }
}

fn with<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

pub fn next_id(at: &impl At) -> u64 {
    with(at, |s| {
        s.next_id += 1;
        s.next_id
    })
}

pub fn remember_tree(at: &impl At, tree: &Node) {
    with(at, |s| {
        if s.tree.as_ref() != Some(tree) {
            s.tree = Some(tree.clone());
        }
    });
}

pub fn tree(at: &impl At) -> Option<Node> {
    with(at, |s| s.tree.clone())
}

/// The pad grid of the console last seen; a Pro II's until a console has been seen.
pub fn grid(at: &impl At) -> Grid {
    with(at, |s| s.tree.as_ref().map_or(Grid::PRO_II, Grid::of))
}

pub fn picker(at: &impl At) -> Option<Picker> {
    with(at, |s| s.picker.clone())
}

pub fn is_busy(at: &impl At) -> bool {
    with(at, |s| s.running.is_some())
}

/// Registers what puts the pad back as it was, and tells the interface.
pub fn push_undo(ui: &AppWindow, label: &str, operation: PadOperation) {
    with(ui, |s| {
        s.undo.push(Undo { label: label.into(), operation });
        let extra = s.undo.len().saturating_sub(UNDO_DEPTH);
        s.undo.drain(..extra);
    });
    show_undo(ui);
}

/// Forgets the undo steps and the pads of the console that was connected.
pub fn forget(ui: &AppWindow) {
    with(ui, |s| {
        s.undo.clear();
        s.tree = None;
    });
    show_undo(ui);
    ui.global::<PadsPage>().set_session_undoable(false);
}

fn show_undo(ui: &AppWindow) {
    let label = with(ui, |s| s.undo.last().map(|u| u.label.clone())).unwrap_or_default();
    ui.global::<PadsPage>().set_undo_label(label.as_str().into());
}

fn toast(ui: &AppWindow, kind: ToastKind, text: &str) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn toast_undo(ui: &AppWindow, text: &str) {
    crate::pages::notify_action(
        ui,
        crate::pages::ToastOwner::Pads,
        ToastKind::Success,
        text,
        &crate::pages::undo_action(),
    );
}

fn update_rows<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    if let Some(model) = current.as_any().downcast_ref::<VecModel<T>>()
        && model.row_count() == rows.len()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if model.row_data(i).as_ref() != Some(&row) {
                model.set_row_data(i, row);
            }
        }
        return None;
    }
    Some(ModelRc::from(Rc::new(VecModel::from(rows))))
}

fn show_waiting(ui: &AppWindow) {
    let rows: Vec<WaitingSound> = with(ui, |s| {
        s.waiting
            .iter()
            .map(|w| WaitingSound {
                path: w.path.to_string_lossy().as_ref().into(),
                name: w.name.as_str().into(),
                detail: w.detail.as_str().into(),
                problem: w.problem.as_str().into(),
            })
            .collect()
    });
    let page = ui.global::<PadsPage>();
    if let Some(model) = update_rows(page.get_waiting(), rows) {
        page.set_waiting(model);
    }
}

fn describe(path: &Path) -> Waiting {
    let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| file_name(path));
    let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let (detail, problem) = match std::fs::metadata(path) {
        Ok(m) if m.is_file() => {
            let problem = if SOUND_EXTENSIONS.contains(&extension.as_str()) {
                String::new()
            } else {
                tr!("Not an audio file")
            };
            (format!("{}, {}", extension.to_uppercase(), transfer::size_text(m.len())), problem)
        }
        Ok(_) => (String::new(), tr!("Not a file")),
        Err(_) => (String::new(), tr!("Cannot be read")),
    };
    Waiting { path: path.to_path_buf(), name, detail, problem }
}

/// Puts sound files among the waiting ones; a file already waiting is not added twice.
pub fn add_waiting(ui: &AppWindow, paths: Vec<PathBuf>) {
    let added = with(ui, |s| {
        let mut added = 0;
        for path in paths {
            if !s.waiting.iter().any(|w| w.path == path) {
                s.waiting.push(describe(&path));
                added += 1;
            }
        }
        added
    });
    show_waiting(ui);
    if added == 0 {
        toast(ui, ToastKind::Info, &tr!("These sounds are already waiting."));
    }
}

fn waiting_paths(at: &impl At) -> Vec<PathBuf> {
    with(at, |s| s.waiting.iter().filter(|w| w.problem.is_empty()).map(|w| w.path.clone()).collect())
}

/// The advice for a failure that was not made with one, read from the English words of its message.
fn advice_from_words(why: &str) -> Option<Advice> {
    let why = why.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| why.contains(w));
    if has(&["too full", "no space", "free space"]) {
        Some(Advice::FreeSpace)
    } else if has(&["did not appear", "storage did not", "volume"]) {
        Some(Advice::CheckCable)
    } else if has(&["ffmpeg", "not installed"]) {
        Some(Advice::InstallConverter)
    } else if has(&["could not be converted", "conversion"]) {
        Some(Advice::ConvertFirst)
    } else if has(&["verified", "does not match", "damaged"]) {
        Some(Advice::SendAgain)
    } else if has(&["no such file", "cannot read", "was not found", "cannot open"]) {
        Some(Advice::FileMoved)
    } else if has(&["not a sound pad", "same pad", "not empty"]) {
        Some(Advice::ChooseAnotherPad)
    } else if has(&["is recording", "message of the console was lost"]) {
        Some(Advice::TryAgain)
    } else if has(&["another transfer", "another sound"]) {
        Some(Advice::WaitForTransfer)
    } else {
        None
    }
}

/// A short remedy for a failure the console or the files can cause. The failure carries its advice
/// as a code, so that it does not depend on the language of its message.
pub fn remedy(why: &str) -> String {
    match crate::transfers::advice_for(why).or_else(|| advice_from_words(why)) {
        Some(Advice::FreeSpace) => {
            tr!("Delete unused files (Board menu) or clear pads you no longer need, then send again.")
        }
        Some(Advice::CheckCable) => {
            tr!("Check the USB cable and that the console is connected directly, then try again.")
        }
        Some(Advice::InstallConverter) => {
            tr!("Install ffmpeg (Fedora: sudo dnf install ffmpeg-free), then try again.")
        }
        Some(Advice::ConvertFirst) => {
            tr!("Export the sound as a WAV or MP3 file from an audio editor, then add it again.")
        }
        Some(Advice::SendAgain) => {
            tr!("Send it again. If it fails again, check the USB connection of the console.")
        }
        Some(Advice::FileMoved) => tr!("The file was moved or deleted. Add it again from where it is now."),
        Some(Advice::ChooseAnotherPad) => tr!("Choose an empty pad or a sound pad."),
        Some(Advice::TryAgain) => tr!("Then try again."),
        Some(Advice::WaitForTransfer) => tr!("Wait for the current transfer to end, then try again."),
        None => tr!("Try again. If it keeps failing, run the diagnostics from the Console page."),
    }
}

fn stage_text(running: &Running) -> String {
    if running.cancelling {
        return tr!("Cancelling after the sound being copied…");
    }
    let total = running.lines.len();
    let current = running.lines.iter().position(|l| !matches!(l.state, 4..=6)).map_or(total, |i| i + 1);
    match running.stage {
        None | Some(Stage::Preparing) => tr!("Preparing…"),
        Some(Stage::Entering) => tr!("Putting the console in transfer mode. Its controls pause."),
        Some(Stage::Waiting) => tr!("Waiting for the console's storage to appear…"),
        Some(Stage::Copying) if total > 1 => {
            tr!("Copying sound {current} of {total}…", current = current.min(total), total = total)
        }
        Some(Stage::Copying) => tr!("Copying…"),
        Some(Stage::Leaving) => tr!("Giving the console back…"),
        Some(Stage::Done) => tr!("Done."),
        Some(Stage::Failed) => tr!("Failed."),
        Some(Stage::Cancelled) => tr!("Cancelled."),
    }
}

fn progress_of(running: &Running) -> f32 {
    if running.lines.is_empty() {
        return 0.0;
    }
    let sum: f32 = running
        .lines
        .iter()
        .map(|l| match l.state {
            4..=6 => 1.0,
            2 => l.progress.clamp(0.0, 1.0),
            3 => 1.0,
            _ => 0.0,
        })
        .sum();
    sum / running.lines.len() as f32
}

fn show_running(ui: &AppWindow) {
    let page = ui.global::<PadsPage>();
    let snapshot = with(ui, |s| {
        s.running.as_ref().map(|r| {
            (
                r.panel,
                r.title.clone(),
                stage_text(r),
                progress_of(r),
                r.lines
                    .iter()
                    .map(|l| SessionItem {
                        name: l.name.as_str().into(),
                        target: l.target.as_str().into(),
                        state: l.state,
                        progress: l.progress,
                        message: l.message.as_str().into(),
                        remedy: l.remedy.as_str().into(),
                    })
                    .collect::<Vec<_>>(),
            )
        })
    });
    let Some((panel, title, stage, progress, items)) = snapshot else { return };
    page.set_session_active(true);
    page.set_transfer_busy(true);
    if panel {
        page.set_session_open(true);
        page.set_session_failed(false);
        page.set_session_undoable(false);
        page.set_session_title(title.as_str().into());
        page.set_session_stage(stage.as_str().into());
        page.set_session_progress(progress);
        if let Some(model) = update_rows(page.get_session_items(), items) {
            page.set_session_items(model);
        }
    }
}

/// Starts `running` and sends `command`. Refused when another transfer is under way.
pub fn start(
    ui: &AppWindow,
    send: &Sender,
    mut running: Running,
    lines: Vec<(String, String)>,
    command: Command,
) -> bool {
    if is_busy(ui) {
        toast(
            ui,
            ToastKind::Warning,
            &tr!("Another transfer is running. Wait for it to end, then try again."),
        );
        return false;
    }
    running.lines = lines.into_iter().map(|(name, target)| Line::waiting(name, target)).collect();
    with(ui, |s| s.running = Some(running));
    show_running(ui);
    send(command);
    true
}

fn send_items(at: &impl At, sends: &[(i32, PathBuf)]) -> (Vec<Item>, Vec<(String, String)>) {
    let items = sends.iter().map(|(pad, path)| Item::Send(SendItem::new(*pad, path.clone(), ""))).collect();
    let grid = grid(at);
    let lines = sends.iter().map(|(pad, path)| (file_name(path), pad_label(grid, *pad))).collect();
    (items, lines)
}

/// Sends sound files to pads, in one session. False when it did not start.
pub fn begin_send(ui: &AppWindow, send: &Sender, sends: Vec<(i32, PathBuf)>, from_tray: bool) -> bool {
    if sends.is_empty() {
        return false;
    }
    let count = sends.len();
    let first = sends.first().map(|(p, _)| *p).unwrap_or_default();
    let title = if count == 1 {
        tr!("Sending a sound to {pad}", pad = pad_words(grid(ui), first))
    } else {
        trn!("Sending {n} sound", "Sending {n} sounds", count)
    };
    let done = if count == 1 {
        tr!("Sound sent to {pad}", pad = pad_words(grid(ui), first))
    } else {
        trn!("{n} sound sent", "{n} sounds sent", count)
    };
    let id = next_id(ui);
    let mut running = Running::new(
        id,
        Kind::Send,
        title,
        done,
        if count == 1 { tr!("Undo sending") } else { tr!("Undo sending the sounds") },
    );
    running.sources = sends.clone();
    let (items, lines) = send_items(ui, &sends);
    let started = start(ui, send, running, lines, Command::Batch(BatchRequest::new(id, items)));
    if started && from_tray {
        with(ui, |s| s.waiting.retain(|w| !sends.iter().any(|(_, p)| *p == w.path)));
        show_waiting(ui);
    }
    started
}

/// Runs a plan made by [`moves`].
pub fn run_plan(ui: &AppWindow, send: &Sender, plan: Plan) {
    match plan {
        Plan::Send { sends, from_tray } => {
            begin_send(ui, send, sends, from_tray);
        }
        Plan::Operation { operation, done, undo } => {
            let id = next_id(ui);
            let running = Running::new(id, Kind::Operation, done.clone(), done, &undo);
            let lines = Vec::new();
            start(ui, send, running, lines, Command::PadOperation { id, operation });
        }
    }
}

fn say_error(ui: &AppWindow, why: &str) {
    toast(ui, ToastKind::Error, why);
}

pub fn drop_on_pad(ui: &AppWindow, send: &Sender, text: &str, target: i32, copy: bool) {
    let (Some(payload), Some(tree)) = (Payload::parse(text), tree(ui)) else { return };
    let waiting = waiting_paths(ui);
    match moves::on_pad(&tree, &payload, target, copy, &waiting) {
        Ok(Some(plan)) => run_plan(ui, send, plan),
        Ok(None) => {}
        Err(why) => say_error(ui, &why),
    }
}

/// Files dropped from outside the application on pad `target`. They are put in name order and fill
/// the pads of the bank from `target` on, one each. A pad that has a sound is skipped; when some
/// lie in the way the user is asked whether they are replaced, unless `replace` (Ctrl held).
pub fn drop_files(ui: &AppWindow, send: &Sender, files: Vec<PathBuf>, target: i32, replace: bool) {
    let Some(tree) = tree(ui) else { return };
    let (mut sounds, others) = drop_plan::split_audio(files);
    if sounds.is_empty() {
        if let Some(text) = drop_plan::left_out(&others, 0) {
            toast(ui, ToastKind::Warning, &text);
        }
        return;
    }
    if let Err(why) = moves::accepts_sound(&tree, target) {
        return say_error(ui, &why);
    }
    drop_plan::sort_by_name(&mut sounds);
    let slots = drop_plan::slots_from(&tree, target);
    let count = drop_plan::sounds_in_the_way(&slots, &sounds);
    if !replace && count > 0 {
        with(ui, |s| s.dropped = Some(DroppedSounds { sounds, target, others }));
        let page = ui.global::<PadsPage>();
        page.set_confirm_kind(i32::try_from(count).unwrap_or(i32::MAX));
        page.set_confirm(PadConfirm::ReplaceDrop);
        return;
    }
    send_dropped(ui, send, &tree, sounds, target, replace, &others);
}

/// A drop of files from outside that no pad took: it starts at pad `target`, with the usual question.
pub fn drop_unplaced(ui: &AppWindow, files: Vec<PathBuf>, target: i32) {
    let Some(send) = with(ui, |s| s.sender.clone()) else { return };
    drop_files(ui, &send, files, target, false);
}

/// The answer to "Replace the pads that have a sound?": true replaces them, false fills the free pads.
pub fn answer_drop(ui: &AppWindow, send: &Sender, replace: bool) {
    let Some(dropped) = with(ui, |s| s.dropped.take()) else { return };
    let Some(tree) = tree(ui) else { return };
    send_dropped(ui, send, &tree, dropped.sounds, dropped.target, replace, &dropped.others);
}

fn send_dropped(
    ui: &AppWindow,
    send: &Sender,
    tree: &Node,
    sounds: Vec<PathBuf>,
    target: i32,
    replace: bool,
    others: &[String],
) {
    let layout = drop_plan::lay_out(&drop_plan::slots_from(tree, target), &sounds, replace);
    let note = drop_plan::left_out(others, layout.left_over);
    if layout.sends.is_empty() {
        let text = note.unwrap_or_else(|| tr!("There is no free pad from here to the end of the bank."));
        return toast(ui, ToastKind::Warning, &text);
    }
    if begin_send(ui, send, layout.sends, false)
        && let Some(text) = note
    {
        toast(ui, ToastKind::Warning, &text);
    }
}

pub fn drop_on_bank(ui: &AppWindow, send: &Sender, text: &str, bank: i32, copy: bool) {
    let (Some(Payload::Pad(from)), Some(tree), Ok(bank)) =
        (Payload::parse(text), tree(ui), usize::try_from(bank))
    else {
        return;
    };
    match moves::pad_on_bank(&tree, from, bank, copy) {
        Ok(Some(plan)) => run_plan(ui, send, plan),
        Ok(None) => {}
        Err(why) => say_error(ui, &why),
    }
}

pub fn send_waiting(ui: &AppWindow, send: &Sender, bank: i32) {
    let (Some(tree), Ok(bank)) = (tree(ui), usize::try_from(bank)) else { return };
    match moves::tray_to_bank(&tree, bank, &waiting_paths(ui)) {
        Ok(plan) => run_plan(ui, send, plan),
        Err(why) => say_error(ui, &why),
    }
}

pub fn clear_pad(ui: &AppWindow, send: &Sender, index: i32) {
    let words = pad_words(grid(ui), index);
    let id = next_id(ui);
    let running = Running::new(
        id,
        Kind::Operation,
        tr!("Clearing {words}", words = words),
        tr!("Cleared {words}", words = words),
        tr!("Undo clear"),
    );
    start(
        ui,
        send,
        running,
        Vec::new(),
        Command::PadOperation { id, operation: PadOperation::Clear { index } },
    );
}

pub fn duplicate_pad(ui: &AppWindow, send: &Sender, from: i32) {
    let words = pad_words(grid(ui), from);
    let id = next_id(ui);
    let running = Running::new(
        id,
        Kind::Operation,
        tr!("Duplicating {words}", words = words),
        tr!("Duplicated {words}", words = words),
        tr!("Undo duplicate"),
    );
    start(
        ui,
        send,
        running,
        Vec::new(),
        Command::PadOperation { id, operation: PadOperation::Duplicate { from, to: None } },
    );
}

pub fn move_to_bank(ui: &AppWindow, send: &Sender, pad: i32, bank: i32, copy: bool) {
    drop_on_bank(ui, send, &Payload::Pad(pad).text(), bank, copy);
}

/// Puts back what the last undoable action changed.
pub fn undo(ui: &AppWindow, send: &Sender) {
    if is_busy(ui) {
        toast(ui, ToastKind::Warning, &tr!("Wait for the current transfer to end before undoing."));
        return;
    }
    let Some(entry) = with(ui, |s| s.undo.pop()) else { return };
    show_undo(ui);
    let id = next_id(ui);
    let running = Running::new(id, Kind::Undo, tr!("{label}…", label = entry.label), tr!("Undone."), "");
    start(ui, send, running, Vec::new(), Command::PadOperation { id, operation: entry.operation });
}

/// Asks for sound files, then puts them among the waiting ones.
pub fn ask_sounds(ui: &AppWindow) {
    let Some(picker) = picker(ui) else { return no_dialog(ui) };
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let paths = picker.ask(&Request::Sounds);
        if paths.is_empty() {
            return;
        }
        let _ = weak.upgrade_in_event_loop(move |ui| {
            add_waiting(&ui, paths);
        });
    });
}

/// Asks for one sound and sends it to `pad`.
pub fn ask_sound_for(ui: &AppWindow, send: &Sender, pad: i32) {
    let Some(picker) = picker(ui) else { return no_dialog(ui) };
    let (weak, send) = (ui.as_weak(), send.clone());
    std::thread::spawn(move || {
        let Some(path) = picker.pick() else { return };
        let _ = weak.upgrade_in_event_loop(move |ui| {
            begin_send(&ui, &send, vec![(pad, path)], false);
        });
    });
}

pub fn no_dialog(ui: &AppWindow) {
    toast(
        ui,
        ToastKind::Warning,
        &tr!("No file dialog is installed. Install zenity (Fedora: sudo dnf install zenity) and try again."),
    );
}

fn first_failure(report: &BatchReport) -> Option<String> {
    report.items.iter().find_map(|i| match &i.state {
        ItemState::Failed(why) => Some(why.clone()),
        _ => None,
    })
}

fn failed_count(report: &BatchReport) -> usize {
    report.items.iter().filter(|i| matches!(i.state, ItemState::Failed(_))).count()
}

fn line_state(state: &ItemState) -> (i32, String) {
    match state {
        ItemState::Pending => (0, String::new()),
        ItemState::Preparing => (1, String::new()),
        ItemState::Copying => (2, String::new()),
        ItemState::Verifying => (3, String::new()),
        ItemState::Done => (4, String::new()),
        ItemState::Failed(why) => (5, why.clone()),
        ItemState::Cancelled => (6, String::new()),
    }
}

fn apply_item(line: &mut Line, state: &ItemState) {
    let (code, message) = line_state(state);
    line.state = code;
    if code == 5 {
        line.remedy = remedy(&message);
        line.message = message;
    }
}

/// Progress of a batch the connection thread reports.
pub fn on_batch(ui: &AppWindow, update: BatchUpdate) {
    match update {
        BatchUpdate::Stage { id, stage } => {
            with(ui, |s| {
                if let Some(r) = s.running.as_mut().filter(|r| r.id == id) {
                    r.stage = Some(stage);
                    r.panel |= matches!(r.kind, Kind::Operation | Kind::Export | Kind::Save);
                }
            });
            show_running(ui);
        }
        BatchUpdate::Item { id, index, total, state } => {
            with(ui, |s| {
                if let Some(r) = s.running.as_mut().filter(|r| r.id == id) {
                    while r.lines.len() < total {
                        let n = r.lines.len() + 1;
                        r.lines.push(Line::waiting(tr!("Sound {n}", n = n), String::new()));
                    }
                    if let Some(line) = r.lines.get_mut(index) {
                        apply_item(line, &state);
                    }
                }
            });
            show_running(ui);
        }
        BatchUpdate::Progress { id, index, done, total } => {
            with(ui, |s| {
                if let Some(line) =
                    s.running.as_mut().filter(|r| r.id == id).and_then(|r| r.lines.get_mut(index))
                {
                    line.progress =
                        if total == 0 { 0.0 } else { (done as f32 / total as f32).clamp(0.0, 1.0) };
                    line.state = 2;
                }
            });
            show_running(ui);
        }
        BatchUpdate::Finished(report) => finish(ui, report),
    }
}

/// The waveform of the pad shown is looked for again: its sound may have been read from the console.
pub fn refresh_waveform(ui: &AppWindow) {
    let pad = ui.global::<PadsPage>().get_wave_pad();
    if pad >= 0 {
        reset_waveform_of(ui, pad);
    }
}

fn reset_waveform_of(ui: &AppWindow, pad: i32) {
    let page = ui.global::<PadsPage>();
    if page.get_wave_pad() != pad {
        return;
    }
    page.set_wave_file(SharedString::new());
    page.set_wave_state(super::super::trim::WAVE_UNKNOWN);
    let file = usize::try_from(pad)
        .ok()
        .and_then(|i| page.get_pads().row_data(i))
        .map(|row| row.file_path)
        .unwrap_or_default();
    page.invoke_inspect(pad, file);
}

fn finish(ui: &AppWindow, report: BatchReport) {
    let Some(mut running) = with(ui, |s| s.running.take_if(|r| r.id == report.id)) else {
        return;
    };
    let page = ui.global::<PadsPage>();
    page.set_session_active(false);
    page.set_transfer_busy(false);
    for (line, item) in running.lines.iter_mut().zip(&report.items) {
        apply_item(line, &item.state);
        if matches!(item.state, ItemState::Done) {
            line.progress = 1.0;
            if let ItemOutput::Placed { reused: true, .. } = item.output {
                line.message = tr!("Already there");
            }
        }
    }
    if let (Kind::Send, BatchStatus::Failed(why)) = (running.kind, &report.status) {
        for line in running.lines.iter_mut().skip(report.items.len()) {
            apply_item(line, &ItemState::Failed(why.clone()));
        }
    }
    let failed = failed_count(&report);
    let total = running.lines.len().max(report.items.len());
    let undoable = report.inverse.is_some() && !report.applied.is_empty() && running.kind != Kind::Undo;
    if undoable && let Some(inverse) = report.inverse.clone() {
        push_undo(ui, &running.undo, inverse);
    }
    for pad in &report.applied {
        reset_waveform_of(ui, *pad);
    }
    if running.kind == Kind::Send {
        settle_sources(ui, &running, &report);
    }
    let summary = match &report.status {
        BatchStatus::Done => running.done.clone(),
        BatchStatus::Cancelled => {
            tr!(
                "Cancelled. {done} of {total} done.",
                done = running.lines.iter().filter(|l| l.state == 4).count(),
                total = total
            )
        }
        BatchStatus::Failed(why) if total > 1 && failed > 0 => {
            tr!("{failed} of {total} failed. {why}", failed = failed, total = total, why = why)
        }
        BatchStatus::Failed(why) => why.clone(),
    };
    let failure_text = match &report.status {
        BatchStatus::Failed(why) => {
            let why = first_failure(&report).unwrap_or_else(|| why.clone());
            Some(format!("{} {}", sentence(&why), remedy(&why)))
        }
        _ => None,
    };
    if matches!(running.kind, Kind::Export | Kind::Save) {
        page.set_session_open(false);
    } else if running.panel {
        page.set_session_open(true);
        page.set_session_progress(1.0);
        page.set_session_title(running.title.as_str().into());
        page.set_session_stage(SharedString::new());
        page.set_session_failed(matches!(report.status, BatchStatus::Failed(_)));
        page.set_session_summary(summary.as_str().into());
        page.set_session_undoable(undoable);
        let items: Vec<SessionItem> = running
            .lines
            .iter()
            .map(|l| SessionItem {
                name: l.name.as_str().into(),
                target: l.target.as_str().into(),
                state: l.state,
                progress: l.progress,
                message: l.message.as_str().into(),
                remedy: l.remedy.as_str().into(),
            })
            .collect();
        if let Some(model) = update_rows(page.get_session_items(), items) {
            page.set_session_items(model);
        }
    }
    match (&report.status, running.kind) {
        (_, Kind::ListUnused) => super::boards::unused_listed(ui, &report),
        (_, Kind::Export) => {
            if !matches!(report.status, BatchStatus::Done) {
                toast(
                    ui,
                    ToastKind::Error,
                    &failure_text.unwrap_or_else(|| tr!("The export did not finish.")),
                );
            }
        }
        (BatchStatus::Done, Kind::Save) => {}
        (BatchStatus::Cancelled, Kind::Save) => {
            toast(ui, ToastKind::Info, &tr!("Cancelled. Nothing was saved."))
        }
        (BatchStatus::Failed(_), Kind::Save) => {
            toast(ui, ToastKind::Error, &failure_text.unwrap_or_else(|| tr!("The sounds were not saved.")));
        }
        (BatchStatus::Done, Kind::DeleteUnused) => super::boards::unused_deleted(ui, &report),
        (BatchStatus::Done, _) if undoable => toast_undo(ui, &summary),
        (BatchStatus::Done, _) => toast(ui, ToastKind::Success, &summary),
        (BatchStatus::Cancelled, _) => toast(ui, ToastKind::Info, &summary),
        (BatchStatus::Failed(_), _) => {
            let mut text = failure_text.unwrap_or_default();
            if undoable {
                text = tr!(
                    "{text} {count} of {total} done.",
                    text = text,
                    count = report.applied.len(),
                    total = total
                );
            }
            toast(ui, ToastKind::Error, &text);
        }
    }
}

/// Puts every sound that did not reach its pad back among the waiting ones, however the transfer
/// ended: only an item reported done has reached it. A recording that did stops waiting.
fn settle_sources(ui: &AppWindow, running: &Running, report: &BatchReport) {
    let (mut back, mut settled): (Vec<Waiting>, Vec<&PathBuf>) = (Vec::new(), Vec::new());
    for (i, ((_, path), line)) in running.sources.iter().zip(&running.lines).enumerate() {
        if report.items.get(i).is_some_and(|item| item.state == ItemState::Done) {
            if super::record::reached(path) {
                settled.push(path);
            }
            continue;
        }
        let mut w = describe(path);
        if w.problem.is_empty() {
            w.detail = if line.state == 5 { tr!("Failed, send it again") } else { tr!("Not sent") };
        }
        settled.push(path);
        back.push(w);
    }
    with(ui, |s| {
        s.waiting.retain(|w| !settled.contains(&&w.path));
        s.waiting.extend(back);
    });
    show_waiting(ui);
}

fn sentence(why: &str) -> String {
    let why = why.trim().trim_end_matches('.');
    let mut chars = why.chars();
    let text =
        chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default();
    format!("{text}.")
}

/// The pad `index` with everything the type change takes, captured for the undo.
pub fn placement_of(at: &impl At, index: i32) -> Option<Placement> {
    let tree = tree(at)?;
    capture(&tree, index).map(|content| Placement { index, content: Some(content) })
}

/// What the user is told before a pad of this type becomes another: `None` when nothing is lost.
pub fn loss_of(at: &impl At, index: i32) -> Option<String> {
    let tree = tree(at)?;
    let pad = pads::find_pad(&tree, index)?;
    (!matches!(pad.kind, PadType::Empty))
        .then(|| super::options::loss_text(pad.kind, !pad.file_path.is_empty()))
}

/// Frees the slot of a transfer whose end is not reported by a batch.
pub fn release(ui: &AppWindow, id: u64) {
    if with(ui, |s| s.running.take_if(|r| r.id == id)).is_some() {
        let page = ui.global::<PadsPage>();
        page.set_session_active(false);
        page.set_transfer_busy(false);
    }
}

pub fn set_sender(at: &impl At, sender: Sender) {
    with(at, |s| s.sender = Some(sender));
}

/// Makes a pad that has a sound into another one as an operation, which keeps a copy of the sound on
/// this computer first. False when the pad has no sound to keep.
pub fn replace_sound_pad(ui: &AppWindow, new: NewPad) -> bool {
    let has_sound =
        placement_of(ui, new.index).and_then(|p| p.content).is_some_and(|content| !content.files.is_empty());
    let Some(send) = with(ui, |s| s.sender.clone()).filter(|_| has_sound) else { return false };
    let words = pad_words(grid(ui), new.index);
    let id = next_id(ui);
    let running = Running::new(
        id,
        Kind::Operation,
        tr!("Changing the type of {words}", words = words),
        tr!("Changed the type of {words}", words = words),
        tr!("Undo type change"),
    );
    start(ui, &send, running, Vec::new(), Command::PadOperation { id, operation: PadOperation::Make(new) });
    true
}

pub fn set_picker(at: &impl At, picker: Option<Picker>) {
    with(at, |s| s.picker = picker);
}

pub fn forget_sound(ui: &AppWindow, index: usize) {
    let path = with(ui, |s| s.waiting.get(index).map(|w| w.path.clone()));
    leave_out(ui, path.into_iter().collect());
}

pub fn forget_all(ui: &AppWindow) {
    let paths = with(ui, |s| s.waiting.iter().map(|w| w.path.clone()).collect());
    leave_out(ui, paths);
}

/// Takes sounds off the waiting ones. A recording that is on no pad exists nowhere else: the page asks
/// before it goes.
fn leave_out(ui: &AppWindow, paths: Vec<PathBuf>) {
    let (unsent, others): (Vec<PathBuf>, Vec<PathBuf>) =
        paths.into_iter().partition(|path| super::record::is_unsent(path));
    let count = i32::try_from(unsent.len()).unwrap_or(i32::MAX);
    with(ui, |s| {
        s.waiting.retain(|w| !others.contains(&w.path));
        s.doomed = unsent;
    });
    show_waiting(ui);
    if count > 0 {
        let page = ui.global::<PadsPage>();
        page.set_record_thrown(count);
        page.set_record_confirm(3);
    }
}

/// The user agreed to throw the recordings away. The one that is being sent only leaves the waiting
/// sounds: the transfer needs its file, and puts it back when it fails.
pub fn throw_away(ui: &AppWindow) {
    let gone: Vec<PathBuf> = with(ui, |s| {
        let mut doomed = std::mem::take(&mut s.doomed);
        s.waiting.retain(|w| !doomed.contains(&w.path));
        if let Some(running) = &s.running {
            doomed.retain(|path| !running.sources.iter().any(|(_, sent)| sent == path));
        }
        doomed
    });
    for path in &gone {
        super::record::throw_away(path);
    }
    show_waiting(ui);
}

pub fn cancel(ui: &AppWindow, send: &Sender) {
    let sent = with(ui, |s| {
        s.running.as_mut().map(|r| {
            r.cancelling = true;
        })
    });
    if sent.is_some() {
        send(Command::CancelTransfer);
        show_running(ui);
    }
}

pub fn close_panel(ui: &AppWindow) {
    let page = ui.global::<PadsPage>();
    if !page.get_session_active() {
        page.set_session_open(false);
    }
}

/// `Undo` on the message that offers it.
pub fn toast_action(ui: &AppWindow, send: &Sender) {
    let action = ui.global::<Ui>().get_toast_action();
    if action.as_str() == crate::pages::undo_action() {
        undo(ui, send);
    } else if action.as_str() == super::save::open_folder_action() {
        super::save::open_folder(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_failure_gets_a_remedy() {
        assert!(
            remedy("the console's storage is too full: 90 MB needed, 10 MB free").contains("Delete unused")
        );
        assert!(remedy("the console's storage did not appear on this computer").contains("USB"));
        assert!(remedy("ffmpeg is not installed").contains("ffmpeg"));
        assert!(remedy("no such file").contains("moved"));
        assert_eq!(remedy(&crate::transfers::recording()), "Then try again.");
        assert!(remedy("something unforeseen").contains("Try again"));
    }

    #[test]
    fn sentences_start_with_a_capital_and_end_with_a_stop() {
        assert_eq!(sentence("the file could not be converted"), "The file could not be converted.");
        assert_eq!(sentence("already done."), "Already done.");
    }

    #[test]
    fn files_that_are_not_sounds_are_flagged() {
        let dir = std::env::temp_dir();
        let w = describe(&dir.join("definitely-missing-file.wav"));
        assert_eq!(w.problem, "Cannot be read");
        assert_eq!(describe(&dir).problem, "Not a file");
    }

    #[test]
    fn progress_counts_finished_sounds_and_the_one_being_copied() {
        let mut r = Running::new(1, Kind::Send, "t", "d", "u");
        r.lines = vec![
            Line { state: 4, ..Line::waiting("a".into(), String::new()) },
            Line { state: 2, progress: 0.5, ..Line::waiting("b".into(), String::new()) },
            Line::waiting("c".into(), String::new()),
            Line::waiting("d".into(), String::new()),
        ];
        assert!((progress_of(&r) - 0.375).abs() < 1e-6);
        r.stage = Some(Stage::Copying);
        assert_eq!(stage_text(&r), "Copying sound 2 of 4…");
        r.cancelling = true;
        assert!(stage_text(&r).starts_with("Cancelling"));
    }
}
