//! Taking a bank or the whole board to another computer, and the files of the console that no
//! pad plays.

use openstentor_i18n::{tr, trn};
use std::path::{Path, PathBuf};

use openstentor_device::pads;
use openstentor_device::transfer::{self, ConsoleFile};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use super::moves::{file_name, pad_label};
use super::picker::Request;
use super::session::{self, Kind, Running};
use crate::board::{self, BoardUpdate, ImportOptions, ImportPreview, Scope, SlotAction};
use crate::pages::pads::Sender;
use crate::transfers::{BatchReport, BatchStatus, ItemOutput, delete_unused_request, list_unused_request};
use crate::window::At;
use crate::worker::Command;
use crate::{AppWindow, BoardStep, ImportRow, PadsPage, ToastKind, Ui, UnderTest, UnusedRow};

struct Import {
    path: PathBuf,
    id: u64,
}

#[derive(Default)]
struct State {
    import: Option<Import>,
    unused: Vec<(ConsoleFile, bool)>,
}

fn with<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

fn toast(ui: &AppWindow, kind: ToastKind, text: &str) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn rows<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(std::rc::Rc::new(VecModel::from(rows)))
}

/// Asks where to write the board file, then exports `all` or the shown bank.
pub fn export(ui: &AppWindow, send: &Sender, all: bool) {
    let Some(picker) = session::picker(ui) else { return session::no_dialog(ui) };
    let bank = usize::try_from(ui.global::<PadsPage>().get_bank()).unwrap_or(0);
    let name = if all { "board.osboard".to_string() } else { format!("bank-{}.osboard", bank + 1) };
    let (weak, send) = (ui.as_weak(), send.clone());
    std::thread::spawn(move || {
        let Some(mut destination) = picker.ask(&Request::SaveBoard { name }).into_iter().next() else {
            return;
        };
        if destination.extension().is_none_or(|e| e != board::EXTENSION) {
            destination.set_extension(board::EXTENSION);
        }
        let _ = weak.upgrade_in_event_loop(move |ui| {
            let scope = if all { Scope::All } else { Scope::Bank { bank } };
            let id = session::next_id(&ui);
            let title = if all {
                tr!("Exporting the whole board")
            } else {
                tr!("Exporting bank {number}", number = bank + 1)
            };
            let running = Running::new(id, Kind::Export, title, "", "");
            session::start(&ui, &send, running, Vec::new(), Command::ExportBoard { id, scope, destination });
        });
    });
}

/// Asks for a board file, reads what it holds and asks the console what importing it would change.
pub fn import(ui: &AppWindow, send: &Sender) {
    let Some(picker) = session::picker(ui) else { return session::no_dialog(ui) };
    let (weak, send) = (ui.as_weak(), send.clone());
    std::thread::spawn(move || {
        let Some(path) = picker.ask(&Request::OpenBoard).into_iter().next() else { return };
        let _ = weak.upgrade_in_event_loop(move |ui| {
            open_import(&ui, &send, path);
        });
    });
}

pub fn open_import(ui: &AppWindow, send: &Sender, path: PathBuf) {
    let page = ui.global::<PadsPage>();
    page.set_import_name(file_name(&path).as_str().into());
    page.set_import_rows(rows(Vec::new()));
    page.set_import_ready(false);
    page.set_import_summary(SharedString::new());
    page.set_import_error(SharedString::new());
    page.set_import_clear_missing(true);
    page.set_board_step(BoardStep::Importing);
    match board::read(&path) {
        Err(e) => page.set_import_error(format!("{e}").as_str().into()),
        Ok(b) => {
            let bank_board = matches!(b.scope(), Scope::Bank { .. });
            page.set_import_bank_board(bank_board);
            let own = match b.scope() {
                Scope::Bank { bank } => bank as i32,
                Scope::All => 0,
            };
            page.set_import_bank(if page.get_bank() >= 0 { page.get_bank() } else { own });
            with(ui, |s| s.import = Some(Import { path, id: 0 }));
            ask_preview(ui, send);
        }
    }
}

