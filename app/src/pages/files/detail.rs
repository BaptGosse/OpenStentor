//! The open recording of this computer: jumps and speed while listening, the markers, the cuts,
//! the loudness and tags of the export, names and the trash.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use openstentor_device::recfiles::{Format, Track, free_name, safe_name};
use openstentor_i18n::{self as i18n, tr, trn};
use slint::{ComponentHandle, SharedString};

use super::{
    State, exports_dir, notify, play_from, push_all, push_local, push_position, stop_playback, with_state,
};
use crate::copies::{self, Note, Origin, Settings};
use crate::local::{self, LocalRecording};
use crate::pages::recordings::cuts::{self, Cuts, Place, Sidecar};
use crate::pages::recordings::export::{self, Item, Job, Loudness, Outcome, Progress, Tags};
use crate::pages::recordings::markers::{self, Marker};
use crate::pages::recordings::{clock_text, set_rows};
use crate::shows::{DesktopTrash, Trash};
use crate::{AppWindow, CutRow, LoudnessRow, MarkerRow, RecordingsPage, ToastKind, Zone, dialogs, platform};

/// The speeds of playback.
pub const SPEEDS: [f64; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];
/// How long closing the application waits for an export to stop.
const QUIT_WAIT: Duration = Duration::from_secs(3);

/// What the page knows about the recording that is open.
pub struct Detail {
    pub speed: usize,
    pub markers: Vec<Marker>,
    pub cuts: Cuts,
    pub sidecar: Sidecar,
    /// The folder the cuts and the sidecar were read from.
    pub dir: Option<PathBuf>,
    /// The file that the cuts and the markers belong to, when they are not those of the recording.
    pub apart: Option<String>,
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub loudness: Loudness,
    /// The sample rate to export at, in hertz; none keeps the one of the recording.
    pub rate: Option<u32>,
    /// Recordings ticked on the shelf to be exported together.
    pub ticked: BTreeSet<PathBuf>,
    pub cancel: Option<Arc<AtomicBool>>,
    /// The thread of the export that runs.
    pub writer: Option<JoinHandle<()>>,
    pub progress: f32,
    pub stage: String,
}

impl Detail {
    pub fn new(settings: &Settings) -> Detail {
        Detail {
            speed: 0,
            markers: Vec::new(),
            cuts: Cuts::default(),
            sidecar: Sidecar::default(),
            dir: None,
            apart: None,
            start: None,
            end: None,
            loudness: Loudness::from_code(&settings.loudness),
            rate: Some(settings.sample_rate).filter(|r| export::RATES.contains(r)),
            ticked: BTreeSet::new(),
            cancel: None,
            writer: None,
            progress: 0.0,
            stage: String::new(),
        }
    }
}

/// The file whose cuts and markers go with `track`; none when they are those of the recording.
fn apart(local: &LocalRecording, track: &Track) -> Option<String> {
    let leader = local.leader(track);
    (local.tracks.first() != Some(leader)).then(|| leader.relative.clone())
}

/// The markers that go with the tracks of `apart`.
fn markers_of(local: &LocalRecording, apart: Option<&str>) -> Vec<Marker> {
    let track = match apart {
        None => local.tracks.first(),
        Some(file) => local.tracks.iter().find(|t| t.relative == file),
    };
    track.map(|t| markers::read_all(&local.files(t))).unwrap_or_default()
}

fn load(st: &mut State, local: &LocalRecording, apart: Option<String>) {
    st.detail.cuts = Cuts::new(st.detail.sidecar.cuts_of(apart.as_deref()));
    st.detail.markers = markers_of(local, apart.as_deref());
    st.detail.start = None;
    st.detail.end = None;
    st.detail.apart = apart;
}

/// Reads what is kept beside the selected recording, when it is not the one that is loaded.
pub fn open(st: &mut State) {
    let Some(local) = st.selected_local().cloned() else {
        st.detail.dir = None;
        return;
    };
    if st.detail.dir.as_ref() == Some(&local.dir) {
        return;
    }
    st.detail.sidecar = cuts::load(&local.dir);
    load(st, &local, None);
    st.detail.dir = Some(local.dir);
}

