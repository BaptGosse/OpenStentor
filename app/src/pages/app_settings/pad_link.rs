//! The Pads page side of the bindings: what a MIDI trigger pad does on this computer. The editor of
//! a pad reads and writes the binding of Settings, MIDI bindings, that answers the pad's message;
//! it never keeps a list of its own.

use std::rc::Rc;
use std::time::Duration;

use openstentor_i18n::{self as i18n, tr};
use slint::{ComponentHandle, Model, SharedString};

use super::{Panel, Shared, strings};
use crate::api::sounds::{self, Play, SoundMode};
use crate::chord::{Chord, Modifiers};
use crate::pages::computer;
use crate::pages::midi_bindings::ActionKind;
use crate::pages::pad_actions::{self, Applied, Built, Fields, Output, PadTrigger, Sends, What};
use crate::window::{self, At, Component};
use crate::{AppWindow, PadsComputer, PadsPage};

/// The raw `padType` of a MIDI trigger pad.
const TRIGGER_PAD: i32 = 4;
/// How often a sound that was tried is looked at, to tell the button when it ends.
const WATCH: Duration = Duration::from_millis(400);

/// What the editor remembers in a window between two fills.
#[derive(Default)]
struct Linked {
    /// The outputs of the list shown, in order.
    outputs: Vec<Output>,
    /// What the person chose for a pad but did not finish, so that the choice stays on the screen.
    draft: Option<(i32, Fields)>,
    /// Whether the desktop offers to press keys; asked once for each pad opened.
    offered: Option<bool>,
}

fn pad_triggers(ui: &AppWindow) -> Vec<PadTrigger> {
    ui.global::<PadsPage>()
        .get_pads()
        .iter()
        .filter(|p| p.present && p.kind == TRIGGER_PAD)
        .map(|p| PadTrigger {
            index: p.index,
            custom: p.trigger_custom,
            note: p.trigger_type == 1,
            control: p.trigger_control,
            channel: p.trigger_channel,
            on: p.trigger_on,
            off: p.trigger_off,
            send: Sends::from_raw(p.trigger_send),
        })
        .collect()
}

fn current(ui: &AppWindow) -> Option<(PadTrigger, Vec<PadTrigger>)> {
    let index = ui.global::<PadsComputer>().get_pad();
    let all = pad_triggers(ui);
    let pad = all.iter().find(|p| p.index == index).copied()?;
    Some((pad, all))
}

fn settings() -> Option<Rc<Shared>> {
    let mut found = None;
    crate::desk::with(|desk| found = desk.settings());
    found
}

/// The MIDI trigger pads of the console shown, by their index, with whether a binding of the
/// settings already answers each. `own` is the pad of the tile being shown, which does not count as
/// taken.
pub fn trigger_pads(ui: &AppWindow, own: Option<i32>) -> Vec<(i32, bool)> {
    let shared = settings();
    pad_triggers(ui)
        .into_iter()
        .map(|pad| {
            let busy = own != Some(pad.index)
                && shared
                    .as_ref()
                    .is_some_and(|s| !pad_actions::bindings_for(&s.prefs.borrow().midi_bindings, &pad).is_empty());
            (pad.index, busy)
        })
        .collect()
}

/// Makes the pad `pad` play `play` when it is pressed, through the binding of the settings that
/// answers its message; without `play`, takes that binding away. Nothing is written to the console.
pub fn bind_tile(ui: &AppWindow, pad: i32, play: Option<Play>) -> Result<(), String> {
    let shared = settings().ok_or_else(|| tr!("The settings are not ready yet."))?;
    let Some(pad) = pad_triggers(ui).into_iter().find(|p| p.index == pad) else {
        return Err(tr!("This pad is not a MIDI trigger pad of the console shown."));
    };
    let component: &Component = ui;
    let panel = Panel { shared, window: component.as_weak() };
    let built = match play {
        Some(play) => Built::Set(crate::api::midi::Action::Sound(play)),
        None => Built::Remove,
    };
    let applied = {
        let mut prefs = panel.prefs.borrow_mut();
        let applied = pad_actions::apply(&mut prefs.midi_bindings, &pad, built);
        if applied == Applied::Changed {
            prefs.midi_enabled = true;
        }
        applied
    };
    match applied {
        Applied::Unchanged => {}
        Applied::Changed => {
            panel.save();
            panel.reconfigure();
        }
        Applied::Removed(index, binding) => {
            *panel.deleted.borrow_mut() = Some((index, binding));
            panel.save();
            panel.reconfigure();
        }
    }
    Ok(())
}

fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or_default().to_string()
}

fn play_of(fields: &Fields) -> Option<Play> {
    match pad_actions::build(fields, None) {
        Ok(Built::Set(crate::api::midi::Action::Sound(play))) => Some(play),
        _ => None,
    }
}

fn keys_note(offered: bool) -> String {
    if offered {
        tr!(
            "Your desktop asks once before OpenStentor can press keys. Nothing is pressed without your answer."
        )
    } else if cfg!(any(windows, target_os = "macos")) {
        tr!("OpenStentor cannot press keys on Windows and macOS yet.")
    } else {
        tr!("This desktop does not let an application press keys. GNOME and KDE do, through their portal.")
    }
}

fn conflict_text(ui: &AppWindow, others: &[i32]) -> String {
    let per_bank = ui.global::<PadsPage>().get_pads_per_bank().max(1);
    match others {
        [] => String::new(),
        [one] => tr!(
            "Pad {pad} of bank {bank} sends the same message.",
            pad = one % per_bank + 1,
            bank = one / per_bank + 1
        ),
        _ => tr!("Other pads send the same message."),
    }
}

/// Fills the editor from the pad it shows and the binding that answers it.
pub fn show(shared: &Shared, ui: &AppWindow) {
    let page = ui.global::<PadsComputer>();
    let Some((pad, all)) = current(ui) else { return };
    let linked = ui.state::<Linked>();
    let original = {
        let prefs = shared.prefs.borrow();
        pad_actions::bindings_for(&prefs.midi_bindings, &pad)
            .first()
            .map(|i| prefs.midi_bindings[*i].action.clone())
    };
    let draft = linked.borrow().draft.as_ref().filter(|(i, _)| *i == pad.index).map(|(_, f)| f.clone());
    let fields = draft.or_else(|| original.as_ref().map(Fields::of)).unwrap_or_default();

    page.set_message(pad.summary().into());
    let others = pad_actions::sharing(&all, &pad);
    page.set_conflict(conflict_text(ui, &others).into());
    let free = if others.is_empty() { None } else { pad_actions::free_number(&all, &pad) };
    page.set_free_number(free.map_or(-1, i32::from));

    page.set_kinds(strings(What::ALL.iter().map(|w| i18n::t(w.label()))));
    page.set_kind(fields.what.index());
    page.set_demo(crate::paths::is_demo());

    page.set_sound_path(fields.file.as_str().into());
    page.set_sound_name(file_name(&fields.file).into());
    let mut outputs = computer::outputs(ui);
    if !crate::platform::SOUND_OUTPUT {
        outputs.truncate(1);
    }
    let chosen = if crate::platform::SOUND_OUTPUT {
        pad_actions::with_output(&mut outputs, &fields.output)
    } else {
        0
    };
    page.set_outputs(strings(outputs.iter().map(|o| o.label.clone())));
    page.set_output(chosen as i32);
    linked.borrow_mut().outputs = outputs;
    page.set_output_ok(crate::platform::SOUND_OUTPUT);
    page.set_volume_ok(crate::platform::SOUND_VOLUME);
    page.set_volume(fields.volume);
    page.set_mode(fields.mode.index());
    page.set_playing(play_of(&fields).is_some_and(|p| sounds::board().is_playing(&p)));
    let hold_note = fields.what == What::Sound && fields.mode == SoundMode::Hold && pad.send != Sends::Both;
    let note = if hold_note {
        tr!("Hold needs the pad to send a message when it is released. Choose Both under Sends, above.")
    } else {
        String::new()
    };
    page.set_note(note.into());

    let offered = {
        let known = linked.borrow().offered;
        known.unwrap_or_else(|| {
            let now = crate::platform::keys::offered();
            linked.borrow_mut().offered = Some(now);
            now
        })
    };
    page.set_keys(fields.keys.as_str().into());
    page.set_keys_offered(offered);
    page.set_keys_allowed(offered && crate::platform::keys::allowed());
    page.set_keys_note(keys_note(offered).into());

    page.set_program(fields.program.as_str().into());
    page.set_args(fields.args.as_str().into());
    let kinds = ActionKind::of_openstentor();
    page.set_actions(strings(kinds.iter().map(|k| i18n::t(k.label()))));
    let at = fields.action.and_then(|a| kinds.iter().position(|k| *k == a));
    page.set_action(at.map_or(-1, |i| i as i32));
    page.set_p1(fields.params[0]);
    page.set_p2(fields.params[1]);
    let labels = fields.action.map(ActionKind::parameters).unwrap_or_default();
    page.set_p1_label(labels.first().map(|l| i18n::t(l)).unwrap_or_default().into());
    page.set_p2_label(labels.get(1).map(|l| i18n::t(l)).unwrap_or_default().into());
    page.set_p1_max(if matches!(fields.action, Some(ActionKind::Mute | ActionKind::Unmute)) { 9 } else { 8 });
    page.set_custom(fields.what == What::Openstentor && fields.action.is_none());

    let missing = match pad_actions::build(&fields, original.as_ref()) {
        Ok(Built::Incomplete(text)) => text,
        _ => String::new(),
    };
    page.set_missing(missing.into());
}

