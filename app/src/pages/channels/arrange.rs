//! Arrange the channels: which source plays on which fader, made as a draft that is written only
//! when it is applied. The logic is in `openstentor_device::arrange`; this module shows the draft,
//! answers the page, and writes the steps one at a time.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use openstentor_device::arrange::{self, Arrangement, Done, Draft, Heard, Hold, Pick, Step};
use openstentor_device::channel_names::ChannelNames;
use openstentor_device::inputs::Source;
use openstentor_device::layout::Layout;
use openstentor_i18n::{tr, trn};
use openstentor_protocol::{Change, Node};
use slint::{Color, ComponentHandle, SharedString, Timer, TimerMode};

use super::render;
use super::{last_tree, say, say_undoable, with, with_mut};
use crate::fader_layouts::Layouts;
use crate::pages::Editor;
use crate::window::{At, WeakWindow};
use crate::{AppWindow, ArrangeFader, ArrangeLayout, ArrangePage, ArrangeSource, ToastKind};

/// How often the answer of the console is looked for while the steps are written.
const POLL: Duration = Duration::from_millis(100);

/// How long the console is given to take every step.
const PATIENCE: Duration = Duration::from_secs(20);

static STEPS_MADE: AtomicU64 = AtomicU64::new(0);

/// What the connection thread tells while it writes the steps.
#[derive(Default)]
struct Progress {
    /// A step did not find the console as the plan expected: nothing more is written.
    halted: bool,
    /// Steps handed to the console.
    sent: usize,
    /// Set by the last closure, after the last step: how far the console went.
    ended: Option<End>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// The console is in the state after this many steps.
    After(usize),
    /// The console is in none of the states of the plan.
    Elsewhere,
}

fn lock(progress: &Mutex<Progress>) -> MutexGuard<'_, Progress> {
    progress.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Steps being written to the console.
struct Applying {
    steps: Arc<Vec<Step>>,
    /// The arrangement of the console before each step, then after the last one.
    states: Arc<Vec<Arrangement>>,
    progress: Arc<Mutex<Progress>>,
    started: Instant,
}

/// What this page remembers while the arrangement is open.
#[derive(Default)]
pub(super) struct Working {
    draft: Option<Draft>,
    /// The sources of the list as it is shown, for the presses and drops that name one by its place.
    pool: Vec<i64>,
    /// Why the last press or drop did nothing.
    notice: String,
    /// What an application that stopped half way did and did not do.
    report: String,
    applying: Option<Applying>,
    layouts: Layouts,
    loaded: bool,
    message: String,
    poll: Timer,
}

/// The arrangements kept under a name, read from the folder of the console the first time.
fn kept<R>(at: &impl At, f: impl FnOnce(&mut Layouts) -> R) -> R {
    let load = with(at, |s| !s.arrange.loaded);
    if load {
        let loaded = at.session().home().map(|home| Layouts::in_folder(&home.config));
        with_mut(at, |s| {
            s.arrange.loaded = true;
            if let Some(layouts) = loaded {
                s.arrange.layouts = layouts;
            }
        });
    }
    with_mut(at, |s| f(&mut s.arrange.layouts))
}

/// What a dragged thing is: a fader, or the source at a place of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Payload {
    Fader(usize),
    Source(usize),
}

fn payload(text: &str) -> Option<Payload> {
    let (kind, number) = text.split_once(':')?;
    let number: usize = number.parse().ok()?;
    match kind {
        "fader" => Some(Payload::Fader(number)),
        "source" => Some(Payload::Source(number)),
        _ => None,
    }
}

/// 1 for a fader, 2 for a source, 0 for anything else.
fn kind_of(text: &str) -> i32 {
    match payload(text) {
        Some(Payload::Fader(_)) => 1,
        Some(Payload::Source(_)) => 2,
        None => 0,
    }
}

fn color(argb: u32) -> Color {
    Color::from_argb_encoded(argb)
}

/// How a source is called: the name the person gave it, else its own name, and the second one when
/// there is a name.
fn titles(names: &ChannelNames, tree: &Node, layout: &Layout, id: i64) -> (String, String) {
    let own = Source::from_id(id).shown_on(layout);
    match names.of_source(tree, id) {
        Some(given) => (given.to_string(), own),
        None => (own, String::new()),
    }
}

