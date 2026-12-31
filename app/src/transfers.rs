//! Transfer sessions between the computer and the console's volumes.
//!
//! One session is a [`BatchRequest`]: any number of operations done in a single visit to transfer
//! mode. A thread prepares the files, asks the connection thread to enter transfer mode, waits for
//! the volume, runs the operations one after the other (cancelling between two of them), checks what
//! it wrote and gives the volume back; the connection thread then applies the pad changes the batch
//! carries and always takes the console out of transfer mode, whatever happened.
//!
//! The session works on a [`VolumeKind`]: the pad storage can be read and written, the SD card with
//! the recordings only read (any other operation on it is refused before anything starts).
//!
//! The files of a volume are reached through [`Volume::root`], asked for again before and after each
//! of them: it fails once the volume is no longer the one of the console the batch was asked for.
//!
//! The console is told to take its storage back in one place, [`Transfers::give_back`], after the
//! thread has stopped writing and the volume is no longer mounted here. When one of the two cannot
//! be had in time, the console keeps lending it and the interface gets a [`StorageLent`].

use openstentor_i18n::tr;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use openstentor_device::audio_cache;
use openstentor_device::pads::ops::{self, FileCopy, FileSource, PadOperation, Plan, PlanWrites};
use openstentor_device::pads::{self, PadType};
use openstentor_device::recordings;
use openstentor_device::transfer::{
    self, ConsoleFile, Copied, DirEntry, Loudness, Placed, RenderSettings, Speed, Storage, Volume, VolumeKind,
};
use openstentor_device::{SessionError, Transport};
use openstentor_protocol::{Change, Node};

use crate::backend::Backend;
use crate::board::{self, BoardUpdate, ExportJob, ImportOptions, Scope};
use crate::connection::{self, LentWhy, StorageLent, TransferMarker};
use crate::kept;
use crate::pad_save;
use crate::worker::{Command, Context, Update};

pub(crate) const ENTER_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const ATTACH_TIMEOUT: Duration = Duration::from_secs(45);
/// Longest time a transfer may go without any progress before it is cancelled.
pub(crate) const MAX_TRANSFER: Duration = Duration::from_secs(15 * 60);
/// Time a cancelled transfer has to end before the interface is told that it hangs.
const CANCEL_GRACE: Duration = Duration::from_secs(60);
/// Longest time closing the application or the connection waits for a transfer to stop.
pub(crate) const ABORT_WAIT: Duration = Duration::from_secs(20);
/// Folder of the cache holding converted and downloaded pad sounds.
pub const CONVERTED_DIR: &str = "converted";
/// Folder of the cache holding sounds extracted from board files and read for exports.
pub const BOARD_DIR: &str = "board";
/// Space kept free on the console's storage beyond what a batch needs.
const FREE_SPACE_MARGIN: u64 = 1 << 20;
const PROGRESS_EVERY: Duration = Duration::from_millis(200);
/// Time the console has to remove the effects of an effect pad by itself.
const EFFECTS_GONE: Duration = Duration::from_millis(1500);
/// Why a transfer ends with the link to its console.
pub(crate) fn closed() -> String {
    tr!("the connection was closed during the transfer")
}
/// Why no transfer starts while the console records, paused or not: its storage is being written
/// to, and its own controls do not answer while it lends a volume.
pub fn recording() -> String {
    tr!(
        "the console is recording, and its controls stop while it lends its storage. Stop the recording first"
    )
}

/// Failure messages that carry advice, by their text: the advice does not depend on the language of
/// the message. The oldest are forgotten.
static ADVICE: std::sync::Mutex<Vec<(String, transfer::Advice)>> = std::sync::Mutex::new(Vec::new());

/// Remembers the advice that goes with a failure message, and gives the message back.
pub fn advised(text: String, advice: Option<transfer::Advice>) -> String {
    if let Some(advice) = advice {
        let mut known = ADVICE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        known.retain(|(t, _)| *t != text);
        if known.len() >= 64 {
            known.remove(0);
        }
        known.push((text.clone(), advice));
    }
    text
}

/// The text of a failure of a transfer, with its advice remembered.
pub fn failure_text(error: &transfer::Error) -> String {
    advised(error.to_string(), error.advice())
}

/// The advice remembered for a failure message, or the one the console's recording asks for.
pub fn advice_for(text: &str) -> Option<transfer::Advice> {
    if text == recording() {
        return Some(transfer::Advice::TryAgain);
    }
    ADVICE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .find(|(t, _)| t == text)
        .map(|(_, a)| *a)
}

/// Progress of a sound file assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Preparing,
    Entering,
    Waiting,
    Copying,
    Leaving,
    Done,
    Failed,
    Cancelled,
}

impl Stage {
    /// Number used by the user interface; 0 means no transfer.
    pub fn code(self) -> i32 {
        match self {
            Stage::Preparing => 1,
            Stage::Entering => 2,
            Stage::Waiting => 3,
            Stage::Copying => 4,
            Stage::Leaving => 5,
            Stage::Done => 6,
            Stage::Failed => 7,
            Stage::Cancelled => 8,
        }
    }

    pub fn is_final(self) -> bool {
        matches!(self, Stage::Done | Stage::Failed | Stage::Cancelled)
    }
}

/// What a transfer does with the console's storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferKind {
    /// Sends a sound file to a pad.
    Assign,
    /// Copies a pad's sound file to this computer; nothing is written to the console's storage.
    Fetch,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransferUpdate {
    pub pad_index: i32,
    pub kind: TransferKind,
    pub stage: Stage,
    pub detail: String,
}

/// Sends `source` to pad `pad_index`, creating a sound pad in an empty slot. `typed_name` is the
/// name in the editor; the file name is used when it is empty or the default one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssignSound {
    pub pad_index: i32,
    pub source: PathBuf,
    pub typed_name: String,
}

pub type BatchId = u64;

/// A sound file sent to a pad.
#[derive(Clone, Debug, PartialEq)]
pub struct SendItem {
    pub pad_index: i32,
    pub source: PathBuf,
    /// Name typed by the user; the file name is used when it is empty or the default one.
    pub typed_name: String,
    /// Steps of the non-destructive pipeline (speed, loudness) applied to the original.
    pub render: Option<RenderSettings>,
    /// `source` is the pad's current local sound and the file sent is rendered again from the
    /// pad's original.
    pub rerender: bool,
}

impl SendItem {
    pub fn new(pad_index: i32, source: PathBuf, typed_name: impl Into<String>) -> SendItem {
        SendItem { pad_index, source, typed_name: typed_name.into(), render: None, rerender: false }
    }
}

/// A file of a volume copied to this computer, read only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyOut {
    /// Path inside the volume, `/`-separated, without `..`.
    pub source: String,
    pub destination: PathBuf,
    /// Continue an interrupted copy kept as `<destination>.part`.
    pub resume: bool,
    pub expected_sha256: Option<String>,
}

/// A folder of the volume copied to this computer with everything in it, read only. The files are
/// found when the volume is mounted; each one is copied with resume and checked by size and hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyTree {
    /// Folder inside the volume, `/`-separated, without `..`.
    pub source: String,
    /// Folder on this computer, created when missing.
    pub destination: PathBuf,
    /// Continue interrupted copies kept as `<file>.part`.
    pub resume: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// Sends a sound to a pad, creating a sound pad in an empty slot.
    Send(SendItem),
    /// Copies the sound of a pad into the cache (read only).
    Fetch { pad_index: i32, console_path: String },
    /// Copies a file of the pad storage to `destination` (read only).
    FetchTo { console_path: String, destination: PathBuf },
    /// Copies the sound of a pad that is about to go away to `destination` (read only). A file that
    /// is not there is not a failure, as long as the volume still is the one of this console: there
    /// is nothing to lose.
    Keep { console_path: String, destination: PathBuf },
    /// Puts a file in the folder of a pad.
    Place(FileCopy),
    /// Deletes one unused file, by its exact `padFilePath` form.
    Delete { console_path: String },
    /// Lists the files of the pad folders and which of them no pad uses.
    ListFiles,
    /// Copies any file of the volume to this computer, with resume and verification.
    CopyOut(CopyOut),
    /// Lists one folder of the volume.
    ListDir { relative: String },
    /// Copies a whole folder of the volume to this computer.
    CopyTree(CopyTree),
}

impl Item {
    /// True when the operation writes to the volume.
    pub fn writes(&self) -> bool {
        matches!(self, Item::Send(_) | Item::Place(_) | Item::Delete { .. })
    }
}

/// Checks run on what was written to the console's storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verify {
    None,
    /// Read the files back as they are (may come from the system cache).
    Cached,
    /// Give the volume back, mount it again and read the files back from the device.
    Remount,
}

#[derive(Clone, Debug)]
pub struct BatchOptions {
    /// Use a file of the pad's folder with the same content instead of sending a second copy
    /// (always the case for [`Item::Place`]).
    pub reuse_identical: bool,
    pub verify: Verify,
    /// Free bytes of the filesystem holding a path; replaceable to test the space check.
    pub free_space: fn(&Path) -> Option<u64>,
}

impl Default for BatchOptions {
    fn default() -> Self {
        BatchOptions { reuse_identical: false, verify: Verify::Remount, free_space: transfer::free_space }
    }
}

/// What the connection thread does once the files are in place.
pub enum Then {
    Nothing,
    /// Carries out pad changes whose files the batch placed.
    Apply(Plan),
    /// Writes a board file from sounds the batch read.
    Export(ExportJob),
    /// Saves pad sounds to this computer once the batch has read the ones it did not hold.
    Save(pad_save::Plan),
}

pub struct BatchRequest {
    pub id: BatchId,
    pub volume: VolumeKind,
    pub items: Vec<Item>,
    pub then: Then,
    pub options: BatchOptions,
}

impl BatchRequest {
    pub fn new(id: BatchId, items: Vec<Item>) -> BatchRequest {
        BatchRequest {
            id,
            volume: VolumeKind::PadStorage,
            items,
            then: Then::Nothing,
            options: BatchOptions::default(),
        }
    }
}

/// Lists the files of `pads/N` that no pad uses.
pub fn list_unused_request(id: BatchId) -> BatchRequest {
    BatchRequest::new(id, vec![Item::ListFiles])
}

/// Deletes the files `confirmed` (exact `padFilePath` forms) and nothing else. Each path is checked
/// again when it is deleted: it must be a file of a `pads/N` folder that no pad refers to.
pub fn delete_unused_request(id: BatchId, confirmed: Vec<String>) -> BatchRequest {
    BatchRequest::new(id, confirmed.into_iter().map(|console_path| Item::Delete { console_path }).collect())
}

/// Copies whole recording folders of the SD card to this computer. The card is only read, and
/// mounted read-only as soon as no other program uses it.
pub fn copy_trees_from_sd_request(id: BatchId, trees: Vec<CopyTree>) -> BatchRequest {
    BatchRequest {
        volume: VolumeKind::SdCard,
        ..BatchRequest::new(id, trees.into_iter().map(Item::CopyTree).collect())
    }
}

