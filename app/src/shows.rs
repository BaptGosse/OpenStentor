//! Show files saved on this computer: the library, its operations, comparisons and the glue
//! that runs a restore on a connected console.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};
use opencaster_device::pads::{self, PadType};
use opencaster_device::reconnect::Reason;
use opencaster_device::restore::execute::{Controls, Host, Interruption, Pace, Progress, Report, Request};
use opencaster_device::restore::{self, Danger, ItemRef, NotRestorable, Options, Plan, Selection, Stage};
use opencaster_device::snapshot::archive::{MAX_DOCUMENT, MAX_FILE, MAX_SOUND, MAX_TOTAL};
use opencaster_device::snapshot::{ARCHIVE_EXTENSION, Header, JSON_EXTENSION, PadSound, Summary};
use opencaster_device::{ExportOptions, Show, Transport, audio_cache, inputs, level};
use opencaster_protocol::{Change, Node, Value};
use serde_json::{Value as Json, json};

use crate::backend::Backend;
use crate::backups::{self, Kind, RestoreLog};
use crate::connection::Loss;
use crate::pages::channels::channel_label_for;
use crate::view;

const INDEX_FILE: &str = ".index.json";
const INDEX_VERSION: u64 = 2;
const DATE_PREFIX_LEN: usize = "2026-12-16 10.00.00 ".len();
/// Room for sounds in a show file, the state and the manifest set aside.
const SOUND_ROOM: u64 = MAX_TOTAL - 2 * MAX_DOCUMENT;

/// A channel of a [`Picture`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PictureStrip {
    /// The number the interface gives it: "1" to "6", "V1" to "V3", then "10".
    pub label: String,
    /// Name of the source, empty without one.
    pub name: String,
    /// `0xRRGGBB`.
    pub colour: Option<u32>,
}

/// A pad of a [`Picture`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PicturePad {
    pub name: String,
    /// Index in the pad palette of the console.
    pub colour: Option<u8>,
    pub assigned: bool,
}

/// What a setup looks like at a glance: its channels, those without a fader included, and the
/// pads of its first bank.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub strips: Vec<PictureStrip>,
    pub pads: Vec<PicturePad>,
}

impl Picture {
    pub fn of(tree: &Node) -> Picture {
        let mut strips: Vec<PictureStrip> = view::strips(tree)
            .into_iter()
            .map(|s| PictureStrip { label: s.label, name: s.name, colour: s.colour })
            .collect();
        let physical = opencaster_device::layout::Layout::of(tree).physical_faders;
        for channel in strips.len()..tree.children_named("CHANNEL").count() {
            let Some(input) = inputs::channel_source(tree, channel).and_then(|id| inputs::input(tree, id))
            else {
                continue;
            };
            strips.push(PictureStrip {
                label: channel_label_for(channel, physical),
                name: input.label().text,
                colour: tree
                    .at(&input.path)
                    .and_then(|n| n.prop("inputColour")?.as_str())
                    .and_then(view::parse_colour),
            });
        }
        Picture {
            strips,
            pads: view::pads_of_bank(tree, 0)
                .into_iter()
                .map(|p| PicturePad { name: p.label, colour: p.colour, assigned: p.assigned })
                .collect(),
        }
    }

    fn to_json(&self) -> Json {
        json!({
            "strips": self.strips.iter().map(|s| json!([s.label, s.name, s.colour])).collect::<Vec<_>>(),
            "pads": self.pads.iter().map(|p| json!([p.name, p.colour, p.assigned])).collect::<Vec<_>>(),
        })
    }

