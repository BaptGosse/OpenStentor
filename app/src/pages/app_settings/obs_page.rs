//! The OBS section of the settings: the control of OBS and its connection, then one switch for each
//! function: the video pads, the scenes on ordinary pads, the faders that follow an input. Nothing is
//! assigned until the person chooses. What they choose is kept in the preferences, and the pads get
//! their bindings at once, through the same path as the editor of a pad.

use std::rc::Rc;
use std::time::Duration;

use openstentor_device::controls;
use openstentor_device::pads::{self as device_pads, Grid, PadType};
use openstentor_i18n::tr;
use openstentor_protocol::Node;
use slint::{ComponentHandle, Model, SharedString, Timer, TimerMode};

use super::{Shared, pad_link};
use crate::api::obs::{self, Do, Link, State};
use crate::api::obs_show::{self, FaderLink, Setup};
use crate::api::video_pads::{self, VideoSetup};
use crate::desktop;
use crate::pages::Editor;
use crate::pages::pad_actions::PadTrigger;
use crate::pages::pads::{self, session};
use crate::pages::recordings::set_rows;
use crate::prefs::Preferences;
use crate::window::At;
use crate::{AppWindow, ObsFader, ObsPage, ObsSlot, ObsVideoRow, PadsPage};

/// How often the page looks at what OBS does.
const LOOK: Duration = Duration::from_millis(500);

/// What a pad of the bank is, for the switcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    Trigger,
    Empty,
    Video,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
struct SlotView {
    label: String,
    choice: i32,
    lamp: i32,
    take: bool,
    ready: Ready,
}

#[derive(Clone, Debug, PartialEq)]
struct View {
    control: bool,
    status: String,
    connected: bool,
    pads: bool,
    banks: Vec<String>,
    bank: i32,
    slots: Vec<SlotView>,
    scenes: Vec<String>,
    take_choices: Vec<String>,
    take: i32,
    /// 0 the transition chosen in OBS, 1 a cut, 2 a fade.
    transition: i32,
    duration: i32,
    tally: bool,
    note: String,
    can_make: bool,
    faders_on: bool,
    faders: Vec<(String, i32)>,
    inputs: Vec<String>,
    video: bool,
    video_found: bool,
    video_tally: bool,
    video_in_order: bool,
    video_scenes: Vec<String>,
    video_rows: Vec<VideoRow>,
}

/// A key of the video pads and what it does in OBS; `kind` is the one of `ObsVideoRow`.
#[derive(Clone, Debug, Default, PartialEq)]
struct VideoRow {
    label: String,
    kind: i32,
    choice: i32,
    text: String,
    /// Where the console has this key, empty when it has none.
    place: String,
}

/// The first row of each kind of video key in the list shown.
const ROW_SCENE: usize = video_pads::CAMERAS;
const ROW_MEDIA: usize = ROW_SCENE + video_pads::LETTERS;
const ROW_OVERLAY: usize = ROW_MEDIA + video_pads::LETTERS;
const ROW_BLACK: usize = ROW_OVERLAY + video_pads::LETTERS;

/// `known`, then the names chosen earlier that OBS does not tell now: it is closed, or they are gone.
fn with_chosen<'a>(known: &[String], chosen: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut all = known.to_vec();
    for name in chosen.filter(|n| !n.is_empty()) {
        if !all.contains(name) {
            all.push(name.clone());
        }
    }
    all
}

/// The scenes a pad can be given, in the order of the lists of the page.
fn scenes_offered(setup: &Setup, live: &State) -> Vec<String> {
    let video = &setup.video;
    let chosen = setup.scenes.iter().chain(&video.cameras).chain(&video.scenes).chain([&video.black]);
    with_chosen(&live.scenes, chosen)
}

/// The inputs of OBS a fader can be given, in the order of the lists of the page.
fn inputs_offered(setup: &Setup, live: &State) -> Vec<String> {
    let known: Vec<String> = live.inputs.iter().map(|i| i.name.clone()).collect();
    with_chosen(&known, setup.faders.iter().map(|f| &f.input))
}

/// The name at `choice` of a list of the page, whose first line is "none".
fn picked(names: &[String], choice: i32) -> Option<String> {
    usize::try_from(choice - 1).ok().and_then(|i| names.get(i).cloned())
}

/// The line of `name` in a list of the page, 0 for "none".
fn line_of(names: &[String], name: &str) -> i32 {
    names.iter().position(|n| n == name).map_or(0, |i| i as i32 + 1)
}