/// Copies files of the SD card to this computer, read only like [`copy_trees_from_sd_request`].
pub fn copy_from_sd_request(id: BatchId, copies: Vec<CopyOut>) -> BatchRequest {
    BatchRequest {
        volume: VolumeKind::SdCard,
        ..BatchRequest::new(id, copies.into_iter().map(Item::CopyOut).collect())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemState {
    Pending,
    Preparing,
    Copying,
    Verifying,
    Done,
    Failed(String),
    Cancelled,
}

impl ItemState {
    pub fn is_final(&self) -> bool {
        matches!(self, ItemState::Done | ItemState::Failed(_) | ItemState::Cancelled)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemOutput {
    None,
    Placed {
        placed: Placed,
        reused: bool,
    },
    /// A pad sound copied into the cache.
    Local(PathBuf),
    Copied {
        path: PathBuf,
        copied: Copied,
    },
    Listing {
        files: Vec<ConsoleFile>,
        unused: Vec<ConsoleFile>,
    },
    Deleted(u64),
    Dir(Vec<DirEntry>),
    /// The files of a copied folder.
    Tree(Vec<TreeCopy>),
}

/// One file of a folder copied by [`Item::CopyTree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeCopy {
    /// Path inside the copied folder, `/`-separated.
    pub relative: String,
    pub path: PathBuf,
    pub copied: Copied,
    /// The file was already on this computer with the same content and was not copied again.
    pub kept: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemReport {
    pub state: ItemState,
    pub output: ItemOutput,
}

impl ItemReport {
    fn pending() -> ItemReport {
        ItemReport { state: ItemState::Pending, output: ItemOutput::None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchStatus {
    Done,
    Failed(String),
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BatchReport {
    pub id: BatchId,
    pub status: BatchStatus,
    pub items: Vec<ItemReport>,
    pub warning: Option<String>,
    /// Pad slots the batch changed.
    pub applied: Vec<i32>,
    /// Pad slots left as they were because a file they needed could not be placed.
    pub skipped: Vec<i32>,
    /// What puts the changed slots back as they were.
    pub inverse: Option<PadOperation>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BatchUpdate {
    Stage {
        id: BatchId,
        stage: Stage,
    },
    Item {
        id: BatchId,
        index: usize,
        total: usize,
        state: ItemState,
    },
    /// Bytes of the file being copied.
    Progress {
        id: BatchId,
        index: usize,
        done: u64,
        total: u64,
    },
    Finished(BatchReport),
}

/// Message from a transfer thread to the connection thread.
pub struct Job(pub(crate) JobMessage);

pub(crate) struct Outcome {
    status: BatchStatus,
    items: Vec<ItemReport>,
    warning: Option<String>,
}

pub(crate) enum JobMessage {
    Stage(Stage),
    Item { index: usize, state: ItemState },
    Progress { index: usize, done: u64, total: u64 },
    Enter(Sender<Result<Arc<BTreeSet<String>>, String>>),
    Finish(Outcome),
    Board(BoardUpdate),
    ImportReady { id: BatchId, result: Result<Box<board::ImportPlan>, String> },
}

/// Makes the storage of a transfer: the volume and whether it is only read.
pub(crate) type StorageFactory<'a> = &'a dyn Fn(VolumeKind, bool) -> Box<dyn Storage>;

struct SendMeta {
    item: usize,
    pad_index: i32,
    name: String,
}

pub(crate) struct ActiveTransfer {
    pub(crate) id: BatchId,
    /// Pad reported to the legacy single-file interface.
    pub(crate) pad_index: i32,
    pub(crate) kind: TransferKind,
    legacy: bool,
    volume: VolumeKind,
    sends: Vec<SendMeta>,
    items: Vec<Item>,
    plan: Option<Plan>,
    entered: Option<Instant>,
    /// Last sign of life of the transfer.
    moved: Instant,
    cancel: Arc<AtomicBool>,
    handle: JoinHandle<()>,
    finished_seen: bool,
    /// Cancelled because it lasted too long.
    overdue: bool,
}

/// At most one batch at a time; owns the duty to take the console out of transfer mode.
#[derive(Default)]
pub(crate) struct Transfers {
    pub(crate) active: Option<ActiveTransfer>,
    next_id: BatchId,
    /// Says on disk that OpenStentor borrowed the storage; none in tests that do not need it.
    marker: Option<TransferMarker>,
    lent: Option<StorageLent>,
    /// The last [`StorageLent`] the interface was told about.
    told: Option<StorageLent>,
    /// The user answered: tell the interface the result, even when nothing changed.
    answered: bool,
    /// When the link to the console began: an undo can ask for the sounds copied since then.
    since: Option<SystemTime>,
}

pub(crate) fn send_all<T: Transport>(
    backend: &mut Backend<T>,
    changes: Vec<Change>,
) -> Result<(), SessionError> {
    let edit: crate::pages::EditFn = Box::new(move |_| changes);
    backend.edit(edit)
}

pub(crate) fn report(
    notify: &dyn Fn(Update),
    pad_index: i32,
    kind: TransferKind,
    stage: Stage,
    detail: impl Into<String>,
) {
    notify(Update::Transfer(TransferUpdate { pad_index, kind, stage, detail: detail.into() }));
}

pub(crate) fn failed_report(id: BatchId, why: impl Into<String>) -> BatchReport {
    BatchReport {
        id,
        status: BatchStatus::Failed(why.into()),
        items: Vec::new(),
        warning: None,
        applied: Vec::new(),
        skipped: Vec::new(),
        inverse: None,
    }
}

/// Keeps the sounds that `plan` takes away from their pads: those this computer already has are
/// copied at once, the others are returned as items to read from the console first.
/// Older copies make room, except those made `since` the link began.
fn keep_sounds(plan: Plan, tree: &Node, ctx: &Context, since: Option<SystemTime>) -> (Plan, Vec<Item>) {
    let mut copied = BTreeMap::new();
    let mut items = Vec::new();
    let (dir, now) = (ctx.kept_dir(), SystemTime::now());
    kept::tidy(&dir, now, since.unwrap_or(UNIX_EPOCH));
    for (rank, (pad, console_path)) in plan.files_left(tree).into_iter().enumerate() {
        let destination = kept::place(&dir, now, pad, rank, &console_path);
        let local = audio_cache::find(&ctx.convert_dir(), pad, &console_path);
        if local.is_some_and(|local| copy_here(&local, &destination).is_ok()) {
            copied.insert(console_path, destination);
        } else {
            items.push(Item::Keep { console_path, destination });
        }
    }
    (plan.keeping(&copied), items)
}

fn copy_here(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let expected = std::fs::metadata(from)?.len();
    match std::fs::copy(from, to)? {
        copied if copied == expected => Ok(()),
        _ => Err(std::io::Error::other(tr!("the copy is incomplete"))),
    }
}

/// Sends what `plan` writes, now that its files are `placed`, and returns it, or why the plan does
/// not fit the console any more. Effect pads that give way go first, one by one, and the console is
/// given the time to remove their effects: see [`Plan::effect_giving_way`].
fn carry_out<T: Transport>(
    backend: &mut Backend<T>,
    plan: &Plan,
    placed: &BTreeMap<FileCopy, String>,
) -> Result<Result<PlanWrites, String>, SessionError> {
    while let Some((index, removal)) = backend.tree().and_then(|t| plan.effect_giving_way(t, placed)) {
        send_all(backend, vec![removal])?;
        let gone = |t: &Node| pads::effects_parameters(t, index).is_none();
        match backend.wait_until(EFFECTS_GONE, gone) {
            Err(SessionError::Refused(_)) => backend.wait_until(EFFECTS_GONE, gone)?,
            answered => answered?,
        };
    }
    let Some(tree) = backend.tree() else {
        return Ok(Err(tr!("the console state is not available yet")));
    };
    match plan.writes(tree, placed) {
        Ok(writes) => send_all(backend, writes.changes.clone()).map(|()| Ok(writes)),
        Err(e) => Ok(Err(e.to_string())),
    }
}

/// The report of a plan that needed no file, or none any more. A plan that was stopped on the way can
/// still be undone.
fn carried<T: Transport>(
    backend: &mut Backend<T>,
    id: BatchId,
    plan: Plan,
) -> Result<BatchReport, SessionError> {
    let (status, applied, skipped) = match carry_out(backend, &plan, &BTreeMap::new()) {
        Ok(Ok(writes)) => (BatchStatus::Done, writes.applied, writes.skipped),
        Ok(Err(why)) => return Ok(failed_report(id, why)),
        Err(SessionError::Refused(why)) => (BatchStatus::Failed(why.to_string()), plan.slots(), Vec::new()),
        Err(e) => return Err(e),
    };
    let inverse = Some(plan.inverse);
    Ok(BatchReport { id, status, items: Vec::new(), warning: None, applied, skipped, inverse })
}

/// Ends a batch that was not carried out to the end; a lost connection is for the caller as well.
fn give_up(notify: &dyn Fn(Update), id: BatchId, e: SessionError) -> Result<(), SessionError> {
    if e.is_loss() {
        finish_batch(notify, failed_report(id, closed()));
        return Err(e);
    }
    finish_batch(notify, failed_report(id, e.to_string()));
    Ok(())
}

fn finish_batch(notify: &dyn Fn(Update), report: BatchReport) {
    notify(Update::Batch(BatchUpdate::Finished(report)));
}

/// Fails the sounds whose pad was not told about them, though their file was copied: they are on no
/// pad. Returns why for the first one; without `why`, the pad itself is missing.
fn fail_untold(
    items: &mut [ItemReport],
    sends: &[SendMeta],
    tree: Option<&Node>,
    why: Option<&str>,
) -> Option<String> {
    let mut first = None;
    for send in sends {
        let Some(item) = items.get_mut(send.item).filter(|item| item.state == ItemState::Done) else {
            continue;
        };
        let ItemOutput::Placed { placed, .. } = &item.output else { continue };
        let pad = tree.and_then(|t| pads::find_pad(t, send.pad_index));
        if pad.is_some_and(|pad| pad.file_path == placed.console_path) {
            continue;
        }
        let why = why
            .map_or_else(|| tr!("there is no pad {pad_index}", pad_index = send.pad_index), str::to_string);
        item.state = ItemState::Failed(why.clone());
        first.get_or_insert(why);
    }
    first
}

fn file_name_of(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or_default().to_string()
}

/// Checks every item against the console state; an item that cannot run gets its reason and the
/// names pads receive.
fn validate(
    tree: &Node,
    volume: VolumeKind,
    items: &[Item],
    referenced: &BTreeSet<String>,
) -> (Vec<Option<String>>, Vec<String>) {
    let mut sends = BTreeSet::new();
    let mut names = vec![String::new(); items.len()];
    let mut reasons = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let in_storage = |p: &str| transfer::volume_file(Path::new("/"), p).is_some();
        let reason = if item.writes() && !volume.writable() {
            Some(tr!("the SD card is only read, never written"))
        } else {
            match item {
                Item::Send(send) => match transfer::check_target(tree, send.pad_index) {
                    Err(e) => Some(e.to_string()),
                    Ok(_) if !sends.insert(send.pad_index) => {
                        Some(tr!("another file of this batch goes to the same pad"))
                    }
                    Ok(_) => {
                        names[i] = transfer::pad_name(send.pad_index, &send.typed_name, &send.source);
                        None
                    }
                },
                Item::Fetch { console_path, .. }
                | Item::FetchTo { console_path, .. }
                | Item::Keep { console_path, .. } => {
                    (!in_storage(console_path)).then(|| tr!("the file is not in the console's pad storage"))
                }
                Item::Place(copy) => (!pads::Grid::of(tree).contains(copy.to_pad))
                    .then(|| tr!("there is no pad {to_pad}", to_pad = copy.to_pad)),
                Item::Delete { console_path } => {
                    transfer::check_deletable(console_path, referenced).err().map(|e| e.to_string())
                }
                Item::CopyOut(copy) => {
                    transfer::volume_relative(Path::new("/"), &copy.source).err().map(|e| e.to_string())
                }
                Item::CopyTree(tree) => {
                    transfer::volume_relative(Path::new("/"), &tree.source).err().map(|e| e.to_string())
                }
                Item::ListDir { relative } => (!relative.is_empty())
                    .then(|| transfer::volume_relative(Path::new("/"), relative).err().map(|e| e.to_string()))
                    .flatten(),
                Item::ListFiles => {
                    (volume != VolumeKind::PadStorage).then(|| tr!("only the pad storage has pad folders"))
                }
            }
        };
        reasons.push(reason);
    }
    (reasons, names)
}

impl Transfers {
    /// `lent` is the state in which the console was found when connecting.
    pub(crate) fn new(marker: TransferMarker, lent: Option<StorageLent>) -> Transfers {
        Transfers { marker: Some(marker), lent, since: Some(SystemTime::now()), ..Transfers::default() }
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.active.is_some()
    }

    /// Follows the transfer mode of the console when OpenStentor has no transfer running, and
    /// tells the interface when its storage starts or stops being lent.
    pub(crate) fn observe<T: Transport>(&mut self, backend: &Backend<T>, notify: &dyn Fn(Update)) {
        if let Some(mode) = backend.tree().and_then(transfer::transfer_mode) {
            if mode == transfer::TRANSFER_OFF {
                self.lent = None;
            } else if self.active.is_none() && self.lent.is_none() {
                self.lent = Some(StorageLent { volume: VolumeKind::of_mode(mode), why: LentWhy::NotOurs });
            }
        }
        if self.lent != self.told || std::mem::take(&mut self.answered) {
            self.told = self.lent.clone();
            notify(Update::StorageLent(self.lent.clone()));
        }
    }

    /// The user agreed to give the console its storage back.
    pub(crate) fn take_storage_back<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        even_if_mounted: bool,
    ) -> Result<(), SessionError> {
        if self.active.is_none() {
            self.answered = true;
            self.give_back(backend, storage, even_if_mounted)?;
        }
        Ok(())
    }

    /// Reads what this computer knows of the lent SD card, unless a copy has the storage.
    pub(crate) fn inspect_card<T: Transport>(
        &self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let lent = backend.tree().and_then(transfer::transfer_mode).and_then(VolumeKind::of_mode);
        let facts = if self.active.is_none() && lent == Some(VolumeKind::SdCard) {
            let mut card = storage(VolumeKind::SdCard, true);
            connection::listening_while(backend, move || card.inspect()).flatten()
        } else {
            None
        };
        notify(Update::CardFacts(facts));
    }

    /// The user asked to eject the SD card: refused while a copy runs.
    pub(crate) fn eject_card<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        if self.active.is_some() {
            notify(Update::CardEjected(Err(tr!(
                "A copy is running. Wait for it to end, then eject the card."
            ))));
            return Ok(());
        }
        self.answered = true;
        match connection::eject_card(backend, self.marker.as_ref(), storage)? {
            Err(why) => notify(Update::CardEjected(Err(why))),
            Ok(None) => {
                self.lent = None;
                notify(Update::CardEjected(Ok(())));
            }
            Ok(Some(lent)) => {
                let why = lent.question();
                self.lent = Some(lent);
                notify(Update::CardEjected(Err(why)));
            }
        }
        Ok(())
    }

    fn give_back<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        even_if_mounted: bool,
    ) -> Result<(), SessionError> {
        self.lent = connection::take_back(backend, self.marker.as_ref(), storage, even_if_mounted)?;
        Ok(())
    }

    fn take_id(&mut self) -> BatchId {
        self.next_id += 1;
        self.next_id
    }

    pub(crate) fn start<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        request: AssignSound,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let index = request.pad_index;
        let kind = TransferKind::Assign;
        if self.active.is_some() {
            return report(
                notify,
                index,
                kind,
                Stage::Failed,
                advised(tr!("another sound file is being sent"), Some(transfer::Advice::WaitForTransfer)),
            );
        }
        let Some(tree) = backend.tree() else {
            return report(notify, index, kind, Stage::Failed, tr!("the console state is not available yet"));
        };
        if let Err(e) = transfer::check_target(tree, index) {
            return report(notify, index, kind, Stage::Failed, e.to_string());
        }
        report(notify, index, kind, Stage::Preparing, "");
        let item = Item::Send(SendItem::new(index, request.source, request.typed_name));
        let id = self.take_id();
        self.launch(backend, BatchRequest::new(id, vec![item]), Some((index, kind)), ctx, storage, notify);
    }

    /// Sends the sound of a sound pad again, rendered at `speed` from the local original, keeping
    /// the loudness step it has. Only `padFilePath` changes on the pad; its name is kept.
    pub(crate) fn apply_speed<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        pad_index: i32,
        speed: Speed,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let kind = TransferKind::Assign;
        let failed = |why: &str| report(notify, pad_index, kind, Stage::Failed, why);
        if self.active.is_some() {
            return failed(&advised(
                tr!("another transfer is running"),
                Some(transfer::Advice::WaitForTransfer),
            ));
        }
        let Some(tree) = backend.tree() else {
            return failed(&tr!("the console state is not available yet"));
        };
        let Some(pad) = pads::find_pad(tree, pad_index) else {
            return failed(&tr!("this pad does not exist"));
        };
        if pad.kind != PadType::Sound || pad.file_path.is_empty() {
            return failed(&tr!("this pad has no sound file"));
        }
        let dir = ctx.convert_dir();
        let Some(local) = audio_cache::find(&dir, pad_index, &pad.file_path) else {
            return failed(&tr!(
                "there is no copy of this sound on this computer: load the waveform from the console first"
            ));
        };
        let loudness = audio_cache::lookup(&dir, pad_index).and_then(|e| e.loudness);
        let item = Item::Send(SendItem {
            pad_index,
            source: local,
            typed_name: pad.name,
            render: Some(RenderSettings { speed, loudness }),
            rerender: true,
        });
        report(notify, pad_index, kind, Stage::Preparing, "");
        let id = self.take_id();
        self.launch(
            backend,
            BatchRequest::new(id, vec![item]),
            Some((pad_index, kind)),
            ctx,
            storage,
            notify,
        );
    }

    /// Copies the sound file of a sound pad into the cache. Only transfer mode is changed on the
    /// console; its storage is only read.
    pub(crate) fn fetch<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        pad_index: i32,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let kind = TransferKind::Fetch;
        let failed = |why: &str| report(notify, pad_index, kind, Stage::Failed, why);
        if self.active.is_some() {
            return failed(&advised(
                tr!("another transfer is running"),
                Some(transfer::Advice::WaitForTransfer),
            ));
        }
        let Some(tree) = backend.tree() else {
            return failed(&tr!("the console state is not available yet"));
        };
        let Some(pad) = pads::find_pad(tree, pad_index) else {
            return failed(&tr!("this pad does not exist"));
        };
        if pad.kind != PadType::Sound || pad.file_path.is_empty() {
            return failed(&tr!("this pad has no sound file"));
        }
        if transfer::volume_file(Path::new("/"), &pad.file_path).is_none() {
            return failed(&tr!("the pad's sound file is not in the console's pad storage"));
        }
        report(notify, pad_index, kind, Stage::Preparing, "");
        let item = Item::Fetch { pad_index, console_path: pad.file_path };
        let id = self.take_id();
        self.launch(
            backend,
            BatchRequest::new(id, vec![item]),
            Some((pad_index, kind)),
            ctx,
            storage,
            notify,
        );
    }

    /// Starts a batch. Items that cannot run are reported as failed; the others run.
    pub(crate) fn run_batch<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        request: BatchRequest,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        self.launch(backend, request, None, ctx, storage, notify);
    }

    fn launch<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        request: BatchRequest,
        legacy: Option<(i32, TransferKind)>,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let BatchRequest { id, volume, items, then, options } = request;
        let fail = |why: &str| {
            if let Some((pad, kind)) = legacy {
                report(notify, pad, kind, Stage::Failed, why);
            }
            finish_batch(notify, failed_report(id, why));
        };
        if self.active.is_some() {
            return fail(&advised(
                tr!("another transfer is running"),
                Some(transfer::Advice::WaitForTransfer),
            ));
        }
        if items.is_empty() {
            return fail(&tr!("there is nothing to do"));
        }
        let Some(tree) = backend.tree() else { return fail(&tr!("the console state is not available yet")) };
        if transfer::transfer_mode(tree).is_some_and(|m| m != transfer::TRANSFER_OFF) {
            return fail(&tr!("the console is already lending its storage to a computer"));
        }
        if recordings::is_recording(tree) {
            return fail(&recording());
        }
        let referenced = pads::referenced_paths(tree);
        let (pre_failed, names) = validate(tree, volume, &items, &referenced);
        let sends: Vec<SendMeta> = items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| match item {
                Item::Send(s) if pre_failed[i].is_none() => {
                    Some(SendMeta { item: i, pad_index: s.pad_index, name: names[i].clone() })
                }
                _ => None,
            })
            .collect();
        let read_only = !volume.writable() || !items.iter().any(Item::writes);
        let cancel = Arc::new(AtomicBool::new(false));
        let (plan, export, save) = match then {
            Then::Nothing => (None, None, None),
            Then::Apply(plan) => (Some(plan), None, None),
            Then::Export(job) => (None, Some(job), None),
            Then::Save(plan) => (None, None, Some(plan)),
        };
        let pad_index = legacy.map(|(p, _)| p).or_else(|| sends.first().map(|s| s.pad_index)).unwrap_or(-1);
        let job = JobContext {
            id,
            items: items.clone(),
            names,
            pre_failed,
            options,
            convert_dir: ctx.convert_dir(),
            cancel: cancel.clone(),
            jobs: ctx.jobs.clone(),
            export,
            save,
        };
        let storage = storage(volume, read_only);
        let handle = thread::spawn(move || run_job(job, storage));
        self.active = Some(ActiveTransfer {
            id,
            pad_index,
            kind: legacy.map_or(TransferKind::Assign, |(_, k)| k),
            legacy: legacy.is_some(),
            volume,
            sends,
            items,
            plan,
            entered: None,
            moved: Instant::now(),
            cancel,
            handle,
            finished_seen: false,
            overdue: false,
        });
    }

    /// Runs a pad operation. When no file has to move, the pad nodes are edited at once and no
    /// transfer mode is entered; otherwise a batch places the files first.
    pub(crate) fn pad_operation<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        id: BatchId,
        operation: PadOperation,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        if let Err(e) = backend.be_sure() {
            return give_up(notify, id, e);
        }
        let Some(tree) = backend.tree() else {
            finish_batch(notify, failed_report(id, tr!("the console state is not available yet")));
            return Ok(());
        };
        let plan = match ops::plan(tree, &operation) {
            Ok(plan) => plan,
            Err(e) => {
                finish_batch(notify, failed_report(id, e.to_string()));
                return Ok(());
            }
        };
        let undoing = matches!(operation, PadOperation::Restore { .. });
        let (plan, kept) =
            if undoing { (plan, Vec::new()) } else { keep_sounds(plan, tree, ctx, self.since) };
        let items: Vec<Item> = plan.file_copies().into_iter().map(Item::Place).chain(kept).collect();
        if items.is_empty() {
            match carried(backend, id, plan) {
                Ok(report) => finish_batch(notify, report),
                Err(e) => return give_up(notify, id, e),
            }
            return Ok(());
        }
        let request = BatchRequest { then: Then::Apply(plan), ..BatchRequest::new(id, items) };
        self.launch(backend, request, None, ctx, storage, notify);
        Ok(())
    }

    /// Exports `scope` to `destination`: sounds the cache holds are used from there, the others are
    /// read from the console in one session, then the file is written off the connection thread.
    #[allow(clippy::too_many_arguments)] // one call site, every argument is a distinct input of the export
    pub(crate) fn export_board<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        id: BatchId,
        scope: Scope,
        destination: PathBuf,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let failed = |why: String| notify(Update::Board(BoardUpdate::Exported { id, result: Err(why) }));
        let Some(tree) = backend.tree() else {
            return failed(tr!("the console state is not available yet"));
        };
        let staging = ctx.home.cache.join(BOARD_DIR).join("export");
        let plan = match board::plan_export(tree, scope, &ctx.convert_dir(), &staging) {
            Ok(p) => p,
            Err(e) => return failed(e.to_string()),
        };
        if plan.pad_count() == 0 {
            return failed(tr!("there is no pad to export"));
        }
        if let Err(e) = std::fs::create_dir_all(&staging) {
            return failed(tr!("cannot create {file}: {error}", file = staging.display(), error = e));
        }
        let items = plan.fetch_items();
        let job = ExportJob { plan, destination };
        if items.is_empty() {
            let jobs = ctx.jobs.clone();
            thread::spawn(move || {
                let result = job.run().map_err(|e| e.to_string());
                let _ = jobs.send(Command::Job(Job(JobMessage::Board(BoardUpdate::Exported { id, result }))));
            });
            return;
        }
        let request = BatchRequest { then: Then::Export(job), ..BatchRequest::new(id, items) };
        self.launch(backend, request, None, ctx, storage, notify);
    }

    /// Saves the sounds of `request` to this computer. The sounds the cache holds are copied at
    /// once; the others are read from the console in one session first, as "Load waveform from
    /// console" does, which is refused while the console records.
    pub(crate) fn save_pad_sounds<T: Transport>(
        &mut self,
        backend: &Backend<T>,
        request: pad_save::Request,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) {
        let id = request.id;
        let failed = |why: String| notify(Update::Board(BoardUpdate::PadsSaved { id, result: Err(why) }));
        let Some(tree) = backend.tree() else {
            return failed(tr!("the console state is not available yet"));
        };
        let plan = match pad_save::plan(tree, &request, &ctx.convert_dir()) {
            Ok(plan) => plan,
            Err(why) => return failed(why),
        };
        let items = plan.fetch_items();
        if items.is_empty() {
            let jobs = ctx.jobs.clone();
            thread::spawn(move || {
                let result = plan.run();
                let _ =
                    jobs.send(Command::Job(Job(JobMessage::Board(BoardUpdate::PadsSaved { id, result }))));
            });
            return;
        }
        let request = BatchRequest { then: Then::Save(plan), ..BatchRequest::new(id, items) };
        self.launch(backend, request, None, ctx, storage, notify);
    }

    /// Reads a board file and reports what importing it would replace.
    pub(crate) fn preview_board<T: Transport>(
        backend: &Backend<T>,
        id: BatchId,
        path: &Path,
        options: &ImportOptions,
        notify: &dyn Fn(Update),
    ) {
        let result = backend
            .tree()
            .ok_or_else(|| tr!("the console state is not available yet"))
            .and_then(|tree| {
                board::read(path).and_then(|b| b.preview(tree, options)).map_err(|e| e.to_string())
            })
            .map(Box::new);
        notify(Update::Board(BoardUpdate::Preview { id, result }));
    }

    /// Imports a board file: the sounds are extracted and checked off the connection thread, then
    /// one session sends them and the pads are replaced.
    pub(crate) fn import_board<T: Transport>(
        backend: &Backend<T>,
        id: BatchId,
        path: PathBuf,
        options: ImportOptions,
        ctx: &Context,
        notify: &dyn Fn(Update),
    ) {
        let Some(tree) = backend.tree().cloned() else {
            return finish_batch(notify, failed_report(id, tr!("the console state is not available yet")));
        };
        let staging = ctx.home.cache.join(BOARD_DIR).join("import");
        let jobs = ctx.jobs.clone();
        thread::spawn(move || {
            let result = board::read(&path)
                .and_then(|b| b.import(&tree, &options, &staging))
                .map(Box::new)
                .map_err(|e| e.to_string());
            let _ = jobs.send(Command::Job(Job(JobMessage::ImportReady { id, result })));
        });
    }

    pub(crate) fn cancel(&self) {
        if let Some(active) = &self.active {
            active.cancel.store(true, Ordering::SeqCst);
        }
    }

    pub(crate) fn handle<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        message: JobMessage,
        ctx: &Context,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        match message {
            JobMessage::Board(update) => {
                notify(Update::Board(update));
                return Ok(());
            }
            JobMessage::ImportReady { id, result } => {
                match result {
                    Err(why) => finish_batch(notify, failed_report(id, why)),
                    Ok(ready) => {
                        let ready = *ready;
                        let Some(tree) = backend.tree() else {
                            let why = "the console state is not available yet";
                            finish_batch(notify, failed_report(id, why));
                            return Ok(());
                        };
                        let (plan, kept) = keep_sounds(ready.plan, tree, ctx, self.since);
                        let mut items = ready.items;
                        items.extend(kept);
                        let request = BatchRequest {
                            then: Then::Apply(plan),
                            options: BatchOptions { reuse_identical: true, ..BatchOptions::default() },
                            ..BatchRequest::new(id, items)
                        };
                        if request.items.is_empty() {
                            self.apply_plan_only(backend, request, notify)?;
                        } else {
                            self.launch(backend, request, None, ctx, storage, notify);
                        }
                    }
                }
                return Ok(());
            }
            _ => {}
        }
        let Some(active) = self.active.as_mut() else {
            if let JobMessage::Enter(reply) = message {
                let _ = reply.send(Err(tr!("the transfer was stopped")));
            }
            return Ok(());
        };
        let (index, kind, id, legacy) = (active.pad_index, active.kind, active.id, active.legacy);
        active.moved = Instant::now();
        match message {
            JobMessage::Stage(stage) => {
                if legacy {
                    report(notify, index, kind, stage, "");
                }
                notify(Update::Batch(BatchUpdate::Stage { id, stage }));
            }
            JobMessage::Item { index: item, state } => {
                notify(Update::Batch(BatchUpdate::Item {
                    id,
                    index: item,
                    total: active.items.len(),
                    state,
                }));
            }
            JobMessage::Progress { index: item, done, total } => {
                notify(Update::Batch(BatchUpdate::Progress { id, index: item, done, total }));
            }
            JobMessage::Enter(reply) => {
                let changes = active.plan.is_some() || active.items.iter().any(Item::writes);
                if changes && let Err(e) = backend.be_sure() {
                    let _ = reply.send(Err(e.to_string()));
                    return if e.is_loss() { Err(e) } else { Ok(()) };
                }
                let referenced = backend.tree().map(|t| Arc::new(pads::referenced_paths(t)));
                let writes = backend
                    .tree()
                    .ok_or_else(|| tr!("the console state is not available"))
                    .and_then(|t| if recordings::is_recording(t) { Err(recording()) } else { Ok(t) })
                    .and_then(|t| {
                        if active.sends.is_empty() {
                            transfer::enter_volume_writes(t, active.volume)
                        } else {
                            let sounds: Vec<(i32, String)> =
                                active.sends.iter().map(|s| (s.pad_index, s.name.clone())).collect();
                            transfer::enter_batch_writes(t, &sounds)
                        }
                        .map_err(|e| e.to_string())
                    });
                match (writes, referenced) {
                    (Ok(writes), Some(referenced)) => {
                        active.entered = Some(Instant::now());
                        if let Some(marker) = &self.marker {
                            marker.set();
                        }
                        let sent = send_all(backend, writes);
                        let _ = reply.send(sent.as_ref().map(|_| referenced).map_err(ToString::to_string));
                        sent?;
                    }
                    (Err(e), _) => {
                        let _ = reply.send(Err(e));
                    }
                    (Ok(_), None) => {
                        let _ = reply.send(Err(tr!("the console state is not available")));
                    }
                }
            }
            JobMessage::Finish(outcome) => {
                let Some(active) = self.active.take() else { return Ok(()) };
                if let Err(e) = self.finish(backend, active, outcome, storage, notify) {
                    if legacy {
                        report(notify, index, kind, Stage::Failed, closed());
                    }
                    return give_up(notify, id, e);
                }
            }
            JobMessage::Board(_) | JobMessage::ImportReady { .. } => {}
        }
        Ok(())
    }

    fn apply_plan_only<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        request: BatchRequest,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        let Then::Apply(plan) = request.then else { return Ok(()) };
        if let Err(e) = backend.be_sure() {
            return give_up(notify, request.id, e);
        }
        match carried(backend, request.id, plan) {
            Ok(report) => finish_batch(notify, report),
            Err(e) => return give_up(notify, request.id, e),
        }
        Ok(())
    }

    fn finish<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        active: ActiveTransfer,
        outcome: Outcome,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        let Outcome { mut status, mut items, mut warning } = outcome;
        if active.overdue && status == BatchStatus::Cancelled {
            status = BatchStatus::Failed(tr!("the transfer stopped moving"));
        }
        let (mut applied, mut skipped, mut inverse) = (Vec::new(), Vec::new(), None);
        let sure = match backend.be_sure() {
            Err(e) if e.is_loss() => return Err(e),
            sure => sure,
        };
        if let (Err(why), true) = (&sure, active.entered.is_some()) {
            if !active.sends.is_empty() || active.plan.is_some() {
                status = BatchStatus::Failed(why.to_string());
            }
            fail_untold(&mut items, &active.sends, backend.tree(), Some(&why.to_string()));
            self.give_back(backend, storage, false)?;
        } else if active.entered.is_some()
            && let Some(tree) = backend.tree()
        {
            let mut changes = Vec::new();
            for send in &active.sends {
                let Some(ItemReport { state: ItemState::Done, output: ItemOutput::Placed { placed, .. } }) =
                    items.get(send.item)
                else {
                    continue;
                };
                if let Some(pad) = pads::find_pad(tree, send.pad_index) {
                    if pad.file_path != placed.console_path {
                        changes.push(pads::file_path_write(&pad, &placed.console_path));
                    }
                    if pad.name != send.name {
                        changes.push(pads::rename_write(&pad, &send.name));
                    }
                }
            }
            let refused = match send_all(backend, changes) {
                Err(SessionError::Refused(why)) => Some(why.to_string()),
                sent => sent.map(|()| None)?,
            };
            let untold = fail_untold(&mut items, &active.sends, backend.tree(), refused.as_deref());
            if let Some(why) = refused.or(untold) {
                status = BatchStatus::Failed(why);
            }
            let copied = |(item, report): (&Item, &ItemReport)| match (item, &report.output) {
                (Item::Keep { console_path, .. }, ItemOutput::Copied { path, .. }) => {
                    Some((console_path.clone(), path.clone()))
                }
                _ => None,
            };
            let kept: BTreeMap<String, PathBuf> =
                active.items.iter().zip(&items).filter_map(copied).collect();
            let lost =
                active.items.iter().zip(&items).any(|(item, report)| {
                    matches!(item, Item::Keep { .. }) && report.state != ItemState::Done
                });
            if let Some(plan) = active.plan.clone().map(|plan| plan.keeping(&kept))
                && status != BatchStatus::Cancelled
                && !lost
            {
                let placed: BTreeMap<FileCopy, String> = active
                    .items
                    .iter()
                    .zip(&items)
                    .filter_map(|(item, report)| match (item, &report.output) {
                        (Item::Place(copy), ItemOutput::Placed { placed, .. }) => {
                            Some((copy.clone(), placed.console_path.clone()))
                        }
                        _ => None,
                    })
                    .collect();
                match carry_out(backend, &plan, &placed) {
                    Ok(Ok(writes)) => {
                        applied = writes.applied;
                        skipped = writes.skipped;
                        inverse = Some(plan.inverse.clone());
                    }
                    Ok(Err(why)) => warning = Some(why),
                    Err(SessionError::Refused(why)) => {
                        status = BatchStatus::Failed(why.to_string());
                        applied = plan.slots();
                        inverse = Some(plan.inverse.clone());
                    }
                    Err(e) => return Err(e),
                }
            }
            self.give_back(backend, storage, false)?;
        }
        if let (Some(lent), true) = (&self.lent, active.entered.is_some()) {
            warning = Some(lent.question());
        }
        if active.legacy {
            let (index, kind) = (active.pad_index, active.kind);
            match &status {
                BatchStatus::Done => {
                    report(notify, index, kind, Stage::Done, warning.clone().unwrap_or_default())
                }
                BatchStatus::Failed(e) => report(notify, index, kind, Stage::Failed, e.clone()),
                BatchStatus::Cancelled => report(notify, index, kind, Stage::Cancelled, ""),
            }
        }
        finish_batch(
            notify,
            BatchReport { id: active.id, status, items, warning, applied, skipped, inverse },
        );
        Ok(())
    }

    /// Cleans up after a transfer thread that died, and cancels a transfer that no longer moves. A
    /// long copy that goes on is left alone, however long it takes. A transfer that does not end
    /// after it was cancelled keeps the storage: nothing is taken back while it may be writing.
    pub(crate) fn watch<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
    ) -> Result<(), SessionError> {
        let Some(active) = self.active.as_mut() else { return Ok(()) };
        if active.handle.is_finished() && std::mem::replace(&mut active.finished_seen, true) {
            return self.abort_with(backend, storage, notify, "the transfer stopped unexpectedly");
        }
        let lasted = active.entered.map_or(Duration::ZERO, |_| active.moved.elapsed());
        if lasted >= MAX_TRANSFER {
            active.overdue = true;
            active.cancel.store(true, Ordering::SeqCst);
        }
        if lasted >= MAX_TRANSFER + CANCEL_GRACE && self.lent.is_none() {
            self.lent = Some(StorageLent { volume: Some(active.volume), why: LentWhy::StillWriting });
        }
        Ok(())
    }

    /// Stops the transfer, waits at most `patience` for its thread to end, then gives the console
    /// its storage back. When the thread does not end in time the console is left as it is, with
    /// the marker on disk: the next connection takes care of it.
    pub(crate) fn abort<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        patience: Duration,
    ) -> Result<(), SessionError> {
        let Some(active) = self.active.take() else { return Ok(()) };
        active.cancel.store(true, Ordering::SeqCst);
        let deadline = Instant::now() + patience;
        while !active.handle.is_finished() && Instant::now() < deadline {
            connection::listen(backend);
        }
        if active.entered.is_none() {
            return Ok(());
        }
        if !active.handle.is_finished() {
            self.lent = Some(StorageLent { volume: Some(active.volume), why: LentWhy::StillWriting });
            return Ok(());
        }
        self.give_back(backend, storage, false)
    }

    /// [`Transfers::abort`], then tells the interface the transfer failed for `detail`.
    pub(crate) fn abort_with<T: Transport>(
        &mut self,
        backend: &mut Backend<T>,
        storage: StorageFactory,
        notify: &dyn Fn(Update),
        detail: &str,
    ) -> Result<(), SessionError> {
        let Some(active) = self.active.as_ref() else { return Ok(()) };
        let (index, kind, id, legacy) = (active.pad_index, active.kind, active.id, active.legacy);
        let stopped = self.abort(backend, storage, ABORT_WAIT);
        if legacy {
            report(notify, index, kind, Stage::Failed, detail);
        }
        finish_batch(notify, failed_report(id, detail));
        stopped
    }
}