fn options(ui: &AppWindow) -> ImportOptions {
    let page = ui.global::<PadsPage>();
    ImportOptions {
        target_bank: page
            .get_import_bank_board()
            .then(|| usize::try_from(page.get_import_bank()).unwrap_or(0)),
        only: None,
        clear_missing: page.get_import_clear_missing(),
    }
}

fn ask_preview(ui: &AppWindow, send: &Sender) {
    let id = session::next_id(ui);
    let Some(path) = with(ui, |s| {
        s.import.as_mut().map(|i| {
            i.id = id;
            i.path.clone()
        })
    }) else {
        return;
    };
    ui.global::<PadsPage>().set_import_ready(false);
    send(Command::PreviewBoard { id, path, options: options(ui) });
}

pub fn options_changed(ui: &AppWindow, send: &Sender) {
    ask_preview(ui, send);
}

pub fn confirm(ui: &AppWindow, send: &Sender) {
    if !ui.global::<UnderTest>().get_board_import() {
        return;
    }
    let Some(path) = with(ui, |s| s.import.as_ref().map(|i| i.path.clone())) else { return };
    let page = ui.global::<PadsPage>();
    let id = session::next_id(ui);
    let name = page.get_import_name().to_string();
    let running = Running::new(
        id,
        Kind::Import,
        tr!("Importing {name}", name = name),
        tr!("Board imported"),
        tr!("Undo import"),
    );
    if session::start(ui, send, running, Vec::new(), Command::ImportBoard { id, path, options: options(ui) })
    {
        page.set_board_step(BoardStep::None);
        with(ui, |s| s.import = None);
    }
}

pub fn cancel_import(ui: &AppWindow) {
    ui.global::<PadsPage>().set_board_step(BoardStep::None);
    with(ui, |s| s.import = None);
}

fn summary_of(name: &str, kind: pads::PadType) -> String {
    let label = match kind {
        pads::PadType::Sound => "sound",
        pads::PadType::Effect => "effects",
        pads::PadType::Mixer => "mixer",
        pads::PadType::Trigger => "MIDI trigger",
        pads::PadType::Video => "sync",
        pads::PadType::Other(_) => "other",
        pads::PadType::Empty => "empty",
    };
    if name.is_empty() { tr!("Untitled ({label})", label = label) } else { format!("{name} ({label})") }
}

fn preview_rows(at: &impl At, preview: &ImportPreview) -> Vec<ImportRow> {
    preview
        .slots
        .iter()
        .map(|s| ImportRow {
            slot: pad_label(super::session::grid(at), s.index).as_str().into(),
            action: match s.action {
                SlotAction::Add => 0,
                SlotAction::Replace => 1,
                SlotAction::Clear => 2,
            },
            before: s
                .before
                .as_ref()
                .map(|p| summary_of(&p.name, p.kind))
                .unwrap_or_default()
                .as_str()
                .into(),
            after: s.after.as_ref().map(|p| summary_of(&p.name, p.kind)).unwrap_or_default().as_str().into(),
        })
        .collect()
}

pub fn preview_text(preview: &ImportPreview) -> String {
    let count = |action| preview.slots.iter().filter(|s| s.action == action).count();
    let (add, replace, clear) =
        (count(SlotAction::Add), count(SlotAction::Replace), count(SlotAction::Clear));
    let mut parts = Vec::new();
    if add > 0 {
        parts.push(tr!("{add} added", add = add));
    }
    if replace > 0 {
        parts.push(tr!("{replace} replaced", replace = replace));
    }
    if clear > 0 {
        parts.push(tr!("{clear} emptied", clear = clear));
    }
    let mut text = tr!(
        "{pads} pads: {changes}. {sounds} sounds, {size}.",
        pads = add + replace + clear,
        changes = parts.join(", "),
        sounds = preview.sounds,
        size = transfer::size_text(preview.bytes)
    );
    if !preview.ignored.is_empty() {
        text.push_str(&trn!(
            " {n} setting of the file is not applied by this version.",
            " {n} settings of the file are not applied by this version.",
            preview.ignored.len()
        ));
    }
    text
}

