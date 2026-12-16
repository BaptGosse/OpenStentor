use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;

use opencaster_device::controls::{Button, press_writes};
use opencaster_device::pads::{
    self, Envelope, NewPad, PAD_COUNT, PADS_PER_BANK, Pad, PadColour, PadType, PlayMode,
};
use opencaster_protocol::{Change, Node};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::pages::trim;
use crate::worker::{AssignSound, Command as WorkerCommand, Stage, TransferKind, TransferUpdate};
use crate::{AppWindow, PadInfo, PadsPage};

/// The console's 12 pad colours.
pub const PALETTE: [u32; 12] = crate::bridge::PAD_PALETTE;

const UNCOLOURED: u32 = 0x5a5a64;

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

/// The row shown for one pad slot.
pub fn info(index: i32, pad: Option<&Pad>) -> PadInfo {
    let Some(p) = pad else { return empty_info(index) };
    PadInfo {
        index,
        present: true,
        name: p.name.as_str().into(),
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

/// One row per global pad index (bank × 8 + slot).
pub fn rows(tree: &Node) -> Vec<PadInfo> {
    pads::banks(tree)
        .iter()
        .flat_map(|bank| bank.slots.iter().enumerate().map(move |(slot, pad)| (bank.index, slot, pad)))
        .map(|(bank, slot, pad)| info((bank * PADS_PER_BANK + slot) as i32, pad.as_ref()))
        .collect()
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    let page = ui.global::<PadsPage>();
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

/// Writes that give slot `index` a new pad of type `kind`: a creation in an empty slot, or a
/// replacement of a pad that has no type yet. Pads with a type are left alone.
pub fn create_writes(tree: &Node, index: i32, kind: i32) -> Vec<Change> {
    let kind = PadType::from_raw(kind);
    if matches!(kind, PadType::Empty | PadType::Other(_)) {
        return Vec::new();
    }
    let new = NewPad::with_defaults(index, kind);
    match pads::find_pad(tree, index) {
        None => pads::create_pad_writes(tree, &new),
        Some(old) if old.kind == PadType::Empty => pads::replace_pad_writes(tree, &old, &new),
        Some(_) => None,
    }
    .unwrap_or_default()
}

fn on_pad(edit: &Editor, index: i32, f: impl FnOnce(&Node, &Pad) -> Vec<Change> + Send + 'static) {
    edit(Box::new(move |tree| pads::find_pad(tree, index).map(|p| f(tree, &p)).unwrap_or_default()));
}

fn valid(index: i32) -> bool {
    usize::try_from(index).is_ok_and(|i| i < PAD_COUNT)
}

/// Pad selected at start-up, from `OPENCASTER_SELECT_PAD` (a global pad index).
fn preselect(page: &PadsPage) {
    let Some(index) = std::env::var("OPENCASTER_SELECT_PAD").ok().and_then(|v| v.trim().parse::<i32>().ok())
    else {
        return;
    };
    if let Some((bank, slot)) = pads::slot_of(index) {
        page.set_bank(bank as i32);
        page.set_selected_slot(slot as i32);
    }
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<PadsPage>();
    preselect(&page);
    let palette: Vec<Color> = PALETTE.iter().copied().map(color).collect();
    page.set_palette(ModelRc::from(Rc::new(VecModel::from(palette))));

    let e = edit.clone();
    page.on_select_bank(move |bank| {
        if let Ok(bank) = usize::try_from(bank) {
            e(Box::new(move |tree| pads::selected_bank_write(tree, bank).into_iter().collect()));
        }
    });
    let e = edit.clone();
    page.on_press(move |index| {
        if let Ok(index) = usize::try_from(index)
            && index < PAD_COUNT
        {
            e(Box::new(move |tree| press_writes(tree, Button::Pad(index))));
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
    let e = edit.clone();
    page.on_create(move |index, kind| {
        if valid(index) {
            e(Box::new(move |tree| create_writes(tree, index, kind)));
        }
    });
    page.on_clear(move |index| {
        on_pad(&edit, index, move |tree, p| pads::clear_pad_writes(tree, p).unwrap_or_default());
    });
}

/// A file dialog run as a separate program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picker {
    Zenity(PathBuf),
    Kdialog(PathBuf),
}

const AUDIO_PATTERNS: &str = "*.wav *.WAV *.mp3 *.MP3 *.flac *.FLAC *.ogg *.opus *.m4a *.aac *.aif *.aiff";

impl Picker {
    /// zenity or kdialog, whichever is installed.
    pub fn find() -> Option<Picker> {
        opencaster_device::transfer::find_program("zenity")
            .map(Picker::Zenity)
            .or_else(|| opencaster_device::transfer::find_program("kdialog").map(Picker::Kdialog))
    }

    /// Asks for a sound file; blocks until the dialog closes. `None` when cancelled.
    pub fn pick(&self) -> Option<PathBuf> {
        let output = match self {
            Picker::Zenity(program) => Command::new(program)
                .args(["--file-selection", "--title=Choose a sound file"])
                .arg(format!("--file-filter=Audio files | {AUDIO_PATTERNS}"))
                .arg("--file-filter=All files | *")
                .output(),
            Picker::Kdialog(program) => {
                let home = std::env::var_os("HOME").unwrap_or_default();
                Command::new(program)
                    .arg("--getopenfilename")
                    .arg(home)
                    .arg(format!("{AUDIO_PATTERNS}|Audio files"))
                    .output()
            }
        }
        .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let path = text.trim_end_matches(['\n', '\r']);
        (!path.is_empty()).then(|| PathBuf::from(path))
    }
}

/// Sends commands to the connection thread from any thread.
pub type Sender = Arc<dyn Fn(WorkerCommand) + Send + Sync>;

/// Connects the sound file controls. Without a picker, the page shows a path field instead.
pub fn wire_transfer(ui: &AppWindow, send: Sender, picker: Option<Picker>) {
    let page = ui.global::<PadsPage>();
    page.set_can_browse(picker.is_some());
    let s = send.clone();
    page.on_assign_path(move |index, typed, path| {
        let path = path.trim();
        if valid(index) && !path.is_empty() {
            s(WorkerCommand::AssignSound(AssignSound {
                pad_index: index,
                source: PathBuf::from(path),
                typed_name: typed.to_string(),
            }));
        }
    });
    let s = send.clone();
    page.on_browse(move |index, typed| {
        let (Some(picker), true) = (picker.clone(), valid(index)) else { return };
        let s = s.clone();
        let typed = typed.to_string();
        std::thread::spawn(move || {
            if let Some(source) = picker.pick() {
                s(WorkerCommand::AssignSound(AssignSound { pad_index: index, source, typed_name: typed }));
            }
        });
    });
    page.on_cancel_transfer(move || send(WorkerCommand::CancelTransfer));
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
