//! The Pads page side of the bindings: what a MIDI trigger pad does on this computer. The editor of
//! a pad reads and writes the binding of Settings, MIDI bindings, that answers the pad's message;
//! it never keeps a list of its own. Everything else that the pad runs is said on its page.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use openstentor_i18n::{self as i18n, tr, trn};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use super::{Panel, Shared, binding_name, strings};
use crate::api::midi::Binding;
use crate::api::obs::{self, Toggle};
use crate::api::sounds::{self, Play, SoundMode};
use crate::chord::{Chord, Modifiers};
use crate::pages::computer;
use crate::pages::midi_bindings::{ActionKind, action_summary, trigger_summary};
use crate::pages::pad_actions::{
    self, Applied, Built, Fields, Followed, Output, PadTrigger, Sends, TilePlan, What,
};
use crate::window::{self, At, Component};
use crate::{AppWindow, PadBinding, PadsComputer, PadsPage};

/// The raw `padType` of a MIDI trigger pad.
const TRIGGER_PAD: i32 = 4;
/// How often a sound that was tried is looked at, to tell the button when it ends.
const WATCH: Duration = Duration::from_millis(400);

/// A choice that lacks something, or cannot be read: it stays on the screen of its pad for as long
/// as the binding it would replace is the same.
struct Unfinished {
    fields: Fields,
    over: Option<Binding>,
}

/// What the editor remembers of the pads of one console between two fills.
#[derive(Default)]
struct Linked {
    /// The outputs of the list shown, in order.
    outputs: Vec<Output>,
    unfinished: HashMap<i32, Unfinished>,
    /// The text being typed, and the pad it is for.
    typed: Option<(PadTrigger, Fields)>,
    /// The pad shown, with the message its binding was last seen on.
    followed: Option<PadTrigger>,
    /// The bindings listed under the choice, in order.
    others: Vec<Binding>,
    /// The binding just removed, and the pad it was removed from.
    removed: Option<(i32, Binding)>,
    /// Whether the desktop offers to press keys, once it has answered; asked for each pad opened.
    offered: Option<bool>,
    asked: bool,
}

pub(super) fn pad_triggers(ui: &AppWindow) -> Vec<PadTrigger> {
    let session = ui.session();
    let console = session.seat().and_then(|seat| seat.key());
    let alone = session.seat().is_none_or(|seat| seat.registry().count() < 2);
    ui.global::<PadsPage>()
        .get_pads()
        .iter()
        .filter(|p| p.present && p.kind == TRIGGER_PAD)
        .map(|p| PadTrigger {
            index: p.index,
            console,
            alone,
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
                && shared.as_ref().is_some_and(|s| {
                    !pad_actions::bindings_for(&s.prefs.borrow().midi_bindings, &pad).is_empty()
                });
            (pad.index, busy)
        })
        .collect()
}

/// What became of a pad that a tile of the soundboard plays.
#[derive(Debug, PartialEq)]
pub enum Bound {
    /// The pad does what was asked. Says what the person has to know: the bindings are switched
    /// off, or the pad does not send a release.
    Done(Option<String>),
    /// Another action of the person was there and the sound took its place; it can be given back.
    Replaced(Binding, Option<String>),
    /// What the pad does is no longer what the tile put there, or the binding is gone: nothing was
    /// touched and the tile has to let go of the pad.
    Lost(Option<Binding>),
    /// The pad is not on the console shown, and its binding was not found: nothing was touched.
    Elsewhere,
}

/// The key of the console shown, which a pad of a tile is tied to.
pub fn shown_console(ui: &AppWindow) -> Option<String> {
    ui.session().seat().and_then(|seat| seat.key()).map(|key| key.to_hex())
}

