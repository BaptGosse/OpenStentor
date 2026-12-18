//! Bringing recordings from the console's SD card to this computer.
//!
//! The pieces here do not touch the interface: the plan of what goes where, the names that make
//! the copies readable, the note kept in each copied folder so that a recording is recognised
//! next time, and the session that follows a batch from the worker (progress, speed, time left).

use openstentor_i18n::tr;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use openstentor_device::recfiles::safe_name;
use openstentor_device::recordings::Recording;
use openstentor_device::sdcard::RECORDINGS_DIR;
use serde::{Deserialize, Serialize};

use crate::transfers::{
    BatchId, BatchReport, BatchStatus, BatchUpdate, CopyTree, Item, ItemOutput, ItemState, Stage, TreeCopy,
    copy_trees_from_sd_request,
};

/// Batch numbers from here on belong to the Recordings page.
pub const ID_BASE: BatchId = 1 << 40;

/// Whether a batch was started by the Recordings page.
pub fn owns(id: BatchId) -> bool {
    id >= ID_BASE
}

/// Name of the note kept in every recording folder.
pub const NOTE_FILE: &str = ".openstentor.json";
/// The same note under the former name of the application, still read.
const FORMER_NOTE_FILE: &str = ".opencaster.json";
/// Marker kept in a folder while a recording is being written to it.
pub const OPEN_FILE: &str = ".recording";

/// Where a recording on this computer comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Console,
    Computer,
    #[default]
    Unknown,
}

/// A file of a recording folder as it was when it was written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteFile {
    pub relative: String,
    pub size: u64,
    pub sha256: String,
}

/// What is kept about a recording folder, in [`NOTE_FILE`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub origin: Origin,
    pub name: String,
    /// Identity of the recording on the console, which recognises it in another folder.
    pub uuid: Option<String>,
    pub created_ms: Option<i64>,
    pub files: Vec<NoteFile>,
}

pub fn read_note(dir: &Path) -> Option<Note> {
    let text = [NOTE_FILE, FORMER_NOTE_FILE].iter().find_map(|f| fs::read_to_string(dir.join(f)).ok())?;
    serde_json::from_str(&text).ok()
}

/// Writes the note through a temporary file, so that it is never half written.
pub fn write_note(dir: &Path, note: &Note) -> io::Result<()> {
    let text = serde_json::to_string_pretty(note).map_err(io::Error::other)?;
    let partial = dir.join(format!("{NOTE_FILE}.new"));
    fs::write(&partial, text)?;
    fs::rename(&partial, dir.join(NOTE_FILE))
}

/// What the Recordings page remembers between runs, in `recordings.json` of the settings folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Folder that holds the recordings of this computer.
    pub folder: Option<PathBuf>,
    /// Export format, as `Format::label`.
    pub format: String,
    /// Record every channel as its own track when recording on this computer.
    pub every_channel: bool,
    /// How loud exports are, as `Loudness::code`.
    pub loudness: String,
    /// Sample rate of exports in hertz; 0 keeps the one of the recording.
    pub sample_rate: u32,
    /// Written in the tags of the exported files.
    pub author: String,
    pub show: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            folder: None,
            format: "FLAC".into(),
            every_channel: false,
            loudness: "podcast".into(),
            sample_rate: 0,
            author: String::new(),
            show: String::new(),
        }
    }
}

/// Name of the file of [`Settings`] in the settings folder of a console.
pub const SETTINGS_FILE: &str = "recordings.json";

impl Settings {
    pub fn load(path: &Path) -> Settings {
        fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        let partial = path.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, path)
    }
}

