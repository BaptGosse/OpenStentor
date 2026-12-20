use openstentor_i18n::{tr, trn};
use std::mem::discriminant;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use openstentor_device::channel_names::ChannelNames;
use openstentor_device::codes::{Certainty, Coded};
use openstentor_device::controls;
use openstentor_device::guard::{Danger, Plan};
use openstentor_device::inputs::{self, NO_SOURCE};
use openstentor_device::layout::Layout;
use openstentor_device::level;
use openstentor_device::mix_profiles::{Heard, MixProfile, Preview};
use openstentor_device::mixes::{
    self, CellState, HeadphoneType, MixEdit, MultitrackMode, OutputKind, OutputMemo, OutputMode,
    OutputSwitch, RecordingMultitrack,
};
use openstentor_device::pads;
use openstentor_device::processing;
use openstentor_device::signal::{self, Cause, Fix, Reading};
use openstentor_protocol::{Change, Node};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::mix_profiles::Profiles;
use crate::pages::{Editor, Gesture, GuardedEdit, GuardedEditor, ToastOwner, channels, mixes_strips};
use crate::prefs::{self, Preferences};
use crate::window::{At, WeakWindow};
use crate::{
    AppWindow, MixCellView, MixChangeRow, MixCheck, MixCursor, MixHeadphone, MixHearer, MixInfoRow,
    MixOutput, MixOutputColumn, MixPreset, MixProfileRow, MixSourceItem, MixSourceRow, MixStrip, MixesPage,
    ToastKind, Ui,
};

const NEUTRAL: u32 = 0xff6e_6e6e;
const UNDO_DEPTH: usize = 20;
const TAB_CHECK: i32 = 2;
/// Time the console has to carry out the last requests of an edit once they are sent.
const ANSWER: Duration = Duration::from_secs(1);
/// `listen-kind`: the output shown is a pair of headphones, or the speakers.
const LISTEN_HEADPHONES: i32 = 1;
const LISTEN_SPEAKERS: i32 = 2;

#[derive(Clone, Debug, PartialEq)]
struct UndoEntry {
    label: String,
    /// The outputs before the edit.
    memos: Vec<OutputMemo>,
    /// The outputs as the edit left them. The step is only taken back while they are still so.
    left: Vec<OutputMemo>,
    /// Strips whose listen mode the step turned off; undoing it turns it on again.
    listen: Vec<usize>,
    /// A message is owed for it, once the console has it (see [`UndoEntry::news`]).
    tells: bool,
}

impl UndoEntry {
    /// `outputs` before and after `changes` are carried out on `tree`.
    fn of(label: String, tree: &Node, outputs: &[usize], changes: &[Change]) -> UndoEntry {
        let after = mixes::carried_out(tree, changes);
        let memos = |t: &Node| outputs.iter().filter_map(|o| mixes::output_memo(t, *o)).collect();
        UndoEntry { label, memos: memos(tree), left: memos(&after), listen: Vec::new(), tells: false }
    }

    /// The step that turns the listen mode of `strips` off.
    fn listening_off(label: String, strips: Vec<usize>) -> UndoEntry {
        UndoEntry { label, memos: Vec::new(), left: Vec::new(), listen: strips, tells: true }
    }

    /// The output plays its own choice of sources since the step.
    fn gives_own_choice(&self) -> bool {
        let modes = |memos: &[OutputMemo]| memos.first().and_then(|memo| memo.mode);
        modes(&self.left) == Some(OutputMode::Custom) && modes(&self.memos) != Some(OutputMode::Custom)
    }

    /// The message owed for the step, when `tree` shows that the console has it.
    fn news(&self, tree: &Node) -> Option<String> {
        if !self.tells {
            return None;
        }
        if let Some(left) = self.left.first() {
            let output = OutputKind::from_index(left.output).plain_name();
            return (mixes::output_mode(tree, left.output) == left.mode).then(|| {
                tr!(
                    "{output} now has its own mix. The other sources still follow the console. Undo brings it back.",
                    output = output
                )
            });
        }
        let listening = controls::listened(tree);
        (!self.listen.iter().any(|s| listening.contains(s))).then(|| {
            trn!(
                "Listening is off for {n} channel. Undo brings it back.",
                "Listening is off for {n} channels. Undo brings it back.",
                self.listen.len()
            )
        })
    }

    fn still_there(&self, tree: &Node) -> bool {
        let listening = controls::listened(tree);
        self.left.iter().all(|memo| memo.holds(tree)) && self.listen.iter().all(|s| !listening.contains(s))
    }

    /// The writes that put everything back as it was before the step.
    fn restore(&self, tree: &Node) -> MixEdit {
        let mut edit = MixEdit::default();
        for memo in &self.memos {
            let part = mixes::restore_edit(tree, memo);
            edit.changes.extend(part.changes);
            edit.cell_levels |= part.cell_levels;
        }
        edit.changes.extend(controls::listen_writes(tree, &self.listen, true));
        edit
    }

    /// Whether taking the step back makes someone hear themselves.
    fn starts_echo(&self, tree: &Node) -> bool {
        let after = mixes::carried_out(tree, &self.restore(tree).changes);
        self.memos.iter().any(|memo| mixes::starts_echo(tree, &after, memo.output).is_some())
    }

    /// The sources that the step changes: those that are on `tree` as it leaves them, then the others.
    fn done_and_not(&self, tree: &Node) -> (Vec<i64>, Vec<i64>) {
        let (mut done, mut not) = (Vec::new(), Vec::new());
        for (before, left) in self.memos.iter().zip(&self.left) {
            let Some(now) = mixes::output_memo(tree, left.output) else { continue };
            for ((was, wanted), is) in before.cells.iter().zip(&left.cells).zip(&now.cells) {
                if was.holds(wanted) {
                    continue;
                }
                if wanted.holds(is) { done.push(is.source) } else { not.push(is.source) }
            }
        }
        (done, not)
    }

    fn same_step(&self, other: &UndoEntry) -> bool {
        self.label == other.label && self.memos == other.memos && self.listen == other.listen
    }
}

type Undo = Arc<Mutex<Vec<UndoEntry>>>;

/// Turns the state of the console into a group of writes.
type Build = Arc<dyn Fn(&Node) -> Option<MixEdit> + Send + Sync>;

/// A group of writes on one output.
#[derive(Clone)]
struct Step {
    /// The name of its undo.
    label: String,
    output: usize,
    build: Build,
    gesture: Option<Gesture>,
    /// What it writes can be put back.
    undoable: bool,
    /// Its purpose is to play on the output the source that comes from it.
    echo: bool,
    /// Says that the output has its own choice of sources, when the step gives it one.
    tells: bool,
}

impl Step {
    fn new(
        label: String,
        output: usize,
        build: impl Fn(&Node) -> Option<MixEdit> + Send + Sync + 'static,
    ) -> Step {
        let build: Build = Arc::new(build);
        Step { label, output, build, gesture: None, undoable: true, echo: false, tells: false }
    }

    /// Whether `changes` make whoever is at the output hear themselves. A level that is dragged does
    /// not count while its source is on there.
    fn starts_echo(&self, tree: &Node, changes: &[Change]) -> bool {
        let Some(own) = OutputKind::from_index(self.output).echo_source() else { return false };
        let dragged = self.gesture.is_some() && mixes::source_on(tree, own, self.output);
        let starts = || mixes::starts_echo(tree, &mixes::carried_out(tree, changes), self.output).is_some();
        self.echo || (!dragged && starts())
    }
}

/// The step that was not sent because whoever is at its output would hear themselves: the person is
/// asked first.
type Waiting = Arc<Mutex<Option<Step>>>;

/// What a question with a list of sources is about.
enum Asked {
    /// Bringing a profile back on an output.
    Profile(MixProfile, usize),
    /// Undoing a step whose outputs were changed since, or that makes someone hear themselves again.
    Undo(UndoEntry),
}

impl Asked {
    /// What it would change on `tree`.
    fn previews(&self, tree: &Node) -> Vec<Preview> {
        match self {
            Asked::Profile(profile, output) => profile.preview(tree, *output).into_iter().collect(),
            Asked::Undo(entry) => entry
                .memos
                .iter()
                .map(|memo| Preview::of(tree, memo.output, &mixes::restore_edit(tree, memo).changes))
                .collect(),
        }
    }
}

/// What the connection thread says of a profile that is being written.
#[derive(Default)]
struct Told {
    /// The step of the undo, once the writes are known.
    step: Option<UndoEntry>,
    /// Nothing was written: it would have changed something else than what was accepted.
    changed: bool,
    /// Nothing more will be sent.
    over: bool,
}

/// Says that nothing more will be sent, when the edit that holds it is carried out or thrown away.
struct Over(Arc<Mutex<Told>>);

impl Drop for Over {
    fn drop(&mut self) {
        if let Ok(mut told) = self.0.lock() {
            told.over = true;
        }
    }
}

/// How long to wait before telling that a profile got to the console in part only.
#[derive(Clone, Copy, PartialEq)]
enum Wait {
    Writing,
    /// Everything is sent, the console is given the time to carry it out.
    Answer,
    Over,
}

/// The profile that is being written to the console.
struct Bringing {
    profile: MixProfile,
    output: usize,
    told: Arc<Mutex<Told>>,
    wait: Wait,
    turn: u32,
}