    fn from_json(v: &Json) -> Option<Picture> {
        let text = |v: &Json, i: usize| v.get(i).and_then(Json::as_str).unwrap_or_default().to_string();
        let number = |v: &Json, i: usize| v.get(i).and_then(Json::as_u64);
        Some(Picture {
            strips: v
                .get("strips")?
                .as_array()?
                .iter()
                .map(|s| PictureStrip {
                    label: text(s, 0),
                    name: text(s, 1),
                    colour: number(s, 2).and_then(|c| u32::try_from(c).ok()),
                })
                .collect(),
            pads: v
                .get("pads")?
                .as_array()?
                .iter()
                .map(|p| PicturePad {
                    name: text(p, 0),
                    colour: number(p, 1).and_then(|c| u8::try_from(c).ok()),
                    assigned: p.get(2).and_then(Json::as_bool).unwrap_or(false),
                })
                .collect(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShowInfo {
    pub name: String,
    pub exported_at: Option<Timestamp>,
    pub firmware: Option<String>,
    pub redacted: bool,
    pub path: PathBuf,
    pub notes: String,
    pub tags: Vec<String>,
    pub device: String,
    pub uuid: Option<String>,
    pub app_version: Option<String>,
    pub summary: Option<Summary>,
    /// Pad sounds stored in the file.
    pub sounds: usize,
    /// True for a zip (`.ocshow`) file.
    pub archive: bool,
    pub bytes: u64,
    /// Empty when the state of the show could not be read.
    pub picture: Picture,
}

impl ShowInfo {
    pub fn date(&self) -> String {
        self.exported_at
            .map(|t| t.to_zoned(TimeZone::system()).strftime("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default()
    }
}

fn file_stem(name: &str) -> String {
    let clean: String =
        name.chars().map(|c| if c.is_alphanumeric() || " -_.()".contains(c) { c } else { '_' }).collect();
    let clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() { "Show".into() } else { clean }
}

fn is_library_file(path: &Path) -> bool {
    let visible = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| !n.starts_with('.'));
    let known = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e == JSON_EXTENSION || e == ARCHIVE_EXTENSION);
    known && visible
}

fn create_unique(dir: &Path, base: &str, extension: &str) -> io::Result<(File, PathBuf)> {
    fs::create_dir_all(dir)?;
    for attempt in 1..100 {
        let name = if attempt == 1 {
            format!("{base}.{extension}")
        } else {
            format!("{base} ({attempt}).{extension}")
        };
        let path = dir.join(name);
        match File::create_new(&path) {
            Ok(file) => return Ok((file, path)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "too many shows saved in the same second"))
}

/// Writes `show` into `dir` under a new, dated file name, never over an existing file. `label`
/// goes between the date and the name (`auto`, `before restore`); the container is the zip file
/// when `archive` is set or sounds are stored, plain JSON otherwise. A show that could not be
/// loaded again is not saved.
pub fn write_new(show: &mut Show, dir: &Path, label: Option<&str>, archive: bool) -> io::Result<PathBuf> {
    let now = Zoned::now();
    show.exported_at = Some(now.timestamp().to_string());
    let archive = archive || !show.sounds.is_empty();
    let label = label.map(|l| format!("{l} ")).unwrap_or_default();
    let base = format!("{} {label}{}", now.strftime("%Y-%m-%d %H.%M.%S"), file_stem(&show.name));
    let (mut file, path) =
        create_unique(dir, &base, if archive { ARCHIVE_EXTENSION } else { JSON_EXTENSION })?;
    let written = show.write_to(&mut file, archive).map_err(io::Error::other).and_then(|()| file.sync_all());
    if let Err(e) = written {
        let _ = fs::remove_file(&path);
        return Err(e);
    }
    Ok(path)
}

/// Writes `show` into `dir` as a plain JSON file; never overwrites a file.
pub fn save(show: &mut Show, dir: &Path) -> io::Result<PathBuf> {
    write_new(show, dir, None, false)
}

/// What [`attach_sounds`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attached {
    pub stored: usize,
    /// Pads whose sound has a local copy that does not fit in a show file.
    pub too_large: Vec<i32>,
}

/// Pad sounds found in `cache_dir` (the local copies of sounds read from or sent to the console)
/// are stored in `show`, as long as the file can be loaded again. The others stay on the console
/// only; those left out because of their size are also named in the notes of the show.
pub fn attach_sounds(show: &mut Show, cache_dir: &Path) -> Attached {
    attach_within(show, cache_dir, MAX_SOUND, SOUND_ROOM)
}

fn attach_within(show: &mut Show, cache_dir: &Path, largest: u64, mut room: u64) -> Attached {
    show.sounds.clear();
    let mut out = Attached::default();
    for pad in pads::pads(&show.tree) {
        if pad.kind != PadType::Sound || pad.file_path.is_empty() {
            continue;
        }
        let Some(local) = audio_cache::find(cache_dir, pad.index, &pad.file_path) else { continue };
        let Ok(file) = File::open(&local) else { continue };
        let limit = largest.min(room);
        let mut data = Vec::new();
        if file.take(limit + 1).read_to_end(&mut data).is_err() {
            continue;
        }
        if data.len() as u64 > limit {
            out.too_large.push(pad.index);
            continue;
        }
        room -= data.len() as u64;
        let file_name = pad.file_path.rsplit('/').next().unwrap_or("sound").to_string();
        show.sounds.push(PadSound {
            pad_index: pad.index,
            file_name,
            console_path: pad.file_path.clone(),
            data,
        });
    }
    out.stored = show.sounds.len();
    if !out.too_large.is_empty() {
        let pads: Vec<String> = out.too_large.iter().map(|i| (i + 1).to_string()).collect();
        let note = format!("Sounds too large for this file, not stored: pads {}.", pads.join(", "));
        if !show.notes.contains(&note) {
            show.notes = if show.notes.is_empty() { note } else { format!("{}\n{note}", show.notes) };
        }
    }
    out
}

fn info_of(path: PathBuf, header: Header, picture: Picture, bytes: u64) -> ShowInfo {
    ShowInfo {
        name: header.name,
        exported_at: header.exported_at.as_deref().and_then(|t| t.parse().ok()),
        firmware: header.firmware,
        redacted: !header.redacted.is_empty(),
        path,
        notes: header.notes,
        tags: header.tags,
        device: header.device,
        uuid: header.uuid,
        app_version: header.app_version,
        summary: header.summary,
        sounds: header.sounds.len(),
        archive: header.archive,
        bytes,
        picture,
    }
}

type Stamp = (u64, u64);

/// What the index remembers about a file.
#[derive(Clone)]
struct Known {
    stamp: Stamp,
    header: Header,
    picture: Picture,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((meta.len(), u64::try_from(modified.as_nanos()).ok()?))
}

fn read_index(dir: &Path) -> BTreeMap<String, Known> {
    let Ok(text) = fs::read_to_string(dir.join(INDEX_FILE)) else { return BTreeMap::new() };
    let Ok(json) = serde_json::from_str::<Json>(&text) else { return BTreeMap::new() };
    if json.get("version").and_then(Json::as_u64) != Some(INDEX_VERSION) {
        return BTreeMap::new();
    }
    let Some(files) = json.get("files").and_then(Json::as_object) else { return BTreeMap::new() };
    files
        .iter()
        .filter_map(|(name, entry)| {
            let size = entry.get("size")?.as_u64()?;
            let modified = entry.get("modified")?.as_u64()?;
            let header = Header::from_json(entry.get("header")?)?;
            let picture = Picture::from_json(entry.get("picture")?)?;
            Some((name.clone(), Known { stamp: (size, modified), header, picture }))
        })
        .collect()
}

fn write_index(dir: &Path, entries: &BTreeMap<String, Known>) {
    let files: serde_json::Map<String, Json> = entries
        .iter()
        .map(|(name, known)| {
            let (size, modified) = known.stamp;
            let entry = json!({
                "size": size, "modified": modified,
                "header": known.header.to_json(), "picture": known.picture.to_json(),
            });
            (name.clone(), entry)
        })
        .collect();
    let text = json!({ "version": INDEX_VERSION, "files": files }).to_string();
    let partial = dir.join(format!("{INDEX_FILE}.new"));
    if fs::write(&partial, text).is_ok() {
        let _ = fs::rename(&partial, dir.join(INDEX_FILE));
    }
}

/// Saved shows, most recent first. Files that are not show files are ignored. What describes a
/// file is read once and remembered in `.index.json` until the file changes, so a long library
/// lists quickly.
pub fn list(dir: &Path) -> Vec<ShowInfo> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let cached = read_index(dir);
    let mut fresh: BTreeMap<String, Known> = BTreeMap::new();
    let mut shows: Vec<ShowInfo> = Vec::new();
    for path in entries.flatten().map(|e| e.path()).filter(|p| p.is_file() && is_library_file(p)) {
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else { continue };
        let Some(current) = stamp(&path) else { continue };
        let known = match cached.get(&name) {
            Some(known) if known.stamp == current => known.clone(),
            _ => match Show::read_header(&path) {
                Ok(header) => {
                    let picture = Show::load_state(&path).map(|s| Picture::of(&s.tree)).unwrap_or_default();
                    Known { stamp: current, header, picture }
                }
                Err(_) => continue,
            },
        };
        fresh.insert(name, known.clone());
        shows.push(info_of(path, known.header, known.picture, current.0));
    }
    let unchanged = cached.len() == fresh.len()
        && cached.iter().all(|(k, known)| fresh.get(k).is_some_and(|f| f.stamp == known.stamp));
    if !unchanged {
        write_index(dir, &fresh);
    }
    shows.sort_by(|a, b| b.exported_at.cmp(&a.exported_at).then_with(|| b.path.cmp(&a.path)));
    shows
}

/// Loads a show, changes it and writes it back to the same path, replacing the file atomically.
fn edit(path: &Path, change: impl FnOnce(&mut Show)) -> io::Result<()> {
    let mut show = Show::load(path).map_err(io::Error::other)?;
    change(&mut show);
    show.save(path)
}

fn container_of(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == ARCHIVE_EXTENSION)
}

/// Gives a show another name. The file is renamed after it, keeping its date, unless that name
/// is taken.
pub fn rename(path: &Path, name: &str) -> io::Result<PathBuf> {
    let name = name.trim();
    if name.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "a show needs a name"));
    }
    edit(path, |show| show.name = name.to_string())?;
    let (Some(dir), Some(old)) = (path.parent(), path.file_stem().and_then(|s| s.to_str())) else {
        return Ok(path.to_path_buf());
    };
    let prefix = match old.get(..DATE_PREFIX_LEN) {
        Some(p) if p.as_bytes().get(4) == Some(&b'-') && p.ends_with(' ') => p,
        _ => return Ok(path.to_path_buf()),
    };
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or(JSON_EXTENSION);
    let target = dir.join(format!("{prefix}{}.{extension}", file_stem(name)));
    if target == path || target.exists() {
        return Ok(path.to_path_buf());
    }
    fs::rename(path, &target)?;
    Ok(target)
}