/// The keys of the video pads, in the order of [`video_pads::choices`], with what each does in OBS.
/// `places` says where the console has a key, by its `padRCVSyncPadType`.
fn video_rows(
    video: &VideoSetup,
    live: &State,
    offered: &[String],
    places: &[(i32, String)],
) -> Vec<VideoRow> {
    let at = |scene: &str| line_of(offered, scene);
    let named = |list: &[String], n: usize| list.get(n).cloned().unwrap_or_default();
    let in_order = |n: usize| live.scenes.get(n).filter(|_| video.in_order).cloned().unwrap_or_default();
    let choices = video_pads::choices();
    choices
        .into_iter()
        .enumerate()
        .map(|(row, (raw, label))| {
            let place =
                places.iter().find(|(key, _)| *key == raw).map(|(_, p)| p.clone()).unwrap_or_default();
            let (kind, choice, text) = match row {
                0..ROW_SCENE => (1, at(&named(&video.cameras, row)), in_order(row)),
                ROW_SCENE..ROW_MEDIA => {
                    let n = row - ROW_SCENE;
                    (1, at(&named(&video.scenes, n)), in_order(n))
                }
                ROW_MEDIA..ROW_OVERLAY => (2, 0, named(&video.media, row - ROW_MEDIA)),
                ROW_OVERLAY..ROW_BLACK => (2, 0, named(&video.overlays, row - ROW_OVERLAY)),
                ROW_BLACK => (3, at(&video.black), String::new()),
                _ => (0, 0, video_pads::meaning(video, &live.scenes, raw)),
            };
            VideoRow { label, kind, choice, text, place }
        })
        .collect()
}

/// The setup with one place for each pad of a bank of the console shown.
pub fn effective(setup: &Setup, per_bank: usize) -> Setup {
    let mut full = setup.clone();
    full.scenes.resize(per_bank, String::new());
    full
}

fn note(setup: &Setup, kinds: &[Ready]) -> String {
    let any = |wanted: Ready| kinds.contains(&wanted);
    let used = |wanted: Ready| kinds.iter().enumerate().any(|(slot, k)| *k == wanted && setup.uses(slot));
    if any(Ready::Video) {
        tr!(
            "This bank holds video pads, which already drive OBS by themselves. Choose another bank, or turn this off."
        )
    } else if !(0..kinds.len()).any(|slot| setup.uses(slot)) {
        tr!("Nothing is assigned yet. Choose a scene for each pad you want to use.")
    } else if used(Ready::Other) {
        tr!(
            "Some pads of this bank play a sound or do something else. A pad must be a MIDI trigger pad to switch a scene: change its type in Pads. Nothing here changes a pad that has content."
        )
    } else if used(Ready::Empty) {
        tr!(
            "Some pads are empty. A pad must be a MIDI trigger pad to switch a scene: the key below makes the empty ones trigger pads and leaves every other pad alone."
        )
    } else {
        tr!("Press a pad of this bank: its scene goes on air, or in preview in studio mode.")
    }
}

fn view(
    prefs: &Preferences,
    live: &State,
    kinds: &[Ready],
    virtuals: &[u8],
    places: &[(i32, String)],
) -> View {
    let per_bank = kinds.len();
    let setup = effective(&prefs.obs_setup, per_bank);
    let offered = scenes_offered(&setup, live);
    let inputs_offered = inputs_offered(&setup, live);
    let slots = (0..per_bank)
        .map(|slot| SlotView {
            label: tr!("Pad {number}", number = slot + 1),
            choice: setup.scenes.get(slot).map_or(0, |s| line_of(&offered, s)),
            lamp: match obs_show::lamp(&setup, live, slot) {
                obs_show::Lamp::Air => 1,
                obs_show::Lamp::Preview => 2,
                obs_show::Lamp::Off => 0,
            },
            take: setup.take.is_some_and(|t| usize::from(t) == slot),
            ready: kinds[slot],
        })
        .collect();
    let mut scenes = vec![tr!("No scene")];
    scenes.extend(offered.iter().cloned());
    let mut take_choices = vec![tr!("No take pad")];
    take_choices.extend((0..per_bank).map(|slot| tr!("Pad {number}", number = slot + 1)));
    let mut inputs = vec![tr!("Nothing")];
    inputs.extend(inputs_offered.iter().cloned());
    let faders = virtuals
        .iter()
        .enumerate()
        .map(|(n, channel)| {
            let at = setup.input_chosen(*channel).map_or(0, |input| line_of(&inputs_offered, input));
            (tr!("Virtual fader {number}", number = n + 1), at)
        })
        .collect();
    let first = if setup.video.in_order { tr!("Automatic") } else { tr!("Nothing") };
    View {
        control: prefs.obs_control,
        status: if prefs.obs_control {
            obs_show::link_words(&live.link)
        } else {
            obs_show::link_words(&Link::Off)
        },
        connected: prefs.obs_control && live.link == Link::Connected,
        pads: setup.pads,
        banks: (0..8).map(|n| tr!("Bank {number}", number = n + 1)).collect(),
        bank: i32::from(setup.bank).min(7),
        slots,
        scenes,
        take_choices,
        take: setup.take.map_or(0, |t| i32::from(t) + 1),
        transition: if setup.transition.own { 1 + i32::from(setup.transition.fade) } else { 0 },
        duration: setup.transition.duration_ms as i32,
        tally: setup.tally,
        note: note(&setup, kinds),
        can_make: kinds.iter().enumerate().any(|(slot, k)| *k == Ready::Empty && setup.uses(slot)),
        faders_on: setup.faders_on,
        faders,
        inputs,
        video: setup.video.enabled,
        video_found: !places.is_empty(),
        video_tally: setup.video.tally,
        video_in_order: setup.video.in_order,
        video_scenes: std::iter::once(first).chain(offered.iter().cloned()).collect(),
        video_rows: video_rows(&setup.video, live, &offered, places),
    }
}