/// One line for each fader that changes.
fn change_lines(base: &Arrangement, now: &Arrangement, say_source: &dyn Fn(i64) -> String) -> Vec<String> {
    base.differs(now)
        .into_iter()
        .filter(|f| *f < now.len())
        .map(|f| {
            let fader = now.label(f);
            match (now.get(f), base.get(f)) {
                (Some(new), Some(old)) => tr!(
                    "Fader {fader}: {new} instead of {old}",
                    fader = fader,
                    new = say_source(new),
                    old = say_source(old)
                ),
                (Some(new), None) => {
                    tr!("Fader {fader}: {new} on a fader that was free", fader = fader, new = say_source(new))
                }
                (None, Some(old)) => {
                    tr!("Fader {fader}: free, {old} leaves", fader = fader, old = say_source(old))
                }
                (None, None) => tr!("Fader {fader}: free", fader = fader),
            }
        })
        .collect()
}

/// What to say before a fader that is up changes source.
fn heard_lines(
    arrangement: &Arrangement,
    heard: &[Heard],
    say_source: &dyn Fn(i64) -> String,
) -> Vec<String> {
    heard
        .iter()
        .map(|h| {
            let (fader, source) = (arrangement.label(h.fader), say_source(h.source));
            if h.microphone {
                tr!(
                    "Fader {fader} is up: {source} will be heard at once, and a microphone can feed back into the speakers or the headphones.",
                    fader = fader,
                    source = source
                )
            } else {
                tr!("Fader {fader} is up: {source} will be heard at once.", fader = fader, source = source)
            }
        })
        .collect()
}

fn warning_text(heard: &[Heard]) -> String {
    if heard.is_empty() {
        return String::new();
    }
    let first = trn!(
        "{n} fader is up and not muted: the source that arrives there is heard at once.",
        "{n} faders are up and not muted: the sources that arrive there are heard at once.",
        heard.len()
    );
    if heard.iter().any(|h| h.microphone) {
        format!("{first}\n{}", tr!("A microphone can feed back into the speakers or the headphones."))
    } else {
        first
    }
}