pub fn set_notes(path: &Path, notes: &str, tags: &[String]) -> io::Result<()> {
    edit(path, |show| {
        show.notes = notes.to_string();
        show.tags = tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
    })
}

/// Copies a show under a new file name; the copy is called "<name> copy".
pub fn duplicate(path: &Path) -> io::Result<PathBuf> {
    let mut show = Show::load(path).map_err(io::Error::other)?;
    show.name = format!("{} copy", show.name);
    let dir = path.parent().unwrap_or(Path::new("."));
    let original_date = show.exported_at.clone();
    let written = write_new(&mut show, dir, None, container_of(path))?;
    if let Some(date) = original_date {
        edit(&written, |s| s.exported_at = Some(date))?;
    }
    Ok(written)
}

/// A name for the next show: the one it has on the console, numbered when a saved show has it.
pub fn proposed_name(shows: &[ShowInfo], console_show: &str) -> String {
    let base = match console_show.trim() {
        "" => "Show",
        name => name,
    };
    let taken = |name: &str| shows.iter().any(|s| s.name.eq_ignore_ascii_case(name));
    if !taken(base) {
        return base.to_string();
    }
    (2..).map(|n| format!("{base} {n}")).find(|name| !taken(name)).unwrap_or_else(|| base.to_string())
}

/// Stores the pad sounds found in `cache_dir` in a show that is already saved. A plain file
/// becomes a `.ocshow` one, and the plain one goes to the trash. Sounds stored before stay.
/// Returns where the show is now.
pub fn add_sounds(path: &Path, cache_dir: &Path, trash: &dyn Trash) -> Result<(PathBuf, Attached), String> {
    let mut show = Show::load(path)?;
    let before = std::mem::take(&mut show.sounds);
    let mut attached = attach_sounds(&mut show, cache_dir);
    let mut room = SOUND_ROOM - show.sounds.iter().map(|s| s.data.len() as u64).sum::<u64>();
    for old in before {
        let size = old.data.len() as u64;
        if size <= room && show.sound_for(old.pad_index).is_none() {
            room -= size;
            show.sounds.push(old);
        }
    }
    attached.stored = show.sounds.len();
    if show.sounds.is_empty() {
        return Ok((path.to_path_buf(), attached));
    }
    if container_of(path) {
        show.save(path).map_err(|e| e.to_string())?;
        return Ok((path.to_path_buf(), attached));
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    let base = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Show");
    let (mut file, target) = create_unique(dir, base, ARCHIVE_EXTENSION).map_err(|e| e.to_string())?;
    let written = show.write_to(&mut file, true).and_then(|()| file.sync_all().map_err(|e| e.to_string()));
    if let Err(e) = written {
        let _ = fs::remove_file(&target);
        return Err(e);
    }
    trash.trash(path).map_err(|e| e.to_string())?;
    Ok((target, attached))
}

/// Puts the credentials left out of a saved show back from the state of the console it was
/// saved from. Returns how many.
pub fn add_credentials(path: &Path, console: &Node) -> Result<usize, String> {
    fn fill(node: &mut Node, from: &Node, redacted: &[String]) -> usize {
        let mut filled = 0;
        for (key, value) in &mut node.props {
            let blank = matches!(value, Value::String(s) if s.is_empty());
            if blank
                && redacted.iter().any(|r| r.split_once('.') == Some((node.name.as_str(), key.as_str())))
                && let Some(Value::String(s)) = from.prop(key)
                && !s.is_empty()
            {
                *value = Value::String(s.clone());
                filled += 1;
            }
        }
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for child in &mut node.children {
            let nth = seen.entry(child.name.clone()).or_default();
            let twin = from.children.iter().filter(|c| c.name == child.name).nth(*nth);
            if let Some(twin) = twin {
                filled += fill(child, twin, redacted);
            }
            *nth += 1;
        }
        filled
    }
    let mut show = Show::load(path)?;
    let redacted = std::mem::take(&mut show.redacted);
    let filled = fill(&mut show.tree, console, &redacted);
    if filled > 0 {
        show.save(path).map_err(|e| e.to_string())?;
    }
    Ok(filled)
}

/// Copies an automatic backup into the library, as a show like the others called `name`.
pub fn keep_backup(backup: &Path, shows_dir: &Path, name: &str) -> Result<PathBuf, String> {
    let mut show = Show::load(backup)?;
    let date = show.exported_at.clone();
    show.name = name.to_string();
    show.tags.clear();
    let path = write_new(&mut show, shows_dir, None, container_of(backup)).map_err(|e| e.to_string())?;
    edit(&path, |s| s.exported_at = date).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Where deleted files go. A deleted show is never removed for good.
pub trait Trash {
    fn trash(&self, path: &Path) -> io::Result<()>;
}

/// The desktop trash: `gio trash`, or the freedesktop trash folder of the user.
pub struct DesktopTrash;

impl Trash for DesktopTrash {
    fn trash(&self, path: &Path) -> io::Result<()> {
        match Command::new("gio").arg("trash").arg("--").arg(path).status() {
            Ok(status) if status.success() => Ok(()),
            _ => freedesktop_trash(path, &home_trash()),
        }
    }
}

/// A folder that stands in for the trash.
pub struct FolderTrash(pub PathBuf);

impl Trash for FolderTrash {
    fn trash(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let name =
            path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
        for attempt in 0..100 {
            let target = if attempt == 0 {
                self.0.join(name)
            } else {
                self.0.join(format!("{}.{attempt}", name.to_string_lossy()))
            };
            if !target.exists() {
                return fs::rename(path, target);
            }
        }
        Err(io::Error::new(io::ErrorKind::AlreadyExists, "the trash holds too many files with this name"))
    }
}

fn home_trash() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    data.join("Trash")
}

fn percent_encode(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut out = String::new();
    for byte in path.as_os_str().as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(*byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// Moves `path` into the trash folder `trash` following the freedesktop.org trash specification:
/// the file under `files/`, a `.trashinfo` under `info/` that says where it came from. Works
/// when the file is on the same filesystem as the trash.
pub fn freedesktop_trash(path: &Path, trash: &Path) -> io::Result<()> {
    let absolute = fs::canonicalize(path)?;
    let (files, info) = (trash.join("files"), trash.join("info"));
    fs::create_dir_all(&files)?;
    fs::create_dir_all(&info)?;
    let name = absolute
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?
        .to_string();
    let date = Zoned::now().strftime("%Y-%m-%dT%H:%M:%S").to_string();
    let record = format!("[Trash Info]\nPath={}\nDeletionDate={date}\n", percent_encode(&absolute));
    for attempt in 0..100 {
        let unique = if attempt == 0 { name.clone() } else { format!("{name}.{attempt}") };
        let target = files.join(&unique);
        if target.exists() {
            continue;
        }
        let info_path = info.join(format!("{unique}.trashinfo"));
        let mut record_file = match File::create_new(&info_path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        record_file.write_all(record.as_bytes())?;
        return fs::rename(&absolute, &target);
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "the trash holds too many files with this name"))
}

/// Moves a show file to the trash.
pub fn delete(path: &Path, trash: &dyn Trash) -> io::Result<()> {
    if !path.is_file() || !is_library_file(path) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "this is not a show file"));
    }
    trash.trash(path)
}

