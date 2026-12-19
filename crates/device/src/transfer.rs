//! Sending a sound file from the computer to a pad.
//!
//! With `SYSTEM.transferModeType = 2` the console exposes its pad storage as a USB mass-storage
//! device (vendor `Linux`, model `File-Stor Gadget`): a FAT32 volume holding `pads/N/*.wav`, where
//! `N` is `padIdx + 1`. Its own controls are blocked until `transferModeType` goes back to 0, so
//! every sequence that enters transfer mode must end with [`leave_writes`] or [`finish_writes`].
//! `SYSTEM.remountPadStorage = true` is sent after changing files.
//!
//! Nothing here deletes files: a new file never replaces an existing one, it gets a free name.

use openstentor_i18n::{self as i18n, tr, tr_noop};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use openstentor_protocol::{Change, Node, Value, apply};

use crate::pads::{self, NewPad, PAD_STORAGE_ROOT, Pad, PadType};
use crate::place::{Doubt, Owner};
use crate::platform;

pub const TRANSFER_ON: i32 = 2;
pub const TRANSFER_OFF: i32 = 0;
/// `transferModeType` that lends the SD card (recordings) to the computer.
pub const TRANSFER_SD: i32 = 1;

/// Which of the console's volumes a transfer session works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeKind {
    /// The internal pad storage (`transferModeType` 2): readable and writable.
    PadStorage,
    /// The SD card with the recordings (`transferModeType` 1): OpenStentor only reads it.
    SdCard,
}

impl VolumeKind {
    /// Value of `SYSTEM.transferModeType` that exposes the volume.
    pub fn mode(self) -> i32 {
        match self {
            VolumeKind::PadStorage => TRANSFER_ON,
            VolumeKind::SdCard => TRANSFER_SD,
        }
    }

    pub fn writable(self) -> bool {
        self == VolumeKind::PadStorage
    }

    /// The volume a value of `transferModeType` exposes, if any.
    pub fn of_mode(mode: i32) -> Option<VolumeKind> {
        [VolumeKind::PadStorage, VolumeKind::SdCard].into_iter().find(|v| v.mode() == mode)
    }
}

/// Enters the transfer mode of `volume` without touching any pad.
pub fn enter_volume_writes(tree: &Node, volume: VolumeKind) -> Result<Vec<Change>, Error> {
    pads::transfer_mode_write(tree, volume.mode())
        .map(|w| vec![w])
        .ok_or_else(|| Error::Console(tr!("the console state has no SYSTEM node")))
}

/// Leaves the transfer mode of `volume`: the pad storage is remounted first, the SD card is
/// simply handed back.
pub fn leave_volume_writes(tree: &Node, volume: VolumeKind) -> Vec<Change> {
    match volume {
        VolumeKind::PadStorage => leave_writes(tree),
        VolumeKind::SdCard => pads::transfer_mode_write(tree, TRANSFER_OFF).into_iter().collect(),
    }
}

/// Format of the console's own pad files: PCM, 48 kHz, 24 bits, stereo.
pub const SAMPLE_RATE: u32 = 48_000;
pub const BITS_PER_SAMPLE: u16 = 24;
pub const CHANNELS: u16 = 2;
const PCM: u16 = 1;

pub const GADGET_VENDOR: &str = "Linux";
pub const GADGET_MODEL: &str = "File-Stor Gadget";
/// Folder of the pad files at the root of the volume.
pub const PADS_DIR: &str = "pads";

const MAX_STEM: usize = 48;
const MAX_NAME: usize = 32;
const MAX_COPIES: u32 = 999;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidPad(String),
    Console(String),
    MissingTool {
        tool: &'static str,
        why: &'static str,
    },
    Conversion(String),
    VolumeNotFound,
    Ambiguous(Vec<String>),
    NotPadStorage(PathBuf),
    Command(String),
    Io(String),
    /// A file operation refused on purpose: the path is outside `pads/N/` or still in use.
    Refused(String),
    /// The console's storage cannot hold what is about to be copied.
    NoSpace {
        needed: u64,
        free: u64,
    },
    /// A copied file does not match its source.
    Verify(String),
    Cancelled,
    /// The console's SD card did not appear on this computer.
    CardNotFound,
    /// A disk with the card reader's identity holds no `RODECaster` folder, so it is left alone.
    NotRecordingCard(PathBuf),
    /// A disk is there and nothing shows that it belongs to the console that was asked for it.
    NotOwned {
        volume: VolumeKind,
        doubt: Doubt,
    },
    /// What is mounted at this path is no longer the volume of the console.
    Replaced(PathBuf),
    /// This operating system does not offer it.
    Unsupported(&'static str),
}

/// What a person can do about a failure, as a code that does not depend on the language of the
/// message that describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Advice {
    /// Delete files or clear pads, then send again.
    FreeSpace,
    /// Check the USB cable, then try again.
    CheckCable,
    /// Install the program that converts sounds.
    InstallConverter,
    /// Convert the sound with another tool.
    ConvertFirst,
    /// Send again, and check the USB connection if it fails again.
    SendAgain,
    /// The file was moved or deleted: add it again.
    FileMoved,
    /// Choose an empty pad or a sound pad.
    ChooseAnotherPad,
    /// Try again later.
    TryAgain,
    /// Wait for the current transfer to end.
    WaitForTransfer,
}

impl Error {
    /// The advice that goes with this failure, when there is one.
    pub fn advice(&self) -> Option<Advice> {
        match self {
            Error::NoSpace { .. } => Some(Advice::FreeSpace),
            Error::VolumeNotFound | Error::CardNotFound => Some(Advice::CheckCable),
            Error::MissingTool { .. } => Some(Advice::InstallConverter),
            Error::Conversion(_) => Some(Advice::ConvertFirst),
            Error::Verify(_) => Some(Advice::SendAgain),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidPad(why) | Error::Console(why) | Error::Command(why) | Error::Io(why) => {
                f.write_str(why)
            }
            Error::MissingTool { tool, why } => {
                f.write_str(&tr!("{tool} is not installed: {why}", tool = tool, why = i18n::t(why)))?;
                match platform::install_hint(tool) {
                    Some(how) => write!(f, " ({how})"),
                    None => Ok(()),
                }
            }
            Error::Unsupported(what) => f.write_str(&i18n::t(what)),
            Error::Conversion(why) => f.write_str(&tr!("the file could not be converted: {why}", why = why)),
            Error::VolumeNotFound => f.write_str(&tr!(
                "the console's storage did not appear on this computer. Check the USB cable and that \
                 the console is connected directly"
            )),
            Error::Ambiguous(devices) => f.write_str(&tr!(
                "several disks look like the storage of this console ({disks}); unplug the others",
                disks = devices.join(", ")
            )),
            Error::NotPadStorage(path) => f.write_str(&tr!(
                "{path} does not look like the console's pad storage",
                path = path.display()
            )),
            Error::Refused(why) | Error::Verify(why) => f.write_str(why),
            Error::NoSpace { needed, free } => f.write_str(&tr!(
                "the console's storage is too full: {needed} needed, {free} free",
                needed = size_text(*needed),
                free = size_text(*free)
            )),
            Error::Cancelled => f.write_str(&tr!("cancelled")),
            Error::CardNotFound => f.write_str(&tr!(
                "the console's SD card did not appear on this computer. Check that the card is in the \
                 console, that the USB cable is connected directly, then try again"
            )),
            Error::NotRecordingCard(path) => f.write_str(&tr!(
                "{path} has the card reader of the console but no RODECaster folder, so it was not touched",
                path = path.display()
            )),
            Error::NotOwned { volume, doubt } => {
                let advice = match doubt {
                    Doubt::Gone => tr!("Plug it in again, then try again"),
                    Doubt::OtherConsole => {
                        tr!("The one of this console did not appear: check its USB cable")
                    }
                    Doubt::Unknown | Doubt::Untried => {
                        tr!("Unplug the other console for this copy, then try again")
                    }
                    Doubt::Former => tr!("Unplug this console, plug it in again, then try again"),
                };
                f.write_str(&match volume {
                    VolumeKind::PadStorage => tr!(
                        "the pad storage that is there was not touched: {doubt}. {advice}",
                        doubt = doubt,
                        advice = advice
                    ),
                    VolumeKind::SdCard => tr!(
                        "the SD card that is there was not touched: {doubt}. {advice}",
                        doubt = doubt,
                        advice = advice
                    ),
                })
            }
            Error::Replaced(path) => f.write_str(&tr!(
                "{path} is no longer the storage of this console, so the copy was stopped",
                path = path.display()
            )),
        }
    }
}

impl std::error::Error for Error {}

/// A size in bytes as printed on a card or a disk: decimal units, 1 GB being 1 000 000 000 bytes. The one
/// function every page uses, so that a size never reads two ways.
pub fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 5] = [tr_noop!("B"), tr_noop!("KB"), tr_noop!("MB"), tr_noop!("GB"), tr_noop!("TB")];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        tr!("{bytes} B", bytes = bytes)
    } else {
        tr!("{value} {unit}", value = i18n::decimal(value, 1), unit = i18n::t(UNITS[unit]))
    }
}

/// What a file operation was doing when it failed.
#[derive(Clone, Copy)]
enum Doing {
    Read,
    Write,
    Create,
    Flush,
    Delete,
}

