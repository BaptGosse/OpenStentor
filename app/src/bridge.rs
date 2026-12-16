//! Applies worker updates to the Slint window.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use opencaster_device::discovery::ConsoleKey;
use opencaster_device::remedy;
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::backups::AutoResult;
use crate::connection::{ConnectionInfo, ConsoleInfo, LentWhy, StorageLent};
use crate::pages;
use crate::shows::{RestoreEvent, ShowsEvent};
use crate::view::PadState;
use crate::view::StripState;
use crate::worker::{Link, Update};
use crate::{
    AppWindow, Connection, ConnectionStep, ConsoleChoice, Pad, ShowsPage, Status, StorageQuestion, Strip,
    ToastKind, Ui,
};

fn status(link: Link) -> Status {
    match link {
        Link::Searching => Status::Searching,
        Link::ProtectionNeeded => Status::ProtectionNeeded,
        Link::Connecting => Status::Connecting,
        Link::Connected => Status::Connected,
        Link::Demo => Status::Demo,
        Link::Unsupported => Status::Unsupported,
        Link::Failed => Status::Failed,
        Link::NoAccess => Status::NoAccess,
        Link::Busy => Status::Busy,
        Link::Resyncing => Status::Resyncing,
        Link::ChoiceNeeded => Status::ChoiceNeeded,
    }
}

fn strip(s: &StripState) -> Strip {
    let rgb = s.colour.unwrap_or(0);
    Strip {
        label: s.label.as_str().into(),
        name: s.name.as_str().into(),
        mic: s.mic,
        colour: Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        has_colour: s.colour.is_some(),
        level: s.level,
        anchor: s.anchor.unwrap_or(0.0),
        has_anchor: s.anchor.is_some(),
        detached: s.detached,
        muted: s.muted,
        meter: 0.0,
        meter_hold: 0.0,
        meter_db: METER_FLOOR_DB,
        meter_clip: false,
    }
}

const METER_FLOOR_DB: f32 = -60.0;

fn meter_fraction(db: f32) -> f32 {
    ((db - METER_FLOOR_DB) / -METER_FLOOR_DB).clamp(0.0, 1.0)
}

fn set_meters(model: &ModelRc<Strip>, levels: &[crate::meters::Level]) {
    for (i, level) in levels.iter().enumerate().take(model.row_count()) {
        if let Some(mut row) = model.row_data(i) {
            let (meter, hold, clip) =
                (meter_fraction(level.peak_db), meter_fraction(level.hold_db), level.clip);
            if (row.meter - meter).abs() > 1e-3
                || (row.meter_hold - hold).abs() > 1e-3
                || row.meter_clip != clip
            {
                row.meter = meter;
                row.meter_hold = hold;
                row.meter_db = level.peak_db;
                row.meter_clip = clip;
                model.set_row_data(i, row);
            }
        }
    }
}

fn keep_meters(current: &ModelRc<Strip>, mut rows: Vec<Strip>) -> Vec<Strip> {
    for (i, row) in rows.iter_mut().enumerate() {
        if let Some(old) = current.row_data(i) {
            row.meter = old.meter;
            row.meter_hold = old.meter_hold;
            row.meter_db = old.meter_db;
            row.meter_clip = old.meter_clip;
        }
    }
    rows
}

/// The console's 12 pad colours, `padColourIndex` 0 to 11.
pub const PAD_PALETTE: [u32; 12] = [
    0xdd1919, 0xff7a00, 0xffb800, 0xffe600, 0x7ecc00, 0x00b800, 0x00daa6, 0x00cbf8, 0x0047ff, 0x7000ff,
    0xad00ff, 0xff00e5,
];

fn pad(p: &PadState) -> Pad {
    let rgb = p.colour.and_then(|i| PAD_PALETTE.get(usize::from(i))).copied().unwrap_or(0x4a4a4a);
    Pad {
        label: p.label.as_str().into(),
        colour: Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        assigned: p.assigned,
        active: p.active,
        progress: p.progress,
        hold: p.hold,
        latched: p.latched,
    }
}