/// Brings the cuts and the markers of the sound that starts at `path`, when they are not those
/// that are loaded.
pub fn follow(st: &mut State, path: &Path) {
    let Some(local) = st.selected_local().cloned() else { return };
    let Some(track) = local.track_at(path) else { return };
    let apart = apart(&local, track);
    if st.detail.apart != apart {
        load(st, &local, apart);
    }
}

/// Whether the speed can be changed here.
pub fn speed_available(st: &State) -> bool {
    st.env.ffmpeg.is_some()
        && st.env.player.as_ref().is_some_and(|p| platform::play_from(p, Path::new(""), 0.0).is_none())
}

/// The speed playback starts at.
pub fn speed(st: &State) -> f64 {
    if speed_available(st) { SPEEDS[st.detail.speed.min(SPEEDS.len() - 1)] } else { 1.0 }
}

/// Where the head stands, in seconds.
pub fn position(st: &State) -> f64 {
    st.playback.as_ref().map_or(st.play_from, |p| p.position())
}

/// Moves playback past a passage that is cut.
pub fn skip_cuts(ui: &AppWindow, st: &mut State) {
    let Some(p) = st.playback.as_ref() else { return };
    let (at, path) = (p.position(), p.path.clone());
    if let Some(to) = st.detail.cuts.skip_to(at) {
        if to >= st.wave_duration - 0.05 {
            st.play_from = 0.0;
            stop_playback(st);
        } else {
            play_from(ui, st, path, to);
        }
        push_local(ui, st);
    }
}

fn speed_text(speed: f64) -> String {
    tr!("{speed}\u{00d7}", speed = i18n::decimal(speed, if (speed.fract()).abs() < 0.001 { 0 } else { 2 }))
}

fn fraction(st: &State, t: f64) -> f32 {
    if st.wave_duration > 0.0 { (t / st.wave_duration).clamp(0.0, 1.0) as f32 } else { 0.0 }
}

fn text(ms: f64) -> String {
    clock_text((ms * 1000.0) as i64)
}

fn cut_text(place: Place, start: f64, end: f64) -> String {
    match place {
        Place::Start => tr!("The start, up to {to}", to = text(end)),
        Place::End => tr!("The end, from {from}", from = text(start)),
        Place::Middle => tr!("From {from} to {to}", from = text(start), to = text(end)),
    }
}

fn passage_text(start: Option<f64>, end: Option<f64>) -> String {
    match (start, end) {
        (None, None) => tr!(
            "To remove a passage from the middle, listen to where it starts and press \u{201c}From here\u{201d}, then to where it ends and press \u{201c}To here\u{201d}."
        ),
        (Some(from), None) => tr!(
            "The passage starts at {from}. Listen to where it ends, then press \u{201c}To here\u{201d}.",
            from = text(from)
        ),
        (None, Some(to)) => tr!(
            "The passage ends at {to}. Listen to where it starts, then press \u{201c}From here\u{201d}.",
            to = text(to)
        ),
        (Some(from), Some(to)) => {
            let (from, to) = (from.min(to), from.max(to));
            tr!(
                "The passage goes from {from} to {to}, {length} in all.",
                from = text(from),
                to = text(to),
                length = text(to - from)
            )
        }
    }
}

fn effective_title(st: &State) -> String {
    match (st.detail.sidecar.title.trim(), st.selected_local()) {
        ("", Some(local)) => local.name.clone(),
        (title, _) => title.to_string(),
    }
}

fn cover_path(st: &State) -> Option<PathBuf> {
    let local = st.selected_local()?;
    let name = st.detail.sidecar.cover.as_str();
    (!name.is_empty()).then(|| local.dir.join(name)).filter(|p| p.is_file())
}

fn format_of(st: &State) -> Format {
    st.formats.get(st.format).copied().unwrap_or(Format::Wav)
}

/// The volume of the exports: the one that was chosen, if this computer can change it.
fn loudness_of(st: &State) -> Loudness {
    if st.env.ffmpeg.is_some() { st.detail.loudness } else { Loudness::AsRecorded }
}

