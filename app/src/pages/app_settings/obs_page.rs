//! The OBS section of the settings: turning the control on, the connection, the scenes of the pads
//! of a bank, the take pad, the transition, the tally and the faders that follow an input. What the
//! person chooses is kept in the preferences; the pads get their bindings from "Set up the pads",
//! which uses the same path as the editor of a pad.

use std::rc::Rc;
use std::time::Duration;

use openstentor_device::controls;
use openstentor_device::pads::Grid;
use openstentor_i18n::tr;
use slint::{ComponentHandle, Model, SharedString, Timer, TimerMode};

use super::{Shared, pad_link};
use crate::api::obs::{self, Do, Link, State};
use crate::api::obs_show::{self, FaderLink, Setup};
use crate::api::video_pads::{self, VideoSetup};
use crate::desktop;
use crate::pages::Editor;
use crate::pages::pads::{self, session};
use crate::pages::recordings::set_rows;
use crate::prefs::Preferences;
use crate::window::At;
use crate::{AppWindow, ObsFader, ObsPage, ObsSlot, ObsVideoRow, PadsPage};

/// How often the page looks at what OBS does.
const LOOK: Duration = Duration::from_millis(500);
/// The raw `padType` of a MIDI trigger pad.
const TRIGGER_PAD: i32 = 4;

/// What a pad of the bank is, for the switcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    Trigger,
    Empty,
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
    banks: Vec<String>,
    bank: i32,
    slots: Vec<SlotView>,
    scenes: Vec<String>,
    take_choices: Vec<String>,
    take: i32,
    fade: i32,
    duration: i32,
    tally: bool,
    note: String,
    can_make: bool,
    faders: Vec<(String, i32)>,
    inputs: Vec<String>,
    video: bool,
    video_tally: bool,
    video_scenes: Vec<String>,
    video_rows: Vec<(String, i32, i32, String)>,
}

/// The first row of each kind of video key in the list shown.
const ROW_SCENE: usize = video_pads::CAMERAS;
const ROW_MEDIA: usize = ROW_SCENE + video_pads::LETTERS;
const ROW_OVERLAY: usize = ROW_MEDIA + video_pads::LETTERS;
const ROW_BLACK: usize = ROW_OVERLAY + video_pads::LETTERS;

fn letter(n: usize) -> &'static str {
    ["A", "B", "C", "D", "E", "F", "G"].get(n).copied().unwrap_or("A")
}

/// The keys of the video pads, in the order of the console, with what each does in OBS: the label,
/// the kind of choice (see `ObsVideoRow`), the place chosen and the text.
fn video_rows(video: &VideoSetup, live: &State) -> Vec<(String, i32, i32, String)> {
    let at = |scene: &str| live.scenes.iter().position(|s| s == scene).map_or(0, |i| i as i32 + 1);
    let named = |list: &[String], n: usize| list.get(n).cloned().unwrap_or_default();
    let mut rows = Vec::new();
    for n in 0..video_pads::CAMERAS {
        let text = live.scenes.get(n).cloned().unwrap_or_else(|| tr!("Nothing chosen in OBS"));
        rows.push((tr!("Camera {number}", number = n + 1), 0, 0, text));
    }
    for n in 0..video_pads::LETTERS {
        let scene = named(&video.scenes, n);
        rows.push((tr!("Scene {letter}", letter = letter(n)), 1, at(&scene), String::new()));
    }
    for n in 0..video_pads::LETTERS {
        rows.push((tr!("Media {letter}", letter = letter(n)), 2, 0, named(&video.media, n)));
    }
    for n in 0..video_pads::LETTERS {
        rows.push((tr!("Overlay {letter}", letter = letter(n)), 2, 0, named(&video.overlays, n)));
    }
    rows.push((tr!("Fade to black"), 3, at(&video.black), String::new()));
    rows.push((tr!("Auto"), 0, 0, tr!("Takes the preview")));
    rows.push((tr!("video action" => "Cut"), 0, 0, tr!("Takes the preview with a cut")));
    rows
}

