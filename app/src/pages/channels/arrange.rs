//! Arrange the channels: which source plays on which fader, made as a draft that is written only
//! when it is applied. The logic is in `openstentor_device::arrange`; this module shows the draft,
//! answers the page, and writes the steps one at a time, for the draft as for its undo and its redo.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use openstentor_device::arrange::{
    self, Arrangement, Cause, Choice, Done, Draft, Fitted, Heard, Hold, Pick, Places, Step,
};
use openstentor_device::channel_names::ChannelNames;
use openstentor_device::inputs::{self, Source};
use openstentor_device::layout::Layout;
use openstentor_device::mixes;
use openstentor_i18n::{tr, trn};
use openstentor_protocol::{Change, Node};
use slint::{Color, ComponentHandle, SharedString, Timer, TimerMode};

use super::render;
use super::{
    ask_source, ask_step, identity, last_tree, name_of, rerender, say, say_undoable, with, with_mut,
};
use crate::fader_layouts::Layouts;
use crate::pages::{Editor, Reader};
use crate::window::{At, WeakWindow};
use crate::{AppWindow, ArrangeFader, ArrangeLayout, ArrangePage, ArrangeSource, ToastKind};

/// How often the console is looked at while the steps are written.
const POLL: Duration = Duration::from_millis(100);

/// Looks left to the console after a step, to refuse it or to tell what it changed, before the next one.
const REST: u32 = 2;

/// Looks left to it after the last step, before anything is said to be done.
const LAST_REST: u32 = 5;

/// How long a step may wait for its turn on the connection thread.
const PATIENCE: Duration = Duration::from_secs(20);

/// What the connection thread tells while it writes the steps.
#[derive(Default)]
struct Progress {
    /// Nothing more is written: a step did not find the console as the plan expected, or it is over.
    halted: bool,
    /// The last step would have been heard at once, and nobody was told.
    unforeseen: bool,
    /// Steps handed to the console.
    sent: usize,
    /// Set after the last step, from the whole state that the console gave again: how far it went and
    /// what it has.
    ended: Option<(End, Arrangement)>,
    /// The console did not give its state again.
    unanswered: bool,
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

/// The steps to write, and what was known when the person accepted them.
struct Route {
    steps: Vec<Step>,
    /// The arrangement of the console before each step, then after the last one.
    states: Vec<Arrangement>,
    places: Places,
    accepted: Vec<Heard>,
}

/// Where the steps come from.
enum Origin {
    Draft,
    /// The history of the page: a step taken back, or made again.
    History {
        undo: bool,
        label: String,
    },
    /// A source chosen on the Channels page, or two inputs linked or split: `label` names the step of
    /// the history, `said` what the page tells when it is done.
    Choice {
        label: String,
        said: Option<String>,
    },
}

/// A change of source made from the Channels page, while the person is asked about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pending {
    /// This channel plays this source, or none.
    Source { channel: usize, source: Option<i64> },
    /// The channel and the next one are linked into a stereo pair, or the pair it plays is split.
    Pair { channel: usize },
}

/// Steps being written to the console.
struct Applying {
    route: Arc<Route>,
    progress: Arc<Mutex<Progress>>,
    origin: Origin,
    /// Steps given to the connection thread; one more than there are once the last check is.
    given: usize,
    /// Looks since the last one was carried out.
    rested: u32,
    since: Instant,
}

/// The arrangement to come back to when the steps were not all written, and the console it is of.
#[derive(Clone)]
struct Former {
    console: Option<String>,
    arrangement: Arrangement,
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
    /// What the person was told would be heard at once.
    asked: Vec<Heard>,
    places: Places,
    former: Option<Former>,
    pending: Option<Pending>,
    applying: Option<Applying>,
    layouts: Layouts,
    loaded: bool,
    message: String,
    poll: Timer,
    /// Asks the console for its whole state.
    reader: Option<Reader>,
}

impl Working {
    /// Takes note of what the console says of its faders, or of what it said first when there is no
    /// `before`.
    pub(super) fn follow(&mut self, before: Option<&Node>, now: &Node) {
        match before {
            Some(before) => self.places.follow(before, now, self.applying.is_some()),
            None => self.places = Places::at_connection(now),
        }
    }

