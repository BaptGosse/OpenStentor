//! Smart pads: the `SOUNDPADS/PAD` nodes, their banks and the writes that edit them.
//!
//! The console keeps one `PAD` child per configured pad, in creation order. `padIdx` is the
//! global position (bank `padIdx / n`, slot `padIdx % n` with `n` pads per bank: 8 on a Pro II, 6 on a Duo, see [`Grid`]); the child index in `SOUNDPADS` is
//! unrelated to it. Each pad may also have an `EFFECTS_PARAMETERS` node under `PADEFFECTS`,
//! matched by `effectsIdx`. Sequences follow recorded exchanges (firmware 1.7.7).

use std::collections::BTreeSet;

use openstentor_protocol::{Change, Node, Value, apply};

pub mod ops;
pub mod options;

pub const BANKS: usize = 8;
/// Pads per bank of the largest console (the Pro II). A Duo has 6: use [`Grid`] or
/// `Layout::pads_per_bank` for the connected console, and this only as an upper bound.
pub const PADS_PER_BANK: usize = 8;
/// Pads of the largest console (the Pro II); see [`PADS_PER_BANK`].
pub const PAD_COUNT: usize = BANKS * PADS_PER_BANK;

/// How `padIdx` is cut into banks on the connected console: `padIdx = bank * per_bank + slot`,
/// with the slots numbered column by column on both models. The last bank holds the factory
/// video pads. The free functions [`slot_of`] and [`pad_index`] are the Pro II's grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    per_bank: usize,
}

impl Grid {
    pub const PRO_II: Grid = Grid { per_bank: 8 };
    pub const DUO: Grid = Grid { per_bank: 6 };

    /// A grid of `per_bank` pads per bank, at least 1 and at most [`PADS_PER_BANK`].
    pub fn new(per_bank: usize) -> Grid {
        Grid { per_bank: per_bank.clamp(1, PADS_PER_BANK) }
    }

    /// The grid of the console whose state is `tree`; the Pro II's when the model is not known.
    pub fn of(tree: &Node) -> Grid {
        use crate::codes::Coded;
        let model = tree
            .children_named("SYSTEM")
            .next()
            .and_then(|(_, system)| <crate::layout::Model as Coded>::read(system, "boardType"));
        model.map_or(Grid::PRO_II, |m| Grid::new(m.pads_per_bank()))
    }

    pub fn per_bank(self) -> usize {
        self.per_bank
    }

    /// Pads of the console, video pads included.
    pub fn count(self) -> usize {
        BANKS * self.per_bank
    }

    /// `(bank, slot)` of a global pad index.
    pub fn slot_of(self, pad_index: i32) -> Option<(usize, usize)> {
        let i = usize::try_from(pad_index).ok().filter(|i| *i < self.count())?;
        Some((i / self.per_bank, i % self.per_bank))
    }

    pub fn pad_index(self, bank: usize, slot: usize) -> Option<i32> {
        (bank < BANKS && slot < self.per_bank).then(|| (bank * self.per_bank + slot) as i32)
    }

    /// Whether `pad_index` is a pad of this console.
    pub fn contains(self, pad_index: i32) -> bool {
        self.slot_of(pad_index).is_some()
    }

    /// Slots in the order a screen draws them row by row, for a bank shown in `columns` columns.
    /// The numbering is column-major on both models: a slot grows down a column first, so with two
    /// columns a Pro II reads `0, 4, 1, 5, 2, 6, 3, 7` and a Duo `0, 3, 1, 4, 2, 5`.
    pub fn display_slots(self, columns: usize) -> Vec<usize> {
        let columns = columns.clamp(1, self.per_bank);
        let rows = self.per_bank.div_ceil(columns);
        (0..rows)
            .flat_map(|r| (0..columns).map(move |c| c * rows + r))
            .filter(|s| *s < self.per_bank)
            .collect()
    }

    /// Global indices of the pads of `bank`, in slot order; empty for a bank that does not exist.
    pub fn bank_indices(self, bank: usize) -> Vec<i32> {
        (0..self.per_bank).filter_map(|slot| self.pad_index(bank, slot)).collect()
    }
}
/// Number of entries in the console's pad colour palette.
pub const PALETTE_SIZE: i32 = 12;
/// `padColourIndex` of pads drawn without a palette colour (video sync pads).
pub const NO_COLOUR: i32 = -1;
/// Directory of pad audio files on the console's internal storage.
pub const PAD_STORAGE_ROOT: &str = "/Application/emmc-data/pads";