/// What is sent once the question is accepted.
enum Pending {
    Writes { changes: Vec<Change>, dangers: Vec<Danger> },
    Step(Step),
}

#[derive(Default)]
struct State {
    tree: Option<Rc<Node>>,
    undo: Undo,
    waiting: Waiting,
    pending: Option<Pending>,
    check_sources: Vec<i64>,
    check_outputs: Vec<usize>,
    column_outputs: Vec<usize>,
    /// What waits for an answer, and what the question says it would change.
    asked: Option<(Asked, Vec<Preview>)>,
    bringing: Option<Bringing>,
    /// Number of profiles brought back, to tell them apart.
    turn: u32,
}

/// The mixes kept under a name for this console, read from its folder the first time.
#[derive(Default)]
struct Kept {
    profiles: Profiles,
    loaded: bool,
    message: String,
}

fn with_kept<R>(at: &impl At, f: impl FnOnce(&mut Kept) -> R) -> R {
    let kept = at.state::<Kept>();
    let mut kept = kept.borrow_mut();
    if !kept.loaded {
        kept.loaded = true;
        if let Some(home) = at.session().home() {
            kept.profiles = Profiles::in_folder(&home.config);
        }
    }
    f(&mut kept)
}

fn color(argb: u32) -> Color {
    Color::from_argb_u8((argb >> 24) as u8, (argb >> 16) as u8, (argb >> 8) as u8, argb as u8)
}

fn on_off(v: Option<bool>) -> String {
    match v {
        Some(true) => tr!("on"),
        Some(false) => tr!("off"),
        None => "–".into(),
    }
}

fn percent(v: f64) -> String {
    format!("{}%", (v * 100.0).round())
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

/// Updates a model in place when its length is unchanged, so that the controls built from it
/// keep their focus and their drag; returns a new model otherwise.
fn update<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    if let Some(m) = current.as_any().downcast_ref::<VecModel<T>>()
        && m.row_count() == rows.len()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if m.row_data(i).as_ref() != Some(&row) {
                m.set_row_data(i, row);
            }
        }
        return None;
    }
    Some(model(rows))
}

fn texts(items: Vec<String>) -> Vec<SharedString> {
    items.into_iter().map(SharedString::from).collect()
}

fn mode_index(mode: Option<OutputMode>) -> i32 {
    match mode {
        Some(OutputMode::MainMix) => 0,
        Some(OutputMode::MixMinus) => 1,
        Some(OutputMode::Custom) => 2,
        _ => -1,
    }
}

fn mode_word(mode: Option<OutputMode>) -> String {
    match mode {
        Some(OutputMode::MainMix) => tr!("all"),
        Some(OutputMode::MixMinus) => tr!("no echo"),
        Some(OutputMode::Custom) => tr!("own"),
        _ => tr!("?"),
    }
}

fn mode_phrase(mode: Option<OutputMode>) -> String {
    match mode {
        Some(OutputMode::MainMix) => tr!("everything"),
        Some(OutputMode::MixMinus) => tr!("everything except itself"),
        Some(OutputMode::Custom) => tr!("its own choice"),
        _ => tr!("not reported"),
    }
}

fn state_index(state: CellState) -> i32 {
    match state {
        CellState::Linked => 0,
        CellState::Unlinked => 1,
        CellState::Disabled => 2,
    }
}

fn strip_label(layout: &Layout, index: usize) -> String {
    if layout.is_virtual(index) {
        format!("V{}", index - layout.physical_faders + 1)
    } else {
        (index + 1).to_string()
    }
}

fn colour_of(tree: &Node, source: i64) -> u32 {
    inputs::input(tree, source).and_then(|i| i.colour).unwrap_or(NEUTRAL)
}

/// Sources of the faders in the console's order, then, on request, every other source. Also the
/// number of sources that are not on a fader.
fn ordered_sources(reading: &Reading, show_all: bool) -> (Vec<i64>, usize) {
    let mut listed: Vec<i64> = Vec::new();
    for strip in reading.strips() {
        if let Some(source) = strip.source.filter(|s| *s != NO_SOURCE)
            && !listed.contains(&source)
            && reading.cell(source, 0).is_some()
        {
            listed.push(source);
        }
    }
    let others: Vec<i64> = reading.sources().filter(|s| !listed.contains(s)).collect();
    let hidden = others.len();
    if show_all || listed.is_empty() {
        listed.extend(others);
    }
    (listed, hidden)
}

struct RowFacts {
    on: bool,
    heard: bool,
    state: i32,
    level: f32,
    level_text: String,
    sub: String,
}

fn facts(reading: &Reading, source: i64, output: usize, with_fader: bool) -> RowFacts {
    let sig = reading.check(source, output);
    let cell = reading.cell(source, output);
    let custom = reading.mode(output) == Some(OutputMode::Custom);
    let off = matches!(sig.cause, Some(Cause::OffHere | Cause::LeftOutAgainstEcho));
    let state = match (cell, custom, off) {
        (_, _, true) => 2,
        (Some(c), true, _) => state_index(c.state),
        _ => 0,
    };
    let level = match (sig.level_db, cell) {
        (_, Some(c)) if custom => c.position(),
        (Some(db), _) => level::db_to_position(db) as f32,
        (None, Some(c)) => c.position(),
        _ => 0.0,
    };
    let level_text = match (sig.heard, sig.level_db) {
        (true, Some(db)) => level::format_db(db),
        _ if off => tr!("off"),
        _ => "–".to_owned(),
    };
    let sub = if off {
        match sig.cause {
            Some(Cause::LeftOutAgainstEcho) => tr!("Left out to avoid echo"),
            _ => tr!("Left out"),
        }
    } else if !sig.heard {
        sig.cause.map_or_else(|| tr!("Silent"), Cause::short)
    } else if custom {
        if state == 1 { tr!("Own level") } else { tr!("Follows the fader") }
    } else if with_fader {
        reading
            .strips_of(source)
            .next()
            .map_or_else(|| tr!("Not on a fader"), |s| signal::fader_name(reading.layout(), s.index))
    } else {
        String::new()
    };
    RowFacts { on: !off, heard: sig.heard, state, level, level_text, sub }
}

struct Selection {
    output: i32,
    source: i32,
    check_source: i32,
    check_output: i32,
    show_all: bool,
    cursor_row: i32,
    cursor_col: i32,
}

impl Selection {
    fn read(g: &MixesPage<'_>) -> Selection {
        Selection {
            output: g.get_selected_output(),
            source: g.get_selected_source(),
            check_source: g.get_check_source(),
            check_output: g.get_check_output(),
            show_all: g.get_show_all_sources(),
            cursor_row: g.get_cursor_row(),
            cursor_col: g.get_cursor_col(),
        }
    }
}

struct RowData {
    source: i32,
    name: SharedString,
    detail: SharedString,
    colour: Color,
    cells: Vec<MixCellView>,
}

fn push_rows(g: &MixesPage<'_>, rows: Vec<RowData>) {
    let current = g.get_rows();
    let same_shape = current.row_count() == rows.len()
        && rows.iter().enumerate().all(|(i, r)| {
            current.row_data(i).is_some_and(|c| c.source == r.source && c.cells.row_count() == r.cells.len())
        });
    if !same_shape {
        g.set_rows(model(
            rows.into_iter()
                .map(|r| MixSourceRow {
                    source: r.source,
                    name: r.name,
                    detail: r.detail,
                    colour: r.colour,
                    cells: model(r.cells),
                })
                .collect(),
        ));
        return;
    }
    for (i, row) in rows.into_iter().enumerate() {
        let Some(shown) = current.row_data(i) else { continue };
        let fresh = update(shown.cells.clone(), row.cells);
        let head = shown.name != row.name || shown.detail != row.detail || shown.colour != row.colour;
        if fresh.is_some() || head {
            current.set_row_data(
                i,
                MixSourceRow {
                    source: row.source,
                    name: row.name,
                    detail: row.detail,
                    colour: row.colour,
                    cells: fresh.unwrap_or(shown.cells),
                },
            );
        }
    }
}

