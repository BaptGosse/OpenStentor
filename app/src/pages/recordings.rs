use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use openstentor_device::recordings::{
    self, Player, PlayerState, Recorder, RecorderState, Recording, Totals, Volume,
};
use openstentor_i18n::{self as i18n, tr, trn};
use openstentor_protocol::{Change, Node};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::deletion::{Ended, Series};
use crate::pages::settings::size_text;
use crate::pages::{Editor, GuardedEditor};
use crate::window::At;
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

/// Recording time left in a few characters, such as `12 h left` or `45 min left`.
pub fn remaining_short(seconds: u64) -> String {
    if seconds >= 3600 {
        tr!("{h} h left", h = seconds / 3600)
    } else {
        tr!("{m} min left", m = seconds / 60)
    }
}

/// Creation date in `tz`, such as `4 Nov 2026, 00:59`.
pub fn date_text(created_ms: Option<i64>, tz: &TimeZone) -> String {
    date_parts(created_ms, tz).map(|(y, mo, d, h, mi)| i18n::date_time(y, mo, d, h, mi)).unwrap_or_default()
}

/// The same for a small window, seen from the year `this_year`.
fn short_date_text(created_ms: Option<i64>, tz: &TimeZone, this_year: i32) -> String {
    date_parts(created_ms, tz)
        .map(|(y, mo, d, h, mi)| i18n::short_date_time(y, mo, d, h, mi, this_year))
        .unwrap_or_default()
}

/// The year, the month, the day, the hour and the minute in `tz`.
fn date_parts(created_ms: Option<i64>, tz: &TimeZone) -> Option<(i32, u32, u32, u32, u32)> {
    let z = Timestamp::from_millisecond(created_ms?).ok()?.to_zoned(tz.clone());
    Some((
        i32::from(z.year()),
        u32::try_from(z.month()).unwrap_or(1),
        u32::try_from(z.day()).unwrap_or(1),
        u32::try_from(z.hour()).unwrap_or(0),
        u32::try_from(z.minute()).unwrap_or(0),
    ))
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

fn recording_row(r: &Recording, tz: &TimeZone, this_year: i32, player: &Player) -> RecordingRow {
    let path = r.path.clone().unwrap_or_default();
    let loaded = !path.is_empty() && player.path.as_deref() == Some(path.as_str());
    RecordingRow {
        uid: r.uid.and_then(|u| i32::try_from(u).ok()).unwrap_or(-1),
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
        short_date: short_date_text(r.created_ms, tz, this_year).into(),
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

/// Puts `rows` in the model. Rows that changed are updated where they stand, so that the keys of
/// a list that moves every 50 ms (the position of the player) are not rebuilt under the pointer:
/// a press on them would never be completed.
pub(crate) fn set_rows<T: Clone + PartialEq + 'static>(
    current: ModelRc<T>,
    rows: Vec<T>,
    set: impl FnOnce(ModelRc<T>),
) {
    if current.row_count() == rows.len()
        && let Some(model) = current.as_any().downcast_ref::<VecModel<T>>()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if model.row_data(i).as_ref() != Some(&row) {
                model.set_row_data(i, row);
            }
        }
        return;
    }
    set(ModelRc::new(VecModel::from(rows)));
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
    show_player(ui, &page, &list, &player);
    let this_year = i32::from(Timestamp::now().to_zoned(tz.clone()).year());
    let mut rows: Vec<RecordingRow> = list.iter().map(|r| recording_row(r, tz, this_year, &player)).collect();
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

/// The console plays a recording, so its strip, and the line saying where the sound goes, are shown.
pub fn strip_shown(player: &Player) -> bool {
    player.path.is_some() && player.state != PlayerState::Stopped
}

/// What is offered to hear the recording the console plays on this computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listen {
    Nothing,
    /// Its copy is here: play it.
    Copy,
    /// No copy yet: copy it, then play it.
    CopyThenPlay,
}

impl Listen {
    /// `shown`: the strip is shown; `has_copy`: a copy is on this computer; `can_copy`: a copy can start now.
    pub fn choose(shown: bool, has_copy: bool, can_copy: bool) -> Listen {
        match (shown, has_copy, can_copy) {
            (false, _, _) => Listen::Nothing,
            (true, true, _) => Listen::Copy,
            (true, false, true) => Listen::CopyThenPlay,
            (true, false, false) => Listen::Nothing,
        }
    }