/// Fills the editors of every window, after the bindings changed.
pub fn show_everywhere(shared: &Shared) {
    let windows: Vec<_> = shared.windows.borrow().iter().filter_map(slint::Weak::upgrade).collect();
    for component in windows {
        if let Some(ui) = window::showing(&component) {
            show(shared, &ui);
        }
    }
}

fn read_fields(ui: &AppWindow) -> Fields {
    let page = ui.global::<PadsComputer>();
    let outputs = ui.state::<Linked>().borrow().outputs.clone();
    let output =
        usize::try_from(page.get_output()).ok().and_then(|i| outputs.get(i)).and_then(|o| o.node.clone());
    let kinds = ActionKind::of_openstentor();
    let action = usize::try_from(page.get_action()).ok().and_then(|i| kinds.get(i)).copied();
    Fields {
        what: What::from_index(page.get_kind()),
        file: page.get_sound_path().to_string(),
        output,
        volume: page.get_volume(),
        mode: SoundMode::from_index(page.get_mode()),
        keys: page.get_keys().to_string(),
        program: page.get_program().to_string(),
        args: page.get_args().to_string(),
        action,
        params: [page.get_p1(), page.get_p2()],
    }
}

impl Panel {
    /// Makes the bindings say what the editor says.
    fn commit(&self, ui: &AppWindow, fields: Fields) {
        let page = ui.global::<PadsComputer>();
        let Some((pad, _)) = current(ui) else { return };
        let original = {
            let prefs = self.prefs.borrow();
            pad_actions::bindings_for(&prefs.midi_bindings, &pad)
                .first()
                .map(|i| prefs.midi_bindings[*i].action.clone())
        };
        let built = match pad_actions::build(&fields, original.as_ref()) {
            Ok(built) => built,
            Err(why) => {
                page.set_error(why.into());
                return;
            }
        };
        page.set_error(SharedString::new());
        let incomplete = matches!(built, Built::Incomplete(_));
        ui.state::<Linked>().borrow_mut().draft = incomplete.then(|| (pad.index, fields));
        let applied = {
            let mut prefs = self.prefs.borrow_mut();
            let applied = pad_actions::apply(&mut prefs.midi_bindings, &pad, built);
            if applied == Applied::Changed {
                prefs.midi_enabled = true;
            }
            applied
        };
        match applied {
            Applied::Unchanged => show(self, ui),
            Applied::Changed => {
                self.save();
                self.reconfigure();
            }
            Applied::Removed(index, binding) => {
                *self.deleted.borrow_mut() = Some((index, binding));
                self.save();
                self.reconfigure();
            }
        }
    }

    fn test_sound(&self, ui: &AppWindow) {
        let page = ui.global::<PadsComputer>();
        if page.get_demo() {
            return;
        }
        let Some(play) = play_of(&read_fields(ui)) else { return };
        let play = Play { mode: SoundMode::Toggle, ..play };
        page.set_sound_error(SharedString::new());
        if sounds::board().is_playing(&play) {
            sounds::board().stop(&play);
            show(self, ui);
            return;
        }
        let window = self.window.clone();
        std::thread::spawn(move || {
            let error = sounds::board().press(&play).err();
            later(window.clone(), move |shared, ui| {
                ui.global::<PadsComputer>().set_sound_error(error.unwrap_or_default().into());
                show(shared, ui);
            });
            while sounds::board().is_playing(&play) {
                std::thread::sleep(WATCH);
            }
            later(window, |shared, ui| show(shared, ui));
        });
    }

    fn allow_keys(&self, ui: &AppWindow) {
        let page = ui.global::<PadsComputer>();
        if page.get_demo() || page.get_keys_busy() {
            return;
        }
        page.set_keys_busy(true);
        page.set_error(SharedString::new());
        let window = self.window.clone();
        std::thread::spawn(move || {
            let result = crate::platform::keys::allow();
            later(window, move |shared, ui| {
                let page = ui.global::<PadsComputer>();
                page.set_keys_busy(false);
                if let Err(why) = result {
                    page.set_error(tr!("The desktop did not allow it: {why}", why = why).into());
                }
                show(shared, ui);
            });
        });
    }
}