fn render(ui: &AppWindow) {
    let Some(tree) = tree_now(ui) else { return };
    let tree: &Node = &tree;
    let g = ui.global::<MixesPage>();
    let sel = Selection::read(&g);
    g.set_has_data(true);

    let reading = Reading::new(tree).with_names(&crate::channel_names::of(ui).get());
    let layout = Layout::of(tree);
    let m = mixes::read(tree);
    let outputs = mixes::available_outputs(&layout);
    g.set_has_matrix(!outputs.is_empty());
    g.set_headphone_outputs(outputs.iter().filter(|o| o.index < 4).count() as i32);
    g.set_caller_outputs(outputs.iter().filter(|o| (10..13).contains(&o.index)).count() as i32);
    g.set_has_emergency_mute(m.emergency_mute.is_some());
    g.set_emergency_mute(m.emergency_mute == Some(true));

    let (listed, hidden) = ordered_sources(&reading, sel.show_all);
    let faders: Vec<i64> = ordered_sources(&reading, false).0;
    g.set_hidden_sources(hidden as i32);

    let selected_output = outputs
        .iter()
        .find(|o| i32::try_from(o.index) == Ok(sel.output))
        .or_else(|| outputs.first())
        .copied();
    let selected_source =
        listed.iter().copied().find(|s| i64::from(sel.source) == *s).or_else(|| listed.first().copied());
    if let Some(o) = selected_output {
        g.set_selected_output(o.index as i32);
    }
    if let Some(s) = selected_source {
        g.set_selected_source(s as i32);
    }

    let headphone_colour = |index: usize| -> u32 {
        m.headphones.get(index).and_then(|h| h.colour).filter(|_| index < 4).unwrap_or(NEUTRAL)
    };
    let output_view = |info: &mixes::OutputInfo| -> MixOutput {
        let signals: Vec<signal::Signal> = faders.iter().map(|s| reading.check(*s, info.index)).collect();
        let count = signals.iter().filter(|s| s.heard).count();
        let status = if signals.is_empty() {
            "–".to_owned()
        } else if count == 0 {
            let first = signals.first().and_then(|s| s.cause);
            if signals.iter().all(|s| s.cause == first) {
                first.map_or_else(|| tr!("Silent"), Cause::short)
            } else {
                tr!("Nothing heard")
            }
        } else {
            tr!("{count} of {total}", count = count, total = signals.len())
        };
        MixOutput {
            index: info.index as i32,
            name: info.kind.plain_name().into(),
            purpose: info.kind.purpose().into(),
            key_name: info.kind.key_name().into(),
            device: info.name.into(),
            colour: color(headphone_colour(info.index)),
            status: status.into(),
            mode: mode_index(reading.mode(info.index)),
            certain: info.certainty.is_established(),
            mix_minus: info.kind.supports_mix_minus(),
        }
    };
    let output_views: Vec<MixOutput> = outputs.iter().map(output_view).collect();
    if let Some(v) = update(g.get_outputs(), output_views) {
        g.set_outputs(v);
    }
    let current = selected_output.map(|o| output_view(&o)).unwrap_or_default();
    let echo = selected_output
        .and_then(|o| o.kind.echo_source())
        .map(|s| reading.source_name(s))
        .unwrap_or_default();
    g.set_current(current);
    g.set_echo_name(echo.into());

    let label_of = |s: i64| -> SharedString {
        reading.strips_of(s).next().map(|st| strip_label(&layout, st.index)).unwrap_or_default().into()
    };
    let strips: Vec<MixStrip> = match selected_output {
        Some(o) => listed
            .iter()
            .map(|s| {
                let f = facts(&reading, *s, o.index, true);
                MixStrip {
                    source: *s as i32,
                    label: label_of(*s),
                    name: reading.source_name(*s).into(),
                    colour: color(colour_of(tree, *s)),
                    heard: f.heard,
                    on: f.on,
                    level: f.level,
                    level_text: f.level_text.into(),
                    fader: mixes_strips::fader_position(&reading, *s, o.index, f.level),
                    state: f.state,
                    sub: f.sub.into(),
                }
            })
            .collect(),
        None => Vec::new(),
    };
    if let Some(v) = update(g.get_strips(), strips) {
        g.set_strips(v);
    }

    let source_items: Vec<MixSourceItem> = listed
        .iter()
        .map(|s| {
            let heard = outputs.iter().filter(|o| reading.check(*s, o.index).heard).count();
            MixSourceItem {
                source: *s as i32,
                label: label_of(*s),
                name: reading.source_name(*s).into(),
                colour: color(colour_of(tree, *s)),
                status: tr!("{count} of {total}", count = heard, total = outputs.len()).into(),
            }
        })
        .collect();
    let current_source = selected_source
        .and_then(|s| source_items.iter().find(|i| i64::from(i.source) == s).cloned())
        .unwrap_or_default();
    if let Some(v) = update(g.get_sources(), source_items) {
        g.set_sources(v);
    }
    g.set_current_source(current_source);
    let hearers: Vec<MixHearer> = match selected_source {
        Some(s) => outputs
            .iter()
            .map(|o| {
                let f = facts(&reading, s, o.index, false);
                let mode = reading.mode(o.index);
                let sub = if f.heard || !f.on || f.sub.is_empty() {
                    tr!("Plays {mode}", mode = mode_phrase(mode))
                } else {
                    f.sub
                };
                MixHearer {
                    output: o.index as i32,
                    name: o.kind.plain_name().into(),
                    colour: color(headphone_colour(o.index)),
                    heard: f.heard,
                    on: f.on,
                    level: f.level,
                    level_text: f.level_text.into(),
                    fader: mixes_strips::fader_position(&reading, s, o.index, f.level),
                    state: f.state,
                    sub: sub.into(),
                    mode: mode_index(mode),
                }
            })
            .collect(),
        None => Vec::new(),
    };
    if let Some(v) = update(g.get_hearers(), hearers) {
        g.set_hearers(v);
    }

    let (all_sources, _) = ordered_sources(&reading, true);
    let source_names = texts(all_sources.iter().map(|s| reading.source_name(*s)).collect());
    let output_names: Vec<String> = outputs.iter().map(|o| o.kind.plain_name()).collect();
    let check_source =
        usize::try_from(sel.check_source).unwrap_or(0).min(all_sources.len().saturating_sub(1));
    let check_output = usize::try_from(sel.check_output).unwrap_or(0).min(outputs.len().saturating_sub(1));
    let kind_code = |kind: OutputKind| match kind {
        OutputKind::Headphones(_) => LISTEN_HEADPHONES,
        OutputKind::Monitor => LISTEN_SPEAKERS,
        _ => 0,
    };
    g.set_listen_count(i32::try_from(controls::listened(tree).len()).unwrap_or(0));
    g.set_listen_kind(selected_output.map_or(0, |o| kind_code(o.kind)));
    g.set_check_listen_kind(outputs.get(check_output).map_or(0, |o| kind_code(o.kind)));
    if let Some(v) = update(g.get_check_sources(), source_names) {
        g.set_check_sources(v);
    }
    if let Some(v) = update(g.get_check_outputs(), texts(output_names.clone())) {
        g.set_check_outputs(v);
    }
    if let Some(v) = update(g.get_copy_targets(), texts(output_names)) {
        g.set_copy_targets(v);
    }
    g.set_check_source(check_source as i32);
    g.set_check_output(check_output as i32);
    let check = match (all_sources.get(check_source), outputs.get(check_output)) {
        (Some(s), Some(o)) => {
            let sig = reading.check(*s, o.index);
            MixCheck {
                ok: true,
                source: *s as i32,
                output: o.index as i32,
                heard: sig.heard,
                sentence: sig.sentence.clone().into(),
                hint: sig.hint.clone().unwrap_or_default().into(),
                note: sig.note.clone().unwrap_or_default().into(),
                fix: sig.fix.as_ref().map(Fix::label).unwrap_or_default().into(),
                certain: sig.certainty.is_established(),
            }
        }
        _ => MixCheck::default(),
    };
    g.set_check(check);

    let columns: Vec<MixOutputColumn> = outputs
        .iter()
        .map(|o| {
            let mode = reading.mode(o.index);
            MixOutputColumn {
                name: o.kind.plain_name().into(),
                short: o.short.into(),
                mode: mode_index(mode),
                mode_word: mode_word(mode).into(),
                certain: o.certainty.is_established(),
            }
        })
        .collect();
    if let Some(v) = update(g.get_columns(), columns) {
        g.set_columns(v);
    }
    let rows: Vec<RowData> = listed
        .iter()
        .map(|s| RowData {
            source: *s as i32,
            name: reading.source_name(*s).into(),
            detail: reading
                .strips_of(*s)
                .next()
                .map_or_else(|| tr!("No fader"), |st| signal::fader_name(&layout, st.index))
                .into(),
            colour: color(colour_of(tree, *s)),
            cells: outputs.iter().map(|o| cell_view(&reading, *s, o.index)).collect(),
        })
        .collect();
    push_rows(&g, rows);
    g.set_cursor(cursor_view(&reading, &outputs, &listed, &sel));

    let state = ui.state::<State>();
    {
        let mut s = state.borrow_mut();
        s.check_sources = all_sources;
        s.check_outputs = outputs.iter().map(|o| o.index).collect();
        s.column_outputs = outputs.iter().map(|o| o.index).collect();
    }

    settings(&g, tree, &m, &layout, &outputs);
    render_profiles(ui, &g, &outputs, selected_output);
    let undo = state.borrow().undo.clone();
    let label = undo.lock().ok().and_then(|u| u.last().map(|e| e.label.clone()));
    g.set_can_undo(label.is_some());
    g.set_undo_label(label.unwrap_or_default().into());
}

fn render_profiles(
    ui: &AppWindow,
    g: &MixesPage<'_>,
    outputs: &[mixes::OutputInfo],
    shown: Option<mixes::OutputInfo>,
) {
    let (rows, message) = with_kept(ui, |k| {
        let rows: Vec<MixProfileRow> = k
            .profiles
            .list()
            .iter()
            .map(|p| MixProfileRow {
                name: p.name.as_str().into(),
                detail: trn!("{n} source", "{n} sources", p.cells.len()).into(),
            })
            .collect();
        (rows, k.message.clone())
    });
    if let Some(v) = update(g.get_profiles(), rows) {
        g.set_profiles(v);
    }
    g.set_profiles_message(message.into());
    let position = shown.and_then(|s| outputs.iter().position(|o| o.index == s.index));
    g.set_profile_output(position.map_or(-1, |p| p as i32));
}

