//! Board files (`.osboard`): a bank or the whole pad board in one zip file.
//!
//! The archive holds `manifest.json` and one `audio/<sha256>.wav` per distinct sound. The manifest
//! carries the format name and a version, the scope, and for every pad its known properties, its
//! effect parameters and the audio member each file property refers to. It holds the pad names and
//! the sound file names the user chose, and nothing else about the user or the console: no serial
//! number, no network name, no path on this computer, no date.
//!
//! Importing reads the manifest first and shows what would be replaced ([`ImportPreview`]); only
//! then are the sounds extracted (checked against their hash) and sent. A sound already in the
//! folder of its pad on the console is not sent again.

use openstentor_i18n::tr;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use openstentor_device::audio_cache;
use openstentor_device::pads::ops::{self, FileSource, PadContent, PadOperation, Placement, Plan};
use openstentor_device::pads::{self, BANKS, Grid, PadType};
use openstentor_device::restore::ranges;
use openstentor_device::transfer;
use openstentor_protocol::{Node, Value};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value as Json};

use crate::transfers::Item;

pub const FORMAT: &str = "openstentor-board";
/// Format of the boards saved under the former name of the application, still read.
const FORMER_FORMAT: &str = "opencaster-board";
/// Newest format this version reads and writes. Format 2 carries the number of pads per bank, so
/// a board made on a Duo (6) is not read as one made on a Pro II (8) by a version that does not
/// know the difference; a Pro II board is still written as format 1.
pub const VERSION: u32 = 2;
const PRO_II_VERSION: u32 = 1;
pub const EXTENSION: &str = "osboard";
/// Extension under the former name of the application, still opened.
pub const FORMER_EXTENSION: &str = "ocboard";
const MANIFEST: &str = "manifest.json";
const MAX_MANIFEST: u64 = 8 * 1024 * 1024;
const MAX_FILES: usize = 256;
const MAX_SOUND: u64 = u32::MAX as u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoardError {
    Io(String),
    /// Not a board file, or one that contradicts itself.
    Format(String),
    /// Made by a version of OpenStentor that writes a newer format.
    TooNew {
        found: u32,
    },
    Operation(String),
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoardError::Io(why) | BoardError::Format(why) | BoardError::Operation(why) => f.write_str(why),
            BoardError::TooNew { found } => f.write_str(&tr!(
                "this board file uses format {found}, newer than the {version} this version of OpenStentor reads: update OpenStentor",
                found = found,
                version = VERSION
            )),
        }
    }
}

impl std::error::Error for BoardError {}

/// What a file operation was doing when it failed.
#[derive(Clone, Copy)]
enum Doing {
    Read,
    Write,
    Open,
    Create,
}