/// The setup with a scene for each pad: until the person chooses, the first scenes of OBS in order.
pub fn effective(setup: &Setup, live: &State, per_bank: usize) -> Setup {
    let mut full = setup.clone();
    full.scenes = if setup.scenes.is_empty() {
        obs_show::first_scenes(&live.scenes, per_bank)
    } else {
        let mut scenes = setup.scenes.clone();
        scenes.resize(per_bank, String::new());
        scenes
    };
    full
}

fn note(setup: &Setup, kinds: &[Ready]) -> String {
    let used =
        |slot: usize| setup.take.is_some_and(|t| usize::from(t) == slot) || setup.scene_at(slot).is_some();
    let of = |wanted: Ready| kinds.iter().enumerate().any(|(slot, k)| *k == wanted && used(slot));
    if of(Ready::Other) {
        tr!(
            "Some pads of this bank play a sound or do something else. A pad must be a MIDI trigger pad to switch a scene: change its type in Pads. Nothing here changes a pad that has content."
        )
    } else if of(Ready::Empty) {
        tr!(
            "Some pads are empty. A pad must be a MIDI trigger pad to switch a scene: the second key makes the empty ones trigger pads and leaves every other pad alone."
        )
    } else {
        tr!(
            "These pads send a MIDI message that OpenStentor answers. “Set up the pads” links each one to its scene. It turns on the MIDI bindings of Settings."
        )
    }
}

fn view(prefs: &Preferences, live: &State, kinds: &[Ready], virtuals: &[u8]) -> View {
    let per_bank = kinds.len();
    let setup = effective(&prefs.obs_setup, live, per_bank);
    let choice = |scene: &str| live.scenes.iter().position(|s| s == scene).map_or(0, |i| i as i32 + 1);
    let slots = (0..per_bank)
        .map(|slot| SlotView {
            label: tr!("Pad {number}", number = slot + 1),
            choice: setup.scenes.get(slot).map_or(0, |s| choice(s)),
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
    scenes.extend(live.scenes.iter().cloned());
    let mut take_choices = vec![tr!("No take pad")];
    take_choices.extend((0..per_bank).map(|slot| tr!("Pad {number}", number = slot + 1)));
    let mut inputs = vec![tr!("Nothing")];
    inputs.extend(live.inputs.iter().map(|i| i.name.clone()));
    let faders = virtuals
        .iter()
        .enumerate()
        .map(|(n, channel)| {
            let input = setup.input_of(*channel);
            let at =
                input.and_then(|i| live.inputs.iter().position(|x| x.name == i)).map_or(0, |p| p as i32 + 1);
            (tr!("Virtual fader {number}", number = n + 1), at)
        })
        .collect();
    let used =
        |slot: usize| setup.take.is_some_and(|t| usize::from(t) == slot) || setup.scene_at(slot).is_some();
    View {
        control: prefs.obs_control,
        status: if prefs.obs_control {
            obs_show::link_words(&live.link)
        } else {
            obs_show::link_words(&Link::Off)
        },
        connected: prefs.obs_control && live.link == Link::Connected,
        banks: (0..8).map(|n| tr!("Bank {number}", number = n + 1)).collect(),
        bank: i32::from(setup.bank).min(7),
        slots,
        scenes,
        take_choices,
        take: setup.take.map_or(0, |t| i32::from(t) + 1),
        fade: i32::from(setup.transition.fade),
        duration: setup.transition.duration_ms as i32,
        tally: setup.tally,
        note: note(&setup, kinds),
        can_make: kinds.iter().enumerate().any(|(slot, k)| *k == Ready::Empty && used(slot)),
        faders,
        inputs,
        video: setup.video.enabled,
        video_tally: setup.video.tally,
        video_scenes: std::iter::once(tr!("Automatic")).chain(live.scenes.iter().cloned()).collect(),
        video_rows: video_rows(&setup.video, live),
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
                Some(p) if p.present && p.kind == TRIGGER_PAD => Ready::Trigger,
                Some(p) if p.present && p.kind != 0 => Ready::Other,
                _ => Ready::Empty,
            }
        })
        .collect()
}