struct JobContext {
    id: BatchId,
    items: Vec<Item>,
    names: Vec<String>,
    pre_failed: Vec<Option<String>>,
    options: BatchOptions,
    convert_dir: PathBuf,
    cancel: Arc<AtomicBool>,
    jobs: Sender<Command>,
    export: Option<ExportJob>,
    save: Option<pad_save::Plan>,
}

/// Sends the outcome exactly once, also when the transfer thread unwinds.
struct Finisher {
    jobs: Sender<Command>,
    sent: bool,
}

impl Finisher {
    fn finish(&mut self, outcome: Outcome) {
        self.sent = true;
        let _ = self.jobs.send(Command::Job(Job(JobMessage::Finish(outcome))));
    }
}

impl Drop for Finisher {
    fn drop(&mut self) {
        if !self.sent {
            self.finish(Outcome {
                status: BatchStatus::Failed(tr!("the transfer stopped unexpectedly")),
                items: Vec::new(),
                warning: None,
            });
        }
    }
}

fn run_job(mut job: JobContext, mut storage: Box<dyn Storage>) {
    let mut finisher = Finisher { jobs: job.jobs.clone(), sent: false };
    let outcome = run_batch(&job, storage.as_mut());
    let done = outcome.status == BatchStatus::Done;
    finisher.finish(outcome);
    if let Some(export) = job.export.take() {
        let result = if done {
            export.run().map_err(|e| e.to_string())
        } else {
            Err(tr!("the sounds could not all be read from the console"))
        };
        let _ =
            job.jobs.send(Command::Job(Job(JobMessage::Board(BoardUpdate::Exported { id: job.id, result }))));
    }
    if let Some(save) = job.save.take()
        && done
    {
        let result = save.run();
        let _ = job
            .jobs
            .send(Command::Job(Job(JobMessage::Board(BoardUpdate::PadsSaved { id: job.id, result }))));
    }
}

