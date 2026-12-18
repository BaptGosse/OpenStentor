use openstentor_i18n::{self as i18n, tr, tr_noop};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use openstentor_device::controls::{Button, hold_writes, press_writes};
use openstentor_device::pads::ops::PadOperation;
use openstentor_device::pads::{self, CALL_ME, Envelope, NewPad, Pad, PadColour, PadType, PlayMode};
use openstentor_protocol::{Change, Node};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::pages::trim;
use crate::window::At;
use crate::worker::{Command as WorkerCommand, Stage, TransferKind, TransferUpdate};
use crate::{AppWindow, BankInfo, PadConfirm, PadInfo, PadsPage, Ui, UnderTest};

pub mod boards;
pub mod demo;
pub mod drop_plan;
pub mod moves;
pub mod options;
pub mod pc_board;
pub mod picker;
pub mod record;
pub mod save;
pub mod session;
pub mod sounds;

pub use picker::Picker;

/// The console's 12 pad colours.
pub const PALETTE: [u32; 12] = crate::bridge::PAD_PALETTE;

const UNCOLOURED: u32 = 0x5a5a64;

const PALETTE_NAMES: [&str; 12] = [
    tr_noop!("Red"),
    tr_noop!("Orange"),
    tr_noop!("Amber"),
    tr_noop!("Yellow"),
    tr_noop!("Lime"),
    tr_noop!("Green"),
    tr_noop!("Mint"),
    tr_noop!("Cyan"),
    tr_noop!("Blue"),
    tr_noop!("Violet"),
    tr_noop!("Purple"),
    tr_noop!("Pink"),
];

/// Envelope points, in the order of `set-envelope`'s second argument.
const ENV_START: i32 = 0;
const ENV_FADE_IN: i32 = 1;
const ENV_FADE_OUT: i32 = 2;
const ENV_STOP: i32 = 3;

/// MIDI trigger fields, in the order of `set-trigger`'s second argument.
const TRIGGER_MODE: i32 = 0;
const TRIGGER_SEND: i32 = 1;
const TRIGGER_TYPE: i32 = 2;
const TRIGGER_CUSTOM: i32 = 3;
const TRIGGER_CONTROL: i32 = 4;
const TRIGGER_CHANNEL: i32 = 5;
const TRIGGER_ON: i32 = 6;
const TRIGGER_OFF: i32 = 7;

