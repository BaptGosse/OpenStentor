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
use opencaster_device::restore::execute::{Controls, Pace, Progress, Report, Request, Verify};
use opencaster_device::restore::{self, Options, Plan, Selection, Stage};
use opencaster_device::snapshot::{ARCHIVE_EXTENSION, Header, JSON_EXTENSION, PadSound, Summary};
use opencaster_device::{Show, Transport, audio_cache};
use opencaster_protocol::Node;
use serde_json::{Value as Json, json};

use crate::backend::Backend;
use crate::backups::{self, Kind, RestoreLog};
use crate::pages::EditFn;

const INDEX_FILE: &str = ".index.json";
const INDEX_VERSION: u64 = 1;
const DATE_PREFIX_LEN: usize = "2026-12-16 10.00.00 ".len();
const MAX_IMPORT: u64 = 128 * 1024 * 1024;
const MAX_SOUND_FILE: u64 = 64 * 1024 * 1024;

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
/// when `archive` is set or sounds are stored, plain JSON otherwise.
pub fn write_new(show: &mut Show, dir: &Path, label: Option<&str>, archive: bool) -> io::Result<PathBuf> {
    let now = Zoned::now();
    show.exported_at = Some(now.timestamp().to_string());
    let archive = archive || !show.sounds.is_empty();
    let bytes = show.to_bytes(archive).map_err(io::Error::other)?;
    let label = label.map(|l| format!("{l} ")).unwrap_or_default();
    let base = format!("{} {label}{}", now.strftime("%Y-%m-%d %H.%M.%S"), file_stem(&show.name));
    let (mut file, path) =
        create_unique(dir, &base, if archive { ARCHIVE_EXTENSION } else { JSON_EXTENSION })?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(path)
}

/// Writes `show` into `dir` as a plain JSON file; never overwrites a file.
pub fn save(show: &mut Show, dir: &Path) -> io::Result<PathBuf> {
    write_new(show, dir, None, false)
}

/// Pad sounds found in `cache_dir` (the local copies of sounds read from or sent to the console)
/// are stored in `show`. Returns how many were added; the others stay on the console only.
pub fn attach_sounds(show: &mut Show, cache_dir: &Path) -> usize {
    show.sounds.clear();
    for pad in pads::pads(&show.tree) {
        if pad.kind != PadType::Sound || pad.file_path.is_empty() {
            continue;
        }
        let Some(local) = audio_cache::find(cache_dir, pad.index, &pad.file_path) else { continue };
        let Ok(file) = File::open(&local) else { continue };
        let mut data = Vec::new();
        if file.take(MAX_SOUND_FILE + 1).read_to_end(&mut data).is_err() || data.len() as u64 > MAX_SOUND_FILE
        {
            continue;
        }
        let file_name = pad.file_path.rsplit('/').next().unwrap_or("sound").to_string();
        show.sounds.push(PadSound {
            pad_index: pad.index,
            file_name,
            console_path: pad.file_path.clone(),
            data,
        });
    }
    show.sounds.len()
}

fn info_of(path: PathBuf, header: Header, bytes: u64) -> ShowInfo {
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
    }
}

type Stamp = (u64, u64);

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((meta.len(), u64::try_from(modified.as_nanos()).ok()?))
}

fn read_index(dir: &Path) -> BTreeMap<String, (Stamp, Header)> {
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
            Some((name.clone(), ((size, modified), Header::from_json(entry.get("header")?)?)))
        })
        .collect()
}

fn write_index(dir: &Path, entries: &BTreeMap<String, (Stamp, Header)>) {
    let files: serde_json::Map<String, Json> = entries
        .iter()
        .map(|(name, ((size, modified), header))| {
            (name.clone(), json!({ "size": size, "modified": modified, "header": header.to_json() }))
        })
        .collect();
    let text = json!({ "version": INDEX_VERSION, "files": files }).to_string();
    let partial = dir.join(format!("{INDEX_FILE}.new"));
    if fs::write(&partial, text).is_ok() {
        let _ = fs::rename(&partial, dir.join(INDEX_FILE));
    }
}