    fn code(self) -> i32 {
        match self {
            Listen::Nothing => 0,
            Listen::Copy => 1,
            Listen::CopyThenPlay => 2,
        }
    }
}

/// What the page tells of the player: the recording it has loaded and where it stands.
fn show_player(ui: &AppWindow, page: &RecordingsPage<'_>, list: &[Recording], player: &Player) {
    let loaded = list.iter().find(|r| r.path.is_some() && r.path == player.path);
    let shown = strip_shown(player);
    let (has_copy, can_copy) = loaded
        .and_then(|r| r.uuid.as_deref())
        .map_or((false, false), |uuid| crate::pages::files::copy_state(ui, uuid));
    page.set_player_listen(Listen::choose(shown, has_copy, can_copy).code());
    let duration = loaded.and_then(|r| r.duration_s);
    page.set_player_loaded(shown);
    page.set_player_playing(player.state == PlayerState::Playing);
    page.set_player_name(loaded.map(|r| r.name.as_str()).unwrap_or_default().into());
    page.set_player_state((if shown { player.state.shown() } else { String::new() }).into());
    page.set_player_fraction(player.progress as f32);
    page.set_player_time(crate::pages::files::position_text(player, duration).into());
    page.set_player_seekable(duration.is_some_and(|d| d > 0.0));
}

fn quoted(name: &str) -> String {
    tr!("“{name}”", name = name)
}

/// The question before recordings are deleted from the console: its title and its message. Each
/// recording is `(name, a copy is on this computer)`.
pub fn delete_question(picked: &[(String, bool)]) -> (String, String) {
    let n = picked.len();
    let title = if n == 1 {
        tr!("Delete this recording from the console?")
    } else {
        trn!("Delete {n} recording from the console?", "Delete {n} recordings from the console?", n as i64)
    };
    let names = if n <= 4 {
        picked.iter().map(|(name, _)| quoted(name)).collect::<Vec<_>>().join(", ")
    } else {
        let shown: Vec<String> = picked.iter().take(4).map(|(name, _)| quoted(name)).collect();
        tr!("{names} and {more} more", names = shown.join(", "), more = n - 4)
    };
    let copies = picked.iter().filter(|(_, copied)| *copied).count();
    let copy_line = match (copies, n) {
        (c, n) if c == n && n == 1 => tr!("A copy is kept on this computer."),
        (c, n) if c == n => tr!("Copies are kept on this computer."),
        (0, 1) => tr!("There is no copy of it on this computer."),
        (0, _) => tr!("There is no copy of them on this computer."),
        (c, n) => trn!(
            "{n} of them has no copy on this computer.",
            "{n} of them have no copy on this computer.",
            (n - c) as i64
        ),
    };
    (title, tr!("{names}. This cannot be undone. {copy}", names = names, copy = copy_line))
}

struct Job {
    series: Series,
    names: Vec<(i64, String)>,
    timer: slint::Timer,
}

#[derive(Default)]
struct Deleting {
    guarded: Option<GuardedEditor>,
    asked: Vec<(i64, String)>,
    job: Option<Job>,
}

const DELETE_TICK: Duration = Duration::from_millis(300);

fn ask_delete(ui: &AppWindow, index: i32) {
    let page = ui.global::<RecordingsPage>();
    if page.get_delete_busy() {
        return;
    }
    let rows: Vec<RecordingRow> = page.get_recordings().iter().collect();
    let chosen: Vec<&RecordingRow> = match usize::try_from(index) {
        Ok(i) => rows.get(i).into_iter().collect(),
        Err(_) => rows.iter().filter(|r| r.selected).collect(),
    };
    let picked: Vec<(i64, String, bool)> = chosen
        .iter()
        .filter(|r| r.uid >= 0)
        .map(|r| (i64::from(r.uid), r.name.to_string(), !r.copied.is_empty()))
        .collect();
    if picked.is_empty() {
        return;
    }
    let (title, message) =
        delete_question(&picked.iter().map(|(_, n, c)| (n.clone(), *c)).collect::<Vec<_>>());
    ui.state::<Deleting>().borrow_mut().asked = picked.into_iter().map(|(u, n, _)| (u, n)).collect();
    page.set_delete_title(title.into());
    page.set_delete_message(message.into());
    page.set_delete_status(SharedString::new());
    page.set_delete_failed(false);
    page.set_delete_asking(true);
}

