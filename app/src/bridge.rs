//! Applies worker updates to the Slint window.

use std::path::Path;
use std::rc::Rc;

use opencaster_device::restore::Category;
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::backups::AutoResult;
use crate::shows::{self, Comparison, RestoreEvent, ShowsEvent};
use crate::view::PadState;
use crate::view::StripState;
use crate::worker::{Link, Purpose, Update};
use crate::{
    AppWindow, Pad, RestoreFader, RestoreGroup, RestoreSkipped, ShowEntry, ShowRestore, Status, Strip,
};

fn status(link: Link) -> Status {
    match link {
        Link::Searching => Status::Searching,
        Link::ProtectionNeeded => Status::ProtectionNeeded,
        Link::Connecting => Status::Connecting,
        Link::Connected => Status::Connected,
        Link::Demo => Status::Demo,
        Link::Unsupported => Status::Unsupported,
        Link::Failed | Link::NoAccess | Link::Busy => Status::Failed,
        Link::Resyncing => Status::Connecting,
        Link::ChoiceNeeded => Status::Searching,
    }
}

fn strip(s: &StripState) -> Strip {
    let rgb = s.colour.unwrap_or(0);
    Strip {
        label: s.label.as_str().into(),
        colour: Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        has_colour: s.colour.is_some(),
        level: s.level,
        anchor: s.anchor.unwrap_or(0.0),
        has_anchor: s.anchor.is_some(),
        muted: s.muted,
        meter: 0.0,
        meter_hold: 0.0,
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

pub fn refresh_shows(ui: &AppWindow, dir: &Path) {
    let rows: Vec<ShowEntry> = shows::list(dir)
        .into_iter()
        .map(|s| ShowEntry {
            name: s.name.as_str().into(),
            date: s.date().into(),
            firmware: s.firmware.clone().unwrap_or_default().into(),
            redacted: s.redacted,
            path: s.path.to_string_lossy().as_ref().into(),
        })
        .collect();
    ui.set_shows(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn percent(level: f32) -> i32 {
    (level.clamp(0.0, 1.0) * 100.0).round() as i32
}

/// Fills the restore panel with a comparison and opens it. Nothing is sent to the console.
pub fn show_comparison(
    ui: &AppWindow,
    path: &Path,
    purpose: Purpose,
    result: Result<Box<Comparison>, String>,
) {
    let panel = ui.global::<ShowRestore>();
    panel.set_path(path.to_string_lossy().as_ref().into());
    panel.set_can_apply(purpose != Purpose::Compare);
    panel.set_verified(purpose == Purpose::Verify);
    panel.set_pending(false);
    panel.set_open(true);
    let comparison = match result {
        Ok(c) => c,
        Err(e) => {
            panel.set_error(format!("Could not compare the show: {e}").into());
            panel.set_change_count(0);
            panel.set_groups(model(Vec::new()));
            panel.set_faders(model(Vec::new()));
            panel.set_not_restorable(model(Vec::new()));
            panel.set_show_firmware(SharedString::new());
            panel.set_console_firmware(SharedString::new());
            panel.set_redacted(0);
            return;
        }
    };
    let plan = &comparison.plan;
    panel.set_error(SharedString::new());
    panel.set_show_name(comparison.name.as_str().into());
    panel.set_change_count(plan.steps.len() as i32);
    let groups: Vec<RestoreGroup> = Category::ALL
        .iter()
        .enumerate()
        .filter(|(_, c)| plan.count(**c) > 0)
        .map(|(i, c)| {
            let lines: Vec<SharedString> =
                plan.in_category(*c).map(|s| s.description.as_str().into()).collect();
            RestoreGroup { category: i as i32, count: lines.len() as i32, lines: model(lines) }
        })
        .collect();
    panel.set_groups(model(groups));
    let faders: Vec<RestoreFader> = plan
        .faders
        .iter()
        .map(|f| RestoreFader {
            label: f.label.as_str().into(),
            current: percent(f.current),
            target: percent(f.target),
        })
        .collect();
    panel.set_faders(model(faders));
    let skipped: Vec<RestoreSkipped> = plan
        .not_restorable
        .iter()
        .map(|n| RestoreSkipped { what: n.what.as_str().into(), reason: n.reason.as_str().into() })
        .collect();
    panel.set_not_restorable(model(skipped));
    let (show, console) =
        plan.firmware.as_ref().map(|f| (f.show.as_str(), f.console.as_str())).unwrap_or_default();
    panel.set_show_firmware(show.into());
    panel.set_console_firmware(console.into());
    panel.set_redacted(plan.redacted as i32);
}

/// Reports what a restore or a backup did in the message line; the Shows page shows the details.
fn show_event(ui: &AppWindow, event: &ShowsEvent, shows_dir: &Path) {
    match event {
        ShowsEvent::Restore(RestoreEvent::Finished(outcome)) => {
            let text = match (&outcome.problem, outcome.verified) {
                (Some(problem), _) => problem.clone(),
                (None, true) => format!(
                    "Restored \"{}\": {} changes, checked on the console.",
                    outcome.show, outcome.written
                ),
                (None, false) => format!("Restored \"{}\": {} changes sent.", outcome.show, outcome.written),
            };
            ui.set_message(text.into());
            refresh_shows(ui, shows_dir);
        }
        ShowsEvent::Restore(RestoreEvent::Progress(_)) => {}
        ShowsEvent::Backup(AutoResult::Failed(why)) => {
            ui.set_message(format!("Automatic backup failed: {why}").into());
        }
        ShowsEvent::Backup(_) => {}
    }
}

pub fn apply(ui: &AppWindow, update: Update, shows_dir: &Path) {
    match update {
        Update::Link { link, detail } => {
            if !matches!(link, Link::Connected | Link::Demo) {
                ui.global::<ShowRestore>().set_pending(false);
            }
            ui.set_status(status(link));
            ui.set_status_detail(detail.into());
        }
        Update::Connection(_) | Update::Diagnostics(_) => {}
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
                crate::pages::apply_all(ui, tree);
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
            let physical = frame.strips.get(..6).unwrap_or_default();
            let virtuals = frame.strips.get(6..).unwrap_or_default();
            set_meters(&ui.get_physical_strips(), physical);
            set_meters(&ui.get_virtual_strips(), virtuals);
        }
        Update::Saved(result) => {
            let message: SharedString = match result {
                Ok(path) => format!("Saved to {}", path.display()).into(),
                Err(e) => format!("Could not save the show: {e}").into(),
            };
            ui.set_message(message);
            refresh_shows(ui, shows_dir);
        }
        Update::Compared { path, purpose, result } => show_comparison(ui, &path, purpose, result),
        Update::Transfer(update) => crate::pages::pads::show_transfer(ui, &update),
        Update::Shows(event) => show_event(ui, &event, shows_dir),
        Update::Batch(_) | Update::Board(_) => {}
    }
}
