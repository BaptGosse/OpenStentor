//! The console's recorder, its storage volumes, the player and the recordings it holds.
//!
//! Reads are defensive: a missing node, field or bad number gives `None` or an empty list.
//! Writes are limited to the record button, pressed then released like the hardware button,
//! the recorder requests, the marker request and the player. Deleting a recording is here too,
//! but only as a request that the guard lets through with a permit, after the person agreed.
//! Erasing, ejecting, formatting and the transfer modes are deliberately absent.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use openstentor_i18n::tr_noop;
use openstentor_protocol::{Change, Node, Value};

use crate::codes::{Coded, coded_enum};

/// Storage slot of a `SYSTEM/STORAGEVOLUME`, from its position (seen on firmware 1.7.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeKind {
    Sd,
    Usb,
    Internal,
    Unknown,
}

impl VolumeKind {
    pub fn from_index(index: usize) -> Self {
        match index {
            0 => VolumeKind::Sd,
            1 => VolumeKind::Usb,
            2 => VolumeKind::Internal,
            _ => VolumeKind::Unknown,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            VolumeKind::Sd => tr_noop!("SD card"),
            VolumeKind::Usb => tr_noop!("USB drive"),
            VolumeKind::Internal => tr_noop!("Internal"),
            VolumeKind::Unknown => tr_noop!("Storage"),
        }
    }

    /// [`VolumeKind::label`] in the language in force, for the screen.
    pub fn shown(self) -> String {
        openstentor_i18n::translate("", self.label())
    }
}

/// `storageVolumeState`, `capacity|free|inserted|mounted|formatted`, sizes in bytes.
///
/// The three flags follow the order of the properties `Inserted`, `Mounted` and `Formatted`
/// (likely). A card in place reads `1|1|1`, a card lent to the computer `1|0|0`, an ejected card
/// or an empty slot `0|0|0`, the internal storage `0|1|1`. The volume is usable when it is
/// mounted and formatted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VolumeState {
    pub capacity: Option<u64>,
    pub free: Option<u64>,
    pub inserted: Option<bool>,
    pub mounted: Option<bool>,
    pub formatted: Option<bool>,
}

impl VolumeState {
    /// Mounted and formatted: recordings can be read and written.
    pub fn usable(&self) -> bool {
        self.mounted == Some(true) && self.formatted == Some(true)
    }
}