/// Adds a show file from anywhere to the library, after reading it to check that it is one.
/// The original bytes are kept; nothing in the file is run or extracted.
pub fn import(source: &Path, dir: &Path) -> Result<PathBuf, String> {
    let header = Show::read_header(source)?;
    Show::load(source)?;
    let mut original = File::open(source).map_err(|e| e.to_string())?.take(MAX_FILE);
    let base = format!("{} {}", Zoned::now().strftime("%Y-%m-%d %H.%M.%S"), file_stem(&header.name));
    let extension = if header.archive { ARCHIVE_EXTENSION } else { JSON_EXTENSION };
    let (mut file, path) = create_unique(dir, &base, extension).map_err(|e| e.to_string())?;
    io::copy(&mut original, &mut file).and_then(|_| file.sync_all()).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Copies a show to `destination`, which must not exist. `archive` converts it to the zip
/// container (`Some(true)`) or to plain JSON (`Some(false)`; embedded sounds are then left out).
pub fn export(path: &Path, destination: &Path, archive: Option<bool>) -> Result<(), String> {
    let bytes = match archive {
        None => fs::read(path).map_err(|e| e.to_string())?,
        Some(archive) => {
            let mut show = Show::load(path)?;
            if !archive {
                show.sounds.clear();
            }
            show.to_bytes(archive)?
        }
    };
    let mut file = File::create_new(destination).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => "a file with that name already exists".to_string(),
        _ => e.to_string(),
    })?;
    file.write_all(&bytes).and_then(|()| file.sync_all()).map_err(|e| e.to_string())
}

/// A saved show compared with the console, or with another show.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    pub name: String,
    pub plan: Plan,
}

pub fn compare(path: &Path, tree: &Node, firmware: Option<&str>) -> Result<Comparison, String> {
    let show = Show::load_state(path)?;
    let plan = restore::plan(tree, &show, firmware);
    Ok(Comparison { name: show.name, plan })
}

/// What changed on the console since the show at `path` was saved, worded from the show to the
/// console.
pub fn changes_since(
    path: &Path,
    tree: &Node,
    device: &str,
    firmware: Option<&str>,
) -> Result<Comparison, String> {
    let saved = Show::load_state(path)?;
    let console = Show::from_tree(tree, device, firmware, ExportOptions::default());
    let plan = restore::plan_with(
        &saved.tree,
        &console,
        saved.firmware.as_deref(),
        &Options::everything(),
        &Selection::all(),
    );
    Ok(Comparison { name: saved.name, plan })
}

/// What changes going from the show at `from` to the show at `to`, worded like a restore preview.
pub fn compare_files(from: &Path, to: &Path) -> Result<Comparison, String> {
    let (from, to) = (Show::load_state(from)?, Show::load_state(to)?);
    let plan = restore::plan_with(
        &from.tree,
        &to,
        from.firmware.as_deref(),
        &Options::everything(),
        &Selection::all(),
    );
    Ok(Comparison { name: to.name, plan })
}

/// A restore requested by the user.
pub struct RestoreJob {
    pub path: PathBuf,
    pub options: Options,
    pub selection: Selection,
    pub pace: Pace,
    pub controls: Controls,
}