/// `padType`. 5 (CallMe quick dial) and 7 (Icecast stream) stay `Other`: see [`CALL_ME`] and [`ICECAST`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadType {
    Empty,
    Sound,
    Effect,
    Mixer,
    Trigger,
    Video,
    Other(i32),
}

/// `padType` of a CallMe quick dial pad.
pub const CALL_ME: i32 = 5;
/// `padType` of an Icecast stream pad (decoded).
pub const ICECAST: i32 = 7;

impl PadType {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => PadType::Empty,
            1 => PadType::Sound,
            2 => PadType::Effect,
            3 => PadType::Mixer,
            4 => PadType::Trigger,
            6 => PadType::Video,
            other => PadType::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            PadType::Empty => 0,
            PadType::Sound => 1,
            PadType::Effect => 2,
            PadType::Mixer => 3,
            PadType::Trigger => 4,
            PadType::Video => 6,
            PadType::Other(raw) => raw,
        }
    }
}

/// `padPlayMode`: 0 toggle (one press starts, the next stops), 1 hold (plays while pressed),
/// 2 one shot (a press restarts it; no loop).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayMode {
    Toggle,
    Hold,
    OneShot,
    Other(i32),
}

impl PlayMode {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => PlayMode::Toggle,
            1 => PlayMode::Hold,
            2 => PlayMode::OneShot,
            other => PlayMode::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            PlayMode::Toggle => 0,
            PlayMode::Hold => 1,
            PlayMode::OneShot => 2,
            PlayMode::Other(raw) => raw,
        }
    }
}

/// `padColourIndex`. The RGB values of the palette are unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadColour {
    None,
    Palette(u8),
    Other(i32),
}

impl PadColour {
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            NO_COLOUR => PadColour::None,
            0..PALETTE_SIZE => PadColour::Palette(raw as u8),
            other => PadColour::Other(other),
        }
    }

    pub fn raw(self) -> i32 {
        match self {
            PadColour::None => NO_COLOUR,
            PadColour::Palette(i) => i32::from(i),
            PadColour::Other(raw) => raw,
        }
    }
}

/// Colour given to a new pad.
pub fn default_colour(pad_index: i32) -> i32 {
    pad_index.rem_euclid(PALETTE_SIZE)
}

/// Trim and fade points of a sound pad, as fractions of the file (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope {
    pub start: f64,
    pub fade_in: f64,
    pub fade_out: f64,
    pub stop: f64,
}

/// `padMixerBackChannel*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BackChannel {
    pub mic2: bool,
    pub mic3: bool,
    pub mic4: bool,
    pub usb1_comms: bool,
    pub usb2_main: bool,
    pub bluetooth: bool,
    pub call_me1: bool,
    pub call_me2: bool,
    pub call_me3: bool,
}

/// `padMixer*`. Mode values are kept raw.
#[derive(Clone, Debug, PartialEq)]
pub struct MixerSettings {
    pub mode: i32,
    pub trigger_mode: i32,
    pub censor_custom: bool,
    pub censor_file_path: String,
    pub fade_in_seconds: f64,
    pub fade_out_seconds: f64,
    pub fade_exclude_host: bool,
    pub back_channel: BackChannel,
}

/// `padSIP*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SipSettings {
    pub phone_book_entry: i32,
    pub call_slot: i32,
    pub flash_state: i32,
    pub qd_lock: bool,
}

/// `padTrigger*`: the MIDI message a pad sends. Enumerations are kept raw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MidiTrigger {
    pub mode: i32,
    pub send: i32,
    pub kind: i32,
    pub custom: bool,
    pub control: i32,
    pub channel: i32,
    pub on: i32,
    pub off: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pad {
    pub path: Vec<usize>,
    pub index: i32,
    pub name: String,
    pub colour: i32,
    pub active: bool,
    pub looped: bool,
    pub replay: bool,
    pub kind: PadType,
    pub progress: f64,
    pub file_path: String,
    pub play_mode: PlayMode,
    pub envelope: Envelope,
    pub mixer: MixerSettings,
    pub rcv_sync_pad_type: i32,
    pub effect_input: i32,
    pub effect_trigger_mode: i32,
    pub sip: SipSettings,
    pub trigger: MidiTrigger,
    pub is_internal: bool,
    pub gain: f64,
}

impl Pad {
    pub fn bank(&self) -> Option<usize> {
        slot_of(self.index).map(|(bank, _)| bank)
    }

    pub fn slot(&self) -> Option<usize> {
        slot_of(self.index).map(|(_, slot)| slot)
    }