/// `Music/OpenStentor` of the user, or `OpenStentor recordings` in the home folder. The folder that
/// had the former name of the application goes on being used where it is the only one. In the
/// portable mode: `Recordings` in the portable folder.
pub fn default_folder() -> PathBuf {
    if let Some(folder) = crate::paths::portable_files("Recordings") {
        return folder;
    }
    const FORMER_NAMES: [&str; 2] = ["OpenCaster", "OpenCaster recordings"];
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let music = home.join("Music");
    let (base, name, former) = if music.is_dir() {
        (music, "OpenStentor", FORMER_NAMES[0])
    } else {
        (home, "OpenStentor recordings", FORMER_NAMES[1])
    };
    let (folder, before) = (base.join(name), base.join(former));
    if !folder.exists() && before.is_dir() { before } else { folder }
}

/// `2026-11-04 23.59 Recording 1`: the date in local time, then the name given on the console.
pub fn readable_name(created_ms: Option<i64>, name: &str, tz: &TimeZone) -> String {
    let name = safe_name(name);
    let date = created_ms
        .and_then(|ms| Timestamp::from_millisecond(ms).ok())
        .map(|t| t.to_zoned(tz.clone()).strftime("%Y-%m-%d %H.%M").to_string());
    match date {
        Some(date) => format!("{date} {name}"),
        None => name,
    }
}

/// What a copy would do with one recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not on this computer yet.
    New,
    /// Already in the folder, with every file in place: it is not copied again.
    Copied,
    /// An earlier copy was interrupted: it continues where it stopped.
    Resume,
    /// A folder of that name exists for something else, so the copy gets another name.
    Renamed,
}

/// One recording of a copy, with where it comes from and where it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub uid: Option<i64>,
    pub uuid: Option<String>,
    pub name: String,
    pub created_ms: Option<i64>,
    pub duration_s: f64,
    /// Folder on the card, such as `RODECaster/1 - 4 Nov 2026`.
    pub source: String,
    /// Name of the folder on this computer.
    pub target_name: String,
    pub target: PathBuf,
    pub status: Status,
}

/// The folders of `base` that hold a copy of a console recording, by its identity.
pub fn copied_index(base: &Path) -> HashMap<String, PathBuf> {
    let mut found = HashMap::new();
    let Ok(entries) = fs::read_dir(base) else { return found };
    for entry in entries.filter_map(Result::ok) {
        let dir = entry.path();
        if let Some(note) = read_note(&dir)
            && note.origin == Origin::Console
            && let Some(uuid) = note.uuid
            && complete(&dir, &note.files)
        {
            found.insert(uuid, dir);
        }
    }
    found
}

fn complete(dir: &Path, files: &[NoteFile]) -> bool {
    !files.is_empty()
        && files.iter().all(|f| fs::metadata(dir.join(&f.relative)).is_ok_and(|m| m.len() == f.size))
}

/// Whether `dir` holds an unfinished copy of the recording `uuid`: its note names it, or it has
/// partial files and no note.
fn continues(dir: &Path, uuid: Option<&str>) -> bool {
    match read_note(dir) {
        Some(note) => note.uuid.is_some() && note.uuid.as_deref() == uuid,
        None => has_partial(dir, 1),
    }
}

fn has_partial(dir: &Path, depth: usize) -> bool {
    let Ok(entries) = fs::read_dir(dir) else { return false };
    entries.filter_map(Result::ok).any(|e| {
        let path = e.path();
        if path.is_dir() {
            depth < 3 && has_partial(&path, depth + 1)
        } else {
            path.extension().is_some_and(|x| x == "part")
        }
    })
}