    pub(super) fn read_with(&mut self, reader: Reader) {
        self.reader = Some(reader);
    }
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

/// What to say before a source arrives where it is heard at once.
fn heard_lines(
    arrangement: &Arrangement,
    heard: &[Heard],
    say_source: &dyn Fn(i64) -> String,
) -> Vec<String> {
    let mut lines: Vec<String> = heard
        .iter()
        .map(|h| {
            let (fader, source) = (arrangement.label(h.fader), say_source(h.source));
            match &h.cause {
                Cause::Up if h.microphone => tr!(
                    "Fader {fader} is up: {source} will be heard at once, and a microphone can feed back into the speakers or the headphones.",
                    fader = fader,
                    source = source
                ),
                Cause::Up => {
                    tr!("Fader {fader} is up: {source} will be heard at once.", fader = fader, source = source)
                }
                Cause::Unknown => tr!(
                    "The console does not tell whether fader {fader} is up: {source} may be heard at once.",
                    fader = fader,
                    source = source
                ),
                Cause::Listened => tr!(
                    "Channel {fader} is in listen mode: {source} will be heard at once in the headphones or the speakers, even with the fader down.",
                    fader = fader,
                    source = source
                ),
                Cause::OwnLevel(outputs) => {
                    let names: Vec<String> =
                        outputs.iter().map(|o| mixes::output_info(*o).kind.plain_name()).collect();
                    tr!(
                        "{source} has its own level in these mixes: {mixes}. It will be heard there at once, even with fader {fader} down or muted.",
                        source = source,
                        mixes = names.join(", "),
                        fader = fader
                    )
                }
            }
        })
        .collect();
    if heard.iter().any(|h| h.microphone && h.cause != Cause::Up) {
        lines.push(tr!("A microphone can feed back into the speakers or the headphones."));
    }
    lines
}

/// What goes with a source and what stays with the fader.
fn stays() -> String {
    tr!(
        "The gate, EQ, compressor, de-esser, preset, pan, mute and listen mode stay with the fader. The gain, 48 V, microphone type, colour and mix levels go with the source."
    )
}

/// The question asked before sources arrive where they are heard at once. With `again`, it is asked
/// because something changed while it was on the screen.
pub(super) fn question(
    at: &AppWindow,
    tree: &Node,
    to: &Arrangement,
    heard: &[Heard],
    again: bool,
) -> String {
    let names = crate::channel_names::of(at).get();
    let layout = Layout::of(tree);
    let say_source = |id: i64| titles(&names, tree, &layout, id).0;
    let mut text = String::new();
    if again {
        text.push_str(&tr!("Something changed since you were asked."));
        text.push_str("\n\n");
    }
    text.push_str(&heard_lines(to, heard, &say_source).join("\n"));
    text.push_str("\n\n");
    text.push_str(&tr!("Lower those faders or the headphones first if you are not sure."));
    text.push_str("\n\n");
    text.push_str(&stays());
    text
}

/// What would be heard at once between two arrangements of the console in `tree`.
pub(super) fn heard(at: &AppWindow, tree: &Node, from: &Arrangement, to: &Arrangement) -> Vec<Heard> {
    with(at, |s| arrange::heard(tree, &s.arrange.places, from, to))
}

/// Whether the person was told all of it and has just accepted; what has to be asked is noted.
pub(super) fn accepted(at: &AppWindow, heard: &[Heard], answered: bool) -> bool {
    let told = with(at, |s| heard.iter().all(|h| s.arrange.asked.contains(h)));
    if heard.is_empty() || (answered && told) {
        return true;
    }
    with_mut(at, |s| s.arrange.asked = heard.to_vec());
    false
}

fn warning_text(heard: &[Heard]) -> String {
    if heard.is_empty() {
        return String::new();
    }
    let first = if heard.iter().all(|h| h.cause == Cause::Up) {
        trn!(
            "{n} fader is up and not muted: the source that arrives there is heard at once.",
            "{n} faders are up and not muted: the sources that arrive there are heard at once.",
            heard.len()
        )
    } else {
        let mut sources: Vec<i64> = heard.iter().map(|h| h.source).collect();
        sources.sort_unstable();
        sources.dedup();
        trn!(
            "{n} source may be heard as soon as it arrives. You are told why before anything is written.",
            "{n} sources may be heard as soon as they arrive. You are told why before anything is written.",
            sources.len()
        )
    };
    if heard.iter().any(|h| h.microphone) {
        format!("{first}\n{}", tr!("A microphone can feed back into the speakers or the headphones."))
    } else {
        first
    }
}

/// The arrangement to come back to on this console, unless the faders are already arranged so.
fn former(at: &AppWindow, tree: &Node) -> Option<Arrangement> {
    let former = with(at, |s| s.arrange.former.clone())?;
    let now = Arrangement::of(tree);
    let same = former.console == identity(tree)
        && former.arrangement.len() == now.len()
        && former.arrangement.physical() == now.physical();
    (same && former.arrangement != now).then_some(former.arrangement)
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

    let heard = heard(ui, &tree, base, now);
    let plan = arrange::plan(&tree, base, now);
    let under_way = !busy && notice.is_empty() && held.is_none() && plan.is_ok() && !changed.is_empty();
    let has_former = !busy && former(ui, &tree).is_some_and(|former| former != *now);
    let report = if report.is_empty() && has_former {
        tr!("The arrangement of the faders from before the last one is kept. Bring it back here, then apply.")
    } else {
        report
    };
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
    page.set_stays(stays().into());
    page.set_under_way(under_way);
    page.set_has_former(has_former);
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
        ui.global::<ArrangePage>().set_confirm(false);
        with_mut(ui, |s| {
            s.arrange.report =
                tr!("The console changed while you were arranging, so your changes were dropped.");
        });
    }
    show(ui);
}