fn settings() -> Option<Rc<Shared>> {
    let mut found = None;
    crate::desk::with(|desk| found = desk.settings());
    found
}

fn grid(ui: &AppWindow) -> Grid {
    session::grid(ui)
}

/// What each pad of `bank` is, from the pads the page of the pads shows.
fn kinds(ui: &AppWindow, bank: usize) -> Vec<Ready> {
    let grid = grid(ui);
    let pads = ui.global::<PadsPage>().get_pads();
    (0..grid.per_bank())
        .map(|slot| {
            let index = grid.pad_index(bank, slot);
            let found = index.and_then(|i| pads.iter().find(|p| p.index == i));
            match found {
                Some(p) if p.present && p.kind == PadType::Trigger.raw() => Ready::Trigger,
                Some(p) if p.present && p.kind == PadType::Video.raw() => Ready::Video,
                Some(p) if p.present && p.kind != 0 => Ready::Other,
                _ => Ready::Empty,
            }
        })
        .collect()
}

/// The channels of the virtual faders of the console shown, counted from 1.
fn virtuals(tree: &Node) -> Vec<u8> {
    controls::strips(tree)
        .iter()
        .filter(|s| s.is_virtual)
        .filter_map(|s| u8::try_from(s.index + 1).ok())
        .take(obs_show::MAX_FADERS)
        .collect()
}

/// The keys the video pads of the console have: the `padRCVSyncPadType` and where the pad is.
fn video_places(tree: &Node) -> Vec<(i32, String)> {
    let per_bank = i32::try_from(Grid::of(tree).per_bank()).unwrap_or(8).max(1);
    device_pads::pads(tree)
        .into_iter()
        .filter(|p| p.kind == PadType::Video)
        .map(|p| {
            let (bank, pad) = (p.index / per_bank + 1, p.index % per_bank + 1);
            (p.rcv_sync_pad_type, tr!("Bank {bank}, pad {pad}", bank = bank, pad = pad))
        })
        .collect()
}

#[derive(Default)]
struct Last {
    view: Option<View>,
    /// The bank looked at last and what its pads were.
    ready: (usize, Vec<Ready>),
    /// The page shows [`sample`], which nothing replaces.
    sample: bool,
    timer: Timer,
}

fn strings(items: &[String]) -> Vec<SharedString> {
    items.iter().map(|s| s.as_str().into()).collect()
}

/// Whether a pad of the bank has just been made a trigger pad, so that it can be linked to its scene.
fn became_trigger(before: &(usize, Vec<Ready>), bank: usize, now: &[Ready]) -> bool {
    before.0 == bank
        && before.1.len() == now.len()
        && before.1.iter().zip(now).any(|(a, b)| *a != Ready::Trigger && *b == Ready::Trigger)
}