/// Makes the pad `pad` of the console `console` play `play` when it is pressed, through the binding
/// of the settings that answers its message; without `play`, lets go of it. `was` is the sound the
/// tile put there before: the binding is only touched while it is exactly that, and a tile that
/// takes a pad (`was` is `None`) names what it replaces. The bindings are on this computer: the one of a
/// pad that is not on the console shown is found by its console and that sound. Nothing is written to
/// the console.
pub fn bind_tile(
    ui: &AppWindow,
    pad: i32,
    console: Option<&str>,
    play: Option<Play>,
    was: Option<&Play>,
) -> Result<Bound, String> {
    let shared = settings().ok_or_else(|| tr!("The settings are not ready yet."))?;
    let component: &Component = ui;
    let panel = Panel { shared, window: component.as_weak() };
    let index = pad;
    let shown = pad_triggers(ui).into_iter().find(|p| p.index == index);
    let other =
        |p: &PadTrigger| console.is_some_and(|key| p.console.map(|k| k.to_hex()).as_deref() != Some(key));
    let pad = match (shown, was) {
        (Some(pad), _) if !other(&pad) => pad,
        (_, Some(was)) => {
            let applied = pad_actions::apply_away(
                &mut panel.prefs.borrow_mut().midi_bindings,
                index,
                console,
                play,
                was,
            );
            let Some(applied) = applied else { return Ok(Bound::Elsewhere) };
            keep(&panel, applied);
            return Ok(Bound::Done(None));
        }
        (Some(_), None) => return Ok(Bound::Elsewhere),
        (None, None) => return Err(tr!("This pad is not a MIDI trigger pad of the console shown.")),
    };
    let sets = play.is_some();
    let hold = play.as_ref().is_some_and(|p| p.mode == SoundMode::Hold);
    let (planned, off) = {
        let prefs = panel.prefs.borrow();
        let found = pad_actions::own_binding(&prefs.midi_bindings, &pad).map(|i| &prefs.midi_bindings[i]);
        let planned = pad_actions::plan_tile(found, play.as_ref(), was);
        let off = sets && !prefs.midi_enabled;
        (planned, off.then(|| off_text(prefs.midi_bindings.len().saturating_sub(1))))
    };
    let (built, replaced) = match planned {
        TilePlan::Nothing => return Ok(Bound::Done(None)),
        TilePlan::Lost(binding) => return Ok(Bound::Lost(binding)),
        TilePlan::Apply(built) => (built, None),
        TilePlan::Replace(built, binding) => (built, Some(binding)),
    };
    let applied = pad_actions::apply(&mut panel.prefs.borrow_mut().midi_bindings, &pad, built);
    keep(&panel, applied);
    let hold = hold.then(|| hold_note(&pad)).filter(|note| !note.is_empty());
    let note = match (off, hold) {
        (Some(off), Some(hold)) => Some(format!("{off} {hold}")),
        (one, other) => one.or(other),
    };
    Ok(match replaced {
        Some(binding) => Bound::Replaced(binding, note),
        None => Bound::Done(note),
    })
}

/// Writes the settings and runs the bindings again after a change.
fn keep(panel: &Panel, applied: Applied) {
    match applied {
        Applied::Unchanged => return,
        Applied::Changed => {}
        Applied::Removed(index, binding) => *panel.deleted.borrow_mut() = Some((index, *binding)),
    }
    panel.save();
    panel.reconfigure();
}

/// Gives back to the pad the action that a tile replaced, if the pad still plays that tile's sound.
/// Tells whether it did.
pub fn give_back(
    ui: &AppWindow,
    pad: i32,
    console: Option<&str>,
    previous: &Binding,
    ours: &Play,
) -> Result<bool, String> {
    let shared = settings().ok_or_else(|| tr!("The settings are not ready yet."))?;
    let Some(pad) = pad_triggers(ui).into_iter().find(|p| p.index == pad) else {
        return Err(tr!("This pad is not a MIDI trigger pad of the console shown."));
    };
    if console.is_some_and(|key| pad.console.map(|k| k.to_hex()).as_deref() != Some(key)) {
        return Ok(false);
    }
    let component: &Component = ui;
    let panel = Panel { shared, window: component.as_weak() };
    let still_ours = {
        let prefs = panel.prefs.borrow();
        pad_actions::own_binding(&prefs.midi_bindings, &pad)
            .is_some_and(|i| prefs.midi_bindings[i].action == crate::api::midi::Action::Sound(ours.clone()))
    };
    if !still_ours {
        return Ok(false);
    }
    let built = Built::Set(previous.action.clone());
    let applied = pad_actions::apply(&mut panel.prefs.borrow_mut().midi_bindings, &pad, built);
    if applied == Applied::Changed {
        panel.save();
        panel.reconfigure();
    }
    Ok(true)
}