/// The local file to send and what to record about it once sent.
struct Prepared {
    file: PathBuf,
    source_name: String,
    rendering: Option<audio_cache::Rendering>,
    loudness: Option<Loudness>,
}

fn prepare(job: &JobContext, send: &SendItem) -> Result<Prepared, transfer::Error> {
    let from_render = |r: audio_cache::SpeedRender| Prepared {
        file: r.audio,
        source_name: r.source_name,
        rendering: Some(r.rendering),
        loudness: r.loudness,
    };
    match (send.rerender, send.render) {
        (true, Some(settings)) => {
            audio_cache::render_settings(&job.convert_dir, send.pad_index, settings).map(from_render)
        }
        (_, Some(settings)) => {
            audio_cache::render_new(&job.convert_dir, send.pad_index, &send.source, settings).map(from_render)
        }
        (_, None) => Ok(Prepared {
            file: transfer::prepare_audio(&send.source, &job.convert_dir, send.pad_index)?,
            source_name: send
                .source
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            rendering: None,
            loudness: None,
        }),
    }
}

/// What a copy read from the console keeps of the previous entry: its original sound, while the
/// pad still plays the same file.
fn kept_rendering(dir: &Path, pad_index: i32, console_path: &str) -> Option<audio_cache::Rendering> {
    audio_cache::lookup(dir, pad_index)
        .filter(|e| e.file_path == console_path)
        .and_then(|e| e.rendering)
        .filter(|r| r.original.is_file())
}

struct Run<'a> {
    job: &'a JobContext,
    reports: Vec<ItemReport>,
}

impl Run<'_> {
    fn post(&self, message: JobMessage) {
        let _ = self.job.jobs.send(Command::Job(Job(message)));
    }

    fn stage(&self, stage: Stage) {
        self.post(JobMessage::Stage(stage));
    }

    fn set(&mut self, index: usize, state: ItemState) {
        self.reports[index].state = state.clone();
        self.post(JobMessage::Item { index, state });
    }

    fn cancelled(&self) -> bool {
        self.job.cancel.load(Ordering::SeqCst)
    }

    fn pending(&self) -> Vec<usize> {
        (0..self.reports.len()).filter(|&i| self.reports[i].state == ItemState::Pending).collect()
    }

    fn fail_pending(&mut self, why: &str) {
        for i in self.pending() {
            self.set(i, ItemState::Failed(why.to_string()));
        }
    }

    fn cancel_pending(&mut self) {
        for i in self.pending() {
            self.set(i, ItemState::Cancelled);
        }
    }

    fn outcome(self, warning: Option<String>) -> Outcome {
        let total = self.reports.len();
        let failed: Vec<&str> = self
            .reports
            .iter()
            .filter_map(|r| match &r.state {
                ItemState::Failed(why) => Some(why.as_str()),
                _ => None,
            })
            .collect();
        let status = if self.reports.iter().any(|r| r.state == ItemState::Cancelled) {
            BatchStatus::Cancelled
        } else if failed.is_empty() {
            BatchStatus::Done
        } else if total == 1 {
            BatchStatus::Failed(failed[0].to_string())
        } else {
            BatchStatus::Failed(tr!(
                "{count} of {total} operations failed: {value}",
                count = failed.len(),
                total = total,
                value = failed[0]
            ))
        };
        Outcome { status, items: self.reports, warning }
    }
}

fn console_source(root: &Path, source: &FileSource) -> Option<PathBuf> {
    match source {
        FileSource::Console(path) => transfer::volume_file(root, path),
        FileSource::Local(path) => Some(path.clone()),
    }
}

fn run_batch(job: &JobContext, storage: &mut dyn Storage) -> Outcome {
    let n = job.items.len();
    let mut run = Run { job, reports: vec![ItemReport::pending(); n] };
    for (i, why) in job.pre_failed.iter().enumerate() {
        if let Some(why) = why {
            run.set(i, ItemState::Failed(why.clone()));
        }
    }
    run.stage(Stage::Preparing);
    let mut prepared: Vec<Option<Prepared>> = (0..n).map(|_| None).collect();
    for i in run.pending() {
        if run.cancelled() {
            break;
        }
        if let Item::Send(send) = &job.items[i] {
            run.set(i, ItemState::Preparing);
            match prepare(job, send) {
                Ok(p) => {
                    prepared[i] = Some(p);
                    run.reports[i].state = ItemState::Pending;
                }
                Err(transfer::Error::Cancelled) => run.set(i, ItemState::Cancelled),
                Err(e) => run.set(i, ItemState::Failed(failure_text(&e))),
            }
        }
    }
    if run.cancelled() {
        run.cancel_pending();
        return run.outcome(None);
    }
    if run.pending().is_empty() {
        return run.outcome(None);
    }

    let cancel = job.cancel.clone();
    let cancelled = move || cancel.load(Ordering::SeqCst);
    run.stage(Stage::Entering);
    let (reply, entered) = mpsc::channel();
    run.post(JobMessage::Enter(reply));
    let deadline = Instant::now() + ENTER_TIMEOUT;
    let referenced = loop {
        match entered.recv_timeout(Duration::from_millis(100)) {
            Ok(Ok(referenced)) => break referenced,
            Ok(Err(e)) => {
                run.fail_pending(&e);
                return run.outcome(None);
            }
            Err(mpsc::RecvTimeoutError::Timeout) if run.cancelled() => {
                run.cancel_pending();
                return run.outcome(None);
            }
            Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() < deadline => {}
            Err(_) => {
                run.fail_pending(&tr!("the console did not answer"));
                return run.outcome(None);
            }
        }
    };
    run.stage(Stage::Waiting);
    let volume = match storage.attach(ATTACH_TIMEOUT, &cancelled) {
        Ok(volume) => volume,
        Err(e) => {
            run.stage(Stage::Leaving);
            let _ = storage.detach();
            match e {
                transfer::Error::Cancelled => run.cancel_pending(),
                e => run.fail_pending(&failure_text(&e)),
            }
            return run.outcome(None);
        }
    };

    let mut warning: Option<String> = None;
    run.stage(Stage::Copying);
    let mut verify_sources: Vec<Option<PathBuf>> = (0..n).map(|_| None).collect();

    let (free, needed) = match volume.root() {
        Ok(root) => ((job.options.free_space)(root), needed_bytes(job, root, &run, &prepared)),
        Err(_) => (None, 0),
    };
    match free {
        Some(free) if needed > 0 && needed.saturating_add(FREE_SPACE_MARGIN) > free => {
            let why = failure_text(&transfer::Error::NoSpace { needed, free });
            for i in run.pending() {
                if matches!(job.items[i], Item::Send(_) | Item::Place(_)) {
                    run.set(i, ItemState::Failed(why.clone()));
                }
            }
        }
        None if needed > 0 => warning = Some(tr!("the free space of the console's storage is unknown")),
        _ => {}
    }

    for i in run.pending() {
        if run.cancelled() {
            run.cancel_pending();
            break;
        }
        run.set(i, ItemState::Copying);
        let result = execute(&mut run, i, &volume, &referenced, &mut prepared, &mut verify_sources);
        match result {
            Ok(output) => {
                run.reports[i].output = output;
                run.set(i, ItemState::Done);
            }
            Err(transfer::Error::Cancelled) => run.set(i, ItemState::Cancelled),
            Err(e) => run.set(i, ItemState::Failed(failure_text(&e))),
        }
    }

    if job.options.verify != Verify::None && verify_sources.iter().any(Option::is_some) {
        verify_written(&mut run, storage, volume, &verify_sources, &mut warning);
    }
    let indexing = record_local_copies(&mut run, &prepared);
    run.stage(Stage::Leaving);
    // A failure here is not the last word: `Transfers::give_back` tries again and asks the user.
    let _ = storage.detach();
    let warning = warning.or(indexing);
    run.outcome(warning)
}

fn needed_bytes(job: &JobContext, root: &Path, run: &Run, prepared: &[Option<Prepared>]) -> u64 {
    let mut total = 0u64;
    for i in run.pending() {
        let (file, pad, reuse) = match &job.items[i] {
            Item::Send(send) => match &prepared[i] {
                Some(p) => (p.file.clone(), send.pad_index, job.options.reuse_identical),
                None => continue,
            },
            Item::Place(copy) => match console_source(root, &copy.source) {
                Some(f) => (f, copy.to_pad, true),
                None => continue,
            },
            _ => continue,
        };
        let Ok(meta) = std::fs::metadata(&file) else { continue };
        if reuse && matches!(transfer::identical_file(root, pad, &file), Ok(Some(_))) {
            continue;
        }
        total = total.saturating_add(meta.len());
    }
    total
}

