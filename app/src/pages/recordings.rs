use jiff::Timestamp;
use jiff::tz::TimeZone;
use openstentor_device::recordings::{
    self, Player, PlayerState, Recorder, RecorderState, Recording, Totals, Volume,
};
use openstentor_i18n::{self as i18n, tr, trn};
use openstentor_protocol::{Change, Node};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::pages::settings::size_text;
use crate::{AppWindow, RecordingRow, RecordingVolume, RecordingsPage};

pub(crate) mod bars;
pub mod cuts;
pub mod export;
pub mod markers;
pub mod wavecache;

/// `mm:ss`, or `h:mm:ss` from one hour.
pub fn clock_text(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, s) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

/// Recording time left, rounded down to the minute.
pub fn remaining_text(seconds: u64) -> String {
    let (h, m) = (seconds / 3600, (seconds % 3600) / 60);
    match (h, m) {
        (0, 0) => tr!("Less than a minute left"),
        (0, m) => tr!("{m} min left", m = m),
        (h, m) => tr!("{h} h {m} min left", h = h, m = format!("{m:02}")),
    }
}

/// Recording time left, as a sentence about the disk of this computer.
pub fn remaining_on_disk_text(seconds: u64) -> String {
    let (h, m) = (seconds / 3600, (seconds % 3600) / 60);
    match (h, m) {
        (0, 0) => tr!("Less than a minute on this disk"),
        (0, m) => tr!("{m} min on this disk", m = m),
        (h, m) => tr!("{h} h {m} min on this disk", h = h, m = format!("{m:02}")),
    }
}

/// Recording time left in a few characters, such as `12 h` or `45 min`.
pub fn remaining_short(seconds: u64) -> String {
    if seconds >= 3600 { tr!("{h} h", h = seconds / 3600) } else { tr!("{m} min", m = seconds / 60) }
}

/// Creation date in `tz`, such as `4 Nov 2026, 00:59`.
pub fn date_text(created_ms: Option<i64>, tz: &TimeZone) -> String {
    created_ms
        .and_then(|ms| Timestamp::from_millisecond(ms).ok())
        .map(|t| t.to_zoned(tz.clone()))
        .map(|z| {
            i18n::date_time(
                i32::from(z.year()),
                u32::try_from(z.month()).unwrap_or(1),
                u32::try_from(z.day()).unwrap_or(1),
                u32::try_from(z.hour()).unwrap_or(0),
                u32::try_from(z.minute()).unwrap_or(0),
            )
        })
        .unwrap_or_default()
}

fn state_text(r: &Recorder) -> String {
    match r.state {
        RecorderState::Idle => tr!("Ready"),
        RecorderState::Recording => tr!("Recording"),
        RecorderState::Paused => tr!("Paused"),
        RecorderState::Unavailable => tr!("No storage"),
        RecorderState::Unknown(_) => tr!("State unknown"),
    }
}

fn volume_detail(v: &Volume) -> String {
    tr!("{free} free of {total}", free = size_text(v.free), total = size_text(v.capacity))
}

fn volume_row(v: &Volume) -> RecordingVolume {
    RecordingVolume {
        name: v.kind.shown().into(),
        detail: volume_detail(v).into(),
        used: v.used_fraction(),
        present: v.present,
        destination: v.is_rec_destination,
        lent: v.lent(),
    }
}

fn recording_row(r: &Recording, tz: &TimeZone, player: &Player) -> RecordingRow {
    let path = r.path.clone().unwrap_or_default();
    let loaded = !path.is_empty() && player.path.as_deref() == Some(path.as_str());
    RecordingRow {
        playing: loaded && player.state == PlayerState::Playing,
        paused: loaded && player.state == PlayerState::Paused,
        progress: if loaded { player.progress as f32 } else { 0.0 },
        position: if loaded {
            crate::pages::files::position_text(player, r.duration_s).into()
        } else {
            SharedString::new()
        },
        selected: false,
        copied: SharedString::new(),
        path: path.into(),
        name: r.name.as_str().into(),
        date: date_text(r.created_ms, tz).into(),
        duration: r.duration_s.map(|d| clock_text((d * 1000.0) as i64)).unwrap_or_default().into(),
        folder: r.folder.clone().unwrap_or_default().into(),
    }
}

pub fn totals_text(totals: Totals, list: &[Recording]) -> String {
    let count = totals.count.unwrap_or(list.len() as i64);
    let seconds = totals.duration_s.unwrap_or_else(|| list.iter().filter_map(|r| r.duration_s).sum());
    tr!(
        "{count}, {duration}",
        count = trn!("{n} recording", "{n} recordings", count),
        duration = clock_text((seconds * 1000.0) as i64)
    )
}

pub(crate) fn set_rows<T: Clone + PartialEq + 'static>(
    current: ModelRc<T>,
    rows: Vec<T>,
    set: impl FnOnce(ModelRc<T>),
) {
    let same = current.row_count() == rows.len()
        && rows.iter().enumerate().all(|(i, r)| current.row_data(i).as_ref() == Some(r));
    if !same {
        set(ModelRc::new(VecModel::from(rows)));
    }
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    apply_in(ui, tree, &TimeZone::system());
}