/// How to find the former arrangement again when the page is not open.
fn way_back() -> String {
    tr!("Open “Arrange the channels” to bring the former arrangement back.")
}

/// The connection was lost or changed: what was open ends, and what was being written is told as it
/// stands. A step that still waits for its turn writes nothing, on this console or on the next one.
pub fn forgotten(ui: &AppWindow) {
    let writing = with_mut(ui, |s| {
        s.arrange.poll.stop();
        s.arrange.places = Places::default();
        s.arrange.asked.clear();
        s.arrange.pending = None;
        if s.arrange.former.as_ref().is_some_and(|former| former.console.is_none()) {
            s.arrange.former = None;
        }
        s.arrange.applying.take()
    });
    close(ui);
    ui.global::<ArrangePage>().set_busy(false);
    if let Some(applying) = writing {
        let sent = {
            let mut progress = lock(&applying.progress);
            progress.halted = true;
            progress.sent
        };
        let mut text = tr!(
            "The console was disconnected while the arrangement was written: {sent} of {total} changes were sent. Look at the faders, they may be half done.",
            sent = sent,
            total = applying.route.steps.len()
        );
        if sent > 0 && with(ui, |s| s.arrange.former.is_some()) {
            text = format!("{text} {}", way_back());
        }
        say(ui, ToastKind::Warning, text);
    }
}

/// The write of step `k`, when the console is as the plan expects it and nothing would be heard that the
/// person was not told about. A fader that the steps before emptied tells its place no more: it was
/// known when the person was asked.
fn step_changes(tree: &Node, k: usize, route: &Route, progress: &Mutex<Progress>) -> Vec<Change> {
    let mut progress = lock(progress);
    if progress.halted {
        return Vec::new();
    }
    let (Some(step), Some(first), Some(next)) =
        (route.steps.get(k), route.states.first(), route.states.get(k + 1))
    else {
        return Vec::new();
    };
    let expected = route.states.get(k) == Some(&Arrangement::of(tree));
    progress.unforeseen = expected
        && arrange::heard(tree, &route.places, first, next)
            .iter()
            .any(|h| h.fader == step.fader && h.cause != Cause::Unknown && !route.accepted.contains(h));
    let changes = if expected && !progress.unforeseen { arrange::writes(tree, &[*step]) } else { Vec::new() };
    if changes.is_empty() {
        progress.halted = true;
    } else {
        progress.sent = k + 1;
    }
    changes
}

/// Compares the steps with `tree`, the whole state that the console gave again after them, or notes that
/// it gave none. Nothing else tells what it did with them: it answers no write.
fn finish(tree: Option<&Node>, states: &[Arrangement], progress: &Mutex<Progress>) {
    let now = tree.map(Arrangement::of);
    let mut progress = lock(progress);
    progress.halted = true;
    progress.unanswered = now.is_none();
    progress.ended = now
        .map(|now| (states.iter().rposition(|state| *state == now).map_or(End::Elsewhere, End::After), now));
}

/// Starts to write what leads from `from` to `to`, one step at a time: each step leaves once the console
/// had time to correct the one before, and finds the console as the plan expects it, so that a correction,
/// or a change made on the console meanwhile, stops everything after it. A write that the console ignores
/// is only seen at the end, when it is asked for its whole state.
fn start(
    ui: &AppWindow,
    edit: &Editor,
    from: &Arrangement,
    to: &Arrangement,
    accepted: Vec<Heard>,
    origin: Origin,
) {
    let Some(tree) = last_tree(ui) else { return };
    if with(ui, |s| s.arrange.applying.is_some()) {
        return;
    }
    let steps = match arrange::plan(&tree, from, to) {
        Ok(steps) if !steps.is_empty() => steps,
        Ok(_) => return,
        Err(fault) => {
            with_mut(ui, |s| s.arrange.notice = fault.to_string());
            return show(ui);
        }
    };
    let mut states = vec![from.clone()];
    for k in 0..steps.len() {
        states.push(from.after(&steps[..=k]));
    }
    let console = identity(&tree);
    let weak = ui.as_weak();
    let editor = edit.clone();
    with_mut(ui, |s| {
        let work = &mut s.arrange;
        let keeps = work.former.as_ref().is_some_and(|f| f.console == console);
        match &origin {
            Origin::History { undo: true, .. } => {
                work.former = Some(Former { console, arrangement: to.clone() });
            }
            Origin::Choice { .. } => {}
            _ if !keeps => work.former = Some(Former { console, arrangement: from.clone() }),
            _ => {}
        }
        work.notice.clear();
        work.report.clear();
        work.places.forget_free();
        let route = Arc::new(Route { steps, states, places: work.places.clone(), accepted });
        let progress = Arc::default();
        work.applying =
            Some(Applying { route, progress, origin, given: 0, rested: 0, since: Instant::now() });
        work.poll.start(TimerMode::Repeated, POLL, move || poll(&weak, &editor));
    });
    give(ui, edit);
    show(ui);
}

