//! The Compositions tab of the Broadcast page: the list, the steps of the one that is open, the
//! editor of a step and where the composition runs from. What a step can be is in
//! [`crate::compositions::catalogue`]; what is kept is in [`crate::compositions`].

use std::rc::Rc;
use std::time::Duration;

use openstentor_i18n::{self as i18n, tr, trn};
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::api::midi::Action;
use crate::api::video_pads;
use crate::compositions::catalogue::{self, Context, Kind, ParamView, Shown};
use crate::compositions::run::runner;
use crate::compositions::{self, Compositions, Reference};
use crate::pages::app_settings::{change_prefs, read_prefs};
use crate::pages::midi_bindings::trigger_summary;
use crate::window::{At, WeakWindow};
use crate::{AppWindow, CompositionRow, CompositionsPage, StepParam, StepRow};

/// How often the tab looks at what runs.
const LOOK: Duration = Duration::from_millis(300);

/// What the person is editing.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    kind: Kind,
    values: Vec<String>,
}

#[derive(Default)]
struct Page {
    current: Option<u32>,
    step: Option<usize>,
    draft: Option<Draft>,
    confirm_delete: bool,
    message: String,
    seen: Option<View>,
    timer: Timer,
    rows: Rc<VecModel<CompositionRow>>,
    steps: Rc<VecModel<StepRow>>,
    params: Rc<VecModel<StepParam>>,
    wired: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct View {
    rows: Vec<(String, String, i32, bool)>,
    current: i32,
    name: String,
    colour: i32,
    keep_going: bool,
    can_up: bool,
    can_down: bool,
    steps: Vec<(String, String)>,
    step: i32,
    groups: Vec<String>,
    group: i32,
    kinds: Vec<String>,
    kind: i32,
    params: Vec<ParamView>,
    editable: bool,
    progress: String,
    asking: String,
    result: String,
    running: bool,
    pads: Vec<String>,
    videos: Vec<String>,
    video_choices: Vec<String>,
    shortcut: String,
    confirm_delete: bool,
}

fn strings<I: IntoIterator<Item = String>>(items: I) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn sync<T: Clone + PartialEq + 'static>(model: &VecModel<T>, new: Vec<T>) {
    if model.row_count() != new.len() {
        model.set_vec(new);
        return;
    }
    for (i, row) in new.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
}

/// The families the picker lists: the sequence ones (waits, questions) only in advanced mode, or when
/// the step already is one. The second value is the place of each in [`catalogue::GROUPS`].
fn groups_for(advanced: bool, current: Option<Kind>) -> Vec<usize> {
    let sequence = catalogue::GROUPS.len() - 1;
    (0..catalogue::GROUPS.len())
        .filter(|g| *g != sequence || advanced || current.and_then(Kind::group) == Some(sequence))
        .collect()
}

fn summary(all: &Compositions, id: u32) -> String {
    let steps = all.get(id).map_or(0, |c| c.steps.len());
    trn!("{n} step", "{n} steps", steps)
}

fn pads_running(id: u32) -> Vec<String> {
    read_prefs(|p| {
        p.midi_bindings
            .iter()
            .filter(|b| b.action == Action::Composition { id })
            .map(|b| trigger_summary(&b.trigger))
            .collect()
    })
    .unwrap_or_default()
}

fn shortcut_text(id: u32) -> String {
    let key = read_prefs(|p| p.shortcut_keys.get(&crate::shortcuts::Action::Composition(id).id()).cloned());
    match key.flatten() {
        Some(key) => tr!("Keyboard shortcut: {keys}", keys = key),
        None => tr!("No keyboard shortcut. Set one in Settings, Shortcuts."),
    }
}

fn videos_running(id: u32) -> Vec<(i32, String)> {
    let names = video_pads::choices();
    read_prefs(|p| {
        p.obs_setup
            .video
            .compositions
            .iter()
            .filter(|(_, composition)| **composition == id)
            .filter_map(|(raw, _)| names.iter().find(|(r, _)| r == raw).map(|(r, name)| (*r, name.clone())))
            .collect()
    })
    .unwrap_or_default()
}

