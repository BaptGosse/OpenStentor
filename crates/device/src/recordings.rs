//! The console's recorder, its storage volumes and the recordings it holds.
//!
//! Reads are defensive: a missing node, field or bad number gives `None` or an empty list.
//! Writes are limited to the record button, pressed then released like the hardware button,
//! and the marker request. Deleting, erasing, ejecting, formatting and SD transfer mode are
//! deliberately absent.

use opencaster_protocol::{Change, Node, Value};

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
            VolumeKind::Sd => "SD card",
            VolumeKind::Usb => "USB drive",
            VolumeKind::Internal => "Internal",
            VolumeKind::Unknown => "Storage",
        }
    }
}

/// `storageVolumeState`, `capacity|free|<flag>|<flag>|<flag>` in bytes.
///
/// The three flags are named after what they seem to mean; this is unverified: an SD card
/// reads `1|1|1`, the internal storage `0|1|1` and an empty USB slot `0|0|0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VolumeState {
    pub capacity: Option<u64>,
    pub free: Option<u64>,
    /// Unverified: set for the SD card, clear for the internal storage.
    pub removable: Option<bool>,
    /// Unverified.
    pub mounted: Option<bool>,
    /// Unverified.
    pub formatted: Option<bool>,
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
        removable: field_flag(parts.get(2).copied()),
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
    pub state: Option<VolumeState>,
}

impl Volume {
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
            let fallback = format!("Recording {}", uid.unwrap_or(i as i64 + 1));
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

/// Recorder state from `recordState`.
///
/// Read on firmware 1.7.7: `0` stopped, `1` paused, `2` recording. `3` was read with no card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecorderState {
    #[default]
    Unknown,
    Idle,
    Recording,
    Paused,
    /// No storage to record to.
    Unavailable,
}

impl RecorderState {
    pub fn from_code(code: Option<i64>) -> Self {
        match code {
            None => RecorderState::Unknown,
            Some(0) => RecorderState::Idle,
            Some(1) => RecorderState::Paused,
            Some(2) => RecorderState::Recording,
            Some(3) => RecorderState::Unavailable,
            Some(_) => RecorderState::Unknown,
        }
    }