fn start_delete(ui: &AppWindow) {
    let state = ui.state::<Deleting>();
    {
        let mut deleting = state.borrow_mut();
        let asked = std::mem::take(&mut deleting.asked);
        if asked.is_empty() || deleting.job.is_some() || deleting.guarded.is_none() {
            return;
        }
        let series = Series::new(asked.iter().map(|(uid, _)| *uid));
        let timer = slint::Timer::default();
        let weak = ui.as_weak();
        timer.start(slint::TimerMode::Repeated, DELETE_TICK, move || {
            if let Some(ui) = weak.upgrade() {
                delete_tick(&ui);
            }
        });
        deleting.job = Some(Job { series, names: asked, timer });
    }
    ui.global::<RecordingsPage>().set_delete_busy(true);
    delete_tick(ui);
}

/// One step of the deletion that runs: tells how far it is, or ends it, or asks the console for the
/// next request. Called by a timer, and by the tests.
pub fn delete_tick(ui: &AppWindow) {
    let state = ui.state::<Deleting>();
    let (series, names, guarded) = {
        let deleting = state.borrow();
        let (Some(job), Some(guarded)) = (&deleting.job, &deleting.guarded) else { return };
        (job.series.clone(), job.names.clone(), guarded.clone())
    };
    let page = ui.global::<RecordingsPage>();
    match series.take_ended() {
        Some(Ended::Done(n)) => {
            finish_delete(ui);
            let text = trn!(
                "{n} recording deleted from the console.",
                "{n} recordings deleted from the console.",
                n as i64
            );
            page.set_delete_status(text.into());
            page.set_delete_failed(false);
            return;
        }
        Some(Ended::Failed(uid)) => {
            finish_delete(ui);
            let name = names.iter().find(|(u, _)| *u == uid).map(|(_, n)| n.as_str()).unwrap_or_default();
            let text = tr!(
                "“{name}” is still on the console. Nothing else was deleted. The console may be busy, or may not have accepted the request.",
                name = name
            );
            page.set_delete_status(text.into());
            page.set_delete_failed(true);
            return;
        }
        None => {}
    }
    let at = (names.len().saturating_sub(series.left()) + 1).min(names.len());
    page.set_delete_status(tr!("Deleting {n} of {total}…", n = at, total = names.len()).into());
    guarded(series.step());
}

fn finish_delete(ui: &AppWindow) {
    let state = ui.state::<Deleting>();
    if let Some(job) = state.borrow_mut().job.take() {
        job.timer.stop();
    }
    ui.global::<RecordingsPage>().set_delete_busy(false);
}