/// The channels of the virtual faders of the console shown, counted from 1.
fn virtuals(ui: &AppWindow) -> Vec<u8> {
    let Some(tree) = session::tree(ui) else { return Vec::new() };
    controls::strips(&tree)
        .iter()
        .filter(|s| s.is_virtual)
        .filter_map(|s| u8::try_from(s.index + 1).ok())
        .take(obs_show::MAX_FADERS)
        .collect()
}

#[derive(Default)]
struct Last {
    view: Option<View>,
    timer: Timer,
}

fn strings(items: &[String]) -> Vec<SharedString> {
    items.iter().map(|s| s.as_str().into()).collect()
}

/// Fills the section with what the preferences and OBS say now.
pub fn show(ui: &AppWindow) {
    let Some(shared) = settings() else { return };
    let prefs = shared.prefs.borrow().clone();
    let live = obs::live().state();
    let bank = usize::from(prefs.obs_setup.bank).min(7);
    let now = view(&prefs, &live, &kinds(ui, bank), &virtuals(ui));
    let last = ui.state::<Last>();
    if last.borrow().view.as_ref() == Some(&now) {
        return;
    }
    let page = ui.global::<ObsPage>();
    page.set_control(now.control);
    page.set_status(now.status.as_str().into());
    page.set_connected(now.connected);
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
            },
        })
        .collect::<Vec<_>>();
    set_rows(page.get_slots(), slots, |m| page.set_slots(m));
    set_rows(page.get_scenes(), strings(&now.scenes), |m| page.set_scenes(m));
    set_rows(page.get_take_choices(), strings(&now.take_choices), |m| page.set_take_choices(m));
    page.set_take(now.take);
    page.set_fade(now.fade);
    page.set_duration(now.duration);
    page.set_tally(now.tally);
    page.set_note(now.note.as_str().into());
    page.set_can_make(now.can_make);
    let faders = now
        .faders
        .iter()
        .map(|(label, choice)| ObsFader { label: label.as_str().into(), choice: *choice })
        .collect::<Vec<_>>();
    set_rows(page.get_faders(), faders, |m| page.set_faders(m));
    set_rows(page.get_inputs(), strings(&now.inputs), |m| page.set_inputs(m));
    page.set_video(now.video);
    page.set_video_tally(now.video_tally);
    set_rows(page.get_video_scenes(), strings(&now.video_scenes), |m| page.set_video_scenes(m));
    let video_rows = now
        .video_rows
        .iter()
        .map(|(label, kind, choice, text)| ObsVideoRow {
            label: label.as_str().into(),
            kind: *kind,
            choice: *choice,
            text: text.as_str().into(),
        })
        .collect::<Vec<_>>();
    set_rows(page.get_video_rows(), video_rows, |m| page.set_video_rows(m));
    last.borrow_mut().view = Some(now);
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

/// The setup as shown, which becomes the one kept as soon as the person changes a scene.
fn settled(p: &mut Preferences, live: &State, per_bank: usize) {
    p.obs_setup = effective(&p.obs_setup, live, per_bank);
}

fn say(ui: &AppWindow, text: String) {
    ui.global::<ObsPage>().set_result(text.as_str().into());
}