fn execute(
    run: &mut Run,
    i: usize,
    volume: &Volume,
    referenced: &BTreeSet<String>,
    prepared: &mut [Option<Prepared>],
    verify_sources: &mut [Option<PathBuf>],
) -> Result<ItemOutput, transfer::Error> {
    let job = run.job;
    let root = volume.root()?;
    let cancel = job.cancel.clone();
    let cancelled = move || cancel.load(Ordering::SeqCst);
    let mut last = Instant::now() - PROGRESS_EVERY;
    let jobs = job.jobs.clone();
    let mut progress = |done: u64, total: u64| {
        if done >= total || last.elapsed() >= PROGRESS_EVERY {
            last = Instant::now();
            let _ = jobs.send(Command::Job(Job(JobMessage::Progress { index: i, done, total })));
        }
    };
    match &job.items[i] {
        Item::Send(send) => {
            let p = prepared[i].as_ref().ok_or(transfer::Error::Cancelled)?;
            let (placed, reused) = transfer::place_file(
                root,
                send.pad_index,
                &p.file,
                &job.names[i],
                job.options.reuse_identical,
            )?;
            volume.root()?;
            if !reused {
                verify_sources[i] = Some(p.file.clone());
            }
            Ok(ItemOutput::Placed { placed, reused })
        }
        Item::Place(copy) => {
            let source = console_source(root, &copy.source).filter(|p| p.is_file()).ok_or_else(|| {
                transfer::Error::Io(advised(
                    tr!("the file to copy was not found"),
                    Some(transfer::Advice::FileMoved),
                ))
            })?;
            let stem = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let (placed, reused) = transfer::place_file(root, copy.to_pad, &source, &stem, true)?;
            volume.root()?;
            if !reused {
                verify_sources[i] = Some(source);
            }
            Ok(ItemOutput::Placed { placed, reused })
        }
        Item::Fetch { pad_index, console_path } => {
            audio_cache::copy_from_volume(root, console_path, &job.convert_dir, *pad_index)
                .map(ItemOutput::Local)
        }
        Item::FetchTo { console_path, destination } => {
            let source = transfer::volume_file(root, console_path).ok_or_else(|| {
                transfer::Error::InvalidPad(tr!(
                    "{console_path} is not in the pad storage",
                    console_path = console_path
                ))
            })?;
            let copied = transfer::copy_out(&source, destination, false, None, &cancelled, &mut progress)?;
            Ok(ItemOutput::Copied { path: destination.clone(), copied })
        }
        Item::Keep { console_path, destination } => {
            let source = transfer::volume_file(root, console_path).filter(|p| p.is_file());
            let Some(source) = source else { return volume.root().map(|_| ItemOutput::None) };
            let copied = transfer::copy_out(&source, destination, false, None, &cancelled, &mut progress)?;
            volume.root()?;
            Ok(ItemOutput::Copied { path: destination.clone(), copied })
        }
        Item::CopyOut(copy) => {
            let source = transfer::volume_relative(root, &copy.source)?;
            let copied = transfer::copy_out(
                &source,
                &copy.destination,
                copy.resume,
                copy.expected_sha256.as_deref(),
                &cancelled,
                &mut progress,
            )?;
            Ok(ItemOutput::Copied { path: copy.destination.clone(), copied })
        }
        Item::Delete { console_path } => {
            transfer::delete_volume_file(root, console_path, referenced).map(ItemOutput::Deleted)
        }
        Item::ListFiles => {
            let files = transfer::list_volume_files(root)?;
            let unused = transfer::unused_files(&files, referenced);
            Ok(ItemOutput::Listing { files, unused })
        }
        Item::ListDir { relative } => transfer::list_dir(root, relative).map(ItemOutput::Dir),
        Item::CopyTree(tree) => copy_tree(volume, tree, &cancelled, &mut progress).map(ItemOutput::Tree),
    }
}