/// Says that the bindings are switched off, and how many others run with them.
fn off_text(more: usize) -> String {
    if more == 0 {
        return tr!("The bindings are switched off, so this pad does nothing on the computer.");
    }
    trn!(
        "The bindings are switched off, so this pad does nothing on the computer. Running them also runs {n} other binding of Settings.",
        "The bindings are switched off, so this pad does nothing on the computer. Running them also runs {n} other bindings of Settings.",
        more
    )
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

/// Puts the shortcut on the page: kept as it is written, shown with the keys of the language.
fn show_keys(page: &PadsComputer<'_>, keys: &str) {
    page.set_keys(keys.into());
    page.set_keys_shown(Chord::parse(keys).map_or_else(|_| keys.to_string(), |c| c.shown()).into());
}

fn keys_note(offered: Option<bool>) -> String {
    if offered == Some(true) && cfg!(target_os = "macos") {
        tr!(
            "macOS asks once, in System Settings, Privacy & Security, Accessibility, before OpenStentor can press keys. Nothing is pressed without your answer."
        )
    } else if offered == Some(true) {
        tr!(
            "Your desktop asks once before OpenStentor can press keys. Nothing is pressed without your answer."
        )
    } else if offered.is_none() {
        tr!("Looking for the portal of your desktop")
    } else {
        tr!("This Wayland desktop has no portal to press keys. GNOME and KDE have one.")
    }
}

/// Asks the desktop, away from the interface, whether it lets an application press keys.
fn ask_desktop(ui: &AppWindow) {
    let component: &Component = ui;
    let window = component.as_weak();
    std::thread::spawn(move || {
        let offered = crate::platform::keys::offered();
        later(window, move |shared, ui| {
            ui.state::<Linked>().borrow_mut().offered = Some(offered);
            show(shared, ui);
        });
    });
}

fn conflict_text(ui: &AppWindow, pad: &PadTrigger, others: &[i32]) -> String {
    let per_bank = ui.global::<PadsPage>().get_pads_per_bank().max(1);
    match others {
        [] if pad.same_as_record() => tr!("The record key of the console sends the same message."),
        [] => String::new(),
        [one] => tr!(
            "Pad {pad} of bank {bank} sends the same message.",
            pad = one % per_bank + 1,
            bank = one / per_bank + 1
        ),
        _ => tr!("Other pads send the same message."),
    }
}

fn hold_note(pad: &PadTrigger) -> String {
    if pad.send != Sends::Both {
        tr!(
            "Hold needs the pad to send a message when it is released. Choose {both} under {sends}, below.",
            both = tr!("Both"),
            sends = tr!("Sends")
        )
    } else if pad.pressed() == pad.released() {
        tr!("Hold needs the value when released to differ from the value when pressed. Change one, below.")
    } else {
        String::new()
    }
}

fn own_of(shared: &Shared, pad: &PadTrigger) -> Option<Binding> {
    let bindings = &shared.prefs.borrow().midi_bindings;
    pad_actions::own_binding(bindings, pad).map(|i| bindings[i].clone())
}

/// Lists what the pad runs besides its own binding, and the one that stayed on the message it sent
/// before; says when nothing runs because the bindings are switched off.
fn show_others(shared: &Shared, ui: &AppWindow, pad: &PadTrigger, all: &[PadTrigger]) {
    let page = ui.global::<PadsComputer>();
    let linked = ui.state::<Linked>();
    let prefs = shared.prefs.borrow();
    let bindings = &prefs.midi_bindings;
    let own = pad_actions::own_binding(bindings, pad);
    let shared_with = |i: usize| all.iter().any(|o| o.index != pad.index && o.runs(&bindings[i]));
    let before = linked.borrow().followed.filter(|p| p.index == pad.index);
    let left = before.and_then(|before| pad_actions::own_binding(bindings, &before));
    if left.is_none() && own.is_some_and(|i| !shared_with(i)) {
        linked.borrow_mut().followed = Some(*pad);
    }
    let also: Vec<usize> =
        pad_actions::bindings_for(bindings, pad).into_iter().filter(|i| Some(*i) != own).collect();
    let mut rows: Vec<PadBinding> = also
        .iter()
        .map(|i| {
            let binding = &bindings[*i];
            let wide = pad_actions::is_wide(binding, pad);
            let trigger = trigger_summary(&binding.trigger);
            PadBinding {
                text: tr!("This pad also does this: {action}", action = action_summary(&binding.action))
                    .into(),
                detail: match wide {
                    true => tr!(
                        "{message}: it can answer other pads too, so it is changed in Settings.",
                        message = trigger
                    ),
                    false => trigger,
                }
                .into(),
                removable: !wide,
            }
        })
        .collect();
    let left = left.filter(|i| Some(*i) != own && !also.contains(i));
    if let Some(i) = left {
        let binding = &bindings[i];
        rows.push(PadBinding {
            text: tr!(
                "This stays on the message the pad sent before: {action}",
                action = action_summary(&binding.action)
            )
            .into(),
            detail: match shared_with(i) {
                true => {
                    tr!("{message}: another pad still sends it.", message = trigger_summary(&binding.trigger))
                }
                false => trigger_summary(&binding.trigger),
            }
            .into(),
            removable: true,
        });
    }
    page.set_others(ModelRc::new(VecModel::from(rows)));

    let off = !prefs.midi_enabled && (own.is_some() || !also.is_empty());
    let more = bindings.len() - usize::from(own.is_some());
    let note = if off { off_text(more) } else { String::new() };
    page.set_off_note(note.into());

    let deleted = shared.deleted.borrow();
    let mut linked = linked.borrow_mut();
    let removed = match (&linked.removed, deleted.as_ref()) {
        (Some((index, gone)), Some((_, last))) if *index == pad.index && gone == last => {
            tr!("Removed from this pad: {action}", action = binding_name(gone))
        }
        _ => String::new(),
    };
    page.set_removed(removed.into());
    linked.others = also.into_iter().chain(left).map(|i| bindings[i].clone()).collect();
}

/// Fills the editor from the pad it shows and the binding that answers it.
pub fn show(shared: &Shared, ui: &AppWindow) {
    let page = ui.global::<PadsComputer>();
    let Some((pad, all)) = current(ui) else { return };
    let linked = ui.state::<Linked>();
    let own = own_of(shared, &pad);
    let original = own.as_ref().map(|b| b.action.clone());
    let unfinished = {
        let mut linked = linked.borrow_mut();
        linked.unfinished.retain(|index, choice| *index != pad.index || choice.over == own);
        let typed = linked.typed.as_ref().filter(|(p, _)| p.index == pad.index).map(|(_, f)| f.clone());
        typed.or_else(|| linked.unfinished.get(&pad.index).map(|choice| choice.fields.clone()))
    };
    let fields = unfinished.or_else(|| original.as_ref().map(Fields::of)).unwrap_or_default();

    page.set_message(pad.summary().into());
    let others = pad_actions::sharing(&all, &pad);
    let conflict = conflict_text(ui, &pad, &others);
    let free = if conflict.is_empty() { None } else { pad_actions::free_number(&all, &pad) };
    page.set_conflict(conflict.into());
    page.set_free_number(free.map_or(-1, i32::from));
    show_others(shared, ui, &pad, &all);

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
    let hold = fields.what == What::Sound && fields.mode == SoundMode::Hold;
    let note = if hold { hold_note(&pad) } else { String::new() };
    page.set_note(note.into());

    if fields.what == What::Keys && !std::mem::replace(&mut linked.borrow_mut().asked, true) {
        ask_desktop(ui);
    }
    let offered = linked.borrow().offered;
    show_keys(&page, &fields.keys);
    page.set_keys_offered(offered == Some(true));
    page.set_keys_allowed(offered == Some(true) && crate::platform::keys::allowed());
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
    page.set_obs_actions(strings(pad_actions::OBS_CHOICES.iter().map(|k| i18n::t(k.label()))));
    page.set_obs_action(
        pad_actions::OBS_CHOICES.iter().position(|k| *k == fields.obs).map_or(0, |i| i as i32),
    );
    page.set_scene(fields.scene.as_str().into());
    page.set_obs_source(fields.source.as_str().into());
    page.set_obs_toggle(match fields.toggle {
        Toggle::On => 0,
        Toggle::Off => 1,
        Toggle::Flip => 2,
    });
    let list = crate::compositions::snapshot().list;
    page.set_compositions(strings(list.iter().map(|c| c.name.clone())));
    page.set_composition(list.iter().position(|c| c.id == fields.composition).map_or(-1, |i| i as i32));
    page.set_p1_max(if matches!(fields.action, Some(ActionKind::Mute | ActionKind::Unmute)) { 9 } else { 8 });
    let built = pad_actions::build(&fields, original.as_ref());
    let missing = match &built {
        Ok(Built::Incomplete(text)) => text.as_str(),
        _ => "",
    };
    let custom = fields.what == What::Openstentor && fields.action.is_none() && missing.is_empty();
    page.set_custom(custom);
    page.set_missing(missing.into());
    if let Err(why) = &built {
        page.set_error(why.as_str().into());
    }
    let pending = match (&built, &original) {
        (Ok(Built::Incomplete(_)) | Err(_), Some(action)) => {
            tr!("Until then, this pad still does this: {action}", action = action_summary(action))
        }
        _ => String::new(),
    };
    page.set_pending(pending.into());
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
        obs: usize::try_from(page.get_obs_action())
            .ok()
            .and_then(|i| pad_actions::OBS_CHOICES.get(i).copied())
            .unwrap_or(ActionKind::ObsScene),
        composition: usize::try_from(page.get_composition())
            .ok()
            .and_then(|i| crate::compositions::snapshot().list.get(i).map(|c| c.id))
            .unwrap_or(0),
        scene: page.get_scene().to_string(),
        source: page.get_obs_source().to_string(),
        toggle: match page.get_obs_toggle() {
            0 => Toggle::On,
            1 => Toggle::Off,
            _ => Toggle::Flip,
        },
    }
}