fn set_up_pads(ui: &AppWindow) {
    let Some(shared) = settings() else { return };
    let live = obs::live().state();
    let grid = grid(ui);
    let mut prefs = shared.prefs.borrow().clone();
    settled(&mut prefs, &live, grid.per_bank());
    let bank = usize::from(prefs.obs_setup.bank).min(7);
    let triggers = pad_link::pad_triggers(ui);
    let pads: Vec<_> = (0..grid.per_bank())
        .filter_map(|slot| {
            let index = grid.pad_index(bank, slot)?;
            Some((slot, *triggers.iter().find(|t| t.index == index)?))
        })
        .collect();
    let mut bindings = prefs.midi_bindings.clone();
    let wired = obs_show::wire_pads(&mut bindings, &pads, &prefs.obs_setup);
    let setup = prefs.obs_setup.clone();
    if let Err(e) = shared.change(|p| {
        p.obs_setup = setup;
        p.midi_bindings = bindings;
        p.midi_enabled = true;
    }) {
        say(ui, tr!("The settings could not be saved: {error}", error = e));
    }
    let active = pads
        .iter()
        .filter(|(slot, _)| {
            prefs.obs_setup.take.is_some_and(|t| usize::from(t) == *slot)
                || prefs.obs_setup.scene_at(*slot).is_some()
        })
        .count();
    let mut text = tr!("Pads set up: {count}.", count = active.saturating_sub(wired.busy.len()));
    if !wired.busy.is_empty() {
        let names: Vec<String> = wired.busy.iter().map(|s| (s + 1).to_string()).collect();
        text.push(' ');
        text.push_str(&tr!(
            "Pads {numbers} already do something else and were left as they are.",
            numbers = names.join(", ")
        ));
    }
    if pads.len() < grid.per_bank() {
        text.push(' ');
        text.push_str(&tr!("The pads that are not MIDI trigger pads were skipped."));
    }
    ui.state::<Last>().borrow_mut().view = None;
    say(ui, text);
    show(ui);
}