/// What a change means for the whole output, before the list of its sources.
fn preview_notes(preview: &Preview, name_of: &dyn Fn(i64) -> String) -> Vec<String> {
    let output = OutputKind::from_index(preview.output).plain_name();
    let mut notes: Vec<String> = Vec::new();
    match preview.mode {
        Some(OutputMode::Custom) => {
            notes.push(tr!("{output} will play its own choice of sources.", output = output));
        }
        Some(mode) => {
            notes.push(tr!("{output}: {mode}", output = output, mode = mode_phrase(Some(mode))));
        }
        None => {}
    }
    if let Some(source) = preview.echo {
        notes.push(kept_out_note(&name_of(source), &output));
    }
    if let Some(source) = preview.itself {
        notes.push(echo_note(&name_of(source), &output));
    }
    if !preview.passing.is_empty() {
        notes.push(tr!(
            "{sources}: at the level of the fader for a moment, then at the level below.",
            sources = listed(&preview.passing, name_of)
        ));
    }
    if preview.missing > 0 {
        notes.push(trn!(
            "{n} source of the profile is not on this console and is left out.",
            "{n} sources of the profile are not on this console and are left out.",
            preview.missing
        ));
    }
    notes
}

fn kept_out_note(source: &str, output: &str) -> String {
    tr!("{source} stays off: {output} would hear itself.", source = source, output = output)
}

fn echo_note(source: &str, output: &str) -> String {
    tr!(
        "{source} is on: {output} will hear itself. Whoever speaks from there gets their own voice back.",
        source = source,
        output = output
    )
}

fn listed(sources: &[i64], name_of: &dyn Fn(i64) -> String) -> String {
    if sources.is_empty() {
        return "–".to_owned();
    }
    sources.iter().map(|s| name_of(*s)).collect::<Vec<_>>().join(", ")
}

/// Every source on a fader, and any other that changes or is heard, with its level.
fn change_rows(preview: &Preview, faders: &[i64], name_of: &dyn Fn(i64) -> String) -> Vec<MixChangeRow> {
    let level = |heard: Heard| match heard.state {
        CellState::Disabled => tr!("off"),
        _ => level::format_db(heard.db()),
    };
    preview
        .lines
        .iter()
        .filter(|l| faders.contains(&l.source) || l.changes() || l.after.level > 0.0)
        .map(|l| {
            let (now, after) = (level(l.now), level(l.after));
            let detail =
                if l.unknown { tr!("Not in the profile: stays as it is") } else { l.after.state.shown() };
            MixChangeRow {
                name: name_of(l.source).into(),
                level: if now == after { after } else { format!("{now} → {after}") }.into(),
                detail: detail.into(),
                louder: l.louder(),
            }
        })
        .collect()
}

fn cell_view(reading: &Reading, source: i64, output: usize) -> MixCellView {
    let Some(c) = reading.cell(source, output) else { return MixCellView::default() };
    let sig = reading.check(source, output);
    let custom = reading.mode(output) == Some(OutputMode::Custom);
    let cut = c.muted && c.state != CellState::Disabled;
    let text = if cut {
        tr!("cut")
    } else if c.state == CellState::Disabled {
        tr!("off")
    } else {
        level::format_db_value(c.db())
    };
    MixCellView {
        level: c.position(),
        text: text.into(),
        state: state_index(c.state),
        heard: sig.heard,
        cut,
        ignored: c.state == CellState::Unlinked && !custom,
        present: true,
    }
}

fn cursor_view(
    reading: &Reading,
    outputs: &[mixes::OutputInfo],
    listed: &[i64],
    sel: &Selection,
) -> MixCursor {
    let (Ok(row), Ok(col)) = (usize::try_from(sel.cursor_row), usize::try_from(sel.cursor_col)) else {
        return MixCursor::default();
    };
    let (Some(source), Some(output)) = (listed.get(row).copied(), outputs.get(col)) else {
        return MixCursor::default();
    };
    let Some(cell) = reading.cell(source, output.index) else { return MixCursor::default() };
    let sig = reading.check(source, output.index);
    let custom = reading.mode(output.index) == Some(OutputMode::Custom);
    let hint = if custom {
        sig.hint.clone().unwrap_or_default()
    } else {
        tr!(
            "{output} plays {mode}: give it its own choice to set a source apart.",
            output = output.kind.plain_name(),
            mode = mode_phrase(reading.mode(output.index))
        )
    };
    MixCursor {
        valid: true,
        source: source as i32,
        output: output.index as i32,
        title: tr!(
            "{source} to {output}",
            source = reading.source_name(source),
            output = output.kind.plain_name()
        )
        .into(),
        sentence: sig.sentence.clone().into(),
        hint: hint.into(),
        note: sig.note.clone().unwrap_or_default().into(),
        state: state_index(cell.state),
        level: cell.position(),
        custom,
        heard: sig.heard,
        fix: sig.fix.as_ref().map(Fix::label).unwrap_or_default().into(),
    }
}

fn multitrack_note(mode: Option<MultitrackMode>) -> String {
    let Some(mode) = mode else { return tr!("The console does not report its USB mode.") };
    let base = match mode.code() {
        0 | 3 => tr!("USB 1 sends the main mix only, without separate tracks."),
        1 | 4 => tr!("USB 1 also sends every channel as its own track, before its fader."),
        2 | 5 => tr!("USB 1 also sends every channel as its own track, after its fader."),
        _ => tr!("This mode is not known."),
    };
    if mode.is_expanded() {
        format!(
            "{base} {}",
            tr!("The virtual devices (Game, Music, A and B) become separate inputs on the computer.")
        )
    } else {
        base
    }
}

fn recording_note(mode: Option<RecordingMultitrack>) -> String {
    match mode.map(|m| m.code()) {
        Some(0) => tr!("The recording is the stereo mix only."),
        Some(1) => tr!("Each channel is also recorded as its own file, before its fader."),
        Some(2) => tr!("Each channel is also recorded as its own file, after its fader."),
        _ => tr!("The console does not report it."),
    }
}

fn position_in<T: Coded>(known: &[T], value: Option<T>) -> i32 {
    value.and_then(|v| known.iter().position(|k| k.code() == v.code())).map_or(-1, |i| i as i32)
}