/// What the console answered about an export or an import preview.
pub fn on_board(ui: &AppWindow, update: BoardUpdate) {
    match update {
        BoardUpdate::Exported { id, result } => {
            session::release(ui, id);
            match result {
                Ok((path, summary)) => {
                    let text = tr!(
                        "Exported {pads} pads and {sounds} sounds ({size}) to {file}",
                        pads = summary.pads,
                        sounds = summary.sounds,
                        size = transfer::size_text(summary.bytes),
                        file = file_name(&path)
                    );
                    toast(ui, ToastKind::Success, &text);
                }
                Err(why) => {
                    toast(
                        ui,
                        ToastKind::Error,
                        &tr!(
                            "The board was not exported: {why}. Check that the folder can be written to, and try again.",
                            why = why
                        ),
                    );
                }
            }
        }
        BoardUpdate::PadsSaved { id, result } => super::save::on_saved(ui, id, result),
        BoardUpdate::Preview { id, result } => {
            if with(ui, |s| s.import.as_ref().map(|i| i.id)) != Some(id) {
                return;
            }
            let page = ui.global::<PadsPage>();
            match result {
                Ok(preview) => {
                    page.set_import_rows(rows(preview_rows(ui, &preview)));
                    page.set_import_summary(preview_text(&preview).as_str().into());
                    page.set_import_error(SharedString::new());
                    page.set_import_ready(!preview.slots.is_empty());
                    if preview.slots.is_empty() {
                        page.set_import_error(tr!("This board has nothing to import.").into());
                    }
                }
                Err(why) => {
                    page.set_import_rows(rows(Vec::new()));
                    page.set_import_error(format!("{why}.").as_str().into());
                    page.set_import_ready(false);
                }
            }
        }
    }
}

/// Reads the console's pad folders.
pub fn list_unused(ui: &AppWindow, send: &Sender) {
    if !ui.global::<UnderTest>().get_unused_files() {
        return;
    }
    let page = ui.global::<PadsPage>();
    let id = session::next_id(ui);
    let running = Running::new(id, Kind::ListUnused, tr!("Reading the console's storage"), "", "");
    if !session::start(ui, send, running, Vec::new(), Command::Batch(list_unused_request(id))) {
        return;
    }
    with(ui, |s| s.unused.clear());
    page.set_unused_rows(rows(Vec::new()));
    page.set_unused_chosen(0);
    page.set_unused_status(
        tr!("Reading the console's storage. Its controls pause for a few seconds.").into(),
    );
    page.set_board_step(BoardStep::Unused);
}

fn console_name(file: &ConsoleFile) -> String {
    file.console_path
        .strip_prefix(pads::PAD_STORAGE_ROOT)
        .map(|p| p.trim_start_matches('/').to_string())
        .unwrap_or_else(|| file.console_path.clone())
}

fn show_unused(ui: &AppWindow) {
    let page = ui.global::<PadsPage>();
    let (list, chosen, bytes) = with(ui, |s| {
        let chosen = s.unused.iter().filter(|(_, c)| *c).count();
        let bytes: u64 = s.unused.iter().filter(|(_, c)| *c).map(|(f, _)| f.size).sum();
        let list: Vec<UnusedRow> = s
            .unused
            .iter()
            .map(|(f, c)| UnusedRow {
                path: console_name(f).as_str().into(),
                folder: format!("{}", f.folder).as_str().into(),
                size: transfer::size_text(f.size).as_str().into(),
                chosen: *c,
            })
            .collect();
        (list, chosen, bytes)
    });
    page.set_unused_rows(rows(list));
    page.set_unused_chosen(chosen as i32);
    page.set_unused_total(transfer::size_text(bytes).as_str().into());
}

pub fn unused_listed(ui: &AppWindow, report: &BatchReport) {
    let page = ui.global::<PadsPage>();
    match (&report.status, report.items.first().map(|i| &i.output)) {
        (BatchStatus::Done, Some(ItemOutput::Listing { files, unused })) => {
            let bytes: u64 = unused.iter().map(|f| f.size).sum();
            with(ui, |s| s.unused = unused.iter().cloned().map(|f| (f, false)).collect());
            let status = if unused.is_empty() {
                tr!("Nothing to delete: every file in the pad folders is played by a pad.")
            } else {
                tr!(
                    "{count} of {total} files are played by no pad ({size}). Tick the ones to delete: nothing is deleted before you confirm.",
                    count = unused.len(),
                    total = files.len(),
                    size = transfer::size_text(bytes)
                )
            };
            page.set_unused_status(status.as_str().into());
            show_unused(ui);
        }
        (BatchStatus::Failed(why), _) => {
            let text = format!("{} {}", why, session::remedy(why));
            page.set_unused_status(text.as_str().into());
        }
        _ => page.set_unused_status(tr!("The list was not read.").into()),
    }
}