/// The sample rate of the exports: the one that was chosen, in the advanced mode, if this computer can
/// convert and the format writes it.
fn rate_of(st: &State) -> Option<u32> {
    let format = format_of(st);
    st.detail.rate.filter(|r| st.advanced && st.env.ffmpeg.is_some() && export::allows_rate(format, *r))
}

/// The ways to choose the sample rate: as recorded, then each of [`export::RATES`].
fn rate_rows(st: &State) -> Vec<LoudnessRow> {
    let format = format_of(st);
    let converts = st.env.ffmpeg.is_some();
    let kept = LoudnessRow {
        title: tr!("As recorded").into(),
        hint: tr!("The sample rate of the recording is kept.").into(),
        numbers: tr!("No change of sample rate").into(),
        enabled: true,
    };
    let rows = export::RATES.iter().map(|rate| {
        let allowed = export::allows_rate(format, *rate);
        let (title, hint) = if *rate == 44_100 {
            (tr!("44.1 kHz"), tr!("The rate of CDs and of many music services."))
        } else {
            (tr!("48 kHz"), tr!("The rate of video and of most podcasts."))
        };
        let hint = if !converts {
            tr!("Install ffmpeg to change the sample rate.")
        } else if !allowed {
            tr!("Opus is always written at 48 kHz.")
        } else {
            hint
        };
        LoudnessRow {
            title: title.into(),
            hint: hint.into(),
            numbers: format!("{rate} Hz").into(),
            enabled: converts && allowed,
        }
    });
    std::iter::once(kept).chain(rows).collect()
}

/// What the page shows of the open recording beyond the waveform.
pub fn push(ui: &AppWindow, st: &State) {
    let page = ui.global::<RecordingsPage>();
    let d = &st.detail;
    let dur = st.wave_duration;
    let speeds: Vec<SharedString> = SPEEDS.iter().map(|s| speed_text(*s).into()).collect();
    set_rows(page.get_speeds(), speeds, |m| page.set_speeds(m));
    page.set_speed(d.speed as i32);
    page.set_speed_available(speed_available(st));
    page.set_speed_note(
        if st.env.ffmpeg.is_none() {
            tr!("Install ffmpeg to listen at another speed.")
        } else {
            String::new()
        }
        .into(),
    );
    let marks: Vec<MarkerRow> = d
        .markers
        .iter()
        .enumerate()
        .map(|(i, m)| MarkerRow {
            name: m.name(i + 1).into(),
            time: text(m.seconds).into(),
            fraction: fraction(st, m.seconds),
        })
        .collect();
    set_rows(page.get_markers(), marks, |m| page.set_markers(m));
    let zones: Vec<Zone> =
        d.cuts.list().iter().map(|c| Zone { from: fraction(st, c.start), to: fraction(st, c.end) }).collect();
    set_rows(page.get_cut_zones(), zones, |m| page.set_cut_zones(m));
    let (first, second) = (d.start.or(d.end), d.end.or(d.start));
    if let (Some(a), Some(b)) = (first, second) {
        page.set_passage(Zone { from: fraction(st, a.min(b)), to: fraction(st, a.max(b)) });
    }
    page.set_passage_shown(d.start.is_some() || d.end.is_some());
    page.set_passage_text(passage_text(d.start, d.end).into());
    page.set_can_remove_passage(
        matches!((d.start, d.end), (Some(a), Some(b)) if (a - b).abs() >= cuts::LEAST_S),
    );
    let rows: Vec<CutRow> = d
        .cuts
        .list()
        .iter()
        .enumerate()
        .map(|(i, c)| CutRow {
            text: cut_text(d.cuts.place(i, dur), c.start, c.end).into(),
            length: text(c.length()).into(),
        })
        .collect();
    set_rows(page.get_cuts(), rows, |m| page.set_cuts(m));
    page.set_can_undo(d.cuts.can_undo());
    page.set_can_redo(d.cuts.can_redo());
    page.set_cut_summary(
        if d.cuts.is_empty() {
            tr!("Nothing is cut: the export keeps all of the recording.")
        } else {
            tr!(
                "After the cuts: {kept} instead of {all}",
                kept = text(d.cuts.kept_length(dur)),
                all = text(dur)
            )
        }
        .into(),
    );
    let loud: Vec<LoudnessRow> = Loudness::ALL
        .iter()
        .map(|l| {
            let enabled = st.env.ffmpeg.is_some() || l.lufs().is_none();
            LoudnessRow {
                title: l.title().into(),
                hint: if enabled { l.hint() } else { tr!("Install ffmpeg to change the volume.") }.into(),
                numbers: l.numbers().into(),
                enabled,
            }
        })
        .collect();
    set_rows(page.get_loudness_rows(), loud, |m| page.set_loudness_rows(m));
    page.set_loudness(Loudness::ALL.iter().position(|l| *l == loudness_of(st)).unwrap_or(0) as i32);
    set_rows(page.get_rate_rows(), rate_rows(st), |m| page.set_rate_rows(m));
    page.set_rate(
        rate_of(st).and_then(|r| export::RATES.iter().position(|x| *x == r)).map_or(0, |i| i as i32 + 1),
    );
    page.set_tag_title(effective_title(st).into());
    page.set_tag_author(st.settings.author.as_str().into());
    page.set_tag_show(st.settings.show.as_str().into());
    let cover = cover_path(st).and_then(|p| slint::Image::load_from_path(&p).ok());
    page.set_has_cover(cover.is_some());
    if let Some(image) = cover {
        page.set_cover(image);
    }
    let format = format_of(st);
    page.set_can_choose_cover(st.env.picker.is_some());
    page.set_cover_note(
        if export::carries_cover(format) {
            tr!("The cover is written in the file.")
        } else {
            tr!("{format} files cannot hold a cover: it is left out.", format = format.label())
        }
        .into(),
    );
    let kept = d.markers.iter().filter(|m| d.cuts.skip_to(m.seconds).is_none()).count();
    page.set_chapters_note(
        if kept == 0 {
            String::new()
        } else if export::carries_chapters(format) {
            trn!("{n} marker becomes a chapter.", "{n} markers become chapters.", kept)
        } else {
            tr!("{format} files have no chapters: the markers are left out.", format = format.label())
        }
        .into(),
    );
    page.set_export_estimate(
        job(st)
            .map(|j| {
                tr!("About {size} will be written.", size = crate::pages::settings::size_text(j.estimate()))
            })
            .unwrap_or_default()
            .into(),
    );
    let ticked = if d.ticked.is_empty() { Vec::new() } else { exported(st) };
    page.set_export_recordings(ticked.len() as i32);
    page.set_export_ticked(match ticked.as_slice() {
        [(local, _)] => local.name.as_str().into(),
        _ => SharedString::new(),
    });
    page.set_export_progress(d.progress);
    page.set_export_stage(d.stage.as_str().into());
    page.set_local_name(st.selected_local().map(|l| l.name.as_str()).unwrap_or_default().into());
}