/// Shows the draft on the page.
fn show(ui: &AppWindow) {
    let page = ui.global::<ArrangePage>();
    if !page.get_open() {
        return;
    }
    let Some(tree) = last_tree(ui) else { return };
    let (draft, notice, report, busy, message) = with(ui, |s| {
        (
            s.arrange.draft.clone(),
            s.arrange.notice.clone(),
            s.arrange.report.clone(),
            s.arrange.applying.is_some(),
            s.arrange.message.clone(),
        )
    });
    let Some(draft) = draft else { return };
    let names = crate::channel_names::of(ui).get();
    let layout = Layout::of(&tree);
    let inputs = render::sorted_inputs(&tree);
    let (base, now) = (draft.base(), draft.now());
    let title_of = |id: i64| titles(&names, &tree, &layout, id);
    let say_source = |id: i64| title_of(id).0;
    let held = draft.held();
    let held_title = |hold: Hold| match hold {
        Hold::Fader(i) => now.get(i).map_or_else(|| tr!("Fader {fader}", fader = now.label(i)), say_source),
        Hold::Source(id) => say_source(id),
    };
    let held_what = held.map(held_title).unwrap_or_default();
    let changed = draft.changed();

    let faders: Vec<ArrangeFader> = (0..now.len())
        .map(|f| {
            let number = now.label(f);
            let source = now.get(f);
            let (title, detail, icon, colour) = match source {
                Some(id) => {
                    let (title, detail) = title_of(id);
                    let icon = render::kind_index(Source::from_id(id).kind());
                    let colour = inputs.iter().find(|i| i.id == id).and_then(|i| i.colour);
                    (title, detail, icon, colour)
                }
                None => (tr!("Free"), String::new(), 0, None),
            };
            let is_changed = changed.contains(&f);
            let is_held = held == Some(Hold::Fader(f));
            let mut label = match (source, detail.is_empty()) {
                (None, _) => tr!("Fader {fader}: free", fader = number),
                (Some(_), true) => tr!("Fader {fader}: {source}", fader = number, source = title),
                (Some(_), false) => {
                    tr!("Fader {fader}: {name} ({source})", fader = number, name = title, source = detail)
                }
            };
            if is_changed {
                label = tr!("{label}, changed", label = label);
            }
            let hint = if is_held {
                tr!("Press Enter to put it down again.")
            } else if held.is_some() {
                tr!("Press Enter to put {what} here.", what = held_what)
            } else if source.is_some() {
                tr!("Press Enter to pick it up, then choose where it goes.")
            } else {
                tr!("Press Enter to choose this free fader, then choose its source.")
            };
            let heading = if f == 0 && now.physical() > 0 {
                tr!("Physical faders")
            } else if f == now.physical() {
                tr!("Virtual faders")
            } else {
                String::new()
            };
            ArrangeFader {
                number: number.into(),
                colour: color(colour.unwrap_or(0)),
                has_colour: colour.is_some(),
                icon,
                title: title.into(),
                detail: detail.into(),
                empty: source.is_none(),
                changed: is_changed,
                held: is_held,
                heading: heading.into(),
                label: label.into(),
                hint: hint.into(),
            }
        })
        .collect();

    let pool = now.pool(&tree, base);
    let sources: Vec<ArrangeSource> = pool
        .iter()
        .map(|id| {
            let (title, detail) = title_of(*id);
            let label = if detail.is_empty() {
                title.clone()
            } else {
                tr!("{name} ({source})", name = title, source = detail)
            };
            let hint = match held {
                Some(Hold::Fader(_)) => tr!("Press Enter to put this source on the fader you picked up."),
                _ => tr!("Press Enter to pick it up, then choose the fader it goes on."),
            };
            ArrangeSource {
                icon: render::kind_index(Source::from_id(*id).kind()),
                title: title.into(),
                detail: detail.into(),
                held: held == Some(Hold::Source(*id)),
                label: label.into(),
                hint: hint.into(),
            }
        })
        .collect();
    with_mut(ui, |s| s.arrange.pool = pool);

    let heard = arrange::heard(&tree, base, now);
    let plan = arrange::plan(&tree, base, now);
    let status = if busy {
        tr!("Writing the changes to the console, one at a time.")
    } else if !notice.is_empty() {
        notice
    } else if let Err(fault) = &plan {
        fault.to_string()
    } else {
        match held {
            None => {
                tr!("Drag a source or a fader onto a fader, or choose one and then choose where it goes.")
            }
            Some(Hold::Fader(i)) if now.get(i).is_some() => tr!(
                "{what} is picked up. Choose the fader it changes places with, or a source from the list, or free the fader.",
                what = held_what
            ),
            Some(Hold::Fader(i)) => tr!(
                "Fader {fader} is free. Choose a source for it, from the list or from another fader.",
                fader = now.label(i)
            ),
            Some(Hold::Source(_)) => {
                tr!("{what} is picked up. Choose the fader it goes on.", what = held_what)
            }
        }
    };
    let lines: Vec<SharedString> =
        change_lines(base, now, &say_source).into_iter().map(SharedString::from).collect();
    let can_free = matches!(held, Some(Hold::Fader(i)) if now.get(i).is_some());

    if let Some(m) = render::sync(page.get_faders(), faders) {
        page.set_faders(m);
    }
    if let Some(m) = render::sync(page.get_pool(), sources) {
        page.set_pool(m);
    }
    if let Some(m) = render::sync(page.get_changes(), lines) {
        page.set_changes(m);
    }
    page.set_status(status.into());
    page.set_warning(warning_text(&heard).into());
    page.set_report(report.into());
    page.set_can_apply(!changed.is_empty() && plan.is_ok());
    page.set_can_free(can_free);
    page.set_busy(busy);
    page.set_layouts_message(message.into());
    page.set_has_factory(arrange::as_new(&tree, base).is_some());
    let rows: Vec<ArrangeLayout> = kept(ui, |layouts| {
        layouts
            .list()
            .iter()
            .map(|k| ArrangeLayout {
                name: k.name.as_str().into(),
                detail: trn!("{n} fader", "{n} faders", k.faders.len()).into(),
            })
            .collect()
    });
    if let Some(m) = render::sync(page.get_layouts(), rows) {
        page.set_layouts(m);
    }
}

/// Starts a draft from the console as it is, and opens the page.
fn open(ui: &AppWindow, tree: &Node) {
    with_mut(ui, |s| {
        s.arrange.draft = Some(Draft::new(Arrangement::of(tree)));
        s.arrange.notice.clear();
        s.arrange.report.clear();
        s.arrange.message.clear();
    });
    let page = ui.global::<ArrangePage>();
    page.set_confirm(false);
    page.set_layouts_open(false);
    page.set_open(true);
    show(ui);
}