impl Panel {
    /// Makes the bindings say what the editor says of the pad it shows.
    fn commit(&self, ui: &AppWindow, fields: Fields) {
        if let Some((pad, _)) = current(ui) {
            self.commit_on(ui, pad, fields);
        }
    }

    fn commit_on(&self, ui: &AppWindow, pad: PadTrigger, fields: Fields) {
        let linked = ui.state::<Linked>();
        let over = own_of(self, &pad);
        let built = pad_actions::build(&fields, over.as_ref().map(|b| &b.action));
        ui.global::<PadsComputer>().set_error(SharedString::new());
        {
            let mut linked = linked.borrow_mut();
            linked.typed = None;
            if matches!(built, Ok(Built::Incomplete(_)) | Err(_)) {
                linked.unfinished.insert(pad.index, Unfinished { fields, over });
            } else {
                linked.unfinished.remove(&pad.index);
            }
        }
        let Ok(built) = built else { return show(self, ui) };
        let applied = pad_actions::apply(&mut self.prefs.borrow_mut().midi_bindings, &pad, built);
        match applied {
            Applied::Unchanged => return show(self, ui),
            Applied::Changed => {
                let mut linked = linked.borrow_mut();
                linked.removed = None;
                linked.followed = Some(pad);
            }
            Applied::Removed(index, binding) => self.removed(ui, pad.index, index, *binding),
        }
        self.save();
        self.reconfigure();
    }