/// Fills the section with what the preferences and OBS say now.
pub fn show(ui: &AppWindow) {
    if ui.state::<Last>().borrow().sample {
        return;
    }
    let Some(shared) = settings() else { return };
    let prefs = shared.prefs.borrow().clone();
    let live = obs::live().state();
    let bank = usize::from(prefs.obs_setup.bank).min(7);
    let ready = kinds(ui, bank);
    let last = ui.state::<Last>();
    let before = std::mem::replace(&mut last.borrow_mut().ready, (bank, ready.clone()));
    if prefs.obs_control && prefs.obs_setup.pads && became_trigger(&before, bank, &ready) {
        relink(ui, |_, _| {});
        return;
    }
    let tree = if prefs.obs_control { session::tree(ui) } else { None };
    let (virtuals, places) = tree.map(|t| (virtuals(&t), video_places(&t))).unwrap_or_default();
    let now = view(&prefs, &live, &ready, &virtuals, &places);
    if last.borrow().view.as_ref() == Some(&now) {
        return;
    }
    fill(ui, &now);
    last.borrow_mut().view = Some(now);
}

/// Invented scenes of OBS with one function on, for pictures: `video`, `pads`, or neither.
pub fn sample(ui: &AppWindow, function: &str) {
    let names = ["Opening", "Interview", "Wide shot", "Slides", "Music break", "Goodbye"].map(String::from);
    let live = State {
        link: Link::Connected,
        scenes: names.to_vec(),
        program: Some("Interview".into()),
        studio: true,
        preview: Some("Slides".into()),
        ..State::default()
    };
    let cameras = vec!["Interview".into(), "Wide shot".into()];
    let video = VideoSetup { enabled: function == "video", cameras, ..VideoSetup::default() };
    let scenes = names[..4].to_vec();
    let obs_setup = Setup { pads: function == "pads", scenes, video, ..Setup::default() };
    let prefs = Preferences { obs_control: true, obs_setup, ..Preferences::default() };
    let place = |pad: i32| tr!("Bank {bank}, pad {pad}", bank = 8, pad = pad);
    let keys = [0, 1, 2, 13, 14, 20, 28, 29];
    let places: Vec<_> = keys.iter().zip(1..).map(|(raw, pad)| (*raw, place(pad))).collect();
    fill(ui, &view(&prefs, &live, &[Ready::Trigger; 8], &[7, 8, 9], &places));
    ui.state::<Last>().borrow_mut().sample = true;
}

fn fill(ui: &AppWindow, now: &View) {
    let page = ui.global::<ObsPage>();
    page.set_control(now.control);
    page.set_status(now.status.as_str().into());
    page.set_connected(now.connected);
    page.set_pads(now.pads);
    set_rows(page.get_banks(), strings(&now.banks), |m| page.set_banks(m));
    page.set_bank(now.bank);
    let slots = now
        .slots
        .iter()
        .map(|s| ObsSlot {
            label: s.label.as_str().into(),
            choice: s.choice,
            lamp: s.lamp,
            take: s.take,
            ready: match s.ready {
                Ready::Trigger => 0,
                Ready::Empty => 1,
                Ready::Other => 2,
                Ready::Video => 3,
            },
        })
        .collect::<Vec<_>>();
    set_rows(page.get_slots(), slots, |m| page.set_slots(m));
    set_rows(page.get_scenes(), strings(&now.scenes), |m| page.set_scenes(m));
    set_rows(page.get_take_choices(), strings(&now.take_choices), |m| page.set_take_choices(m));
    page.set_take(now.take);
    page.set_transition(now.transition);
    page.set_duration(now.duration);
    page.set_tally(now.tally);
    page.set_note(now.note.as_str().into());
    page.set_can_make(now.can_make);
    page.set_faders_on(now.faders_on);
    let faders = now
        .faders
        .iter()
        .map(|(label, choice)| ObsFader { label: label.as_str().into(), choice: *choice })
        .collect::<Vec<_>>();
    set_rows(page.get_faders(), faders, |m| page.set_faders(m));
    set_rows(page.get_inputs(), strings(&now.inputs), |m| page.set_inputs(m));
    page.set_video(now.video);
    page.set_video_found(now.video_found);
    page.set_video_tally(now.video_tally);
    page.set_video_in_order(now.video_in_order);
    set_rows(page.get_video_scenes(), strings(&now.video_scenes), |m| page.set_video_scenes(m));
    let video_rows = now
        .video_rows
        .iter()
        .map(|row| ObsVideoRow {
            label: row.label.as_str().into(),
            kind: row.kind,
            choice: row.choice,
            text: row.text.as_str().into(),
            place: row.place.as_str().into(),
        })
        .collect::<Vec<_>>();
    set_rows(page.get_video_rows(), video_rows, |m| page.set_video_rows(m));
}