/// Gives the next step to the connection thread, or asks the console what it has once every step was given.
fn give(ui: &AppWindow, edit: &Editor) {
    let turn = with_mut(ui, |s| {
        let applying = s.arrange.applying.as_mut()?;
        let k = applying.given;
        applying.given += 1;
        applying.rested = 0;
        applying.since = Instant::now();
        Some((k, applying.route.clone(), applying.progress.clone()))
    });
    let Some((k, route, progress)) = turn else { return };
    if k < route.steps.len() {
        return edit(Box::new(move |tree| step_changes(tree, k, &route, &progress)));
    }
    match with(ui, |s| s.arrange.reader.clone()) {
        Some(read) => read(Box::new(move |tree| finish(tree, &route.states, &progress))),
        None => finish(None, &route.states, &progress),
    }
}

/// What to do after a look at the steps being written.
enum Turn {
    Wait,
    Give,
    /// It is over; `None` when the console did not say what it has.
    Over(Option<(End, Arrangement)>),
}

impl Applying {
    fn look(&mut self) -> Turn {
        let total = self.route.steps.len();
        let mut progress = lock(&self.progress);
        if let Some(ended) = progress.ended.take() {
            return Turn::Over(Some(ended));
        }
        if progress.unanswered {
            return Turn::Over(None);
        }
        if self.since.elapsed() > PATIENCE {
            progress.halted = true;
            return Turn::Over(None);
        }
        if self.given > total {
            return Turn::Wait;
        }
        if progress.halted {
            self.given = total;
            return Turn::Give;
        }
        if progress.sent < self.given {
            return Turn::Wait;
        }
        self.rested += 1;
        let rest = if self.given == total { LAST_REST } else { REST };
        if self.rested < rest { Turn::Wait } else { Turn::Give }
    }
}

/// Looks whether the console has taken the last step, then goes on.
fn poll(weak: &WeakWindow, edit: &Editor) {
    let Some(ui) = weak.upgrade() else { return };
    match with_mut(&ui, |s| s.arrange.applying.as_mut().map(Applying::look)) {
        None | Some(Turn::Wait) => {}
        Some(Turn::Give) => give(&ui, edit),
        Some(Turn::Over(ended)) => {
            let applying = with_mut(&ui, |s| {
                s.arrange.poll.stop();
                s.arrange.applying.take()
            });
            if let (Some(applying), Some(tree)) = (applying, last_tree(&ui)) {
                finished(&ui, &tree, &applying, ended);
            }
        }
    }
}

fn record(ui: &AppWindow, applying: &Applying, upto: usize) {
    let states = &applying.route.states;
    let (Some(first), Some(reached)) = (states.first(), states.get(upto)) else { return };
    if upto == 0 {
        return;
    }
    let label = match &applying.origin {
        Origin::Choice { label, .. } => label.clone(),
        _ => tr!("arrangement of the faders"),
    };
    let history = with(ui, |s| s.history.clone());
    if let Ok(mut history) = history.lock() {
        history.record_faders(&label, first.clone(), reached.clone(), Instant::now());
    }
}

/// What the console did with the steps: done, stopped part of the way, or somewhere else.
fn finished(ui: &AppWindow, tree: &Node, applying: &Applying, ended: Option<(End, Arrangement)>) {
    let total = applying.route.steps.len();
    let end = ended.as_ref().map(|(end, _)| *end);
    let now = ended.map_or_else(|| Arrangement::of(tree), |(_, now)| now);
    let complete = matches!(end, Some(End::After(done)) if done >= total);
    let unsure = end.is_none() && lock(&applying.progress).sent >= total;
    ui.global::<ArrangePage>().set_busy(false);
    if complete && !matches!(applying.origin, Origin::Choice { .. }) {
        with_mut(ui, |s| s.arrange.former = None);
    }
    match &applying.origin {
        Origin::Choice { said, .. } => {
            if complete {
                record(ui, applying, total);
                if let Some(said) = said {
                    say_undoable(ui, said.clone());
                }
            } else {
                let text = match end {
                    Some(End::After(done)) => {
                        record(ui, applying, done);
                        how_far(applying, done)
                    }
                    end => astray(applying, end),
                };
                if unsure {
                    record(ui, applying, total);
                }
                say(ui, ToastKind::Warning, text);
            }
            rerender(ui);
        }
        Origin::Draft if complete => {
            record(ui, applying, total);
            close(ui);
            rerender(ui);
            say_undoable(ui, tr!("Channels arranged"));
        }
        Origin::Draft => stopped(ui, tree, applying, end, now),
        Origin::History { undo, label } => {
            if complete {
                let text = if *undo {
                    tr!("Undone: {label}", label = label)
                } else {
                    tr!("Redone: {label}", label = label)
                };
                say(ui, ToastKind::Info, text);
            } else {
                let (first, last) = (applying.route.states.first(), applying.route.states.last());
                if let (Some(first), Some(last), false) = (first, last, unsure) {
                    let history = with(ui, |s| s.history.clone());
                    if let Ok(mut history) = history.lock() {
                        history.forget_faders(first, last);
                    }
                }
                let mut text = match end {
                    Some(End::After(done)) => how_far(applying, done),
                    end => astray(applying, end),
                };
                if former(ui, tree).is_some() {
                    text = format!("{text} {}", way_back());
                }
                say(ui, ToastKind::Warning, text);
            }
            with_mut(ui, |s| {
                if let Some(draft) = s.arrange.draft.as_mut() {
                    *draft = Draft::new(now);
                }
            });
            rerender(ui);
            show(ui);
        }
    }
}