    /// Remembers a binding that was removed from a pad, for the undo of the pad and of Settings.
    fn removed(&self, ui: &AppWindow, pad: i32, index: usize, binding: Binding) {
        ui.state::<Linked>().borrow_mut().removed = Some((pad, binding.clone()));
        *self.deleted.borrow_mut() = Some((index, binding));
    }

    /// Applies the text that was typed and not confirmed, to the pad it was typed for.
    fn finish_typing(&self, ui: &AppWindow) {
        let typed = ui.state::<Linked>().borrow_mut().typed.take();
        if let Some((pad, fields)) = typed {
            self.commit_on(ui, pad, fields);
        }
    }

    /// Keeps the binding of the pad shown on the message it sends, when that message has changed.
    fn follow(&self, ui: &AppWindow) {
        let Some((pad, all)) = current(ui) else { return };
        let linked = ui.state::<Linked>();
        let before = linked.borrow().followed.filter(|p| p.index == pad.index && p.console == pad.console);
        if let Some((typed, _)) = linked.borrow_mut().typed.as_mut() {
            *typed = pad;
        }
        let Some(before) = before else {
            linked.borrow_mut().followed = Some(pad);
            return;
        };
        let followed = pad_actions::follow(&mut self.prefs.borrow_mut().midi_bindings, &all, &before, &pad);
        if followed != Followed::Moved {
            return;
        }
        {
            let mut linked = linked.borrow_mut();
            linked.followed = Some(pad);
            if let Some(choice) = linked.unfinished.get_mut(&pad.index) {
                choice.over = own_of(self, &pad);
            }
        }
        self.save();
        self.reconfigure();
    }