/// Changes the preferences and shows the result at once.
fn change(ui: &AppWindow, edit: impl FnOnce(&mut Preferences, &State)) {
    let Some(shared) = settings() else { return };
    let live = obs::live().state();
    if let Err(e) = shared.change(|p| edit(p, &live)) {
        say(ui, tr!("The settings could not be saved: {error}", error = e));
    }
    ui.state::<Last>().borrow_mut().view = None;
    show(ui);
}

fn say(ui: &AppWindow, text: String) {
    ui.global::<ObsPage>().set_result(text.as_str().into());
}

/// The pads of `bank` that send a MIDI message, by their place.
fn triggers(ui: &AppWindow, bank: u8) -> Vec<(usize, PadTrigger)> {
    let grid = grid(ui);
    let all = pad_link::pad_triggers(ui);
    (0..grid.per_bank())
        .filter_map(|slot| {
            let index = grid.pad_index(usize::from(bank).min(7), slot)?;
            Some((slot, *all.iter().find(|t| t.index == index)?))
        })
        .collect()
}

/// Changes what OBS does with the ordinary pads and links the pads at once. The pads of a bank left
/// behind, or of a function turned off, let go of their scenes: so do they when OBS is no longer
/// controlled.
fn relink(ui: &AppWindow, edit: impl FnOnce(&mut Preferences, &State)) {
    let Some(shared) = settings() else { return };
    let live = obs::live().state();
    let mut before = shared.prefs.borrow().clone();
    before.obs_setup = effective(&before.obs_setup, grid(ui).per_bank());
    let mut after = before.clone();
    edit(&mut after, &live);
    let active = |p: &Preferences| p.obs_control && p.obs_setup.pads;
    let moved = before.obs_setup.bank != after.obs_setup.bank;
    if active(&before) && (moved || !active(&after)) {
        let off = Setup { pads: false, ..before.obs_setup.clone() };
        obs_show::wire_pads(&mut after.midi_bindings, &triggers(ui, off.bank), &off);
    }
    let mut text = String::new();
    if active(&after) {
        let pads = triggers(ui, after.obs_setup.bank);
        if moved || !active(&before) {
            obs_show::adopt(&mut after.obs_setup, &after.midi_bindings, &pads);
        }
        let wired = obs_show::wire_pads(&mut after.midi_bindings, &pads, &after.obs_setup);
        let mut free = pads.iter().filter(|(slot, _)| !wired.busy.contains(slot));
        after.midi_enabled |= free.any(|(slot, _)| after.obs_setup.uses(*slot));
        if !wired.busy.is_empty() {
            let names: Vec<String> = wired.busy.iter().map(|s| (s + 1).to_string()).collect();
            text = tr!(
                "Pads {numbers} already do something else and were left as they are.",
                numbers = names.join(", ")
            );
        }
    }
    if let Err(e) = shared.change(|p| {
        p.obs_control = after.obs_control;
        p.obs_setup = after.obs_setup;
        p.midi_bindings = after.midi_bindings;
        p.midi_enabled = after.midi_enabled;
    }) {
        text = tr!("The settings could not be saved: {error}", error = e);
    }
    ui.state::<Last>().borrow_mut().view = None;
    say(ui, text);
    show(ui);
}

fn make_pads(ui: &AppWindow, edit: &Editor) {
    let Some(shared) = settings() else { return };
    let grid = grid(ui);
    let setup = effective(&shared.prefs.borrow().obs_setup, grid.per_bank());
    let bank = usize::from(setup.bank).min(7);
    let ready = kinds(ui, bank);
    let mut made = 0;
    for (slot, kind) in ready.iter().enumerate() {
        let Some(index) = grid.pad_index(bank, slot) else { continue };
        if *kind == Ready::Empty && setup.uses(slot) {
            edit(Box::new(move |tree| pads::create_writes(tree, index, PadType::Trigger.raw())));
            made += 1;
        }
    }
    say(ui, tr!("Pads made MIDI trigger pads: {count}.", count = made));
}

fn make_video_bank(ui: &AppWindow, edit: &Editor) {
    let bank = 7;
    edit(Box::new(move |tree| video_pads::bank_writes(tree, bank)));
    edit(Box::new(move |tree| video_pads::bank_writes(tree, bank)));
    ui.global::<ObsPage>().set_video_result(
        tr!(
            "Bank 8 is made the video bank: empty pads became video pads and video pads got the usual layout. A pad that does something else was left alone. Undo is in Pads."
        )
        .as_str()
        .into(),
    );
}