/// Plans the copy of `recordings` into `base`: the readable name of each folder, and whether it is
/// new, already there, to be resumed or renamed because something else has that name.
pub fn plan(recordings: &[Recording], base: &Path, tz: &TimeZone) -> Vec<Plan> {
    let index = copied_index(base);
    let mut taken: Vec<String> = Vec::new();
    recordings
        .iter()
        .filter_map(|r| {
            let folder = r.folder.clone()?;
            let wanted = readable_name(r.created_ms, &r.name, tz);
            let existing = r.uuid.as_ref().and_then(|u| index.get(u)).cloned();
            let dir = base.join(&wanted);
            let is_taken = taken.contains(&wanted);
            let (target_name, status) = if let Some(dir) = existing {
                (dir.file_name()?.to_string_lossy().into_owned(), Status::Copied)
            } else if !is_taken && !dir.exists() {
                (wanted.clone(), Status::New)
            } else if !is_taken && continues(&dir, r.uuid.as_deref()) {
                (wanted.clone(), Status::Resume)
            } else {
                (free_taken(base, &wanted, &taken), Status::Renamed)
            };
            taken.push(target_name.clone());
            Some(Plan {
                uid: r.uid,
                uuid: r.uuid.clone(),
                name: r.name.clone(),
                created_ms: r.created_ms,
                duration_s: r.duration_s.unwrap_or(0.0),
                source: format!("{RECORDINGS_DIR}/{folder}"),
                target: base.join(&target_name),
                target_name,
                status,
            })
        })
        .collect()
}

fn free_taken(base: &Path, wanted: &str, taken: &[String]) -> String {
    (2..1000)
        .map(|i| format!("{wanted} ({i})"))
        .find(|name| !taken.contains(name) && !base.join(name).exists())
        .unwrap_or_else(|| format!("{wanted} (copy)"))
}

/// Batch that copies the plans that are not already on this computer.
pub fn request(id: BatchId, plans: &[Plan]) -> crate::transfers::BatchRequest {
    copy_trees_from_sd_request(
        id,
        plans
            .iter()
            .filter(|p| p.status != Status::Copied)
            .map(|p| CopyTree { source: p.source.clone(), destination: p.target.clone(), resume: true })
            .collect(),
    )
}

/// What the interface needs to say about a copy in progress.
#[derive(Clone, Debug, PartialEq)]
pub enum RowState {
    Waiting,
    Copying,
    Verifying,
    Done,
    /// Already on this computer, not copied again.
    Kept,
    Failed(String),
    Cancelled,
}

/// Speed and time left, from the bytes copied so far.
#[derive(Clone, Debug, Default)]
pub struct Estimator {
    window: Vec<(Instant, u64)>,
}

const WINDOW: Duration = Duration::from_secs(6);

impl Estimator {
    pub fn add(&mut self, at: Instant, bytes: u64) {
        self.window.push((at, bytes));
        self.window.retain(|(t, _)| at.saturating_duration_since(*t) <= WINDOW);
    }

    /// Bytes per second over the last few seconds, `None` before there is enough to tell.
    pub fn speed(&self) -> Option<f64> {
        let (first, last) = (self.window.first()?, self.window.last()?);
        let seconds = last.0.saturating_duration_since(first.0).as_secs_f64();
        (seconds >= 0.8 && last.1 > first.1).then(|| (last.1 - first.1) as f64 / seconds)
    }

    pub fn seconds_left(&self, remaining: u64) -> Option<u64> {
        self.speed().map(|s| (remaining as f64 / s).ceil() as u64)
    }
}

pub fn speed_text(bytes_per_second: f64) -> String {
    format!("{}/s", crate::pages::settings::size_text(bytes_per_second as u64))
}

pub fn left_text(seconds: u64) -> String {
    match seconds {
        0..=5 => tr!("A few seconds left"),
        6..=59 => tr!("About {s} s left", s = seconds.div_ceil(5) * 5),
        60..=3599 => tr!("About {m} min left", m = seconds.div_ceil(60)),
        _ => tr!(
            "About {h} h {m} min left",
            h = seconds / 3600,
            m = format!("{:02}", (seconds % 3600).div_ceil(60) % 60)
        ),
    }
}

/// One recording of a running copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub plan: Plan,
    pub state: RowState,
    pub done: u64,
    pub total: u64,
}

/// A copy being followed from the updates of its batch.
#[derive(Debug)]
pub struct Session {
    pub id: BatchId,
    pub rows: Vec<Row>,
    /// Index of the batch item of each row (rows already on this computer have none).
    items: Vec<Option<usize>>,
    pub stage: Option<Stage>,
    pub estimator: Estimator,
    pub finished: Option<BatchStatus>,
    pub warning: Option<String>,
    pub started: Instant,
}