fn make_pads(ui: &AppWindow, edit: &Editor) {
    let Some(shared) = settings() else { return };
    let live = obs::live().state();
    let grid = grid(ui);
    let prefs = shared.prefs.borrow().clone();
    let setup = effective(&prefs.obs_setup, &live, grid.per_bank());
    let bank = usize::from(setup.bank).min(7);
    let ready = kinds(ui, bank);
    let mut made = 0;
    for (slot, kind) in ready.iter().enumerate() {
        let used = setup.take.is_some_and(|t| usize::from(t) == slot) || setup.scene_at(slot).is_some();
        let Some(index) = grid.pad_index(bank, slot) else { continue };
        if *kind == Ready::Empty && used {
            edit(Box::new(move |tree| pads::create_writes(tree, index, TRIGGER_PAD)));
            made += 1;
        }
    }
    say(ui, tr!("Pads made MIDI trigger pads: {count}. Now press “Set up the pads”.", count = made));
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
    let per_bank = |ui: &AppWindow| grid(ui).per_bank();

    let weak = ui.as_weak();
    page.on_control_toggled(move |on| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_control = on);
        }
    });
    let weak = ui.as_weak();
    page.on_bank_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            let n = per_bank(&ui);
            change(&ui, |p, live| {
                settled(p, live, n);
                p.obs_setup.bank = u8::try_from(i.clamp(0, 7)).unwrap_or(0);
            });
        }
    });
    let weak = ui.as_weak();
    page.on_scene_picked(move |slot, choice| {
        if let Some(ui) = weak.upgrade() {
            let n = per_bank(&ui);
            change(&ui, |p, live| {
                settled(p, live, n);
                let name = usize::try_from(choice - 1).ok().and_then(|i| live.scenes.get(i).cloned());
                if let Some(entry) = usize::try_from(slot).ok().and_then(|s| p.obs_setup.scenes.get_mut(s)) {
                    *entry = name.unwrap_or_default();
                }
            });
        }
    });
    let weak = ui.as_weak();
    page.on_take_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            let n = per_bank(&ui);
            change(&ui, |p, live| {
                settled(p, live, n);
                p.obs_setup.take = u8::try_from(i - 1).ok().filter(|t| usize::from(*t) < n);
            });
        }
    });
    let weak = ui.as_weak();
    page.on_transition_selected(move |i| {
        if let Some(ui) = weak.upgrade() {
            change(&ui, |p, _| p.obs_setup.transition.fade = i == 1);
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
            let name = usize::try_from(choice - 1)
                .ok()
                .and_then(|i| live.scenes.get(i).cloned())
                .unwrap_or_default();
            let video = &mut p.obs_setup.video;
            match row {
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
    page.on_apply_pads(move || {
        if let Some(ui) = weak.upgrade() {
            set_up_pads(&ui);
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
        let live = obs::live().state();
        let setup = effective(&shared.prefs.borrow().obs_setup, &live, grid(&ui).per_bank());
        if let Some(scene) = usize::try_from(slot).ok().and_then(|s| setup.scene_at(s)) {
            obs::global().run(Do::Switch(scene.to_string()), desktop::say);
        }
    });
    let weak = ui.as_weak();
    page.on_fader_picked(move |index, choice| {
        let Some(ui) = weak.upgrade() else { return };
        let channel = usize::try_from(index).ok().and_then(|i| virtuals(&ui).get(i).copied());
        let Some(channel) = channel else { return };
        change(&ui, |p, live| {
            p.obs_setup.faders.retain(|f| f.channel != channel);
            let input = usize::try_from(choice - 1).ok().and_then(|i| live.inputs.get(i));
            if let Some(input) = input {
                p.obs_setup.faders.push(FaderLink { channel, input: input.name.clone() });
            }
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

    fn prefs(control: bool) -> Preferences {
        Preferences { obs_control: control, ..Preferences::default() }
    }

    #[test]
    fn the_pads_get_the_first_scenes_of_obs_until_the_person_chooses() {
        let setup = effective(&Setup::default(), &live(), 4);
        assert_eq!(setup.scenes, ["Intro", "Interview", "Outro", ""]);
        let chosen = Setup { scenes: vec!["Outro".into()], ..Setup::default() };
        assert_eq!(effective(&chosen, &live(), 3).scenes, ["Outro", "", ""]);
    }

    #[test]
    fn the_page_shows_the_pad_on_air_and_the_choices() {
        let v = view(&prefs(true), &live(), &[Ready::Trigger; 4], &[7, 8, 9]);
        assert!(v.control && v.connected);
        assert_eq!(v.status, "Connected to OBS.");
        assert_eq!(v.slots.iter().map(|s| s.lamp).collect::<Vec<_>>(), [0, 1, 0, 0]);
        assert_eq!(v.slots.iter().map(|s| s.choice).collect::<Vec<_>>(), [1, 2, 3, 0]);
        assert_eq!(v.scenes, ["No scene", "Intro", "Interview", "Outro"]);
        assert_eq!(v.take_choices.len(), 5);
        assert_eq!(v.inputs, ["Nothing", "Mic/Aux"]);
        assert_eq!(v.faders.len(), 3);
        assert_eq!((v.take, v.fade, v.duration, v.tally), (0, 0, 300, false));
        assert!(!v.can_make);
    }

    #[test]
    fn nothing_is_connected_while_the_control_is_off() {
        let v = view(&prefs(false), &live(), &[Ready::Trigger; 4], &[]);
        assert!(!v.control && !v.connected);
        assert_eq!(v.status, "Control OBS is off.");
    }

    #[test]
    fn the_page_says_what_the_pads_must_be() {
        let mut kinds = [Ready::Trigger; 4];
        let trigger = view(&prefs(true), &live(), &kinds, &[]);
        assert!(trigger.note.starts_with("These pads send a MIDI message"));
        kinds[1] = Ready::Empty;
        let empty = view(&prefs(true), &live(), &kinds, &[]);
        assert!(empty.note.starts_with("Some pads are empty") && empty.can_make);
        kinds[2] = Ready::Other;
        let other = view(&prefs(true), &live(), &kinds, &[]);
        assert!(other.note.starts_with("Some pads of this bank play"));
        kinds[1] = Ready::Trigger;
        kinds[2] = Ready::Trigger;
        kinds[3] = Ready::Other;
        assert!(
            view(&prefs(true), &live(), &kinds, &[]).note.starts_with("These pads"),
            "the fourth pad has no scene, so it does not matter"
        );
    }

    #[test]
    fn a_linked_fader_shows_its_input() {
        let mut p = prefs(true);
        p.obs_setup.faders.push(FaderLink { channel: 8, input: "Mic/Aux".into() });
        let v = view(&p, &live(), &[Ready::Trigger; 4], &[7, 8, 9]);
        assert_eq!(v.faders.iter().map(|f| f.1).collect::<Vec<_>>(), [0, 1, 0]);
    }
}