fn color(rgb: u32) -> Color {
    Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn pad_colour(raw: i32) -> Color {
    let rgb = match PadColour::from_raw(raw) {
        PadColour::Palette(i) => PALETTE.get(usize::from(i)).copied().unwrap_or(UNCOLOURED),
        PadColour::None | PadColour::Other(_) => UNCOLOURED,
    };
    color(rgb)
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

fn empty_info(index: i32) -> PadInfo {
    PadInfo { index, colour: color(UNCOLOURED), colour_index: -1, ..PadInfo::default() }
}

/// The longest word of a pad name, which the tile measures to shrink the name instead of cutting it.
pub fn longest_word(name: &str) -> &str {
    name.split_whitespace()
        .fold("", |best, w| if w.chars().count() > best.chars().count() { w } else { best })
}

/// The row shown for one pad slot.
pub fn info(index: i32, pad: Option<&Pad>) -> PadInfo {
    let Some(p) = pad else { return empty_info(index) };
    PadInfo {
        index,
        present: true,
        name: p.name.as_str().into(),
        word: longest_word(&p.name).into(),
        hold: crate::view::is_hold(p),
        kind: p.kind.raw(),
        colour: pad_colour(p.colour),
        colour_index: p.colour,
        active: p.active,
        progress: p.progress.clamp(0.0, 1.0) as f32,
        play_mode: p.play_mode.raw(),
        looped: p.looped,
        replay: p.replay,
        gain: p.gain as f32,
        env_start: p.envelope.start as f32,
        env_fade_in: p.envelope.fade_in as f32,
        env_fade_out: p.envelope.fade_out as f32,
        env_stop: p.envelope.stop as f32,
        file_name: SharedString::from(file_name(&p.file_path)),
        file_path: p.file_path.as_str().into(),
        trigger_mode: p.trigger.mode,
        trigger_send: p.trigger.send,
        trigger_type: p.trigger.kind,
        trigger_custom: p.trigger.custom,
        trigger_control: p.trigger.control,
        trigger_channel: p.trigger.channel,
        trigger_on: p.trigger.on,
        trigger_off: p.trigger.off,
    }
}

/// One row per global pad index (bank × pads per bank + slot).
pub fn rows(tree: &Node) -> Vec<PadInfo> {
    let per_bank = pads::Grid::of(tree).per_bank();
    pads::banks(tree)
        .iter()
        .flat_map(|bank| bank.slots.iter().enumerate().map(move |(slot, pad)| (bank.index, slot, pad)))
        .map(|(bank, slot, pad)| info((bank * per_bank + slot) as i32, pad.as_ref()))
        .collect()
}

#[derive(Clone, PartialEq)]
struct BankSnapshot {
    used: i32,
    colours: Vec<Color>,
    filled: Vec<bool>,
}

/// What the page shows, to change only what differs.
struct Shown {
    banks: Vec<BankSnapshot>,
    option_pad: i32,
    options: Vec<options::Row>,
}

impl Default for Shown {
    fn default() -> Self {
        Shown { banks: Vec::new(), option_pad: -1, options: Vec::new() }
    }
}

fn bank_snapshots(tree: &Node) -> Vec<BankSnapshot> {
    pads::banks(tree)
        .iter()
        .map(|bank| {
            let filled: Vec<bool> =
                bank.slots.iter().map(|p| p.as_ref().is_some_and(|p| p.kind != PadType::Empty)).collect();
            BankSnapshot {
                used: filled.iter().filter(|f| **f).count() as i32,
                colours: bank
                    .slots
                    .iter()
                    .map(|p| p.as_ref().map_or_else(|| color(UNCOLOURED), |p| pad_colour(p.colour)))
                    .collect(),
                filled,
            }
        })
        .collect()
}

fn show_grid(page: &PadsPage, grid: pads::Grid) {
    let per_bank = grid.per_bank() as i32;
    if page.get_pads_per_bank() != per_bank {
        page.set_pads_per_bank(per_bank);
        let slots: Vec<i32> = grid.display_slots(2).into_iter().map(|s| s as i32).collect();
        page.set_grid_slots(ModelRc::from(Rc::new(VecModel::from(slots))));
    }
}

fn show_banks(ui: &AppWindow, page: &PadsPage, tree: &Node) {
    let snapshots = bank_snapshots(tree);
    let shown = ui.state::<Shown>();
    if shown.borrow().banks == snapshots {
        return;
    }
    let rows: Vec<BankInfo> = snapshots
        .iter()
        .enumerate()
        .map(|(index, s)| BankInfo {
            index: index as i32,
            used: s.used,
            colours: ModelRc::new(VecModel::from(s.colours.clone())),
            filled: ModelRc::new(VecModel::from(s.filled.clone())),
        })
        .collect();
    page.set_bank_overviews(ModelRc::from(Rc::new(VecModel::from(rows))));
    shown.borrow_mut().banks = snapshots;
}

/// Shows the settings of the selected pad when they are not those of a sound, keeping the rows in
/// place so that a slider being dragged stays under the pointer.
fn show_options(ui: &AppWindow, page: &PadsPage, tree: &Node) {
    let index = if page.get_selected_slot() < 0 {
        -1
    } else {
        page.get_bank() * page.get_pads_per_bank() + page.get_selected_slot()
    };
    let rows = if index < 0 { Vec::new() } else { options::rows_for(tree, index) };
    let shown = ui.state::<Shown>();
    let mut shown = shown.borrow_mut();
    let old = &shown.options;
    let same_shape = shown.option_pad == index
        && old.len() == rows.len()
        && old
            .iter()
            .zip(&rows)
            .all(|(a, b)| a.key == b.key && a.kind == b.kind && a.label == b.label && a.choices == b.choices);
    if same_shape {
        let model = page.get_options();
        if let Some(model) = model.as_any().downcast_ref::<VecModel<crate::OptionRow>>() {
            for (i, (a, b)) in old.iter().zip(&rows).enumerate() {
                if a != b {
                    model.set_row_data(i, b.to_slint());
                }
            }
        }
    } else {
        let converted: Vec<crate::OptionRow> = rows.iter().map(options::Row::to_slint).collect();
        page.set_options(ModelRc::from(Rc::new(VecModel::from(converted))));
    }
    (shown.option_pad, shown.options) = (index, rows);
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    session::remember_tree(ui, tree);
    let page = ui.global::<PadsPage>();
    show_grid(&page, pads::Grid::of(tree));
    let rows = rows(tree);
    let current = page.get_pads();
    match current.as_any().downcast_ref::<VecModel<PadInfo>>() {
        Some(model) if model.row_count() == rows.len() => {
            for (i, row) in rows.into_iter().enumerate() {
                if model.row_data(i).as_ref() != Some(&row) {
                    model.set_row_data(i, row);
                }
            }
        }
        _ => page.set_pads(ModelRc::from(Rc::new(VecModel::from(rows)))),
    }
    if let Some(bank) = pads::selected_bank(tree).filter(|b| *b < pads::BANKS)
        && page.get_console_bank() != bank as i32
    {
        page.set_console_bank(bank as i32);
        page.set_bank(bank as i32);
    }
    show_banks(ui, &page, tree);
    show_options(ui, &page, tree);
}

/// Clamps one envelope point between its neighbours so that start ≤ fade in ≤ fade out ≤ end.
pub fn envelope_with(current: Envelope, point: i32, value: f64) -> Option<Envelope> {
    if !value.is_finite() {
        return None;
    }
    let mut e = current;
    let v = value.clamp(0.0, 1.0);
    match point {
        ENV_START => e.start = v.min(e.fade_in),
        ENV_FADE_IN => e.fade_in = v.clamp(e.start, e.fade_out.max(e.start)),
        ENV_FADE_OUT => e.fade_out = v.clamp(e.fade_in, e.stop.max(e.fade_in)),
        ENV_STOP => e.stop = v.max(e.fade_out),
        _ => return None,
    }
    Some(e)
}

fn trigger_change(pad: &Pad, field: i32, value: i32) -> Vec<Change> {
    let mut t = pad.trigger;
    match field {
        TRIGGER_MODE => t.mode = value,
        TRIGGER_SEND => t.send = value,
        TRIGGER_TYPE => t.kind = value,
        TRIGGER_CUSTOM => t.custom = value != 0,
        TRIGGER_CONTROL => t.control = value,
        TRIGGER_CHANNEL => t.channel = value,
        TRIGGER_ON => t.on = value,
        TRIGGER_OFF => t.off = value,
        _ => return Vec::new(),
    }
    pads::trigger_writes(pad, t)
}

fn new_pad(index: i32, kind: PadType) -> NewPad {
    let mut new = NewPad::with_defaults(index, kind);
    if kind == PadType::Other(CALL_ME) {
        new.name = format!("Call {}", i64::from(index) + 1);
    }
    new
}

/// What pad `old` becomes as a pad of type `kind`: it keeps its name and its colour.
fn changed_pad(old: &Pad, kind: PadType) -> NewPad {
    let mut new = new_pad(old.index, kind);
    if old.kind != PadType::Empty {
        new.colour = old.colour;
        if !old.name.is_empty() {
            new.name.clone_from(&old.name);
        }
    }
    new
}

fn creatable(kind: PadType) -> bool {
    matches!(
        kind,
        PadType::Sound
            | PadType::Effect
            | PadType::Mixer
            | PadType::Trigger
            | PadType::Video
            | PadType::Other(CALL_ME)
    )
}

/// Writes that give slot `index` a new pad of type `kind`: a creation in an empty slot, or a
/// replacement of a pad that has no type yet. Pads with a type are left alone.
pub fn create_writes(tree: &Node, index: i32, kind: i32) -> Vec<Change> {
    let kind = PadType::from_raw(kind);
    if !creatable(kind) {
        return Vec::new();
    }
    let new = new_pad(index, kind);
    match pads::find_pad(tree, index) {
        None => pads::create_pad_writes(tree, &new),
        Some(old) if old.kind == PadType::Empty => pads::replace_pad_writes(tree, &old, &new),
        Some(_) => None,
    }
    .unwrap_or_default()
}

/// Writes that turn pad `index` into a pad of type `kind`, whatever it is now.
pub fn change_type_writes(tree: &Node, index: i32, kind: i32) -> Vec<Change> {
    let kind = PadType::from_raw(kind);
    if !creatable(kind) {
        return Vec::new();
    }
    match pads::find_pad(tree, index) {
        None => pads::create_pad_writes(tree, &new_pad(index, kind)),
        Some(old) if old.kind == kind => None,
        Some(old) => pads::replace_pad_writes(tree, &old, &changed_pad(&old, kind)),
    }
    .unwrap_or_default()
}

fn on_pad(edit: &Editor, index: i32, f: impl FnOnce(&Node, &Pad) -> Vec<Change> + Send + 'static) {
    edit(Box::new(move |tree| pads::find_pad(tree, index).map(|p| f(tree, &p)).unwrap_or_default()));
}

fn valid(at: &impl At, index: i32) -> bool {
    session::grid(at).contains(index)
}

/// What was done once for a console, however often its page is connected again.
#[derive(Default)]
struct Started {
    page: bool,
    transfer: bool,
}

fn first_time(ui: &AppWindow, of: fn(&mut Started) -> &mut bool) -> bool {
    !std::mem::replace(of(&mut ui.state::<Started>().borrow_mut()), true)
}

/// Pad selected at start-up, from `OPENSTENTOR_SELECT_PAD` (a global pad index).
fn preselect(at: &impl At, page: &PadsPage) {
    let Some(index) = std::env::var("OPENSTENTOR_SELECT_PAD").ok().and_then(|v| v.trim().parse::<i32>().ok())
    else {
        return;
    };
    if let Some((bank, slot)) = session::grid(at).slot_of(index) {
        page.set_bank(bank as i32);
        page.set_selected_slot(slot as i32);
    }
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<PadsPage>();
    if first_time(ui, |s| &mut s.page) {
        preselect(ui, &page);
    }
    pc_board::wire(ui);
    let palette: Vec<Color> = PALETTE.iter().copied().map(color).collect();
    page.set_palette(ModelRc::from(Rc::new(VecModel::from(palette))));
    let names: Vec<SharedString> = PALETTE_NAMES.iter().map(|n| SharedString::from(i18n::t(n))).collect();
    page.set_palette_names(ModelRc::from(Rc::new(VecModel::from(names))));

    let e = edit.clone();
    page.on_select_bank(move |bank| {
        if let Ok(bank) = usize::try_from(bank) {
            e(Box::new(move |tree| pads::selected_bank_write(tree, bank).into_iter().collect()));
        }
    });
    let (weak, e) = (ui.as_weak(), edit.clone());
    page.on_press(move |index| {
        if let Ok(index) = usize::try_from(index)
            && valid(&weak, index as i32)
        {
            e(Box::new(move |tree| press_writes(tree, Button::Pad(index))));
        }
    });
    let (weak, e) = (ui.as_weak(), edit.clone());
    page.on_held(move |index, down| {
        if let Ok(index) = usize::try_from(index)
            && valid(&weak, index as i32)
        {
            e(Box::new(move |tree| hold_writes(tree, Button::Pad(index), down)));
        }
    });
    let e = edit.clone();
    page.on_rename(move |index, name| {
        let name = name.trim().to_string();
        on_pad(
            &e,
            index,
            move |_, p| if p.name == name { Vec::new() } else { vec![pads::rename_write(p, &name)] },
        );
    });
    let e = edit.clone();
    page.on_set_colour(move |index, colour| {
        if (0..pads::PALETTE_SIZE).contains(&colour) {
            on_pad(&e, index, move |_, p| vec![pads::colour_write(p, colour)]);
        }
    });
    let e = edit.clone();
    page.on_set_play_mode(move |index, mode| {
        on_pad(&e, index, move |_, p| vec![pads::play_mode_write(p, PlayMode::from_raw(mode))]);
    });
    let e = edit.clone();
    page.on_set_loop(move |index, on| on_pad(&e, index, move |_, p| vec![pads::loop_write(p, on)]));
    let e = edit.clone();
    page.on_set_replay(move |index, on| on_pad(&e, index, move |_, p| vec![pads::replay_write(p, on)]));
    let e = edit.clone();
    page.on_set_gain(move |index, gain| {
        let gain = f64::from(gain);
        on_pad(&e, index, move |_, p| {
            if (p.gain - gain).abs() < 1e-6 {
                Vec::new()
            } else {
                pads::gain_write(p, gain).into_iter().collect()
            }
        });
    });
    let e = edit.clone();
    page.on_set_envelope(move |index, point, value| {
        let value = f64::from(value);
        on_pad(&e, index, move |_, p| {
            envelope_with(p.envelope, point, value)
                .map(|env| pads::envelope_writes(p, env))
                .unwrap_or_default()
        });
    });
    let e = edit.clone();
    page.on_commit_envelope(move |index, start, fade_in, fade_out, stop| {
        let env = Envelope {
            start: f64::from(start),
            fade_in: f64::from(fade_in),
            fade_out: f64::from(fade_out),
            stop: f64::from(stop),
        };
        on_pad(&e, index, move |_, p| trim::envelope_change(p, env));
    });
    let e = edit.clone();
    page.on_commit_position(move |index, point, text, duration| {
        let (text, duration) = (text.to_string(), f64::from(duration));
        on_pad(&e, index, move |_, p| trim::position_change(p, point, &text, duration));
    });
    page.on_position_text(|fraction, duration| {
        trim::position_text(f64::from(fraction), f64::from(duration)).into()
    });
    let e = edit.clone();
    page.on_set_trigger(move |index, field, value| {
        on_pad(&e, index, move |_, p| trigger_change(p, field, value))
    });
    let (weak, e) = (ui.as_weak(), edit.clone());
    page.on_create(move |index, kind| {
        if !valid(&weak, index) {
            return;
        }
        let wanted = PadType::from_raw(kind);
        let old = session::tree(&weak).and_then(|t| pads::find_pad(&t, index));
        if let (Some(ui), Some(old)) = (weak.upgrade(), old)
            && creatable(wanted)
            && old.kind != wanted
            && session::replace_sound_pad(&ui, changed_pad(&old, wanted))
        {
            return;
        }
        if let Some(ui) = weak.upgrade()
            && let Some(placement) = session::placement_of(&weak, index)
            && placement.content.as_ref().is_some_and(|c| c.kind() != PadType::Empty)
        {
            session::push_undo(
                &ui,
                &tr!("Undo type change"),
                PadOperation::Restore { placements: vec![placement] },
            );
        }
        e(Box::new(move |tree| change_type_writes(tree, index, kind)));
    });
    let weak = ui.as_weak();
    let e = edit.clone();
    page.on_request_type(move |index, kind| {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<PadsPage>();
        let current =
            usize::try_from(index).ok().and_then(|i| page.get_pads().row_data(i)).map_or(0, |p| p.kind);
        if current == kind || !valid(&ui, index) {
            return;
        }
        match session::loss_of(&ui, index) {
            Some(text) => {
                page.set_confirm_index(index);
                page.set_confirm_kind(kind);
                page.set_confirm_loss(text.as_str().into());
                page.set_confirm(PadConfirm::ChangeType);
            }
            None => e(Box::new(move |tree| change_type_writes(tree, index, kind))),
        }
    });
    let (weak, e) = (ui.as_weak(), edit.clone());
    page.on_set_option(move |index, key, value| {
        let allowed = weak.upgrade().is_some_and(|ui| ui.global::<UnderTest>().get_voice_effects());
        if options::needs_test(&key) && !allowed {
            return;
        }
        let (key, value) = (key.to_string(), f64::from(value));
        e(Box::new(move |tree| options::set_option(tree, index, &key, value)));
    });
    let (weak, e) = (ui.as_weak(), edit);
    page.on_trim_silence(move |index| {
        let Some(range) = trim::silence_range(&weak) else {
            if let Some(ui) = weak.upgrade() {
                ui.global::<Ui>().invoke_notify(
                    crate::ToastKind::Info,
                    tr!("Load the waveform first, then the silence can be cut.").into(),
                );
            }
            return;
        };
        on_pad(&e, index, move |_, p| {
            trim::push(p.envelope, trim::START, range.0)
                .and_then(|env| trim::push(env, trim::STOP, range.1))
                .map(|env| trim::envelope_change(p, env))
                .unwrap_or_default()
        });
    });
    let weak = ui.as_weak();
    page.on_snap_silence(move |_, value| trim::snap_to_quiet(&weak, f64::from(value)) as f32);
    page.on_make_drag(slint::DataTransfer::from);
    page.on_drag_kind(|data| {
        if data.has_file_paths() {
            return 2;
        }
        moves::Payload::code(data.plain_text().unwrap_or_default().as_str())
    });
    let weak = ui.as_weak();
    page.on_drag_started(move |index| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<PadsPage>().set_dragging(index >= 0);
        }
    });
}