fn settings(
    g: &MixesPage<'_>,
    tree: &Node,
    m: &mixes::Mixes,
    layout: &Layout,
    outputs: &[mixes::OutputInfo],
) {
    let types = texts(HeadphoneType::known().iter().map(|t| t.shown()).collect());
    if let Some(v) = update(g.get_headphone_types(), types) {
        g.set_headphone_types(v);
    }
    let phones: Vec<MixHeadphone> = m
        .headphones
        .iter()
        .filter(|h| h.index < layout.headphones.clamp(1, 4))
        .map(|h| MixHeadphone {
            name: tr!("Headphones {number}", number = h.index + 1).into(),
            colour: color(h.colour.unwrap_or(NEUTRAL)),
            type_index: position_in(HeadphoneType::known(), h.kind),
            knob: h.knob.map_or(-1.0, |k| k as f32),
            raw: SharedString::default(),
        })
        .collect();
    if let Some(v) = update(g.get_headphones(), phones) {
        g.set_headphones(v);
    }
    g.set_headphones_disabled(m.headphones_disabled == Some(true));

    let o = &m.outputs;
    g.set_has_output(o.path.is_some());
    g.set_has_prefader(o.prefader.is_some());
    g.set_prefader(o.prefader == Some(true));
    g.set_monitor_level(o.monitor.level.map_or_else(|| "–".to_owned(), percent).into());
    g.set_monitor_muted(o.monitor.muted == Some(true));
    g.set_monitor_auto_mute(o.monitor.auto_mute == Some(true));
    g.set_monitor_auto_mute_active(o.monitor.auto_mute_active == Some(true));
    g.set_monitor_fixed(o.monitor.fixed == Some(true));
    g.set_bluetooth_level(o.bluetooth.level.unwrap_or(0.0) as f32);
    g.set_bluetooth_muted(o.bluetooth.muted == Some(true));
    g.set_bluetooth_auto_mute(o.bluetooth.auto_mute == Some(true));
    g.set_bluetooth_auto_mute_active(o.bluetooth.auto_mute_active == Some(true));

    let master = processing::master_path(tree).and_then(|p| tree.at(&p)).map(processing::read_master);
    g.set_has_delay(master.is_some());
    g.set_delay_on(master.as_ref().is_some_and(|p| p.delay_on));
    g.set_delay_ms(master.as_ref().map_or(0.0, |p| (p.delay_seconds * 1000.0) as f32));

    let usb = texts(MultitrackMode::known().iter().map(|k| k.shown()).collect());
    if let Some(v) = update(g.get_usb_modes(), usb) {
        g.set_usb_modes(v);
    }
    g.set_usb_mode(position_in(MultitrackMode::known(), o.multitrack));
    g.set_usb_note(multitrack_note(o.multitrack).into());
    g.set_usb_bypass(o.multitrack_bypass == Some(true));
    g.set_usb_bypass_enabled(o.multitrack.is_some_and(MultitrackMode::is_pre_fader));
    let rec = texts(RecordingMultitrack::known().iter().map(|k| k.shown()).collect());
    if let Some(v) = update(g.get_recording_modes(), rec) {
        g.set_recording_modes(v);
    }
    g.set_recording_mode(position_in(RecordingMultitrack::known(), o.recording_multitrack));
    g.set_recording_note(recording_note(o.recording_multitrack).into());

    g.set_has_ducker(m.ducker_depth.is_some());
    g.set_ducker_depth(m.ducker_depth.unwrap_or(0.0) as f32);
    let ducking: Vec<String> = pads::pads(tree)
        .into_iter()
        .filter(|p| p.kind == pads::PadType::Mixer && p.mixer.mode == 4)
        .map(|p| if p.name.is_empty() { tr!("Pad {number}", number = p.index + 1) } else { p.name })
        .collect();
    g.set_ducker_pads(
        if ducking.is_empty() { tr!("No pad is set to duck the others.") } else { ducking.join(", ") }.into(),
    );

    let sx = &m.streamer_x;
    let show_presets = mixes::streamer_x_present(tree);
    let presets: Vec<MixPreset> = if show_presets {
        sx.presets
            .iter()
            .map(|p| MixPreset {
                index: p.index as i32,
                name: SharedString::from(p.name.as_str()),
                created: p.created,
                active: sx.active_preset == Some(p.index as i64),
            })
            .collect()
    } else {
        Vec::new()
    };
    if let Some(v) = update(g.get_presets(), presets) {
        g.set_presets(v);
    }
    g.set_streamer_summary(
        if show_presets {
            trn!("{n} source send level, read only.", "{n} source send levels, read only.", sx.levels.len())
        } else {
            String::new()
        }
        .into(),
    );

    let rc = &m.rc_sync;
    g.set_sync_summary(
        if rc.blocks.is_empty() {
            String::new()
        } else {
            tr!(
                "Console sync mirror: {sources} sources by {outputs} outputs, {mix_minus} with mix-minus, state {state}.",
                sources = rc.blocks.len(),
                outputs = rc.mix_minuses.len(),
                mix_minus = rc.mix_minuses.iter().filter(|x| x.is_mix_minus()).count(),
                state = rc.state.map_or("–".to_owned(), |s| s.to_string())
            )
        }
        .into(),
    );
    let mut rows: Vec<(String, String)> = Vec::new();
    if o.path.is_some() {
        let codes: Vec<String> =
            m.mix_minuses.iter().map(|x| x.mode.map_or("–".to_owned(), |k| k.code().to_string())).collect();
        rows.push((tr!("Output modes"), codes.join(" ")));
        rows.push((tr!("USB multitrack code"), o.multitrack.map_or("–".into(), |k| k.code().to_string())));
        rows.push((
            tr!("Recording tracks code"),
            o.recording_multitrack.map_or("–".into(), |k| k.code().to_string()),
        ));
        rows.push((tr!("Recording processing bypass"), on_off(o.recording_processing_bypass)));
        rows.push((
            tr!("Recording compression"),
            o.recording_compression_quality.map_or("–".into(), |v| v.to_string()),
        ));
    }
    if outputs.iter().any(|x| x.certainty != Certainty::Confirmed) {
        rows.push((tr!("To be confirmed"), tr!("The order of CallMe 2 and 3")));
    }
    let rows: Vec<MixInfoRow> = rows
        .into_iter()
        .map(|(label, value)| MixInfoRow { label: label.into(), value: value.into() })
        .collect();
    if let Some(v) = update(g.get_output_rows(), rows) {
        g.set_output_rows(v);
    }
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    ui.state::<State>().borrow_mut().tree = Some(Rc::new(tree.clone()));
    settle(ui);
    tell(ui);
    ask_about_echo(ui);
    render(ui);
}

/// Gives the messages owed for what the console has now.
fn tell(ui: &AppWindow) {
    let Some(tree) = tree_now(ui) else { return };
    let undo = ui.state::<State>().borrow().undo.clone();
    let mut news: Vec<String> = Vec::new();
    if let Ok(mut stack) = undo.lock() {
        for entry in stack.iter_mut() {
            if let Some(text) = entry.news(&tree) {
                entry.tells = false;
                news.push(text);
            }
        }
    }
    for text in news {
        notify(ui, ToastKind::Info, text);
    }
}

/// Asks about the step that waits because whoever is at its output would hear themselves.
fn ask_about_echo(ui: &AppWindow) {
    if ui.global::<MixesPage>().get_asking() {
        return;
    }
    let Some(tree) = tree_now(ui) else { return };
    let waiting = ui.state::<State>().borrow().waiting.clone();
    let Some(step) = waiting.lock().ok().and_then(|mut step| step.take()) else { return };
    let Some(own) = OutputKind::from_index(step.output).echo_source() else { return };
    let (source, output) = names(&crate::channel_names::of(ui).get(), &tree, own, step.output);
    let message = echo_note(&source, &output);
    let title = tr!("Let {output} hear itself?", output = output);
    ask(ui, title, message, tr!("Let it hear itself"), true, Pending::Step(step));
}

/// Forgets the undo steps and the question about the console that was connected. What became of a
/// profile that was being written is told once the console is back.
pub fn forget(ui: &AppWindow) {
    {
        let state = ui.state::<State>();
        let mut s = state.borrow_mut();
        s.tree = None;
        s.pending = None;
        s.asked = None;
        if let Some(bringing) = &mut s.bringing {
            bringing.wait = Wait::Over;
        }
        if let Ok(mut undo) = s.undo.lock() {
            undo.clear();
        }
        if let Ok(mut waiting) = s.waiting.lock() {
            *waiting = None;
        }
    }
    let page = ui.global::<MixesPage>();
    page.set_asking(false);
    page.set_can_undo(false);
}

/// Adds a step made on `tree`. The steps of one gesture are one entry, as long as nothing else
/// changed the outputs between them.
fn push_undo(undo: &Undo, tree: &Node, entry: UndoEntry) {
    if let Ok(mut stack) = undo.lock() {
        if let Some(last) = stack.last_mut()
            && last.label == entry.label
            && last.still_there(tree)
        {
            last.left = entry.left;
            last.tells |= entry.tells;
            let more: Vec<usize> = entry.listen.into_iter().filter(|s| !last.listen.contains(s)).collect();
            last.listen.extend(more);
            return;
        }
        stack.push(entry);
        if stack.len() > UNDO_DEPTH {
            stack.remove(0);
        }
    }
}

struct Ctx {
    at: WeakWindow,
    edit: Editor,
    guarded: GuardedEditor,
    undo: Undo,
    waiting: Waiting,
}

impl Ctx {
    fn send(
        &self,
        gesture: Option<Gesture>,
        f: impl FnOnce(&Node) -> (Vec<Change>, Vec<Danger>) + Send + 'static,
    ) {
        (self.guarded)(GuardedEdit { make: Box::new(f), gesture });
    }

    /// Sends a group of writes built by the engine, remembering the output it touches so that the
    /// whole group can be undone.
    fn group(
        &self,
        label: String,
        output: usize,
        build: impl Fn(&Node) -> Option<MixEdit> + Send + Sync + 'static,
    ) {
        self.step(Step::new(label, output, build), false);
    }

    /// [`Ctx::group`] for a step with more to say. Several steps of one gesture share a label and one
    /// entry of the undo. A step that makes someone hear themselves is not sent unless the person
    /// `accepted` it: it waits for their answer.
    fn step(&self, step: Step, accepted: bool) {
        let (undo, waiting) = (self.undo.clone(), self.waiting.clone());
        self.send(step.gesture, move |tree| {
            let Some(edit) = (step.build)(tree).filter(|e| !e.is_empty()) else {
                return (Vec::new(), Vec::new());
            };
            if !accepted && step.starts_echo(tree, &edit.changes) {
                if let Ok(mut waiting) = waiting.lock() {
                    *waiting = Some(step);
                }
                return (Vec::new(), Vec::new());
            }
            if step.undoable {
                let mut entry = UndoEntry::of(step.label, tree, &[step.output], &edit.changes);
                entry.tells = step.tells && entry.gives_own_choice();
                push_undo(&undo, tree, entry);
            }
            let dangers = edit.dangers();
            (edit.changes, dangers)
        });
    }

    /// Undoes `entry`, which leaves the list once its writes are sent. They are only sent while its
    /// outputs are as it left them, or while they would change what `shown` says.
    fn take_back(&self, entry: UndoEntry, shown: Option<Vec<Preview>>) {
        let sent = Arc::new(AtomicBool::new(false));
        let (undo, step, done) = (self.undo.clone(), entry.clone(), sent.clone());
        self.send(Some(Gesture::Undo), move |tree| {
            let agreed = match &shown {
                Some(shown) => Asked::Undo(entry.clone()).previews(tree) == *shown,
                None => entry.still_there(tree) && !entry.starts_echo(tree),
            };
            if !agreed {
                return (Vec::new(), Vec::new());
            }
            sent.store(true, Ordering::Relaxed);
            let edit = entry.restore(tree);
            let dangers = edit.dangers();
            (edit.changes, dangers)
        });
        self.send(Some(Gesture::Undo), move |_| {
            if done.load(Ordering::Relaxed) {
                drop_step(&undo, &step);
            }
            (Vec::new(), Vec::new())
        });
    }

    /// Sends one setting at once, ahead of the mixes that wait for an answer of the console.
    fn plain(&self, build: impl FnOnce(&Node) -> Option<Change> + Send + 'static) {
        (self.edit)(Box::new(move |tree| build(tree).into_iter().collect()));
    }
}