    pub fn is_running(self) -> bool {
        matches!(self, RecorderState::Recording | RecorderState::Paused)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recorder {
    pub state: RecorderState,
    pub state_code: Option<i64>,
    /// `requestRecordState`, kept raw: its values are unverified.
    pub requested_code: Option<i64>,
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
        state: RecorderState::from_code(code),
        state_code: code,
        requested_code: int(rec, "requestRecordState"),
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

/// State of the console's recording player, from `playerState`: `0` stopped, `1` paused,
/// `2` playing (read on firmware 1.7.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlayerState {
    #[default]
    Stopped,
    Paused,
    Playing,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub state: PlayerState,
    /// File loaded in the player, if any.
    pub path: Option<String>,
    /// Position in the file, from 0 to 1.
    pub progress: f64,
}

pub fn player(tree: &Node) -> Player {
    let node = tree.find("PLAYER").map(|(_, n)| n);
    let state = match int(node, "playerState") {
        Some(1) => PlayerState::Paused,
        Some(2) => PlayerState::Playing,
        _ => PlayerState::Stopped,
    };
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
    Player { state, path, progress }
}

fn player_write(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

/// Plays the recording at `file`: pauses it when it is playing, resumes it when paused, and
/// otherwise loads it in the player and starts it, as the console's screen does.
pub fn play_writes(tree: &Node, file: &str) -> Vec<Change> {
    let Some((path, _)) = tree.find("PLAYER") else { return Vec::new() };
    if file.is_empty() {
        return Vec::new();
    }
    let current = player(tree);
    let state = |code| player_write(&path, "playerState", Value::Int(code));
    match (current.path.as_deref() == Some(file), current.state) {
        (true, PlayerState::Playing) => vec![state(1)],
        (true, PlayerState::Paused) => vec![state(2)],
        _ => vec![player_write(&path, "playerFilePath", Value::String(file.into())), state(2)],
    }
}

/// Stops the player and unloads its file.
pub fn player_stop_writes(tree: &Node) -> Vec<Change> {
    let Some((path, _)) = tree.find("PLAYER") else { return Vec::new() };
    vec![
        player_write(&path, "playerState", Value::Int(0)),
        player_write(&path, "playerFilePath", Value::String(String::new())),
    ]
}

/// Holds (`down`) or releases the record button. Held long enough, the console stops the
/// recording; a short press starts, pauses or resumes it.
pub fn record_button_write(tree: &Node, down: bool) -> Option<Change> {
    let (path, button) = tree.find("RECBUTTON")?;
    let value = same_kind(button.prop("recButtonPressed"), down);
    Some(Change::PropertyChanged { path, name: "recButtonPressed".into(), value })
}

/// Writes that press then release the record button, as if pushed on the console.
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

/// Stops the running recording (`requestRecordState` = 0), as a long press on the record button
/// does. `None` unless the recorder is recording or paused.
pub fn stop_write(tree: &Node) -> Option<Change> {
    if !recorder(tree).state.is_running() {
        return None;
    }
    let (path, _) = tree.find("RECORDER")?;
    Some(Change::PropertyChanged { path, name: "requestRecordState".into(), value: Value::Int(0) })
}

/// Requests a marker in the running recording (`requestDropMarker` = 1). Unverified on the
/// hardware. `None` unless the recorder is running.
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
    fn volume_states_parse() {
        assert_eq!(
            parse_volume_state(SD),
            Some(VolumeState {
                capacity: Some(128_171_769_856),
                free: Some(128_151_715_840),
                removable: Some(true),
                mounted: Some(true),
                formatted: Some(true),
            })
        );
        let internal = parse_volume_state("5277638656|5241630720|0|1|1").expect("internal");
        assert_eq!(internal.removable, Some(false));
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
        assert_eq!(r.requested_code, Some(3));
        assert_eq!(r.destination, Some(VolumeKind::Sd));
        assert_eq!(r.remaining_s, Some(128_151_715_840 / 384_000));
        assert_eq!(recorder(&tree(3)).state, RecorderState::Unavailable);
        assert_eq!(recorder(&Node::new("Rodecaster")), Recorder::default());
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

    #[test]
    fn the_player_plays_pauses_resumes_and_stops() {
        let file = "/Application/sd-card-mount/RODECaster/2 - 4 Nov 2026/Stereo Mix.wav";
        let mut root = Node::new("Rodecaster");
        root.children.push(with(
            "PLAYER",
            &[
                ("playerState", Value::Int(0)),
                ("playerFilePath", Value::String(String::new())),
                ("playerProgress", Value::Double(0.0)),
            ],
        ));
        assert_eq!(player(&root), Player::default());
        let start = play_writes(&root, file);
        assert_eq!(
            start,
            vec![
                Change::PropertyChanged {
                    path: vec![0],
                    name: "playerFilePath".into(),
                    value: Value::String(file.into())
                },
                Change::PropertyChanged { path: vec![0], name: "playerState".into(), value: Value::Int(2) },
            ]
        );
        for change in &start {
            if let Change::PropertyChanged { name, value, .. } = change {
                root.children[0].set(name, value.clone());
            }
        }
        root.children[0].set("playerProgress", Value::Double(1.5));
        let p = player(&root);
        assert_eq!((p.state, p.path.as_deref(), p.progress), (PlayerState::Playing, Some(file), 1.0));
        assert_eq!(play_writes(&root, file).len(), 1);
        assert!(matches!(&play_writes(&root, file)[0], Change::PropertyChanged { value: Value::Int(1), .. }));
        root.children[0].set("playerState", Value::Int(1));
        assert!(matches!(&play_writes(&root, file)[0], Change::PropertyChanged { value: Value::Int(2), .. }));
        assert_eq!(play_writes(&root, "/other.wav").len(), 2);
        assert!(play_writes(&root, "").is_empty());
        assert_eq!(player_stop_writes(&root).len(), 2);
        assert!(player_stop_writes(&Node::new("Rodecaster")).is_empty());
    }
}