/// Like [`apply`], showing dates in `tz`.
pub fn apply_in(ui: &AppWindow, tree: &Node, tz: &TimeZone) {
    let page = ui.global::<RecordingsPage>();
    let recorder = recordings::recorder(tree);
    let running = recorder.state.is_running();
    page.set_has_data(true);
    page.set_recording(running);
    page.set_paused(recorder.state == RecorderState::Paused);
    ui.set_recording(running);
    page.set_can_record(running || recorder.destination.is_some());
    page.set_state_text(state_text(&recorder).into());
    page.set_elapsed(clock_text(recorder.elapsed_ms).into());
    let seconds = u64::try_from(recorder.elapsed_ms.max(0) / 1000).unwrap_or_default();
    page.set_elapsed_seconds(i32::try_from(seconds).unwrap_or(i32::MAX));
    page.set_destination(recorder.destination.map(|k| k.shown()).unwrap_or_default().into());
    page.set_remaining_short(
        recorder.remaining_s.map(remaining_short).map(SharedString::from).unwrap_or_default(),
    );
    page.set_remaining(recorder.remaining_s.map(remaining_text).map(SharedString::from).unwrap_or_default());

    let console_volumes = recordings::volumes(tree);
    let volumes: Vec<RecordingVolume> = console_volumes.iter().map(volume_row).collect();
    set_rows(page.get_volumes(), volumes, |m| page.set_volumes(m));
    let destination = console_volumes.iter().find(|v| v.present && v.is_rec_destination);
    page.set_room_text(
        destination
            .map(|v| format!("{}, {}", v.kind.shown(), volume_detail(v)))
            .map(SharedString::from)
            .unwrap_or_default(),
    );
    page.set_room_used(destination.map_or(0.0, Volume::used_fraction));
    let list = recordings::recordings(tree);
    let player = recordings::player(tree);
    let mut rows: Vec<RecordingRow> = list.iter().map(|r| recording_row(r, tz, &player)).collect();
    crate::pages::files::mark_rows(ui, &mut rows, &list);
    set_rows(page.get_recordings(), rows, |m| page.set_recordings(m));
    page.set_totals(totals_text(recordings::totals(tree), &list).into());
    crate::pages::files::console_changed(
        ui,
        crate::pages::files::ConsoleView {
            recordings: list,
            recorder,
            volumes: console_volumes,
            options: recordings::options(tree),
            player,
        },
    );
}

fn record_toggle(tree: &Node) -> Vec<Change> {
    recordings::record_toggle_write(tree).into_iter().collect()
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<RecordingsPage>();
    let send = edit.clone();
    page.on_record_pressed(move || send(Box::new(record_toggle)));
    let send = edit.clone();
    ui.on_record_pressed(move || send(Box::new(record_toggle)));
    let send = edit.clone();
    page.on_stop_pressed(move || send(Box::new(|tree| recordings::stop_write(tree).into_iter().collect())));
    let (weak, send) = (ui.as_weak(), edit.clone());
    page.on_record_held(move |down| {
        crate::pages::record_held(&weak, down);
        send(Box::new(move |tree| recordings::record_button_write(tree, down).into_iter().collect()))
    });
    let send = edit.clone();
    page.on_play_pressed(move |file| {
        let file = file.to_string();
        send(Box::new(move |tree| recordings::play_writes(tree, &file)))
    });
    let send = edit.clone();
    page.on_play_stopped(move || send(Box::new(recordings::player_stop_writes)));
    let send = edit.clone();
    page.on_marker_pressed(move || {
        send(Box::new(|tree| recordings::marker_write(tree).into_iter().collect()))
    });
    let send = edit.clone();
    page.on_set_multitrack(move |i| {
        if let Some(mode) = crate::pages::files::multitrack_of(i) {
            send(Box::new(move |tree| recordings::multitrack_write(tree, mode).into_iter().collect()));
        }
    });
    let send = edit.clone();
    page.on_set_bypass(move |on| {
        send(Box::new(move |tree| recordings::bypass_write(tree, on).into_iter().collect()))
    });
    page.on_set_key_mode(move |i| {
        if let Some(key) = crate::pages::files::key_of_index(i) {
            edit(Box::new(move |tree| {
                openstentor_device::settings::record_button_setting_write(tree, key).into_iter().collect()
            }));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_well() {
        assert_eq!(clock_text(0), "00:00");
        assert_eq!(clock_text(7_443), "00:07");
        assert_eq!(clock_text(65_000), "01:05");
        assert_eq!(clock_text(3_725_000), "1:02:05");
        assert_eq!(clock_text(-5), "00:00");
        assert_eq!(remaining_text(30), "Less than a minute left");
        assert_eq!(remaining_text(600), "10 min left");
        assert_eq!((remaining_short(600), remaining_short(45_000)), ("10 min".into(), "12 h".into()));
        assert_eq!(remaining_text(128_151_715_840 / 384_000), "92 h 42 min left");
    }

    #[test]
    fn dates_are_local_and_readable() {
        assert_eq!(date_text(Some(1_793_750_373_509), &TimeZone::UTC), "3 Nov 2026, 23:59");
        assert_eq!(date_text(None, &TimeZone::UTC), "");
        assert_eq!(date_text(Some(i64::MAX), &TimeZone::UTC), "");
    }

    #[test]
    fn totals_fall_back_to_the_list() {
        assert_eq!(totals_text(Totals { count: Some(1), duration_s: Some(7.44) }, &[]), "1 recording, 00:07");
        assert_eq!(totals_text(Totals::default(), &[]), "0 recordings, 00:00");
    }
}