fn save(ui: &AppWindow, st: &mut State) {
    let Some(dir) = st.detail.dir.clone() else { return };
    let cuts = st.detail.cuts.list().to_vec();
    let d = &mut st.detail;
    d.sidecar.set_cuts(d.apart.as_deref(), cuts);
    if let Err(e) = cuts::save(&dir, &st.detail.sidecar) {
        notify(ui, ToastKind::Warning, tr!("The cuts could not be kept: {error}", error = e));
    }
}

fn after_edit(ui: &AppWindow, st: &mut State) {
    save(ui, st);
    st.export_summary.clear();
    push_local(ui, st);
}

fn edit(ui: &AppWindow, change: impl FnOnce(&mut State) -> bool) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if change(&mut st) {
            after_edit(ui, &mut st);
        } else {
            push_local(ui, &st);
        }
    });
}

fn jump(ui: &AppWindow, delta: f64) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(path) = st.wave_path.clone() else { return };
        if st.wave_duration <= 0.0 {
            return;
        }
        let to = (position(&st) + delta).clamp(0.0, st.wave_duration);
        if st.playback.is_some() {
            play_from(ui, &mut st, path, to);
        } else {
            st.play_from = to;
        }
        push_local(ui, &st);
        push_position(ui, &st);
    });
}

fn set_speed(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(i) = usize::try_from(index).ok().filter(|i| *i < SPEEDS.len()) else { return };
        st.detail.speed = i;
        if st.playback.is_some()
            && let Some(path) = st.wave_path.clone()
        {
            let at = position(&st);
            play_from(ui, &mut st, path, at);
        }
        push_local(ui, &st);
        push_position(ui, &st);
    });
}