/// Wires deleting recordings from the console: the question, then one request at a time.
pub fn wire_guarded(ui: &AppWindow, guarded: GuardedEditor) {
    ui.state::<Deleting>().borrow_mut().guarded = Some(guarded);
    let page = ui.global::<RecordingsPage>();
    let weak = ui.as_weak();
    page.on_delete_asked(move |index| {
        if let Some(ui) = weak.upgrade() {
            ask_delete(&ui, index);
        }
    });
    let weak = ui.as_weak();
    page.on_delete_confirmed(move || {
        if let Some(ui) = weak.upgrade() {
            start_delete(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_delete_cancelled(move || {
        if let Some(ui) = weak.upgrade() {
            ui.state::<Deleting>().borrow_mut().asked.clear();
        }
    });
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
    let (weak, send) = (ui.as_weak(), edit.clone());
    page.on_listen_here(move || {
        if let Some(ui) = weak.upgrade()
            && crate::pages::files::listen_here(&ui)
        {
            send(Box::new(recordings::player_stop_writes));
        }
    });
    let (weak, send) = (ui.as_weak(), edit.clone());
    page.on_listen_row(move |file| {
        if let Some(ui) = weak.upgrade()
            && crate::pages::files::listen_to(&ui, file.as_str())
        {
            send(Box::new(recordings::player_stop_writes));
        }
    });
    let send = edit.clone();
    page.on_player_toggled(move || {
        send(Box::new(|tree| match recordings::player(tree).state {
            PlayerState::Playing => recordings::pause_writes(tree),
            _ => recordings::resume_writes(tree),
        }))
    });
    let send = edit.clone();
    page.on_player_seek(move |fraction| {
        send(Box::new(move |tree| {
            recordings::seek_fraction_write(tree, f64::from(fraction)).into_iter().collect()
        }));
    });
    let send = edit.clone();
    page.on_player_skip(move |seconds| {
        send(Box::new(move |tree| recordings::seek_by_write(tree, f64::from(seconds)).into_iter().collect()));
    });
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
    fn a_changed_row_is_updated_in_place_and_the_model_is_kept() {
        let model = std::rc::Rc::new(VecModel::from(vec![1, 2, 3]));
        let current = ModelRc::from(model.clone());
        set_rows(current.clone(), vec![1, 5, 3], |_| panic!("the model must be kept"));
        assert_eq!(model.iter().collect::<Vec<_>>(), [1, 5, 3]);
        let mut replaced = false;
        set_rows(current, vec![1, 2], |_| replaced = true);
        assert!(replaced, "another length builds a new model");
    }

    #[test]
    fn times_read_well() {
        assert_eq!(clock_text(0), "00:00");
        assert_eq!(clock_text(7_443), "00:07");
        assert_eq!(clock_text(65_000), "01:05");
        assert_eq!(clock_text(3_725_000), "1:02:05");
        assert_eq!(clock_text(-5), "00:00");
        assert_eq!(remaining_text(30), "Less than a minute left");
        assert_eq!(remaining_text(600), "10 min left");
        assert_eq!(
            (remaining_short(600), remaining_short(45_000)),
            ("10 min left".into(), "12 h left".into())
        );
        assert_eq!(remaining_text(128_151_715_840 / 384_000), "92 h 42 min left");
    }

    #[test]
    fn dates_are_local_and_readable() {
        assert_eq!(date_text(Some(1_793_750_373_509), &TimeZone::UTC), "3 Nov 2026, 23:59");
        assert_eq!(date_text(None, &TimeZone::UTC), "");
        assert_eq!(date_text(Some(i64::MAX), &TimeZone::UTC), "");
    }

    #[test]
    fn a_short_date_keeps_the_time_this_year_and_the_year_otherwise() {
        let date = |year| short_date_text(Some(1_793_750_373_509), &TimeZone::UTC, year);
        assert_eq!(date(2026), "3 Nov, 23:59");
        assert_eq!(date(2027), "3 Nov 2026");
        assert_eq!(short_date_text(None, &TimeZone::UTC, 2026), "");
    }

    #[test]
    fn the_line_shows_while_the_console_plays() {
        let player =
            |path: Option<&str>, state| Player { path: path.map(Into::into), state, ..Player::default() };
        assert!(strip_shown(&player(Some("/a"), PlayerState::Playing)));
        assert!(strip_shown(&player(Some("/a"), PlayerState::Paused)));
        assert!(!strip_shown(&player(Some("/a"), PlayerState::Stopped)));
        assert!(!strip_shown(&player(None, PlayerState::Playing)));
    }

    #[test]
    fn the_key_depends_on_the_copy() {
        assert_eq!(Listen::choose(true, true, true), Listen::Copy);
        assert_eq!(Listen::choose(true, true, false), Listen::Copy);
        assert_eq!(Listen::choose(true, false, true), Listen::CopyThenPlay);
        assert_eq!(Listen::choose(true, false, false), Listen::Nothing);
        assert_eq!(Listen::choose(false, true, true), Listen::Nothing);
    }

    #[test]
    fn totals_fall_back_to_the_list() {
        assert_eq!(totals_text(Totals { count: Some(1), duration_s: Some(7.44) }, &[]), "1 recording, 00:07");
        assert_eq!(totals_text(Totals::default(), &[]), "0 recordings, 00:00");
    }
}