fn name_video_pads(ui: &AppWindow, edit: &Editor) {
    let Some(shared) = settings() else { return };
    let video = shared.prefs.borrow().obs_setup.video.clone();
    let scenes = obs::live().state().scenes;
    edit(Box::new(move |tree| video_pads::name_writes(tree, &video, &scenes)));
    ui.global::<ObsPage>().set_video_result(
        tr!("The video pads now carry their OBS names, except the ones you named yourself. Undo is in Pads.")
            .as_str()
            .into(),
    );
}

/// Connects the section of one window. The pads to make are written through `edit`.
pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<ObsPage>();

    let weak = ui.as_weak();
    page.on_control_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            relink(&ui, |p, _| p.obs_control = on);
        }
    });
    let weak = ui.as_weak();
    page.on_pads_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            relink(&ui, |p, _| p.obs_setup.pads = on);
        }
    });
    let weak = ui.as_weak();
    page.on_bank_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            relink(&ui, |p, _| p.obs_setup.bank = u8::try_from(i.clamp(0, 7)).unwrap_or(0));
        }
    });
    let weak = ui.as_weak();
    page.on_scene_picked(move |slot, choice| {
        if let Some(ui) = weak.upgrade() {
            relink(&ui, |p, live| {
                let name = picked(&scenes_offered(&p.obs_setup, live), choice).unwrap_or_default();
                if let Some(entry) = usize::try_from(slot).ok().and_then(|s| p.obs_setup.scenes.get_mut(s)) {
                    *entry = name;
                }
            });
        }
    });
    let weak = ui.as_weak();
    page.on_fill_pads(move || {
        if let Some(ui) = weak.upgrade() {
            relink(&ui, |p, live| {
                p.obs_setup.scenes = obs_show::first_scenes(&live.scenes, p.obs_setup.scenes.len());
            });
        }
    });
    let weak = ui.as_weak();
    page.on_take_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            relink(&ui, |p, _| {
                let places = p.obs_setup.scenes.len();
                p.obs_setup.take = u8::try_from(i - 1).ok().filter(|t| usize::from(*t) < places);
            });
        }
    });
    let weak = ui.as_weak();
    page.on_transition_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| {
                p.obs_setup.transition.own = i > 0;
                p.obs_setup.transition.fade = i == 2;
            });
        }
    });
    let weak = ui.as_weak();
    page.on_duration_changed(move |ms| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| {
                p.obs_setup.transition.duration_ms = u32::try_from(ms.clamp(50, 5000)).unwrap_or(300)
            });
        }
    });
    let weak = ui.as_weak();
    page.on_tally_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_setup.tally = on);
        }
    });
    let weak = ui.as_weak();
    page.on_video_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_setup.video.enabled = on);
        }
    });
    let weak = ui.as_weak();
    page.on_video_in_order_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_setup.video.in_order = on);
        }
    });
    let weak = ui.as_weak();
    page.on_faders_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_setup.faders_on = on);
        }
    });
    let weak = ui.as_weak();
    page.on_video_tally_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_setup.video.tally = on);
        }
    });
    let weak = ui.as_weak();
    page.on_video_scene_picked(move |row, choice| {
        let Some(ui) = weak.upgrade() else { return };
        let Ok(row) = usize::try_from(row) else { return };
        change(&ui, |p, live| {
            let name = picked(&scenes_offered(&p.obs_setup, live), choice).unwrap_or_default();
            let video = &mut p.obs_setup.video;
            match row {
                0..ROW_SCENE => video_pads::put(&mut video.cameras, row, &name),
                ROW_SCENE..ROW_MEDIA => video_pads::put(&mut video.scenes, row - ROW_SCENE, &name),
                ROW_BLACK => video.black = name,
                _ => {}
            }
        });
    });
    let weak = ui.as_weak();
    page.on_video_text_set(move |row, text| {
        let Some(ui) = weak.upgrade() else { return };
        let Ok(row) = usize::try_from(row) else { return };
        let text = text.trim().to_string();
        change(&ui, |p, _| {
            let video = &mut p.obs_setup.video;
            match row {
                ROW_MEDIA..ROW_OVERLAY => video_pads::put(&mut video.media, row - ROW_MEDIA, &text),
                ROW_OVERLAY..ROW_BLACK => video_pads::put(&mut video.overlays, row - ROW_OVERLAY, &text),
                _ => {}
            }
        });
    });
    let (weak, e) = (ui.as_weak(), edit.clone());
    page.on_make_video_bank(move || {
        if let Some(ui) = weak.upgrade() {
            make_video_bank(&ui, &e);
        }
    });
    let (weak, e) = (ui.as_weak(), edit.clone());
    page.on_name_video_pads(move || {
        if let Some(ui) = weak.upgrade() {
            name_video_pads(&ui, &e);
        }
    });
    let weak = ui.as_weak();
    page.on_make_pads(move || {
        if let Some(ui) = weak.upgrade() {
            make_pads(&ui, &edit);
        }
    });
    let weak = ui.as_weak();
    page.on_test(move |slot| {
        let Some(ui) = weak.upgrade() else { return };
        let Some(shared) = settings() else { return };
        let setup = effective(&shared.prefs.borrow().obs_setup, grid(&ui).per_bank());
        if let Some(scene) = usize::try_from(slot).ok().and_then(|s| setup.scene_at(s)) {
            obs::global().run(Do::Switch(scene.to_string()), desktop::say);
        }
    });
    let weak = ui.as_weak();
    page.on_fader_picked(move |index, choice| {
        let Some(ui) = weak.upgrade() else { return };
        let Some(tree) = session::tree(&ui) else { return };
        let channel = usize::try_from(index).ok().and_then(|i| virtuals(&tree).get(i).copied());
        let Some(channel) = channel else { return };
        change(&ui, |p, live| {
            let input = picked(&inputs_offered(&p.obs_setup, live), choice);
            p.obs_setup.faders.retain(|f| f.channel != channel);
            p.obs_setup.faders.extend(input.map(|input| FaderLink { channel, input }));
        });
    });

    let weak = ui.as_weak();
    let last = ui.state::<Last>();
    last.borrow().timer.start(TimerMode::Repeated, LOOK, move || {
        if let Some(ui) = weak.upgrade() {
            show(&ui);
        }
    });
    show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live() -> State {
        State {
            link: Link::Connected,
            scenes: vec!["Intro".into(), "Interview".into(), "Outro".into()],
            program: Some("Interview".into()),
            inputs: vec![obs::Input { name: "Mic/Aux".into(), muted: false, volume_db: None }],
            ..State::default()
        }
    }

    /// The pads of the bank switch the three scenes of [`live`].
    fn prefs(control: bool) -> Preferences {
        let scenes = vec!["Intro".into(), "Interview".into(), "Outro".into()];
        let obs_setup = Setup { pads: true, scenes, ..Setup::default() };
        Preferences { obs_control: control, obs_setup, ..Preferences::default() }
    }

    fn seen(prefs: &Preferences, kinds: &[Ready]) -> View {
        view(prefs, &live(), kinds, &[7, 8, 9], &[])
    }

    #[test]
    fn nothing_is_assigned_or_turned_on_until_the_person_chooses() {
        let fresh = Preferences { obs_control: true, ..Preferences::default() };
        let v = seen(&fresh, &[Ready::Empty; 4]);
        assert!(v.connected && !v.pads && !v.video && !v.faders_on && !v.tally && !v.video_in_order);
        assert!(v.slots.iter().all(|s| s.choice == 0 && s.lamp == 0));
        assert!(v.faders.iter().all(|f| f.1 == 0));
        assert_eq!(v.transition, 0, "the transition chosen in OBS");
        assert!(v.note.starts_with("Nothing is assigned yet") && !v.can_make);
        assert_eq!(v.video_scenes[0], "Nothing");
        let keys = v.video_rows.iter().filter(|r| r.kind != 0);
        assert!(keys.clone().count() == 28 && keys.clone().all(|r| r.choice == 0 && r.text.is_empty()));
        assert_eq!(effective(&Setup::default(), 4).scenes, ["", "", "", ""]);
    }

    #[test]
    fn the_page_shows_the_pad_on_air_and_the_choices() {
        let v = seen(&prefs(true), &[Ready::Trigger; 4]);
        assert!(v.control && v.connected && v.pads);
        assert_eq!(v.status, "Connected to OBS.");
        assert_eq!(v.slots.iter().map(|s| s.lamp).collect::<Vec<_>>(), [0, 1, 0, 0]);
        assert_eq!(v.slots.iter().map(|s| s.choice).collect::<Vec<_>>(), [1, 2, 3, 0]);
        assert_eq!(v.scenes, ["No scene", "Intro", "Interview", "Outro"]);
        assert_eq!(v.take_choices.len(), 5);
        assert_eq!(v.inputs, ["Nothing", "Mic/Aux"]);
        assert_eq!(v.faders.len(), 3);
        assert_eq!((v.take, v.duration), (0, 300));
        assert!(!v.can_make);
    }

    #[test]
    fn nothing_is_connected_while_the_control_is_off() {
        let v = seen(&prefs(false), &[Ready::Trigger; 4]);
        assert!(!v.control && !v.connected);
        assert_eq!(v.status, "Control OBS is off.");
    }

    #[test]
    fn the_page_says_what_the_pads_must_be() {
        let said = |kinds: [Ready; 4]| seen(&prefs(true), &kinds);
        let (t, e, o, v) = (Ready::Trigger, Ready::Empty, Ready::Other, Ready::Video);
        assert!(said([t, t, t, t]).note.starts_with("Press a pad of this bank"));
        let empty = said([t, e, t, t]);
        assert!(empty.note.starts_with("Some pads are empty") && empty.can_make);
        assert!(said([t, e, o, t]).note.starts_with("Some pads of this bank play"));
        assert!(said([t, t, t, o]).note.starts_with("Press a pad"), "the fourth pad has no scene");
        assert!(said([v, v, v, v]).note.starts_with("This bank holds video pads"));
    }

    #[test]
    fn the_video_keys_of_the_console_are_told_with_their_place() {
        let mut p = prefs(true);
        p.obs_setup.video =
            VideoSetup { enabled: true, cameras: vec!["Outro".into()], ..VideoSetup::default() };
        let places = [(0, "Bank 8, pad 1".to_string()), (28, "Bank 8, pad 4".to_string())];
        let rows = |p: &Preferences| view(p, &live(), &[Ready::Video; 4], &[], &places).video_rows;
        let shown = rows(&p);
        assert_eq!((shown[0].label.as_str(), shown[0].choice), ("Camera 1", 3));
        assert_eq!(shown[0].place, "Bank 8, pad 1");
        assert_eq!((shown[1].choice, shown[1].text.as_str(), shown[1].place.as_str()), (0, "", ""));
        let auto = shown.iter().find(|r| r.label == "Auto").expect("the key");
        assert_eq!(
            (auto.kind, auto.text.as_str(), auto.place.as_str()),
            (0, "Takes the preview", "Bank 8, pad 4")
        );
        p.obs_setup.video.in_order = true;
        assert_eq!(rows(&p)[1].text, "Interview", "in order, Camera 2 takes the second scene");
    }

    #[test]
    fn a_pad_made_a_trigger_pad_is_linked_without_another_press() {
        let (t, e) = (Ready::Trigger, Ready::Empty);
        assert!(became_trigger(&(0, vec![t, e]), 0, &[t, t]));
        assert!(!became_trigger(&(0, vec![t, t]), 0, &[t, t]));
        assert!(!became_trigger(&(1, vec![t, e]), 0, &[t, t]), "another bank is shown");
        assert!(!became_trigger(&(0, Vec::new()), 0, &[t, t]), "the first look");
    }

    #[test]
    fn what_was_chosen_is_still_shown_while_obs_is_closed() {
        let mut p = prefs(true);
        p.obs_setup.video.cameras = vec!["Wide".into(), "Outro".into()];
        p.obs_setup.faders.push(FaderLink { channel: 7, input: "Mic/Aux".into() });
        let closed = State::default();
        let v = view(&p, &closed, &[Ready::Trigger; 4], &[7], &[]);
        assert_eq!(v.scenes, ["No scene", "Intro", "Interview", "Outro", "Wide"]);
        assert_eq!(v.slots.iter().map(|s| s.choice).collect::<Vec<_>>(), [1, 2, 3, 0]);
        assert_eq!((v.video_rows[0].choice, v.video_rows[1].choice), (4, 3));
        assert_eq!((v.inputs.len(), v.faders[0].1), (2, 1));
        let offered = scenes_offered(&p.obs_setup, &closed);
        assert_eq!(picked(&offered, 4).as_deref(), Some("Wide"), "the same line is picked again");
        assert_eq!((picked(&offered, 0), picked(&offered, 9)), (None, None));
        assert_eq!(scenes_offered(&p.obs_setup, &live()), ["Intro", "Interview", "Outro", "Wide"]);
    }

    #[test]
    fn a_linked_fader_shows_its_input() {
        let mut p = prefs(true);
        p.obs_setup.faders.push(FaderLink { channel: 8, input: "Mic/Aux".into() });
        let v = seen(&p, &[Ready::Trigger; 4]);
        assert_eq!(v.faders.iter().map(|f| f.1).collect::<Vec<_>>(), [0, 1, 0]);
    }
}