fn set_tags(ui: &AppWindow, title: &str, author: &str, show: &str) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let name = st.selected_local().map(|l| l.name.clone()).unwrap_or_default();
        let title = title.trim();
        st.detail.sidecar.title = if title == name { String::new() } else { title.to_string() };
        st.settings.author = author.trim().to_string();
        st.settings.show = show.trim().to_string();
        let _ = st.settings.save(&st.env.settings_path);
        save(ui, &mut st);
        ui.global::<RecordingsPage>().set_export_estimate(SharedString::new());
    });
}

fn set_loudness(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if let Some(l) = usize::try_from(index).ok().and_then(|i| Loudness::ALL.get(i)).copied() {
            st.detail.loudness = l;
            st.settings.loudness = l.code().to_string();
            let _ = st.settings.save(&st.env.settings_path);
        }
        push_local(ui, &st);
    });
}

fn set_rate(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let rate = match index {
            0 => Some(None),
            n => usize::try_from(n - 1).ok().and_then(|i| export::RATES.get(i)).map(|r| Some(*r)),
        };
        if let Some(rate) = rate {
            st.detail.rate = rate;
            st.settings.sample_rate = rate.unwrap_or(0);
            let _ = st.settings.save(&st.env.settings_path);
        }
        push_local(ui, &st);
    });
}

fn choose_cover(ui: &AppWindow) {
    let Some(picker) = with_state(ui, |s| s.borrow().env.picker.clone()).flatten() else { return };
    let weak = ui.as_weak();
    let ask = move || picker.ask_one(&dialogs::Request::Cover);
    let apply = move |ui: AppWindow, picked: Option<PathBuf>| {
        let Some(image) = picked else { return };
        with_state(&ui, |shared| {
            let mut st = shared.borrow_mut();
            let Some(dir) = st.selected_local().map(|l| l.dir.clone()) else { return };
            let ext = image.extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
            let name = free_name(&dir, "cover", Some(&ext));
            match fs::copy(&image, dir.join(&name)) {
                Ok(_) => {
                    st.detail.sidecar.cover = name;
                    save(&ui, &mut st);
                }
                Err(e) => {
                    notify(&ui, ToastKind::Error, tr!("The cover could not be copied: {error}", error = e))
                }
            }
            push_local(&ui, &st);
        });
    };
    if with_state(ui, |s| s.borrow().env.background).unwrap_or(true) {
        std::thread::spawn(move || {
            let picked = ask();
            let _ = weak.upgrade_in_event_loop(move |ui| apply(ui, picked));
        });
    } else if let Some(ui) = weak.upgrade() {
        apply(ui, ask());
    }
}

/// The recordings that an export writes, each with its tracks: those ticked on the shelf, else the
/// open one. A recording without a track to write is left out.
fn exported(st: &State) -> Vec<(&LocalRecording, Vec<&Track>)> {
    let Some(open) = st.selected_local() else { return Vec::new() };
    let ticked = &st.detail.ticked;
    st.locals
        .iter()
        .filter(|l| if ticked.is_empty() { l.dir == open.dir } else { ticked.contains(&l.dir) })
        .map(|local| {
            let chosen = if local.dir == open.dir {
                local.tracks.iter().filter(|t| st.track_selected.contains(&t.relative)).collect()
            } else {
                local.main_tracks()
            };
            (local, chosen)
        })
        .filter(|(_, chosen)| !chosen.is_empty())
        .collect()
}