fn io_error(doing: Doing, path: &Path, e: &io::Error) -> Error {
    let (file, error) = (path.display(), e);
    Error::Io(match doing {
        Doing::Read => tr!("cannot read {file}: {error}", file = file, error = error),
        Doing::Write => tr!("cannot write {file}: {error}", file = file, error = error),
        Doing::Create => tr!("cannot create {file}: {error}", file = file, error = error),
        Doing::Flush => tr!("cannot flush {file}: {error}", file = file, error = error),
        Doing::Delete => tr!("cannot delete {file}: {error}", file = file, error = error),
    })
}

/// `SYSTEM.transferModeType`.
pub fn transfer_mode(tree: &Node) -> Option<i32> {
    let (_, system) = tree.find("SYSTEM")?;
    system.prop("transferModeType").and_then(Value::as_i64).and_then(|v| i32::try_from(v).ok())
}

/// The pad that receives the file: `None` for an empty slot. Only sound pads, pads without a
/// type and empty slots can receive a file.
pub fn check_target(tree: &Node, pad_index: i32) -> Result<Option<Pad>, Error> {
    if !pads::Grid::of(tree).contains(pad_index) {
        return Err(Error::InvalidPad(tr!("there is no pad {pad_index}", pad_index = pad_index)));
    }
    match pads::find_pad(tree, pad_index) {
        Some(pad) if !matches!(pad.kind, PadType::Sound | PadType::Empty) => {
            Err(Error::InvalidPad(tr!("only sound pads can play a file")))
        }
        found => Ok(found),
    }
}

fn is_default_sound_name(name: &str, pad_index: i32) -> bool {
    name == pads::default_name(PadType::Sound, pad_index)
        || name == format!("Sound{}", i64::from(pad_index) + 1)
}

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect::<String>().trim().to_string()
}

/// Pad name after an assignment: the name typed by the user, unless it is empty or the console's
/// default (`Sound 17`), in which case the file name.
pub fn pad_name(pad_index: i32, typed: &str, source: &Path) -> String {
    let typed = typed.trim();
    if !typed.is_empty() && !is_default_sound_name(typed, pad_index) {
        return truncate(typed, MAX_NAME);
    }
    let stem = source.file_stem().map(|s| s.to_string_lossy().replace('_', " ")).unwrap_or_default();
    let name = truncate(stem.trim(), MAX_NAME);
    if name.is_empty() { pads::default_name(PadType::Sound, pad_index) } else { name }
}

const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
    "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A FAT32-safe file stem: spaces become underscores like in the console's own files
/// (`Music_Bed.wav`), anything but ASCII letters, digits, `-` and `_` becomes `_`.
pub fn file_stem_for(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        let c = if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' };
        if c == '_' && out.ends_with('_') {
            continue;
        }
        out.push(c);
    }
    let mut stem: String = out.trim_matches('_').chars().take(MAX_STEM).collect();
    stem = stem.trim_end_matches('_').to_string();
    if stem.is_empty() {
        return "Sound".into();
    }
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(&stem)) {
        stem.push('_');
    }
    stem
}

/// `pads/N` under the volume root.
pub fn volume_dir(root: &Path, pad_index: i32) -> PathBuf {
    root.join(PADS_DIR).join((i64::from(pad_index) + 1).to_string())
}

/// `stem.wav`, or `stem_2.wav` and so on when a file of that name (any case, FAT32 ignores it)
/// already exists in `dir`.
pub fn free_file_name(dir: &Path, stem: &str) -> Result<String, Error> {
    let taken: Vec<String> = match fs::read_dir(dir) {
        Ok(entries) => {
            entries.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().to_lowercase()).collect()
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(io_error(Doing::Read, dir, &e)),
    };
    (1..=MAX_COPIES)
        .map(|n| if n == 1 { format!("{stem}.wav") } else { format!("{stem}_{n}.wav") })
        .find(|name| !taken.contains(&name.to_lowercase()))
        .ok_or_else(|| {
            Error::Io(tr!("too many files named {stem} in {file}", stem = stem, file = dir.display()))
        })
}

/// A file copied onto the console's volume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub file_name: String,
    pub volume_path: PathBuf,
    /// `padFilePath` as the console sees it.
    pub console_path: String,
}