    /// Bank of this pad on the console whose pads are numbered by `grid`.
    pub fn bank_in(&self, grid: Grid) -> Option<usize> {
        grid.slot_of(self.index).map(|(bank, _)| bank)
    }

    pub fn slot_in(&self, grid: Grid) -> Option<usize> {
        grid.slot_of(self.index).map(|(_, slot)| slot)
    }

    pub fn colour(&self) -> PadColour {
        PadColour::from_raw(self.colour)
    }

    /// Directory number in `padFilePath` (`pads/N/file`), if it follows the console's layout.
    pub fn storage_slot(&self) -> Option<u32> {
        storage_slot_of(&self.file_path)
    }
}

/// Folder number of a `pads/N/file` path, if it follows the console's layout.
pub fn storage_slot_of(file_path: &str) -> Option<u32> {
    let rest = file_path.strip_prefix(PAD_STORAGE_ROOT)?.strip_prefix('/')?;
    let (dir, file) = rest.split_once('/')?;
    if file.is_empty() || file.contains('/') {
        return None;
    }
    dir.parse().ok()
}

/// Every audio file path a `PAD` of `tree` refers to (`padFilePath`, `padMixerCensorFilePath`).
pub fn referenced_paths(tree: &Node) -> BTreeSet<String> {
    let Some((_, list)) = tree.find("SOUNDPADS") else { return BTreeSet::new() };
    list.children_named("PAD")
        .flat_map(|(_, node)| ["padFilePath", "padMixerCensorFilePath"].map(|k| text(node, k)))
        .filter(|p| !p.is_empty())
        .collect()
}

/// `(bank, slot)` of a global pad index on a Pro II; see [`Grid::slot_of`] for the other models.
pub fn slot_of(pad_index: i32) -> Option<(usize, usize)> {
    Grid::PRO_II.slot_of(pad_index)
}

/// Global pad index on a Pro II; see [`Grid::pad_index`] for the other models.
pub fn pad_index(bank: usize, slot: usize) -> Option<i32> {
    Grid::PRO_II.pad_index(bank, slot)
}

/// Directory holding the audio file of a pad (`pads/1` for pad 0).
pub fn storage_dir(pad_index: i32) -> String {
    format!("{PAD_STORAGE_ROOT}/{}", i64::from(pad_index) + 1)
}

pub fn storage_file_path(pad_index: i32, file_name: &str) -> String {
    format!("{}/{file_name}", storage_dir(pad_index))
}

fn int(node: &Node, key: &str, default: i32) -> i32 {
    node.prop(key).and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok()).unwrap_or(default)
}

fn boolean(node: &Node, key: &str) -> bool {
    node.prop(key).and_then(Value::as_bool).unwrap_or(false)
}

fn double(node: &Node, key: &str, default: f64) -> f64 {
    node.prop(key).and_then(Value::as_f64).unwrap_or(default)
}