/// Why the steps stopped after `done` of them.
fn how_far(applying: &Applying, done: usize) -> String {
    let total = applying.route.steps.len();
    if lock(&applying.progress).unforeseen {
        tr!(
            "A fader was raised, or a channel unmuted or listened to, in the meantime. Nothing more was written after {done} of {total} changes.",
            done = done,
            total = total
        )
    } else if done == 0 {
        tr!("Nothing was written: the console did not take the first change.")
    } else {
        tr!("The console stopped after {done} of {total} changes.", done = done, total = total)
    }
}

/// What is known when the console has none of the states of the plan, or did not say what it has.
fn astray(applying: &Applying, end: Option<End>) -> String {
    let all_sent = lock(&applying.progress).sent >= applying.route.steps.len();
    match (end, all_sent) {
        (Some(_), true) => tr!(
            "Every change was sent, but the console has another arrangement than the one you asked for. The faders are shown as the console says they are."
        ),
        (Some(_), false) => tr!(
            "The console changed while the arrangement was written, so the rest was not written. The faders are shown as they are now."
        ),
        (None, true) => tr!(
            "Every change was sent, but the console did not say what it has now, so nothing confirms them. Look at the faders on the console."
        ),
        (None, false) => tr!(
            "The console did not answer in time: the changes may not have been written. The faders are shown as they are now."
        ),
    }
}

/// Tells how far the draft was written, and keeps what is left of it when the console is where the steps
/// left it.
fn stopped(ui: &AppWindow, tree: &Node, applying: &Applying, end: Option<End>, now: Arrangement) {
    let (total, states) = (applying.route.steps.len(), &applying.route.states);
    let names = crate::channel_names::of(ui).get();
    let layout = Layout::of(tree);
    let say_source = |id: i64| titles(&names, tree, &layout, id).0;
    let mut draft = Draft::new(now);
    let (report, toast) = match end {
        Some(End::After(done)) => {
            record(ui, applying, done);
            let (first, reached, wanted) = (&states[0], &states[done], &states[total]);
            let made = change_lines(first, reached, &say_source).join("; ");
            let left = change_lines(reached, wanted, &say_source).join("; ");
            draft.set(wanted.clone());
            let mut report = how_far(applying, done);
            if !made.is_empty() {
                report = format!("{report}\n{}", tr!("Done: {lines}", lines = made));
            }
            report = format!("{report}\n{}", tr!("Not done: {lines}", lines = left));
            (report, tr!("The arrangement stopped half way. Nothing more was written."))
        }
        Some(End::Elsewhere) => {
            (astray(applying, end), tr!("The console does not have the arrangement you asked for."))
        }
        None => {
            if lock(&applying.progress).sent >= total {
                record(ui, applying, total);
            }
            (astray(applying, end), tr!("The console did not confirm the arrangement."))
        }
    };
    with_mut(ui, |s| {
        s.arrange.draft = Some(draft);
        s.arrange.report = report;
        s.arrange.notice.clear();
    });
    say(ui, ToastKind::Warning, toast);
    rerender(ui);
    show(ui);
}

/// Applies the draft, after saying so when a source would be heard as soon as it arrives. The answer
/// counts for what was told: what changed since is told in its turn.
fn apply_or_ask(ui: &AppWindow, edit: &Editor, answered: bool) {
    let (Some(tree), Some(draft)) = (last_tree(ui), with(ui, |s| s.arrange.draft.clone())) else { return };
    let heard = heard(ui, &tree, draft.base(), draft.now());
    if accepted(ui, &heard, answered) {
        return start(ui, edit, draft.base(), draft.now(), heard, Origin::Draft);
    }
    let page = ui.global::<ArrangePage>();
    page.set_confirm_text(question(ui, &tree, draft.now(), &heard, answered).into());
    page.set_confirm(true);
}