/// True for a folder holding `pads/` whose subfolders, if any, include numbered ones.
pub fn looks_like_pad_storage(root: &Path) -> bool {
    let Ok(entries) = fs::read_dir(root.join(PADS_DIR)) else { return false };
    let dirs: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    dirs.is_empty() || dirs.iter().any(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
}

/// Copies `source` into the pad's folder of the volume mounted at `root`, under a free name
/// derived from `stem`, then flushes it to the device. Existing files are never touched.
pub fn copy_to_volume(root: &Path, pad_index: i32, source: &Path, stem: &str) -> Result<Placed, Error> {
    if pads::slot_of(pad_index).is_none() {
        return Err(Error::InvalidPad(tr!("there is no pad {pad_index}", pad_index = pad_index)));
    }
    if !looks_like_pad_storage(root) {
        return Err(Error::NotPadStorage(root.to_path_buf()));
    }
    let dir = volume_dir(root, pad_index);
    if !dir.is_dir() {
        fs::create_dir(&dir).map_err(|e| io_error(Doing::Create, &dir, &e))?;
    }
    let file_name = free_file_name(&dir, &file_stem_for(stem))?;
    let target = dir.join(&file_name);
    let expected = fs::metadata(source).map_err(|e| io_error(Doing::Read, source, &e))?.len();
    let copied = fs::copy(source, &target).map_err(|e| {
        Error::Io(tr!(
            "copy to {file} failed (a partial file may remain): {error}",
            file = target.display(),
            error = e
        ))
    })?;
    OpenOptions::new()
        .write(true)
        .open(&target)
        .and_then(|f| f.sync_all())
        .map_err(|e| io_error(Doing::Flush, &target, &e))?;
    if copied != expected {
        return Err(Error::Io(tr!(
            "{file} is incomplete ({copied} of {expected} bytes)",
            file = target.display(),
            copied = copied,
            expected = expected
        )));
    }
    Ok(Placed {
        console_path: pads::storage_file_path(pad_index, &file_name),
        file_name,
        volume_path: target,
    })
}

fn set(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

/// Writes creating a sound pad named `name` when the slot is empty or the pad has no type.
/// Empty when the pad already exists.
pub fn creation_writes(tree: &Node, pad_index: i32, name: &str) -> Result<Vec<Change>, Error> {
    let existing = check_target(tree, pad_index)?;
    let new = NewPad {
        index: pad_index,
        kind: PadType::Sound,
        name: name.to_string(),
        colour: pads::default_colour(pad_index),
    };
    let creation = match &existing {
        None => pads::create_pad_writes(tree, &new),
        Some(old) if old.kind == PadType::Empty => pads::replace_pad_writes(tree, old, &new),
        Some(_) => Some(Vec::new()),
    };
    creation.ok_or_else(|| Error::Console(tr!("the console state has no SOUNDPADS node")))
}

fn transfer_on(tree: &Node) -> Result<Change, Error> {
    pads::transfer_mode_write(tree, TRANSFER_ON)
        .ok_or_else(|| Error::Console(tr!("the console state has no SYSTEM node")))
}

/// Enters transfer mode, then creates a sound pad named `name` when the slot is empty or the
/// pad has no type.
pub fn enter_writes(tree: &Node, pad_index: i32, name: &str) -> Result<Vec<Change>, Error> {
    enter_batch_writes(tree, &[(pad_index, name.to_string())])
}

/// Enters transfer mode, then creates every sound pad of `sounds` (`(pad index, name)`) that
/// does not exist yet, each on the tree as the previous creations leave it.
pub fn enter_batch_writes(tree: &Node, sounds: &[(i32, String)]) -> Result<Vec<Change>, Error> {
    let mut out = vec![transfer_on(tree)?];
    let mut working = Some(tree.clone());
    for (pad_index, name) in sounds {
        let current = working.as_ref().ok_or_else(|| Error::Console(tr!("the console state is gone")))?;
        let writes = creation_writes(current, *pad_index, name)?;
        for change in &writes {
            apply(&mut working, change);
        }
        out.extend(writes);
    }
    Ok(out)
}

/// Enters transfer mode without creating or changing any pad, to read a file.
pub fn enter_read_writes(tree: &Node) -> Result<Vec<Change>, Error> {
    pads::transfer_mode_write(tree, TRANSFER_ON)
        .map(|w| vec![w])
        .ok_or_else(|| Error::Console(tr!("the console state has no SYSTEM node")))
}

/// Storage remount, then transfer mode off. Always safe to send.
pub fn leave_writes(tree: &Node) -> Vec<Change> {
    pads::remount_pad_storage_write(tree)
        .into_iter()
        .chain(pads::transfer_mode_write(tree, TRANSFER_OFF))
        .collect()
}

/// Points the pad at the copied file and renames it (when `placed` is given), then
/// [`leave_writes`].
pub fn finish_writes(tree: &Node, pad_index: i32, placed: Option<(&str, &str)>) -> Vec<Change> {
    let mut out = Vec::new();
    if let Some((console_path, name)) = placed
        && let Some(pad) = pads::find_pad(tree, pad_index)
    {
        if pad.file_path != console_path {
            out.push(set(&pad.path, "padFilePath", Value::String(console_path.into())));
        }
        if pad.name != name {
            out.push(pads::rename_write(&pad, name));
        }
    }
    out.extend(leave_writes(tree));
    out
}

/// Maps a `padFilePath` to the file on a volume mounted at `root`.
pub fn volume_file(root: &Path, console_path: &str) -> Option<PathBuf> {
    let rest = console_path.strip_prefix(PAD_STORAGE_ROOT)?.strip_prefix('/')?;
    if rest.split('/').any(|part| part.is_empty() || part == "..") {
        return None;
    }
    Some(root.join(PADS_DIR).join(rest))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WavFormat {
    pub tag: u16,
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
}

impl WavFormat {
    pub const CONSOLE: WavFormat = WavFormat {
        tag: PCM,
        channels: CHANNELS,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: BITS_PER_SAMPLE,
    };

    pub fn is_console_format(&self) -> bool {
        *self == WavFormat::CONSOLE
    }
}

/// Format of a RIFF/WAVE file; `None` if it is not one.
pub fn wav_format(path: &Path) -> io::Result<Option<WavFormat>> {
    let mut file = File::open(path)?;
    let mut header = [0u8; 12];
    if file.read_exact(&mut header).is_err() || &header[..4] != b"RIFF" || &header[8..] != b"WAVE" {
        return Ok(None);
    }
    loop {
        let mut chunk = [0u8; 8];
        if file.read_exact(&mut chunk).is_err() {
            return Ok(None);
        }
        let size = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        if &chunk[..4] == b"fmt " {
            if size < 16 {
                return Ok(None);
            }
            let mut fmt = [0u8; 16];
            file.read_exact(&mut fmt)?;
            let u16_at = |i: usize| u16::from_le_bytes([fmt[i], fmt[i + 1]]);
            return Ok(Some(WavFormat {
                tag: u16_at(0),
                channels: u16_at(2),
                sample_rate: u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]),
                bits_per_sample: u16_at(14),
            }));
        }
        file.seek(SeekFrom::Current(i64::from(size) + i64::from(size & 1)))?;
    }
}

/// A 44-byte header of a WAV file in the console format holding `data_len` bytes of samples.
pub fn wav_header(data_len: u32) -> [u8; 44] {
    let block = CHANNELS * BITS_PER_SAMPLE / 8;
    let mut h = [0u8; 44];
    h[..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&data_len.saturating_add(36).to_le_bytes());
    h[8..16].copy_from_slice(b"WAVEfmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&PCM.to_le_bytes());
    h[22..24].copy_from_slice(&CHANNELS.to_le_bytes());
    h[24..28].copy_from_slice(&SAMPLE_RATE.to_le_bytes());
    h[28..32].copy_from_slice(&(SAMPLE_RATE * u32::from(block)).to_le_bytes());
    h[32..34].copy_from_slice(&block.to_le_bytes());
    h[34..36].copy_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    h
}

/// A program found in `PATH`.
pub fn find_program(name: &str) -> Option<PathBuf> {
    platform::find_program(name)
}

/// ffmpeg arguments that decode `input` to raw 48 kHz 24-bit stereo samples on stdout.
pub fn ffmpeg_args(input: &Path) -> Vec<OsString> {
    ffmpeg_args_with(input, None)
}

/// Like [`ffmpeg_args`], with the audio passed through the ffmpeg filter graph `filter`.
pub fn ffmpeg_args_with(input: &Path, filter: Option<&str>) -> Vec<OsString> {
    let mut args: Vec<OsString> =
        ["-hide_banner", "-nostdin", "-loglevel", "error", "-i"].iter().map(OsString::from).collect();
    args.push(input.as_os_str().to_owned());
    args.push("-vn".into());
    if let Some(filter) = filter.filter(|f| !f.is_empty()) {
        args.push("-af".into());
        args.push(filter.into());
    }
    args.extend(
        ["-ac", "2", "-ar", "48000", "-c:a", "pcm_s24le", "-f", "s24le", "pipe:1"].iter().map(OsString::from),
    );
    args
}

/// Playback speed of a pad sound rendered again on this computer. The console has no speed
/// setting of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speed {
    /// 1 plays the sound as recorded, 2 twice as fast.
    pub factor: f64,
    /// Changes the tempo only; otherwise the pitch follows the speed, like a tape.
    pub keep_pitch: bool,
}

impl Speed {
    pub const MIN: f64 = 0.5;
    pub const MAX: f64 = 2.0;
    pub const STEP: f64 = 0.05;
    pub const NORMAL: Speed = Speed { factor: 1.0, keep_pitch: true };

    /// `factor` clamped to [`Speed::MIN`]..=[`Speed::MAX`] and rounded to [`Speed::STEP`]; a
    /// non-finite factor is the normal speed.
    pub fn new(factor: f64, keep_pitch: bool) -> Speed {
        let factor = if factor.is_finite() { factor.clamp(Speed::MIN, Speed::MAX) } else { 1.0 };
        Speed { factor: (factor / Speed::STEP).round() * Speed::STEP, keep_pitch }
    }

    pub fn is_normal(&self) -> bool {
        (self.factor - 1.0).abs() < 1e-6
    }

    /// Length of a sound of `seconds` once played at this speed.
    pub fn length(&self, seconds: f64) -> f64 {
        if self.factor > 0.0 { seconds / self.factor } else { seconds }
    }
}

fn decimal(value: f64) -> String {
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// ffmpeg filter graph that plays a sound at `speed`; `None` at the normal speed. Keeping the
/// pitch chains `atempo` filters, each limited to 0.5..=2; otherwise the samples are read at a
/// different rate and resampled to 48 kHz.
pub fn speed_filter(speed: Speed) -> Option<String> {
    if speed.is_normal() || !speed.factor.is_finite() || speed.factor <= 0.0 {
        return None;
    }
    if !speed.keep_pitch {
        let rate = (f64::from(SAMPLE_RATE) * speed.factor).round() as u64;
        return Some(format!("aresample={SAMPLE_RATE},asetrate={rate},aresample={SAMPLE_RATE}"));
    }
    let mut left = speed.factor;
    let mut stages = Vec::new();
    while left > 2.0 {
        stages.push("atempo=2".to_string());
        left /= 2.0;
    }
    while left < 0.5 {
        stages.push("atempo=0.5".to_string());
        left /= 0.5;
    }
    stages.push(format!("atempo={}", decimal(left)));
    Some(stages.join(","))
}

/// Converts `input` with ffmpeg into a WAV file in the console format at `output`, which is
/// created or overwritten.
pub fn convert(ffmpeg: &Path, input: &Path, output: &Path) -> Result<(), Error> {
    convert_with(ffmpeg, input, output, None)
}

/// Like [`convert`], with the audio passed through the ffmpeg filter graph `filter`.
pub fn convert_with(ffmpeg: &Path, input: &Path, output: &Path, filter: Option<&str>) -> Result<(), Error> {
    let mut child = platform::command(ffmpeg)
        .args(ffmpeg_args_with(input, filter))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::Conversion(tr!("cannot start ffmpeg: {error}", error = e)))?;
    let mut stderr = child.stderr.take();
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(s) = stderr.as_mut() {
            let _ = s.read_to_string(&mut text);
        }
        text
    });
    let written = (|| -> io::Result<u64> {
        let mut out = BufWriter::new(File::create(output)?);
        out.write_all(&wav_header(0))?;
        let mut samples = child.stdout.take().ok_or_else(|| io::Error::other("no output from ffmpeg"))?;
        let n = io::copy(&mut samples, &mut out)?;
        let mut file = out.into_inner().map_err(|e| e.into_error())?;
        if let Ok(len) = u32::try_from(n)
            && len <= u32::MAX - 36
        {
            file.seek(SeekFrom::Start(0))?;
            file.write_all(&wav_header(len))?;
        }
        file.sync_all()?;
        Ok(n)
    })();
    let status = child.wait().map_err(|e| Error::Conversion(e.to_string()))?;
    let errors = errors.join().unwrap_or_default();
    if !status.success() {
        let detail = errors.lines().last().unwrap_or("ffmpeg failed").trim().to_string();
        return Err(Error::Conversion(detail));
    }
    let n = written.map_err(|e| Error::Conversion(e.to_string()))?;
    if n == 0 {
        return Err(Error::Conversion(tr!("the file has no audio")));
    }
    if u32::try_from(n).map_or(true, |len| len > u32::MAX - 36) {
        return Err(Error::Conversion(tr!("the sound is too long for a WAV file")));
    }
    Ok(())
}

pub const FFMPEG_MISSING: &str = tr_noop!(
    "the file must be converted to a 48 kHz 24-bit stereo WAV first. Install it or choose a WAV file in that format"
);

/// The file to copy for `source`: the file itself when it already is a WAV in the console
/// format, otherwise a conversion written to `cache_dir/pad-N.wav` (overwritten each time).
pub fn prepare_audio(source: &Path, cache_dir: &Path, pad_index: i32) -> Result<PathBuf, Error> {
    if !source.is_file() {
        return Err(Error::Io(tr!("{file} is not a file", file = source.display())));
    }
    let format = wav_format(source).map_err(|e| io_error(Doing::Read, source, &e))?;
    if format.is_some_and(|f| f.is_console_format()) {
        return Ok(source.to_path_buf());
    }
    fs::create_dir_all(cache_dir).map_err(|e| io_error(Doing::Create, cache_dir, &e))?;
    let output = cache_dir.join(format!("pad-{}.wav", i64::from(pad_index) + 1));
    render(source, &output, None)?;
    Ok(output)
}