/// Updates rows in place so that running animations continue; replaces the model only when
/// the number of rows changes.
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

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn storage_lent(ui: &AppWindow, lent: Option<&StorageLent>) {
    let question = ui.global::<StorageQuestion>();
    question.set_asked(lent.is_some());
    question.set_in_use(lent.is_some_and(|l| l.why != LentWhy::NotOurs));
    question.set_text(lent.map(StorageLent::question).unwrap_or_default().into());
}

thread_local! {
    static CHOICES: RefCell<Vec<ConsoleKey>> = const { RefCell::new(Vec::new()) };
}

/// The console at `index` of the list shown while a choice is needed.
pub fn choice(index: i32) -> Option<ConsoleKey> {
    CHOICES.with_borrow(|keys| keys.get(usize::try_from(index).ok()?).copied())
}

fn console_choice(c: &ConsoleInfo) -> ConsoleChoice {
    let firmware = c.firmware.as_ref().map(|f| format!(", firmware {f}")).unwrap_or_default();
    ConsoleChoice { name: c.name.as_str().into(), detail: format!("{}{firmware}", c.port).into() }
}

fn steps(steps: &[remedy::Step]) -> ModelRc<ConnectionStep> {
    model(
        steps
            .iter()
            .map(|s| ConnectionStep {
                text: s.text.as_str().into(),
                command: s.command.clone().unwrap_or_default().into(),
            })
            .collect(),
    )
}

/// Explains the state of the connection: what happened, what to do, which console to use.
pub fn show_connection(ui: &AppWindow, info: &ConnectionInfo) {
    let page = ui.global::<Connection>();
    page.set_title(info.remedy.as_ref().map(|r| r.title.as_str()).unwrap_or_default().into());
    page.set_reason(info.reason.map(|r| r.text()).unwrap_or_default().into());
    page.set_steps(steps(info.remedy.as_ref().map(|r| r.steps.as_slice()).unwrap_or_default()));
    page.set_temporary(steps(info.remedy.as_ref().map(|r| r.temporary.as_slice()).unwrap_or_default()));
    page.set_attempt(info.attempt as i32);
    page.set_retry_seconds(info.retry_in.map_or(0, |d| d.as_secs_f32().ceil() as i32));
    page.set_choices(model(info.choices.iter().map(console_choice).collect()));
    crate::pages::app_settings::show_protection(ui, info.protection, info.remedy.as_ref());
    CHOICES.set(info.choices.iter().map(|c| c.key).collect());
    if info.dropped_commands > 0 && info.link == Link::Connected {
        let text = match info.dropped_commands {
            1 => "One change made while the console was away was not applied.".to_string(),
            n => format!("{n} changes made while the console was away were not applied."),
        };
        ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
    }
}

fn say(ui: &AppWindow, kind: ToastKind, text: String) {
    let text = SharedString::from(text);
    ui.global::<Ui>().invoke_notify(kind, text.clone());
    ui.set_message(text);
}

/// Reports what a restore or a backup did; the Shows page shows the details.
fn show_event(ui: &AppWindow, event: &ShowsEvent, shows_dir: &Path) {
    match event {
        ShowsEvent::Restore(RestoreEvent::Finished(outcome)) => {
            pages::shows::show_outcome(ui, outcome, shows_dir);
        }
        ShowsEvent::Restore(RestoreEvent::Progress(progress)) => pages::shows::show_progress(ui, progress),
        ShowsEvent::Ignored(count) => {
            let text = format!("{count} changes asked during the restore were not made: try them again.");
            say(ui, ToastKind::Warning, text);
        }
        ShowsEvent::Backup(AutoResult::Failed(why)) => {
            say(ui, ToastKind::Error, format!("The automatic backup failed: {why}"));
        }
        ShowsEvent::Backup(AutoResult::Saved(_)) => pages::shows::refresh(ui, shows_dir),
        ShowsEvent::Backup(AutoResult::Disabled | AutoResult::Unchanged) => {}
    }
}