fn io_error(doing: Doing, path: &Path, e: &dyn fmt::Display) -> BoardError {
    let (file, error) = (path.display(), e);
    BoardError::Io(match doing {
        Doing::Read => tr!("cannot read {file}: {error}", file = file, error = error),
        Doing::Write => tr!("cannot write {file}: {error}", file = file, error = error),
        Doing::Open => tr!("cannot open {file}: {error}", file = file, error = error),
        Doing::Create => tr!("cannot create {file}: {error}", file = file, error = error),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Scope {
    Bank { bank: usize },
    All,
}

impl Scope {
    /// Pad indices a scope covers on a Pro II; see [`Scope::indices_in`].
    pub fn indices(&self) -> Vec<i32> {
        self.indices_in(Grid::PRO_II)
    }

    /// Pad indices a scope covers on the console whose pads are numbered by `grid`.
    pub fn indices_in(&self, grid: Grid) -> Vec<i32> {
        match self {
            Scope::Bank { bank } => grid.bank_indices(*bank),
            Scope::All => (0..grid.count() as i32).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PadEntry {
    index: i32,
    properties: Map<String, Json>,
    #[serde(default)]
    effects: Map<String, Json>,
    #[serde(default)]
    files: Map<String, Json>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct FileEntry {
    member: String,
    sha256: String,
    size: u64,
    name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    generator: String,
    scope: Scope,
    /// Pads per bank of the console the board was made on; boards without it come from a Pro II.
    #[serde(default = "pro_ii_per_bank")]
    pads_per_bank: usize,
    pads: Vec<PadEntry>,
    files: Vec<FileEntry>,
}

fn pro_ii_per_bank() -> usize {
    Grid::PRO_II.per_bank()
}

fn to_json(value: &Value) -> Json {
    match value {
        Value::Int(i) => Json::from(*i),
        Value::Bool(b) => Json::from(*b),
        Value::Double(d) => Number::from_f64(*d).map_or(Json::from(0.0), Json::Number),
        Value::String(s) => Json::from(s.as_str()),
        _ => Json::Null,
    }
}

fn from_json(default: &Value, json: &Json) -> Option<Value> {
    match default {
        Value::Int(_) => json.as_i64().and_then(|v| i32::try_from(v).ok()).map(Value::Int),
        Value::Bool(_) => json.as_bool().map(Value::Bool),
        Value::Double(_) => json.as_f64().filter(|v| v.is_finite()).map(Value::Double),
        Value::String(_) => json.as_str().map(|s| Value::String(s.to_string())),
        _ => None,
    }
}

fn properties_of(pairs: &[(String, Value)]) -> Map<String, Json> {
    pairs.iter().map(|(k, v)| (k.clone(), to_json(v))).collect()
}

fn member_name(sha256: &str) -> String {
    format!("audio/{sha256}.wav")
}

fn valid_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// What exporting a scope needs from the console and from the cache.
#[derive(Clone, Debug)]
pub struct ExportPlan {
    pub scope: Scope,
    per_bank: usize,
    pads: Vec<(i32, PadContent)>,
    files: Vec<ExportFile>,
}

#[derive(Clone, Debug)]
struct ExportFile {
    console_path: String,
    local: Option<PathBuf>,
    staged: PathBuf,
}

/// What a finished export holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSummary {
    pub pads: usize,
    pub sounds: usize,
    pub bytes: u64,
}

fn staged_name(n: usize, console_path: &str) -> String {
    let name = console_path.rsplit('/').next().unwrap_or("sound");
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    format!("{n:03}-{}.wav", transfer::file_stem_for(stem))
}

/// Plans the export of `scope`. A sound that the local cache holds unchanged is used from there;
/// the others have to be read from the console ([`ExportPlan::fetch_items`]) into `staging`.
pub fn plan_export(
    tree: &Node,
    scope: Scope,
    cache_dir: &Path,
    staging: &Path,
) -> Result<ExportPlan, BoardError> {
    if let Scope::Bank { bank } = scope
        && bank >= BANKS
    {
        return Err(BoardError::Operation(tr!("there is no bank {bank}", bank = bank + 1)));
    }
    let grid = Grid::of(tree);
    let mut pads_out = Vec::new();
    let mut files: Vec<ExportFile> = Vec::new();
    for index in scope.indices_in(grid) {
        let Some(content) = ops::capture(tree, index) else { continue };
        for (property, source) in &content.files {
            let FileSource::Console(path) = source else { continue };
            if files.iter().any(|f| &f.console_path == path) {
                continue;
            }
            let local = (property == "padFilePath")
                .then(|| audio_cache::find(cache_dir, index, path))
                .flatten()
                .filter(|p| p.is_file());
            files.push(ExportFile {
                console_path: path.clone(),
                local,
                staged: staging.join(staged_name(files.len(), path)),
            });
        }
        pads_out.push((index, content));
    }
    Ok(ExportPlan { scope, per_bank: grid.per_bank(), pads: pads_out, files })
}

impl ExportPlan {
    /// Transfer operations reading the sounds the cache does not hold.
    pub fn fetch_items(&self) -> Vec<Item> {
        self.files
            .iter()
            .filter(|f| f.local.is_none())
            .map(|f| Item::FetchTo { console_path: f.console_path.clone(), destination: f.staged.clone() })
            .collect()
    }

    pub fn pad_count(&self) -> usize {
        self.pads.len()
    }

    /// Writes the board file, through a temporary file renamed at the end. The sounds must be
    /// where the plan says: in the cache or fetched into the staging folder.
    pub fn write(&self, destination: &Path) -> Result<ExportSummary, BoardError> {
        let mut members: BTreeMap<String, (PathBuf, u64, String)> = BTreeMap::new();
        let mut by_path: BTreeMap<&str, String> = BTreeMap::new();
        for file in &self.files {
            let source = file.local.as_ref().unwrap_or(&file.staged);
            let size = fs::metadata(source).map_err(|e| io_error(Doing::Read, source, &e))?.len();
            let sha = transfer::sha256_hex(source).map_err(|e| io_error(Doing::Read, source, &e))?;
            let name = file.console_path.rsplit('/').next().unwrap_or("sound.wav").to_string();
            members.entry(sha.clone()).or_insert_with(|| (source.clone(), size, name));
            by_path.insert(file.console_path.as_str(), sha);
        }
        let manifest = Manifest {
            format: FORMAT.into(),
            version: if self.per_bank == Grid::PRO_II.per_bank() { PRO_II_VERSION } else { VERSION },
            generator: format!("openstentor {}", env!("CARGO_PKG_VERSION")),
            scope: self.scope,
            pads_per_bank: self.per_bank,
            pads: self
                .pads
                .iter()
                .map(|(index, content)| PadEntry {
                    index: *index,
                    properties: properties_of(&content.properties),
                    effects: properties_of(&content.effects),
                    files: content
                        .files
                        .iter()
                        .filter_map(|(property, source)| {
                            let FileSource::Console(path) = source else { return None };
                            let sha = by_path.get(path.as_str())?;
                            Some((property.clone(), Json::from(member_name(sha))))
                        })
                        .collect(),
                })
                .collect(),
            files: members
                .iter()
                .map(|(sha, (_, size, name))| FileEntry {
                    member: member_name(sha),
                    sha256: sha.clone(),
                    size: *size,
                    name: name.clone(),
                })
                .collect(),
        };
        let partial = destination.with_extension(format!("{EXTENSION}.part"));
        if let Err(e) = write_archive(&partial, &manifest, &members) {
            let _ = fs::remove_file(&partial);
            return Err(e);
        }
        fs::rename(&partial, destination).map_err(|e| io_error(Doing::Write, destination, &e))?;
        Ok(ExportSummary {
            pads: self.pads.len(),
            sounds: members.len(),
            bytes: members.values().map(|(_, size, _)| size).sum(),
        })
    }
}

fn write_archive(
    path: &Path,
    manifest: &Manifest,
    members: &BTreeMap<String, (PathBuf, u64, String)>,
) -> Result<(), BoardError> {
    use zip::CompressionMethod;
    use zip::write::SimpleFileOptions;
    let fail = |e: &dyn fmt::Display| io_error(Doing::Write, path, e);
    let file = File::create(path).map_err(|e| fail(&e))?;
    let mut zip = zip::ZipWriter::new(io::BufWriter::new(file));
    let text = serde_json::to_vec_pretty(manifest).map_err(|e| fail(&e))?;
    zip.start_file(MANIFEST, SimpleFileOptions::default().compression_method(CompressionMethod::Deflated))
        .map_err(|e| fail(&e))?;
    zip.write_all(&text).map_err(|e| fail(&e))?;
    let audio = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(1))
        .large_file(true);
    for (sha, (source, _, _)) in members {
        zip.start_file(member_name(sha), audio).map_err(|e| fail(&e))?;
        let mut reader =
            io::BufReader::new(File::open(source).map_err(|e| io_error(Doing::Read, source, &e))?);
        io::copy(&mut reader, &mut zip).map_err(|e| fail(&e))?;
    }
    let out = zip.finish().map_err(|e| fail(&e))?;
    out.into_inner().map_err(|e| fail(&e.into_error()))?.sync_all().map_err(|e| fail(&e))
}

/// A board file whose manifest has been read and checked.
#[derive(Clone, Debug)]
pub struct Board {
    path: PathBuf,
    manifest: Manifest,
}

/// Reads and checks the manifest of the board file at `path`. The sounds are not read.
pub fn read(path: &Path) -> Result<Board, BoardError> {
    let file = File::open(path).map_err(|e| io_error(Doing::Open, path, &e))?;
    let mut zip = zip::ZipArchive::new(io::BufReader::new(file))
        .map_err(|_| BoardError::Format(tr!("{file} is not a board file", file = path.display())))?;
    let mut text = String::new();
    zip.by_name(MANIFEST)
        .map_err(|_| BoardError::Format(tr!("the file has no manifest: it is not a board file").into()))?
        .take(MAX_MANIFEST)
        .read_to_string(&mut text)
        .map_err(|e| BoardError::Format(tr!("the manifest cannot be read: {error}", error = e)))?;
    let manifest: Manifest = serde_json::from_str(&text)
        .map_err(|e| BoardError::Format(tr!("the manifest is not valid: {error}", error = e)))?;
    if ![FORMAT, FORMER_FORMAT].contains(&manifest.format.as_str()) {
        return Err(BoardError::Format(tr!("the file is not an OpenStentor board").into()));
    }
    if manifest.version > VERSION {
        return Err(BoardError::TooNew { found: manifest.version });
    }
    check(&manifest)?;
    Ok(Board { path: path.to_path_buf(), manifest })
}

fn check(m: &Manifest) -> Result<(), BoardError> {
    let bad = |why: &str| Err(BoardError::Format(why.to_string()));
    if !(1..=pads::PADS_PER_BANK).contains(&m.pads_per_bank) {
        return bad(&tr!("the board has an invalid number of pads per bank"));
    }
    let grid = Grid::new(m.pads_per_bank);
    if m.pads.len() > grid.count() || m.files.len() > MAX_FILES {
        return bad(&tr!("the board holds too many pads or sounds"));
    }
    if let Scope::Bank { bank } = m.scope
        && bank >= BANKS
    {
        return bad(&tr!("the board names a bank that does not exist"));
    }
    let mut seen = BTreeSet::new();
    for pad in &m.pads {
        if grid.slot_of(pad.index).is_none() || !seen.insert(pad.index) {
            return bad(&tr!("the board has a pad with an invalid or repeated number"));
        }
        if let Scope::Bank { bank } = m.scope
            && grid.slot_of(pad.index).map(|(b, _)| b) != Some(bank)
        {
            return bad(&tr!("a pad of the board is outside its bank"));
        }
        for member in pad.files.values() {
            let listed = member.as_str().is_some_and(|name| m.files.iter().any(|f| f.member == name));
            if !listed {
                return bad(&tr!("a pad refers to a sound that the board does not list"));
            }
        }
    }
    for file in &m.files {
        if !valid_hash(&file.sha256) || file.member != member_name(&file.sha256) || file.size > MAX_SOUND {
            return bad(&tr!("the sound list of the board is not valid"));
        }
    }
    Ok(())
}

/// Whether a value of an effect pad lies in what the console accepts. `robotLevel` has no line in
/// the table of a restore, which never writes it: its range is the unit interval.
fn effect_in_range(name: &str, value: &Value) -> bool {
    match name {
        "robotLevel" => matches!(value, Value::Double(v) if (0.0..=1.0).contains(v)),
        _ => ranges::check("EFFECTS_PARAMETERS", name, value).is_ok(),
    }
}

fn content_of(pad: &PadEntry, board_files: &BTreeMap<&str, PathBuf>) -> (PadContent, Vec<String>) {
    let mut ignored = Vec::new();
    let known = pads::new_pad_properties(pad.index);
    let mut properties = Vec::new();
    for (name, default) in &known {
        if matches!(*name, "padIdx" | "padActive" | "padProgress") || ops::FILE_PROPERTIES.contains(name) {
            continue;
        }
        match pad.properties.get(*name) {
            Some(json) => match from_json(default, json) {
                Some(value) => properties.push((name.to_string(), value)),
                None => {
                    ignored.push(name.to_string());
                    if *name != "padTriggerControl" {
                        properties.push((name.to_string(), default.clone()));
                    }
                }
            },
            None if *name == "padTriggerControl" => {}
            None => properties.push((name.to_string(), default.clone())),
        }
    }
    ignored.extend(pad.properties.keys().filter(|k| !known.iter().any(|(n, _)| n == k)).cloned());
    let mut effects = Vec::new();
    if !pad.effects.is_empty() {
        for (name, default) in
            pads::new_effects_properties(pad.index).into_iter().filter(|(k, _)| *k != "effectsIdx")
        {
            let given = pad.effects.get(name);
            let value = given.and_then(|j| from_json(&default, j)).filter(|v| effect_in_range(name, v));
            if given.is_some() && value.is_none() {
                ignored.push(name.to_string());
            }
            effects.push((name.to_string(), value.unwrap_or(default)));
        }
    }
    let files = ops::FILE_PROPERTIES
        .iter()
        .filter_map(|property| {
            let member = pad.files.get(*property)?.as_str()?;
            Some((property.to_string(), FileSource::Local(board_files.get(member)?.clone())))
        })
        .collect();
    (PadContent { properties, effects, files }, ignored)
}

/// How a pad is described in a preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PadSummary {
    pub name: String,
    pub kind: PadType,
    pub has_sound: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotAction {
    /// The slot is empty and gets a pad.
    Add,
    /// The slot holds a pad that is replaced.
    Replace,
    /// The slot holds a pad that is removed.
    Clear,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotPreview {
    /// Pad index on the console.
    pub index: i32,
    pub action: SlotAction,
    pub before: Option<PadSummary>,
    pub after: Option<PadSummary>,
}

/// A pad of a board file that cannot be imported because this console has fewer pads per bank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotFitting {
    /// Index of the pad in the file.
    pub index: i32,
    pub name: String,
    pub kind: PadType,
    /// Bank and slot in the file, from 0.
    pub bank: usize,
    pub slot: usize,
}

/// What an import would do, computed without touching the console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportPreview {
    pub slots: Vec<SlotPreview>,
    /// Pads of the file that have no place on this console: a slot beyond its pads per bank.
    pub not_fitting: Vec<NotFitting>,
    /// Pads per bank of the console the board was made on.
    pub board_pads_per_bank: usize,
    /// Pads per bank of the console it is imported to.
    pub console_pads_per_bank: usize,
    /// Sounds in the board that the selected pads use.
    pub sounds: usize,
    pub bytes: u64,
    /// Properties of the file that this version does not apply.
    pub ignored: Vec<String>,
}

/// Which pads to import and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportOptions {
    /// A bank board goes to this bank instead of its own; refused for a whole-board file.
    pub target_bank: Option<usize>,
    /// Only these pads of the file (by the index they have in it); every pad when `None`.
    pub only: Option<Vec<i32>>,
    /// Empty the slots of the scope that the file leaves empty. Ignored with `only`.
    pub clear_missing: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        ImportOptions { target_bank: None, only: None, clear_missing: true }
    }
}

/// What an import is ready to run: the sounds to send, the pad changes, and the preview.
#[derive(Clone, Debug)]
pub struct ImportPlan {
    pub items: Vec<Item>,
    pub plan: Plan,
    pub preview: ImportPreview,
}

fn summary(content: &PadContent) -> PadSummary {
    PadSummary {
        name: content.name(),
        kind: content.kind(),
        has_sound: content.file("padFilePath").is_some(),
    }
}

impl Board {
    pub fn scope(&self) -> Scope {
        self.manifest.scope
    }

    /// Pads per bank of the console the board was made on.
    pub fn pads_per_bank(&self) -> usize {
        self.manifest.pads_per_bank
    }

    fn source_grid(&self) -> Grid {
        Grid::new(self.manifest.pads_per_bank)
    }

    /// Where `pad` goes on the console numbered by `dest`, keeping its slot: `None` when the
    /// console has no such slot.
    fn target_index(&self, pad: &PadEntry, target: Option<usize>, dest: Grid) -> Option<i32> {
        let (bank, slot) = self.source_grid().slot_of(pad.index)?;
        dest.pad_index(target.unwrap_or(bank), slot)
    }

    /// `(index in the file, name, type)` of the pads of the file.
    pub fn pads(&self) -> Vec<(i32, String, PadType)> {
        self.manifest
            .pads
            .iter()
            .map(|p| {
                let (c, _) = content_of(p, &BTreeMap::new());
                (p.index, c.name(), c.kind())
            })
            .collect()
    }

    fn target_bank(&self, options: &ImportOptions) -> Result<Option<usize>, BoardError> {
        match (self.manifest.scope, options.target_bank) {
            (Scope::All, Some(_)) => {
                Err(BoardError::Operation(tr!("a board of all banks cannot be sent to a single bank").into()))
            }
            (Scope::Bank { .. }, Some(target)) if target < BANKS => Ok(Some(target)),
            (_, Some(_)) => Err(BoardError::Operation(tr!("there is no such bank").into())),
            (_, None) => Ok(None),
        }
    }

    fn selected(&self, options: &ImportOptions) -> Vec<&PadEntry> {
        self.manifest
            .pads
            .iter()
            .filter(|p| options.only.as_ref().is_none_or(|only| only.contains(&p.index)))
            .collect()
    }

    fn preview_with(
        &self,
        tree: &Node,
        options: &ImportOptions,
        board_files: &BTreeMap<&str, PathBuf>,
    ) -> Result<(ImportPreview, Vec<Placement>), BoardError> {
        let target = self.target_bank(options)?;
        let (source, dest) = (self.source_grid(), Grid::of(tree));
        let mut not_fitting = Vec::new();
        let mut placements = Vec::new();
        let mut slots = Vec::new();
        let mut ignored = BTreeSet::new();
        let mut members = BTreeSet::new();
        for pad in self.selected(options) {
            let (content, skipped) = content_of(pad, board_files);
            let Some(index) = self.target_index(pad, target, dest) else {
                let (bank, slot) = source.slot_of(pad.index).unwrap_or((0, 0));
                not_fitting.push(NotFitting {
                    index: pad.index,
                    name: content.name(),
                    kind: content.kind(),
                    bank,
                    slot,
                });
                continue;
            };
            ignored.extend(skipped);
            members.extend(pad.files.values().filter_map(Json::as_str).map(str::to_string));
            let before = ops::capture(tree, index).map(|c| summary(&c));
            slots.push(SlotPreview {
                index,
                action: if before.is_some() { SlotAction::Replace } else { SlotAction::Add },
                before,
                after: Some(PadSummary {
                    name: content.name(),
                    kind: content.kind(),
                    has_sound: pad.files.contains_key("padFilePath"),
                }),
            });
            placements.push(Placement { index, content: Some(content) });
        }
        if options.clear_missing && options.only.is_none() {
            let covered: BTreeSet<i32> = placements.iter().map(|p| p.index).collect();
            let scope = match (self.manifest.scope, options.target_bank) {
                (Scope::Bank { .. }, Some(bank)) => Scope::Bank { bank },
                (scope, _) => scope,
            };
            let shared = source.per_bank().min(dest.per_bank());
            let in_shared_slots = |i: &i32| dest.slot_of(*i).is_some_and(|(_, slot)| slot < shared);
            for index in
                scope.indices_in(dest).into_iter().filter(|i| !covered.contains(i) && in_shared_slots(i))
            {
                if let Some(content) = ops::capture(tree, index) {
                    slots.push(SlotPreview {
                        index,
                        action: SlotAction::Clear,
                        before: Some(summary(&content)),
                        after: None,
                    });
                    placements.push(Placement { index, content: None });
                }
            }
        }
        slots.sort_by_key(|s| s.index);
        let bytes = self.manifest.files.iter().filter(|f| members.contains(&f.member)).map(|f| f.size).sum();
        let preview = ImportPreview {
            slots,
            not_fitting,
            board_pads_per_bank: source.per_bank(),
            console_pads_per_bank: dest.per_bank(),
            sounds: members.len(),
            bytes,
            ignored: ignored.into_iter().collect(),
        };
        Ok((preview, placements))
    }

    /// What importing would replace, without reading any sound or touching the console.
    pub fn preview(&self, tree: &Node, options: &ImportOptions) -> Result<ImportPreview, BoardError> {
        self.preview_with(tree, options, &BTreeMap::new()).map(|(p, _)| p)
    }

    fn extract(&self, member: &str, staging: &Path) -> Result<PathBuf, BoardError> {
        let entry = self.manifest.files.iter().find(|f| f.member == member).ok_or_else(|| {
            BoardError::Format(tr!("a pad refers to a sound that the board does not list").into())
        })?;
        let file = File::open(&self.path).map_err(|e| io_error(Doing::Open, &self.path, &e))?;
        let mut zip = zip::ZipArchive::new(io::BufReader::new(file))
            .map_err(|_| BoardError::Format(tr!("the board file cannot be read").into()))?;
        let mut source = zip.by_name(member).map_err(|_| {
            BoardError::Format(tr!("the board file lacks the sound {name}", name = entry.name))
        })?;
        let dir = staging.join(&entry.sha256[..16]);
        fs::create_dir_all(&dir).map_err(|e| io_error(Doing::Create, &dir, &e))?;
        let stem = entry.name.rsplit_once('.').map_or(entry.name.as_str(), |(s, _)| s);
        let target = dir.join(format!("{}.wav", transfer::file_stem_for(stem)));
        let mut out = File::create(&target).map_err(|e| io_error(Doing::Write, &target, &e))?;
        let copied = io::copy(&mut (&mut source).take(entry.size.saturating_add(1)), &mut out)
            .map_err(|e| io_error(Doing::Write, &target, &e))?;
        out.sync_all().map_err(|e| io_error(Doing::Write, &target, &e))?;
        let damaged =
            || BoardError::Format(tr!("the sound {name} is damaged in the board file", name = entry.name));
        if copied != entry.size {
            return Err(damaged());
        }
        if transfer::sha256_hex(&target).map_err(|e| io_error(Doing::Read, &target, &e))? != entry.sha256 {
            return Err(damaged());
        }
        match transfer::wav_format(&target) {
            Ok(Some(f)) if f.is_console_format() => Ok(target),
            _ => Err(BoardError::Format(tr!(
                "the sound {name} is not a 48 kHz 24-bit stereo WAV file, which the console needs",
                name = entry.name
            ))),
        }
    }

    /// Extracts the sounds the selected pads use into `staging` and plans the import: the pads of
    /// the scope are replaced, each sound goes to the folder of its pad (reusing an identical
    /// file already there), and the plan's inverse puts the previous pads back.
    pub fn import(
        &self,
        tree: &Node,
        options: &ImportOptions,
        staging: &Path,
    ) -> Result<ImportPlan, BoardError> {
        let mut extracted: BTreeMap<&str, PathBuf> = BTreeMap::new();
        let (target, dest) = (self.target_bank(options)?, Grid::of(tree));
        for pad in self.selected(options) {
            if self.target_index(pad, target, dest).is_none() {
                continue;
            }
            for member in pad.files.values().filter_map(Json::as_str) {
                if !extracted.contains_key(member) {
                    extracted.insert(member, self.extract(member, staging)?);
                }
            }
        }
        let (preview, placements) = self.preview_with(tree, options, &extracted)?;
        let plan = ops::plan(tree, &PadOperation::Restore { placements })
            .map_err(|e| BoardError::Operation(e.to_string()))?;
        let items = plan.file_copies().into_iter().map(Item::Place).collect();
        Ok(ImportPlan { items, plan, preview })
    }
}

/// Writing the board file once the sounds are in place; run by the transfer thread.
pub struct ExportJob {
    pub plan: ExportPlan,
    pub destination: PathBuf,
}

impl ExportJob {
    pub fn run(self) -> Result<(PathBuf, ExportSummary), BoardError> {
        let summary = self.plan.write(&self.destination)?;
        Ok((self.destination, summary))
    }
}

/// Result of a board command, reported by the worker.
#[derive(Clone, Debug, PartialEq)]
pub enum BoardUpdate {
    Exported {
        id: u64,
        result: Result<(PathBuf, ExportSummary), String>,
    },
    Preview {
        id: u64,
        result: Result<Box<ImportPreview>, String>,
    },
    /// The sounds of a save to this computer are written, or why not.
    PadsSaved {
        id: u64,
        result: Result<crate::pad_save::Saved, String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn effect_pad(effects: Json) -> PadEntry {
        let Json::Object(effects) = effects else { panic!("an object") };
        PadEntry { index: 3, properties: Map::new(), effects, files: Map::new() }
    }

    fn effect<'a>(content: &'a PadContent, name: &str) -> Option<&'a Value> {
        content.effects.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    #[test]
    fn an_effect_value_outside_its_range_is_replaced_by_the_default_and_reported() {
        let pad = effect_pad(json!({
            "reverbModel": 40.0,
            "robotMix": 0.667,
            "robotLevel": 3.0,
            "pitchShiftSemitones": -30.0,
            "echoMix": 0.25,
            "robotOn": 1,
        }));
        let (content, ignored) = content_of(&pad, &BTreeMap::new());
        let default = |name: &str| {
            pads::new_effects_properties(3).into_iter().find(|(k, _)| *k == name).map(|(_, v)| v)
        };
        assert_eq!(effect(&content, "reverbModel"), default("reverbModel").as_ref());
        assert_eq!(effect(&content, "robotLevel"), default("robotLevel").as_ref());
        assert_eq!(effect(&content, "pitchShiftSemitones"), default("pitchShiftSemitones").as_ref());
        assert_eq!(effect(&content, "robotOn"), default("robotOn").as_ref());
        assert_eq!(effect(&content, "robotMix"), Some(&Value::Double(0.667)));
        assert_eq!(effect(&content, "echoMix"), Some(&Value::Double(0.25)));
        for name in ["reverbModel", "robotLevel", "pitchShiftSemitones", "robotOn"] {
            assert!(ignored.iter().any(|i| i == name), "{name} in {ignored:?}");
        }
        assert!(!ignored.iter().any(|i| i == "robotMix" || i == "echoMix"));
    }

    #[test]
    fn a_pad_without_effects_gets_none() {
        let (content, ignored) = content_of(&effect_pad(json!({})), &BTreeMap::new());
        assert!(content.effects.is_empty() && ignored.iter().all(|i| !i.starts_with("reverb")));
    }
}