fn progress_text() -> String {
    match runner().running() {
        Some(r) if r.asking.is_some() => String::new(),
        Some(r) => tr!(
            "{name}: step {at} of {total}, {text}",
            name = r.name,
            at = r.at,
            total = r.total,
            text = r.text
        ),
        None => String::new(),
    }
}

fn view(page: &Page, advanced: bool, context: &Context) -> View {
    let all = compositions::snapshot();
    let running = runner().running();
    let current = page.current.and_then(|id| all.position(id));
    let composition = current.and_then(|i| all.list.get(i));
    let steps: Vec<(String, String)> = composition
        .map(|c| {
            c.steps
                .iter()
                .map(|t| (catalogue::describe(t), catalogue::problem(t).unwrap_or_default()))
                .collect()
        })
        .unwrap_or_default();
    let step = page.step.filter(|s| *s < steps.len());
    let draft = step.and(page.draft.as_ref());
    let kind = draft.map(|d| d.kind);
    let stored_kind =
        step.and_then(|s| composition.and_then(|c| c.steps.get(s))).map(|t| catalogue::of_task(t).0);
    let ids = groups_for(advanced, kind.or(stored_kind));
    let group =
        kind.and_then(Kind::group).and_then(|g| ids.iter().position(|x| *x == g)).map_or(-1, |i| i as i32);
    let kinds: Vec<Kind> =
        kind.and_then(Kind::group).map(|g| catalogue::kinds_of(g).to_vec()).unwrap_or_default();
    let video_names = video_pads::choices();
    View {
        rows: all
            .list
            .iter()
            .map(|c| {
                (
                    c.name.clone(),
                    summary(&all, c.id),
                    i32::from(c.colour),
                    running.as_ref().is_some_and(|r| r.id == c.id),
                )
            })
            .collect(),
        current: current.map_or(-1, |i| i as i32),
        name: composition.map(|c| c.name.clone()).unwrap_or_default(),
        colour: composition.map_or(0, |c| i32::from(c.colour)),
        keep_going: composition.is_some_and(|c| c.keep_going),
        can_up: current.is_some_and(|i| i > 0),
        can_down: current.is_some_and(|i| i + 1 < all.list.len()),
        steps,
        step: step.map_or(-1, |s| s as i32),
        groups: ids.iter().map(|g| i18n::t(catalogue::GROUPS[*g])).collect(),
        group,
        kinds: kinds.iter().map(|k| i18n::t(k.label())).collect(),
        kind: kind.and_then(|k| kinds.iter().position(|x| *x == k)).map_or(-1, |i| i as i32),
        params: draft.map(|d| catalogue::view(d.kind, &d.values, context)).unwrap_or_default(),
        editable: kind.is_some_and(|k| k != Kind::Other),
        progress: progress_text(),
        asking: running.as_ref().and_then(|r| r.asking.clone()).unwrap_or_default(),
        result: if page.message.is_empty() {
            runner().last().unwrap_or_default()
        } else {
            page.message.clone()
        },
        running: running.is_some(),
        pads: composition.map(|c| pads_running(c.id)).unwrap_or_default(),
        videos: composition
            .map(|c| videos_running(c.id).into_iter().map(|(_, n)| n).collect())
            .unwrap_or_default(),
        video_choices: video_names.iter().map(|(_, n)| n.clone()).collect(),
        shortcut: composition.map(|c| shortcut_text(c.id)).unwrap_or_default(),
        confirm_delete: page.confirm_delete && composition.is_some(),
    }
}