fn drop_step(undo: &Undo, step: &UndoEntry) {
    if let Ok(mut stack) = undo.lock()
        && let Some(at) = stack.iter().rposition(|e| e.same_step(step))
    {
        stack.remove(at);
    }
}

/// Puts `step` in the place of the same one, or on top when it went away with the connection.
fn keep_step(undo: &Undo, step: UndoEntry) {
    if let Ok(mut stack) = undo.lock() {
        match stack.iter().rposition(|e| e.same_step(&step)) {
            Some(at) => stack[at] = step,
            None => stack.push(step),
        }
    }
}

fn tree_now(at: &impl At) -> Option<Rc<Node>> {
    at.state::<State>().borrow().tree.clone()
}

fn ask(ui: &AppWindow, title: String, message: String, confirm: String, danger: bool, pending: Pending) {
    {
        let state = ui.state::<State>();
        let mut s = state.borrow_mut();
        s.pending = Some(pending);
        s.asked = None;
    }
    let g = ui.global::<MixesPage>();
    g.set_ask_rows(ModelRc::default());
    g.set_ask_again(false);
    g.set_ask_title(title.into());
    g.set_ask_message(message.into());
    g.set_ask_confirm(confirm.into());
    g.set_ask_danger(danger);
    g.set_asking(true);
}

/// Asks before a mix is brought back, with every source and its level. `again` when the console
/// changed since the question was asked. When nothing would change, says so instead.
fn question(ui: &AppWindow, asked: Asked, again: bool) {
    let Some(tree) = tree_now(ui) else { return };
    let previews = asked.previews(&tree);
    if previews.iter().all(Preview::is_empty) {
        match asked {
            Asked::Profile(profile, output) => with_kept(ui, |k| {
                k.message = tr!(
                    "Nothing to change: {output} already plays “{name}”.",
                    output = OutputKind::from_index(output).plain_name(),
                    name = profile.name
                );
            }),
            Asked::Undo(entry) => {
                let undo = ui.state::<State>().borrow().undo.clone();
                drop_step(&undo, &entry);
                notify(
                    ui,
                    ToastKind::Warning,
                    tr!("Not undone: the mix was changed since. ({label})", label = entry.label),
                );
            }
        }
        render(ui);
        return;
    }
    let reading = Reading::new(&tree).with_names(&crate::channel_names::of(ui).get());
    let faders = ordered_sources(&reading, false).0;
    let name_of = |s: i64| reading.source_name(s);
    let mut notes: Vec<String> = Vec::new();
    let (title, confirm) = match &asked {
        Asked::Profile(profile, output) => (
            tr!(
                "Bring back “{name}” on {output}?",
                name = profile.name,
                output = OutputKind::from_index(*output).plain_name()
            ),
            tr!("Bring it back"),
        ),
        Asked::Undo(entry) => {
            notes.push(entry.label.clone());
            (tr!("Put the mix back as it was before this step?"), tr!("Put it back"))
        }
    };
    if again || matches!(&asked, Asked::Undo(entry) if !entry.still_there(&tree)) {
        notes.push(tr!("The mix changed meanwhile: this is what would change now."));
    }
    let mut rows: Vec<MixChangeRow> = Vec::new();
    for preview in &previews {
        notes.extend(preview_notes(preview, &name_of));
        rows.extend(change_rows(preview, &faders, &name_of));
    }
    let nothing_else = Pending::Writes { changes: Vec::new(), dangers: Vec::new() };
    ask(ui, title, notes.join("\n"), confirm, false, nothing_else);
    ui.state::<State>().borrow_mut().asked = Some((asked, previews));
    let g = ui.global::<MixesPage>();
    g.set_ask_rows(model(rows));
    g.set_ask_again(again);
}

/// Writes a profile once the question about it was accepted. [`settle`] tells how it ended.
fn bring(ui: &AppWindow, ctx: &Ctx, profile: MixProfile, output: usize, shown: Vec<Preview>) {
    let label = tr!(
        "“{name}” on {output}",
        name = profile.name,
        output = OutputKind::from_index(output).plain_name()
    );
    let told: Arc<Mutex<Told>> = Arc::default();
    {
        let state = ui.state::<State>();
        let mut s = state.borrow_mut();
        let turn = s.turn.wrapping_add(1);
        s.turn = turn;
        let (profile, told) = (profile.clone(), told.clone());
        s.bringing = Some(Bringing { profile, output, told, wait: Wait::Writing, turn });
    }
    let (undo, over) = (ctx.undo.clone(), Over(told.clone()));
    ctx.send(None, move |tree| {
        let agreed = profile.preview(tree, output).is_some_and(|now| shown == [now]);
        let edit = profile.edit(tree, output).filter(|_| agreed);
        let step = edit.as_ref().map(|edit| UndoEntry::of(label, tree, &[output], &edit.changes));
        if let Ok(mut told) = told.lock() {
            told.changed = step.is_none();
            told.step = step.clone();
        }
        let (Some(edit), Some(step)) = (edit, step) else { return (Vec::new(), Vec::new()) };
        push_undo(&undo, tree, step);
        let dangers = edit.dangers();
        (edit.changes, dangers)
    });
    ctx.send(None, move |_| {
        drop(over);
        (Vec::new(), Vec::new())
    });
}

/// Tells how the profile that is being written ended, once it is known: the output plays it, or a
/// part of it only got there. The step that puts the mix back stays in both cases.
fn settle(ui: &AppWindow) {
    let Some(tree) = tree_now(ui) else { return };
    let state = ui.state::<State>();
    let Some(mut bringing) = state.borrow_mut().bringing.take() else { return };
    let undo = state.borrow().undo.clone();
    let (step, changed, over) =
        bringing.told.lock().map(|t| (t.step.clone(), t.changed, t.over)).unwrap_or((None, false, true));
    let name = bringing.profile.name.clone();
    let output = OutputKind::from_index(bringing.output).plain_name();
    let Some(step) = step else {
        if !changed && !over {
            state.borrow_mut().bringing = Some(bringing);
        } else if changed && !ui.global::<MixesPage>().get_asking() {
            question(ui, Asked::Profile(bringing.profile, bringing.output), true);
        } else {
            let text = tr!(
                "“{name}” was not brought back: nothing changed on {output}.",
                name = name,
                output = output
            );
            notify(ui, ToastKind::Warning, text);
        }
        return;
    };
    if step.still_there(&tree) {
        keep_step(&undo, step);
        let text = tr!("{output} plays “{name}”. Undo brings the mix back.", output = output, name = name);
        notify(ui, ToastKind::Success, text);
        return;
    }
    if bringing.wait != Wait::Over {
        if over && bringing.wait == Wait::Writing {
            bringing.wait = Wait::Answer;
            let (weak, turn) = (ui.as_weak(), bringing.turn);
            slint::Timer::single_shot(ANSWER, move || answer_is_late(&weak, turn));
        }
        state.borrow_mut().bringing = Some(bringing);
        return;
    }
    let followed = undo.lock().is_ok_and(|stack| {
        stack.iter().rposition(|e| e.same_step(&step)).is_some_and(|at| at + 1 < stack.len())
    });
    if followed {
        return;
    }
    let now: Vec<OutputMemo> =
        step.left.iter().filter_map(|memo| mixes::output_memo(&tree, memo.output)).collect();
    let text = if step.left.iter().zip(&now).all(|(left, now)| left.mode == now.mode) {
        let reading = Reading::new(&tree).with_names(&crate::channel_names::of(ui).get());
        let name_of = |s: i64| reading.source_name(s);
        let (done, not) = step.done_and_not(&tree);
        tr!(
            "Only a part of “{name}” got to {output}. Set: {done}. Not set: {rest}. Undo brings the mix back.",
            name = name,
            output = output,
            done = listed(&done, &name_of),
            rest = listed(&not, &name_of)
        )
    } else {
        tr!(
            "“{name}” could not be set whole, so {output} still plays what it played. Undo clears what was set.",
            name = name,
            output = output
        )
    };
    keep_step(&undo, UndoEntry { left: now, ..step });
    super::notify_action(ui, ToastOwner::Mixes, ToastKind::Warning, &text, &super::undo_action());
}

fn answer_is_late(weak: &WeakWindow, turn: u32) {
    let Some(ui) = weak.upgrade() else { return };
    let state = ui.state::<State>();
    let ours = match &mut state.borrow_mut().bringing {
        Some(bringing) if bringing.turn == turn => {
            bringing.wait = Wait::Over;
            true
        }
        _ => false,
    };
    if ours {
        settle(&ui);
        render(&ui);
    }
}

fn describe(plan: &Plan) -> String {
    plan.risks.iter().map(|r| r.describe()).collect::<Vec<_>>().join("\n")
}

fn notify(ui: &AppWindow, kind: ToastKind, text: String) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn names(given: &ChannelNames, tree: &Node, source: i64, output: usize) -> (String, String) {
    let layout = Layout::of(tree);
    let source_name = given
        .for_source(tree, source)
        .map(str::to_string)
        .unwrap_or_else(|| inputs::Source::from_id(source).shown_on(&layout));
    (source_name, OutputKind::from_index(output).plain_name())
}