/// The recordings to export and what to write of each.
pub fn job(st: &State) -> Option<Job> {
    let open = st.selected_local()?;
    let mut items = Vec::new();
    for (local, chosen) in exported(st) {
        let is_open = local.dir == open.dir;
        let sidecar = if is_open { st.detail.sidecar.clone() } else { cuts::load(&local.dir) };
        let title = if sidecar.title.trim().is_empty() { local.name.clone() } else { sidecar.title.clone() };
        let cover =
            (!sidecar.cover.is_empty()).then(|| local.dir.join(&sidecar.cover)).filter(|p| p.is_file());
        let item = |name: String, tracks: &[&Track], mix: bool, title: String| {
            let longest = tracks.iter().max_by(|a, b| a.duration_s.total_cmp(&b.duration_s));
            let duration = longest.map_or(0.0, |t| t.duration_s);
            let apart = longest.and_then(|t| apart(local, t));
            let cuts = if is_open && apart == st.detail.apart {
                st.detail.cuts.clone()
            } else {
                Cuts::new(sidecar.cuts_of(apart.as_deref()))
            };
            Item {
                name,
                inputs: tracks
                    .iter()
                    .map(|t| local.files(t).into_iter().map(|(file, _)| file).collect())
                    .collect(),
                mix,
                rate: tracks.first().map_or(48_000, |t| t.sample_rate),
                channels: if mix { 2 } else { tracks.first().map_or(2, |t| t.channels) },
                duration,
                kept: cuts.kept(duration),
                tags: Tags {
                    title,
                    author: st.settings.author.clone(),
                    show: st.settings.show.clone(),
                    cover: cover.clone(),
                },
                chapters: export::chapters(&markers_of(local, apart.as_deref()), &cuts, duration),
            }
        };
        if is_open && st.mix && chosen.len() > 1 {
            items.push(item(
                tr!("{recording} (mix of {count} tracks)", recording = local.name, count = chosen.len()),
                &chosen,
                true,
                title,
            ));
        } else if chosen.len() == 1 {
            items.push(item(local.name.clone(), &chosen, false, title));
        } else {
            for t in chosen {
                items.push(item(
                    format!("{} - {}", local.name, t.title),
                    &[t],
                    false,
                    format!("{title} - {}", t.title),
                ));
            }
        }
    }
    (!items.is_empty()).then(|| Job {
        items,
        destination: exports_dir(&st.folder()),
        format: format_of(st),
        loudness: loudness_of(st),
        rate: rate_of(st),
    })
}

fn export_outcome_text(outcome: &Outcome) -> String {
    let result = local::ExportResult { written: outcome.written.clone(), failed: outcome.failed.clone() };
    if outcome.cancelled {
        if result.written.is_empty() {
            tr!("The export was stopped. Nothing was written.")
        } else {
            tr!(
                "The export was stopped after {files}.",
                files = trn!("{n} file", "{n} files", result.written.len())
            )
        }
    } else {
        super::export_text(&result)
    }
}

fn progress(ui: &AppWindow, p: Progress) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.detail.progress = p.fraction as f32;
        st.detail.stage = if p.count > 1 {
            tr!("Exporting {n} of {count}: {name}", n = p.index + 1, count = p.count, name = p.name)
        } else {
            tr!("Exporting {name}", name = p.name)
        };
        let page = ui.global::<RecordingsPage>();
        page.set_export_progress(st.detail.progress);
        page.set_export_stage(st.detail.stage.as_str().into());
    });
}

fn finish(ui: &AppWindow, outcome: Outcome, took: Duration) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        st.export_busy = false;
        st.detail.cancel = None;
        st.detail.writer = None;
        st.detail.progress = 0.0;
        st.detail.stage.clear();
        st.export_summary = export_outcome_text(&outcome);
        let kind = if outcome.failed.is_empty() && !outcome.cancelled {
            ToastKind::Success
        } else if outcome.cancelled {
            ToastKind::Info
        } else {
            ToastKind::Error
        };
        if !outcome.cancelled {
            crate::desktop::job_finished(&st.export_summary, !outcome.failed.is_empty(), took);
        }
        notify(ui, kind, st.export_summary.clone());
        push_local(ui, &st);
    });
}