pub fn apply(ui: &AppWindow, update: Update, shows_dir: &Path) {
    match update {
        Update::Link { link, detail } => {
            if !matches!(link, Link::Connected | Link::Demo) {
                pages::shows::disconnected(ui);
                storage_lent(ui, None);
            }
            ui.set_status(status(link));
            ui.set_status_detail(detail.into());
        }
        Update::Connection(info) => show_connection(ui, &info),
        Update::Diagnostics(text) => {
            crate::pages::app_settings::show_report(ui, &text);
            ui.global::<Connection>().invoke_show_report(text.into());
        }
        Update::State(state) => {
            ui.set_device_name(state.device.into());
            ui.set_firmware(state.firmware.unwrap_or_default().into());
            ui.set_show_name(state.show.into());
            let (virtual_strips, physical_strips): (Vec<_>, Vec<_>) =
                state.strips.iter().partition(|s| s.is_virtual);
            let physical =
                keep_meters(&ui.get_physical_strips(), physical_strips.into_iter().map(strip).collect());
            let virtuals =
                keep_meters(&ui.get_virtual_strips(), virtual_strips.into_iter().map(strip).collect());
            if let Some(model) = update_rows(ui.get_physical_strips(), physical) {
                ui.set_physical_strips(model);
            }
            if let Some(model) = update_rows(ui.get_virtual_strips(), virtuals) {
                ui.set_virtual_strips(model);
            }
            if let Some(tree) = &state.tree {
                let layout = opencaster_device::layout::Layout::of(tree);
                let ui_state = ui.global::<crate::Ui>();
                ui_state.set_combo_count(layout.combo_inputs as i32);
                ui_state.set_headphone_count(layout.headphones as i32);
                pages::apply_all(ui, tree);
                pages::shows::apply(ui, tree);
            }
            let listening: Vec<bool> =
                state.strips.iter().filter(|s| !s.is_virtual).map(|s| s.listening).collect();
            if let Some(model) = update_rows(ui.get_listening(), listening) {
                ui.set_listening(model);
            }
            ui.set_pad_bank(state.bank as i32);
            let pads: Vec<Pad> = state.pads.iter().map(pad).collect();
            if let Some(model) = update_rows(ui.get_pads(), pads) {
                ui.set_pads(model);
            }
        }
        Update::Meters(frame) => {
            let physical = frame.physical_strips();
            let virtuals = frame.virtual_strips();
            set_meters(&ui.get_physical_strips(), physical);
            set_meters(&ui.get_virtual_strips(), virtuals);
            ui.set_main_level(meter_fraction(frame.main.peak_db));
            crate::pages::files::meters(ui, frame.main.peak_db, std::time::Instant::now());
            crate::pages::channels::meters(ui, &frame);
        }
        Update::Saved(result) => match result {
            Ok(path) => {
                pages::shows::saved(ui, &path, shows_dir);
                let name = ui.global::<ShowsPage>().get_selected().name;
                say(ui, ToastKind::Success, format!("{name} saved."));
            }
            Err(e) => say(ui, ToastKind::Error, format!("The show could not be saved: {e}")),
        },
        Update::Compared { path, purpose, result } => {
            pages::shows::show_comparison(ui, &path, purpose, result)
        }
        Update::Transfer(update) => pages::pads::show_transfer(ui, &update),
        Update::Shows(event) => show_event(ui, &event, shows_dir),
        Update::Batch(ref batch) if crate::pages::files::batch_update(ui, batch) => {}
        Update::Batch(update) => crate::pages::pads::session::on_batch(ui, update),
        Update::Board(update) => crate::pages::pads::boards::on_board(ui, update),
        Update::StorageLent(lent) => storage_lent(ui, lent.as_ref()),
    }
}