/// Copies the files of `tree.source` one after the other; `progress` counts the bytes of all of
/// them together. A file that is already there with the same content is kept as it is; one with
/// the same name and other content stops the copy so that nothing is overwritten.
fn copy_tree(
    volume: &Volume,
    tree: &CopyTree,
    cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<Vec<TreeCopy>, transfer::Error> {
    let files = transfer::walk_files(volume.root()?, &tree.source)?;
    if files.is_empty() {
        return Err(transfer::Error::Io(tr!("{source} holds no file", source = tree.source)));
    }
    let total: u64 = files.iter().map(|f| f.size).sum();
    let present: u64 = files
        .iter()
        .filter(|f| std::fs::metadata(tree.destination.join(&f.relative)).is_ok_and(|m| m.len() == f.size))
        .map(|f| f.size)
        .sum();
    let existing = tree.destination.ancestors().find(|d| d.is_dir()).unwrap_or(Path::new("/"));
    if let Some(free) = transfer::free_space(existing) {
        let needed = total.saturating_sub(present);
        if needed.saturating_add(FREE_SPACE_MARGIN) > free {
            return Err(transfer::Error::NoSpace { needed, free });
        }
    }
    let mut out = Vec::with_capacity(files.len());
    let mut base = 0u64;
    progress(0, total);
    for file in files {
        let source =
            transfer::volume_relative(volume.root()?, &format!("{}/{}", tree.source, file.relative))?;
        let target = tree.destination.join(&file.relative);
        let kept = target.is_file() && std::fs::metadata(&target).is_ok_and(|m| m.len() == file.size);
        let copied = if kept {
            let hash = |p: &Path| {
                transfer::sha256_hex(p).map_err(|e| {
                    transfer::Error::Io(advised(
                        tr!("cannot read {file}: {error}", file = p.display(), error = e),
                        Some(transfer::Advice::FileMoved),
                    ))
                })
            };
            let (theirs, ours) = (hash(&source)?, hash(&target)?);
            if theirs != ours {
                return Err(transfer::Error::Verify(tr!(
                    "{file} already exists with other content: choose another folder",
                    file = target.display()
                )));
            }
            progress(base + file.size, total);
            Copied { size: file.size, sha256: ours, resumed_from: file.size }
        } else if target.exists() {
            return Err(transfer::Error::Refused(tr!(
                "{file} already exists and is not the same file: choose another folder",
                file = target.display()
            )));
        } else {
            let offset = base;
            let mut inner = |done: u64, _: u64| progress(offset + done, total);
            transfer::copy_out(&source, &target, tree.resume, None, cancelled, &mut inner)?
        };
        base += file.size;
        out.push(TreeCopy { relative: file.relative, path: target, copied, kept });
    }
    progress(total, total);
    Ok(out)
}

/// Reads back every file written during the batch: sizes and hashes against their sources. A file
/// that does not match is deleted again (it is one this batch just wrote) and its item fails.
fn verify_written(
    run: &mut Run,
    storage: &mut dyn Storage,
    volume: Volume,
    sources: &[Option<PathBuf>],
    warning: &mut Option<String>,
) {
    let job = run.job;
    let mut volume = volume;
    if job.options.verify == Verify::Remount {
        let again = storage.detach().and_then(|_| {
            let cancel = job.cancel.clone();
            storage.attach(ATTACH_TIMEOUT, &move || cancel.load(Ordering::SeqCst))
        });
        match again {
            Ok(again) => volume = again,
            Err(e) => {
                let why = advised(
                    tr!("could not be verified: {error}", error = e),
                    Some(transfer::Advice::SendAgain),
                );
                for (i, source) in sources.iter().enumerate() {
                    if source.is_some() && run.reports[i].state == ItemState::Done {
                        run.set(i, ItemState::Failed(why.clone()));
                    }
                }
                *warning = Some(tr!("the files written could not be read back: {error}", error = e));
                return;
            }
        }
    }
    for (i, source) in sources.iter().enumerate() {
        let (Some(source), ItemOutput::Placed { placed, .. }) = (source, run.reports[i].output.clone())
        else {
            continue;
        };
        if run.reports[i].state != ItemState::Done {
            continue;
        }
        run.set(i, ItemState::Verifying);
        let result = volume.root().and_then(|root| {
            let target = transfer::volume_file(root, &placed.console_path)
                .ok_or_else(|| transfer::Error::Verify(tr!("the written file has no path")))?;
            transfer::verify_copy(source, &target)
        });
        match result {
            Ok(()) => run.set(i, ItemState::Done),
            Err(e) => {
                if let Ok(root) = volume.root() {
                    let _ = transfer::discard_own_file(root, &placed);
                }
                run.set(i, ItemState::Failed(failure_text(&e)));
            }
        }
    }
}

fn record_local_copies(run: &mut Run, prepared: &[Option<Prepared>]) -> Option<String> {
    let job = run.job;
    let mut warning = None;
    for i in 0..run.reports.len() {
        if run.reports[i].state != ItemState::Done {
            continue;
        }
        let recorded = match (&job.items[i], &run.reports[i].output, &prepared[i]) {
            (Item::Send(send), ItemOutput::Placed { placed, .. }, Some(p)) => {
                Some(audio_cache::record_pipeline(
                    &job.convert_dir,
                    send.pad_index,
                    &p.file,
                    &p.source_name,
                    &placed.console_path,
                    p.rendering.as_ref(),
                    p.loudness,
                ))
            }
            (Item::Fetch { pad_index, console_path }, ItemOutput::Local(local), _) => {
                Some(audio_cache::record_rendered(
                    &job.convert_dir,
                    *pad_index,
                    local,
                    &file_name_of(console_path),
                    console_path,
                    kept_rendering(&job.convert_dir, *pad_index, console_path).as_ref(),
                ))
            }
            _ => None,
        };
        if let Some(Err(e)) = recorded {
            warning = Some(tr!("the local copy of the sound could not be indexed: {error}", error = e));
        }
    }
    warning
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backups::Vault;
    use crate::board::{BoardUpdate, ImportOptions, Scope};
    use crate::consoles::Home;
    use crate::worker::CONNECT_TIMEOUT;
    use openstentor_device::pads::ops::{FileCopy, FileSource, PadOperation};
    use openstentor_device::simulator::Quirks;
    use openstentor_device::{SimulatedConsole, SimulatedVolume};
    use std::sync::Mutex;
    use std::sync::mpsc::Receiver;

    /// The folders of a console whose shows and cache are in these folders.
    fn home(shows: &Path, cache: &Path) -> Home {
        Home {
            shows: shows.into(),
            vault: Vault::below(shows),
            config: cache.join("config"),
            cache: cache.into(),
            state: cache.join("state"),
        }
    }

    /// A volume that never appears.
    struct Missing;

    impl Storage for Missing {
        fn attach(
            &mut self,
            timeout: Duration,
            cancelled: &dyn Fn() -> bool,
        ) -> Result<Volume, transfer::Error> {
            let deadline = Instant::now() + timeout;
            while Instant::now() < deadline {
                if cancelled() {
                    return Err(transfer::Error::Cancelled);
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(transfer::Error::VolumeNotFound)
        }

        fn detach(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }

        fn release(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }
    }

    struct Bench {
        backend: Backend<SimulatedConsole>,
        rx: Receiver<Command>,
        ctx: Context,
        transfers: Transfers,
        updates: Arc<Mutex<Vec<TransferUpdate>>>,
        _dir: tempfile::TempDir,
    }

    impl Bench {
        fn new() -> Bench {
            let dir = tempfile::tempdir().expect("temp dir");
            let backend =
                Backend::connect(SimulatedConsole::realistic(), None, CONNECT_TIMEOUT).expect("connect");
            let (jobs, rx) = mpsc::channel();
            let ctx = Context { home: home(dir.path(), dir.path()), jobs, names: Default::default() };
            Bench { backend, rx, ctx, transfers: Transfers::default(), updates: Arc::default(), _dir: dir }
        }

        fn notify(&self) -> impl Fn(Update) + use<> {
            let updates = self.updates.clone();
            move |u| {
                if let Update::Transfer(t) = u
                    && let Ok(mut list) = updates.lock()
                {
                    list.push(t);
                }
            }
        }

        fn start(&mut self, source: PathBuf) {
            let index = pads_free(&self.backend);
            let notify = self.notify();
            let request = AssignSound { pad_index: index, source, typed_name: String::new() };
            self.transfers.start(&self.backend, request, &self.ctx, &|_, _| Box::new(Missing), &notify);
        }

        /// Handles job messages until `until` holds.
        fn run_until(&mut self, until: impl Fn(&Bench) -> bool) {
            let notify = self.notify();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !until(self) {
                assert!(Instant::now() < deadline, "timed out");
                if let Ok(Command::Job(Job(message))) = self.rx.recv_timeout(Duration::from_millis(20)) {
                    self.transfers
                        .handle(&mut self.backend, message, &self.ctx, &|_, _| Box::new(Missing), &notify)
                        .expect("handle");
                }
            }
        }

        fn mode(&self) -> Option<i32> {
            self.backend.tree().and_then(transfer::transfer_mode)
        }

        fn last(&self) -> Option<Stage> {
            self.updates.lock().ok().and_then(|l| l.last().map(|t| t.stage))
        }
    }

    fn pads_free(backend: &Backend<SimulatedConsole>) -> i32 {
        let tree = backend.tree().expect("tree");
        (0..64).find(|i| openstentor_device::pads::find_pad(tree, *i).is_none()).expect("an empty slot")
    }

    fn sound_file(bench: &Bench) -> PathBuf {
        let path = bench.ctx.home.cache.join("a.wav");
        let mut bytes = transfer::wav_header(6).to_vec();
        bytes.extend_from_slice(&[0; 6]);
        std::fs::write(&path, bytes).expect("write");
        path
    }

    #[test]
    fn a_cancelled_transfer_leaves_transfer_mode() {
        let mut bench = Bench::new();
        let source = sound_file(&bench);
        bench.start(source);
        bench.run_until(|b| b.mode() == Some(transfer::TRANSFER_ON));
        bench.transfers.cancel();
        bench.run_until(|b| b.last() == Some(Stage::Cancelled));
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
        assert!(bench.transfers.active.is_none());
    }

    #[test]
    fn stopping_during_a_transfer_leaves_transfer_mode() {
        let mut bench = Bench::new();
        let source = sound_file(&bench);
        bench.start(source);
        bench.run_until(|b| b.mode() == Some(transfer::TRANSFER_ON));
        let missing = |_: VolumeKind, _: bool| -> Box<dyn Storage> { Box::new(Missing) };
        bench.transfers.abort(&mut bench.backend, &missing, ABORT_WAIT).expect("abort");
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
        let notify = bench.notify();
        while let Ok(Command::Job(Job(message))) = bench.rx.recv_timeout(Duration::from_millis(200)) {
            bench
                .transfers
                .handle(&mut bench.backend, message, &bench.ctx, &|_, _| Box::new(Missing), &notify)
                .expect("handle");
        }
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn a_second_transfer_is_refused_while_one_runs() {
        let mut bench = Bench::new();
        let source = sound_file(&bench);
        bench.start(source.clone());
        bench.start(source);
        assert_eq!(bench.last(), Some(Stage::Failed));
        bench.transfers.cancel();
        bench.run_until(|b| b.transfers.active.is_none());
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
    }

    fn console_wav(path: &std::path::Path, frames: usize) {
        let mut bytes = transfer::wav_header((frames * 6) as u32).to_vec();
        for i in 0..frames {
            let b = (((i as f64 * 0.03).sin() * 2_000_000.0) as i32).to_le_bytes();
            bytes.extend_from_slice(&[b[0], b[1], b[2], b[0], b[1], b[2]]);
        }
        std::fs::write(path, bytes).expect("write");
    }

    fn frames(path: &std::path::Path) -> u64 {
        openstentor_device::audio::info(path).expect("info").frames()
    }

    #[test]
    fn a_new_speed_goes_to_the_same_pad_and_keeps_its_settings() {
        let dir = tempfile::tempdir().expect("temp dir");
        let volume = SimulatedVolume::new(dir.path().join("volume")).expect("volume");
        let console = SimulatedConsole::realistic().with_volume(volume.clone());
        let backend = Backend::connect(console, None, CONNECT_TIMEOUT).expect("connect");
        let (jobs, rx) = mpsc::channel();
        let cache = dir.path().join("cache");
        let ctx = Context { home: home(dir.path(), &cache), jobs, names: Default::default() };
        let mut bench =
            Bench { backend, rx, ctx, transfers: Transfers::default(), updates: Arc::default(), _dir: dir };
        let tree = bench.backend.tree().expect("tree");
        let before = openstentor_device::pads::pads(tree)
            .into_iter()
            .find(|p| p.kind == openstentor_device::pads::PadType::Sound && !p.file_path.is_empty())
            .expect("a sound pad");
        let index = before.index;
        let convert = bench.ctx.convert_dir();
        std::fs::create_dir_all(&convert).expect("mkdir");
        let local = audio_cache::pad_file(&convert, index);
        console_wav(&local, 24_000);
        audio_cache::record(&convert, index, &local, "jingle.mp3", &before.file_path).expect("record");

        let apply = |bench: &mut Bench, speed: Speed| {
            bench.updates.lock().expect("lock").clear();
            let notify = bench.notify();
            let storage = volume.clone();
            let factory = move |_: VolumeKind, _: bool| -> Box<dyn Storage> { Box::new(storage.clone()) };
            bench.transfers.apply_speed(&bench.backend, index, speed, &bench.ctx, &factory, &notify);
            bench.run_until(|b| b.last().is_some_and(Stage::is_final));
            let detail = bench.updates.lock().expect("lock").last().map(|u| u.detail.clone());
            assert_eq!(bench.last(), Some(Stage::Done), "{detail:?}");
            assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
            let pad =
                openstentor_device::pads::find_pad(bench.backend.tree().expect("tree"), index).expect("pad");
            assert_eq!(
                (&pad.name, pad.colour, pad.gain, pad.envelope, pad.looped, pad.play_mode),
                (&before.name, before.colour, before.gain, before.envelope, before.looped, before.play_mode)
            );
            let entry = audio_cache::lookup(&convert, index).expect("entry");
            assert_eq!(entry.file_path, pad.file_path);
            assert_eq!(entry.source_name, "jingle.mp3");
            assert_eq!(entry.speed(), speed);
            assert_eq!(audio_cache::find(&convert, index, &pad.file_path), Some(entry.audio.clone()));
            let sent = volume.file(&pad.file_path).expect("volume file");
            assert_eq!(std::fs::read(sent).expect("read"), std::fs::read(&entry.audio).expect("read"));
            (pad.file_path, entry)
        };

        let (first_path, entry) = apply(&mut bench, Speed::NORMAL);
        assert_ne!(first_path, before.file_path);
        let original = audio_cache::original_file(&convert, index);
        assert_eq!(entry.audio, original);
        assert_eq!(frames(&original), 24_000);

        if transfer::find_program("ffmpeg").is_none() {
            return;
        }
        let (fast_path, entry) = apply(&mut bench, Speed::new(2.0, true));
        assert_ne!(fast_path, first_path);
        assert!((11_400..=12_600).contains(&frames(&entry.audio)));
        let (_, entry) = apply(&mut bench, Speed::new(1.25, false));
        assert_eq!(entry.speed_source(), original.as_path());
        assert!((18_700..=19_700).contains(&frames(&entry.audio)), "rendered from the original");
    }

    #[test]
    fn a_speed_change_needs_a_local_copy() {
        let mut bench = Bench::new();
        let tree = bench.backend.tree().expect("tree");
        let pad = openstentor_device::pads::pads(tree)
            .into_iter()
            .find(|p| p.kind == openstentor_device::pads::PadType::Sound && !p.file_path.is_empty())
            .expect("a sound pad");
        let notify = bench.notify();
        let speed = Speed::new(1.5, true);
        bench.transfers.apply_speed(
            &bench.backend,
            pad.index,
            speed,
            &bench.ctx,
            &|_, _| Box::new(Missing),
            &notify,
        );
        assert_eq!(bench.last(), Some(Stage::Failed));
        assert!(bench.transfers.active.is_none());
        assert_eq!(bench.mode(), Some(transfer::TRANSFER_OFF));
    }

    struct Harness {
        backend: Backend<SimulatedConsole>,
        rx: Receiver<Command>,
        ctx: Context,
        transfers: Transfers,
        volume: SimulatedVolume,
        updates: Arc<Mutex<Vec<Update>>>,
        _dir: tempfile::TempDir,
    }

    fn wav(path: &Path, frames: usize, seed: u8) {
        let mut bytes = transfer::wav_header((frames * 6) as u32).to_vec();
        bytes.extend((0..frames * 6).map(|i| (i as u8).wrapping_mul(seed).wrapping_add(seed)));
        std::fs::write(path, bytes).expect("write wav");
    }

    impl Harness {
        fn new() -> Harness {
            Harness::with(Quirks::default())
        }

        fn with(quirks: Quirks) -> Harness {
            let dir = tempfile::tempdir().expect("temp dir");
            let volume = SimulatedVolume::new(dir.path().join("volume")).expect("volume");
            let console = SimulatedConsole::realistic().with_quirks(quirks);
            if let Some(tree) = &console.tree {
                volume.seed_sounds(tree).expect("seed");
            }
            let backend = Backend::connect(console.with_volume(volume.clone()), None, CONNECT_TIMEOUT)
                .expect("connect");
            let (jobs, rx) = mpsc::channel();
            let ctx = Context {
                home: home(dir.path(), &dir.path().join("cache")),
                jobs,
                names: Default::default(),
            };
            Harness {
                backend,
                rx,
                ctx,
                transfers: Transfers::default(),
                volume,
                updates: Arc::default(),
                _dir: dir,
            }
        }

        fn notify(&self) -> impl Fn(Update) + use<> {
            let updates = self.updates.clone();
            move |u| {
                if let Ok(mut list) = updates.lock() {
                    list.push(u);
                }
            }
        }

        fn factory(&self) -> impl Fn(VolumeKind, bool) -> Box<dyn Storage> + use<> {
            let volume = self.volume.clone();
            move |_, _| Box::new(volume.clone())
        }

        fn pump_until(&mut self, done: impl Fn(&Harness) -> bool) {
            let notify = self.notify();
            let factory = self.factory();
            let deadline = Instant::now() + Duration::from_secs(30);
            while !done(self) {
                assert!(Instant::now() < deadline, "timed out");
                if let Ok(Command::Job(Job(message))) = self.rx.recv_timeout(Duration::from_millis(20)) {
                    self.transfers
                        .handle(&mut self.backend, message, &self.ctx, &factory, &notify)
                        .expect("handle");
                }
            }
        }

        fn finished(&self, id: BatchId) -> Option<BatchReport> {
            self.updates.lock().ok()?.iter().find_map(|u| match u {
                Update::Batch(BatchUpdate::Finished(r)) if r.id == id => Some(r.clone()),
                _ => None,
            })
        }

        fn run(&mut self, request: BatchRequest) -> BatchReport {
            let id = request.id;
            let (notify, factory) = (self.notify(), self.factory());
            self.transfers.run_batch(&self.backend, request, &self.ctx, &factory, &notify);
            self.pump_until(|h| h.finished(id).is_some());
            self.finished(id).expect("report")
        }

        fn operate(&mut self, id: BatchId, operation: PadOperation) -> BatchReport {
            let (notify, factory) = (self.notify(), self.factory());
            self.transfers
                .pad_operation(&mut self.backend, id, operation, &self.ctx, &factory, &notify)
                .expect("operation");
            self.pump_until(|h| h.finished(id).is_some());
            self.finished(id).expect("report")
        }

        fn mode(&self) -> Option<i32> {
            self.backend.tree().and_then(transfer::transfer_mode)
        }

        fn pad(&self, index: i32) -> Option<openstentor_device::pads::Pad> {
            self.backend.tree().and_then(|t| openstentor_device::pads::find_pad(t, index))
        }

        fn stages(&self, stage: Stage) -> usize {
            self.updates
                .lock()
                .map(|l| l.iter().filter(|u| matches!(u, Update::Batch(BatchUpdate::Stage { stage: s, .. }) if *s == stage)).count())
                .unwrap_or(0)
        }
    }

    fn states(report: &BatchReport) -> Vec<ItemState> {
        report.items.iter().map(|i| i.state.clone()).collect()
    }

    #[test]
    fn a_batch_sends_several_sounds_in_one_visit_to_transfer_mode() {
        let mut h = Harness::new();
        let dir = h.ctx.home.shows.clone();
        let mut items = Vec::new();
        for (n, pad) in [20, 21, 22].into_iter().enumerate() {
            let file = dir.join(format!("s{n}.wav"));
            wav(&file, 400 + n * 50, 3 + n as u8);
            items.push(Item::Send(SendItem::new(pad, file, "")));
        }
        let report = h.run(BatchRequest::new(1, items));
        assert_eq!(report.status, BatchStatus::Done, "{:?}", report.items);
        assert_eq!(states(&report), vec![ItemState::Done; 3]);
        assert_eq!(h.stages(Stage::Entering), 1, "one session for the three files");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
        assert!(h.volume.remounts() >= 1 && !h.volume.is_mounted());
        for (n, pad) in [20, 21, 22].into_iter().enumerate() {
            let p = h.pad(pad).expect("pad");
            assert_eq!((p.kind, p.name.clone()), (PadType::Sound, format!("s{n}")));
            assert_eq!(p.storage_slot(), Some(pad as u32 + 1));
            let on_volume = h.volume.file(&p.file_path).expect("path");
            assert_eq!(std::fs::metadata(on_volume).expect("file").len(), 44 + (400 + n as u64 * 50) * 6);
        }
        assert!(report.items.iter().all(|i| matches!(i.output, ItemOutput::Placed { reused: false, .. })));
    }

    #[test]
    fn one_failing_item_does_not_stop_the_others() {
        let mut h = Harness::new();
        let good = h.ctx.home.shows.join("good.wav");
        wav(&good, 300, 5);
        let items = vec![
            Item::Send(SendItem::new(20, h.ctx.home.shows.join("missing.wav"), "")),
            Item::Send(SendItem::new(21, good, "")),
            Item::Send(SendItem::new(9, h.ctx.home.shows.join("good.wav"), "")),
        ];
        let report = h.run(BatchRequest::new(2, items));
        let st = states(&report);
        assert!(
            matches!(st[0], ItemState::Failed(_))
                && st[1] == ItemState::Done
                && matches!(st[2], ItemState::Failed(_))
        );
        assert!(matches!(report.status, BatchStatus::Failed(_)));
        assert!(h.pad(21).is_some_and(|p| !p.file_path.is_empty()));
        assert!(h.pad(9).is_some_and(|p| p.kind == PadType::Effect), "an effect pad is left alone");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn a_full_console_is_refused_before_anything_is_copied() {
        let mut h = Harness::new();
        let file = h.ctx.home.shows.join("big.wav");
        wav(&file, 5000, 7);
        let mut request = BatchRequest::new(3, vec![Item::Send(SendItem::new(20, file, ""))]);
        request.options.free_space = |_| Some(1000);
        let report = h.run(request);
        let ItemState::Failed(why) = &report.items[0].state else { panic!("expected a failure") };
        assert!(why.contains("too full"), "{why}");
        assert_eq!(
            advice_for(why),
            Some(transfer::Advice::FreeSpace),
            "whatever the language of the message"
        );
        assert!(std::fs::read_dir(h.volume.root().join("pads").join("21")).map_or(true, |d| d.count() == 0));
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }

    /// A storage that never appears on this computer.
    struct Absent;

    impl Storage for Absent {
        fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<Volume, transfer::Error> {
            Err(transfer::Error::VolumeNotFound)
        }

        fn detach(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }

        fn release(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }
    }

    #[test]
    fn a_storage_that_does_not_appear_says_to_look_at_the_cable() {
        let mut h = Harness::new();
        let file = h.ctx.home.shows.join("s.wav");
        wav(&file, 100, 7);
        let factory = |_: VolumeKind, _: bool| -> Box<dyn Storage> { Box::new(Absent) };
        let notify = h.notify();
        let request = BatchRequest::new(5, vec![Item::Send(SendItem::new(20, file, ""))]);
        h.transfers.run_batch(&h.backend, request, &h.ctx, &factory, &notify);
        while h.finished(5).is_none() {
            if let Ok(Command::Job(Job(message))) = h.rx.recv_timeout(Duration::from_secs(5)) {
                h.transfers.handle(&mut h.backend, message, &h.ctx, &factory, &notify).expect("handle");
            }
        }
        let report = h.finished(5).expect("report");
        let ItemState::Failed(why) = &report.items[0].state else { panic!("expected a failure") };
        assert_eq!(advice_for(why), Some(transfer::Advice::CheckCable));
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn a_sound_whose_pad_was_not_told_is_not_sent() {
        let h = Harness::new();
        let tree = h.backend.tree().expect("tree");
        let path = h.pad(0).expect("pad 0").file_path;
        let item = |console_path: &str| ItemReport {
            state: ItemState::Done,
            output: ItemOutput::Placed {
                placed: Placed {
                    file_name: "s.wav".into(),
                    volume_path: PathBuf::new(),
                    console_path: console_path.into(),
                },
                reused: false,
            },
        };
        let send = |item: usize, pad_index: i32| SendMeta { item, pad_index, name: "s".into() };
        let mut items = vec![item(&path), item("/Application/emmc-data/pads/1/new.wav")];
        let told = [send(0, 0)];
        assert_eq!(fail_untold(&mut items, &told, Some(tree), None), None);
        assert_eq!(items[0].state, ItemState::Done, "its pad plays it");
        let both = [send(0, 0), send(1, 0)];
        assert_eq!(fail_untold(&mut items, &both, Some(tree), Some("refused")), Some("refused".into()));
        assert_eq!(items[0].state, ItemState::Done);
        assert_eq!(items[1].state, ItemState::Failed("refused".into()));
        let mut items = vec![item(&path)];
        assert!(fail_untold(&mut items, &[send(0, 999)], Some(tree), None).is_some(), "no such pad");
        assert!(matches!(items[0].state, ItemState::Failed(_)));
    }

    #[test]
    fn unused_files_are_listed_and_only_the_confirmed_ones_deleted() {
        let mut h = Harness::new();
        let stale = h.volume.root().join("pads/1/stale.wav");
        wav(&stale, 100, 9);
        let report = h.run(list_unused_request(4));
        let ItemOutput::Listing { files, unused } = &report.items[0].output else { panic!("a listing") };
        assert!(files.len() > unused.len());
        assert_eq!(
            unused.iter().map(|f| f.console_path.as_str()).collect::<Vec<_>>(),
            ["/Application/emmc-data/pads/1/stale.wav"]
        );

        let used = h.pad(0).expect("pad 0").file_path;
        let report = h.run(delete_unused_request(
            5,
            vec![
                "/Application/emmc-data/pads/1/stale.wav".into(),
                used.clone(),
                "/Application/emmc-data/pads/1/../2/sound.wav".into(),
            ],
        ));
        let st = states(&report);
        assert_eq!(st[0], ItemState::Done);
        assert!(matches!(st[1], ItemState::Failed(_)) && matches!(st[2], ItemState::Failed(_)));
        assert!(!stale.exists());
        assert!(h.volume.file(&used).is_some_and(|p| p.exists()));
        assert!(h.volume.root().join("pads/2/sound.wav").exists());
    }

    #[test]
    fn the_sd_card_refuses_every_write_before_entering_transfer_mode() {
        let mut h = Harness::new();
        let file = h.ctx.home.shows.join("a.wav");
        wav(&file, 10, 3);
        let mut request = BatchRequest::new(
            6,
            vec![
                Item::Send(SendItem::new(20, file, "")),
                Item::Delete { console_path: "/Application/emmc-data/pads/1/stale.wav".into() },
                Item::Place(FileCopy {
                    source: FileSource::Console("/Application/emmc-data/pads/1/sound.wav".into()),
                    to_pad: 3,
                }),
            ],
        );
        request.volume = VolumeKind::SdCard;
        let report = h.run(request);
        assert!(
            report.items.iter().all(|i| matches!(&i.state, ItemState::Failed(w) if w.contains("SD card")))
        );
        assert_eq!(h.stages(Stage::Entering), 0);
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn a_copy_out_resumes_and_verifies() {
        let mut h = Harness::new();
        let source = h.volume.root().join("pads/1/sound.wav");
        let destination = h.ctx.home.shows.join("out/sound.wav");
        let expected = transfer::sha256_hex(&source).expect("hash");
        let bytes = std::fs::read(&source).expect("read");
        std::fs::create_dir_all(destination.parent().expect("parent")).expect("dir");
        std::fs::write(transfer::partial_path(&destination), &bytes[..bytes.len() / 2]).expect("partial");
        let copy = CopyOut {
            source: "pads/1/sound.wav".into(),
            destination: destination.clone(),
            resume: true,
            expected_sha256: Some(expected.clone()),
        };
        let report = h.run(BatchRequest::new(7, vec![Item::CopyOut(copy)]));
        let ItemOutput::Copied { copied, .. } = &report.items[0].output else {
            panic!("a copy: {:?}", report.items)
        };
        assert_eq!(
            (copied.resumed_from, copied.sha256.as_str()),
            (bytes.len() as u64 / 2, expected.as_str())
        );
        assert_eq!(std::fs::read(&destination).expect("read"), bytes);
        let wrong = CopyOut {
            source: "pads/1/sound.wav".into(),
            destination: h.ctx.home.shows.join("out/wrong.wav"),
            resume: false,
            expected_sha256: Some("0".repeat(64)),
        };
        let report = h.run(BatchRequest::new(8, vec![Item::CopyOut(wrong)]));
        assert!(matches!(report.items[0].state, ItemState::Failed(_)));
    }

    #[test]
    fn moving_a_sound_pad_and_undoing_it_run_one_session_each() {
        let mut h = Harness::new();
        let before = h.pad(0).expect("pad 0");
        let report = h.operate(9, PadOperation::Move { from: 0, to: 20 });
        assert_eq!(report.status, BatchStatus::Done, "{:?}", report.items);
        assert_eq!(report.applied, vec![20, 0]);
        let moved = h.pad(20).expect("moved");
        assert_eq!((moved.name.as_str(), moved.storage_slot()), (before.name.as_str(), Some(21)));
        assert!(h.volume.file(&moved.file_path).is_some_and(|p| p.is_file()));
        assert!(h.pad(0).is_none());
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));

        let entering = h.stages(Stage::Entering);
        let inverse = report.inverse.expect("inverse");
        let undone = h.operate(10, inverse);
        assert_eq!(undone.status, BatchStatus::Done);
        assert_eq!(h.stages(Stage::Entering), entering + 1, "the undo looks whether the file is still there");
        assert!(matches!(undone.items[0].output, ItemOutput::Placed { reused: true, .. }), "and it was");
        assert_eq!(h.pad(0).map(|p| (p.name, p.file_path)), Some((before.name, before.file_path)));
        assert!(h.pad(20).is_none());
    }

    /// Clears pad 0, then loses its file as a console that deletes it would, then undoes it.
    fn clear_lose_and_undo(h: &mut Harness) -> BatchReport {
        let before = h.pad(0).expect("pad 0");
        let file = h.volume.file(&before.file_path).expect("path");
        let bytes = std::fs::read(&file).expect("sound");
        let cleared = h.operate(60, PadOperation::Clear { index: 0 });
        assert_eq!(cleared.status, BatchStatus::Done, "{:?}", cleared.items);
        assert!(h.pad(0).is_none());
        std::fs::remove_file(&file).expect("the console deletes it");
        let undone = h.operate(61, cleared.inverse.clone().expect("inverse"));
        assert_eq!(undone.status, BatchStatus::Done, "{:?}", undone.items);
        let back = h.pad(0).expect("pad 0 is back");
        assert_eq!((&back.name, back.kind, back.gain), (&before.name, before.kind, before.gain));
        assert_eq!(std::fs::read(h.volume.file(&back.file_path).expect("path")).expect("sound"), bytes);
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
        cleared
    }

    #[test]
    fn im14_the_undo_of_a_cleared_pad_brings_its_sound_back_even_when_the_console_deleted_it() {
        let mut h = Harness::new();
        let cleared = clear_lose_and_undo(&mut h);
        assert!(matches!(cleared.items[0].output, ItemOutput::Copied { .. }), "read from the console first");
    }

    #[test]
    fn im14_a_sound_this_computer_has_is_kept_without_taking_the_storage() {
        let mut h = Harness::new();
        let sound = h.pad(0).expect("pad 0");
        let convert = h.ctx.convert_dir();
        std::fs::create_dir_all(&convert).expect("mkdir");
        let local = audio_cache::pad_file(&convert, 0);
        std::fs::copy(h.volume.file(&sound.file_path).expect("path"), &local).expect("copy");
        audio_cache::record(&convert, 0, &local, "a.wav", &sound.file_path).expect("record");
        let cleared = clear_lose_and_undo(&mut h);
        assert!(cleared.items.is_empty());
        assert_eq!(h.stages(Stage::Entering), 1, "only the undo needs the storage");
    }

    #[test]
    fn im14_a_pad_whose_sound_could_not_be_copied_is_not_cleared() {
        let mut h = Harness::new();
        let before = h.pad(0);
        let kept = h.ctx.kept_dir();
        std::fs::create_dir_all(&h.ctx.home.cache).expect("cache");
        std::fs::write(&kept, b"a file where the folder should be").expect("obstacle");
        let report = h.operate(62, PadOperation::Clear { index: 0 });
        assert!(matches!(report.status, BatchStatus::Failed(_)), "{:?}", report.status);
        assert_eq!(h.pad(0), before);
        assert!(report.applied.is_empty() && report.inverse.is_none());
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));

        let mut h = Harness::new();
        let path = h.pad(0).expect("pad 0").file_path;
        std::fs::remove_file(h.volume.file(&path).expect("path")).expect("already lost");
        let report = h.operate(63, PadOperation::Clear { index: 0 });
        assert_eq!(report.status, BatchStatus::Done, "there is nothing to keep");
        assert!(h.pad(0).is_none());
    }

    /// A folder that stops being the volume of the console once the batch has started.
    struct Replaced(PathBuf);

    impl Storage for Replaced {
        fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<Volume, transfer::Error> {
            let asked = std::sync::atomic::AtomicUsize::new(0);
            Ok(Volume::new(&self.0, move || match asked.fetch_add(1, Ordering::SeqCst) {
                0 | 1 => Ok(()),
                _ => Err(transfer::Error::VolumeNotFound),
            }))
        }

        fn detach(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }

        fn release(&mut self) -> Result<(), transfer::Error> {
            Ok(())
        }
    }

    #[test]
    fn im14_the_volume_of_another_console_never_says_that_there_is_nothing_to_keep() {
        let mut h = Harness::new();
        let before = h.pad(0);
        let other = h._dir.path().join("other");
        std::fs::create_dir_all(&other).expect("folder");
        let factory = move |_: VolumeKind, _: bool| -> Box<dyn Storage> { Box::new(Replaced(other.clone())) };
        let notify = h.notify();
        let clear = PadOperation::Clear { index: 0 };
        h.transfers.pad_operation(&mut h.backend, 64, clear, &h.ctx, &factory, &notify).expect("operation");
        while h.finished(64).is_none() {
            if let Ok(Command::Job(Job(message))) = h.rx.recv_timeout(Duration::from_secs(5)) {
                h.transfers.handle(&mut h.backend, message, &h.ctx, &factory, &notify).expect("handle");
            }
        }
        let report = h.finished(64).expect("report");
        assert!(matches!(report.status, BatchStatus::Failed(_)), "{:?}", report.status);
        assert_eq!(h.pad(0), before, "the pad is not cleared");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn im12_swapping_an_effect_pad_keeps_its_effects_and_those_of_the_others() {
        let quirks = Quirks { lag: Duration::from_millis(60), ..Quirks::real() };
        for (a, b) in [(9, 0), (0, 9)] {
            let mut h = Harness::with(quirks.clone());
            let console = |h: &mut Harness| h.backend.transport_mut().tree.clone().expect("tree");
            let before = console(&mut h);
            let effects = |tree: &Node, pad: i32| ops::capture(tree, pad).expect("pad").effects;
            let others: Vec<i32> = pads::pads(&before)
                .into_iter()
                .filter(|p| p.kind == PadType::Effect && p.index != 9)
                .map(|p| p.index)
                .collect();
            assert!(!others.is_empty(), "another effect pad can be hit");
            let report = h.operate(30, PadOperation::Swap { a, b });
            assert_eq!(report.status, BatchStatus::Done, "{:?}", report.items);
            h.backend.wait_until(Duration::from_millis(200), |_| false).expect("listen");
            let after = console(&mut h);
            assert_eq!(effects(&after, 0), effects(&before, 9), "swap {a} {b}");
            assert_eq!(h.pad(0).map(|p| p.kind), Some(PadType::Effect));
            assert_eq!(h.pad(9).map(|p| p.kind), Some(PadType::Sound));
            for pad in &others {
                assert_eq!(effects(&after, *pad), effects(&before, *pad), "swap {a} {b}, pad {pad}");
            }
            let undone = h.operate(31, report.inverse.expect("inverse"));
            assert_eq!(undone.status, BatchStatus::Done);
            h.backend.wait_until(Duration::from_millis(200), |_| false).expect("listen");
            let end = console(&mut h);
            assert_eq!(effects(&end, 9), effects(&before, 9), "undo of swap {a} {b}");
        }
    }

    #[test]
    fn effect_pads_are_copied_without_entering_transfer_mode() {
        let mut h = Harness::new();
        let report = h.operate(11, PadOperation::Copy { from: 9, to: 40 });
        assert_eq!(report.status, BatchStatus::Done);
        assert!(report.items.is_empty() && !h.volume.is_exposed());
        assert_eq!(h.stages(Stage::Entering), 0);
        assert!(h.pad(40).is_some_and(|p| p.kind == PadType::Effect));
        let refused = h.operate(12, PadOperation::Clear { index: 55 });
        assert!(matches!(refused.status, BatchStatus::Failed(_)));
    }

    #[test]
    fn a_board_goes_out_and_comes_back_into_another_bank() {
        let mut h = Harness::new();
        let destination = h.ctx.home.shows.join("bank1.osboard");
        let (notify, factory) = (h.notify(), h.factory());
        h.transfers.export_board(
            &h.backend,
            20,
            Scope::Bank { bank: 0 },
            destination.clone(),
            &h.ctx,
            &factory,
            &notify,
        );
        h.pump_until(|h| {
            h.updates.lock().is_ok_and(|l| {
                l.iter().any(|u| matches!(u, Update::Board(BoardUpdate::Exported { id: 20, .. })))
            })
        });
        let exported = h
            .updates
            .lock()
            .expect("lock")
            .iter()
            .find_map(|u| match u {
                Update::Board(BoardUpdate::Exported { id: 20, result }) => Some(result.clone()),
                _ => None,
            })
            .expect("export result");
        let (path, summary) = exported.expect("exported");
        assert_eq!((path.as_path(), summary.pads, summary.sounds), (destination.as_path(), 8, 8));
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));

        let board = crate::board::read(&destination).expect("read");
        let options = ImportOptions { target_bank: Some(2), ..ImportOptions::default() };
        let preview = board.preview(h.backend.tree().expect("tree"), &options).expect("preview");
        assert_eq!(preview.slots.len(), 8);
        assert_eq!(
            preview.slots.iter().filter(|s| s.action == crate::board::SlotAction::Replace).count(),
            1,
            "slot 17 held Jingle"
        );
        assert_eq!(preview.sounds, 8);

        Transfers::import_board(&h.backend, 21, destination.clone(), options, &h.ctx, &notify);
        h.pump_until(|h| h.finished(21).is_some());
        let report = h.finished(21).expect("report");
        assert_eq!(report.status, BatchStatus::Done, "{:?}", report.items);
        assert_eq!(report.applied.len(), 8);
        for slot in 0..8 {
            let (from, to) = (h.pad(slot).expect("source"), h.pad(16 + slot).expect("copy"));
            assert_eq!(from.name, to.name);
            assert_eq!(to.storage_slot(), Some(16 + slot as u32 + 1));
            let (a, b) =
                (h.volume.file(&from.file_path).expect("a"), h.volume.file(&to.file_path).expect("b"));
            assert_eq!(std::fs::read(a).expect("read"), std::fs::read(b).expect("read"));
        }

        Transfers::import_board(&h.backend, 22, destination, ImportOptions::default(), &h.ctx, &notify);
        h.pump_until(|h| h.finished(22).is_some());
        let again = h.finished(22).expect("report");
        assert_eq!(again.status, BatchStatus::Done);
        assert!(
            again.items.iter().all(|i| matches!(
                i.output,
                ItemOutput::Copied { .. } | ItemOutput::Placed { reused: true, .. }
            )),
            "the same sounds are already in the folders of their pads: {:?}",
            again.items
        );
        let undone = h.operate(23, report.inverse.expect("inverse"));
        assert_eq!(undone.status, BatchStatus::Done);
        assert!(h.pad(17).is_none() && h.pad(16).is_some());
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }

    #[test]
    fn a_folder_copy_keeps_identical_files_refuses_different_ones_and_never_writes_to_the_card() {
        let card = tempfile::tempdir().expect("card");
        let out = tempfile::tempdir().expect("out");
        let dir = card.path().join("RODECaster/1 - 4 Nov 2026");
        std::fs::create_dir_all(dir.join("Multitrack")).expect("dirs");
        std::fs::write(dir.join("Stereo Mix.wav"), vec![7u8; 3000]).expect("mix");
        std::fs::write(dir.join("Multitrack/Mic.wav"), vec![9u8; 2000]).expect("mic");
        let before = (
            std::fs::read(dir.join("Stereo Mix.wav")).expect("a"),
            std::fs::read(dir.join("Multitrack/Mic.wav")).expect("b"),
        );
        let tree = CopyTree {
            source: "RODECaster/1 - 4 Nov 2026".into(),
            destination: out.path().join("copy"),
            resume: true,
        };
        let volume = transfer::Volume::new(card.path(), || Ok(()));
        let mut seen = Vec::new();
        let files = copy_tree(&volume, &tree, &|| false, &mut |d, t| seen.push((d, t))).expect("copy");
        assert_eq!(files.len(), 2);
        assert!(files.iter().all(|f| !f.kept));
        assert_eq!(seen.last(), Some(&(5000, 5000)));
        assert!(seen.windows(2).all(|w| w[0].0 <= w[1].0), "progress only goes forward");
        let again = copy_tree(&volume, &tree, &|| false, &mut |_, _| {}).expect("again");
        assert!(again.iter().all(|f| f.kept), "a copy that is already there is not made twice");
        std::fs::write(out.path().join("copy/Stereo Mix.wav"), vec![1u8; 3000]).expect("changed");
        assert!(matches!(
            copy_tree(&volume, &tree, &|| false, &mut |_, _| {}),
            Err(transfer::Error::Verify(_))
        ));
        assert_eq!(
            (
                std::fs::read(dir.join("Stereo Mix.wav")).expect("a"),
                std::fs::read(dir.join("Multitrack/Mic.wav")).expect("b")
            ),
            before
        );
        let escape = CopyTree { source: "RODECaster/../x".into(), ..tree };
        let (reasons, _) = validate(
            &Node::new("Rodecaster"),
            VolumeKind::SdCard,
            &[Item::CopyTree(escape)],
            &BTreeSet::new(),
        );
        assert!(reasons[0].is_some());
    }

    /// A volume that takes time to unmount, cannot be unmounted, or hangs while it is mounted.
    #[derive(Clone, Copy)]
    struct Trouble {
        hang: Duration,
        stuck: bool,
    }

    struct Troubled(SimulatedVolume, Trouble);

    impl Storage for Troubled {
        fn attach(
            &mut self,
            timeout: Duration,
            cancelled: &dyn Fn() -> bool,
        ) -> Result<Volume, transfer::Error> {
            let root = self.0.attach(timeout, cancelled)?;
            thread::sleep(self.1.hang);
            Ok(root)
        }

        fn detach(&mut self) -> Result<(), transfer::Error> {
            if self.1.stuck {
                return Err(transfer::Error::Command("target is busy".into()));
            }
            self.0.detach()
        }

        fn release(&mut self) -> Result<(), transfer::Error> {
            self.detach()
        }
    }

    impl Harness {
        fn troubled(&mut self, trouble: Trouble) -> impl Fn(VolumeKind, bool) -> Box<dyn Storage> + use<> {
            self.transfers.marker = Some(TransferMarker::new(&self._dir.path().join("state")));
            let volume = self.volume.clone();
            move |_, _| Box::new(Troubled(volume.clone(), trouble))
        }

        /// Starts sending a sound and handles messages until the volume is mounted.
        fn send_until_mounted(&mut self, factory: StorageFactory) {
            let source = self._dir.path().join("a.wav");
            wav(&source, 48_000, 3);
            let notify = self.notify();
            let request = BatchRequest::new(7, vec![Item::Send(SendItem::new(40, source, "New"))]);
            self.transfers.run_batch(&self.backend, request, &self.ctx, factory, &notify);
            let deadline = Instant::now() + Duration::from_secs(10);
            while !self.volume.is_mounted() {
                assert!(Instant::now() < deadline, "timed out");
                if let Ok(Command::Job(Job(message))) = self.rx.recv_timeout(Duration::from_millis(5)) {
                    self.transfers
                        .handle(&mut self.backend, message, &self.ctx, factory, &notify)
                        .expect("handle");
                }
            }
        }

        fn marked(&self) -> bool {
            self.transfers.marker.as_ref().is_some_and(TransferMarker::exists)
        }
    }

    #[test]
    fn i8_quitting_during_a_copy_waits_for_the_volume_to_be_unmounted() {
        let mut h = Harness::new();
        let factory = h.troubled(Trouble { hang: Duration::from_millis(300), stuck: false });
        h.send_until_mounted(&factory);
        assert!(h.marked(), "a crash now would be repaired by the next run");
        h.transfers.abort(&mut h.backend, &factory, ABORT_WAIT).expect("abort");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
        assert_eq!(h.volume.ejected_while_mounted(), 0);
        assert!(!h.volume.is_mounted() && !h.marked());
    }

    #[test]
    fn i8_a_copy_that_does_not_stop_in_time_keeps_the_storage() {
        let mut h = Harness::new();
        let factory = h.troubled(Trouble { hang: Duration::from_millis(900), stuck: false });
        h.send_until_mounted(&factory);
        h.transfers.abort(&mut h.backend, &factory, Duration::from_millis(100)).expect("abort");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_ON), "nothing is taken back under a writer");
        assert!(h.marked());
        assert_eq!(h.transfers.lent.as_ref().map(|l| &l.why), Some(&LentWhy::StillWriting));
        assert_eq!(h.volume.ejected_while_mounted(), 0);
    }

    #[test]
    fn i8_a_volume_that_stays_mounted_is_not_taken_back_without_the_user() {
        let mut h = Harness::new();
        let factory = h.troubled(Trouble { hang: Duration::ZERO, stuck: true });
        h.send_until_mounted(&factory);
        let notify = h.notify();
        while h.finished(7).is_none() {
            if let Ok(Command::Job(Job(message))) = h.rx.recv_timeout(Duration::from_secs(5)) {
                h.transfers.handle(&mut h.backend, message, &h.ctx, &factory, &notify).expect("handle");
            }
        }
        assert_eq!(h.mode(), Some(transfer::TRANSFER_ON));
        assert!(h.marked());
        h.transfers.observe(&h.backend, &notify);
        let asked = h.updates.lock().expect("updates").iter().any(|u| {
            matches!(u, Update::StorageLent(Some(StorageLent { why: LentWhy::StillMounted(why), .. }))
                if why.contains("busy"))
        });
        assert!(asked, "the interface gets the question");

        h.transfers.take_storage_back(&mut h.backend, &factory, false).expect("take back");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_ON), "still in use");
        h.transfers.take_storage_back(&mut h.backend, &factory, true).expect("take back");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
        h.transfers.observe(&h.backend, &notify);
        let last = h.updates.lock().expect("updates").iter().rev().find_map(|u| match u {
            Update::StorageLent(lent) => Some(lent.clone()),
            _ => None,
        });
        assert_eq!(last, Some(None));
        assert!(!h.marked());
    }

    impl Harness {
        /// The console says that its recorder is in this state.
        fn record_state(&mut self, state: i32) {
            let (path, _) = self.backend.tree().and_then(|t| t.find("RECORDER")).expect("recorder");
            self.backend.transport_mut().change(Change::PropertyChanged {
                path,
                name: "recordState".into(),
                value: openstentor_protocol::Value::Int(state),
            });
            self.backend.pump(Duration::from_millis(5)).expect("pump");
        }

        /// The answer to the save of pad sounds numbered `id`, once it came.
        fn saved(&self, id: u64) -> Option<Result<pad_save::Saved, String>> {
            self.updates.lock().ok()?.iter().find_map(|u| match u {
                Update::Board(BoardUpdate::PadsSaved { id: got, result }) if *got == id => {
                    Some(result.clone())
                }
                _ => None,
            })
        }

        /// Every reason a transfer gave for failing.
        fn failures(&self) -> Vec<String> {
            let reason = |u: &Update| match u {
                Update::Transfer(t) if t.stage == Stage::Failed => Some(t.detail.clone()),
                Update::Batch(BatchUpdate::Finished(r)) => match &r.status {
                    BatchStatus::Failed(why) => Some(why.clone()),
                    _ => None,
                },
                _ => None,
            };
            self.updates.lock().expect("updates").iter().filter_map(reason).collect()
        }
    }

    #[test]
    fn im4_no_transfer_of_any_kind_starts_while_the_console_records_or_is_paused() {
        for state in [1, 2] {
            let mut h = Harness::new();
            h.record_state(state);
            let (notify, factory) = (h.notify(), h.factory());
            let file = h.ctx.home.shows.join("a.wav");
            wav(&file, 300, 3);
            let sound = h.pad(0).expect("pad 0");
            let convert = h.ctx.convert_dir();
            std::fs::create_dir_all(&convert).expect("mkdir");
            let local = audio_cache::pad_file(&convert, 0);
            wav(&local, 300, 5);
            audio_cache::record(&convert, 0, &local, "a.wav", &sound.file_path).expect("record");

            h.transfers.fetch(&h.backend, 0, &h.ctx, &factory, &notify);
            h.transfers.apply_speed(&h.backend, 0, Speed::new(1.5, true), &h.ctx, &factory, &notify);
            let request = AssignSound { pad_index: 20, source: file.clone(), typed_name: String::new() };
            h.transfers.start(&h.backend, request, &h.ctx, &factory, &notify);
            let send = vec![Item::Send(SendItem::new(20, file, ""))];
            h.transfers.run_batch(&h.backend, BatchRequest::new(90, send), &h.ctx, &factory, &notify);
            h.transfers.run_batch(&h.backend, list_unused_request(91), &h.ctx, &factory, &notify);
            let trees = vec![CopyTree {
                source: "RODECaster".into(),
                destination: h.ctx.home.shows.join("out"),
                resume: false,
            }];
            let copy = copy_trees_from_sd_request(92, trees);
            h.transfers.run_batch(&h.backend, copy, &h.ctx, &factory, &notify);
            let moved = PadOperation::Move { from: 0, to: 20 };
            h.transfers
                .pad_operation(&mut h.backend, 93, moved, &h.ctx, &factory, &notify)
                .expect("operation");
            let board = h.ctx.home.shows.join("b.osboard");
            let scope = Scope::Bank { bank: 0 };
            h.transfers.export_board(&h.backend, 94, scope, board, &h.ctx, &factory, &notify);

            assert!(h.transfers.active.is_none(), "state {state}");
            let failures = h.failures();
            assert!(failures.len() >= 8, "{failures:?}");
            assert!(failures.iter().all(|why| *why == recording()), "{failures:?}");
            assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
            assert_eq!(h.stages(Stage::Entering), 0);
        }
    }

    #[test]
    fn im4_a_recording_started_while_the_files_were_prepared_keeps_its_storage() {
        let mut h = Harness::new();
        let file = h.ctx.home.shows.join("a.wav");
        wav(&file, 300, 3);
        let (notify, factory) = (h.notify(), h.factory());
        let send = vec![Item::Send(SendItem::new(20, file, ""))];
        h.transfers.run_batch(&h.backend, BatchRequest::new(95, send), &h.ctx, &factory, &notify);
        assert!(h.transfers.is_busy());
        h.record_state(2);
        h.pump_until(|h| h.finished(95).is_some());
        assert_eq!(h.finished(95).expect("report").status, BatchStatus::Failed(recording()));
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
        assert!(h.pad(20).is_none(), "no pad was made for the sound");
        h.record_state(0);
        let report = h.run(list_unused_request(96));
        assert_eq!(report.status, BatchStatus::Done, "a stopped recording is no obstacle");
    }

    #[test]
    fn i8_no_transfer_starts_while_something_else_has_the_storage() {
        let mut h = Harness::new();
        let on = h.backend.tree().and_then(|t| pads::transfer_mode_write(t, transfer::TRANSFER_ON));
        send_all(&mut h.backend, on.into_iter().collect()).expect("enter");
        let report = h.run(list_unused_request(3));
        assert!(matches!(report.status, BatchStatus::Failed(_)), "{:?}", report.status);
        assert_eq!(h.mode(), Some(transfer::TRANSFER_ON));
    }

    #[test]
    fn saving_a_pad_sound_reads_it_in_one_visit_and_is_refused_while_the_console_records() {
        let mut h = Harness::new();
        let pad = h
            .backend
            .tree()
            .and_then(|t| {
                pads::pads(t).into_iter().find(|p| p.kind == PadType::Sound && !p.file_path.is_empty())
            })
            .expect("a sound pad");
        let folder = h.ctx.home.shows.join("saved");
        let ask = |id: u64, cut: bool| pad_save::Request {
            id,
            target: pad_save::Target::Pad(pad.index),
            cut,
            folder: folder.clone(),
        };
        h.record_state(2);
        let (notify, factory) = (h.notify(), h.factory());
        h.transfers.save_pad_sounds(&h.backend, ask(120, false), &h.ctx, &factory, &notify);
        assert!(!h.transfers.is_busy());
        assert_eq!(h.finished(120).expect("report").status, BatchStatus::Failed(recording()));
        assert!(!folder.exists(), "nothing was written");
        assert_eq!((h.mode(), h.stages(Stage::Entering)), (Some(transfer::TRANSFER_OFF), 0));
        h.record_state(0);

        h.transfers.save_pad_sounds(&h.backend, ask(121, false), &h.ctx, &factory, &notify);
        h.pump_until(|h| h.saved(121).is_some());
        let saved = h.saved(121).expect("answer").expect("saved");
        let name = format!("{}.wav", pad_save::file_stem(&pad.name, false));
        assert_eq!(saved.files, [folder.join(&name)]);
        let local = audio_cache::find(&h.ctx.convert_dir(), pad.index, &pad.file_path).expect("copy");
        assert_eq!(std::fs::read(&saved.files[0]).expect("saved"), std::fs::read(&local).expect("copy"));
        assert_eq!((h.mode(), h.stages(Stage::Entering)), (Some(transfer::TRANSFER_OFF), 1));

        h.transfers.save_pad_sounds(&h.backend, ask(122, true), &h.ctx, &factory, &notify);
        h.pump_until(|h| h.saved(122).is_some());
        let cut = h.saved(122).expect("answer").expect("saved");
        let name = format!("{}.wav", pad_save::file_stem(&pad.name, true));
        assert_eq!(cut.files, [folder.join(name)]);
        let (first, last) =
            openstentor_device::audio::cut_range(&local, pad.envelope.start, pad.envelope.stop)
                .expect("range");
        let frames = openstentor_device::audio::info(&cut.files[0]).expect("info").frames();
        assert_eq!(frames, last - first);
        assert_eq!(
            h.stages(Stage::Entering),
            1,
            "the copy on this computer is used, the console is left alone"
        );

        h.transfers.save_pad_sounds(&h.backend, ask(123, false), &h.ctx, &factory, &notify);
        h.pump_until(|h| h.saved(123).is_some());
        let again = h.saved(123).expect("answer").expect("saved");
        assert_eq!(again.files.len(), 1);
        assert_ne!(again.files[0], saved.files[0], "a file is never replaced");
        assert!(saved.files[0].is_file());
    }

    #[test]
    fn saving_a_bank_reads_every_missing_sound_in_one_visit() {
        let mut h = Harness::new();
        let tree = h.backend.tree().expect("tree").clone();
        let grid = pads::Grid::of(&tree);
        let wanted = grid
            .bank_indices(0)
            .into_iter()
            .filter_map(|i| pads::find_pad(&tree, i))
            .filter(|p| p.kind == PadType::Sound && !p.file_path.is_empty())
            .count();
        assert!(wanted >= 2, "the simulated console has several sounds in its first bank");
        let folder = h.ctx.home.shows.join("bank");
        let request = pad_save::Request { id: 130, target: pad_save::Target::Bank(0), cut: false, folder };
        let (notify, factory) = (h.notify(), h.factory());
        h.transfers.save_pad_sounds(&h.backend, request, &h.ctx, &factory, &notify);
        h.pump_until(|h| h.saved(130).is_some());
        let saved = h.saved(130).expect("answer").expect("saved");
        assert_eq!(saved.files.len() + saved.skipped.len(), wanted, "{saved:?}");
        assert!(!saved.files.is_empty());
        assert_eq!(h.stages(Stage::Entering), 1, "one visit to transfer mode for every sound");
        assert_eq!(h.mode(), Some(transfer::TRANSFER_OFF));
    }
}