/// Runs `f` on the interface thread, with the settings and the window, if they are still there.
fn later(window: slint::Weak<Component>, f: impl FnOnce(&Shared, &AppWindow) + Send + 'static) {
    let _ = window.upgrade_in_event_loop(move |component| {
        let Some(ui) = window::showing(&component) else { return };
        crate::desk::with(|desk| {
            if let Some(shared) = desk.settings() {
                f(&shared, &ui);
            }
        });
    });
}

/// Connects the editor of the pad in one window.
pub fn wire(ui: &AppWindow, panel: &Panel) {
    let page = ui.global::<PadsComputer>();
    let p = panel.clone();
    page.on_refresh(move |index| {
        let Some(ui) = p.ui() else { return };
        let page = ui.global::<PadsComputer>();
        page.set_pad(index);
        page.set_error(SharedString::new());
        page.set_sound_error(SharedString::new());
        page.set_recording(false);
        {
            let linked = ui.state::<Linked>();
            let mut linked = linked.borrow_mut();
            linked.offered = None;
            if linked.draft.as_ref().is_some_and(|(i, _)| *i != index) {
                linked.draft = None;
            }
        }
        show(&p, &ui);
    });
    let p = panel.clone();
    page.on_kind_selected(move |i| {
        let Some(ui) = p.ui() else { return };
        ui.global::<PadsComputer>().set_kind(i);
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
    });
    let p = panel.clone();
    page.on_changed(move || {
        if let Some(ui) = p.ui() {
            let fields = read_fields(&ui);
            p.commit(&ui, fields);
        }
    });
    let p = panel.clone();
    page.on_pick_sound(move || {
        if let Some(ui) = p.ui() {
            ui.global::<PadsComputer>().set_picking(true);
            ui.global::<PadsPage>().set_library_open(true);
        }
    });
    let p = panel.clone();
    page.on_sound_chosen(move |path| {
        let Some(ui) = p.ui() else { return };
        ui.global::<PadsComputer>().set_sound_path(path.clone());
        let file = path.to_string();
        std::thread::spawn(move || {
            let _ = sounds::playable(std::path::Path::new(&file));
        });
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
    });
    let p = panel.clone();
    page.on_test_sound(move || {
        if let Some(ui) = p.ui() {
            p.test_sound(&ui);
        }
    });
    let p = panel.clone();
    page.on_stop_sounds(move || {
        sounds::board().stop_all();
        if let Some(ui) = p.ui() {
            show(&p, &ui);
        }
    });
    let p = panel.clone();
    page.on_keys_recorded(move |text, ctrl, alt, shift, meta| {
        let Some(ui) = p.ui() else { return };
        let Some(chord) = Chord::from_event(&text, Modifiers { ctrl, alt, shift, meta }) else { return };
        let page = ui.global::<PadsComputer>();
        page.set_keys(chord.text().into());
        page.set_recording(false);
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
    });
    let p = panel.clone();
    page.on_keys_clear(move || {
        let Some(ui) = p.ui() else { return };
        let page = ui.global::<PadsComputer>();
        page.set_keys(SharedString::new());
        page.set_recording(false);
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
    });
    let p = panel.clone();
    page.on_allow_keys(move || {
        if let Some(ui) = p.ui() {
            p.allow_keys(&ui);
        }
    });
    let p = panel.clone();
    page.on_action_selected(move |i| {
        let Some(ui) = p.ui() else { return };
        let page = ui.global::<PadsComputer>();
        page.set_action(i);
        page.set_p1(1);
        page.set_p2(1);
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_name_is_what_follows_the_last_separator() {
        assert_eq!(file_name("/sounds/horn.wav"), "horn.wav");
        assert_eq!(file_name(r"C:\sounds\horn.wav"), "horn.wav");
        assert_eq!(file_name(""), "");
    }

    #[test]
    fn only_a_finished_sound_can_be_tried() {
        let sound = Fields { what: What::Sound, ..Fields::default() };
        assert!(play_of(&sound).is_none());
        let ready = Fields { file: "/s/a.wav".into(), ..sound };
        assert_eq!(play_of(&ready).map(|p| p.file), Some("/s/a.wav".into()));
        assert!(play_of(&Fields { what: What::Keys, keys: "F5".into(), ..Fields::default() }).is_none());
    }
}