fn param_row(p: &ParamView) -> StepParam {
    let mut row = StepParam {
        label: p.label.as_str().into(),
        mode: 0,
        options: ModelRc::default(),
        choice: -1,
        text: SharedString::new(),
        placeholder: SharedString::new(),
        suggestions: ModelRc::default(),
        number: 0.0,
        minimum: 0.0,
        maximum: 0.0,
        step: 1.0,
        decimals: 0,
        unit: SharedString::new(),
    };
    match &p.shown {
        Shown::Choice { options, choice } => {
            row.mode = 1;
            row.options = strings(options.iter().cloned());
            row.choice = *choice;
        }
        Shown::Number { value, min, max, step, decimals, unit } => {
            row.mode = 2;
            row.number = *value as f32;
            row.minimum = *min as f32;
            row.maximum = *max as f32;
            row.step = *step as f32;
            row.decimals = *decimals;
            row.unit = unit.as_str().into();
        }
        Shown::Text { text, placeholder, suggestions } => {
            row.mode = 3;
            row.text = text.as_str().into();
            row.placeholder = placeholder.as_str().into();
            row.suggestions = strings(suggestions.iter().cloned());
        }
    }
    row
}

/// Fills the tab with what is kept and what runs now; only what changed is written.
pub fn show(ui: &AppWindow) {
    let state = ui.state::<Page>();
    let advanced = ui.global::<crate::Ui>().get_advanced();
    let context = Context::live();
    let now = view(&state.borrow(), advanced, &context);
    if state.borrow().seen.as_ref() == Some(&now) {
        return;
    }
    let page = ui.global::<CompositionsPage>();
    let last = state.borrow().seen.clone();
    {
        let state = state.borrow();
        sync(
            &state.rows,
            now.rows
                .iter()
                .map(|(name, summary, colour, running)| CompositionRow {
                    name: name.as_str().into(),
                    summary: summary.as_str().into(),
                    colour: *colour,
                    running: *running,
                })
                .collect(),
        );
        sync(
            &state.steps,
            now.steps
                .iter()
                .map(|(text, problem)| StepRow {
                    text: text.as_str().into(),
                    problem: problem.as_str().into(),
                })
                .collect(),
        );
        sync(&state.params, now.params.iter().map(param_row).collect());
    }
    page.set_current(now.current);
    page.set_name(now.name.as_str().into());
    page.set_colour(now.colour);
    page.set_keep_going(now.keep_going);
    page.set_can_move_up(now.can_up);
    page.set_can_move_down(now.can_down);
    page.set_step(now.step);
    if last.as_ref().is_none_or(|l| l.groups != now.groups) {
        page.set_groups(strings(now.groups.iter().cloned()));
    }
    page.set_group(now.group);
    if last.as_ref().is_none_or(|l| l.kinds != now.kinds) {
        page.set_kinds(strings(now.kinds.iter().cloned()));
    }
    page.set_kind(now.kind);
    page.set_editable(now.editable);
    page.set_progress(now.progress.as_str().into());
    page.set_asking(now.asking.as_str().into());
    page.set_result(now.result.as_str().into());
    page.set_running(now.running);
    page.set_pads(strings(now.pads.iter().cloned()));
    page.set_videos(strings(now.videos.iter().cloned()));
    if last.as_ref().is_none_or(|l| l.video_choices != now.video_choices) {
        page.set_video_choices(strings(now.video_choices.iter().cloned()));
    }
    page.set_shortcut(now.shortcut.as_str().into());
    page.set_confirm_delete(now.confirm_delete);
    state.borrow_mut().seen = Some(now);
}

fn refresh(ui: &AppWindow) {
    ui.state::<Page>().borrow_mut().seen = None;
    show(ui);
}

fn say(ui: &AppWindow, text: String) {
    ui.state::<Page>().borrow_mut().message = text;
    refresh(ui);
}

/// Changes the compositions, keeps them, and says why when they could not be kept.
fn edit<R>(ui: &AppWindow, change: impl FnOnce(&mut Compositions) -> R) -> R {
    let (result, problem) = compositions::with(|store| store.edit(change));
    let state = ui.state::<Page>();
    state.borrow_mut().message = problem.unwrap_or_default();
    result
}