fn field_flag(text: Option<&str>) -> Option<bool> {
    match text?.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

/// Parses `storageVolumeState`; `None` for an empty string.
pub fn parse_volume_state(text: &str) -> Option<VolumeState> {
    if text.trim().is_empty() {
        return None;
    }
    let parts: Vec<&str> = text.split('|').collect();
    let number = |i: usize| parts.get(i).and_then(|p| p.trim().parse::<u64>().ok());
    Some(VolumeState {
        capacity: number(0),
        free: number(1),
        inserted: field_flag(parts.get(2).copied()),
        mounted: field_flag(parts.get(3).copied()),
        formatted: field_flag(parts.get(4).copied()),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Volume {
    pub index: usize,
    pub kind: VolumeKind,
    pub path: Vec<usize>,
    pub capacity: u64,
    pub free: u64,
    pub present: bool,
    pub is_rec_destination: bool,
    /// `storageVolumeEject`: the volume was dismounted by request; stays true until written back.
    pub eject_requested: bool,
    pub state: Option<VolumeState>,
}

impl Volume {
    /// Whether the volume can be used: present, and not lent to the computer.
    pub fn usable(&self) -> bool {
        self.present && self.state.is_none_or(|s| s.usable())
    }

    /// The card is in the console but lent to the computer, which cannot record meanwhile.
    pub fn lent(&self) -> bool {
        self.state.is_some_and(|s| s.inserted == Some(true) && s.mounted == Some(false))
    }

    pub fn used(&self) -> u64 {
        self.capacity.saturating_sub(self.free)
    }

    pub fn used_fraction(&self) -> f32 {
        if self.capacity == 0 {
            return 0.0;
        }
        (self.used() as f64 / self.capacity as f64) as f32
    }
}

fn int(node: Option<&Node>, key: &str) -> Option<i64> {
    node?.prop(key)?.as_i64()
}

fn flag(node: Option<&Node>, key: &str) -> Option<bool> {
    node?.prop(key)?.as_bool()
}

pub fn volumes(tree: &Node) -> Vec<Volume> {
    let Some((sys_path, sys)) = tree.find("SYSTEM") else { return Vec::new() };
    sys.children_named("STORAGEVOLUME")
        .enumerate()
        .map(|(index, (child, v))| {
            let state = v.prop("storageVolumeState").and_then(Value::as_str).and_then(parse_volume_state);
            let direct = |key: &str| int(Some(v), key).and_then(|n| u64::try_from(n).ok()).unwrap_or(0);
            let (capacity, free) = state
                .and_then(|s| Some((s.capacity?, s.free.unwrap_or(0))))
                .filter(|(c, _)| *c > 0)
                .unwrap_or_else(|| (direct("storageVolumeCapacity"), direct("storageVolumeFree")));
            let free = free.min(capacity);
            let mut path = sys_path.clone();
            path.push(child);
            Volume {
                index,
                kind: VolumeKind::from_index(index),
                path,
                capacity,
                free,
                present: capacity > 0,
                is_rec_destination: flag(Some(v), "storageVolumeRecDestination").unwrap_or(false),
                eject_requested: flag(Some(v), "storageVolumeEject").unwrap_or(false),
                state,
            }
        })
        .collect()
}

/// The present volume the console records to.
pub fn destination(tree: &Node) -> Option<Volume> {
    volumes(tree).into_iter().find(|v| v.present && v.is_rec_destination)
}

/// The leading fields of `recordingContent`, `name|uuid|path||created_ms|duration_s|...`.
///
/// Only the first six fields are understood; the rest are kept in `extra` as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingContent {
    pub name: Option<String>,
    pub uuid: Option<String>,
    pub path: Option<String>,
    pub created_ms: Option<i64>,
    pub duration_s: Option<f64>,
    pub extra: Vec<String>,
}

fn non_empty(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

/// Parses `recordingContent`; `None` for an empty string.
pub fn parse_recording_content(text: &str) -> Option<RecordingContent> {
    if text.trim().is_empty() {
        return None;
    }
    let parts: Vec<&str> = text.split('|').collect();
    let get = |i: usize| parts.get(i).copied();
    Some(RecordingContent {
        name: non_empty(get(0)),
        uuid: non_empty(get(1)),
        path: non_empty(get(2)),
        created_ms: get(4).and_then(|p| p.trim().parse::<i64>().ok()).filter(|ms| *ms > 0),
        duration_s: get(5).and_then(|p| p.trim().parse::<f64>().ok()).filter(|d| d.is_finite() && *d >= 0.0),
        extra: parts.iter().skip(6).map(|p| p.to_string()).collect(),
    })
}

/// Folder holding `path` on the console, such as `1 - 4 Nov 2026`.
pub fn folder_of(path: &str) -> Option<String> {
    let mut parts = path.trim_end_matches('/').rsplit('/');
    parts.next()?;
    non_empty(parts.next())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub uid: Option<i64>,
    pub name: String,
    pub uuid: Option<String>,
    pub path: Option<String>,
    pub folder: Option<String>,
    /// Creation time, milliseconds since the Unix epoch.
    pub created_ms: Option<i64>,
    pub duration_s: Option<f64>,
}

pub fn recordings(tree: &Node) -> Vec<Recording> {
    let Some((_, list)) = tree.find("RECORDINGS") else { return Vec::new() };
    list.children_named("RECORDING")
        .map(|(i, r)| {
            let uid = int(Some(r), "recordingUID");
            let content = r
                .prop("recordingContent")
                .and_then(Value::as_str)
                .and_then(parse_recording_content)
                .unwrap_or_default();
            let fallback = openstentor_i18n::tr!("Recording {number}", number = uid.unwrap_or(i as i64 + 1));
            Recording {
                uid,
                name: content.name.unwrap_or(fallback),
                uuid: content.uuid,
                folder: content.path.as_deref().and_then(folder_of),
                path: content.path,
                created_ms: content.created_ms,
                duration_s: content.duration_s,
            }
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals {
    pub count: Option<i64>,
    pub duration_s: Option<f64>,
}

pub fn totals(tree: &Node) -> Totals {
    let list = tree.find("RECORDINGS").map(|(_, n)| n);
    Totals {
        count: int(list, "recordingTotalCount"),
        duration_s: list.and_then(|n| n.prop("recordingTotalDuration")).and_then(Value::as_f64),
    }
}

coded_enum! {
    /// `recordState`.
    pub enum RecorderState {
        0 => Idle, tr_noop!("Stopped"), Confirmed;
        1 => Paused, tr_noop!("Paused"), Confirmed;
        2 => Recording, tr_noop!("Recording"), Confirmed;
        /// There is no storage to record to, for example after the card was ejected.
        3 => Unavailable, tr_noop!("No storage"), Confirmed;
    }
}

impl Default for RecorderState {
    /// The state of a console that does not report one.
    fn default() -> Self {
        RecorderState::Unknown(-1)
    }
}

impl RecorderState {
    pub fn is_running(self) -> bool {
        matches!(self, RecorderState::Recording | RecorderState::Paused)
    }
}

/// True while the console records or holds a paused recording. State 3, a console without storage to
/// record on, is not a recording.
pub fn is_recording(tree: &Node) -> bool {
    recorder(tree).state.is_running()
}

/// Counts the time of a recording, which the console does not push while it records
/// (`recordTimeMs` stays at 0).
///
/// Tell it each recorder state seen, with the current `Instant`. It starts at 0 when a recording
/// begins, counts while recording, freezes while paused and resumes, and goes back to 0 when the
/// recorder stops or has no storage. A `recordTimeMs` larger than the count wins. A recording that
/// began before the application connected has an unknown start: the console's value is taken when
/// it is not 0, else the count starts from the moment the recording was first seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecorderClock {
    phase: ClockPhase,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ClockPhase {
    #[default]
    Stopped,
    Counting {
        since: Instant,
        base_ms: i64,
    },
    Paused {
        at_ms: i64,
    },
}

impl RecorderClock {
    pub fn new() -> Self {
        Self::default()
    }

    fn count(since: Instant, base_ms: i64, now: Instant) -> i64 {
        let passed = now.saturating_duration_since(since).as_millis();
        base_ms.saturating_add(i64::try_from(passed).unwrap_or(i64::MAX))
    }

    /// Takes the state and `recordTimeMs` just seen; gives the elapsed milliseconds.
    pub fn observe(&mut self, state: RecorderState, console_ms: i64, now: Instant) -> i64 {
        let console_ms = console_ms.max(0);
        match state {
            RecorderState::Recording => {
                let (since, base_ms) = match self.phase {
                    ClockPhase::Stopped => (now, console_ms),
                    ClockPhase::Paused { at_ms } => (now, at_ms.max(console_ms)),
                    ClockPhase::Counting { since, base_ms } => {
                        let counted = Self::count(since, base_ms, now);
                        if console_ms > counted { (now, console_ms) } else { (since, base_ms) }
                    }
                };
                self.phase = ClockPhase::Counting { since, base_ms };
                Self::count(since, base_ms, now)
            }
            RecorderState::Paused => {
                let at_ms = match self.phase {
                    ClockPhase::Stopped => console_ms,
                    ClockPhase::Paused { at_ms } => at_ms.max(console_ms),
                    ClockPhase::Counting { since, base_ms } => {
                        Self::count(since, base_ms, now).max(console_ms)
                    }
                };
                self.phase = ClockPhase::Paused { at_ms };
                at_ms
            }
            _ => {
                self.phase = ClockPhase::Stopped;
                0
            }
        }
    }

    /// [`RecorderClock::observe`] on the state and the time read from the console's tree.
    pub fn observe_tree(&mut self, tree: &Node, now: Instant) -> i64 {
        let rec = tree.find("RECORDER").map(|(_, n)| n);
        let state = int(rec, "recordState").map(RecorderState::from_code).unwrap_or_default();
        self.observe(state, int(rec, "recordTimeMs").unwrap_or(0), now)
    }

    /// Whether the clock is counting, that is, a recording runs and is not paused.
    pub fn is_counting(&self) -> bool {
        matches!(self.phase, ClockPhase::Counting { .. })
    }
}

/// Writes the counted time into a copy of the console's tree, so that everything that reads
/// `recordTimeMs` through [`recorder`] shows it. Nothing is added when there is no recorder.
pub fn stamp_elapsed(tree: &mut Node, elapsed_ms: i64) {
    let Some((path, _)) = tree.find("RECORDER") else { return };
    if let Some(node) = tree.at_mut(&path) {
        node.set("recordTimeMs", Value::Int(i32::try_from(elapsed_ms).unwrap_or(i32::MAX)));
    }
}

coded_enum! {
    /// `requestRecordState`: what the host asks of the recorder. The console puts it back to
    /// [`RecordRequest::Idle`] within 5 ms.
    pub enum RecordRequest {
        0 => Stop, tr_noop!("Stop"), Confirmed;
        1 => Pause, tr_noop!("Pause"), Confirmed;
        2 => Record, tr_noop!("Record"), Confirmed;
        3 => Idle, tr_noop!("Idle"), Confirmed;
        255 => NoRequest, tr_noop!("No request yet"), Confirmed;
    }
}

coded_enum! {
    /// `systemRecButtonSetting`.
    pub enum RecordButton {
        0 => ShortPauses, tr_noop!("Short press pauses, long press stops"), Confirmed;
        1 => ShortStops, tr_noop!("Short press stops, long press pauses"), Confirmed;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recorder {
    pub state: RecorderState,
    pub state_code: Option<i64>,
    pub requested: Option<RecordRequest>,
    pub elapsed_ms: i64,
    pub bytes_per_second: Option<u64>,
    pub destination: Option<VolumeKind>,
    /// Recording time left on the destination at the current data rate.
    pub remaining_s: Option<u64>,
    pub button_pressed: bool,
}

pub fn recorder(tree: &Node) -> Recorder {
    let rec = tree.find("RECORDER").map(|(_, n)| n);
    let code = int(rec, "recordState");
    let bytes_per_second =
        int(rec, "recordBytesPerSecond").and_then(|b| u64::try_from(b).ok()).filter(|b| *b > 0);
    let target = destination(tree);
    Recorder {
        state: code.map(RecorderState::from_code).unwrap_or_default(),
        state_code: code,
        requested: rec.and_then(|n| RecordRequest::read(n, "requestRecordState")),
        elapsed_ms: int(rec, "recordTimeMs").unwrap_or(0).max(0),
        bytes_per_second,
        destination: target.as_ref().map(|v| v.kind),
        remaining_s: target.as_ref().zip(bytes_per_second).map(|(v, rate)| v.free / rate),
        button_pressed: flag(tree.find("RECBUTTON").map(|(_, n)| n), "recButtonPressed").unwrap_or(false),
    }
}

fn same_kind(current: Option<&Value>, on: bool) -> Value {
    match current {
        Some(Value::Bool(_)) => Value::Bool(on),
        _ => Value::Int(i32::from(on)),
    }
}

coded_enum! {
    /// `playerState`. Writing 1 while playing pauses and writing 2 while paused resumes (firmware
    /// 1.7.7); 3 is stored without a visible effect.
    #[derive(Default)]
    pub enum PlayerState {
        #[default]
        0 => Stopped, tr_noop!("Stopped"), Confirmed;
        1 => Paused, tr_noop!("Paused"), Confirmed;
        2 => Playing, tr_noop!("Playing"), Confirmed;
        3 => Stored, "Unknown (3)", Unknown;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub state: PlayerState,
    /// File loaded in the player, if any.
    pub path: Option<String>,
    /// Position in the file, from 0 to 1.
    pub progress: f64,
    /// Position in seconds (`playerCurrentPositionTime`).
    pub position_s: Option<f64>,
}

pub fn player(tree: &Node) -> Player {
    let node = tree.find("PLAYER").map(|(_, n)| n);
    let state = int(node, "playerState").map(PlayerState::from_code).unwrap_or_default();
    let path = node
        .and_then(|n| n.prop("playerFilePath"))
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty())
        .map(str::to_string);
    let progress = node
        .and_then(|n| n.prop("playerProgress"))
        .and_then(Value::as_f64)
        .filter(|p| p.is_finite())
        .map_or(0.0, |p| p.clamp(0.0, 1.0));
    let position_s = node
        .and_then(|n| n.prop("playerCurrentPositionTime"))
        .and_then(Value::as_f64)
        .filter(|p| p.is_finite() && *p >= 0.0);
    Player { state, path, progress, position_s }
}

fn player_write(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

/// Samples per second of the console's recordings, the unit of `playerJumpToSample`.
pub const SAMPLE_RATE: f64 = 48_000.0;

/// Seconds that the keys to go back and forward move by.
pub const SEEK_STEP_S: f64 = 10.0;

fn state_write(path: &[usize], code: i32) -> Change {
    player_write(path, "playerState", Value::Int(code))
}

/// What a press on the play key of the recording at `file` does: pauses it while it plays, resumes
/// it while it is paused, and otherwise loads it in the player when it is not the loaded one and
/// starts it, as the console's screen does.
pub fn play_writes(tree: &Node, file: &str) -> Vec<Change> {
    let Some((path, _)) = tree.find("PLAYER") else { return Vec::new() };
    if file.is_empty() {
        return Vec::new();
    }
    let current = player(tree);
    let loaded = current.path.as_deref() == Some(file);
    match (loaded, current.state) {
        (true, PlayerState::Playing) => vec![state_write(&path, 1)],
        (true, PlayerState::Paused) => vec![state_write(&path, 2)],
        _ => vec![player_write(&path, "playerFilePath", Value::String(file.into())), state_write(&path, 2)],
    }
}

/// Pauses the player; nothing unless it plays.
pub fn pause_writes(tree: &Node) -> Vec<Change> {
    let Some((path, _)) = tree.find("PLAYER") else { return Vec::new() };
    if player(tree).state == PlayerState::Playing { vec![state_write(&path, 1)] } else { Vec::new() }
}

/// Resumes the player from where it paused; nothing unless it is paused.
pub fn resume_writes(tree: &Node) -> Vec<Change> {
    let Some((path, _)) = tree.find("PLAYER") else { return Vec::new() };
    if player(tree).state == PlayerState::Paused { vec![state_write(&path, 2)] } else { Vec::new() }
}

/// Stops the player and unloads its file.
pub fn player_stop_writes(tree: &Node) -> Vec<Change> {
    let Some((path, _)) = tree.find("PLAYER") else { return Vec::new() };
    vec![state_write(&path, 0), player_write(&path, "playerFilePath", Value::String(String::new()))]
}

/// The recording the player has loaded, if the list holds it.
pub fn loaded_recording(tree: &Node) -> Option<Recording> {
    let path = player(tree).path?;
    recordings(tree).into_iter().find(|r| r.path.as_deref() == Some(path.as_str()))
}

/// Where the player stands in seconds: the console's clock, or the share of the duration.
pub fn position_of(player: &Player, duration_s: Option<f64>) -> f64 {
    player.position_s.unwrap_or_else(|| duration_s.map_or(0.0, |d| d * player.progress)).max(0.0)
}

/// Seconds to a sample index of the console's player, held between 0 and the duration when it is
/// known.
pub fn sample_at(seconds: f64, duration_s: Option<f64>) -> Option<i32> {
    if !seconds.is_finite() {
        return None;
    }
    let held = match duration_s.filter(|d| d.is_finite() && *d >= 0.0) {
        Some(d) => seconds.clamp(0.0, d),
        None => seconds.max(0.0),
    };
    Some(i32::try_from((held * SAMPLE_RATE).round() as i64).unwrap_or(i32::MAX))
}

/// Moves the loaded recording to `seconds`. Nothing when no recording is loaded or the time is not a
/// number. The flag of the trigger flips at each call, so that two jumps to the same place both count.
pub fn seek_write(tree: &Node, seconds: f64) -> Option<Change> {
    let (path, _) = tree.find("PLAYER")?;
    let current = player(tree);
    current.path.as_ref()?;
    let duration = loaded_recording(tree).and_then(|r| r.duration_s);
    let sample = sample_at(seconds, duration)?;
    Some(crate::controls::trigger_change(tree, &path, "playerJumpToSample", Value::Int(sample)))
}

/// Moves the loaded recording by `delta_s` seconds from where it stands, back when negative.
pub fn seek_by_write(tree: &Node, delta_s: f64) -> Option<Change> {
    let duration = loaded_recording(tree).and_then(|r| r.duration_s);
    seek_write(tree, position_of(&player(tree), duration) + delta_s)
}

/// Moves the loaded recording to `fraction` of its length, from 0 to 1. Nothing while its length is
/// not known.
pub fn seek_fraction_write(tree: &Node, fraction: f64) -> Option<Change> {
    let duration = loaded_recording(tree).and_then(|r| r.duration_s)?;
    seek_write(tree, duration * fraction.clamp(0.0, 1.0))
}

/// The request that deletes the recording `uid`: nothing when the list has no such recording. The
/// guard lets it through only with a [`crate::guard::Permit`] for
/// [`crate::guard::Danger::DeleteRecording`], given after the person agreed.
pub fn delete_write(tree: &Node, uid: i64) -> Option<Change> {
    let (path, _) = tree.find("RECORDINGS")?;
    recordings(tree).iter().any(|r| r.uid == Some(uid)).then(|| Change::PropertyChanged {
        path,
        name: "requestDeleteUID".into(),
        value: Value::Int(i32::try_from(uid).unwrap_or(i32::MAX)),
    })
}

/// Time after which a recording that is still listed counts as not deleted.
pub const DELETE_PATIENCE: Duration = Duration::from_secs(8);

/// What to do next with a series of deletions.
#[derive(Clone, Debug, PartialEq)]
pub enum DeleteStep {
    /// Send these writes, then ask again when the list changed.
    Send(Vec<Change>),
    /// The recording asked for is still listed.
    Wait,
    /// Every recording asked for is gone; the number that went.
    Done(usize),
    /// This recording did not disappear in time, or could not be asked for. The rest is dropped.
    Failed(i64),
}

/// Deletes recordings one at a time: the next request is made once the previous recording has left
/// the list of the console.
#[derive(Clone, Debug)]
pub struct DeleteQueue {
    rest: VecDeque<i64>,
    current: Option<(i64, Instant)>,
    deleted: usize,
}

impl DeleteQueue {
    pub fn new(uids: impl IntoIterator<Item = i64>) -> Self {
        DeleteQueue { rest: uids.into_iter().collect(), current: None, deleted: 0 }
    }

    /// The recording being deleted.
    pub fn current(&self) -> Option<i64> {
        self.current.map(|(uid, _)| uid)
    }

    /// Recordings still to ask for, not counting the current one.
    pub fn waiting(&self) -> usize {
        self.rest.len()
    }

    /// The next step on `tree`. A recording that plays is stopped first.
    pub fn next(&mut self, tree: &Node, now: Instant) -> DeleteStep {
        loop {
            if let Some((uid, since)) = self.current {
                if !recordings(tree).iter().any(|r| r.uid == Some(uid)) {
                    self.deleted += 1;
                    self.current = None;
                    continue;
                }
                if now.saturating_duration_since(since) >= DELETE_PATIENCE {
                    self.rest.clear();
                    self.current = None;
                    return DeleteStep::Failed(uid);
                }
                return DeleteStep::Wait;
            }
            let Some(uid) = self.rest.pop_front() else { return DeleteStep::Done(self.deleted) };
            let Some(request) = delete_write(tree, uid) else { continue };
            let mut writes = Vec::new();
            let loaded = player(tree);
            let mine = recordings(tree).into_iter().find(|r| r.uid == Some(uid));
            if loaded.state != PlayerState::Stopped
                && loaded.path.is_some()
                && mine.is_some_and(|r| r.path == loaded.path)
            {
                writes.extend(player_stop_writes(tree));
            }
            writes.push(request);
            self.current = Some((uid, now));
            return DeleteStep::Send(writes);
        }
    }
}

/// Holds (`down`) or releases the record button, like a hand on the real one: what a short and a
/// long press do depends on `systemRecButtonSetting`. To pause or to stop, whatever that setting,
/// use [`record_toggle_write`] and [`stop_write`].
pub fn record_button_write(tree: &Node, down: bool) -> Option<Change> {
    let (path, button) = tree.find("RECBUTTON")?;
    let value = same_kind(button.prop("recButtonPressed"), down);
    Some(Change::PropertyChanged { path, name: "recButtonPressed".into(), value })
}

/// Writes that press then release the record button, as if pushed on the console. While it
/// records, that pauses or stops, after `systemRecButtonSetting`.
///
/// `recButtonPressed` is an integer on firmware 1.7.7; a boolean property keeps its type.
pub fn record_press_writes(tree: &Node) -> Vec<Change> {
    let Some((path, button)) = tree.find("RECBUTTON") else { return Vec::new() };
    let current = button.prop("recButtonPressed");
    [true, false]
        .into_iter()
        .map(|on| Change::PropertyChanged {
            path: path.clone(),
            name: "recButtonPressed".into(),
            value: same_kind(current, on),
        })
        .collect()
}

/// Asks the recorder to stop, pause or record (`requestRecordState`), if that makes sense in
/// its current state: stop and pause need a running recording, and a recording needs somewhere
/// to go. `None` otherwise, and for the codes that are not requests.
pub fn request_write(tree: &Node, request: RecordRequest) -> Option<Change> {
    let state = recorder(tree);
    let allowed = match request {
        RecordRequest::Stop => state.state.is_running(),
        RecordRequest::Pause => state.state == RecorderState::Recording,
        RecordRequest::Record => {
            state.state == RecorderState::Paused
                || (state.state == RecorderState::Idle && state.destination.is_some())
        }
        _ => false,
    };
    if !allowed {
        return None;
    }
    let (path, _) = tree.find("RECORDER")?;
    Some(Change::PropertyChanged { path, name: "requestRecordState".into(), value: request.value() })
}

/// Starts a recording, pauses the one that runs or resumes the paused one, whatever the record key
/// of the console is set to do. `None` without storage to record to.
pub fn record_toggle_write(tree: &Node) -> Option<Change> {
    let request = match recorder(tree).state {
        RecorderState::Recording => RecordRequest::Pause,
        RecorderState::Paused | RecorderState::Idle => RecordRequest::Record,
        _ => return None,
    };
    request_write(tree, request)
}

/// Stops the running recording (`requestRecordState` = 0), as a long press on the record button
/// does. `None` unless the recorder is recording or paused.
pub fn stop_write(tree: &Node) -> Option<Change> {
    request_write(tree, RecordRequest::Stop)
}

pub use crate::mixes::RecordingMultitrack;

/// What the console records besides the stereo mix, and how its record key behaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordingOptions {
    pub multitrack: Option<RecordingMultitrack>,
    /// Tracks recorded without the channel processing (pre-fader only; decoded).
    pub bypass: Option<bool>,
    pub key: Option<RecordButton>,
}

pub fn options(tree: &Node) -> RecordingOptions {
    let outputs = crate::mixes::outputs(tree);
    RecordingOptions {
        multitrack: outputs.recording_multitrack,
        bypass: outputs.recording_processing_bypass,
        key: tree.find("SYSTEM").and_then(|(_, n)| RecordButton::read(n, "systemRecButtonSetting")),
    }
}

/// Sets `recordingMultitrackMode`. `None` for a code that has no name.
pub fn multitrack_write(tree: &Node, mode: RecordingMultitrack) -> Option<Change> {
    if !mode.is_known() {
        return None;
    }
    let (path, node) = tree.find("OUTPUT")?;
    let value = match node.prop("recordingMultitrackMode") {
        Some(Value::Double(_)) => Value::Double(mode.code() as f64),
        _ => mode.value(),
    };
    Some(Change::PropertyChanged { path, name: "recordingMultitrackMode".into(), value })
}

/// Sets `recordingProcessingBypass`.
pub fn bypass_write(tree: &Node, on: bool) -> Option<Change> {
    let (path, node) = tree.find("OUTPUT")?;
    let value = same_kind(node.prop("recordingProcessingBypass"), on);
    Some(Change::PropertyChanged { path, name: "recordingProcessingBypass".into(), value })
}

coded_enum! {
    /// `showControlLastError`.
    pub enum ShowError {
        0 => None, tr_noop!("No error"), Confirmed;
        /// Export impossible: no drive to write to.
        8 => NoDrive, tr_noop!("No drive to write to"), Likely;
    }
}

/// Progress of a show import, export or creation (`SHOWCONTROL`), read only.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShowControl {
    /// 0 to 1 (likely).
    pub progress: Option<f64>,
    pub last_error: Option<ShowError>,
    /// The console asks desktop apps to wait (likely).
    pub lockout: Option<bool>,
}

pub fn show_control(tree: &Node) -> ShowControl {
    let node = tree.find("SHOWCONTROL").map(|(_, n)| n);
    ShowControl {
        progress: node.and_then(|n| n.prop("showControlProgress")).and_then(Value::as_f64),
        last_error: node.and_then(|n| ShowError::read(n, "showControlLastError")),
        lockout: flag(node, "showControlLockoutCentral"),
    }
}

/// Requests a marker in the running recording (`requestDropMarker` = 1, likely). `None` unless
/// the recorder is running.
pub fn marker_write(tree: &Node) -> Option<Change> {
    if !recorder(tree).state.is_running() {
        return None;
    }
    let (path, _) = tree.find("RECORDER")?;
    Some(Change::PropertyChanged { path, name: "requestDropMarker".into(), value: Value::Int(1) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const SD: &str = "128171769856|128151715840|1|1|1";
    const CONTENT: &str = "Recording 1|00000000000000000000000000000001|/Application/sd-card-mount/RODECaster/1 - 4 Nov 2026/Stereo Mix.wav||1793750373509|7.44333|1|1|0|0|0|1|1|0";

    fn with(name: &str, props: &[(&str, Value)]) -> Node {
        let mut n = Node::new(name);
        for (k, v) in props {
            n.set(k, v.clone());
        }
        n
    }

    fn s(v: &str) -> Value {
        Value::String(v.into())
    }

    fn tree(record_state: i32) -> Node {
        let mut root = Node::new("Rodecaster");
        root.children.push(Node::new("PHYSICALINTERFACE"));
        root.children.push(with("RECBUTTON", &[("recButtonPressed", Value::Int(0))]));
        root.children.push(with(
            "RECORDER",
            &[
                ("recordState", Value::Int(record_state)),
                ("recordTimeMs", Value::Int(0)),
                ("requestRecordState", Value::Int(3)),
                ("requestDropMarker", Value::Int(0)),
                ("recordBytesPerSecond", Value::Int(384_000)),
            ],
        ));
        let mut sys = with("SYSTEM", &[("lastRecordingID", Value::Int(1))]);
        for (state, destination) in [(SD, true), ("0|0|0|0|0", false), ("5277638656|5241630720|0|1|1", false)]
        {
            sys.children.push(with(
                "STORAGEVOLUME",
                &[
                    ("storageVolumeName", Value::Int(0)),
                    ("storageVolumeCapacity", Value::Int(0)),
                    ("storageVolumeInserted", Value::Bool(false)),
                    ("storageVolumeRecDestination", Value::Bool(destination)),
                    ("storageVolumeState", s(state)),
                ],
            ));
        }
        root.children.push(sys);
        let mut list = with(
            "RECORDINGS",
            &[
                ("requestDeleteUID", Value::Int(0)),
                ("recordingTotalCount", Value::Int(1)),
                ("recordingTotalDuration", Value::Double(7.443333148956299)),
            ],
        );
        list.children
            .push(with("RECORDING", &[("recordingContent", s(CONTENT)), ("recordingUID", Value::Int(1))]));
        root.children.push(list);
        root
    }

    #[test]
    fn recording_options_are_read_and_written_in_their_own_kind() {
        let mut out = with(
            "OUTPUT",
            &[("recordingMultitrackMode", Value::Int(2)), ("recordingProcessingBypass", Value::Bool(false))],
        );
        out.set("outputMultiMode", Value::Int(0));
        let sys = with("SYSTEM", &[("systemRecButtonSetting", Value::Int(1))]);
        let mut root = Node::new("Rodecaster");
        root.children.push(out);
        root.children.push(sys);
        let o = options(&root);
        assert_eq!(o.multitrack, Some(RecordingMultitrack::PostFader));
        assert_eq!((o.bypass, o.key), (Some(false), Some(RecordButton::ShortStops)));
        assert_eq!(
            multitrack_write(&root, RecordingMultitrack::PreFader),
            Some(Change::PropertyChanged {
                path: vec![0],
                name: "recordingMultitrackMode".into(),
                value: Value::Int(1)
            })
        );
        assert_eq!(multitrack_write(&root, RecordingMultitrack::Unknown(9)), None);
        assert_eq!(
            bypass_write(&root, true),
            Some(Change::PropertyChanged {
                path: vec![0],
                name: "recordingProcessingBypass".into(),
                value: Value::Bool(true)
            })
        );
        assert_eq!(bypass_write(&Node::new("Rodecaster"), true), None);
    }

    #[test]
    fn a_card_lent_to_the_computer_is_not_usable_but_inserted() {
        let state = parse_volume_state("128171769856|128151715840|1|0|0").expect("state");
        let volume = Volume {
            index: 0,
            kind: VolumeKind::Sd,
            path: vec![0],
            capacity: 1,
            free: 1,
            present: true,
            is_rec_destination: true,
            eject_requested: false,
            state: Some(state),
        };
        assert!(volume.lent() && !volume.usable());
        assert!(!Volume { state: parse_volume_state(SD), ..volume }.lent());
    }

    #[test]
    fn volume_states_parse() {
        assert_eq!(
            parse_volume_state(SD),
            Some(VolumeState {
                capacity: Some(128_171_769_856),
                free: Some(128_151_715_840),
                inserted: Some(true),
                mounted: Some(true),
                formatted: Some(true),
            })
        );
        let internal = parse_volume_state("5277638656|5241630720|0|1|1").expect("internal");
        assert_eq!(internal.inserted, Some(false));
        assert!(internal.usable());
        assert_eq!(parse_volume_state("0|0|0|0|0").and_then(|s| s.capacity), Some(0));
        assert_eq!(parse_volume_state(""), None);
        let short = parse_volume_state("12|x").expect("partial");
        assert_eq!((short.capacity, short.free, short.mounted), (Some(12), None, None));
        let junk = parse_volume_state("-1|||2|yes").expect("junk");
        assert_eq!(junk, VolumeState::default());
    }

    #[test]
    fn recording_contents_parse() {
        let c = parse_recording_content(CONTENT).expect("content");
        assert_eq!(c.name.as_deref(), Some("Recording 1"));
        assert_eq!(c.uuid.as_deref(), Some("00000000000000000000000000000001"));
        assert_eq!(c.created_ms, Some(1_793_750_373_509));
        assert!((c.duration_s.expect("duration") - 7.44333).abs() < 1e-9);
        assert_eq!(c.extra.len(), 8);
        assert_eq!(folder_of(c.path.as_deref().expect("path")).as_deref(), Some("1 - 4 Nov 2026"));

        assert_eq!(parse_recording_content(""), None);
        let short = parse_recording_content("Only a name").expect("short");
        assert_eq!((short.name.as_deref(), short.path, short.created_ms), (Some("Only a name"), None, None));
        let bad = parse_recording_content("|x|/a.wav||soon|NaN|").expect("bad");
        assert_eq!((bad.name, bad.created_ms, bad.duration_s), (None, None, None));
        assert_eq!(folder_of("/a.wav"), None);
        assert_eq!(folder_of("noslash"), None);
    }

    #[test]
    fn volumes_follow_their_slot() {
        let v = volumes(&tree(0));
        assert_eq!(v.len(), 3);
        assert_eq!(
            v.iter().map(|v| v.kind).collect::<Vec<_>>(),
            [VolumeKind::Sd, VolumeKind::Usb, VolumeKind::Internal]
        );
        assert!(v[0].present && v[0].is_rec_destination);
        assert_eq!(v[0].path, vec![3, 0]);
        assert_eq!(v[0].used(), 20_054_016);
        assert!(!v[1].present && v[1].capacity == 0);
        assert!(v[2].present && !v[2].is_rec_destination);
        assert!(volumes(&Node::new("Rodecaster")).is_empty());
    }

    #[test]
    fn recordings_and_totals_read() {
        let t = tree(0);
        let r = recordings(&t);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].uid, Some(1));
        assert_eq!(r[0].name, "Recording 1");
        assert_eq!(r[0].folder.as_deref(), Some("1 - 4 Nov 2026"));
        let totals = totals(&t);
        assert_eq!(totals.count, Some(1));
        assert!((totals.duration_s.expect("duration") - 7.4433).abs() < 1e-3);

        let mut broken = t.clone();
        broken.children[4].children[0].set("recordingContent", Value::Int(5));
        assert_eq!(recordings(&broken)[0].name, "Recording 1");
        assert_eq!(recordings(&broken)[0].created_ms, None);
    }

    #[test]
    fn recorder_estimates_the_time_left() {
        let r = recorder(&tree(0));
        assert_eq!(r.state, RecorderState::Idle);
        assert_eq!(r.requested, Some(RecordRequest::Idle));
        assert_eq!(r.destination, Some(VolumeKind::Sd));
        assert_eq!(r.remaining_s, Some(128_151_715_840 / 384_000));
        assert_eq!(recorder(&tree(3)).state, RecorderState::Unavailable);
        assert_eq!(recorder(&Node::new("Rodecaster")), Recorder::default());
        assert_eq!(recorder(&Node::new("Rodecaster")).state, RecorderState::Unknown(-1));
    }

    #[test]
    fn clock_counts_from_the_start_of_a_recording() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut clock = RecorderClock::new();
        assert_eq!(clock.observe(RecorderState::Idle, 0, at(0)), 0);
        assert!(!clock.is_counting());
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(1)), 0);
        assert!(clock.is_counting());
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(3)), 2_000);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(7)), 6_000);
    }

    #[test]
    fn clock_freezes_when_paused_and_resumes() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut clock = RecorderClock::new();
        clock.observe(RecorderState::Recording, 0, at(0));
        assert_eq!(clock.observe(RecorderState::Paused, 0, at(4)), 4_000);
        assert!(!clock.is_counting());
        assert_eq!(clock.observe(RecorderState::Paused, 0, at(9)), 4_000);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(10)), 4_000);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(13)), 7_000);
    }

    #[test]
    fn clock_resets_when_the_recording_ends_and_restarts() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut clock = RecorderClock::new();
        clock.observe(RecorderState::Recording, 0, at(0));
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(5)), 5_000);
        assert_eq!(clock.observe(RecorderState::Idle, 0, at(6)), 0);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(20)), 0);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(22)), 2_000);
        assert_eq!(clock.observe(RecorderState::Unavailable, 0, at(23)), 0);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(24)), 0);
        assert_eq!(clock.observe(RecorderState::Unknown(-1), 0, at(25)), 0);
        assert_eq!(clock.observe(RecorderState::Recording, 0, at(26)), 0);
        clock.observe(RecorderState::Paused, 0, at(28));
        assert_eq!(clock.observe(RecorderState::Idle, 0, at(29)), 0);
        assert_eq!(clock.observe(RecorderState::Paused, 0, at(30)), 0);
    }

    #[test]
    fn clock_joins_a_recording_already_running() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut known = RecorderClock::new();
        assert_eq!(known.observe(RecorderState::Recording, 90_000, at(0)), 90_000);
        assert_eq!(known.observe(RecorderState::Recording, 90_000, at(2)), 92_000);
        let mut unknown = RecorderClock::new();
        assert_eq!(unknown.observe(RecorderState::Recording, 0, at(0)), 0);
        assert_eq!(unknown.observe(RecorderState::Recording, 0, at(5)), 5_000);
        let mut paused = RecorderClock::new();
        assert_eq!(paused.observe(RecorderState::Paused, 30_000, at(0)), 30_000);
        assert_eq!(paused.observe(RecorderState::Recording, 0, at(1)), 30_000);
        assert_eq!(paused.observe(RecorderState::Recording, 0, at(3)), 32_000);
    }

    #[test]
    fn clock_takes_the_console_value_when_larger() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut clock = RecorderClock::new();
        clock.observe(RecorderState::Recording, 0, at(0));
        assert_eq!(clock.observe(RecorderState::Recording, 10_000, at(2)), 10_000);
        assert_eq!(clock.observe(RecorderState::Recording, 10_000, at(4)), 12_000);
        assert_eq!(clock.observe(RecorderState::Recording, 3_000, at(5)), 13_000);
        assert_eq!(clock.observe(RecorderState::Recording, -5, at(6)), 14_000);
    }

    #[test]
    fn clock_reads_the_tree_and_stamps_it() {
        let t0 = Instant::now();
        let mut running = tree(2);
        let mut clock = RecorderClock::new();
        assert_eq!(clock.observe_tree(&running, t0), 0);
        let ms = clock.observe_tree(&running, t0 + Duration::from_secs(3));
        assert_eq!(ms, 3_000);
        stamp_elapsed(&mut running, ms);
        assert_eq!(recorder(&running).elapsed_ms, 3_000);
        let mut bare = Node::new("Rodecaster");
        stamp_elapsed(&mut bare, 5);
        assert_eq!(bare, Node::new("Rodecaster"));
    }

    #[test]
    fn record_press_mimics_the_button() {
        let t = tree(0);
        let press = |v| Change::PropertyChanged { path: vec![1], name: "recButtonPressed".into(), value: v };
        assert_eq!(record_press_writes(&t), vec![press(Value::Int(1)), press(Value::Int(0))]);
        let mut boolean = t.clone();
        boolean.children[1].set("recButtonPressed", Value::Bool(false));
        assert_eq!(record_press_writes(&boolean)[0], press(Value::Bool(true)));
        assert!(record_press_writes(&Node::new("Rodecaster")).is_empty());
    }

    #[test]
    fn recorder_requests_follow_the_state() {
        let request = |tree: &Node, r| {
            request_write(tree, r).map(|c| match c {
                Change::PropertyChanged { value: Value::Int(v), .. } => v,
                other => panic!("{other:?}"),
            })
        };
        assert_eq!(request(&tree(0), RecordRequest::Record), Some(2));
        assert_eq!(request(&tree(0), RecordRequest::Stop), None);
        assert_eq!(request(&tree(0), RecordRequest::Idle), None);
        assert_eq!(request(&tree(2), RecordRequest::Pause), Some(1));
        assert_eq!(request(&tree(2), RecordRequest::Stop), Some(0));
        assert_eq!(request(&tree(1), RecordRequest::Record), Some(2));
        assert_eq!(request(&tree(3), RecordRequest::Record), None);
        assert!(stop_write(&tree(1)).is_some());
    }

    #[test]
    fn codes_have_names_and_keep_the_unknown() {
        assert_eq!(RecorderState::from_code(2), RecorderState::Recording);
        assert_eq!(RecorderState::from_code(1), RecorderState::Paused);
        assert_eq!(RecorderState::from_code(9), RecorderState::Unknown(9));
        assert_eq!(RecordRequest::from_code(255), RecordRequest::NoRequest);
        assert_eq!(PlayerState::from_code(1).certainty(), crate::codes::Certainty::Confirmed);
        assert_eq!(PlayerState::from_code(3).certainty(), crate::codes::Certainty::Unknown);
        assert_eq!(PlayerState::from_code(2).label(), "Playing");
        assert_eq!(ShowError::from_code(8), ShowError::NoDrive);
        assert_eq!(RecordButton::from_code(1).code(), 1);
    }

    #[test]
    fn show_control_is_read_only_and_tolerant() {
        let mut root = Node::new("Rodecaster");
        root.children.push(with(
            "SHOWCONTROL",
            &[
                ("showControlProgress", Value::Double(0.5)),
                ("showControlLastError", Value::Int(8)),
                ("showControlLockoutCentral", Value::Bool(true)),
            ],
        ));
        let status = show_control(&root);
        assert_eq!(status.progress, Some(0.5));
        assert_eq!(status.last_error, Some(ShowError::NoDrive));
        assert_eq!(status.lockout, Some(true));
        assert_eq!(show_control(&Node::new("Rodecaster")), ShowControl::default());
    }

    #[test]
    fn markers_only_while_recording() {
        assert_eq!(marker_write(&tree(0)), None);
        assert_eq!(
            marker_write(&tree(1)),
            Some(Change::PropertyChanged {
                path: vec![2],
                name: "requestDropMarker".into(),
                value: Value::Int(1)
            })
        );
    }

    const FILE: &str = "/Application/sd-card-mount/RODECaster/1 - 4 Nov 2026/Stereo Mix.wav";

    fn player_tree(state: i32, file: &str, position: f64) -> Node {
        let mut root = Node::new("Rodecaster");
        root.children.push(with(
            "PLAYER",
            &[
                ("playerState", Value::Int(state)),
                ("playerFilePath", s(file)),
                ("playerProgress", Value::Double(position / 7.44333)),
                ("playerCurrentPositionTime", Value::Double(position)),
            ],
        ));
        let mut list = with("RECORDINGS", &[("requestDeleteUID", Value::Int(0))]);
        for uid in 1..=3 {
            let content = CONTENT
                .replace("Recording 1", &format!("Recording {uid}"))
                .replace("1 - 4 Nov", &format!("{uid} - 4 Nov"));
            list.children.push(with(
                "RECORDING",
                &[("recordingContent", s(&content)), ("recordingUID", Value::Int(uid))],
            ));
        }
        root.children.push(list);
        root
    }

    fn written(changes: &[Change]) -> Vec<(String, Value)> {
        changes
            .iter()
            .filter_map(|c| match c {
                Change::PropertyChanged { name, value, .. } => Some((name.clone(), value.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_player_plays_pauses_resumes_and_stops() {
        let idle = player_tree(0, "", 0.0);
        assert_eq!(player(&idle), Player { position_s: Some(0.0), ..Player::default() });
        assert_eq!(
            written(&play_writes(&idle, FILE)),
            vec![("playerFilePath".into(), s(FILE)), ("playerState".into(), Value::Int(2))]
        );
        let playing = player_tree(2, FILE, 8.0);
        let p = player(&playing);
        assert_eq!((p.state, p.path.as_deref(), p.position_s), (PlayerState::Playing, Some(FILE), Some(8.0)));
        assert_eq!(written(&play_writes(&playing, FILE)), vec![("playerState".into(), Value::Int(1))]);
        assert_eq!(written(&pause_writes(&playing)), vec![("playerState".into(), Value::Int(1))]);
        assert!(resume_writes(&playing).is_empty());
        let paused = player_tree(1, FILE, 8.0);
        assert_eq!(player(&paused).state, PlayerState::Paused);
        assert_eq!(written(&play_writes(&paused, FILE)), vec![("playerState".into(), Value::Int(2))]);
        assert_eq!(written(&resume_writes(&paused)), vec![("playerState".into(), Value::Int(2))]);
        assert!(pause_writes(&paused).is_empty());
        assert_eq!(play_writes(&playing, "/other.wav").len(), 2, "another recording is loaded first");
        let finished = player_tree(0, FILE, 0.0);
        assert_eq!(play_writes(&finished, FILE).len(), 2, "after the end it starts from the beginning");
        assert!(play_writes(&idle, "").is_empty());
        assert_eq!(
            written(&player_stop_writes(&playing)),
            vec![("playerState".into(), Value::Int(0)), ("playerFilePath".into(), s(""))]
        );
        assert!(player_stop_writes(&Node::new("Rodecaster")).is_empty());
        assert!(pause_writes(&Node::new("Rodecaster")).is_empty());
    }

    #[test]
    fn pause_and_resume_put_the_same_bytes_on_the_wire_as_the_capture_of_18_december() {
        let wire = |changes: Vec<Change>| -> Vec<u8> {
            assert_eq!(changes.len(), 1);
            openstentor_protocol::encode(&changes[0])
        };
        let tail = |bytes: &[u8]| bytes[bytes.len() - 5..].to_vec();
        let name = b"playerState";
        let pause = wire(pause_writes(&player_tree(2, FILE, 8.0)));
        let resume = wire(resume_writes(&player_tree(1, FILE, 8.0)));
        assert!(pause.windows(name.len()).any(|w| w == name));
        assert_eq!(tail(&pause), [0x01, 1, 0, 0, 0], "an Int of 1");
        assert_eq!(tail(&resume), [0x01, 2, 0, 0, 0], "an Int of 2");
        assert_eq!(pause[..pause.len() - 5], resume[..resume.len() - 5]);
    }

    #[test]
    fn a_seek_counts_samples_at_48_khz_and_stays_inside_the_recording() {
        assert_eq!(sample_at(10.0, Some(100.0)), Some(480_000));
        assert_eq!(sample_at(-5.0, Some(100.0)), Some(0));
        assert_eq!(sample_at(150.0, Some(100.0)), Some(4_800_000));
        assert_eq!(sample_at(3.5, None), Some(168_000));
        assert_eq!(sample_at(f64::NAN, None), None);
        assert_eq!(sample_at(1.0e9, None), Some(i32::MAX));

        let playing = player_tree(2, FILE, 5.0);
        let change = seek_write(&playing, 2.0).expect("a seek");
        let Change::PropertyChanged { path, name, value } = &change else { panic!("a property") };
        assert_eq!((path.clone(), name.as_str()), (vec![0], "playerJumpToSample"));
        assert_eq!(crate::controls::trigger_request(value), Some(Value::Int(96_000)));
        assert_eq!(crate::controls::trigger_flag(value), Some(true));

        let beyond = seek_write(&playing, 60.0).expect("a seek");
        let Change::PropertyChanged { value, .. } = &beyond else { panic!("a property") };
        assert_eq!(crate::controls::trigger_request(value), Some(Value::Int(357_280)), "7.44333 s at most");

        let forward = seek_by_write(&playing, SEEK_STEP_S).expect("a seek");
        let Change::PropertyChanged { value, .. } = &forward else { panic!("a property") };
        assert_eq!(crate::controls::trigger_request(value), Some(Value::Int(357_280)), "held at the end");
        let back = seek_by_write(&playing, -SEEK_STEP_S).expect("a seek");
        let Change::PropertyChanged { value, .. } = &back else { panic!("a property") };
        assert_eq!(crate::controls::trigger_request(value), Some(Value::Int(0)), "held at the start");

        let half = seek_fraction_write(&playing, 0.5).expect("a seek");
        let Change::PropertyChanged { value, .. } = &half else { panic!("a property") };
        assert_eq!(crate::controls::trigger_request(value), Some(Value::Int(178_640)));

        assert!(seek_write(&player_tree(0, "", 0.0), 1.0).is_none(), "nothing is loaded");
        assert!(seek_write(&Node::new("Rodecaster"), 1.0).is_none());
        let unlisted = player_tree(2, "/elsewhere.wav", 1.0);
        assert!(seek_fraction_write(&unlisted, 0.5).is_none(), "its length is not known");
        assert!(seek_write(&unlisted, 1.0).is_some());
    }

    #[test]
    fn two_equal_seeks_differ_by_the_flag() {
        let mut tree = player_tree(2, FILE, 1.0);
        let first = seek_write(&tree, 3.0).expect("a seek");
        let Change::PropertyChanged { value: v1, .. } = &first else { panic!("a property") };
        tree.children[0].set("playerJumpToSample", v1.clone());
        let second = seek_write(&tree, 3.0).expect("a seek");
        let Change::PropertyChanged { value: v2, .. } = &second else { panic!("a property") };
        tree.children[0].set("playerJumpToSample", v2.clone());
        let third = seek_write(&tree, 3.0).expect("a seek");
        let Change::PropertyChanged { value: v3, .. } = &third else { panic!("a property") };
        assert_eq!(crate::controls::trigger_request(v1), crate::controls::trigger_request(v2));
        assert_ne!(v1, v2);
        assert_eq!(crate::controls::trigger_flag(v1), Some(true));
        assert_eq!(crate::controls::trigger_flag(v2), Some(false));
        assert_eq!(crate::controls::trigger_flag(v3), Some(true));
    }

    #[test]
    fn deleting_asks_for_a_listed_recording_only() {
        let tree = player_tree(0, "", 0.0);
        assert_eq!(
            delete_write(&tree, 2),
            Some(Change::PropertyChanged {
                path: vec![1],
                name: "requestDeleteUID".into(),
                value: Value::Int(2)
            })
        );
        assert_eq!(delete_write(&tree, 9), None);
        assert_eq!(delete_write(&Node::new("Rodecaster"), 1), None);
        let refused = crate::guard::check(Some(&tree), &delete_write(&tree, 2).expect("a request"));
        assert!(matches!(
            refused,
            Err(crate::guard::Refusal::NeedsPermit { danger: crate::guard::Danger::DeleteRecording, .. })
        ));
        let _permit = crate::guard::Permit::grant(crate::guard::Danger::DeleteRecording);
        assert_eq!(crate::guard::check(Some(&tree), &delete_write(&tree, 2).expect("a request")), Ok(()));
    }

    fn without(tree: &mut Node, uid: i64) {
        let list = &mut tree.children[1];
        list.children.retain(|c| c.prop("recordingUID").and_then(Value::as_i64) != Some(uid));
    }

    #[test]
    fn several_recordings_are_deleted_one_after_the_other() {
        let mut tree = player_tree(0, "", 0.0);
        let mut queue = DeleteQueue::new([3, 1]);
        let t0 = Instant::now();
        let DeleteStep::Send(first) = queue.next(&tree, t0) else { panic!("a first request") };
        assert_eq!(written(&first), vec![("requestDeleteUID".into(), Value::Int(3))]);
        assert_eq!((queue.current(), queue.waiting()), (Some(3), 1));
        assert_eq!(queue.next(&tree, t0 + Duration::from_secs(1)), DeleteStep::Wait);
        without(&mut tree, 3);
        let DeleteStep::Send(second) = queue.next(&tree, t0 + Duration::from_secs(2)) else {
            panic!("a second request once the first one left the list")
        };
        assert_eq!(written(&second), vec![("requestDeleteUID".into(), Value::Int(1))]);
        without(&mut tree, 1);
        assert_eq!(queue.next(&tree, t0 + Duration::from_secs(3)), DeleteStep::Done(2));
        assert_eq!(recordings(&tree).len(), 1);
    }

    #[test]
    fn a_recording_that_stays_ends_the_series_with_a_failure() {
        let tree = player_tree(0, "", 0.0);
        let mut queue = DeleteQueue::new([2, 3]);
        let t0 = Instant::now();
        assert!(matches!(queue.next(&tree, t0), DeleteStep::Send(_)));
        assert_eq!(queue.next(&tree, t0 + DELETE_PATIENCE - Duration::from_millis(1)), DeleteStep::Wait);
        assert_eq!(queue.next(&tree, t0 + DELETE_PATIENCE), DeleteStep::Failed(2));
        assert_eq!(queue.next(&tree, t0 + DELETE_PATIENCE), DeleteStep::Done(0), "the rest was dropped");
        let mut unknown = DeleteQueue::new([42]);
        assert_eq!(unknown.next(&tree, t0), DeleteStep::Done(0), "a recording that is not listed is skipped");
    }

    #[test]
    fn the_recording_that_plays_is_stopped_before_it_is_deleted() {
        let tree = player_tree(2, FILE, 2.0);
        let mut queue = DeleteQueue::new([2, 1]);
        let t0 = Instant::now();
        let DeleteStep::Send(other) = queue.next(&tree, t0) else { panic!("a request") };
        assert_eq!(written(&other).len(), 1, "another recording does not touch the player");
        let mut tree = tree;
        without(&mut tree, 2);
        let DeleteStep::Send(mine) = queue.next(&tree, t0) else { panic!("a request") };
        assert_eq!(
            written(&mine),
            vec![
                ("playerState".into(), Value::Int(0)),
                ("playerFilePath".into(), s("")),
                ("requestDeleteUID".into(), Value::Int(1)),
            ]
        );
    }
}