pub const FFMPEG_SPEED_MISSING: &str = tr_noop!("changing the speed of a sound needs it");

/// Converts `source` with ffmpeg into a WAV file in the console format at `output`, played at
/// `speed` when given. `output` is created or overwritten.
pub fn render(source: &Path, output: &Path, speed: Option<Speed>) -> Result<(), Error> {
    let filter = speed.and_then(speed_filter);
    let why = if filter.is_some() { FFMPEG_SPEED_MISSING } else { FFMPEG_MISSING };
    let ffmpeg = find_program("ffmpeg").ok_or(Error::MissingTool { tool: "ffmpeg", why })?;
    convert_with(&ffmpeg, source, output, filter.as_deref())?;
    match wav_format(output) {
        Ok(Some(f)) if f.is_console_format() => Ok(()),
        _ => Err(Error::Conversion(tr!("ffmpeg produced an unexpected file"))),
    }
}

/// SHA-256 of a file as lowercase hexadecimal.
pub fn sha256_hex(path: &Path) -> io::Result<String> {
    use sha2::{Digest, Sha256};
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Bytes available to a regular user on the filesystem holding `path`.
pub fn free_space(path: &Path) -> Option<u64> {
    platform::free_space(path)
}

/// A file of the console's pad storage.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConsoleFile {
    /// `padFilePath` form of the file.
    pub console_path: String,
    /// Number of its `pads/N` folder.
    pub folder: u32,
    pub size: u64,
}

/// Regular files of the `pads/N` folders (`N` from 1 to 64) of a volume mounted at `root`,
/// sorted by folder then name. Other folders and files are not listed.
pub fn list_volume_files(root: &Path) -> Result<Vec<ConsoleFile>, Error> {
    let base = root.join(PADS_DIR);
    let mut out = Vec::new();
    let entries = fs::read_dir(&base).map_err(|e| io_error(Doing::Read, &base, &e))?;
    for entry in entries.filter_map(Result::ok) {
        let Some(folder) = entry.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        if !(1..=pads::PAD_COUNT as u32).contains(&folder) || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let dir = entry.path();
        for file in fs::read_dir(&dir).map_err(|e| io_error(Doing::Read, &dir, &e))?.filter_map(Result::ok) {
            let Some(name) = file.file_name().to_str().map(str::to_string) else { continue };
            let Ok(meta) = file.metadata() else { continue };
            if file.file_type().is_ok_and(|t| t.is_file()) {
                out.push(ConsoleFile {
                    console_path: format!("{PAD_STORAGE_ROOT}/{folder}/{name}"),
                    folder,
                    size: meta.len(),
                });
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Every file path a pad of `tree` refers to.
pub fn referenced_files(tree: &Node) -> BTreeSet<String> {
    pads::referenced_paths(tree)
}

/// The files of `listing` that no path of `referenced` designates (FAT32 ignores case, so
/// neither does the comparison).
pub fn unused_files(listing: &[ConsoleFile], referenced: &BTreeSet<String>) -> Vec<ConsoleFile> {
    let used: BTreeSet<String> = referenced.iter().map(|p| p.to_lowercase()).collect();
    listing.iter().filter(|f| !used.contains(&f.console_path.to_lowercase())).cloned().collect()
}

fn pad_folder_file(console_path: &str) -> Option<(u32, &str)> {
    let folder = pads::storage_slot_of(console_path).filter(|n| (1..=pads::PAD_COUNT as u32).contains(n))?;
    let name = console_path.rsplit('/').next()?;
    (!name.is_empty() && name != "." && name != "..").then_some((folder, name))
}

/// The refusal [`delete_volume_file`] would give for `console_path`, without touching any file.
pub fn check_deletable(console_path: &str, referenced: &BTreeSet<String>) -> Result<(), Error> {
    pad_folder_file(console_path).ok_or_else(|| {
        Error::Refused(tr!("{console_path} is not a file of a pads/N folder", console_path = console_path))
    })?;
    if referenced.iter().any(|r| r.eq_ignore_ascii_case(console_path)) {
        return Err(Error::Refused(tr!(
            "{console_path} is still used by a pad",
            console_path = console_path
        )));
    }
    Ok(())
}

/// Deletes the one file `console_path` from the volume at `root`. Refused unless the path is
/// exactly `pads/N/file` with `N` from 1 to 64, designates a regular file, and no path of
/// `referenced` designates it. Returns the size of the deleted file.
pub fn delete_volume_file(
    root: &Path,
    console_path: &str,
    referenced: &BTreeSet<String>,
) -> Result<u64, Error> {
    check_deletable(console_path, referenced)?;
    let (folder, name) = pad_folder_file(console_path).ok_or_else(|| {
        Error::Refused(tr!("{console_path} is not a file of a pads/N folder", console_path = console_path))
    })?;
    let path = root.join(PADS_DIR).join(folder.to_string()).join(name);
    let meta = fs::symlink_metadata(&path).map_err(|e| io_error(Doing::Read, &path, &e))?;
    if !meta.is_file() {
        return Err(Error::Refused(tr!("{console_path} is not a regular file", console_path = console_path)));
    }
    fs::remove_file(&path).map_err(|e| io_error(Doing::Delete, &path, &e))?;
    Ok(meta.len())
}

/// Deletes a file that this program has just written itself and found damaged. Same limits as
/// [`delete_volume_file`], without the check against pad references.
pub fn discard_own_file(root: &Path, placed: &Placed) -> Result<(), Error> {
    delete_volume_file(root, &placed.console_path, &BTreeSet::new()).map(|_| ())
}

fn find_identical(dir: &Path, source: &Path) -> Result<Option<String>, Error> {
    let size = fs::metadata(source).map_err(|e| io_error(Doing::Read, source, &e))?.len();
    let Ok(entries) = fs::read_dir(dir) else { return Ok(None) };
    let mut wanted: Option<String> = None;
    let mut names: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && e.metadata().is_ok_and(|m| m.len() == size))
        .filter_map(|e| e.file_name().to_str().map(|n| (n.to_string(), e.path())))
        .collect();
    names.sort();
    for (name, path) in names {
        let hash = match &wanted {
            Some(h) => h.clone(),
            None => {
                let h = sha256_hex(source).map_err(|e| io_error(Doing::Read, source, &e))?;
                wanted = Some(h.clone());
                h
            }
        };
        if sha256_hex(&path).map_err(|e| io_error(Doing::Read, &path, &e))? == hash {
            return Ok(Some(name));
        }
    }
    Ok(None)
}

/// Name of a file of the folder of pad `pad_index` with the content of `source`, if any.
pub fn identical_file(root: &Path, pad_index: i32, source: &Path) -> Result<Option<String>, Error> {
    if pads::slot_of(pad_index).is_none() {
        return Ok(None);
    }
    find_identical(&volume_dir(root, pad_index), source)
}

/// Like [`copy_to_volume`]. With `reuse_identical`, a file of the pad's folder with the same
/// content (size and SHA-256) is used instead of a second copy; the flag in the result tells
/// whether it was.
pub fn place_file(
    root: &Path,
    pad_index: i32,
    source: &Path,
    stem: &str,
    reuse_identical: bool,
) -> Result<(Placed, bool), Error> {
    if reuse_identical && pads::slot_of(pad_index).is_some() && looks_like_pad_storage(root) {
        let dir = volume_dir(root, pad_index);
        if let Some(file_name) = find_identical(&dir, source)? {
            let placed = Placed {
                console_path: pads::storage_file_path(pad_index, &file_name),
                volume_path: dir.join(&file_name),
                file_name,
            };
            return Ok((placed, true));
        }
    }
    copy_to_volume(root, pad_index, source, stem).map(|p| (p, false))
}

/// Checks that `target` has the size and SHA-256 of `source`.
pub fn verify_copy(source: &Path, target: &Path) -> Result<(), Error> {
    let size = |p: &Path| fs::metadata(p).map(|m| m.len()).map_err(|e| io_error(Doing::Read, p, &e));
    let (a, b) = (size(source)?, size(target)?);
    if a != b {
        return Err(Error::Verify(tr!(
            "{file} has {b} bytes instead of {a}",
            file = target.display(),
            b = b,
            a = a
        )));
    }
    let hash = |p: &Path| sha256_hex(p).map_err(|e| io_error(Doing::Read, p, &e));
    if hash(source)? != hash(target)? {
        return Err(Error::Verify(tr!("{file} differs from its source", file = target.display())));
    }
    Ok(())
}

/// A path relative to the root of a volume, `/`-separated, made only of plain names.
pub fn volume_relative(root: &Path, relative: &str) -> Result<PathBuf, Error> {
    let mut path = root.to_path_buf();
    let mut any = false;
    for part in relative.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(['\\', '\0']) {
            return Err(Error::Refused(tr!(
                "{relative} is not a path inside the volume",
                relative = relative
            )));
        }
        path.push(part);
        any = true;
    }
    if any { Ok(path) } else { Err(Error::Refused(tr!("the path is empty"))) }
}

/// An entry of a folder of a volume.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DirEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}

/// Lists one folder of a volume (`""` for the root), without recursion. Read only.
pub fn list_dir(root: &Path, relative: &str) -> Result<Vec<DirEntry>, Error> {
    let dir = if relative.is_empty() { root.to_path_buf() } else { volume_relative(root, relative)? };
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| io_error(Doing::Read, &dir, &e))?.filter_map(Result::ok) {
        let Some(name) = entry.file_name().to_str().map(str::to_string) else { continue };
        let Ok(kind) = entry.file_type() else { continue };
        if !kind.is_dir() && !kind.is_file() {
            continue;
        }
        let size = if kind.is_file() { entry.metadata().map_or(0, |m| m.len()) } else { 0 };
        out.push(DirEntry { name, is_dir: kind.is_dir(), size });
    }
    out.sort();
    Ok(out)
}

/// A file found by [`walk_files`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TreeFile {
    /// Path relative to the folder that was walked, `/`-separated.
    pub relative: String,
    pub size: u64,
}