/// Saved shows, most recent first. Files that are not show files are ignored. Only the
/// descriptive part of each file is read, and it is remembered in `.index.json` until the file
/// changes, so a long library lists quickly.
pub fn list(dir: &Path) -> Vec<ShowInfo> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let cached = read_index(dir);
    let mut fresh: BTreeMap<String, (Stamp, Header)> = BTreeMap::new();
    let mut shows: Vec<ShowInfo> = Vec::new();
    for path in entries.flatten().map(|e| e.path()).filter(|p| p.is_file() && is_library_file(p)) {
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else { continue };
        let Some(current) = stamp(&path) else { continue };
        let header = match cached.get(&name) {
            Some((s, h)) if *s == current => h.clone(),
            _ => match Show::read_header(&path) {
                Ok(h) => h,
                Err(_) => continue,
            },
        };
        fresh.insert(name, (current, header.clone()));
        shows.push(info_of(path, header, current.0));
    }
    let unchanged = cached.len() == fresh.len()
        && cached.iter().all(|(k, (s, _))| fresh.get(k).is_some_and(|(f, _)| f == s));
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
    let mut bytes = Vec::new();
    File::open(source)
        .map_err(|e| e.to_string())?
        .take(MAX_IMPORT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_IMPORT {
        return Err("the file is too large to be a show".into());
    }
    Show::from_bytes(&bytes)?;
    let base = format!("{} {}", Zoned::now().strftime("%Y-%m-%d %H.%M.%S"), file_stem(&header.name));
    let extension = if header.archive { ARCHIVE_EXTENSION } else { JSON_EXTENSION };
    let (mut file, path) = create_unique(dir, &base, extension).map_err(|e| e.to_string())?;
    file.write_all(&bytes).and_then(|()| file.sync_all()).map_err(|e| e.to_string())?;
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
    let show = Show::load(path)?;
    let plan = restore::plan(tree, &show, firmware);
    Ok(Comparison { name: show.name, plan })
}

/// What changes going from the show at `from` to the show at `to`, worded like a restore preview.
pub fn compare_files(from: &Path, to: &Path) -> Result<Comparison, String> {
    let (from, to) = (Show::load(from)?, Show::load(to)?);
    let plan = restore::plan_with(
        &from.tree,
        &to,
        from.firmware.as_deref(),
        &Options::everything(),
        &Selection::all(),
    );
    Ok(Comparison { name: to.name, plan })
}