impl RestoreJob {
    pub fn new(path: PathBuf) -> RestoreJob {
        RestoreJob {
            path,
            options: Options::default(),
            selection: Selection::all(),
            pace: Pace::default(),
            controls: Controls::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StageSummary {
    pub stage: Stage,
    pub written: usize,
    /// What still differs after the stage, in words.
    pub differing: Vec<String>,
}

/// What became of a restore or of an undo, with everything it did not do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestoreOutcome {
    pub show: String,
    /// True for the outcome of an undo.
    pub undo: bool,
    /// Messages sent to the console.
    pub written: usize,
    pub stages: Vec<StageSummary>,
    /// Why it stopped, in words, or why it could not start.
    pub problem: Option<String>,
    /// The lists below come from a state the console sent after the last write.
    pub checked: bool,
    /// What should have changed and did not.
    pub remaining: Vec<String>,
    /// Dangerous changes the user did not agree to.
    pub declined: Vec<String>,
    /// What a restore cannot write.
    pub not_restorable: Vec<NotRestorable>,
    /// Faders to move by hand.
    pub by_hand: Vec<String>,
    /// A fresh state from the console proved that everything that could be written is there.
    pub verified: bool,
    /// The safety backup made before the first write.
    pub backup: Option<PathBuf>,
    /// An undo is available.
    pub can_undo: bool,
}

impl RestoreOutcome {
    /// Differences between the show and the console that the restore did not remove.
    pub fn left(&self) -> usize {
        self.remaining.len() + self.declined.len() + self.not_restorable.len() + self.by_hand.len()
    }

    /// The result in one or two sentences, without promising more than what was checked.
    pub fn headline(&self) -> String {
        let done = if self.undo {
            format!("The restore of \"{}\" was undone", self.show)
        } else {
            format!("\"{}\" was restored", self.show)
        };
        let first = match (&self.problem, self.checked) {
            (Some(problem), _) => return problem.clone(),
            (None, false) => return format!("{done}, but the console could not be read to check it."),
            (None, true) if !self.remaining.is_empty() => {
                format!("The console did not take {} of the changes.", self.remaining.len())
            }
            (None, true) if self.written == 0 => "There was nothing to write.".to_string(),
            (None, true) => format!("{done}, and checked on the console."),
        };
        match self.left() {
            0 => first,
            1 => format!("{first} 1 difference is left."),
            n => format!("{first} {n} differences are left."),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RestoreEvent {
    Progress(Progress),
    Finished(Box<RestoreOutcome>),
}

/// Events about shows that the connection thread reports to the interface.
#[derive(Clone, Debug, PartialEq)]
pub enum ShowsEvent {
    Restore(RestoreEvent),
    Backup(backups::AutoResult),
    /// Commands given during a restore that were not carried out.
    Ignored(usize),
}

/// The outcome of a restore that could not start, so nothing was written.
pub fn refused(undo: bool, problem: &str) -> RestoreOutcome {
    failed("", undo, problem.to_string())
}

fn failed(show: &str, undo: bool, problem: String) -> RestoreOutcome {
    RestoreOutcome { show: show.to_string(), undo, problem: Some(problem), ..RestoreOutcome::default() }
}

/// A fader position as the console writes it.
pub fn decibels(position: f32) -> String {
    level::format_db(level::position_to_db(f64::from(position)))
}

fn summarise(
    report: Report,
    show: &str,
    undo: bool,
    backup: Option<PathBuf>,
    can_undo: bool,
) -> RestoreOutcome {
    let words = |steps: &[restore::Step]| steps.iter().map(|s| s.description.clone()).collect::<Vec<_>>();
    RestoreOutcome {
        show: show.to_string(),
        undo,
        written: report.written,
        stages: report
            .stages
            .iter()
            .map(|s| StageSummary { stage: s.stage, written: s.written, differing: words(&s.differing) })
            .collect(),
        problem: report.interruption.as_ref().map(ToString::to_string),
        checked: report.checked,
        remaining: words(&report.remaining),
        declined: words(&report.declined),
        by_hand: report
            .faders
            .iter()
            .map(|f| format!("{}: move to {}, now at {}", f.label, decibels(f.target), decibels(f.current)))
            .collect(),
        not_restorable: report.not_restorable,
        verified: report.verified,
        backup,
        can_undo,
    }
}

/// Commands the user gives while a restore runs: called with the state of the console between
/// two steps, it returns the changes that cannot wait.
pub type Meanwhile<'a> = &'a mut dyn FnMut(&Node) -> Vec<Change>;

/// Keeps on disk what an undo needs, always ahead of what is written to the console.
struct Journal<'a> {
    shows_dir: &'a Path,
    meanwhile: Meanwhile<'a>,
    /// The log of this restore; none for an undo, which leaves the log it works from alone.
    log: Option<RestoreLog>,
    /// The log found at the start, when the restore it describes was interrupted.
    previous: Option<RestoreLog>,
    saved: Option<PathBuf>,
}

impl Journal<'_> {
    fn write(&self) -> Result<(), String> {
        match &self.log {
            Some(log) => backups::write_log(self.shows_dir, log).map_err(|e| e.to_string()),
            None => Ok(()),
        }
    }
}

impl Host for Journal<'_> {
    fn begin(&mut self, backup: &mut Show, planned: &[ItemRef]) -> Result<(), String> {
        let path = backups::save(self.shows_dir, backup, Kind::Safety).map_err(|e| e.to_string())?;
        if let Some(log) = self.log.as_mut() {
            match &self.previous {
                Some(previous) => {
                    log.backup = previous.backup.clone();
                    log.custom_levels |= previous.custom_levels;
                    log.add(&previous.touched);
                }
                None => log.backup = path.clone(),
            }
            log.add(planned);
        }
        self.saved = Some(path);
        self.write()
    }

    fn extend(&mut self, items: &[ItemRef]) -> Result<(), String> {
        if let Some(log) = self.log.as_mut() {
            log.add(items);
        }
        self.write()
    }

    fn urgent(&mut self, tree: &Node) -> Vec<Change> {
        (self.meanwhile)(tree)
    }
}

/// The end of the connection a restore noticed: its session must not be used any more.
fn loss_of(report: &Report) -> Option<Loss> {
    match report.interruption.as_ref()? {
        Interruption::ConnectionLost { reason, detail } => {
            Some(Loss { reason: *reason, detail: detail.clone() })
        }
        why @ Interruption::NotVerified(_) => {
            Some(Loss { reason: Reason::NoAnswer, detail: why.to_string() })
        }
        _ => None,
    }
}

/// Restores the show at `job.path`: safety backup, staged writes, checks. Everything that
/// happens is reported through `notify`; the last event is [`RestoreEvent::Finished`]. Returns
/// how the connection ended when it did.
pub fn restore_show<T: Transport>(
    backend: &mut Backend<T>,
    job: RestoreJob,
    shows_dir: &Path,
    notify: &dyn Fn(RestoreEvent),
    meanwhile: Meanwhile,
) -> Option<Loss> {
    let show = match Show::load_state(&job.path) {
        Ok(show) => show,
        Err(e) => {
            let outcome = failed("", false, format!("The show could not be read: {e}."));
            notify(RestoreEvent::Finished(Box::new(outcome)));
            return None;
        }
    };
    let mut request = Request::new(&show);
    request.options = job.options.clone();
    request.selection = job.selection.clone();
    request.pace = job.pace;
    request.device = backend.device().to_string();
    request.firmware = backend.firmware().map(str::to_string);
    let existing = backups::read_log(shows_dir);
    let previous = existing.clone().filter(|l| !l.complete);
    let mut journal = Journal {
        shows_dir,
        meanwhile,
        log: Some(RestoreLog {
            backup: PathBuf::new(),
            show: show.name.clone(),
            touched: Vec::new(),
            custom_levels: job.options.allows(Danger::CustomLevels),
            complete: false,
        }),
        previous: previous.clone(),
        saved: None,
    };
    let report =
        backend.restore(&request, &job.controls, &mut journal, &mut |p| notify(RestoreEvent::Progress(p)));
    let Journal { log, saved, .. } = journal;
    if let (Some(mut log), true) = (log, saved.is_some()) {
        if !report.touched.is_empty() {
            log.touched = previous.map(|p| p.touched).unwrap_or_default();
            log.add(&report.touched);
            log.complete = report.is_complete();
            let _ = backups::write_log(shows_dir, &log);
        } else if let Some(existing) = &existing {
            let _ = backups::write_log(shows_dir, existing);
        } else {
            backups::clear_log(shows_dir);
        }
    }
    let can_undo = backups::read_log(shows_dir).is_some();
    let _ = backups::prune(shows_dir, Kind::Safety, backups::SAFETY_KEPT, &DesktopTrash);
    let loss = loss_of(&report);
    notify(RestoreEvent::Finished(Box::new(summarise(report, &show.name, false, saved, can_undo))));
    loss
}

/// Brings the console back to the safety backup of the last restore, for what that restore
/// touched. The log of that restore is kept until nothing that can be written is left.
pub fn undo_restore<T: Transport>(
    backend: &mut Backend<T>,
    pace: Pace,
    controls: &Controls,
    shows_dir: &Path,
    notify: &dyn Fn(RestoreEvent),
    meanwhile: Meanwhile,
) -> Option<Loss> {
    let Some(log) = backups::read_log(shows_dir) else {
        let outcome = failed("", true, "There is no restore to undo.".into());
        notify(RestoreEvent::Finished(Box::new(outcome)));
        return None;
    };
    let backup = match Show::load_state(&log.backup) {
        Ok(show) => show,
        Err(e) => {
            let outcome = failed(&log.show, true, format!("The safety backup could not be read: {e}."));
            notify(RestoreEvent::Finished(Box::new(outcome)));
            return None;
        }
    };
    let mut request = Request::undo(&backup, &log.touched, log.custom_levels);
    request.pace = pace;
    request.device = backend.device().to_string();
    request.firmware = backend.firmware().map(str::to_string);
    let mut journal = Journal { shows_dir, meanwhile, log: None, previous: None, saved: None };
    let report =
        backend.restore(&request, controls, &mut journal, &mut |p| notify(RestoreEvent::Progress(p)));
    let saved = journal.saved;
    if report.is_complete() {
        backups::clear_log(shows_dir);
    }
    let can_undo = backups::read_log(shows_dir).is_some();
    let _ = backups::prune(shows_dir, Kind::Safety, backups::SAFETY_KEPT, &DesktopTrash);
    let loss = loss_of(&report);
    notify(RestoreEvent::Finished(Box::new(summarise(report, &log.show, true, saved, can_undo))));
    loss
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencaster_device::SimulatedConsole;

    fn sample_show() -> Show {
        let tree = SimulatedConsole::sample().tree.expect("tree");
        Show::from_tree(&tree, "Simulated", Some("1.7.7"), ExportOptions::default())
    }

    fn realistic_show() -> Show {
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        Show::from_tree(&tree, "Simulated", Some("1.7.7"), ExportOptions::default())
    }

    #[test]
    fn names_are_safe_file_names() {
        assert_eq!(file_stem("Moi"), "Moi");
        assert_eq!(file_stem("a/b\\c:d"), "a_b_c_d");
        assert_eq!(file_stem(" .. "), "Show");
        assert_eq!(file_stem("Émission du soir"), "Émission du soir");
    }

    #[test]
    fn saving_twice_keeps_both_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let first = save(&mut sample_show(), dir.path()).expect("save");
        let second = save(&mut sample_show(), dir.path()).expect("save");
        assert_ne!(first, second);
        fs::write(dir.path().join("notes.json"), "{}").expect("write");
        fs::write(dir.path().join("readme.txt"), "x").expect("write");
        let listed = list(dir.path());
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|s| s.name == "Studio" && s.redacted));
        assert!(!listed[0].date().is_empty());
    }

    #[test]
    fn missing_folder_lists_nothing() {
        assert!(list(Path::new("/nonexistent/opencaster")).is_empty());
    }

    #[test]
    fn the_listing_is_cached_until_a_file_changes() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = save(&mut sample_show(), dir.path()).expect("save");
        assert_eq!(list(dir.path()).len(), 1);
        let index = fs::read_to_string(dir.path().join(INDEX_FILE)).expect("index");
        assert!(index.contains("Studio"));
        let mut tampered: Json = serde_json::from_str(&index).expect("json");
        let name = path.file_name().and_then(|n| n.to_str()).expect("name").to_string();
        tampered["files"][&name]["header"]["name"] = json!("From the cache");
        fs::write(dir.path().join(INDEX_FILE), tampered.to_string()).expect("write");
        assert_eq!(list(dir.path())[0].name, "From the cache");
        set_notes(&path, "changed", &[]).expect("notes");
        assert_eq!(list(dir.path())[0].name, "Studio");
    }

    #[test]
    fn a_show_is_renamed_annotated_duplicated_and_trashed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let trash = tempfile::tempdir().expect("trash");
        let path = save(&mut sample_show(), dir.path()).expect("save");
        let renamed = rename(&path, "Friday live").expect("rename");
        assert!(
            renamed.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("Friday live.json"))
        );
        assert!(!path.exists());
        assert!(rename(&renamed, "  ").is_err());

        set_notes(&renamed, "two guests", &["live".into(), " ".into(), "friday".into()]).expect("notes");
        let copy = duplicate(&renamed).expect("duplicate");
        assert_ne!(copy, renamed);
        let listed = list(dir.path());
        assert_eq!(listed.len(), 2);
        let original = listed.iter().find(|s| s.path == renamed).expect("original");
        assert_eq!((original.name.as_str(), original.notes.as_str()), ("Friday live", "two guests"));
        assert_eq!(original.tags, vec!["live".to_string(), "friday".to_string()]);
        assert!(listed.iter().any(|s| s.name == "Friday live copy"));

        delete(&copy, &FolderTrash(trash.path().into())).expect("trash");
        assert!(!copy.exists());
        assert!(trash.path().join(copy.file_name().expect("name")).exists());
        assert!(delete(&dir.path().join(INDEX_FILE), &FolderTrash(trash.path().into())).is_err());
        assert_eq!(list(dir.path()).len(), 1);
    }

    #[test]
    fn the_freedesktop_trash_keeps_where_the_file_came_from() {
        let dir = tempfile::tempdir().expect("temp dir");
        let trash = tempfile::tempdir().expect("trash");
        let file = dir.path().join("a b.json");
        fs::write(&file, "{}").expect("write");
        freedesktop_trash(&file, trash.path()).expect("trash");
        assert!(!file.exists());
        assert!(trash.path().join("files/a b.json").exists());
        let record = fs::read_to_string(trash.path().join("info/a b.json.trashinfo")).expect("record");
        assert!(
            record.starts_with("[Trash Info]\nPath=")
                && record.contains("a%20b.json")
                && record.contains("DeletionDate=")
        );
        let again = dir.path().join("a b.json");
        fs::write(&again, "{}").expect("write");
        freedesktop_trash(&again, trash.path()).expect("second");
        assert!(trash.path().join("files/a b.json.1").exists());
    }

    #[test]
    fn import_and_export_keep_files_whole_and_refuse_strangers() {
        let library = tempfile::tempdir().expect("library");
        let elsewhere = tempfile::tempdir().expect("elsewhere");
        let mut show = realistic_show();
        show.notes = "kept".into();
        let source = elsewhere.path().join("mine.json");
        show.save(&source).expect("save");
        let imported = import(&source, library.path()).expect("import");
        assert_eq!(fs::read(&source).expect("read"), fs::read(&imported).expect("read"));
        assert_eq!(list(library.path())[0].notes, "kept");

        let stranger = elsewhere.path().join("other.json");
        fs::write(&stranger, r#"{"format":"something-else","version":1}"#).expect("write");
        assert!(import(&stranger, library.path()).is_err());

        let target = elsewhere.path().join("copy.ocshow");
        export(&imported, &target, Some(true)).expect("export");
        assert_eq!(Show::load(&target).expect("load"), Show::load(&imported).expect("load"));
        assert!(export(&imported, &target, None).is_err());
    }

    #[test]
    fn shows_are_compared_with_each_other_in_words() {
        let dir = tempfile::tempdir().expect("temp dir");
        let one = realistic_show();
        let mut tree = one.tree.clone();
        let (path, _) = tree.find("GUI").expect("gui");
        tree.at_mut(&path).expect("gui").set("screenBrightness", opencaster_protocol::Value::Int(90));
        let two = Show::from_tree(&tree, "Simulated", Some("1.7.7"), ExportOptions::default());
        one.save(&dir.path().join("a.json")).expect("save");
        two.save(&dir.path().join("b.json")).expect("save");
        let same = compare_files(&dir.path().join("a.json"), &dir.path().join("a.json")).expect("compare");
        assert!(same.plan.is_identical());
        let diff = compare_files(&dir.path().join("a.json"), &dir.path().join("b.json")).expect("compare");
        let groups = diff.plan.groups();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].title, "Screen");
        assert_eq!(groups[0].entries[0].description, "Screen: brightness from 100% to 35%");
    }

    #[test]
    fn a_restore_through_the_backend_is_backed_up_checked_and_undone() {
        use std::cell::RefCell;
        use std::time::Duration;

        let dir = tempfile::tempdir().expect("dir");
        let mut backend =
            Backend::connect(SimulatedConsole::realistic(), Some("1.7.7".into()), Duration::from_secs(1))
                .expect("connect");
        let path = backend.export(dir.path(), false).expect("export");
        let channel =
            backend.tree().and_then(|t| t.children_named("CHANNEL").next().map(|(i, _)| i)).expect("channel");
        let before =
            backend.tree().and_then(|t| t.at(&[channel])).and_then(|c| c.prop("eqOn").cloned()).expect("eq");
        let flipped = opencaster_protocol::Value::Bool(before.as_bool() != Some(true));
        backend.set(vec![channel], "eqOn", flipped.clone()).expect("set");

        let events = RefCell::new(Vec::new());
        let mut job = RestoreJob::new(path);
        job.pace = Pace::INSTANT;
        let lost = restore_show(&mut backend, job, dir.path(), &|e| events.borrow_mut().push(e), &mut |_| {
            Vec::new()
        });
        assert_eq!(lost, None);
        let Some(RestoreEvent::Finished(outcome)) = events.borrow().last().cloned() else {
            panic!("no outcome")
        };
        assert_eq!(outcome.problem, None);
        assert!(outcome.verified && outcome.can_undo, "{outcome:?}");
        assert_eq!(outcome.written, 2, "the switch, then the preset of the channel again");
        assert_eq!(outcome.left(), 0);
        assert!(outcome.headline().ends_with("checked on the console."));
        assert!(outcome.backup.as_ref().is_some_and(|b| b.starts_with(backups::dir(dir.path()))));
        let value = |b: &Backend<SimulatedConsole>| {
            b.tree().and_then(|t| t.at(&[channel])).and_then(|c| c.prop("eqOn").cloned())
        };
        assert_eq!(value(&backend), Some(before.clone()));
        assert!(
            events.borrow().iter().any(|e| matches!(e, RestoreEvent::Progress(Progress::Verified { .. })))
        );

        events.borrow_mut().clear();
        undo_restore(
            &mut backend,
            Pace::INSTANT,
            &Controls::new(),
            dir.path(),
            &|e| events.borrow_mut().push(e),
            &mut |_| Vec::new(),
        );
        let Some(RestoreEvent::Finished(undone)) = events.borrow().last().cloned() else {
            panic!("no outcome")
        };
        assert!(undone.undo && undone.problem.is_none() && !undone.can_undo, "{undone:?}");
        assert_eq!(value(&backend), Some(flipped));
        assert!(backups::read_log(dir.path()).is_none());

        events.borrow_mut().clear();
        undo_restore(
            &mut backend,
            Pace::INSTANT,
            &Controls::new(),
            dir.path(),
            &|e| events.borrow_mut().push(e),
            &mut |_| Vec::new(),
        );
        let Some(RestoreEvent::Finished(nothing)) = events.borrow().last().cloned() else {
            panic!("no outcome")
        };
        assert_eq!(nothing.problem.as_deref(), Some("There is no restore to undo."));
    }

    #[test]
    fn sounds_in_the_local_cache_are_stored_with_the_show() {
        let cache = tempfile::tempdir().expect("cache");
        let mut show = realistic_show();
        assert_eq!(attach_sounds(&mut show, cache.path()), Attached::default());
        let sound = pads::pads(&show.tree).into_iter().find(|p| p.kind == PadType::Sound).expect("sound pad");
        let local = audio_cache::pad_file(cache.path(), sound.index);
        fs::write(&local, b"RIFF....WAVE").expect("write");
        audio_cache::record(cache.path(), sound.index, &local, "jingle.wav", &sound.file_path)
            .expect("record");
        assert_eq!(attach_sounds(&mut show, cache.path()), Attached { stored: 1, too_large: vec![] });
        assert_eq!(show.sound_for(sound.index).map(|s| s.data.clone()), Some(b"RIFF....WAVE".to_vec()));
        let dir = tempfile::tempdir().expect("dir");
        let path = write_new(&mut show, dir.path(), None, false).expect("write");
        assert_eq!(path.extension().and_then(|e| e.to_str()), Some(ARCHIVE_EXTENSION));
        let listed = list(dir.path());
        assert_eq!((listed[0].sounds, listed[0].archive), (1, true));
    }

    #[test]
    fn i9_sounds_that_would_make_the_file_unreadable_are_left_out_and_said() {
        let cache = tempfile::tempdir().expect("cache");
        let mut show = realistic_show();
        show.notes = "Friday".into();
        let pads: Vec<_> = pads::pads(&show.tree)
            .into_iter()
            .filter(|p| p.kind == PadType::Sound && !p.file_path.is_empty())
            .take(3)
            .collect();
        for (pad, size) in pads.iter().zip([60, 60, 10]) {
            let local = audio_cache::pad_file(cache.path(), pad.index);
            fs::write(&local, vec![0; size]).expect("write");
            audio_cache::record(cache.path(), pad.index, &local, "a.wav", &pad.file_path).expect("record");
        }
        let attached = attach_within(&mut show, cache.path(), 64, 100);
        assert_eq!(attached, Attached { stored: 2, too_large: vec![pads[1].index] });
        assert!(show.notes.starts_with("Friday\n") && show.notes.contains("pads 2."), "{}", show.notes);
    }

    struct Bench {
        backend: Backend<SimulatedConsole>,
        dir: tempfile::TempDir,
    }

    impl Bench {
        fn new() -> Bench {
            let backend = Backend::connect(
                SimulatedConsole::realistic(),
                Some("1.7.7".into()),
                std::time::Duration::from_secs(1),
            )
            .expect("connect");
            Bench { backend, dir: tempfile::tempdir().expect("dir") }
        }

        /// A show like the console, with `screenBrightness` and `activeButtonsBrightness` changed.
        fn show(&self, screen: i32, buttons: i32) -> PathBuf {
            let mut tree = self.backend.tree().expect("tree").clone();
            let (gui, _) = tree.find("GUI").expect("gui");
            let gui = tree.at_mut(&gui).expect("gui");
            gui.set("screenBrightness", opencaster_protocol::Value::Int(screen));
            gui.set("activeButtonsBrightness", opencaster_protocol::Value::Int(buttons));
            let path = self.dir.path().join(format!("{screen}-{buttons}.json"));
            Show::from_tree(&tree, "Sim", Some("1.7.7"), ExportOptions::default()).save(&path).expect("save");
            path
        }

        fn brightness(&mut self) -> Option<i64> {
            let tree = self.backend.transport_mut().tree.as_ref()?;
            tree.find("GUI")?.1.prop("screenBrightness")?.as_i64()
        }

        /// Restores `show`, cancelling after `writes` messages when given.
        fn restore(&mut self, show: PathBuf, writes: Option<usize>) -> RestoreOutcome {
            let mut job = RestoreJob::new(show);
            job.pace = Pace::INSTANT;
            let controls = job.controls.clone();
            let last = std::cell::RefCell::new(None);
            let notify = |e: RestoreEvent| match e {
                RestoreEvent::Progress(Progress::Written { done, .. }) if Some(done) == writes => {
                    controls.cancel()
                }
                RestoreEvent::Progress(Progress::Started { .. }) if writes == Some(0) => controls.cancel(),
                RestoreEvent::Finished(outcome) => *last.borrow_mut() = Some(*outcome),
                RestoreEvent::Progress(_) => {}
            };
            restore_show(&mut self.backend, job, self.dir.path(), &notify, &mut |_| Vec::new());
            last.into_inner().expect("outcome")
        }

        fn undo(&mut self) -> RestoreOutcome {
            let last = std::cell::RefCell::new(None);
            undo_restore(
                &mut self.backend,
                Pace::INSTANT,
                &Controls::new(),
                self.dir.path(),
                &|e| {
                    if let RestoreEvent::Finished(outcome) = e {
                        *last.borrow_mut() = Some(*outcome);
                    }
                },
                &mut |_| Vec::new(),
            );
            last.into_inner().expect("outcome")
        }
    }

    #[test]
    fn i3_the_undo_is_on_disk_before_the_first_write() {
        let mut bench = Bench::new();
        let show = bench.show(90, 100);
        let dir = bench.dir.path().to_path_buf();
        let seen = std::cell::RefCell::new(None);
        let mut job = RestoreJob::new(show);
        job.pace = Pace::INSTANT;
        restore_show(
            &mut bench.backend,
            job,
            &dir,
            &|e| {
                if matches!(e, RestoreEvent::Progress(Progress::Started { .. })) {
                    *seen.borrow_mut() = backups::read_log(&dir);
                }
            },
            &mut |_| Vec::new(),
        );
        let log = seen.into_inner().expect("a log before the first write");
        assert!(!log.complete && log.backup.is_file());
        assert_eq!(log.touched, vec![ItemRef::Screen], "what is about to be changed");
        assert!(backups::read_log(&dir).is_some_and(|l| l.complete));
    }

    #[test]
    fn i3_an_interrupted_restore_run_again_is_undone_to_the_state_before_the_first_one() {
        let mut bench = Bench::new();
        let first = bench.brightness();
        let show = bench.show(90, 100);
        let cut = bench.restore(show.clone(), Some(1));
        assert!(cut.problem.is_some() && cut.can_undo);
        let log = backups::read_log(bench.dir.path()).expect("log");
        let again = bench.restore(show, None);
        assert!(again.verified);
        let kept = backups::read_log(bench.dir.path()).expect("log");
        assert_eq!(kept.backup, log.backup, "not the copy of a half changed console");
        assert!(kept.complete);
        let undone = bench.undo();
        assert!(undone.verified && !undone.can_undo, "{undone:?}");
        assert_eq!(bench.brightness(), first);
    }

    #[test]
    fn a_restore_that_writes_nothing_leaves_the_previous_undo_alone() {
        let mut bench = Bench::new();
        let first = bench.brightness();
        let show = bench.show(90, 100);
        assert!(bench.restore(show.clone(), None).verified);
        let log = backups::read_log(bench.dir.path());
        let nothing = bench.restore(show, None);
        assert_eq!((nothing.written, nothing.backup), (0, None), "no backup for nothing");
        let other = bench.show(200, 10);
        let cancelled = bench.restore(other, Some(0));
        assert!(cancelled.problem.is_some() && cancelled.can_undo);
        assert_eq!(backups::read_log(bench.dir.path()), log);
        assert!(bench.undo().verified);
        assert_eq!(bench.brightness(), first);
    }

    #[test]
    fn i7_a_restore_that_loses_the_console_says_so_to_its_caller() {
        let lost = |interruption| {
            loss_of(&Report { interruption: Some(interruption), ..Report::default() }).map(|l| l.reason)
        };
        let slept = Interruption::ConnectionLost { reason: Reason::Slept, detail: String::new() };
        assert_eq!(lost(slept), Some(Reason::Slept));
        assert_eq!(lost(Interruption::NotVerified(None)), Some(Reason::NoAnswer));
        assert_eq!(lost(Interruption::Cancelled), None);
    }

    #[test]
    fn i2_the_headline_never_hides_what_is_left() {
        let outcome = RestoreOutcome {
            show: "Friday".into(),
            undo: true,
            written: 3,
            checked: true,
            verified: true,
            declined: vec!["a".into()],
            by_hand: vec!["b".into()],
            ..RestoreOutcome::default()
        };
        let text = outcome.headline();
        assert!(text.contains("undone") && text.contains("2 differences are left"), "{text}");
        let unchecked = RestoreOutcome { checked: false, verified: false, ..outcome };
        assert!(unchecked.headline().contains("could not be read"));
    }

    #[test]
    fn a_new_name_is_proposed_and_never_taken_twice() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert_eq!(proposed_name(&[], "  "), "Show");
        for expected in ["Studio", "Studio 2", "Studio 3"] {
            let mut show = sample_show();
            show.name = proposed_name(&list(dir.path()), "Studio");
            assert_eq!(show.name, expected);
            save(&mut show, dir.path()).expect("save");
        }
    }

    #[test]
    fn the_picture_of_a_show_is_cached_with_it() {
        let dir = tempfile::tempdir().expect("temp dir");
        let show = &mut realistic_show();
        save(show, dir.path()).expect("save");
        let picture = Picture::of(&show.tree);
        assert_eq!((picture.strips.len(), picture.pads.len()), (10, 8), "the channel without a fader too");
        assert_eq!(picture.strips[9].label, "10");
        assert_eq!(Picture::from_json(&picture.to_json()), Some(picture.clone()));
        assert_eq!(list(dir.path())[0].picture, picture);
        assert_eq!(list(dir.path())[0].picture, picture, "from the index");
    }

    #[test]
    fn credentials_come_back_only_where_they_were_left_out() {
        let dir = tempfile::tempdir().expect("temp dir");
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        let path = save(&mut realistic_show(), dir.path()).expect("save");
        assert!(add_credentials(&path, &tree).expect("fill") > 0);
        let filled = Show::load(&path).expect("load");
        assert_eq!(filled.tree, tree);
        assert!(filled.redacted.is_empty());
        assert_eq!(add_credentials(&path, &tree), Ok(0));
    }
}