/// Closes the page and forgets the draft.
fn close(ui: &AppWindow) {
    with_mut(ui, |s| {
        s.arrange.draft = None;
        s.arrange.notice.clear();
        s.arrange.report.clear();
    });
    let page = ui.global::<ArrangePage>();
    page.set_confirm(false);
    page.set_layouts_open(false);
    page.set_open(false);
}

/// What a press or a drop did, as a sentence when it was refused.
fn after(ui: &AppWindow, done: Done) {
    let notice = match done {
        Done::Refused(fault) => fault.to_string(),
        _ => String::new(),
    };
    with_mut(ui, |s| {
        s.arrange.notice = notice;
        s.arrange.report.clear();
    });
    show(ui);
}

/// Edits the draft; nothing when there is none or when the steps are being written.
fn edit_draft(ui: &AppWindow, f: impl FnOnce(&mut Draft, &[i64]) -> Done) {
    let done = with_mut(ui, |s| {
        if s.arrange.applying.is_some() {
            return None;
        }
        let pool = s.arrange.pool.clone();
        s.arrange.draft.as_mut().map(|d| f(d, &pool))
    });
    if let Some(done) = done {
        after(ui, done);
    }
}

/// The console now shows `tree`: the draft starts again from it when the console moved on.
pub fn on_state(ui: &AppWindow, tree: &Node) {
    if !ui.global::<ArrangePage>().get_open() {
        return;
    }
    let dropped = with_mut(ui, |s| {
        if s.arrange.applying.is_some() {
            return false;
        }
        let Some(draft) = s.arrange.draft.as_mut() else { return false };
        let had = !draft.changed().is_empty();
        draft.rebase(Arrangement::of(tree)) && had
    });
    if dropped {
        with_mut(ui, |s| {
            s.arrange.report =
                tr!("The console changed while you were arranging, so your changes were dropped.");
        });
    }
    show(ui);
}

/// The connection was lost or changed: what was open ends, and what was being written is told as it
/// stands.
pub fn forgotten(ui: &AppWindow) {
    let writing = with_mut(ui, |s| {
        s.arrange.poll.stop();
        s.arrange.applying.take()
    });
    close(ui);
    ui.global::<ArrangePage>().set_busy(false);
    if let Some(applying) = writing {
        let sent = lock(&applying.progress).sent;
        say(
            ui,
            ToastKind::Warning,
            tr!(
                "The console was disconnected while the arrangement was written: {sent} of {total} changes were sent. Look at the faders, they may be half done.",
                sent = sent,
                total = applying.steps.len()
            ),
        );
    }
}

fn step_changes(
    tree: &Node,
    k: usize,
    steps: &[Step],
    states: &[Arrangement],
    progress: &Mutex<Progress>,
) -> Vec<Change> {
    let mut progress = lock(progress);
    if progress.halted {
        return Vec::new();
    }
    let expected = states.get(k);
    let changes = match steps.get(k) {
        Some(step) if expected == Some(&Arrangement::of(tree)) => arrange::writes(tree, &[*step]),
        _ => Vec::new(),
    };
    if changes.is_empty() {
        progress.halted = true;
    } else {
        progress.sent = k + 1;
    }
    changes
}

fn finish(tree: &Node, states: &[Arrangement], progress: &Mutex<Progress>) {
    let now = Arrangement::of(tree);
    let end = states.iter().rposition(|state| *state == now).map_or(End::Elsewhere, End::After);
    lock(progress).ended = Some(end);
}

/// Writes the draft, one step at a time: each step finds the console as the plan expects it before it
/// writes, so that a refusal, or a change made on the console meanwhile, stops everything after it.
fn start(ui: &AppWindow, edit: &Editor) {
    let Some(tree) = last_tree(ui) else { return };
    let Some(draft) = with(ui, |s| s.arrange.draft.clone()) else { return };
    if with(ui, |s| s.arrange.applying.is_some()) {
        return;
    }
    let steps = match arrange::plan(&tree, draft.base(), draft.now()) {
        Ok(steps) if !steps.is_empty() => steps,
        Ok(_) => return,
        Err(fault) => {
            with_mut(ui, |s| s.arrange.notice = fault.to_string());
            return show(ui);
        }
    };
    let mut states = vec![draft.base().clone()];
    for k in 0..steps.len() {
        states.push(draft.base().after(&steps[..=k]));
    }
    let (steps, states) = (Arc::new(steps), Arc::new(states));
    let progress = Arc::new(Mutex::new(Progress::default()));
    for k in 0..steps.len() {
        let (steps, states, progress) = (steps.clone(), states.clone(), progress.clone());
        edit(Box::new(move |tree| step_changes(tree, k, &steps, &states, &progress)));
    }
    let (closing_states, closing) = (states.clone(), progress.clone());
    edit(Box::new(move |tree| {
        finish(tree, &closing_states, &closing);
        Vec::new()
    }));
    let weak = ui.as_weak();
    with_mut(ui, |s| {
        s.arrange.notice.clear();
        s.arrange.report.clear();
        s.arrange.applying = Some(Applying { steps, states, progress, started: Instant::now() });
        s.arrange.poll.start(TimerMode::Repeated, POLL, move || poll(&weak));
    });
    show(ui);
}