const MAX_DEPTH: usize = 3;

/// Every regular file below a folder of a volume, at most three levels deep, sorted by path.
/// Read only.
pub fn walk_files(root: &Path, relative: &str) -> Result<Vec<TreeFile>, Error> {
    fn go(root: &Path, base: &str, prefix: &str, depth: usize, out: &mut Vec<TreeFile>) -> Result<(), Error> {
        let here = if prefix.is_empty() { base.to_string() } else { format!("{base}/{prefix}") };
        for entry in list_dir(root, &here)? {
            let rel = if prefix.is_empty() { entry.name.clone() } else { format!("{prefix}/{}", entry.name) };
            if !entry.is_dir {
                out.push(TreeFile { relative: rel, size: entry.size });
            } else if depth < MAX_DEPTH {
                go(root, base, &rel, depth + 1, out)?;
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    go(root, relative, "", 1, &mut out)?;
    out.sort();
    Ok(out)
}

/// A file copied to this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copied {
    pub size: u64,
    pub sha256: String,
    /// Bytes that an earlier, interrupted copy had already written and that were kept.
    pub resumed_from: u64,
}

const RESUME_WINDOW: u64 = 1 << 20;
const COPY_CHUNK: usize = 1 << 20;

/// File that holds an unfinished copy of `destination`.
pub fn partial_path(destination: &Path) -> PathBuf {
    let mut name = destination.file_name().map(OsString::from).unwrap_or_default();
    name.push(".part");
    destination.with_file_name(name)
}

/// Copies `source` (only ever opened for reading) to `destination` through
/// [`partial_path`], renamed at the end. With `resume`, an earlier partial file is continued
/// when its last megabyte still matches the source; otherwise it is started over. `progress` gets
/// `(bytes done, total)`; a `true` from `cancelled` stops between two chunks and keeps the partial
/// file for a later resume. The size and SHA-256 of the result are checked against the source
/// as read and, when given, against `expected_sha256`.
pub fn copy_out(
    source: &Path,
    destination: &Path,
    resume: bool,
    expected_sha256: Option<&str>,
    cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Copied, Error> {
    use sha2::{Digest, Sha256};
    let mut input = File::open(source).map_err(|e| io_error(Doing::Read, source, &e))?;
    let total = input.metadata().map_err(|e| io_error(Doing::Read, source, &e))?.len();
    if let Some(dir) = destination.parent() {
        fs::create_dir_all(dir).map_err(|e| io_error(Doing::Create, dir, &e))?;
    }
    let partial = partial_path(destination);
    let mut hasher = Sha256::new();
    let mut done = 0u64;
    let mut output = None;
    if resume && let Ok(mut existing) = OpenOptions::new().read(true).write(true).open(&partial) {
        let have = existing.metadata().map(|m| m.len()).unwrap_or(0);
        if have > 0 && have <= total && window_matches(&mut existing, &mut input, have)? {
            existing.seek(SeekFrom::Start(0)).map_err(|e| io_error(Doing::Read, &partial, &e))?;
            let mut buffer = vec![0u8; COPY_CHUNK];
            let mut left = have;
            while left > 0 {
                let n = existing
                    .read(&mut buffer[..left.min(COPY_CHUNK as u64) as usize])
                    .map_err(|e| io_error(Doing::Read, &partial, &e))?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
                left -= n as u64;
            }
            if left == 0 {
                input.seek(SeekFrom::Start(have)).map_err(|e| io_error(Doing::Read, source, &e))?;
                existing.seek(SeekFrom::Start(have)).map_err(|e| io_error(Doing::Write, &partial, &e))?;
                done = have;
                output = Some(existing);
            } else {
                hasher = Sha256::new();
            }
        }
    }
    let resumed_from = done;
    let mut output = match output {
        Some(file) => file,
        None => {
            input.seek(SeekFrom::Start(0)).map_err(|e| io_error(Doing::Read, source, &e))?;
            File::create(&partial).map_err(|e| io_error(Doing::Write, &partial, &e))?
        }
    };
    let mut buffer = vec![0u8; COPY_CHUNK];
    progress(done, total);
    while done < total {
        if cancelled() {
            let _ = output.sync_all();
            return Err(Error::Cancelled);
        }
        let want = (total - done).min(COPY_CHUNK as u64) as usize;
        let n = input.read(&mut buffer[..want]).map_err(|e| io_error(Doing::Read, source, &e))?;
        if n == 0 {
            return Err(Error::Io(tr!(
                "{file} ended after {done} of {total} bytes",
                file = source.display(),
                done = done,
                total = total
            )));
        }
        hasher.update(&buffer[..n]);
        output.write_all(&buffer[..n]).map_err(|e| io_error(Doing::Write, &partial, &e))?;
        done += n as u64;
        progress(done, total);
    }
    output.sync_all().map_err(|e| io_error(Doing::Write, &partial, &e))?;
    drop(output);
    let sha256: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let written = fs::metadata(&partial).map_err(|e| io_error(Doing::Read, &partial, &e))?.len();
    if written != total {
        return Err(Error::Verify(tr!(
            "{file} has {written} bytes instead of {total}",
            file = partial.display(),
            written = written,
            total = total
        )));
    }
    if sha256_hex(&partial).map_err(|e| io_error(Doing::Read, &partial, &e))? != sha256 {
        return Err(Error::Verify(tr!("{file} was not written correctly", file = partial.display())));
    }
    if let Some(expected) = expected_sha256
        && !expected.eq_ignore_ascii_case(&sha256)
    {
        return Err(Error::Verify(tr!("{file} does not have the expected content", file = source.display())));
    }
    fs::rename(&partial, destination).map_err(|e| io_error(Doing::Write, destination, &e))?;
    Ok(Copied { size: total, sha256, resumed_from })
}

fn window_matches(partial: &mut File, source: &mut File, have: u64) -> Result<bool, Error> {
    let start = have.saturating_sub(RESUME_WINDOW);
    let len = (have - start) as usize;
    let (mut a, mut b) = (vec![0u8; len], vec![0u8; len]);
    let io = |e: io::Error| Error::Io(tr!("cannot compare the partial copy: {error}", error = e));
    partial.seek(SeekFrom::Start(start)).map_err(io)?;
    partial.read_exact(&mut a).map_err(io)?;
    source.seek(SeekFrom::Start(start)).map_err(io)?;
    source.read_exact(&mut b).map_err(io)?;
    Ok(a == b)
}

/// Target level of a loudness normalisation (EBU R128, ffmpeg `loudnorm`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loudness {
    /// Integrated loudness in LUFS.
    pub target_lufs: f64,
    /// Highest true peak in dBTP.
    pub true_peak_db: f64,
}

impl Loudness {
    /// -16 LUFS and -1.5 dBTP, the usual level for spoken and streamed content.
    pub const DEFAULT: Loudness = Loudness { target_lufs: -16.0, true_peak_db: -1.5 };
    pub const MIN_LUFS: f64 = -40.0;
    pub const MAX_LUFS: f64 = -5.0;
    pub const MIN_PEAK: f64 = -9.0;
    pub const MAX_PEAK: f64 = 0.0;

    /// Values clamped to the range `loudnorm` accepts; a non-finite one takes the default.
    pub fn new(target_lufs: f64, true_peak_db: f64) -> Loudness {
        let pick =
            |v: f64, default: f64, lo: f64, hi: f64| if v.is_finite() { v.clamp(lo, hi) } else { default };
        Loudness {
            target_lufs: pick(
                target_lufs,
                Loudness::DEFAULT.target_lufs,
                Loudness::MIN_LUFS,
                Loudness::MAX_LUFS,
            ),
            true_peak_db: pick(
                true_peak_db,
                Loudness::DEFAULT.true_peak_db,
                Loudness::MIN_PEAK,
                Loudness::MAX_PEAK,
            ),
        }
    }
}

/// Target loudness range given to `loudnorm`, in LU.
pub const LOUDNESS_RANGE: f64 = 11.0;

/// What the first `loudnorm` pass measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoudnessMeasure {
    pub input_i: f64,
    pub input_tp: f64,
    pub input_lra: f64,
    pub input_thresh: f64,
    pub target_offset: f64,
}

/// Reads the JSON block `loudnorm` prints at the end of its first pass. `None` when it is
/// missing or the sound is silent (infinite loudness).
pub fn parse_loudnorm(stderr: &str) -> Option<LoudnessMeasure> {
    let end = stderr.rfind('}')?;
    let start = stderr[..end].rfind('{')?;
    let json: serde_json::Value = serde_json::from_str(&stderr[start..=end]).ok()?;
    let number = |key: &str| -> Option<f64> {
        let v = json.get(key)?;
        v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).filter(|n| n.is_finite())
    };
    Some(LoudnessMeasure {
        input_i: number("input_i")?,
        input_tp: number("input_tp")?,
        input_lra: number("input_lra")?,
        input_thresh: number("input_thresh")?,
        target_offset: number("target_offset")?,
    })
}