fn text(node: &Node, key: &str) -> String {
    node.prop(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// Reads one `PAD` node; missing properties take the values of a new pad.
pub fn parse_pad(node: &Node, path: Vec<usize>) -> Pad {
    let index = int(node, "padIdx", -1);
    Pad {
        path,
        index,
        name: text(node, "padName"),
        colour: int(node, "padColourIndex", 0),
        active: boolean(node, "padActive"),
        looped: boolean(node, "padLoop"),
        replay: boolean(node, "padReplay"),
        kind: PadType::from_raw(int(node, "padType", 0)),
        progress: double(node, "padProgress", 0.0),
        file_path: text(node, "padFilePath"),
        play_mode: PlayMode::from_raw(int(node, "padPlayMode", 0)),
        envelope: Envelope {
            start: double(node, "padEnvStart", 0.0),
            fade_in: double(node, "padEnvFadeIn", 0.0),
            fade_out: double(node, "padEnvFadeOut", 0.0),
            stop: double(node, "padEnvStop", 0.0),
        },
        mixer: MixerSettings {
            mode: int(node, "padMixerMode", 0),
            trigger_mode: int(node, "padMixerTriggerMode", 0),
            censor_custom: boolean(node, "padMixerCensorCustom"),
            censor_file_path: text(node, "padMixerCensorFilePath"),
            fade_in_seconds: double(node, "padMixerFadeInSeconds", 0.0),
            fade_out_seconds: double(node, "padMixerFadeOutSeconds", 0.0),
            fade_exclude_host: boolean(node, "padMixerFadeExcludeHost"),
            back_channel: BackChannel {
                mic2: boolean(node, "padMixerBackChannelMic2"),
                mic3: boolean(node, "padMixerBackChannelMic3"),
                mic4: boolean(node, "padMixerBackChannelMic4"),
                usb1_comms: boolean(node, "padMixerBackChannelUsb1Comms"),
                usb2_main: boolean(node, "padMixerBackChannelUsb2Main"),
                bluetooth: boolean(node, "padMixerBackChannelBluetooth"),
                call_me1: boolean(node, "padMixerBackChannelCallMe1"),
                call_me2: boolean(node, "padMixerBackChannelCallMe2"),
                call_me3: boolean(node, "padMixerBackChannelCallMe3"),
            },
        },
        rcv_sync_pad_type: int(node, "padRCVSyncPadType", 0),
        effect_input: int(node, "padEffectInput", 0),
        effect_trigger_mode: int(node, "padEffectTriggerMode", 0),
        sip: SipSettings {
            phone_book_entry: int(node, "padSIPPhoneBookEntry", 0),
            call_slot: int(node, "padSIPCallSlot", 0),
            flash_state: int(node, "padSIPFlashState", 0),
            qd_lock: boolean(node, "padSIPQdLock"),
        },
        trigger: MidiTrigger {
            mode: int(node, "padTriggerMode", 1),
            send: int(node, "padTriggerSend", 2),
            kind: int(node, "padTriggerType", 0),
            custom: boolean(node, "padTriggerCustom"),
            control: int(node, "padTriggerControl", index.max(0)),
            channel: int(node, "padTriggerChannel", 1),
            on: int(node, "padTriggerOn", 127),
            off: int(node, "padTriggerOff", 0),
        },
        is_internal: boolean(node, "padIsInternal"),
        gain: double(node, "padGain", -12.0),
    }
}

fn soundpads(tree: &Node) -> Option<(Vec<usize>, &Node)> {
    tree.find("SOUNDPADS")
}

/// Every `PAD` node, in tree order.
pub fn pads(tree: &Node) -> Vec<Pad> {
    let Some((base, list)) = soundpads(tree) else { return Vec::new() };
    list.children_named("PAD")
        .map(|(i, node)| {
            let mut path = base.clone();
            path.push(i);
            parse_pad(node, path)
        })
        .collect()
}

pub fn find_pad(tree: &Node, pad_index: i32) -> Option<Pad> {
    pads(tree).into_iter().find(|p| p.index == pad_index)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bank {
    pub index: usize,
    /// One entry per slot of the console: 8 on a Pro II, 6 on a Duo.
    pub slots: Vec<Option<Pad>>,
}

/// The eight banks of the tree, each with the slots of the connected console.
pub fn banks(tree: &Node) -> Vec<Bank> {
    group_by_grid(Grid::of(tree), pads(tree))
}

/// [`group_by_grid`] on a Pro II's grid.
pub fn group_by_bank(pads: Vec<Pad>) -> Vec<Bank> {
    group_by_grid(Grid::PRO_II, pads)
}

/// Places pads in their bank and slot; out-of-range indices are dropped and, when two pads
/// share an index, the first one wins.
pub fn group_by_grid(grid: Grid, pads: Vec<Pad>) -> Vec<Bank> {
    let mut banks: Vec<Bank> =
        (0..BANKS).map(|index| Bank { index, slots: vec![None; grid.per_bank()] }).collect();
    for pad in pads {
        let Some((bank, slot)) = grid.slot_of(pad.index) else { continue };
        let cell = &mut banks[bank].slots[slot];
        if cell.is_none() {
            *cell = Some(pad);
        }
    }
    banks
}

/// `GUI.selectedBank`.
pub fn selected_bank(tree: &Node) -> Option<usize> {
    let (_, gui) = tree.find("GUI")?;
    gui.prop("selectedBank").and_then(Value::as_i64).and_then(|b| usize::try_from(b).ok())
}

/// One `PHYSICALINTERFACE/PADBUTTON`. Matching buttons to `padIdx` by order is unverified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PadButton {
    pub index: usize,
    pub path: Vec<usize>,
    pub pressed: bool,
    pub preview: bool,
}

pub fn pad_buttons(tree: &Node) -> Vec<PadButton> {
    let Some((base, panel)) = tree.find("PHYSICALINTERFACE") else { return Vec::new() };
    panel
        .children_named("PADBUTTON")
        .enumerate()
        .map(|(index, (i, node))| {
            let mut path = base.clone();
            path.push(i);
            PadButton {
                index,
                path,
                pressed: boolean(node, "padButtonPressed"),
                preview: boolean(node, "padButtonPreview"),
            }
        })
        .collect()
}

fn set(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

/// `padFilePath`: the file the pad plays, as the console sees it.
pub fn file_path_write(pad: &Pad, console_path: &str) -> Change {
    set(&pad.path, "padFilePath", Value::String(console_path.into()))
}

pub fn rename_write(pad: &Pad, name: &str) -> Change {
    set(&pad.path, "padName", Value::String(name.into()))
}

pub fn colour_write(pad: &Pad, colour: i32) -> Change {
    set(&pad.path, "padColourIndex", Value::Int(colour))
}

pub fn play_mode_write(pad: &Pad, mode: PlayMode) -> Change {
    set(&pad.path, "padPlayMode", Value::Int(mode.raw()))
}

pub fn loop_write(pad: &Pad, on: bool) -> Change {
    set(&pad.path, "padLoop", Value::Bool(on))
}

pub fn replay_write(pad: &Pad, on: bool) -> Change {
    set(&pad.path, "padReplay", Value::Bool(on))
}

/// `padGain` in dB; `None` for a value that is not finite.
pub fn gain_write(pad: &Pad, gain_db: f64) -> Option<Change> {
    gain_db.is_finite().then(|| set(&pad.path, "padGain", Value::Double(gain_db)))
}

/// Writes for the envelope points that differ from the pad's. Points are clamped to 0..=1;
/// non-finite points are ignored.
pub fn envelope_writes(pad: &Pad, envelope: Envelope) -> Vec<Change> {
    [
        ("padEnvStart", pad.envelope.start, envelope.start),
        ("padEnvFadeIn", pad.envelope.fade_in, envelope.fade_in),
        ("padEnvFadeOut", pad.envelope.fade_out, envelope.fade_out),
        ("padEnvStop", pad.envelope.stop, envelope.stop),
    ]
    .into_iter()
    .filter(|(_, _, new)| new.is_finite())
    .map(|(name, old, new)| (name, old, new.clamp(0.0, 1.0)))
    .filter(|(_, old, new)| old != new)
    .map(|(name, _, new)| set(&pad.path, name, Value::Double(new)))
    .collect()
}

/// Writes for the MIDI trigger fields that differ from the pad's, in the console's property
/// order. Channel is clamped to 1..=16, control and velocities to 0..=127.
pub fn trigger_writes(pad: &Pad, trigger: MidiTrigger) -> Vec<Change> {
    let old = pad.trigger;
    let new = MidiTrigger {
        control: trigger.control.clamp(0, 127),
        channel: trigger.channel.clamp(1, 16),
        on: trigger.on.clamp(0, 127),
        off: trigger.off.clamp(0, 127),
        ..trigger
    };
    let int = |name: &str, old: i32, new: i32| (old != new).then(|| set(&pad.path, name, Value::Int(new)));
    [
        int("padTriggerMode", old.mode, new.mode),
        int("padTriggerSend", old.send, new.send),
        int("padTriggerType", old.kind, new.kind),
        (old.custom != new.custom).then(|| set(&pad.path, "padTriggerCustom", Value::Bool(new.custom))),
        int("padTriggerControl", old.control, new.control),
        int("padTriggerChannel", old.channel, new.channel),
        int("padTriggerOn", old.on, new.on),
        int("padTriggerOff", old.off, new.off),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub fn selected_bank_write(tree: &Node, bank: usize) -> Option<Change> {
    if bank >= BANKS {
        return None;
    }
    let (path, _) = tree.find("GUI")?;
    Some(set(&path, "selectedBank", Value::Int(bank as i32)))
}

/// `SYSTEM.transferModeType`: 2 while the pads are edited, 0 after.
pub fn transfer_mode_write(tree: &Node, mode: i32) -> Option<Change> {
    let (path, _) = tree.find("SYSTEM")?;
    Some(set(&path, "transferModeType", Value::Int(mode)))
}

/// `SYSTEM.remountPadStorage = true`, sent after a sound pad is removed.
pub fn remount_pad_storage_write(tree: &Node) -> Option<Change> {
    let (path, _) = tree.find("SYSTEM")?;
    Some(set(&path, "remountPadStorage", Value::Bool(true)))
}

/// Properties of a new pad, in the order they are sent.
pub fn new_pad_properties(pad_index: i32) -> Vec<(&'static str, Value)> {
    let off = || Value::Bool(false);
    let zero = || Value::Double(0.0);
    let empty = || Value::String(String::new());
    vec![
        ("padColourIndex", Value::Int(0)),
        ("padActive", off()),
        ("padLoop", off()),
        ("padReplay", off()),
        ("padType", Value::Int(0)),
        ("padName", empty()),
        ("padProgress", zero()),
        ("padFilePath", empty()),
        ("padPlayMode", Value::Int(0)),
        ("padEnvStart", zero()),
        ("padEnvFadeIn", zero()),
        ("padEnvFadeOut", zero()),
        ("padEnvStop", zero()),
        ("padMixerMode", Value::Int(0)),
        ("padMixerTriggerMode", Value::Int(0)),
        ("padMixerCensorCustom", off()),
        ("padMixerCensorFilePath", empty()),
        ("padMixerFadeInSeconds", zero()),
        ("padMixerFadeOutSeconds", zero()),
        ("padMixerFadeExcludeHost", off()),
        ("padMixerBackChannelMic2", off()),
        ("padMixerBackChannelMic3", off()),
        ("padMixerBackChannelMic4", off()),
        ("padMixerBackChannelUsb1Comms", off()),
        ("padMixerBackChannelUsb2Main", off()),
        ("padMixerBackChannelBluetooth", off()),
        ("padMixerBackChannelCallMe1", off()),
        ("padMixerBackChannelCallMe2", off()),
        ("padMixerBackChannelCallMe3", off()),
        ("padRCVSyncPadType", Value::Int(0)),
        ("padEffectInput", Value::Int(0)),
        ("padEffectTriggerMode", Value::Int(0)),
        ("padSIPPhoneBookEntry", Value::Int(0)),
        ("padSIPCallSlot", Value::Int(0)),
        ("padSIPFlashState", Value::Int(0)),
        ("padSIPQdLock", off()),
        ("padTriggerMode", Value::Int(1)),
        ("padTriggerSend", Value::Int(2)),
        ("padTriggerType", Value::Int(0)),
        ("padTriggerCustom", off()),
        ("padTriggerControl", Value::Int(pad_index)),
        ("padTriggerChannel", Value::Int(1)),
        ("padTriggerOn", Value::Int(127)),
        ("padTriggerOff", Value::Int(0)),
        ("padIsInternal", off()),
        ("padGain", Value::Double(-12.0)),
        ("padIdx", Value::Int(pad_index)),
    ]
}

/// Properties of a new `EFFECTS_PARAMETERS` node, in the order they are sent.
pub fn new_effects_properties(pad_index: i32) -> Vec<(&'static str, Value)> {
    let off = || Value::Bool(false);
    vec![
        ("reverbOn", off()),
        ("reverbMix", Value::Double(0.5)),
        ("reverbLowCut", Value::Double(0.6661456227302551)),
        ("reverbHighCut", Value::Double(0.3333245515823364)),
        ("reverbModel", Value::Double(0.6000000238418579)),
        ("echoOn", off()),
        ("echoLowCut", Value::Double(0.5)),
        ("echoHighCut", Value::Double(0.5)),
        ("echoDelay", Value::Double(0.16500000655651093)),
        ("echoMix", Value::Double(0.5)),
        ("echoDecay", Value::Double(0.5)),
        ("pitchShiftOn", off()),
        ("pitchShiftSemitones", Value::Double(7.0)),
        ("distortionOn", off()),
        ("distortionIntensity", Value::Double(0.699999988079071)),
        ("robotOn", off()),
        ("robotMix", Value::Double(0.0)),
        ("robotLevel", Value::Double(0.0)),
        ("voiceDisguiseOn", off()),
        ("effectsIdx", Value::Int(pad_index)),
    ]
}

/// Name given to a new pad of this type.
pub fn default_name(kind: PadType, pad_index: i32) -> String {
    let number = i64::from(pad_index) + 1;
    match kind {
        PadType::Sound => format!("Sound {number}"),
        PadType::Effect => format!("Effect{number}"),
        PadType::Mixer => format!("Mixer{number}"),
        PadType::Trigger => format!("Trigger{number}"),
        PadType::Video => "RCV Input 1".into(),
        PadType::Empty | PadType::Other(_) => String::new(),
    }
}

/// What to create: global index, type, name and colour.
#[derive(Clone, Debug, PartialEq)]
pub struct NewPad {
    pub index: i32,
    pub kind: PadType,
    pub name: String,
    pub colour: i32,
}

impl NewPad {
    /// A pad with its default name and colour.
    pub fn with_defaults(index: i32, kind: PadType) -> Self {
        NewPad { index, kind, name: default_name(kind, index), colour: default_colour(index) }
    }
}

/// The `EFFECTS_PARAMETERS` node of a pad under `PADEFFECTS`, with its path.
pub fn effects_parameters(tree: &Node, pad_index: i32) -> Option<(Vec<usize>, &Node)> {
    let (base, list) = tree.find("PADEFFECTS")?;
    list.children_named("EFFECTS_PARAMETERS")
        .find(|(_, n)| n.prop("effectsIdx").and_then(Value::as_i64) == Some(i64::from(pad_index)))
        .map(|(i, n)| {
            let mut path = base.clone();
            path.push(i);
            (path, n)
        })
}

fn effects_block(tree: &Node, pad_index: i32) -> Vec<Change> {
    let Some((base, list)) = tree.find("PADEFFECTS") else { return Vec::new() };
    if effects_parameters(tree, pad_index).is_some() {
        return Vec::new();
    }
    let index = list.children.len();
    let mut path = base.clone();
    path.push(index);
    let mut out = vec![Change::ChildAdded { path: base, index, node: Node::new("EFFECTS_PARAMETERS") }];
    out.extend(new_effects_properties(pad_index).into_iter().map(|(k, v)| set(&path, k, v)));
    out
}

fn base_block(list_path: &[usize], index: usize, pad_index: i32) -> Vec<Change> {
    let mut path = list_path.to_vec();
    path.push(index);
    let mut out = vec![Change::ChildAdded { path: list_path.to_vec(), index, node: Node::new("PAD") }];
    out.extend(new_pad_properties(pad_index).into_iter().map(|(k, v)| set(&path, k, v)));
    out
}

fn type_block(path: &[usize], pad: &NewPad) -> Vec<Change> {
    let name = set(path, "padName", Value::String(pad.name.clone()));
    let kind = set(path, "padType", Value::Int(pad.kind.raw()));
    let mut out = match pad.kind {
        PadType::Sound => vec![
            kind,
            name,
            set(path, "padEnvStop", Value::Double(1.0)),
            set(path, "padEnvFadeOut", Value::Double(1.0)),
        ],
        PadType::Effect => vec![
            set(path, "padEffectTriggerMode", Value::Int(1)),
            set(path, "padActive", Value::Bool(true)),
            kind,
            name,
        ],
        _ => vec![kind, name],
    };
    out.push(set(path, "padColourIndex", Value::Int(pad.colour)));
    out
}

fn pad_position<'a>(tree: &'a Node, pad: &'a Pad) -> Option<(&'a [usize], usize, &'a Node)> {
    let (index, list_path) = pad.path.split_last()?;
    let (expected, list) = soundpads(tree)?;
    let node = list.children.get(*index)?;
    (list_path == expected.as_slice() && node.name == "PAD").then_some((list_path, *index, list))
}

/// Full sequence creating a pad: an empty `PAD` appended to `SOUNDPADS`, its default
/// properties, the pad's `EFFECTS_PARAMETERS` when missing, then type, name and colour.
/// `None` if `SOUNDPADS` is missing, the index is out of range or already used.
pub fn create_pad_writes(tree: &Node, pad: &NewPad) -> Option<Vec<Change>> {
    Grid::of(tree).slot_of(pad.index)?;
    if find_pad(tree, pad.index).is_some() {
        return None;
    }
    let (list_path, list) = soundpads(tree)?;
    let index = list.children.len();
    let mut path = list_path.clone();
    path.push(index);
    let mut out = base_block(&list_path, index, pad.index);
    out.extend(effects_block(tree, pad.index));
    out.extend(type_block(&path, pad));
    Some(out)
}

/// Removes a pad: `ChildRemoved`, then a storage remount for a
/// sound pad. The console removes an effect pad's `EFFECTS_PARAMETERS` by itself.
/// `None` if `pad.path` no longer points at a `PAD` of `SOUNDPADS`.
pub fn clear_pad_writes(tree: &Node, pad: &Pad) -> Option<Vec<Change>> {
    let (list_path, index, _) = pad_position(tree, pad)?;
    let mut out = vec![Change::ChildRemoved { path: list_path.to_vec(), index }];
    if pad.kind == PadType::Sound {
        out.extend(remount_pad_storage_write(tree));
    }
    Some(out)
}

/// Changes a pad's type: the old node is removed and a new one
/// appended; the storage remount of a former sound pad follows the default properties.
/// `None` if the indices differ or `old.path` no longer points at a `PAD` of `SOUNDPADS`.
pub fn replace_pad_writes(tree: &Node, old: &Pad, pad: &NewPad) -> Option<Vec<Change>> {
    if old.index != pad.index {
        return None;
    }
    let (list_path, index, list) = pad_position(tree, old)?;
    let removal = Change::ChildRemoved { path: list_path.to_vec(), index };
    let mut after = Some(tree.clone());
    apply(&mut after, &removal);
    let after = after?;
    let new_index = list.children.len() - 1;
    let mut path = list_path.to_vec();
    path.push(new_index);
    let mut out = vec![removal];
    out.extend(base_block(list_path, new_index, pad.index));
    out.extend(effects_block(&after, pad.index));
    if old.kind == PadType::Sound {
        out.extend(remount_pad_storage_write(tree));
    }
    out.extend(type_block(&path, pad));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_keep_unknown_values() {
        for raw in -3..14 {
            assert_eq!(PadType::from_raw(raw).raw(), raw);
            assert_eq!(PlayMode::from_raw(raw).raw(), raw);
            assert_eq!(PadColour::from_raw(raw).raw(), raw);
        }
        assert_eq!(PadType::from_raw(5), PadType::Other(5));
        assert_eq!(PlayMode::from_raw(3), PlayMode::Other(3));
        assert_eq!(PadColour::from_raw(-1), PadColour::None);
        assert_eq!(PadColour::from_raw(11), PadColour::Palette(11));
        assert_eq!(PadColour::from_raw(12), PadColour::Other(12));
    }

    #[test]
    fn banks_slots_and_storage() {
        assert_eq!(slot_of(0), Some((0, 0)));
        assert_eq!(slot_of(16), Some((2, 0)));
        assert_eq!(slot_of(63), Some((7, 7)));
        assert_eq!(slot_of(64), None);
        assert_eq!(slot_of(-1), None);
        assert_eq!(pad_index(7, 7), Some(63));
        assert_eq!(pad_index(8, 0), None);
        assert_eq!(pad_index(0, 8), None);
        assert_eq!(Grid::DUO.slot_of(0), Some((0, 0)));
        assert_eq!(Grid::DUO.slot_of(6), Some((1, 0)));
        assert_eq!(Grid::DUO.slot_of(47), Some((7, 5)));
        assert_eq!(Grid::DUO.slot_of(48), None);
        assert_eq!(Grid::DUO.pad_index(7, 5), Some(47));
        assert_eq!(Grid::DUO.pad_index(0, 6), None);
        assert_eq!(Grid::DUO.pad_index(8, 0), None);
        assert_eq!(Grid::DUO.count(), 48);
        assert_eq!(Grid::DUO.bank_indices(1), vec![6, 7, 8, 9, 10, 11]);
        assert!(Grid::DUO.bank_indices(8).is_empty());
        assert_eq!(Grid::PRO_II.display_slots(2), vec![0, 4, 1, 5, 2, 6, 3, 7]);
        assert_eq!(Grid::DUO.display_slots(2), vec![0, 3, 1, 4, 2, 5]);
        assert_eq!(Grid::PRO_II.display_slots(4), vec![0, 2, 4, 6, 1, 3, 5, 7]);
        assert_eq!(Grid::DUO.display_slots(3), vec![0, 2, 4, 1, 3, 5]);
        assert_eq!(Grid::DUO.display_slots(0), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(Grid::new(0).per_bank(), 1);
        assert_eq!(Grid::new(20).per_bank(), PADS_PER_BANK);
        assert_eq!(storage_dir(0), "/Application/emmc-data/pads/1");
        assert_eq!(storage_file_path(4, "a.wav"), "/Application/emmc-data/pads/5/a.wav");
    }

    #[test]
    fn default_colours_cycle_through_the_palette() {
        assert_eq!(default_colour(0), 0);
        assert_eq!(default_colour(11), 11);
        assert_eq!(default_colour(12), 0);
        assert_eq!(default_colour(16), 4);
        assert_eq!(default_colour(-1), 11);
    }

    #[test]
    fn a_bare_node_parses_like_a_new_pad() {
        let mut node = Node::new("PAD");
        for (k, v) in new_pad_properties(9) {
            node.set(k, v);
        }
        let mut bare = Node::new("PAD");
        bare.set("padIdx", Value::Int(9));
        assert_eq!(parse_pad(&node, vec![1, 2]), parse_pad(&bare, vec![1, 2]));
    }

    #[test]
    fn storage_slot_follows_the_console_layout() {
        let mut pad = parse_pad(&Node::new("PAD"), vec![0]);
        pad.file_path = "/Application/emmc-data/pads/3/x.wav".into();
        assert_eq!(pad.storage_slot(), Some(3));
        for bad in
            ["", "/Application/emmc-data/pads/3/", "/elsewhere/3/x.wav", "/Application/emmc-data/pads/a/x"]
        {
            pad.file_path = bad.into();
            assert_eq!(pad.storage_slot(), None, "{bad}");
        }
    }
}