/// Looks whether the console has gone through the steps.
fn poll(weak: &WeakWindow) {
    let Some(ui) = weak.upgrade() else { return };
    let outcome = with(&ui, |s| {
        let applying = s.arrange.applying.as_ref()?;
        let end = lock(&applying.progress).ended;
        match end {
            Some(end) => Some(Some(end)),
            None if applying.started.elapsed() > PATIENCE => Some(None),
            None => None,
        }
    });
    let Some(outcome) = outcome else { return };
    let applying = with_mut(&ui, |s| {
        s.arrange.poll.stop();
        s.arrange.applying.take()
    });
    let (Some(applying), Some(tree)) = (applying, last_tree(&ui)) else { return };
    finished(&ui, &tree, applying, outcome);
}

fn record(ui: &AppWindow, tree: &Node, applying: &Applying, upto: usize) {
    let (steps, states) = (&applying.steps, &applying.states);
    let Some(reached) = states.get(upto) else { return };
    let Some(first) = states.first() else { return };
    let (Ok(back), true) = (arrange::plan(tree, reached, first), upto > 0) else { return };
    let forward = arrange::writes(tree, &steps[..upto]);
    let inverse = arrange::writes(tree, &back);
    let history = with(ui, |s| s.history.clone());
    if let Ok(mut history) = history.lock() {
        let key = format!("arrange:{}", STEPS_MADE.fetch_add(1, Ordering::Relaxed));
        history.record(&key, &tr!("arrangement of the faders"), forward, inverse, Instant::now());
    }
}

/// What the console did with the steps: done, stopped part of the way, or somewhere else.
fn finished(ui: &AppWindow, tree: &Node, applying: Applying, outcome: Option<End>) {
    let total = applying.steps.len();
    let names = crate::channel_names::of(ui).get();
    let layout = Layout::of(tree);
    let say_source = |id: i64| titles(&names, tree, &layout, id).0;
    ui.global::<ArrangePage>().set_busy(false);
    match outcome {
        Some(End::After(done)) if done >= total => {
            record(ui, tree, &applying, total);
            close(ui);
            say_undoable(ui, tr!("Channels arranged"));
        }
        Some(End::After(done)) => {
            record(ui, tree, &applying, done);
            let (first, reached, wanted) =
                (&applying.states[0], &applying.states[done], &applying.states[total]);
            let made = change_lines(first, reached, &say_source).join("; ");
            let left = change_lines(reached, wanted, &say_source).join("; ");
            let head = if done == 0 {
                tr!("Nothing was written: the console did not take the first change.")
            } else {
                tr!("The console stopped after {done} of {total} changes.", done = done, total = total)
            };
            let mut report = head;
            if !made.is_empty() {
                report = format!("{report}\n{}", tr!("Done: {lines}", lines = made));
            }
            report = format!("{report}\n{}", tr!("Not done: {lines}", lines = left));
            with_mut(ui, |s| {
                let mut draft = Draft::new(Arrangement::of(tree));
                draft.set(wanted.clone());
                s.arrange.draft = Some(draft);
                s.arrange.report = report;
                s.arrange.notice.clear();
            });
            say(ui, ToastKind::Warning, tr!("The arrangement stopped half way. Nothing more was written."));
            show(ui);
        }
        Some(End::Elsewhere) | None => {
            let report = if outcome.is_some() {
                tr!(
                    "The console changed while the arrangement was written, so the rest was not written. The faders are shown as they are now."
                )
            } else {
                tr!(
                    "The console did not answer in time: the changes may not have been written. The faders are shown as they are now."
                )
            };
            with_mut(ui, |s| {
                s.arrange.draft = Some(Draft::new(Arrangement::of(tree)));
                s.arrange.report = report;
                s.arrange.notice.clear();
            });
            say(ui, ToastKind::Warning, tr!("The arrangement was not finished."));
            show(ui);
        }
    }
}