/// First pass: `loudnorm` only measures.
pub fn loudness_measure_filter(target: Loudness) -> String {
    format!(
        "loudnorm=I={}:TP={}:LRA={}:print_format=json",
        decimal(target.target_lufs),
        decimal(target.true_peak_db),
        decimal(LOUDNESS_RANGE)
    )
}

/// Second pass: the measured values make `loudnorm` apply one linear gain.
pub fn loudness_filter(target: Loudness, measured: &LoudnessMeasure) -> String {
    format!(
        "loudnorm=I={}:TP={}:LRA={}:measured_I={}:measured_TP={}:measured_LRA={}:measured_thresh={}:offset={}:linear=true",
        decimal(target.target_lufs),
        decimal(target.true_peak_db),
        decimal(LOUDNESS_RANGE),
        decimal(measured.input_i),
        decimal(measured.input_tp),
        decimal(measured.input_lra),
        decimal(measured.input_thresh),
        decimal(measured.target_offset)
    )
}

pub const FFMPEG_LOUDNESS_MISSING: &str = tr_noop!("normalising the loudness of a sound needs it");

/// Measures `input` (after `pre_filter`, if any) with the first `loudnorm` pass.
pub fn measure_loudness(
    ffmpeg: &Path,
    input: &Path,
    pre_filter: Option<&str>,
    target: Loudness,
) -> Result<LoudnessMeasure, Error> {
    let measure = loudness_measure_filter(target);
    let filter = match pre_filter.filter(|f| !f.is_empty()) {
        Some(pre) => format!("{pre},{measure}"),
        None => measure,
    };
    let output = platform::command(ffmpeg)
        .args(["-hide_banner", "-nostdin", "-nostats", "-loglevel", "info", "-i"])
        .arg(input)
        .args(["-vn", "-af", &filter, "-f", "null", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|e| Error::Conversion(tr!("cannot start ffmpeg: {error}", error = e)))?;
    let text = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let detail = text.lines().last().unwrap_or("ffmpeg failed").trim().to_string();
        return Err(Error::Conversion(detail));
    }
    parse_loudnorm(&text)
        .ok_or_else(|| Error::Conversion(tr!("the sound is silent: its loudness cannot be measured")))
}

/// How a sound is rendered again from its original: the steps of the non-destructive
/// pipeline, in order (speed, then loudness).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettings {
    pub speed: Speed,
    pub loudness: Option<Loudness>,
}

impl RenderSettings {
    pub const NONE: RenderSettings = RenderSettings { speed: Speed::NORMAL, loudness: None };

    pub fn is_identity(&self) -> bool {
        self.speed.is_normal() && self.loudness.is_none()
    }
}

/// Converts `source` into a WAV file in the console format at `output`, through the steps of
/// `settings`. Loudness normalisation measures the sound as it is after the speed change.
pub fn render_with(source: &Path, output: &Path, settings: &RenderSettings) -> Result<(), Error> {
    let speed = speed_filter(settings.speed);
    let why = match (&settings.loudness, &speed) {
        (Some(_), _) => FFMPEG_LOUDNESS_MISSING,
        (None, Some(_)) => FFMPEG_SPEED_MISSING,
        (None, None) => FFMPEG_MISSING,
    };
    let ffmpeg = find_program("ffmpeg").ok_or(Error::MissingTool { tool: "ffmpeg", why })?;
    let mut filters: Vec<String> = speed.iter().cloned().collect();
    if let Some(target) = settings.loudness {
        let measured = measure_loudness(&ffmpeg, source, speed.as_deref(), target)?;
        filters.push(loudness_filter(target, &measured));
    }
    let filter = (!filters.is_empty()).then(|| filters.join(","));
    convert_with(&ffmpeg, source, output, filter.as_deref())?;
    match wav_format(output) {
        Ok(Some(f)) if f.is_console_format() => Ok(()),
        _ => Err(Error::Conversion(tr!("ffmpeg produced an unexpected file"))),
    }
}

/// A volume of one console, mounted on this computer.
///
/// Its root is only given after checking again that it still is that console's: between two files
/// of a batch the console can be unplugged and the volume of another one mounted at the same path.
pub struct Volume {
    root: PathBuf,
    check: Box<dyn Fn() -> Result<(), Error> + Send>,
}

impl Volume {
    /// `check` fails once the volume at `root` is no longer the console's.
    pub fn new(root: impl Into<PathBuf>, check: impl Fn() -> Result<(), Error> + Send + 'static) -> Volume {
        Volume { root: root.into(), check: Box::new(check) }
    }

    /// Where it is mounted. Ask for it before each file, never keep it.
    pub fn root(&self) -> Result<&Path, Error> {
        (self.check)()?;
        Ok(&self.root)
    }
}

impl fmt::Debug for Volume {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Volume").field("root", &self.root).finish_non_exhaustive()
    }
}

/// Where the storage of one console appears on this computer.
pub trait Storage: Send {
    /// Waits until the volume is mounted, mounting it if needed.
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, Error>;
    /// Unmounts the volume so that the console can take it back.
    fn detach(&mut self) -> Result<(), Error>;
    /// Unmounts the volume wherever it is mounted on this computer, also when it was mounted by
    /// something else or by a previous run. `Ok` means that nothing here uses it any more, which is
    /// what allows the console to take it back. The volume of another console is left alone.
    fn release(&mut self) -> Result<(), Error>;
    /// What this computer reads of the volume it was lent, without writing anything. `None` when
    /// it reads nothing.
    fn inspect(&mut self) -> Option<crate::cardcare::Computer> {
        None
    }
    /// Ejects the volume the way the system does for a removable disk: unmounts it, then switches
    /// the disk off. Only the SD card allows it, because the pad storage belongs to the same USB
    /// device as the console itself. When programs keep the volume, nothing is changed and the
    /// error says which ones.
    fn eject(&mut self) -> Result<(), Error> {
        Err(Error::Unsupported(tr_noop!("Only the console's SD card can be ejected")))
    }
}

/// The console's filesystem as `lsblk` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gadget {
    pub device: String,
    pub mountpoint: Option<PathBuf>,
}

fn field<'a>(device: &'a serde_json::Value, name: &str) -> &'a str {
    device.get(name).and_then(serde_json::Value::as_str).map(str::trim).unwrap_or_default()
}

fn gadget(device: &serde_json::Value) -> Gadget {
    let mountpoint = field(device, "mountpoint");
    Gadget {
        device: field(device, "path").to_string(),
        mountpoint: (!mountpoint.is_empty()).then(|| PathBuf::from(mountpoint)),
    }
}

/// The FAT filesystems of every console in the output of
/// `lsblk -J -o PATH,TYPE,MODEL,VENDOR,FSTYPE,MOUNTPOINT`. Which console each one belongs to is
/// for [`Owner`] to say.
pub fn find_gadgets(lsblk_json: &str) -> Result<Vec<Gadget>, Error> {
    let json: serde_json::Value = serde_json::from_str(lsblk_json)
        .map_err(|e| Error::Command(tr!("cannot read the output of lsblk: {error}", error = e)))?;
    let mut found = Vec::new();
    for disk in json.get("blockdevices").and_then(serde_json::Value::as_array).into_iter().flatten() {
        if field(disk, "model") != GADGET_MODEL || field(disk, "vendor") != GADGET_VENDOR {
            continue;
        }
        let children = disk.get("children").and_then(serde_json::Value::as_array);
        for candidate in std::iter::once(disk).chain(children.into_iter().flatten()) {
            if field(candidate, "fstype") == "vfat" && !field(candidate, "path").is_empty() {
                found.push(gadget(candidate));
            }
        }
    }
    Ok(found)
}

const POLL: Duration = Duration::from_millis(250);
const AUTOMOUNT_GRACE: Duration = Duration::from_secs(3);
const UNMOUNT_ATTEMPTS: u32 = 5;
/// How long a disk whose owner cannot be told may stay there before giving up: the system may
/// still be describing it.
pub(crate) const DOUBT_GRACE: Duration = Duration::from_secs(5);

pub(crate) fn run(program: &str, args: &[&str]) -> Result<String, Error> {
    let tool = find_program(program).ok_or(Error::MissingTool {
        tool: if program == "lsblk" { "lsblk" } else { "udisksctl" },
        why: tr_noop!("it is needed to reach the console's storage (packages util-linux and udisks2)"),
    })?;
    let output =
        Command::new(tool).args(args).stdin(Stdio::null()).output().map_err(|e| {
            Error::Command(tr!("cannot run {program}: {error}", program = program, error = e))
        })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        Err(Error::Command(tr!("{program} failed: {error}", program = program, error = err.trim())))
    }
}

/// The disks of this computer as one console may claim them: it knows which ones were there
/// before the console was asked for its storage.
#[derive(Debug)]
pub(crate) struct Claimant<P = Sysfs> {
    owner: Owner,
    kind: VolumeKind,
    before: Vec<Identity>,
    plugs: PhantomData<fn() -> P>,
}