fn run_fix(ctx: &Ctx, source: i64, output: usize) {
    let Some(tree) = tree_now(&ctx.at) else { return };
    let Some(fix) = signal::check(&tree, source, output).fix else { return };
    if let Fix::PutOnChannel { channel } = fix {
        if let Some(ui) = ctx.at.upgrade() {
            channels::put_source(&ui, &ctx.edit, channel, source);
        }
        return;
    }
    let (src, out) = names(&crate::channel_names::of(&ctx.at).get(), &tree, source, output);
    let label = tr!("{fix}: {source} on {output}", fix = fix.label(), source = src, output = out);
    let undoable = matches!(fix, Fix::TurnOn | Fix::RaiseOwnLevel | Fix::HearEverything);
    let pressed = discriminant(&fix);
    let step = Step::new(label, output, move |tree| {
        let fix = signal::check(tree, source, output).fix.filter(|now| discriminant(now) == pressed)?;
        Some(fix.edit(tree, source, output))
    });
    let echo = OutputKind::from_index(output).echo_source() == Some(source);
    ctx.step(Step { undoable, echo, ..step }, false);
}

fn wire_profiles(g: &MixesPage<'_>, weak: &WeakWindow) {
    let w = weak.clone();
    g.on_profile_saved(move |name| {
        let (Some(ui), Some(tree)) = (w.upgrade(), tree_now(&w)) else { return };
        let output = usize::try_from(ui.global::<MixesPage>().get_selected_output()).unwrap_or(0);
        let out = OutputKind::from_index(output).plain_name();
        let message = match MixProfile::capture(&tree, output, &name) {
            None => tr!("Give the mix a name first."),
            Some(profile) => {
                let shown = profile.name.clone();
                match with_kept(&ui, |k| k.profiles.save(profile)) {
                    Ok(false) => tr!("Saved “{name}” from {output}.", name = shown, output = out),
                    Ok(true) => {
                        tr!("Replaced “{name}” by what {output} plays now.", name = shown, output = out)
                    }
                    Err(e) => tr!("The mix could not be kept: {error}", error = e),
                }
            }
        };
        with_kept(&ui, |k| k.message = message);
        render(&ui);
    });

    let w = weak.clone();
    g.on_profile_output_picked(move |position| {
        let Some(ui) = w.upgrade() else { return };
        let outputs = ui.state::<State>().borrow().column_outputs.clone();
        if let Some(output) = usize::try_from(position).ok().and_then(|p| outputs.get(p).copied()) {
            ui.global::<MixesPage>().set_selected_output(output as i32);
            render(&ui);
        }
    });

    let w = weak.clone();
    g.on_profile_applied(move |index| {
        let Some(ui) = w.upgrade() else { return };
        let Some(profile) =
            usize::try_from(index).ok().and_then(|i| with_kept(&ui, |k| k.profiles.list().get(i).cloned()))
        else {
            return;
        };
        let output = usize::try_from(ui.global::<MixesPage>().get_selected_output()).unwrap_or(0);
        question(&ui, Asked::Profile(profile, output), false);
    });

    let w = weak.clone();
    g.on_profile_deleted(move |index| {
        let Some(ui) = w.upgrade() else { return };
        let Ok(index) = usize::try_from(index) else { return };
        let message = with_kept(&ui, |k| {
            let name = k.profiles.list().get(index).map(|p| p.name.clone()).unwrap_or_default();
            match k.profiles.delete(index) {
                Ok(()) => tr!("Deleted “{name}”.", name = name),
                Err(e) => tr!("The mix could not be kept: {error}", error = e),
            }
        });
        with_kept(&ui, |k| k.message = message);
        render(&ui);
    });
}