/// What a change of source from the Channels page leads to: the arrangement before and after, the name
/// of its step in the history, and what to tell when it moved a source from another channel. The
/// text of a refusal when it cannot be made.
fn shape(ui: &AppWindow, tree: &Node, pending: Pending) -> Result<(Choice, String, Option<String>), String> {
    match pending {
        Pending::Source { channel, source } => {
            let choice = arrange::choose(tree, channel, source).map_err(|fault| fault.to_string())?;
            let names = crate::channel_names::of(ui).get();
            let layout = Layout::of(tree);
            let say_source = |id: i64| titles(&names, tree, &layout, id).0;
            let held = source.and_then(|id| choice.from.holder(id)).filter(|from| *from != channel);
            let said = match (source, held, &choice.done) {
                (Some(id), Some(from), Done::Moved) => Some(tr!(
                    "{source} moved here from channel {channel}.",
                    source = say_source(id),
                    channel = choice.from.label(from)
                )),
                (Some(id), Some(_), Done::Swapped) => choice.from.get(channel).map(|other| {
                    tr!(
                        "{source} and {other} changed places.",
                        source = say_source(id),
                        other = say_source(other)
                    )
                }),
                _ => None,
            };
            let label = tr!("source of channel {channel}", channel = name_of(ui, channel));
            Ok((choice, label, said))
        }
        Pending::Pair { channel } => {
            let writes =
                match (inputs::unpair_channels_writes(tree, channel), inputs::pair_offer(tree, channel)) {
                    (Some(writes), _) => writes,
                    (None, Some(offer)) => {
                        inputs::pair_channels_writes(tree, channel, offer.pair).unwrap_or_default()
                    }
                    (None, None) => Vec::new(),
                };
            let label = tr!("stereo pair on channel {channel}", channel = name_of(ui, channel));
            Ok((arrange::following(tree, &writes), label, Some(tr!("Inputs linked or split"))))
        }
    }
}

/// Makes a change of source asked for on the Channels page, the way an arrangement is made: the same
/// plan, the same question when something would be heard at once, the same steps one at a time. A
/// source that is on another channel leaves it or changes places with the one that was here. With
/// `answered`, the person was asked and accepted; what is computed again decides what is asked next.
pub(super) fn make(ui: &AppWindow, edit: &Editor, pending: Pending, answered: bool) {
    let Some(tree) = last_tree(ui) else { return };
    if with(ui, |s| s.arrange.applying.is_some()) {
        return rerender(ui);
    }
    let (choice, label, said) = match shape(ui, &tree, pending) {
        Ok(shaped) => shaped,
        Err(why) => {
            say(ui, ToastKind::Warning, why);
            return rerender(ui);
        }
    };
    if choice.from == choice.to {
        return rerender(ui);
    }
    if let Err(fault) = arrange::plan(&tree, &choice.from, &choice.to) {
        say(ui, ToastKind::Warning, fault.to_string());
        return rerender(ui);
    }
    let heard = heard(ui, &tree, &choice.from, &choice.to);
    if !accepted(ui, &heard, answered) {
        with_mut(ui, |s| s.arrange.pending = Some(pending));
        ask_source(ui, &question(ui, &tree, &choice.to, &heard, answered));
        return rerender(ui);
    }
    start(ui, edit, &choice.from, &choice.to, heard, Origin::Choice { label, said });
    rerender(ui);
}

/// The person accepted the question about a change of source.
pub(super) fn confirm(ui: &AppWindow, edit: &Editor) {
    if let Some(pending) = with_mut(ui, |s| s.arrange.pending.take()) {
        make(ui, edit, pending, true);
    }
}

/// Forgets a step of the history that cannot be made any more, and says why.
fn give_up(ui: &AppWindow, undo: bool, why: String) {
    let history = with(ui, |s| s.history.clone());
    if let Ok(mut history) = history.lock() {
        history.discard(undo);
    }
    say(ui, ToastKind::Warning, why);
    rerender(ui);
}

/// Leaves a step of the history alone, because the faders are not as it left them.
pub(super) fn left_alone(ui: &AppWindow, undo: bool) {
    give_up(ui, undo, not_as_left());
}

fn not_as_left() -> String {
    tr!("The faders are no longer arranged as this step left them, so nothing was changed.")
}

/// Takes an arrangement of the faders back, or makes it again, when that is the next step of the
/// history: planned from the console as it is now, with the same question as any arrangement. False when
/// the step is another one.
pub(super) fn retrace(ui: &AppWindow, edit: &Editor, undo: bool, answered: bool) -> bool {
    let history = with(ui, |s| s.history.clone());
    let next = history.lock().ok().and_then(|h| h.faders(undo).map(|(a, b)| (a.clone(), b.clone())));
    let (Some((left, goal)), Some(tree)) = (next, last_tree(ui)) else { return false };
    if with(ui, |s| s.arrange.applying.is_some()) {
        return true;
    }
    let now = Arrangement::of(&tree);
    if now != left {
        if undo {
            with_mut(ui, |s| {
                s.arrange.former = Some(Former { console: identity(&tree), arrangement: goal });
            });
            give_up(ui, undo, format!("{} {}", not_as_left(), way_back()));
        } else {
            left_alone(ui, undo);
        }
        return true;
    }
    if let Err(fault) = arrange::plan(&tree, &now, &goal) {
        give_up(ui, undo, fault.to_string());
        return true;
    }
    let heard = heard(ui, &tree, &now, &goal);
    if !accepted(ui, &heard, answered) {
        ask_step(ui, undo, &question(ui, &tree, &goal, &heard, answered));
        return true;
    }
    let step = history.lock().ok().and_then(|mut h| if undo { h.undo() } else { h.redo() });
    let Some((_, label)) = step else { return true };
    start(ui, edit, &now, &goal, heard, Origin::History { undo, label });
    rerender(ui);
    true
}