impl<P: Plugs> Claimant<P> {
    /// Make it before the console enters transfer mode.
    pub(crate) fn new(owner: Owner, kind: VolumeKind) -> Claimant<P> {
        Claimant { owner, kind, before: P::present(), plugs: PhantomData }
    }

    /// The `found` volumes that belong to the console; `device` gives the path of each.
    pub(crate) fn own<T>(&self, found: Vec<T>, device: impl Fn(&T) -> &str) -> Result<Vec<T>, Error> {
        let things: Vec<_> = found.iter().map(|v| P::thing(device(v), &self.before)).collect();
        let own = self.owner.own(&things).map_err(|doubt| Error::NotOwned { volume: self.kind, doubt })?;
        Ok(found.into_iter().enumerate().filter(|(i, _)| own.contains(i)).map(|(_, v)| v).collect())
    }

    /// The `mounted` devices that belong to the console and have to be unmounted.
    pub(crate) fn in_use(&self, mounted: Vec<String>) -> Result<Vec<String>, Error> {
        in_use(self.own(mounted, String::as_str))
    }

    /// The volume of `device` mounted at `root`, tied to the console and to this very plug.
    pub(crate) fn volume(&self, root: PathBuf, device: &str) -> Result<Volume, Error> {
        let mounted = P::mounted(&root)?;
        if !mounted.is(device) {
            return Err(Error::Replaced(root));
        }
        let (owner, kind, at) = (self.owner.clone(), self.kind, root.clone());
        let thing = P::thing(device, &self.before);
        let volume = Volume::new(root, move || {
            if P::mounted(&at)? != mounted {
                return Err(Error::Replaced(at.clone()));
            }
            owner.claim(&thing).map(|_| ()).map_err(|doubt| Error::NotOwned { volume: kind, doubt })
        });
        volume.root()?;
        Ok(volume)
    }
}

/// What tells the disks of a computer apart.
pub mod plugs {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{Doing, Error, io_error};
    use crate::place::{Place, Thing};

    const SYSFS: &str = "/sys";

    /// One plug of a disk: its path in sysfs holds the port and a number that grows each time.
    pub type Identity = PathBuf;

    /// Where the disks are plugged in, and which one is mounted where.
    pub trait Plugs {
        /// Every disk there is now.
        fn present() -> Vec<Identity>;
        /// The disk called `device`, for a console that met those of `before`.
        fn thing(device: &str, before: &[Identity]) -> Thing;
        /// The disk mounted at `root`.
        fn mounted(root: &Path) -> Result<Mounted, Error>;
    }

    /// The disk behind a mount point.
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Mounted {
        number: u64,
        identity: Option<Identity>,
    }

    impl Mounted {
        /// False when the disk mounted there is known and is not `device`.
        pub(super) fn is(&self, device: &str) -> bool {
            self.identity.as_ref().is_none_or(|id| id.file_name().is_some_and(|n| n == name(device)))
        }
    }

    /// The real disks, as Linux describes them.
    #[derive(Clone, Copy, Debug)]
    pub struct Sysfs;

    fn name(device: &str) -> &str {
        device.rsplit('/').next().unwrap_or(device)
    }

    fn identity(device: &str) -> Option<Identity> {
        fs::canonicalize(Path::new(SYSFS).join("class/block").join(name(device))).ok()
    }

    impl Plugs for Sysfs {
        fn present() -> Vec<Identity> {
            fs::read_dir(Path::new(SYSFS).join("class/block"))
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .filter_map(|e| fs::canonicalize(e.path()).ok())
                .collect()
        }

        fn thing(device: &str, before: &[Identity]) -> Thing {
            Thing {
                place: Place::of_block(Path::new(SYSFS), name(device)),
                appeared: identity(device).is_some_and(|id| !before.contains(&id)),
            }
        }

        #[cfg(target_os = "linux")]
        fn mounted(root: &Path) -> Result<Mounted, Error> {
            use std::os::unix::fs::MetadataExt;
            let number = fs::metadata(root).map_err(|e| io_error(Doing::Read, root, &e))?.dev();
            let major = ((number >> 8) & 0xfff) | ((number >> 32) & 0xffff_f000);
            let minor = (number & 0xff) | ((number >> 12) & 0xffff_ff00);
            let link = Path::new(SYSFS).join("dev/block").join(format!("{major}:{minor}"));
            Ok(Mounted { number, identity: fs::canonicalize(link).ok() })
        }

        #[cfg(not(target_os = "linux"))]
        fn mounted(root: &Path) -> Result<Mounted, Error> {
            fs::metadata(root).map(|_| Mounted::default()).map_err(|e| io_error(Doing::Read, root, &e))
        }
    }
}

use plugs::{Identity, Plugs, Sysfs};

/// When to stop waiting for a disk that is there but whose owner cannot be told.
#[derive(Debug, Default)]
pub(crate) struct Hesitation {
    since: Option<Instant>,
    last: Option<Error>,
}

impl Hesitation {
    /// Turns "not its own" into "not there yet", until nothing more can be expected.
    pub(crate) fn weigh<T: Default>(&mut self, found: Result<T, Error>) -> Result<T, Error> {
        let doubt = match &found {
            Err(Error::NotOwned { doubt, .. }) => *doubt,
            _ => {
                *self = Hesitation::default();
                return found;
            }
        };
        let since = *self.since.get_or_insert_with(Instant::now);
        let settled = matches!(doubt, Doubt::Unknown | Doubt::Former) && since.elapsed() >= DOUBT_GRACE;
        if settled || doubt == Doubt::Untried {
            return found;
        }
        self.last = found.err();
        Ok(T::default())
    }

    /// Why nothing was used, once the time is over.
    pub(crate) fn or(self, otherwise: Error) -> Error {
        self.last.unwrap_or(otherwise)
    }
}

/// The pad storage of one console reached through `lsblk` and `udisksctl`: mounted by the desktop
/// or, failing that, by `udisksctl mount`, and always unmounted by [`Storage::detach`].
#[derive(Debug)]
pub struct Udisks {
    claimant: Claimant,
    device: Option<String>,
    read_only: bool,
}

impl Udisks {
    /// `read_only` mounts the volume read-only when it has to be mounted here.
    pub fn new(owner: Owner, read_only: bool) -> Self {
        Udisks { claimant: Claimant::new(owner, VolumeKind::PadStorage), device: None, read_only }
    }

    /// `udisksctl` arguments that mount `device`.
    pub fn mount_args(device: &str, read_only: bool) -> Vec<String> {
        let mut args: Vec<String> =
            ["mount", "--no-user-interaction", "-b", device].iter().map(|s| s.to_string()).collect();
        if read_only {
            args.extend(["-o".to_string(), "ro".to_string()]);
        }
        args
    }

    fn listed() -> Result<Vec<Gadget>, Error> {
        find_gadgets(&run("lsblk", &["-J", "-o", "PATH,TYPE,MODEL,VENDOR,FSTYPE,MOUNTPOINT"])?)
    }

    fn own(&self) -> Result<Vec<Gadget>, Error> {
        self.claimant.own(Udisks::listed()?, |g| &g.device)
    }

    fn mounted(&self) -> Result<Vec<String>, Error> {
        let mounted = Udisks::listed()?.into_iter().filter(|g| g.mountpoint.is_some()).map(|g| g.device);
        self.claimant.in_use(mounted.collect())
    }
}

impl Storage for Udisks {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, Error> {
        let deadline = Instant::now() + timeout;
        let mut first_seen: Option<Instant> = None;
        let mut mount_tried = false;
        let mut hesitation = Hesitation::default();
        loop {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            let mut own = hesitation.weigh(self.own())?;
            if own.len() > 1 {
                return Err(Error::Ambiguous(own.into_iter().map(|g| g.device).collect()));
            }
            if let Some(g) = own.pop() {
                self.device = Some(g.device.clone());
                match g.mountpoint {
                    Some(root) if looks_like_pad_storage(&root) => {
                        return self.claimant.volume(root, &g.device);
                    }
                    Some(root) => return Err(Error::NotPadStorage(root)),
                    None => {
                        let seen = *first_seen.get_or_insert_with(Instant::now);
                        if !mount_tried && seen.elapsed() >= AUTOMOUNT_GRACE {
                            mount_tried = true;
                            let args = Udisks::mount_args(&g.device, self.read_only);
                            let args: Vec<&str> = args.iter().map(String::as_str).collect();
                            run("udisksctl", &args)?;
                        }
                    }
                }
            }
            if Instant::now() >= deadline {
                return Err(hesitation.or(Error::VolumeNotFound));
            }
            std::thread::sleep(POLL);
        }
    }

    fn detach(&mut self) -> Result<(), Error> {
        let Some(device) = self.device.clone() else { return Ok(()) };
        unmount(|| Ok(self.mounted()?.into_iter().filter(|d| *d == device).collect()))
    }

    fn release(&mut self) -> Result<(), Error> {
        unmount(|| self.mounted())
    }
}

/// What a console still has in use here. A disk of another console, or the absence of the console
/// itself, leaves nothing to unmount; a disk whose owner is unknown is an error, because the
/// console must not be told that nothing uses its storage.
pub(crate) fn in_use<T>(own: Result<Vec<T>, Error>) -> Result<Vec<T>, Error> {
    match own {
        Err(Error::NotOwned { doubt: Doubt::OtherConsole | Doubt::Gone, .. }) => Ok(Vec::new()),
        own => own,
    }
}