/// Applies, after saying so when a fader that is up changes source.
fn apply_or_ask(ui: &AppWindow, edit: &Editor) {
    let (Some(tree), Some(draft)) = (last_tree(ui), with(ui, |s| s.arrange.draft.clone())) else { return };
    let heard = arrange::heard(&tree, draft.base(), draft.now());
    if heard.is_empty() {
        return start(ui, edit);
    }
    let names = crate::channel_names::of(ui).get();
    let layout = Layout::of(&tree);
    let say_source = |id: i64| titles(&names, &tree, &layout, id).0;
    let mut text = heard_lines(draft.now(), &heard, &say_source).join("\n");
    text.push_str("\n\n");
    text.push_str(&tr!("Lower those faders or the headphones first if you are not sure."));
    let page = ui.global::<ArrangePage>();
    page.set_confirm_text(text.into());
    page.set_confirm(true);
}

/// Brings an arrangement that was kept, or the factory one, into the draft.
fn bring(ui: &AppWindow, fitted: arrange::Fitted) {
    let left = fitted.left_out.len();
    let message = if left == 0 {
        String::new()
    } else {
        trn!(
            "{n} source of the arrangement is not on this console and is left out.",
            "{n} sources of the arrangement are not on this console and are left out.",
            left
        )
    };
    with_mut(ui, |s| {
        if let Some(draft) = s.arrange.draft.as_mut() {
            draft.set(fitted.arrangement);
        }
        s.arrange.message = message;
        s.arrange.notice.clear();
        s.arrange.report.clear();
    });
    ui.global::<ArrangePage>().set_layouts_open(false);
    show(ui);
}