fn current_id(ui: &AppWindow) -> Option<u32> {
    ui.state::<Page>().borrow().current
}

/// Loads the editor with the step that is open.
fn load_draft(ui: &AppWindow) {
    let state = ui.state::<Page>();
    let (id, step) = {
        let s = state.borrow();
        (s.current, s.step)
    };
    let task = id
        .zip(step)
        .and_then(|(id, step)| compositions::snapshot().get(id).and_then(|c| c.steps.get(step).cloned()));
    state.borrow_mut().draft = task.map(|t| {
        let (kind, values) = catalogue::of_task(&t);
        Draft { kind, values }
    });
}

fn select_step(ui: &AppWindow, step: Option<usize>) {
    ui.state::<Page>().borrow_mut().step = step;
    load_draft(ui);
    refresh(ui);
}

/// Stores what the editor holds in the step that is open.
fn store_draft(ui: &AppWindow) {
    let state = ui.state::<Page>();
    let (id, step, draft) = {
        let s = state.borrow();
        (s.current, s.step, s.draft.clone())
    };
    if let (Some(id), Some(step), Some(draft)) = (id, step, draft) {
        let task = catalogue::to_task(draft.kind, &draft.values);
        edit(ui, |all| all.replace_step(id, step, task));
    }
    refresh(ui);
}

fn change_value(ui: &AppWindow, at: usize, value: String) {
    let state = ui.state::<Page>();
    {
        let mut s = state.borrow_mut();
        let Some(draft) = s.draft.as_mut() else { return };
        if draft.values.len() <= at {
            draft.values.resize(at + 1, String::new());
        }
        draft.values[at] = value;
    }
    store_draft(ui);
}

fn start_kind(ui: &AppWindow, kind: Kind) {
    let values = catalogue::defaults(kind, &Context::live());
    ui.state::<Page>().borrow_mut().draft = Some(Draft { kind, values });
    store_draft(ui);
}