/// Unmounts what `mounted` lists until it lists nothing.
pub(crate) fn unmount(mounted: impl Fn() -> Result<Vec<String>, Error>) -> Result<(), Error> {
    let mut last = Ok(());
    for attempt in 0..UNMOUNT_ATTEMPTS {
        let devices = mounted()?;
        if devices.is_empty() {
            return Ok(());
        }
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(1));
        }
        for device in &devices {
            last = run("udisksctl", &["unmount", "--no-user-interaction", "-b", device]).map(|_| ());
        }
    }
    if mounted()?.is_empty() {
        return Ok(());
    }
    last.and(Err(Error::Command(tr!("the volume is mounted again each time it is unmounted"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_size_function_reads_decimal() {
        assert_eq!(size_text(512), "512 B");
        assert_eq!(size_text(2_560_000), "2.6 MB");
        assert_eq!(size_text(128_200_000_000), "128.2 GB");
        assert_eq!(size_text(119_400_000_000), "119.4 GB");
        assert_eq!(size_text(1_000_000_000), "1.0 GB");
    }

    #[test]
    fn stems_are_fat_safe() {
        assert_eq!(file_stem_for("Music Bed"), "Music_Bed");
        assert_eq!(file_stem_for("  Épique: intro / v2?.mp3 "), "pique_intro_v2_mp3");
        assert_eq!(file_stem_for("***"), "Sound");
        assert_eq!(file_stem_for("con"), "con_");
        assert_eq!(file_stem_for(&"a".repeat(80)).len(), MAX_STEM);
    }

    #[test]
    fn header_is_the_console_format() {
        let h = wav_header(600);
        assert_eq!(&h[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([h[4], h[5], h[6], h[7]]), 636);
        assert_eq!(u32::from_le_bytes([h[28], h[29], h[30], h[31]]), 288_000);
        assert_eq!(u16::from_le_bytes([h[32], h[33]]), 6);
    }

    #[test]
    fn speed_filters() {
        assert_eq!(speed_filter(Speed::NORMAL), None);
        assert_eq!(speed_filter(Speed::new(1.0, false)), None);
        assert_eq!(speed_filter(Speed::new(1.25, true)).as_deref(), Some("atempo=1.25"));
        assert_eq!(speed_filter(Speed::new(0.5, true)).as_deref(), Some("atempo=0.5"));
        assert_eq!(speed_filter(Speed::new(2.0, true)).as_deref(), Some("atempo=2"));
        assert_eq!(
            speed_filter(Speed { factor: 3.0, keep_pitch: true }).as_deref(),
            Some("atempo=2,atempo=1.5")
        );
        assert_eq!(
            speed_filter(Speed { factor: 0.2, keep_pitch: true }).as_deref(),
            Some("atempo=0.5,atempo=0.5,atempo=0.8")
        );
        assert_eq!(
            speed_filter(Speed::new(1.25, false)).as_deref(),
            Some("aresample=48000,asetrate=60000,aresample=48000")
        );
        assert_eq!(
            speed_filter(Speed::new(0.75, false)).as_deref(),
            Some("aresample=48000,asetrate=36000,aresample=48000")
        );
    }

    #[test]
    fn speeds_snap_to_the_steps() {
        assert_eq!(Speed::new(1.234, true).factor, 1.25);
        assert_eq!(Speed::new(9.0, false), Speed { factor: 2.0, keep_pitch: false });
        assert_eq!(Speed::new(0.1, true).factor, 0.5);
        assert_eq!(Speed::new(f64::NAN, true), Speed::NORMAL);
        assert!(Speed::new(1.01, false).is_normal());
        assert!((Speed::new(1.25, true).length(2.5) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn ffmpeg_gets_the_filter_before_the_output_format() {
        let args = ffmpeg_args_with(Path::new("/in.wav"), Some("atempo=1.5"));
        let args: Vec<&str> = args.iter().filter_map(|a| a.to_str()).collect();
        let at = args.iter().position(|a| *a == "-af").expect("filter option");
        assert_eq!(args[at + 1], "atempo=1.5");
        assert!(at > args.iter().position(|a| *a == "/in.wav").expect("input"));
        assert!(at < args.iter().position(|a| *a == "pipe:1").expect("output"));
        assert_eq!(ffmpeg_args_with(Path::new("/in.wav"), None), ffmpeg_args(Path::new("/in.wav")));
        assert!(!ffmpeg_args(Path::new("/in.wav")).iter().any(|a| a == "-af"));
    }

    fn tone(path: &Path, frames: usize) {
        let mut data = Vec::with_capacity(frames * 6);
        for i in 0..frames {
            let v = ((i as f64 * 0.05).sin() * 3_000_000.0) as i32;
            let b = v.to_le_bytes();
            data.extend_from_slice(&[b[0], b[1], b[2], b[0], b[1], b[2]]);
        }
        let mut bytes = wav_header(data.len() as u32).to_vec();
        bytes.extend_from_slice(&data);
        fs::write(path, bytes).expect("write wav");
    }

    #[test]
    fn ffmpeg_renders_a_sound_twice_as_fast() {
        if find_program("ffmpeg").is_none() {
            eprintln!("ffmpeg is not installed: skipped");
            return;
        }
        let dir = tempfile::tempdir().expect("temp dir");
        let source = dir.path().join("tone.wav");
        tone(&source, 48_000);
        for keep_pitch in [true, false] {
            let output = dir.path().join(format!("fast-{keep_pitch}.wav"));
            render(&source, &output, Some(Speed::new(2.0, keep_pitch))).expect("render");
            assert_eq!(wav_format(&output).expect("read"), Some(WavFormat::CONSOLE));
            let frames = crate::audio::info(&output).expect("info").frames();
            assert!((22_800..=25_200).contains(&frames), "{frames} frames at 2x, keep pitch {keep_pitch}");
        }
    }

    #[test]
    fn the_transfer_mode_names_the_volume() {
        assert_eq!(VolumeKind::of_mode(TRANSFER_SD), Some(VolumeKind::SdCard));
        assert_eq!(VolumeKind::of_mode(TRANSFER_ON), Some(VolumeKind::PadStorage));
        assert_eq!(VolumeKind::of_mode(3), None);
    }

    #[test]
    fn read_only_storage_mounts_read_only() {
        assert_eq!(
            Udisks::mount_args("/dev/sdz1", false),
            ["mount", "--no-user-interaction", "-b", "/dev/sdz1"]
        );
        assert_eq!(Udisks::mount_args("/dev/sdz1", true).last().map(String::as_str), Some("ro"));
    }

    fn doubtful(doubt: Doubt) -> Error {
        Error::NotOwned { volume: VolumeKind::SdCard, doubt }
    }

    #[test]
    fn a_disk_of_another_console_is_waited_out_and_a_doubtful_one_is_refused() {
        let mut patient = Hesitation { since: Some(Instant::now() - DOUBT_GRACE), ..Default::default() };
        let other: Result<Vec<u8>, Error> = patient.weigh(Err(doubtful(Doubt::OtherConsole)));
        assert_eq!(other, Ok(Vec::new()), "ours may still appear");
        assert_eq!(patient.or(Error::CardNotFound), doubtful(Doubt::OtherConsole));
        let mut hopeless = Hesitation::default();
        assert_eq!(hopeless.weigh::<Vec<u8>>(Err(doubtful(Doubt::Unknown))), Ok(Vec::new()));
        hopeless.since = Some(Instant::now() - DOUBT_GRACE);
        assert_eq!(hopeless.weigh::<Vec<u8>>(Err(doubtful(Doubt::Unknown))), Err(doubtful(Doubt::Unknown)));
        assert_eq!(Hesitation::default().or(Error::CardNotFound), Error::CardNotFound);
    }

    #[test]
    fn unmounting_never_concerns_the_disk_of_another_console() {
        assert_eq!(in_use::<String>(Err(doubtful(Doubt::OtherConsole))), Ok(Vec::new()));
        assert_eq!(in_use::<String>(Err(doubtful(Doubt::Gone))), Ok(Vec::new()));
        assert!(
            in_use::<String>(Err(doubtful(Doubt::Unknown))).is_err(),
            "the console is not told it is free"
        );
        assert_eq!(in_use(Ok(vec!["/dev/sdz".into()])), Ok(vec!["/dev/sdz".to_string()]));
    }

    #[test]
    fn a_volume_is_checked_each_time_its_root_is_asked() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        let replaced = Arc::new(AtomicBool::new(false));
        let seen = replaced.clone();
        let volume = Volume::new("/run/media/x", move || match seen.load(Ordering::SeqCst) {
            true => Err(Error::Replaced("/run/media/x".into())),
            false => Ok(()),
        });
        assert_eq!(volume.root(), Ok(Path::new("/run/media/x")));
        replaced.store(true, Ordering::SeqCst);
        assert!(matches!(volume.root(), Err(Error::Replaced(_))));
    }

    #[test]
    fn volume_files_stay_inside_the_pads_folder() {
        let root = Path::new("/mnt/x");
        assert_eq!(
            volume_file(root, "/Application/emmc-data/pads/3/a.wav"),
            Some(PathBuf::from("/mnt/x/pads/3/a.wav"))
        );
        assert_eq!(volume_file(root, "/Application/emmc-data/pads/../etc"), None);
        assert_eq!(volume_file(root, "/other/3/a.wav"), None);
    }
}