/// Writes the recordings that are ticked, or the open one, in a thread of its own.
pub fn export_now(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        if st.export_busy {
            return;
        }
        let Some(job) = job(&st) else { return };
        if let Some(problem) = job.space_problem() {
            st.export_summary = problem.clone();
            notify(ui, ToastKind::Warning, problem);
            push_local(ui, &st);
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        st.detail.cancel = Some(cancel.clone());
        st.export_busy = true;
        st.export_summary.clear();
        st.detail.progress = 0.0;
        st.detail.stage = tr!("Getting ready to export…");
        let (ffmpeg, background, weak) = (st.env.ffmpeg.clone(), st.env.background, ui.as_weak());
        push_local(ui, &st);
        let started = Instant::now();
        if background {
            st.detail.writer = Some(std::thread::spawn(move || {
                let beat = weak.clone();
                let outcome = export::run(&job, ffmpeg.as_deref(), &cancel, move |p| {
                    let _ = beat.upgrade_in_event_loop(move |ui| progress(&ui, p));
                });
                let _ = weak.upgrade_in_event_loop(move |ui| finish(&ui, outcome, started.elapsed()));
            }));
            return;
        }
        drop(st);
        if let Some(ui) = weak.upgrade() {
            let outcome = export::run(&job, ffmpeg.as_deref(), &cancel, |p| progress(&ui, p));
            finish(&ui, outcome, started.elapsed());
        }
    });
}

fn cancel_export(ui: &AppWindow) {
    with_state(ui, |shared| {
        if let Some(flag) = &shared.borrow().detail.cancel {
            flag.store(true, Ordering::SeqCst);
        }
    });
}

/// Stops the export that runs, as the application closes, and gives it the time to remove the file
/// it was writing.
pub fn abandon(st: &mut State) {
    let (Some(flag), Some(writer)) = (st.detail.cancel.take(), st.detail.writer.take()) else { return };
    flag.store(true, Ordering::SeqCst);
    let since = Instant::now();
    while !writer.is_finished() && since.elapsed() < QUIT_WAIT {
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn toggle_local(ui: &AppWindow, index: i32) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(dir) = usize::try_from(index).ok().and_then(|i| st.locals.get(i)).map(|l| l.dir.clone())
        else {
            return;
        };
        if !st.detail.ticked.remove(&dir) {
            st.detail.ticked.insert(dir);
        }
        push_local(ui, &st);
    });
}

fn rename(ui: &AppWindow, name: &str) {
    let name = name.trim().to_string();
    if name.is_empty() {
        return;
    }
    let renamed = with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let local = st.selected_local().cloned()?;
        if st.export_busy {
            let text = tr!("Wait for the export to end before renaming this recording.");
            notify(ui, ToastKind::Warning, text);
            return None;
        }
        if st.computer.as_ref().is_some_and(|c| c.recorder.folder() == local.dir) {
            notify(
                ui,
                ToastKind::Warning,
                tr!("Stop recording on this computer before renaming this recording."),
            );
            return None;
        }
        stop_playback(&mut st);
        let parent = local.dir.parent()?.to_path_buf();
        let current = local.dir.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        let wanted = safe_name(&name);
        let target = if wanted == current {
            local.dir.clone()
        } else {
            parent.join(free_name(&parent, &wanted, None))
        };
        if target != local.dir
            && let Err(e) = fs::rename(&local.dir, &target)
        {
            notify(ui, ToastKind::Error, tr!("The recording could not be renamed: {error}", error = e));
            return None;
        }
        let mut note = copies::read_note(&target).unwrap_or(Note {
            origin: Origin::Unknown,
            created_ms: local.created_ms,
            ..Note::default()
        });
        note.name = name.clone();
        if let Err(e) = copies::write_note(&target, &note) {
            notify(ui, ToastKind::Warning, tr!("The new name could not be kept: {error}", error = e));
        }
        if st.detail.ticked.remove(&local.dir) {
            st.detail.ticked.insert(target.clone());
        }
        st.detail.dir = None;
        st.refresh_copied();
        st.rescan();
        st.local_selected = st.locals.iter().position(|l| l.dir == target);
        Some(st.local_selected)
    })
    .flatten();
    if let Some(Some(index)) = renamed {
        super::select_local(ui, index as i32);
        notify(ui, ToastKind::Success, tr!("Renamed to {name}.", name = name));
    }
}