/// Sends commands to the connection thread from any thread.
pub type Sender = Arc<dyn Fn(WorkerCommand) + Send + Sync>;

/// Connects everything that goes through the console's storage: adding sounds, drops, the
/// transfer panel, undo, boards, unused files and the sound library.
pub fn wire_transfer(ui: &AppWindow, send: Sender, picker: Option<Picker>) {
    let page = ui.global::<PadsPage>();
    page.set_can_browse(picker.is_some());
    session::set_picker(ui, picker.clone());
    session::set_sender(ui, send.clone());
    let weak = ui.as_weak();
    page.on_add_sounds(move || {
        if let Some(ui) = weak.upgrade() {
            session::ask_sounds(&ui);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_browse(move |index, _| {
        if let (Some(ui), true) = (weak.upgrade(), valid(&weak, index)) {
            session::ask_sound_for(&ui, &s, index);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_assign_path(move |index, _, path| {
        let path = path.trim();
        if let (Some(ui), true, false) = (weak.upgrade(), valid(&weak, index), path.is_empty()) {
            session::begin_send(&ui, &s, vec![(index, PathBuf::from(path))], false);
        }
    });
    let weak = ui.as_weak();
    page.on_add_path(move |path| {
        if let Some(ui) = weak.upgrade() {
            session::add_waiting(&ui, vec![PathBuf::from(path.trim())]);
        }
    });
    let weak = ui.as_weak();
    page.on_forget_sound(move |i| {
        if let (Some(ui), Ok(i)) = (weak.upgrade(), usize::try_from(i)) {
            session::forget_sound(&ui, i);
        }
    });
    let weak = ui.as_weak();
    page.on_forget_sounds(move || {
        if let Some(ui) = weak.upgrade() {
            session::forget_all(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_throw_waiting(move || {
        if let Some(ui) = weak.upgrade() {
            session::throw_away(&ui);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_send_waiting(move |bank| {
        if let Some(ui) = weak.upgrade() {
            session::send_waiting(&ui, &s, bank);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_cancel_session(move || {
        if let Some(ui) = weak.upgrade() {
            session::cancel(&ui, &s);
        }
    });
    let s = send.clone();
    page.on_cancel_transfer(move || s(WorkerCommand::CancelTransfer));
    let weak = ui.as_weak();
    page.on_close_session(move || {
        if let Some(ui) = weak.upgrade() {
            session::close_panel(&ui);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_undo(move || {
        if let Some(ui) = weak.upgrade() {
            session::undo(&ui, &s);
        }
    });
    let s = send.clone();
    crate::pages::on_toast_action(ui, crate::pages::ToastOwner::Pads, move |ui| {
        session::toast_action(ui, &s);
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_clear(move |index| {
        if let (Some(ui), true) = (weak.upgrade(), valid(&weak, index)) {
            session::clear_pad(&ui, &s, index);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_duplicate(move |index| {
        if let (Some(ui), true) = (weak.upgrade(), valid(&weak, index)) {
            session::duplicate_pad(&ui, &s, index);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_move_to_bank(move |pad, bank, copy| {
        if let Some(ui) = weak.upgrade() {
            session::move_to_bank(&ui, &s, pad, bank, copy);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_drop_on_pad(move |data, target, copy| {
        let (Some(ui), true) = (weak.upgrade(), valid(&weak, target)) else { return };
        if data.has_file_paths() {
            let files: Vec<PathBuf> =
                data.file_paths().map(|p| p.map(Path::to_path_buf).collect()).unwrap_or_default();
            return session::drop_files(&ui, &s, files, target, copy);
        }
        session::drop_on_pad(&ui, &s, data.plain_text().unwrap_or_default().as_str(), target, copy);
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_answer_drop(move |replace| {
        if let Some(ui) = weak.upgrade() {
            session::answer_drop(&ui, &s, replace);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_drop_on_bank(move |data, bank, copy| {
        if let Some(ui) = weak.upgrade() {
            session::drop_on_bank(&ui, &s, data.plain_text().unwrap_or_default().as_str(), bank, copy);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_export_board(move |all| {
        if let Some(ui) = weak.upgrade() {
            boards::export(&ui, &s, all);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_save_sound(move |index, cut| {
        if let (Some(ui), true) = (weak.upgrade(), valid(&weak, index)) {
            save::start(&ui, &s, crate::pad_save::Target::Pad(index), cut);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_save_bank(move |cut| {
        let Some(ui) = weak.upgrade() else { return };
        if let Ok(bank) = usize::try_from(ui.global::<PadsPage>().get_bank()) {
            save::start(&ui, &s, crate::pad_save::Target::Bank(bank), cut);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_save_board(move |cut| {
        if let Some(ui) = weak.upgrade() {
            save::start(&ui, &s, crate::pad_save::Target::All, cut);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_import_board(move || {
        if let Some(ui) = weak.upgrade() {
            boards::import(&ui, &s);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_import_options_changed(move || {
        if let Some(ui) = weak.upgrade() {
            boards::options_changed(&ui, &s);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_import_confirm(move || {
        if let Some(ui) = weak.upgrade() {
            boards::confirm(&ui, &s);
        }
    });
    let weak = ui.as_weak();
    page.on_import_cancel(move || {
        if let Some(ui) = weak.upgrade() {
            boards::cancel_import(&ui);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_list_unused(move || {
        if let Some(ui) = weak.upgrade() {
            boards::list_unused(&ui, &s);
        }
    });
    let weak = ui.as_weak();
    page.on_unused_toggle(move |i, on| {
        if let Some(ui) = weak.upgrade() {
            boards::unused_toggle(&ui, i, on);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    page.on_unused_delete(move || {
        if let Some(ui) = weak.upgrade() {
            boards::unused_delete(&ui, &s);
        }
    });
    let weak = ui.as_weak();
    page.on_unused_close(move || {
        if let Some(ui) = weak.upgrade() {
            boards::unused_close(&ui);
        }
    });
    sounds::wire(ui, send.clone(), picker);
    if first_time(ui, |s| &mut s.transfer) {
        demo::apply(ui, &send);
    }
}

/// Shows the progress of a sound file assignment or download. Once a file has been sent or
/// read, the waveform of that pad is looked up again.
pub fn show_transfer(ui: &AppWindow, update: &TransferUpdate) {
    let page = ui.global::<PadsPage>();
    let detail: SharedString = update.detail.as_str().into();
    match update.kind {
        TransferKind::Assign => {
            page.set_transfer_pad(update.pad_index);
            page.set_transfer_stage(update.stage.code());
            page.set_transfer_detail(detail);
        }
        TransferKind::Fetch => {
            page.set_fetch_pad(update.pad_index);
            page.set_fetch_stage(update.stage.code());
            page.set_fetch_detail(detail);
        }
    }
    page.set_transfer_busy(!update.stage.is_final());
    if update.stage == Stage::Done && page.get_wave_pad() == update.pad_index {
        page.set_wave_state(trim::WAVE_UNKNOWN);
        let file_path = usize::try_from(update.pad_index)
            .ok()
            .and_then(|i| page.get_pads().row_data(i))
            .map(|row| row.file_path)
            .unwrap_or_default();
        page.invoke_inspect(update.pad_index, file_path);
    }
}

#[cfg(test)]
mod tests {
    use super::longest_word;

    #[test]
    fn the_longest_word_is_the_one_with_the_most_characters() {
        assert_eq!(longest_word("Megaphone"), "Megaphone");
        assert_eq!(longest_word("Voice Disguise"), "Disguise");
        assert_eq!(longest_word("Grosse  Été"), "Grosse");
        assert_eq!(longest_word("Applaudissements nourris"), "Applaudissements");
        assert_eq!(longest_word(""), "");
    }
}