impl Session {
    pub fn new(id: BatchId, plans: Vec<Plan>) -> Session {
        let mut next = 0;
        let items = plans
            .iter()
            .map(|p| {
                (p.status != Status::Copied).then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        let rows = plans
            .into_iter()
            .map(|plan| {
                let state = if plan.status == Status::Copied { RowState::Kept } else { RowState::Waiting };
                Row { plan, state, done: 0, total: 0 }
            })
            .collect();
        Session {
            id,
            rows,
            items,
            stage: None,
            estimator: Estimator::default(),
            finished: None,
            warning: None,
            started: Instant::now(),
        }
    }

    fn row_of(&mut self, item: usize) -> Option<&mut Row> {
        let at = self.items.iter().position(|i| *i == Some(item))?;
        self.rows.get_mut(at)
    }

    /// Follows one update; returns whether it belonged to this session.
    pub fn update(&mut self, update: &BatchUpdate, now: Instant) -> bool {
        match update {
            BatchUpdate::Stage { id, stage } if *id == self.id => self.stage = Some(*stage),
            BatchUpdate::Item { id, index, state, .. } if *id == self.id => {
                if let Some(row) = self.row_of(*index) {
                    row.state = match state {
                        ItemState::Pending | ItemState::Preparing => RowState::Waiting,
                        ItemState::Copying => RowState::Copying,
                        ItemState::Verifying => RowState::Verifying,
                        ItemState::Done => RowState::Done,
                        ItemState::Failed(why) => RowState::Failed(why.clone()),
                        ItemState::Cancelled => RowState::Cancelled,
                    };
                }
            }
            BatchUpdate::Progress { id, index, done, total } if *id == self.id => {
                if let Some(row) = self.row_of(*index) {
                    row.done = *done;
                    row.total = *total;
                }
                let bytes = self.bytes_done();
                self.estimator.add(now, bytes);
            }
            BatchUpdate::Finished(report) if report.id == self.id => self.finish(report),
            _ => return false,
        }
        true
    }

    fn finish(&mut self, report: &BatchReport) {
        self.finished = Some(report.status.clone());
        self.warning = report.warning.clone();
        for (at, item) in self.items.clone().into_iter().enumerate() {
            let (Some(item), Some(row)) = (item, self.rows.get_mut(at)) else { continue };
            let Some(item_report) = report.items.get(item) else { continue };
            if let ItemOutput::Tree(files) = &item_report.output {
                row.done = files.iter().map(|f| f.copied.size).sum();
                row.total = row.done;
            }
            if item_report.state == ItemState::Done
                && let ItemOutput::Tree(files) = &item_report.output
                && files.iter().all(|f| f.kept)
            {
                row.state = RowState::Kept;
            }
        }
        if let BatchStatus::Failed(why) = &report.status {
            for row in &mut self.rows {
                if matches!(row.state, RowState::Waiting | RowState::Copying | RowState::Verifying) {
                    row.state = RowState::Failed(why.clone());
                }
            }
        }
    }

    /// Bytes copied so far, over every recording.
    pub fn bytes_done(&self) -> u64 {
        self.rows
            .iter()
            .filter(|r| r.state != RowState::Kept || r.total > 0)
            .map(|r| if r.state == RowState::Done { r.total.max(r.done) } else { r.done })
            .sum()
    }

    /// Bytes still to copy: what is known of the recordings started, and an estimate for the others
    /// from the audio they hold, at the rate of the ones seen.
    pub fn bytes_left(&self) -> u64 {
        let mut seen_bytes = 0u64;
        let mut seen_seconds = 0.0f64;
        let mut left = 0u64;
        let mut unknown_seconds = 0.0f64;
        for r in &self.rows {
            match r.state {
                RowState::Kept | RowState::Failed(_) | RowState::Cancelled => {}
                RowState::Done => {
                    seen_bytes += r.total;
                    seen_seconds += r.plan.duration_s;
                }
                RowState::Waiting | RowState::Copying | RowState::Verifying if r.total == 0 => {
                    unknown_seconds += r.plan.duration_s;
                }
                RowState::Waiting => unknown_seconds += r.plan.duration_s,
                RowState::Copying | RowState::Verifying => {
                    seen_bytes += r.total;
                    seen_seconds += r.plan.duration_s;
                    left += r.total.saturating_sub(r.done);
                }
            }
        }
        let rate = if seen_seconds > 0.0 { seen_bytes as f64 / seen_seconds } else { 0.0 };
        left + (unknown_seconds * rate) as u64
    }

    /// Progress of the whole copy, from 0 to 1.
    pub fn fraction(&self) -> f32 {
        let (done, left) = (self.bytes_done(), self.bytes_left());
        if done + left == 0 {
            return if self.finished.is_some() { 1.0 } else { 0.0 };
        }
        (done as f64 / (done + left) as f64) as f32
    }

    pub fn speed(&self) -> Option<f64> {
        self.estimator.speed()
    }

    pub fn seconds_left(&self) -> Option<u64> {
        self.estimator.seconds_left(self.bytes_left())
    }

    /// Recordings copied and checked by this session.
    pub fn done_count(&self) -> usize {
        self.rows.iter().filter(|r| r.state == RowState::Done).count()
    }

    /// Writes the note of each recording the batch copied, so that it is recognised next time.
    pub fn write_notes(&self, report: &BatchReport) -> Vec<String> {
        let mut problems = Vec::new();
        for (at, item) in self.items.iter().enumerate() {
            let (Some(item), Some(row)) = (item, self.rows.get(at)) else { continue };
            let Some(item_report) = report.items.get(*item) else { continue };
            let ItemOutput::Tree(files) = &item_report.output else { continue };
            if item_report.state != ItemState::Done {
                continue;
            }
            let note = note_for(&row.plan, files);
            if let Err(e) = write_note(&row.plan.target, &note) {
                problems.push(format!("{}: {e}", row.plan.target_name));
            }
        }
        problems
    }
}

fn note_for(plan: &Plan, files: &[TreeCopy]) -> Note {
    Note {
        origin: Origin::Console,
        name: plan.name.clone(),
        uuid: plan.uuid.clone(),
        created_ms: plan.created_ms,
        files: files
            .iter()
            .map(|f| NoteFile {
                relative: f.relative.clone(),
                size: f.copied.size,
                sha256: f.copied.sha256.clone(),
            })
            .collect(),
    }
}

/// The items of a request, for tests and logs.
pub fn trees(request: &crate::transfers::BatchRequest) -> Vec<&CopyTree> {
    request
        .items
        .iter()
        .filter_map(|i| match i {
            Item::CopyTree(t) => Some(t),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::transfer::Copied;

    fn recording(uid: i64, name: &str, uuid: &str, created_ms: i64) -> Recording {
        Recording {
            uid: Some(uid),
            name: name.into(),
            uuid: Some(uuid.into()),
            path: Some(format!("/Application/sd-card-mount/RODECaster/{uid} - 4 Nov 2026/Stereo Mix.wav")),
            folder: Some(format!("{uid} - 4 Nov 2026")),
            created_ms: Some(created_ms),
            duration_s: Some(100.0),
        }
    }

    #[test]
    fn names_read_as_date_then_name() {
        let tz = TimeZone::UTC;
        assert_eq!(
            readable_name(Some(1_793_750_373_509), "Recording 1", &tz),
            "2026-11-03 23.59 Recording 1"
        );
        assert_eq!(
            readable_name(Some(1_793_750_373_509), "Live: part/2", &tz),
            "2026-11-03 23.59 Live part 2"
        );
        assert_eq!(readable_name(None, "Recording 1", &tz), "Recording 1");
        assert_eq!(readable_name(Some(i64::MAX), "A", &tz), "A");
    }

    #[test]
    fn a_new_recording_gets_its_readable_folder() {
        let base = tempfile::tempdir().expect("temp dir");
        let list = [recording(1, "Recording 1", "aa", 1_793_750_373_509)];
        let plans = plan(&list, base.path(), &TimeZone::UTC);
        assert_eq!(plans[0].target_name, "2026-11-03 23.59 Recording 1");
        assert_eq!(plans[0].status, Status::New);
        assert_eq!(plans[0].source, "RODECaster/1 - 4 Nov 2026");
    }

    #[test]
    fn a_recording_already_copied_is_recognised_even_in_a_renamed_folder() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = base.path().join("My interview");
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join("Stereo Mix.wav"), vec![0u8; 10]).expect("file");
        let note = Note {
            origin: Origin::Console,
            uuid: Some("aa".into()),
            files: vec![NoteFile { relative: "Stereo Mix.wav".into(), size: 10, sha256: "x".into() }],
            ..Note::default()
        };
        write_note(&dir, &note).expect("note");
        let list = [
            recording(1, "Recording 1", "aa", 1_793_750_373_509),
            recording(2, "Other", "bb", 1_793_750_373_509),
        ];
        let plans = plan(&list, base.path(), &TimeZone::UTC);
        assert_eq!((plans[0].status, plans[0].target_name.as_str()), (Status::Copied, "My interview"));
        assert_eq!(plans[1].status, Status::New);
        let batch = request(ID_BASE, &plans);
        assert_eq!(trees(&batch).len(), 1, "a recording already there is not copied again");
        fs::write(dir.join("Stereo Mix.wav"), vec![0u8; 3]).expect("changed");
        assert_eq!(
            plan(&list, base.path(), &TimeZone::UTC)[0].status,
            Status::New,
            "a changed file is not trusted"
        );
    }

    #[test]
    fn a_name_taken_by_something_else_is_never_reused() {
        let base = tempfile::tempdir().expect("temp dir");
        fs::create_dir_all(base.path().join("2026-11-03 23.59 Recording 1")).expect("dir");
        let list = [
            recording(1, "Recording 1", "aa", 1_793_750_373_509),
            recording(9, "Recording 1", "cc", 1_793_750_373_509),
        ];
        let plans = plan(&list, base.path(), &TimeZone::UTC);
        assert_eq!(plans[0].target_name, "2026-11-03 23.59 Recording 1 (2)");
        assert_eq!(plans[0].status, Status::Renamed);
        assert_eq!(plans[1].target_name, "2026-11-03 23.59 Recording 1 (3)");
    }

    #[test]
    fn an_interrupted_copy_continues_in_the_same_folder() {
        let base = tempfile::tempdir().expect("temp dir");
        let dir = base.path().join("2026-11-03 23.59 Recording 1");
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join("Stereo Mix.wav.part"), b"abc").expect("partial");
        let plans =
            plan(&[recording(1, "Recording 1", "aa", 1_793_750_373_509)], base.path(), &TimeZone::UTC);
        assert_eq!(
            (plans[0].status, plans[0].target_name.as_str()),
            (Status::Resume, "2026-11-03 23.59 Recording 1")
        );
    }

    #[test]
    fn speed_and_time_left_need_a_few_seconds_of_data() {
        let t0 = Instant::now();
        let mut e = Estimator::default();
        e.add(t0, 0);
        assert_eq!(e.speed(), None);
        e.add(t0 + Duration::from_millis(500), 10_000_000);
        assert_eq!(e.speed(), None);
        e.add(t0 + Duration::from_secs(2), 40_000_000);
        assert_eq!(e.speed().map(|s| s.round()), Some(20_000_000.0));
        assert_eq!(e.seconds_left(100_000_000), Some(5));
        assert_eq!(left_text(3), "A few seconds left");
        assert_eq!(left_text(42), "About 45 s left");
        assert_eq!(left_text(125), "About 3 min left");
        assert_eq!(left_text(7300), "About 2 h 02 min left");
        assert_eq!(speed_text(38_000_000.0), "38.0 MB/s");
    }

    fn plans_for_session() -> Vec<Plan> {
        let base = Path::new("/dest");
        ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, n)| Plan {
                uid: Some(i as i64),
                uuid: Some(n.to_string()),
                name: n.to_string(),
                created_ms: None,
                duration_s: 100.0,
                source: format!("RODECaster/{n}"),
                target_name: n.to_string(),
                target: base.join(n),
                status: if i == 1 { Status::Copied } else { Status::New },
            })
            .collect()
    }

    #[test]
    fn a_session_follows_the_batch_and_estimates_the_rest() {
        let mut s = Session::new(ID_BASE, plans_for_session());
        assert_eq!(s.rows[1].state, RowState::Kept);
        let now = Instant::now();
        let id = ID_BASE;
        assert!(s.update(&BatchUpdate::Item { id, index: 0, total: 2, state: ItemState::Copying }, now));
        assert!(s.update(&BatchUpdate::Progress { id, index: 0, done: 50, total: 200 }, now));
        assert_eq!(s.rows[0].state, RowState::Copying);
        assert_eq!(s.bytes_left(), 150 + 200, "the other recording lasts as long, so it weighs as much");
        assert!(s.update(&BatchUpdate::Item { id, index: 1, total: 2, state: ItemState::Copying }, now));
        assert_eq!(s.rows[2].state, RowState::Copying, "the batch counts only the recordings it copies");
        assert!(!s.update(&BatchUpdate::Stage { id: 7, stage: Stage::Copying }, now));
        assert!((s.fraction() - 50.0 / 400.0).abs() < 1e-6);
    }

    #[test]
    fn a_failed_batch_fails_what_was_waiting_and_notes_are_written_for_what_was_copied() {
        let base = tempfile::tempdir().expect("temp dir");
        let mut plans = plans_for_session();
        plans[0].target = base.path().join("a");
        fs::create_dir_all(&plans[0].target).expect("dir");
        let mut s = Session::new(ID_BASE, plans);
        let copied = Copied { size: 200, sha256: "abc".into(), resumed_from: 0 };
        let report = BatchReport {
            id: ID_BASE,
            status: BatchStatus::Failed("1 of 2 operations failed: the card went away".into()),
            items: vec![
                crate::transfers::ItemReport {
                    state: ItemState::Done,
                    output: ItemOutput::Tree(vec![TreeCopy {
                        relative: "Stereo Mix.wav".into(),
                        path: base.path().join("a/Stereo Mix.wav"),
                        copied,
                        kept: false,
                    }]),
                },
                crate::transfers::ItemReport {
                    state: ItemState::Failed("x".into()),
                    output: ItemOutput::None,
                },
            ],
            warning: None,
            applied: vec![],
            skipped: vec![],
            inverse: None,
        };
        assert!(s.update(&BatchUpdate::Finished(report.clone()), Instant::now()));
        assert_eq!(s.rows[2].state, RowState::Failed("1 of 2 operations failed: the card went away".into()));
        assert!(s.write_notes(&report).is_empty());
        let note = read_note(&base.path().join("a")).expect("note");
        assert_eq!(note.files[0].sha256, "abc");
        assert_eq!(note.origin, Origin::Console);
    }

    #[test]
    fn settings_come_back_as_they_were_saved() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("recordings.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let saved = Settings {
            folder: Some("/music/x".into()),
            format: "MP3".into(),
            every_channel: true,
            ..Settings::default()
        };
        saved.save(&path).expect("save");
        assert_eq!(Settings::load(&path), saved);
        fs::write(&path, "{").expect("broken");
        assert_eq!(Settings::load(&path), Settings::default());
    }
}