    fn remove_other(&self, ui: &AppWindow, row: usize) {
        let wanted = ui.state::<Linked>().borrow().others.get(row).cloned();
        let Some((pad, _)) = current(ui) else { return };
        let gone = {
            let bindings = &mut self.prefs.borrow_mut().midi_bindings;
            let at = bindings.iter().position(|b| Some(b) == wanted.as_ref());
            at.map(|i| (i, bindings.remove(i)))
        };
        if let Some((index, binding)) = gone {
            self.removed(ui, pad.index, index, binding);
            self.save();
            self.reconfigure();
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
            later(window, show);
        });
    }

    /// Asks OBS for its scenes, to offer them in a list; says plainly when it does not answer.
    fn load_scenes(&self, ui: &AppWindow) {
        let page = ui.global::<PadsComputer>();
        if page.get_demo() || page.get_obs_busy() {
            return;
        }
        page.set_obs_busy(true);
        page.set_obs_note(SharedString::new());
        let window = self.window.clone();
        std::thread::spawn(move || {
            let result = obs::global().scenes();
            later(window, move |_, ui| {
                let page = ui.global::<PadsComputer>();
                page.set_obs_busy(false);
                match result {
                    Ok(scenes) if scenes.is_empty() => {
                        page.set_obs_scenes(strings(std::iter::empty()));
                        page.set_obs_note(tr!("OBS has no scene yet.").into());
                    }
                    Ok(scenes) => page.set_obs_scenes(strings(scenes)),
                    Err(failure) => {
                        page.set_obs_scenes(strings(std::iter::empty()));
                        page.set_obs_note(failure.text().into());
                    }
                }
            });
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
        let linked = ui.state::<Linked>();
        let elsewhere = linked.borrow().typed.as_ref().is_some_and(|(pad, _)| pad.index != index);
        if elsewhere {
            p.finish_typing(&ui);
        }
        page.set_pad(index);
        page.set_error(SharedString::new());
        page.set_sound_error(SharedString::new());
        page.set_obs_note(SharedString::new());
        page.set_obs_scenes(strings(std::iter::empty()));
        page.set_recording(false);
        linked.borrow_mut().asked = false;
        p.follow(&ui);
        show(&p, &ui);
    });
    let p = panel.clone();
    page.on_typed(move || {
        let Some(ui) = p.ui() else { return };
        if let Some((pad, _)) = current(&ui) {
            ui.state::<Linked>().borrow_mut().typed = Some((pad, read_fields(&ui)));
        }
    });
    let p = panel.clone();
    page.on_typing_done(move || {
        if let Some(ui) = p.ui() {
            p.finish_typing(&ui);
        }
    });
    let p = panel.clone();
    page.on_remove_other(move |row| {
        if let (Some(ui), Ok(row)) = (p.ui(), usize::try_from(row)) {
            p.remove_other(&ui, row);
        }
    });
    let p = panel.clone();
    page.on_undo_remove(move || {
        let Some(ui) = p.ui() else { return };
        {
            let linked = ui.state::<Linked>();
            let mut linked = linked.borrow_mut();
            linked.removed = None;
            linked.unfinished.remove(&ui.global::<PadsComputer>().get_pad());
        }
        p.undo_delete();
    });
    let p = panel.clone();
    page.on_run_bindings(move || p.change(|prefs| prefs.midi_enabled = true));
    let p = panel.clone();
    page.on_kind_selected(move |i| {
        let Some(ui) = p.ui() else { return };
        ui.global::<PadsComputer>().set_kind(i);
        let mut fields = read_fields(&ui);
        if fields.what == What::Openstentor {
            let own = current(&ui).and_then(|(pad, _)| own_of(&p, &pad)).map(|b| Fields::of(&b.action));
            fields.action = own.filter(|f| f.what == What::Openstentor).and_then(|f| f.action);
        }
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
    page.on_obs_load_scenes(move || {
        if let Some(ui) = p.ui() {
            p.load_scenes(&ui);
        }
    });
    let p = panel.clone();
    page.on_obs_scene_picked(move |row| {
        let Some(ui) = p.ui() else { return };
        let page = ui.global::<PadsComputer>();
        let Some(name) = usize::try_from(row).ok().and_then(|i| page.get_obs_scenes().row_data(i)) else {
            return;
        };
        page.set_scene(name);
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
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
        show_keys(&page, &chord.text());
        page.set_recording(false);
        let fields = read_fields(&ui);
        p.commit(&ui, fields);
    });
    let p = panel.clone();
    page.on_keys_clear(move || {
        let Some(ui) = p.ui() else { return };
        let page = ui.global::<PadsComputer>();
        show_keys(&page, "");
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