fn trash(ui: &AppWindow) {
    with_state(ui, |shared| {
        let mut st = shared.borrow_mut();
        let Some(local) = st.selected_local().cloned() else { return };
        if st.export_busy {
            let text = tr!("Wait for the export to end before moving this recording to the trash.");
            notify(ui, ToastKind::Warning, text);
            return;
        }
        if st.computer.as_ref().is_some_and(|c| c.recorder.folder() == local.dir) {
            notify(
                ui,
                ToastKind::Warning,
                tr!("Stop recording on this computer before moving this recording to the trash."),
            );
            return;
        }
        stop_playback(&mut st);
        match DesktopTrash.trash(&local.dir) {
            Ok(()) => {
                st.detail.ticked.remove(&local.dir);
                st.detail.dir = None;
                st.local_selected = None;
                st.wave_path = None;
                st.refresh_copied();
                st.rescan();
                notify(ui, ToastKind::Success, tr!("{name} was moved to the trash.", name = local.name));
            }
            Err(e) => notify(
                ui,
                ToastKind::Error,
                tr!("The recording could not be moved to the trash: {error}", error = e),
            ),
        }
        push_all(ui, &st);
        push_position(ui, &st);
    });
}

/// Connects the callbacks of the open recording.
pub fn wire(ui: &AppWindow) {
    let page = ui.global::<RecordingsPage>();
    let on = |f: fn(&AppWindow)| {
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                f(&ui);
            }
        }
    };
    let weak = ui.as_weak();
    page.on_jump(move |s| {
        if let Some(ui) = weak.upgrade() {
            jump(&ui, f64::from(s));
        }
    });
    let weak = ui.as_weak();
    page.on_set_speed(move |i| {
        if let Some(ui) = weak.upgrade() {
            set_speed(&ui, i);
        }
    });
    page.on_cut_before(on(|ui| {
        edit(ui, |st| {
            let at = position(st);
            let duration = st.wave_duration;
            st.detail.cuts.remove(0.0, at, duration)
        })
    }));
    page.on_cut_after(on(|ui| {
        edit(ui, |st| {
            let at = position(st);
            let duration = st.wave_duration;
            st.detail.cuts.remove(at, duration, duration)
        })
    }));
    page.on_passage_from(on(|ui| {
        edit(ui, |st| {
            st.detail.start = Some(position(st));
            false
        })
    }));
    page.on_passage_to(on(|ui| {
        edit(ui, |st| {
            st.detail.end = Some(position(st));
            false
        })
    }));
    page.on_remove_passage(on(|ui| {
        edit(ui, |st| {
            let (Some(a), Some(b)) = (st.detail.start, st.detail.end) else { return false };
            let duration = st.wave_duration;
            let changed = st.detail.cuts.remove(a.min(b), a.max(b), duration);
            st.detail.start = None;
            st.detail.end = None;
            let _ = changed;
            true
        })
    }));
    let weak = ui.as_weak();
    page.on_restore_cut(move |i| {
        if let Some(ui) = weak.upgrade() {
            edit(&ui, |st| usize::try_from(i).is_ok_and(|i| st.detail.cuts.restore(i)));
        }
    });
    page.on_undo_cut(on(|ui| edit(ui, |st| st.detail.cuts.undo())));
    page.on_redo_cut(on(|ui| edit(ui, |st| st.detail.cuts.redo())));
    let weak = ui.as_weak();
    page.on_set_loudness(move |i| {
        if let Some(ui) = weak.upgrade() {
            set_loudness(&ui, i);
        }
    });
    let weak = ui.as_weak();
    page.on_set_rate(move |i| {
        if let Some(ui) = weak.upgrade() {
            set_rate(&ui, i);
        }
    });
    let weak = ui.as_weak();
    page.on_set_tags(move |t, a, s| {
        if let Some(ui) = weak.upgrade() {
            set_tags(&ui, &t, &a, &s);
        }
    });
    page.on_choose_cover(on(choose_cover));
    page.on_remove_cover(on(|ui| {
        edit(ui, |st| {
            st.detail.sidecar.cover.clear();
            true
        })
    }));
    page.on_cancel_export(on(cancel_export));
    let weak = ui.as_weak();
    page.on_toggle_local(move |i| {
        if let Some(ui) = weak.upgrade() {
            toggle_local(&ui, i);
        }
    });
    let weak = ui.as_weak();
    page.on_rename_local(move |name| {
        if let Some(ui) = weak.upgrade() {
            rename(&ui, &name);
        }
    });
    page.on_trash_local(on(trash));
}