pub fn wire(ui: &AppWindow, edit: &Editor) {
    let page = ui.global::<ArrangePage>();
    let weak = ui.as_weak();

    page.on_make_drag(|text| slint::DataTransfer::from(text));
    page.on_drag_kind(|data| kind_of(data.plain_text().unwrap_or_default().as_str()));

    let w = weak.clone();
    page.on_requested(move || {
        let (Some(ui), Some(tree)) = (w.upgrade(), last_tree(&w)) else { return };
        open(&ui, &tree);
    });

    let w = weak.clone();
    page.on_cancelled(move || {
        if let Some(ui) = w.upgrade()
            && with(&ui, |s| s.arrange.applying.is_none())
        {
            close(&ui);
        }
    });

    let w = weak.clone();
    page.on_escaped(move || {
        let Some(ui) = w.upgrade() else { return };
        let page = ui.global::<ArrangePage>();
        if page.get_busy() {
            return;
        }
        if page.get_layouts_open() {
            return page.set_layouts_open(false);
        }
        if page.get_confirm() {
            return page.set_confirm(false);
        }
        let holding = with(&ui, |s| s.arrange.draft.as_ref().is_some_and(|d| d.held().is_some()));
        if holding {
            with_mut(&ui, |s| {
                if let Some(draft) = s.arrange.draft.as_mut() {
                    draft.let_go();
                }
            });
            after(&ui, Done::Released);
        } else {
            close(&ui);
        }
    });

    let w = weak.clone();
    page.on_reset(move || {
        let Some(ui) = w.upgrade() else { return };
        with_mut(&ui, |s| {
            if let Some(draft) = s.arrange.draft.as_mut() {
                draft.reset();
            }
            s.arrange.notice.clear();
            s.arrange.report.clear();
        });
        show(&ui);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_applied(move || {
        if let Some(ui) = w.upgrade() {
            apply_or_ask(&ui, &e);
        }
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_apply_confirmed(move || {
        if let Some(ui) = w.upgrade() {
            start(&ui, &e);
        }
    });

    let w = weak.clone();
    page.on_fader_pressed(move |fader| {
        let (Some(ui), Ok(fader)) = (w.upgrade(), usize::try_from(fader)) else { return };
        edit_draft(&ui, |draft, _| draft.press(Pick::Fader(fader)));
    });

    let w = weak.clone();
    page.on_source_pressed(move |place| {
        let (Some(ui), Ok(place)) = (w.upgrade(), usize::try_from(place)) else { return };
        edit_draft(&ui, |draft, pool| match pool.get(place) {
            Some(id) => draft.press(Pick::Pool(*id)),
            None => Done::Nothing,
        });
    });

    let w = weak.clone();
    page.on_free_pressed(move || {
        if let Some(ui) = w.upgrade() {
            edit_draft(&ui, |draft, _| draft.press(Pick::Free));
        }
    });

    let w = weak.clone();
    page.on_dropped(move |data, onto| {
        let Some(ui) = w.upgrade() else { return };
        let text = data.plain_text().unwrap_or_default();
        let Some(dragged) = payload(text.as_str()) else { return };
        let onto = usize::try_from(onto).ok();
        edit_draft(&ui, |draft, pool| {
            let hold = match dragged {
                Payload::Fader(fader) => Hold::Fader(fader),
                Payload::Source(place) => match pool.get(place) {
                    Some(id) => Hold::Source(*id),
                    None => return Done::Nothing,
                },
            };
            draft.drop_on(hold, onto)
        });
    });

    let w = weak.clone();
    page.on_layout_saved(move |name| {
        let Some(ui) = w.upgrade() else { return };
        let Some(ids) = with(&ui, |s| s.arrange.draft.as_ref().map(|d| d.now().ids())) else { return };
        let shown = openstentor_device::channel_names::clean(&name);
        let message = match kept(&ui, |layouts| layouts.save(&name, ids)) {
            Ok(false) => tr!("Saved “{name}”.", name = shown),
            Ok(true) => tr!("Replaced “{name}” by the faders as they are arranged now.", name = shown),
            Err(error) => tr!("The arrangement could not be kept: {error}", error = error),
        };
        with_mut(&ui, |s| s.arrange.message = message);
        show(&ui);
    });

    let w = weak.clone();
    page.on_layout_applied(move |index| {
        let Some(ui) = w.upgrade() else { return };
        let Some(wanted) = usize::try_from(index)
            .ok()
            .and_then(|i| kept(&ui, |layouts| layouts.list().get(i).map(|k| k.faders.clone())))
        else {
            return;
        };
        let (Some(tree), Some(base)) =
            (last_tree(&ui), with(&ui, |s| s.arrange.draft.as_ref().map(|d| d.base().clone())))
        else {
            return;
        };
        let wanted: Vec<Option<i64>> = wanted.into_iter().map(|id| Some(id).filter(|id| *id >= 0)).collect();
        bring(&ui, arrange::fit(&tree, &base, &wanted));
    });

    let w = weak.clone();
    page.on_layout_deleted(move |index| {
        let (Some(ui), Ok(index)) = (w.upgrade(), usize::try_from(index)) else { return };
        let message = kept(&ui, |layouts| {
            let name = layouts.list().get(index).map(|k| k.name.clone()).unwrap_or_default();
            match layouts.delete(index) {
                Ok(()) => tr!("Deleted “{name}”.", name = name),
                Err(error) => tr!("The arrangement could not be kept: {error}", error = error),
            }
        });
        with_mut(&ui, |s| s.arrange.message = message);
        show(&ui);
    });

    let w = weak;
    page.on_factory_applied(move || {
        let Some(ui) = w.upgrade() else { return };
        let (Some(tree), Some(base)) =
            (last_tree(&ui), with(&ui, |s| s.arrange.draft.as_ref().map(|d| d.base().clone())))
        else {
            return;
        };
        if let Some(fitted) = arrange::as_new(&tree, &base) {
            bring(&ui, fitted);
        }
    });
}

/// For the pictures: opens the page with a change pending, and the saved arrangements when asked.
pub fn demo(ui: &AppWindow, layouts: bool) {
    demo_later(ui.as_weak(), layouts, 12);
}

fn demo_later(weak: WeakWindow, layouts: bool, tries: u32) {
    let Some(ui) = weak.upgrade() else { return };
    let Some(tree) = last_tree(&ui) else {
        if tries > 0 {
            Timer::single_shot(Duration::from_millis(300), move || demo_later(weak, layouts, tries - 1));
        }
        return;
    };
    open(&ui, &tree);
    with_mut(&ui, |s| {
        if let Some(draft) = s.arrange.draft.as_mut() {
            for pick in [Pick::Fader(4), Pick::Fader(6), Pick::Fader(5), Pick::Free] {
                draft.press(pick);
            }
        }
    });
    if layouts {
        let ids = Arrangement::of(&tree).ids();
        let reversed: Vec<i64> = ids.iter().rev().copied().collect();
        let _ = kept(&ui, |l| l.save("Stream night", reversed).and_then(|_| l.save("Two guests", ids)));
        ui.global::<ArrangePage>().set_layouts_open(true);
    }
    show(&ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;

    #[test]
    fn what_is_dragged_is_a_fader_or_a_place_in_the_list() {
        assert_eq!(payload("fader:3"), Some(Payload::Fader(3)));
        assert_eq!(payload("source:12"), Some(Payload::Source(12)));
        assert_eq!(payload("pad:1"), None);
        assert_eq!(payload("fader:x"), None);
        assert_eq!(payload("fader"), None);
        assert_eq!((kind_of("fader:0"), kind_of("source:0"), kind_of("sound:/a/b")), (1, 2, 0));
    }

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    #[test]
    fn a_change_is_told_with_the_fader_and_both_sources() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.swap(4, 6).expect("swap");
        let names = ChannelNames::default();
        let layout = Layout::of(&tree);
        let say_source = |id: i64| titles(&names, &tree, &layout, id).0;
        let lines = change_lines(&base, &now, &say_source);
        assert_eq!(lines, ["Fader 5: Game instead of Music", "Fader V1: Music instead of Game"]);
        now.free(5).expect("free");
        let lines = change_lines(&base, &now, &say_source);
        assert!(lines.iter().any(|l| l == "Fader 6: free, USB 1 chat leaves"), "{lines:?}");
    }

    #[test]
    fn a_name_the_person_gave_stands_for_its_source() {
        let tree = tree();
        let mut names = ChannelNames::default();
        names.set(&tree, 0, "Alice");
        let layout = Layout::of(&tree);
        assert_eq!(titles(&names, &tree, &layout, 0), ("Alice".to_string(), "Input 1".to_string()));
        assert_eq!(titles(&names, &tree, &layout, 1), ("Input 2".to_string(), String::new()));
    }

    #[test]
    fn a_fader_that_is_up_is_warned_about_and_a_microphone_says_it_can_feed_back() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.swap(0, 3).expect("swap");
        let heard = arrange::heard(&tree, &base, &now);
        let names = ChannelNames::default();
        let layout = Layout::of(&tree);
        let say_source = |id: i64| titles(&names, &tree, &layout, id).0;
        let lines = heard_lines(&now, &heard, &say_source);
        assert_eq!(lines.len(), 2);
        assert!(!lines[0].contains("feed back"), "{}", lines[0]);
        assert!(lines[1].contains("feed back"), "{}", lines[1]);
        assert!(warning_text(&heard).contains("2 faders"));
        assert_eq!(warning_text(&[]), "");
    }

    #[test]
    fn the_steps_stop_at_the_first_one_that_does_not_find_the_console_as_expected() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.swap(4, 6).expect("swap");
        let steps = arrange::plan(&tree, &base, &now).expect("plan");
        assert_eq!(steps.len(), 3);
        let mut states = vec![base.clone()];
        for k in 0..steps.len() {
            states.push(base.after(&steps[..=k]));
        }
        let progress = Mutex::new(Progress::default());
        let first = step_changes(&tree, 0, &steps, &states, &progress);
        assert_eq!(first.len(), 1);
        assert_eq!(lock(&progress).sent, 1);
        let skipped = step_changes(&tree, 2, &steps, &states, &progress);
        assert!(skipped.is_empty(), "the console is not where the plan expects it before step 3");
        assert!(lock(&progress).halted);
        assert!(step_changes(&tree, 1, &steps, &states, &progress).is_empty(), "nothing after a stop");
    }

    #[test]
    fn the_end_says_how_far_the_console_went() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.free(0).expect("free");
        let states = vec![base.clone(), now.clone()];
        let progress = Mutex::new(Progress::default());
        finish(&tree, &states, &progress);
        assert_eq!(lock(&progress).ended, Some(End::After(0)));
        let other = vec![now];
        finish(&tree, &other, &progress);
        assert_eq!(lock(&progress).ended, Some(End::Elsewhere));
    }

    #[test]
    fn the_draft_is_shown_with_its_pool_and_nothing_is_written_to_the_tree() {
        let tree = tree();
        let before = tree.clone();
        let mut draft = Draft::new(Arrangement::of(&tree));
        draft.press(Pick::Fader(0));
        draft.press(Pick::Free);
        assert_eq!(draft.changed(), [0]);
        assert!(draft.now().pool(&tree, draft.base()).contains(&0));
        assert_eq!(tree, before);
    }
}