fn with(weak: &WeakWindow, f: impl Fn(&AppWindow) + 'static) -> impl Fn() + 'static {
    let weak = weak.clone();
    move || {
        if let Some(ui) = weak.upgrade() {
            f(&ui);
        }
    }
}

fn wire_page(ui: &AppWindow) {
    let page = ui.global::<CompositionsPage>();
    let weak = ui.as_weak();

    page.on_selected({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let id = usize::try_from(i).ok().and_then(|i| compositions::snapshot().list.get(i).map(|c| c.id));
            {
                let state = ui.state::<Page>();
                let mut s = state.borrow_mut();
                s.current = id;
                s.step = None;
                s.draft = None;
                s.confirm_delete = false;
                s.message = String::new();
            }
            refresh(&ui);
        }
    });
    page.on_make(with(&weak, |ui| {
        let name = compositions::snapshot().free_name(&tr!("New composition"));
        let made = edit(ui, |all| all.add(&name));
        match made {
            Ok(id) => {
                let state = ui.state::<Page>();
                let mut s = state.borrow_mut();
                s.current = Some(id);
                s.step = None;
                s.draft = None;
            }
            Err(fault) => ui.state::<Page>().borrow_mut().message = fault.text(),
        }
        refresh(ui);
    }));
    page.on_duplicate(with(&weak, |ui| {
        let Some(id) = current_id(ui) else { return };
        if let Ok(copy) = edit(ui, |all| all.duplicate(id)) {
            let state = ui.state::<Page>();
            let mut s = state.borrow_mut();
            s.current = Some(copy);
            s.step = None;
            s.draft = None;
        }
        refresh(ui);
    }));
    page.on_delete_asked(with(&weak, |ui| {
        ui.state::<Page>().borrow_mut().confirm_delete = true;
        refresh(ui);
    }));
    page.on_delete_cancelled(with(&weak, |ui| {
        ui.state::<Page>().borrow_mut().confirm_delete = false;
        refresh(ui);
    }));
    page.on_delete_confirmed(with(&weak, |ui| {
        let Some(id) = current_id(ui) else { return };
        edit(ui, |all| all.remove(id));
        let state = ui.state::<Page>();
        let mut s = state.borrow_mut();
        s.current = None;
        s.step = None;
        s.draft = None;
        s.confirm_delete = false;
        drop(s);
        refresh(ui);
    }));
    page.on_moved({
        let weak = ui.as_weak();
        move |by| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(id) = current_id(&ui) {
                edit(&ui, |all| all.move_composition(id, by));
                refresh(&ui);
            }
        }
    });
    page.on_name_committed({
        let weak = ui.as_weak();
        move |text| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(id) = current_id(&ui) else { return };
            if compositions::snapshot().get(id).is_some_and(|c| c.name == text.as_str()) {
                return;
            }
            let result = edit(&ui, |all| all.rename(id, text.as_str()));
            if let Err(fault) = result {
                ui.state::<Page>().borrow_mut().message = fault.text();
            }
            refresh(&ui);
        }
    });
    page.on_colour_picked({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(id) = current_id(&ui) {
                let colour = u8::try_from(i.max(0)).unwrap_or(0);
                let _ = edit(&ui, |all| all.set_colour(id, colour));
                refresh(&ui);
            }
        }
    });
    page.on_keep_going_toggled({
        let weak = ui.as_weak();
        move |on| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(id) = current_id(&ui) {
                let _ = edit(&ui, |all| all.set_keep_going(id, on));
                refresh(&ui);
            }
        }
    });
    page.on_run(with(&weak, |ui| {
        let Some(id) = current_id(ui) else { return };
        let message = runner().start(&Reference::Id(id)).err().unwrap_or_default();
        say(ui, message);
    }));
    page.on_run_at({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let id = usize::try_from(i).ok().and_then(|i| compositions::snapshot().list.get(i).map(|c| c.id));
            let Some(id) = id else { return };
            let message = runner().start(&Reference::Id(id)).err().unwrap_or_default();
            say(&ui, message);
        }
    });
    page.on_stop(with(&weak, |ui| {
        runner().stop();
        refresh(ui);
    }));
    page.on_answer({
        let weak = ui.as_weak();
        move |yes| {
            runner().answer(yes);
            if let Some(ui) = weak.upgrade() {
                refresh(&ui);
            }
        }
    });
    page.on_step_selected({
        let weak = ui.as_weak();
        move |i| {
            if let Some(ui) = weak.upgrade() {
                select_step(&ui, usize::try_from(i).ok());
            }
        }
    });
    page.on_step_added(with(&weak, |ui| {
        let Some(id) = current_id(ui) else { return };
        let at = ui.state::<Page>().borrow().step.map_or(usize::MAX, |s| s + 1);
        let context = Context::live();
        let task = catalogue::to_task(Kind::ObsScene, &catalogue::defaults(Kind::ObsScene, &context));
        match edit(ui, |all| all.insert_step(id, at, task)) {
            Some(place) => select_step(ui, Some(place)),
            None => say(ui, tr!("This composition has too many steps.")),
        }
    }));
    page.on_step_removed({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let (Some(id), Ok(at)) = (current_id(&ui), usize::try_from(i)) else { return };
            edit(&ui, |all| all.remove_step(id, at));
            let after = ui.state::<Page>().borrow().step.filter(|s| *s < at);
            select_step(&ui, after);
        }
    });
    page.on_step_moved({
        let weak = ui.as_weak();
        move |i, by| {
            let Some(ui) = weak.upgrade() else { return };
            let (Some(id), Ok(at)) = (current_id(&ui), usize::try_from(i)) else { return };
            let moved = edit(&ui, |all| all.move_step(id, at, by));
            let open = ui.state::<Page>().borrow().step;
            let now = match (moved, open) {
                (Some(to), Some(s)) if s == at => Some(to),
                (Some(to), Some(s)) if s == to => Some(at),
                (_, open) => open,
            };
            select_step(&ui, now);
        }
    });
    page.on_group_picked({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let advanced = ui.global::<crate::Ui>().get_advanced();
            let current = ui.state::<Page>().borrow().draft.as_ref().map(|d| d.kind);
            let ids = groups_for(advanced, current);
            let kind = usize::try_from(i)
                .ok()
                .and_then(|i| ids.get(i))
                .and_then(|g| catalogue::kinds_of(*g).first().copied());
            if let Some(kind) = kind {
                start_kind(&ui, kind);
            }
        }
    });
    page.on_kind_picked({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let group = ui.state::<Page>().borrow().draft.as_ref().and_then(|d| d.kind.group());
            let kind = group
                .and_then(|g| usize::try_from(i).ok().and_then(|i| catalogue::kinds_of(g).get(i).copied()));
            if let Some(kind) = kind {
                start_kind(&ui, kind);
            }
        }
    });
    page.on_param_choice({
        let weak = ui.as_weak();
        move |at, choice| {
            let Some(ui) = weak.upgrade() else { return };
            let (Ok(at), Ok(choice)) = (usize::try_from(at), usize::try_from(choice)) else { return };
            let kind = ui.state::<Page>().borrow().draft.as_ref().map(|d| d.kind);
            if let Some(value) = kind.and_then(|k| catalogue::choice_value(k, at, choice, &Context::live())) {
                change_value(&ui, at, value);
            }
        }
    });
    page.on_param_number({
        let weak = ui.as_weak();
        move |at, value| {
            let Some(ui) = weak.upgrade() else { return };
            let Ok(at) = usize::try_from(at) else { return };
            let decimals = ui
                .state::<Page>()
                .borrow()
                .draft
                .as_ref()
                .and_then(|d| catalogue::params(d.kind).get(at).copied())
                .map_or(0, |p| match p.input {
                    catalogue::Input::Number { decimals, .. } => decimals,
                    _ => 0,
                });
            change_value(&ui, at, catalogue::number_text(f64::from(value), decimals));
        }
    });
    page.on_param_text({
        let weak = ui.as_weak();
        move |at, text| {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(at) = usize::try_from(at) {
                change_value(&ui, at, text.to_string());
            }
        }
    });
    page.on_video_added({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let (Some(id), Ok(i)) = (current_id(&ui), usize::try_from(i)) else { return };
            let Some((raw, _)) = video_pads::choices().get(i).cloned() else { return };
            let kept = change_prefs(|p| {
                p.obs_setup.video.compositions.insert(raw, id);
            });
            say(&ui, kept.err().unwrap_or_default());
        }
    });
    page.on_video_removed({
        let weak = ui.as_weak();
        move |row| {
            let Some(ui) = weak.upgrade() else { return };
            let (Some(id), Ok(row)) = (current_id(&ui), usize::try_from(row)) else { return };
            let Some((raw, _)) = videos_running(id).get(row).cloned() else { return };
            let kept = change_prefs(|p| {
                p.obs_setup.video.compositions.remove(&raw);
            });
            say(&ui, kept.err().unwrap_or_default());
        }
    });
}

/// Connects the tab to the window and keeps it up to date.
pub fn wire(ui: &AppWindow) {
    let state = ui.state::<Page>();
    if std::mem::replace(&mut state.borrow_mut().wired, true) {
        return;
    }
    {
        let s = state.borrow();
        let page = ui.global::<CompositionsPage>();
        page.set_rows(ModelRc::from(s.rows.clone()));
        page.set_steps(ModelRc::from(s.steps.clone()));
        page.set_params(ModelRc::from(s.params.clone()));
    }
    wire_page(ui);
    let weak = ui.as_weak();
    state.borrow().timer.start(TimerMode::Repeated, LOOK, move || {
        if let Some(ui) = weak.upgrade() {
            show(&ui);
        }
    });
    show(ui);
}