/// Brings an arrangement that was kept, the factory one or the former one, into the draft.
fn bring(ui: &AppWindow, tree: &Node, fitted: Fitted) {
    let mut left: Vec<String> = Vec::new();
    if !fitted.left_out.is_empty() {
        left.push(trn!(
            "{n} source of the arrangement is not on this console and is left out.",
            "{n} sources of the arrangement are not on this console and are left out.",
            fitted.left_out.len()
        ));
    }
    if !fitted.without_fader.is_empty() {
        let names = crate::channel_names::of(ui).get();
        let layout = Layout::of(tree);
        let sources: Vec<String> =
            fitted.without_fader.iter().map(|id| titles(&names, tree, &layout, *id).0).collect();
        left.push(tr!(
            "Left where it is, on a channel of the console that has no fader: {sources}.",
            sources = sources.join(", ")
        ));
    }
    with_mut(ui, |s| {
        if let Some(draft) = s.arrange.draft.as_mut() {
            draft.set(fitted.arrangement);
        }
        s.arrange.message.clear();
        s.arrange.notice = left.join(" ");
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
            apply_or_ask(&ui, &e, false);
        }
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_apply_confirmed(move || {
        if let Some(ui) = w.upgrade() {
            apply_or_ask(&ui, &e, true);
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
        bring(&ui, &tree, arrange::fit(&tree, &base, &wanted));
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

    let w = weak.clone();
    page.on_factory_applied(move || {
        let Some(ui) = w.upgrade() else { return };
        let (Some(tree), Some(base)) =
            (last_tree(&ui), with(&ui, |s| s.arrange.draft.as_ref().map(|d| d.base().clone())))
        else {
            return;
        };
        if let Some(fitted) = arrange::as_new(&tree, &base) {
            bring(&ui, &tree, fitted);
        }
    });

    let w = weak;
    page.on_former_applied(move || {
        let Some(ui) = w.upgrade() else { return };
        let (Some(tree), Some(base)) =
            (last_tree(&ui), with(&ui, |s| s.arrange.draft.as_ref().map(|d| d.base().clone())))
        else {
            return;
        };
        if let Some(former) = former(&ui, &tree) {
            let wanted: Vec<Option<i64>> = (0..former.len()).map(|f| former.get(f)).collect();
            bring(&ui, &tree, arrange::fit(&tree, &base, &wanted));
        }
    });
}

/// What the pictures show besides the page with a change pending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    Page,
    /// The saved arrangements.
    Layouts,
    /// The question asked before sources that are heard at once.
    Question,
}

/// For the pictures: opens the page with a change pending.
pub fn demo(ui: &AppWindow, shown: Demo) {
    demo_later(ui.as_weak(), shown, 12);
}

fn demo_later(weak: WeakWindow, shown: Demo, tries: u32) {
    let Some(ui) = weak.upgrade() else { return };
    let Some(tree) = last_tree(&ui) else {
        if tries > 0 {
            Timer::single_shot(Duration::from_millis(300), move || demo_later(weak, shown, tries - 1));
        }
        return;
    };
    open(&ui, &tree);
    with_mut(&ui, |s| {
        if let Some(draft) = s.arrange.draft.as_mut() {
            for pick in [Pick::Fader(4), Pick::Fader(6), Pick::Fader(5), Pick::Free] {
                draft.press(pick);
            }
            if shown == Demo::Question {
                draft.press(Pick::Fader(0));
                draft.press(Pick::Fader(1));
            }
        }
    });
    if shown == Demo::Layouts {
        let ids = Arrangement::of(&tree).ids();
        let reversed: Vec<i64> = ids.iter().rev().copied().collect();
        let _ = kept(&ui, |l| l.save("Stream night", reversed).and_then(|_| l.save("Two guests", ids)));
        ui.global::<ArrangePage>().set_layouts_open(true);
    }
    show(&ui);
    if let Some(editor) = with(&ui, |s| s.editor.clone()).filter(|_| shown == Demo::Question) {
        apply_or_ask(&ui, &editor, false);
    }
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
        let heard = arrange::heard(&tree, &Places::default(), &base, &now);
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
    fn each_reason_to_be_heard_is_told_and_a_microphone_is_never_forgotten() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let layout = Layout::of(&tree);
        let names = ChannelNames::default();
        let say_source = |id: i64| titles(&names, &tree, &layout, id).0;
        let of = |cause: Cause, source: i64| Heard { fader: 5, source, microphone: source < 4, cause };
        let lines = |heard: &[Heard]| heard_lines(&base, heard, &say_source);
        let unknown = lines(&[of(Cause::Unknown, 3)]);
        assert_eq!(unknown.len(), 2);
        assert!(unknown[0].contains("does not tell whether fader 6 is up"), "{}", unknown[0]);
        assert!(unknown[1].contains("feed back"));
        let listened = lines(&[of(Cause::Listened, 12)]);
        assert_eq!(listened.len(), 1);
        assert!(listened[0].contains("Channel 6 is in listen mode"), "{}", listened[0]);
        let own = lines(&[of(Cause::OwnLevel(vec![0, 5]), 12)]);
        assert!(own[0].contains("Headphones 1, Recording"), "{}", own[0]);
        let warning = warning_text(&[of(Cause::Unknown, 3), of(Cause::Listened, 3), of(Cause::Up, 12)]);
        assert!(warning.contains("2 sources may be heard") && warning.contains("feed back"), "{warning}");
    }

    fn route(tree: &Node, from: &Arrangement, to: &Arrangement, accepted: Vec<Heard>) -> Route {
        let steps = arrange::plan(tree, from, to).expect("plan");
        let mut states = vec![from.clone()];
        for k in 0..steps.len() {
            states.push(from.after(&steps[..=k]));
        }
        Route { steps, states, places: Places::default(), accepted }
    }

    #[test]
    fn the_steps_stop_at_the_first_one_that_does_not_find_the_console_as_expected() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.swap(4, 6).expect("swap");
        let heard = arrange::heard(&tree, &Places::default(), &base, &now);
        let route = route(&tree, &base, &now, heard);
        assert_eq!(route.steps.len(), 3);
        let progress = Mutex::new(Progress::default());
        let first = step_changes(&tree, 0, &route, &progress);
        assert_eq!(first.len(), 1);
        assert_eq!(lock(&progress).sent, 1);
        let skipped = step_changes(&tree, 2, &route, &progress);
        assert!(skipped.is_empty(), "the console is not where the plan expects it before step 3");
        assert!(lock(&progress).halted);
        assert!(!lock(&progress).unforeseen);
        assert!(step_changes(&tree, 1, &route, &progress).is_empty(), "nothing after a stop");
    }

    #[test]
    fn a_step_that_would_be_heard_without_a_word_is_not_written() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.place(3, 0).expect("place");
        let silent = route(&tree, &base, &now, Vec::new());
        let progress = Mutex::new(Progress::default());
        assert!(step_changes(&tree, 0, &silent, &progress).is_empty(), "fader 1 is up and nobody was told");
        assert!(lock(&progress).halted);
        assert!(lock(&progress).unforeseen);
        let heard = arrange::heard(&tree, &Places::default(), &base, &now);
        let told = route(&tree, &base, &now, heard);
        let progress = Mutex::new(Progress::default());
        assert_eq!(step_changes(&tree, 0, &told, &progress).len(), 1);
    }

    #[test]
    fn the_end_says_how_far_the_console_went() {
        let tree = tree();
        let base = Arrangement::of(&tree);
        let mut now = base.clone();
        now.free(0).expect("free");
        let states = vec![base.clone(), now.clone()];
        let progress = Mutex::new(Progress::default());
        finish(Some(&tree), &states, &progress);
        assert_eq!(lock(&progress).ended, Some((End::After(0), base.clone())));
        assert!(lock(&progress).halted, "nothing is written after the last check");
        let other = vec![now];
        finish(Some(&tree), &other, &progress);
        assert_eq!(lock(&progress).ended, Some((End::Elsewhere, base)));
        let silent = Mutex::new(Progress::default());
        finish(None, &other, &silent);
        assert!(lock(&silent).unanswered && lock(&silent).halted);
        assert_eq!(lock(&silent).ended, None, "a console that does not answer confirms nothing");
    }

    #[test]
    fn a_source_chosen_for_a_channel_asks_only_when_something_can_be_heard() {
        let tree = tree();
        let freed = arrange::choose(&tree, 3, None).expect("choice");
        assert!(arrange::heard(&tree, &Places::default(), &freed.from, &freed.to).is_empty());
        let other = freed.from.get(3).expect("source");
        let swapped = arrange::choose(&tree, 0, Some(other)).expect("choice");
        let heard = arrange::heard(&tree, &Places::default(), &swapped.from, &swapped.to);
        assert!(!heard.is_empty(), "fader 1 is up");
        let names = ChannelNames::default();
        let layout = Layout::of(&tree);
        let say_source = |id: i64| titles(&names, &tree, &layout, id).0;
        let lines = heard_lines(&swapped.to, &heard, &say_source);
        assert!(lines[0].contains(&say_source(other)), "{}", lines[0]);
        let route = route(&tree, &swapped.from, &swapped.to, heard);
        assert!(route.states.iter().all(|state| state.check().is_ok()), "never a source on two channels");
        assert_eq!(route.states.last(), Some(&swapped.to));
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