pub fn wire(ui: &AppWindow, edit: Editor, guarded: GuardedEditor) {
    let g = ui.global::<MixesPage>();
    let weak = ui.as_weak();
    let (undo, waiting) = {
        let state = ui.state::<State>();
        let s = state.borrow();
        (s.undo.clone(), s.waiting.clone())
    };
    let ctx = Rc::new(Ctx { at: weak.clone(), edit, guarded, undo, waiting });

    let w = weak.clone();
    g.on_refresh(move || {
        if let Some(ui) = w.upgrade() {
            render(&ui);
        }
    });

    g.set_intro_seen(Preferences::load(&prefs::path()).mixes_intro_seen);
    g.on_intro_understood(|| {
        let path = prefs::path();
        let current = Preferences::load(&path);
        if !current.mixes_intro_seen {
            let _ = Preferences { mixes_intro_seen: true, ..current }.save(&path);
        }
    });

    let w = weak.clone();
    g.on_why(move |source, output| {
        let Some(ui) = w.upgrade() else { return };
        let (sources, outputs) = {
            let state = ui.state::<State>();
            let s = state.borrow();
            (s.check_sources.clone(), s.check_outputs.clone())
        };
        let g = ui.global::<MixesPage>();
        if let Some(i) = sources.iter().position(|s| *s == i64::from(source)) {
            g.set_check_source(i as i32);
        }
        if let Some(i) = usize::try_from(output).ok().and_then(|o| outputs.iter().position(|x| *x == o)) {
            g.set_check_output(i as i32);
        }
        g.set_tab(TAB_CHECK);
        render(&ui);
    });

    let c = ctx.clone();
    g.on_set_mode(move |output, index| {
        let modes = [OutputMode::MainMix, OutputMode::MixMinus, OutputMode::Custom];
        let (Ok(output), Some(mode)) =
            (usize::try_from(output), usize::try_from(index).ok().and_then(|i| modes.get(i).copied()))
        else {
            return;
        };
        let label = tr!(
            "{output}: {mode}",
            output = OutputKind::from_index(output).plain_name(),
            mode = mode_phrase(Some(mode))
        );
        c.group(label, output, move |tree| {
            if mixes::output_mode(tree, output) == Some(mode) {
                return None;
            }
            if mode == OutputMode::Custom {
                let memo = mixes::effective_memo(tree, output)?;
                Some(mixes::restore_edit(tree, &memo))
            } else {
                mixes::output_mode_write(tree, output, mode)
                    .map(|change| MixEdit { changes: vec![change], cell_levels: false })
            }
        });
    });

    let c = ctx.clone();
    g.on_power(move |source, output, on| {
        let (Ok(output), source) = (usize::try_from(output), i64::from(source)) else { return };
        let Some(tree) = tree_now(&c.at) else { return };
        let (src, out) = names(&crate::channel_names::of(&c.at).get(), &tree, source, output);
        let label = if on {
            tr!("{source} on {output}", source = src, output = out)
        } else {
            tr!("{source} off {output}", source = src, output = out)
        };
        let step = Step::new(label, output, move |tree| mixes::source_power_edit(tree, source, output, on));
        c.step(Step { tells: true, ..step }, false);
    });

    let c = ctx.clone();
    g.on_level(move |source, output, position| {
        let (Ok(output), source) = (usize::try_from(output), i64::from(source)) else { return };
        if !position.is_finite() || position < 0.0 {
            return;
        }
        let Some(tree) = tree_now(&c.at) else { return };
        let (src, out) = names(&crate::channel_names::of(&c.at).get(), &tree, source, output);
        let label = tr!("Level of {source} on {output}", source = src, output = out);
        let step = Step::new(label, output, move |tree| {
            mixes_strips::own_level_edit(tree, source, output, position)
        });
        let gesture = Some(Gesture::Level { source, output });
        c.step(Step { gesture, tells: true, ..step }, false);
    });

    let c = ctx.clone();
    g.on_follow(move |source, output| {
        let (Ok(output), source) = (usize::try_from(output), i64::from(source)) else { return };
        let Some(tree) = tree_now(&c.at) else { return };
        let (src, out) = names(&crate::channel_names::of(&c.at).get(), &tree, source, output);
        c.group(
            tr!("{source} follows its fader on {output}", source = src, output = out),
            output,
            move |tree| mixes::cell_follow_edit(tree, source, output),
        );
    });

    let (w, c) = (weak.clone(), ctx.clone());
    g.on_set_state(move |source, output, state| {
        let (Ok(output), source) = (usize::try_from(output), i64::from(source)) else { return };
        let Some(tree) = tree_now(&c.at) else { return };
        let (src, out) = names(&crate::channel_names::of(&c.at).get(), &tree, source, output);
        if mixes::output_mode(&tree, output) != Some(OutputMode::Custom) {
            if let Some(ui) = w.upgrade() {
                notify(
                    &ui,
                    ToastKind::Info,
                    tr!("Give {output} its own choice of sources to set a source apart.", output = out),
                );
            }
            return;
        }
        match state {
            0 => c.group(
                tr!("{source} follows its fader on {output}", source = src, output = out),
                output,
                move |tree| mixes::cell_follow_edit(tree, source, output),
            ),
            1 => c.group(
                tr!("Own level of {source} on {output}", source = src, output = out),
                output,
                move |tree| {
                    let at = Reading::new(tree).cell(source, output)?.position();
                    mixes::cell_level_edit(tree, source, output, at)
                },
            ),
            _ => c.group(tr!("{source} off on {output}", source = src, output = out), output, move |tree| {
                mixes::cell_power_edit(tree, source, output, false)
            }),
        }
    });

    let c = ctx.clone();
    g.on_fix(move |source, output| {
        if let Ok(output) = usize::try_from(output) {
            run_fix(&c, i64::from(source), output);
        }
    });

    let (w, c) = (weak.clone(), ctx.clone());
    g.on_copy_column(move |from, to| {
        let outputs = c.at.state::<State>().borrow().column_outputs.clone();
        let (Some(from), Some(to)) = (
            usize::try_from(from).ok().and_then(|i| outputs.get(i).copied()),
            usize::try_from(to).ok().and_then(|i| outputs.get(i).copied()),
        ) else {
            return;
        };
        let label = tr!(
            "Copy {from} to {to}",
            from = OutputKind::from_index(from).plain_name(),
            to = OutputKind::from_index(to).plain_name()
        );
        if let (Some(ui), Some(tree)) = (w.upgrade(), tree_now(&c.at))
            && let Some((_, Some(echo))) = mixes::copy_memo(&tree, from, to)
        {
            let (source, output) = names(&crate::channel_names::of(&ui).get(), &tree, echo, to);
            notify(&ui, ToastKind::Info, kept_out_note(&source, &output));
        }
        c.group(label, to, move |tree| mixes::copy_output_edit(tree, from, to));
    });

    let (w, c) = (weak.clone(), ctx.clone());
    g.on_reset_column(move |column| {
        let outputs = c.at.state::<State>().borrow().column_outputs.clone();
        let Some(output) = usize::try_from(column).ok().and_then(|i| outputs.get(i).copied()) else { return };
        let label = tr!("Reset {output}", output = OutputKind::from_index(output).plain_name());
        if let (Some(ui), Some(tree)) = (w.upgrade(), tree_now(&c.at))
            && let Some((_, Some(echo))) = mixes::reset_memo(&tree, output)
        {
            let (source, output) = names(&crate::channel_names::of(&ui).get(), &tree, echo, output);
            notify(&ui, ToastKind::Info, kept_out_note(&source, &output));
        }
        c.group(label, output, move |tree| mixes::reset_output_edit(tree, output));
    });

    let c = ctx.clone();
    g.on_stop_listening(move || {
        let Some(tree) = tree_now(&c.at) else { return };
        let listened = controls::listened(&tree);
        if listened.is_empty() {
            return;
        }
        let undo = c.undo.clone();
        c.send(None, move |tree| {
            let changes = controls::listen_writes(tree, &listened, false);
            if changes.is_empty() {
                return (Vec::new(), Vec::new());
            }
            let entry = UndoEntry::listening_off(tr!("Turn listening off"), listened);
            push_undo(&undo, tree, entry);
            (changes, Vec::new())
        });
    });

    let (w, c) = (weak.clone(), ctx.clone());
    g.on_undo(move || {
        let Some(ui) = w.upgrade() else { return };
        let Some(tree) = tree_now(&ui) else { return };
        let Some(entry) = c.undo.lock().ok().and_then(|stack| stack.last().cloned()) else { return };
        ui.state::<State>().borrow_mut().bringing = None;
        if entry.still_there(&tree) && !entry.starts_echo(&tree) {
            c.take_back(entry, None);
        } else {
            question(&ui, Asked::Undo(entry), false);
        }
    });
    super::on_toast_action(ui, ToastOwner::Mixes, |ui| ui.global::<MixesPage>().invoke_undo());

    let (w, c) = (weak.clone(), ctx.clone());
    g.on_ask_accepted(move || {
        let Some(ui) = w.upgrade() else { return };
        ui.global::<MixesPage>().set_asking(false);
        let (asked, pending) = {
            let state = ui.state::<State>();
            let mut s = state.borrow_mut();
            (s.asked.take(), s.pending.take())
        };
        if let Some((asked, shown)) = asked {
            let Some(tree) = tree_now(&ui) else { return };
            if asked.previews(&tree) != shown {
                return question(&ui, asked, true);
            }
            return match asked {
                Asked::Profile(profile, output) => bring(&ui, &c, profile, output, shown),
                Asked::Undo(entry) => c.take_back(entry, Some(shown)),
            };
        }
        match pending {
            Some(Pending::Writes { changes, dangers }) => c.send(None, move |_| (changes, dangers)),
            Some(Pending::Step(step)) => c.step(step, true),
            None => {}
        }
    });
    let w = weak.clone();
    g.on_ask_cancelled(move || {
        let Some(ui) = w.upgrade() else { return };
        ui.global::<MixesPage>().set_asking(false);
        let state = ui.state::<State>();
        let mut state = state.borrow_mut();
        state.pending = None;
        state.asked = None;
    });

    wire_profiles(&g, &weak);

    let (w, c) = (weak.clone(), ctx.clone());
    g.on_headphone_type(move |index, choice| {
        let (Ok(index), Some(kind)) = (
            usize::try_from(index),
            usize::try_from(choice).ok().and_then(|i| HeadphoneType::known().get(i).copied()),
        ) else {
            return;
        };
        let Some(tree) = tree_now(&c.at) else { return };
        let Some(plan) = mixes::headphone_type_plan(&tree, index, kind) else { return };
        if plan.is_safe() {
            c.send(None, move |_| (plan.changes, Vec::new()));
        } else if let Some(ui) = w.upgrade() {
            let message = describe(&plan);
            ask(
                &ui,
                tr!("Use {kind} on Headphones {number}?", kind = kind.shown(), number = index + 1),
                message,
                tr!("Use {kind}", kind = kind.shown()),
                true,
                Pending::Writes { changes: plan.changes, dangers: Vec::new() },
            );
        }
    });

    let toggle = |switch: OutputSwitch| {
        let c = ctx.clone();
        move || c.plain(move |tree| mixes::output_switch_toggle(tree, switch))
    };
    g.on_prefader_clicked(toggle(OutputSwitch::SoloPrefader));
    g.on_monitor_mute_clicked(toggle(OutputSwitch::MonitorMute));
    g.on_monitor_auto_mute_clicked(toggle(OutputSwitch::MonitorAutoMute));
    g.on_bluetooth_mute_clicked(toggle(OutputSwitch::BluetoothMute));
    g.on_bluetooth_auto_mute_clicked(toggle(OutputSwitch::BluetoothAutoMute));

    let w = weak.clone();
    g.on_monitor_fixed_clicked(move || {
        let (Some(ui), Some(tree)) = (w.upgrade(), tree_now(&w)) else { return };
        let fixed = mixes::outputs(&tree).monitor.fixed == Some(true);
        let Some(plan) = mixes::monitor_fixed_plan(&tree, !fixed) else { return };
        let message = describe(&plan);
        let (title, confirm) = if fixed {
            (tr!("Give the speaker level back to the knob?"), tr!("Release the level"))
        } else {
            (tr!("Fix the speaker level?"), tr!("Fix the level"))
        };
        ask(
            &ui,
            title,
            message,
            confirm,
            true,
            Pending::Writes { changes: plan.changes, dangers: vec![Danger::LoudOutput] },
        );
    });

    let c = ctx.clone();
    g.on_bluetooth_level_changed(move |level| {
        c.plain(move |tree| mixes::bluetooth_level_write(tree, f64::from(level)));
    });
    let c = ctx.clone();
    g.on_ducker_depth_changed(move |db| {
        c.plain(move |tree| mixes::ducker_depth_write(tree, f64::from(db)));
    });
    let c = ctx.clone();
    g.on_delay_on_clicked(move || {
        c.plain(|tree| {
            let path = processing::master_path(tree)?;
            let on = processing::read_master(tree.at(&path)?).delay_on;
            processing::set_named(&path, "masterDelayOn", !on)
        });
    });
    let c = ctx.clone();
    g.on_delay_changed(move |ms| {
        c.plain(move |tree| {
            let path = processing::master_path(tree)?;
            processing::set_display(&path, processing::param("masterDelaySeconds")?, f64::from(ms))
        });
    });

    let w = weak.clone();
    g.on_usb_mode_selected(move |index| {
        let (Some(ui), Some(tree), Some(mode)) = (
            w.upgrade(),
            tree_now(&w),
            usize::try_from(index).ok().and_then(|i| MultitrackMode::known().get(i).copied()),
        ) else {
            return;
        };
        let Some(plan) = mixes::multitrack_plan(&tree, mode) else { return };
        let message =
            tr!("{description}\n\nNew mode: {mode}.", description = describe(&plan), mode = mode.shown());
        ask(
            &ui,
            tr!("Change the USB mode?"),
            message,
            tr!("Change USB mode"),
            true,
            Pending::Writes { changes: plan.changes, dangers: vec![Danger::UsbReenumerate] },
        );
    });
    let c = ctx.clone();
    g.on_usb_bypass_clicked(move || {
        c.plain(|tree| {
            let on = mixes::outputs(tree).multitrack_bypass == Some(true);
            mixes::multitrack_bypass_write(tree, !on)
        });
    });
    let c = ctx.clone();
    g.on_recording_mode_selected(move |index| {
        let Some(mode) =
            usize::try_from(index).ok().and_then(|i| RecordingMultitrack::known().get(i).copied())
        else {
            return;
        };
        c.plain(move |tree| mixes::recording_multitrack_write(tree, mode));
    });
    let c = ctx;
    g.on_preset_selected(move |index| {
        if let Ok(index) = usize::try_from(index) {
            c.plain(move |tree| mixes::streamer_preset_write(tree, index));
        }
    });
}