thread_local! {
    static LIBRARY_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Tells [`restore_edit`], on this thread, which folder holds the library.
pub fn set_library_dir(dir: &Path) {
    LIBRARY_DIR.with(|d| *d.borrow_mut() = Some(dir.to_path_buf()));
}

fn library_dir() -> PathBuf {
    LIBRARY_DIR.with(|d| d.borrow().clone()).unwrap_or_else(crate::paths::shows_dir)
}

/// Edit that restores `show` in one go, for callers that do not use the staged engine. A safety
/// backup is saved first; when that fails nothing is written.
pub fn restore_edit(show: Show) -> EditFn {
    let dir = library_dir();
    Box::new(move |tree| {
        let mut backup = backups::snapshot(tree, "RØDECaster", None, Kind::Safety, &show.name);
        if backups::save(&dir, &mut backup, Kind::Safety).is_err() {
            return Vec::new();
        }
        restore::plan(tree, &show, None).changes()
    })
}

/// A restore requested by the user.
pub struct RestoreJob {
    pub path: PathBuf,
    pub options: Options,
    pub selection: Selection,
    pub pace: Pace,
    pub verify: Verify,
    pub controls: Controls,
}

impl RestoreJob {
    pub fn new(path: PathBuf) -> RestoreJob {
        RestoreJob {
            path,
            options: Options::default(),
            selection: Selection::all(),
            pace: Pace::default(),
            verify: Verify::EachStage,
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

#[derive(Clone, Debug, PartialEq)]
pub struct RestoreOutcome {
    pub show: String,
    /// True for the outcome of an undo.
    pub undo: bool,
    pub written: usize,
    pub stages: Vec<StageSummary>,
    /// Why it stopped, in words, or why it could not start.
    pub problem: Option<String>,
    pub remaining: Vec<String>,
    /// A fresh state from the console proved the result.
    pub verified: bool,
    pub backup: Option<PathBuf>,
    /// An undo is available.
    pub can_undo: bool,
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
}

/// The outcome of a restore that could not start, so nothing was written.
pub fn refused(undo: bool, problem: &str) -> RestoreOutcome {
    failed("", undo, problem.to_string())
}

fn failed(show: &str, undo: bool, problem: String) -> RestoreOutcome {
    RestoreOutcome {
        show: show.to_string(),
        undo,
        written: 0,
        stages: Vec::new(),
        problem: Some(problem),
        remaining: Vec::new(),
        verified: false,
        backup: None,
        can_undo: false,
    }
}

fn summarise(
    report: &Report,
    show: &str,
    undo: bool,
    backup: Option<PathBuf>,
    can_undo: bool,
) -> RestoreOutcome {
    RestoreOutcome {
        show: show.to_string(),
        undo,
        written: report.written,
        stages: report
            .stages
            .iter()
            .map(|s| StageSummary {
                stage: s.stage,
                written: s.written,
                differing: s.differing.iter().map(|d| d.description.clone()).collect(),
            })
            .collect(),
        problem: report.interruption.as_ref().map(ToString::to_string),
        remaining: report.remaining.iter().map(|s| s.description.clone()).collect(),
        verified: report.verified,
        backup,
        can_undo,
    }
}

fn drive<T: Transport>(
    backend: &mut Backend<T>,
    request: &Request,
    controls: &Controls,
    shows_dir: &Path,
    notify: &dyn Fn(RestoreEvent),
) -> (Report, Option<PathBuf>) {
    let mut saved: Option<PathBuf> = None;
    let report = backend.restore(
        request,
        controls,
        &mut |backup| match backups::save(shows_dir, backup, Kind::Safety) {
            Ok(path) => {
                saved = Some(path);
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        },
        &mut |p| notify(RestoreEvent::Progress(p)),
    );
    (report, saved)
}

/// Restores the show at `job.path`: safety backup, staged writes, checks. Everything that
/// happens is reported through `notify`; the last event is [`RestoreEvent::Finished`].
pub fn restore_show<T: Transport>(
    backend: &mut Backend<T>,
    job: RestoreJob,
    shows_dir: &Path,
    notify: &dyn Fn(RestoreEvent),
) {
    let show = match Show::load(&job.path) {
        Ok(show) => show,
        Err(e) => {
            let outcome = failed("", false, format!("The show could not be read: {e}."));
            return notify(RestoreEvent::Finished(Box::new(outcome)));
        }
    };
    let mut request = Request::new(&show);
    request.options = job.options.clone();
    request.selection = job.selection.clone();
    request.pace = job.pace;
    request.verify = job.verify;
    request.device = backend.device().to_string();
    request.firmware = backend.firmware().map(str::to_string);
    let (report, saved) = drive(backend, &request, &job.controls, shows_dir, notify);
    let mut can_undo = false;
    if let (Some(path), true) = (&saved, report.written > 0) {
        let log =
            RestoreLog { backup: path.clone(), show: show.name.clone(), touched: report.touched.clone() };
        can_undo = backups::write_log(shows_dir, &log).is_ok();
    }
    let _ = backups::prune(shows_dir, Kind::Safety, backups::SAFETY_KEPT, &DesktopTrash);
    notify(RestoreEvent::Finished(Box::new(summarise(&report, &show.name, false, saved, can_undo))));
}

/// Brings the console back to the safety backup of the last restore, for what that restore
/// touched.
pub fn undo_restore<T: Transport>(
    backend: &mut Backend<T>,
    pace: Pace,
    controls: &Controls,
    shows_dir: &Path,
    notify: &dyn Fn(RestoreEvent),
) {
    let Some(log) = backups::read_log(shows_dir) else {
        let outcome = failed("", true, "There is no restore to undo.".into());
        return notify(RestoreEvent::Finished(Box::new(outcome)));
    };
    let backup = match Show::load(&log.backup) {
        Ok(show) => show,
        Err(e) => {
            let outcome = failed(&log.show, true, format!("The safety backup could not be read: {e}."));
            return notify(RestoreEvent::Finished(Box::new(outcome)));
        }
    };
    let mut request = Request::undo(&backup, &log.touched);
    request.pace = pace;
    request.device = backend.device().to_string();
    request.firmware = backend.firmware().map(str::to_string);
    let (report, saved) = drive(backend, &request, controls, shows_dir, notify);
    if report.is_complete() {
        backups::clear_log(shows_dir);
    }
    let can_undo = !report.is_complete() && backups::read_log(shows_dir).is_some();
    let _ = backups::prune(shows_dir, Kind::Safety, backups::SAFETY_KEPT, &DesktopTrash);
    notify(RestoreEvent::Finished(Box::new(summarise(&report, &log.show, true, saved, can_undo))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencaster_device::{ExportOptions, SimulatedConsole};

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
        assert_eq!(groups[0].entries[0].description, "Screen · Screen brightness 255 → 90");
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
        restore_show(&mut backend, job, dir.path(), &|e| events.borrow_mut().push(e));
        let Some(RestoreEvent::Finished(outcome)) = events.borrow().last().cloned() else {
            panic!("no outcome")
        };
        assert_eq!(outcome.problem, None);
        assert!(outcome.verified && outcome.can_undo, "{outcome:?}");
        assert_eq!(outcome.written, 1);
        assert!(outcome.backup.as_ref().is_some_and(|b| b.starts_with(backups::dir(dir.path()))));
        let value = |b: &Backend<SimulatedConsole>| {
            b.tree().and_then(|t| t.at(&[channel])).and_then(|c| c.prop("eqOn").cloned())
        };
        assert_eq!(value(&backend), Some(before.clone()));
        assert!(
            events.borrow().iter().any(|e| matches!(e, RestoreEvent::Progress(Progress::Verified { .. })))
        );

        events.borrow_mut().clear();
        undo_restore(&mut backend, Pace::INSTANT, &Controls::new(), dir.path(), &|e| {
            events.borrow_mut().push(e)
        });
        let Some(RestoreEvent::Finished(undone)) = events.borrow().last().cloned() else {
            panic!("no outcome")
        };
        assert!(undone.undo && undone.problem.is_none() && !undone.can_undo, "{undone:?}");
        assert_eq!(value(&backend), Some(flipped));
        assert!(backups::read_log(dir.path()).is_none());

        events.borrow_mut().clear();
        undo_restore(&mut backend, Pace::INSTANT, &Controls::new(), dir.path(), &|e| {
            events.borrow_mut().push(e)
        });
        let Some(RestoreEvent::Finished(nothing)) = events.borrow().last().cloned() else {
            panic!("no outcome")
        };
        assert_eq!(nothing.problem.as_deref(), Some("There is no restore to undo."));
    }

    #[test]
    fn sounds_in_the_local_cache_are_stored_with_the_show() {
        let cache = tempfile::tempdir().expect("cache");
        let mut show = realistic_show();
        assert_eq!(attach_sounds(&mut show, cache.path()), 0);
        let sound = pads::pads(&show.tree).into_iter().find(|p| p.kind == PadType::Sound).expect("sound pad");
        let local = audio_cache::pad_file(cache.path(), sound.index);
        fs::write(&local, b"RIFF....WAVE").expect("write");
        audio_cache::record(cache.path(), sound.index, &local, "jingle.wav", &sound.file_path)
            .expect("record");
        assert_eq!(attach_sounds(&mut show, cache.path()), 1);
        assert_eq!(show.sound_for(sound.index).map(|s| s.data.clone()), Some(b"RIFF....WAVE".to_vec()));
        let dir = tempfile::tempdir().expect("dir");
        let path = write_new(&mut show, dir.path(), None, false).expect("write");
        assert_eq!(path.extension().and_then(|e| e.to_str()), Some(ARCHIVE_EXTENSION));
        let listed = list(dir.path());
        assert_eq!((listed[0].sounds, listed[0].archive), (1, true));
    }
}