pub fn unused_toggle(ui: &AppWindow, index: i32, on: bool) {
    with(ui, |s| {
        if let Some(entry) = usize::try_from(index).ok().and_then(|i| s.unused.get_mut(i)) {
            entry.1 = on;
        }
    });
    show_unused(ui);
}

pub fn unused_close(ui: &AppWindow) {
    ui.global::<PadsPage>().set_board_step(BoardStep::None);
    with(ui, |s| s.unused.clear());
}

pub fn unused_delete(ui: &AppWindow, send: &Sender) {
    if !ui.global::<UnderTest>().get_unused_files() {
        return;
    }
    let chosen: Vec<String> =
        with(ui, |s| s.unused.iter().filter(|(_, c)| *c).map(|(f, _)| f.console_path.clone()).collect());
    if chosen.is_empty() {
        return;
    }
    let id = session::next_id(ui);
    let n = chosen.len();
    let lines =
        chosen.iter().map(|p| (p.rsplit('/').next().unwrap_or(p).to_string(), String::new())).collect();
    let running = Running::new(
        id,
        Kind::DeleteUnused,
        trn!("Deleting {n} unused file", "Deleting {n} unused files", n),
        trn!("Deleted {n} file", "Deleted {n} files", n),
        "",
    );
    if session::start(ui, send, running, lines, Command::Batch(delete_unused_request(id, chosen))) {
        unused_close(ui);
    }
}

pub fn unused_deleted(ui: &AppWindow, report: &BatchReport) {
    let freed: u64 = report
        .items
        .iter()
        .filter_map(|i| match i.output {
            ItemOutput::Deleted(bytes) => Some(bytes),
            _ => None,
        })
        .sum();
    let n = report.items.len();
    toast(
        ui,
        ToastKind::Success,
        &trn!(
            "Deleted {n} file, {size} freed.",
            "Deleted {n} files, {size} freed.",
            n,
            size = transfer::size_text(freed)
        ),
    );
}

pub fn is_board_file(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == board::EXTENSION || e == board::FORMER_EXTENSION)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{PadSummary, SlotPreview};

    #[test]
    fn a_preview_is_told_in_words() {
        let pad = |name: &str| PadSummary { name: name.into(), kind: pads::PadType::Sound, has_sound: true };
        let preview = ImportPreview {
            slots: vec![
                SlotPreview { index: 8, action: SlotAction::Add, before: None, after: Some(pad("Applause")) },
                SlotPreview {
                    index: 9,
                    action: SlotAction::Replace,
                    before: Some(pad("Old")),
                    after: Some(pad("New")),
                },
                SlotPreview { index: 10, action: SlotAction::Clear, before: Some(pad("Gone")), after: None },
            ],
            not_fitting: Vec::new(),
            board_pads_per_bank: 8,
            console_pads_per_bank: 8,
            sounds: 2,
            bytes: 3 * 1024 * 1024,
            ignored: Vec::new(),
        };
        assert_eq!(preview_text(&preview), "3 pads: 1 added, 1 replaced, 1 emptied. 2 sounds, 3.0 MB.");
        let rows = preview_rows(&crate::window::Session::empty(), &preview);
        assert_eq!(rows[0].slot, "Bank 2 pad 1");
        assert_eq!(rows[1].before, "Old (sound)");
        assert_eq!(rows[2].action, 2);
    }

    #[test]
    fn console_files_are_shown_without_the_storage_root() {
        let file =
            ConsoleFile { console_path: "/Application/emmc-data/pads/3/a.wav".into(), folder: 3, size: 10 };
        assert_eq!(console_name(&file), "pads/3/a.wav");
        assert!(is_board_file(Path::new("x/bank.osboard")));
        assert!(!is_board_file(Path::new("x/bank.zip")));
    }
}
