//! The Channels page: source, microphone, gain, voice processing, and in advanced mode every
//! processor of the channel. State lives here, drawing in [`render`], undo in [`super::history`], own
//! presets in [`presets`].

use openstentor_i18n::{self as i18n, tr};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use openstentor_device::advice::{self, Accumulator, Fix, Measure, Suggestion, Verdict};
use openstentor_device::arrange::Arrangement;
use openstentor_device::channel_state::{self, Values};
use openstentor_device::inputs::{self, MicrophoneType};
use openstentor_device::layout::Layout;
use openstentor_device::mixes;
use openstentor_device::processing::{self, FxPreset, Mode, ParamValue, Scope, Section, Simple};
use openstentor_protocol::{Change, Node};
use slint::{ComponentHandle, Timer, TimerMode};

use crate::dialogs::{Picker, Request};
use crate::pages::{Editor, Reader};
use crate::window::{At, WeakWindow};
use crate::worker::MeterFrame;
use crate::{AppWindow, ChannelsPage, Pages, ToastKind, Ui};

pub mod arrange;
mod climb;
mod groups;
mod handles;
pub mod plots;
pub mod presets;
mod render;

use super::history::History;
use climb::Climb;
pub use render::{channel_label_for, param_label, preset_entries, sync};

/// Largest gain change sent in one write, whatever the slider asks for.
pub const GAIN_STEP_LIMIT_DB: i64 = 6;

/// How long the gain assistant listens.
pub const LISTEN: Duration = Duration::from_secs(5);

const STEP_PAUSE: Duration = Duration::from_millis(350);
const CLIP_HOLD: Duration = Duration::from_secs(3);
const LIVE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Clone)]
struct Clip {
    label: String,
    values: Values,
}

enum Phase {
    Listening { started: Instant, acc: Accumulator },
    Review { suggestion: Suggestion },
    Applying { target: i32, current: i32 },
}

struct Assist {
    channel: usize,
    phase: Phase,
}

struct State {
    last: Option<Node>,
    editor: Option<Editor>,
    history: Arc<Mutex<History>>,
    climb: Arc<Mutex<Climb>>,
    clipboard: Option<Clip>,
    before: Option<usize>,
    /// A channel left without its processing when the link was lost, and the console it is on.
    left_before: Option<(usize, String)>,
    arrange: arrange::Working,
    assist: Option<Assist>,
    measures: HashMap<usize, Measure>,
    findings: Vec<advice::Finding>,
    own: Vec<presets::Entry>,
    message: String,
    last_frame: Option<Instant>,
    clip_until: Option<Instant>,
    listen_timer: Timer,
    step_timer: Timer,
    live_timer: Timer,
}

impl Default for State {
    fn default() -> Self {
        State {
            last: None,
            editor: None,
            history: Arc::default(),
            climb: Arc::default(),
            clipboard: None,
            before: None,
            left_before: None,
            arrange: arrange::Working::default(),
            assist: None,
            measures: HashMap::new(),
            findings: Vec::new(),
            own: Vec::new(),
            message: String::new(),
            last_frame: None,
            clip_until: None,
            listen_timer: Timer::default(),
            step_timer: Timer::default(),
            live_timer: Timer::default(),
        }
    }
}

fn with<R>(at: &impl At, f: impl FnOnce(&State) -> R) -> R {
    f(&at.state::<State>().borrow())
}

fn with_mut<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

pub fn last_tree(at: &impl At) -> Option<Node> {
    with(at, |s| s.last.clone())
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    let left = with_mut(ui, |s| {
        s.arrange.follow(s.last.as_ref(), tree);
        s.last = Some(tree.clone());
        s.left_before.take().zip(s.editor.clone())
    });
    if let Some(((channel, console), editor)) = left
        && identity(tree).as_ref() == Some(&console)
    {
        with_mut(ui, |s| s.before = Some(channel));
        release_before(ui, &editor);
    }
    render::render(ui, tree);
    arrange::on_state(ui, tree);
}

/// True when a channel of this console still has to get its processing back, whether somebody
/// looks at the console or not.
pub fn must_end_before(at: &impl At) -> bool {
    with(at, |s| s.left_before.is_some())
}

/// What tells one console from another. Kept in memory only.
fn identity(tree: &Node) -> Option<String> {
    let (_, system) = tree.find("SYSTEM")?;
    system.prop("systemSerialNumber")?.as_str().filter(|s| !s.is_empty()).map(str::to_string)
}

fn rerender(ui: &AppWindow) {
    if let Some(tree) = last_tree(ui) {
        render::render(ui, &tree);
    }
}

fn say(ui: &AppWindow, kind: ToastKind, text: impl Into<String>) {
    ui.global::<Ui>().invoke_notify(kind, text.into().into());
}

fn say_undoable(ui: &AppWindow, text: impl Into<String>) {
    let text: String = text.into();
    super::notify_action(ui, super::ToastOwner::Channels, ToastKind::Success, &text, &super::undo_action());
}

/// How a channel is told in a message: its label, and the name given to it when it has one.
fn name_of(at: &impl At, channel: usize) -> String {
    let tree = last_tree(at);
    let label = tree.as_ref().map_or_else(
        || (channel + 1).to_string(),
        |t| channel_label_for(channel, Layout::of(t).physical_faders),
    );
    let names = crate::channel_names::of(at).get();
    match tree.as_ref().and_then(|t| names.name(t, channel)) {
        Some(name) => format!("{label} ({name})"),
        None => label,
    }
}

/// Sends the writes `f` makes, and remembers how to take them back. Writes made with the same
/// `key` soon after each other are one step of the history.
fn record(
    at: &impl At,
    edit: &Editor,
    key: String,
    label: String,
    f: impl FnOnce(&Node) -> Vec<Change> + Send + 'static,
) {
    let history = with(at, |s| s.history.clone());
    edit(Box::new(move |tree| {
        let changes = f(tree);
        if !changes.is_empty() {
            let inverse = channel_state::inverse(tree, &changes);
            if let Ok(mut h) = history.lock() {
                h.record(&key, &label, changes.clone(), inverse, Instant::now());
            }
        }
        changes
    }));
}

/// Sends writes that are not part of the history, such as the temporary "before".
fn send(edit: &Editor, f: impl FnOnce(&Node) -> Vec<Change> + Send + 'static) {
    edit(Box::new(f));
}

fn channel_of(channel: i32) -> Option<usize> {
    usize::try_from(channel).ok()
}

/// Gives the page the way to ask the console for its whole state, once its steps are written.
pub fn wire_reader(ui: &AppWindow, reader: &Reader) {
    with_mut(ui, |s| s.arrange.read_with(reader.clone()));
}

/// Puts `source` on the fader of `channel` from another page: the plan, the question and the steps are
/// those of a choice made here.
pub fn put_source(ui: &AppWindow, edit: &Editor, channel: usize, source: i64) {
    arrange::make(ui, edit, arrange::Pending::Source { channel, source: Some(source) }, false);
}

/// Moves the gain of the channel's source towards `db`, at most [`GAIN_STEP_LIMIT_DB`] away from
/// its current value.
pub fn gain_change(tree: &Node, channel: usize, db: i32) -> Option<Change> {
    let id = inputs::channel_source(tree, channel)?;
    let current = inputs::input(tree, id)?.gain()?;
    let target = i64::from(db).clamp(current - GAIN_STEP_LIMIT_DB, current + GAIN_STEP_LIMIT_DB);
    if target == current {
        return None;
    }
    inputs::gain_write(tree, id, i32::try_from(target).ok()?)
}

/// `change` of the gain of a channel, as far as `climb` lets a gain rise now. One that lowers it is
/// left as it is.
fn climbing(tree: &Node, channel: usize, change: Option<Change>, climb: &Mutex<Climb>) -> Vec<Change> {
    let Some(Change::PropertyChanged { path, name, value }) = change else { return Vec::new() };
    let rise = inputs::channel_source(tree, channel).and_then(|id| {
        let now = inputs::input(tree, id)?.gain()?;
        value.as_i64().filter(|to| *to > now).map(|to| (id, now, to - now))
    });
    let Some((id, now, wanted)) = rise else {
        return vec![Change::PropertyChanged { path, name, value }];
    };
    let allowed = climb.lock().map_or(0, |mut c| c.allow(id, wanted, Instant::now()));
    let target = i32::try_from(now + allowed).ok().filter(|_| allowed > 0);
    target.and_then(|db| inputs::gain_write(tree, id, db)).into_iter().collect()
}

/// The source at `index` of the page's source list (0 is "None"): `Some(None)` for none, `None` when
/// the list has no such place.
pub fn source_pick(tree: &Node, channel: usize, index: i32) -> Option<Option<i64>> {
    match usize::try_from(index).ok()? {
        0 => Some(None),
        i => render::source_choices(tree, channel).get(i - 1).map(|id| Some(*id)),
    }
}

/// Selects the preset at `index` of the page's preset list. The values of a preset are written
/// first when they are known, then the preset itself.
pub fn preset_change(tree: &Node, channel: usize, index: i32) -> Vec<Change> {
    let current = render::node_of(tree, channel).and_then(|n| n.prop("channelCurrentFxPreset")?.as_i64());
    let Some((code, _)) =
        usize::try_from(index).ok().and_then(|i| preset_entries(tree, current).get(i).cloned())
    else {
        return Vec::new();
    };
    let Some(path) = processing::scope_path(tree, Scope::Channel, channel) else { return Vec::new() };
    let microphone = inputs::channel_source(tree, channel)
        .and_then(|id| inputs::input(tree, id))
        .and_then(|i| i.microphone_type);
    if let Some(writes) = processing::preset_writes(&path, FxPreset::from_code(code), microphone) {
        return writes.into_iter().filter(|c| changes_value(tree, c)).collect();
    }
    param_change(tree, channel, channel_state::PRESET, ParamValue::Int(code)).into_iter().collect()
}

fn changes_value(tree: &Node, change: &Change) -> bool {
    let Change::PropertyChanged { path, name, value } = change else { return true };
    tree.at(path).and_then(|n| n.prop(name)) != Some(value)
}

/// Writes one processing property of the channel, or of the master for master sections.
/// `None` for an unknown name, a missing node or a property the console does not report, or when
/// the value would not change.
pub fn param_change(tree: &Node, channel: usize, name: &str, value: ParamValue) -> Option<Change> {
    let param = processing::param(name)?;
    let path = processing::scope_path(tree, param.scope(), channel)?;
    let current = param.read(tree.at(&path)?)?;
    let value = param.coerce(value);
    if value == param.coerce(current) {
        return None;
    }
    Some(processing::set(&path, param, value))
}

fn flag_is(tree: &Node, channel: usize, name: &str) -> Option<bool> {
    let node = render::node_of(tree, channel)?;
    processing::param(name)?.read(node).map(ParamValue::as_bool)
}

/// What a person's edit of a processor brings with it: the console's editor follows the kind of
/// edit, and a changed setting is no longer the console's preset.
fn follow_ups(tree: &Node, channel: usize, section: Section) -> Vec<Change> {
    let mut changes = Vec::new();
    if section.mode() == Mode::Advanced
        && flag_is(tree, channel, channel_state::EDITOR) == Some(false)
        && let Some(c) = param_change(tree, channel, channel_state::EDITOR, ParamValue::Bool(true))
    {
        changes.push(c);
    }
    if matches!(section.mode(), Mode::Advanced | Mode::Simple)
        && let Some(c) = param_change(tree, channel, channel_state::PRESET, ParamValue::Int(-1))
    {
        changes.push(c);
    }
    changes
}

/// The writes of an edit of one processing property, preset and editor included.
pub fn processing_edit(tree: &Node, channel: usize, name: &str, value: ParamValue) -> Vec<Change> {
    let Some(param) = processing::param(name) else { return Vec::new() };
    let Some(change) = param_change(tree, channel, name, value) else { return Vec::new() };
    let mut changes = vec![change];
    changes.extend(follow_ups(tree, channel, param.section));
    changes
}

/// The writes of moving Depth, Sparkle or Punch: the three macros and everything they drive.
pub fn macro_edit(tree: &Node, channel: usize, name: &str, raw: f64) -> Vec<Change> {
    let Some(path) = processing::scope_path(tree, Scope::Channel, channel) else { return Vec::new() };
    let Some(node) = tree.at(&path) else { return Vec::new() };
    let mut simple: Simple = processing::read_channel(node).simple;
    let raw = processing::param(name).map_or(raw, |p| p.clamp(raw));
    match name {
        "channelDepth" => simple.depth = raw,
        "channelSparkle" => simple.sparkle = raw,
        "channelPunch" => simple.punch = raw,
        _ => return Vec::new(),
    }
    let mut changes: Vec<Change> =
        processing::simple_writes(&path, simple).into_iter().filter(|c| changes_value(tree, c)).collect();
    if changes.is_empty() {
        return changes;
    }
    if flag_is(tree, channel, channel_state::EDITOR) == Some(true)
        && let Some(c) = param_change(tree, channel, channel_state::EDITOR, ParamValue::Bool(false))
    {
        changes.push(c);
    }
    if let Some(c) = param_change(tree, channel, channel_state::PRESET, ParamValue::Int(-1)) {
        changes.push(c);
    }
    changes
}

fn is_macro(name: &str) -> bool {
    matches!(name, "channelDepth" | "channelSparkle" | "channelPunch")
}

fn param_edit(tree: &Node, channel: usize, name: &str, value: ParamValue) -> Vec<Change> {
    if is_macro(name) {
        macro_edit(tree, channel, name, value.as_f64())
    } else {
        processing_edit(tree, channel, name, value)
    }
}

/// Moves a band of the EQ to the position `x`, `y` of the plot (both from 0 to 1).
pub fn eq_move(tree: &Node, channel: usize, band: usize, x: f64, y: f64) -> Vec<Change> {
    let Some((_, frequency, gain, _)) = render::BANDS.get(band).copied() else { return Vec::new() };
    let (Some(fp), Some(gp)) = (processing::param(frequency), processing::param(gain)) else {
        return Vec::new();
    };
    let Some(path) = processing::scope_path(tree, Scope::Channel, channel) else { return Vec::new() };
    let (low, high) = fp.display_range();
    let target_f = plots::x_to_frequency(x).clamp(low, high);
    let target_g = plots::y_to_db(y, plots::EQ_DB);
    let mut changes: Vec<Change> =
        [processing::set_display(&path, fp, target_f), processing::set_display(&path, gp, target_g)]
            .into_iter()
            .flatten()
            .filter(|c| changes_value(tree, c))
            .collect();
    if !changes.is_empty() {
        changes.extend(follow_ups(tree, channel, Section::Eq));
    }
    changes
}

/// Widens (`direction` 1) or narrows (-1) a band of the EQ by one step of its Q.
pub fn eq_width(tree: &Node, channel: usize, band: usize, direction: i32) -> Vec<Change> {
    let Some((_, _, _, q)) = render::BANDS.get(band).copied() else { return Vec::new() };
    let Some(param) = processing::param(q) else { return Vec::new() };
    let Some(path) = processing::scope_path(tree, Scope::Channel, channel) else { return Vec::new() };
    let Some(current) = tree.at(&path).and_then(|n| param.read_display(n)) else { return Vec::new() };
    let factor: f64 = if direction > 0 { 1.0 / 1.15 } else { 1.15 };
    let mut next = ((current * factor) * 10.0).round() / 10.0;
    if (next - current).abs() < 0.05 {
        next = current + if direction > 0 { -0.1 } else { 0.1 };
    }
    let Some(change) = processing::set_display(&path, param, next.clamp(0.1, 10.0)) else {
        return Vec::new();
    };
    if !changes_value(tree, &change) {
        return Vec::new();
    }
    let mut changes = vec![change];
    changes.extend(follow_ups(tree, channel, Section::Eq));
    changes
}

/// Parses `AARRGGBB` or `RRGGBB`, with an optional `#`.
pub fn parse_hex(text: &str) -> Option<u32> {
    let text = text.trim().trim_start_matches('#');
    match text.len() {
        6 => inputs::parse_colour(&format!("ff{text}")),
        _ => inputs::parse_colour(text),
    }
}

/// Text of a processing value in the console's unit and with its rounding.
pub fn format_value(param: &processing::Param, raw: f64) -> String {
    param.format(raw)
}

fn listing(risks: &[openstentor_device::Risk]) -> String {
    risks.iter().map(openstentor_device::Risk::describe).collect::<Vec<_>>().join(" ")
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<ChannelsPage>();
    let weak = ui.as_weak();
    with_mut(ui, |s| {
        s.editor = Some(edit.clone());
        s.own = presets::list(&presets::dir());
    });
    page.set_can_browse(Picker::find().is_some());

    let w = weak.clone();
    with_mut(ui, |s| {
        s.live_timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
            let Some(ui) = w.upgrade() else { return };
            let stale = with(&w, |s| s.last_frame.is_none_or(|t| t.elapsed() > LIVE_TIMEOUT));
            let page = ui.global::<ChannelsPage>();
            if stale && page.get_live_known() {
                page.set_live_known(false);
                page.set_live_peak(0.0);
                page.set_live_hold(0.0);
                page.set_live_rms(0.0);
                page.set_live_db(-90.0);
            }
        });
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_rename(move |channel, name| {
        let (Some(ch), Some(ui), Some(tree)) = (channel_of(channel), w.upgrade(), last_tree(&w)) else {
            return;
        };
        if let Err(error) = crate::channel_names::of(&ui).rename(&tree, ch, &name) {
            say(&ui, ToastKind::Warning, tr!("The name could not be kept: {error}", error = error));
        }
        send(&e, |_| Vec::new());
        rerender(&ui);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_select(move |index| {
        let Some(ui) = w.upgrade() else { return };
        release_before(&w, &e);
        cancel_assist(&ui);
        let page = ui.global::<ChannelsPage>();
        page.set_selected(index.max(0));
        page.set_confirm_phantom(false);
        page.set_confirm_model(false);
        page.set_confirm_fix(-1);
        page.set_eq_selected(-1);
        rerender(&ui);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_source_selected(move |channel, index| {
        let (Some(ch), Some(ui), Some(tree)) = (channel_of(channel), w.upgrade(), last_tree(&w)) else {
            return;
        };
        match source_pick(&tree, ch, index) {
            Some(source) => arrange::make(&ui, &e, arrange::Pending::Source { channel: ch, source }, false),
            None => rerender(&ui),
        }
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_pair_requested(move |channel| {
        let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) else { return };
        arrange::make(&ui, &e, arrange::Pending::Pair { channel: ch }, false);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_source_confirmed(move || {
        if let Some(ui) = w.upgrade() {
            arrange::confirm(&ui, &e);
        }
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_model_selected(move |channel, index| {
        let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) else { return };
        let Some(kind) = usize::try_from(index).ok().and_then(|i| MicrophoneType::OFFERED.get(i).copied())
        else {
            return;
        };
        let Some(tree) = last_tree(&w) else { return };
        let Some(id) = inputs::channel_source(&tree, ch) else { return };
        let Some(plan) = inputs::microphone_type_plan(&tree, id, kind) else { return };
        if plan.risks.is_empty() {
            send_model(&w, &e, ch, id, kind);
        } else {
            let page = ui.global::<ChannelsPage>();
            page.set_confirm_model_text(listing(&plan.risks).into());
            page.set_model_pending(index);
            page.set_confirm_model(true);
        }
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_model_confirmed(move |channel, index| {
        let Some(ui) = w.upgrade() else { return };
        let (Some(ch), Some(kind)) = (
            channel_of(channel),
            usize::try_from(index).ok().and_then(|i| MicrophoneType::OFFERED.get(i).copied()),
        ) else {
            rerender(&ui);
            return;
        };
        let Some(id) = last_tree(&w).and_then(|t| inputs::channel_source(&t, ch)) else { return };
        send_model(&w, &e, ch, id, kind);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_gain_changed(move |channel, db| {
        let Some(ch) = channel_of(channel) else { return };
        let climb = with(&w, |s| s.climb.clone());
        record(
            &w,
            &e,
            format!("gain:{ch}"),
            tr!("gain of channel {channel}", channel = name_of(&w, ch)),
            move |tree| climbing(tree, ch, gain_change(tree, ch, db), &climb),
        );
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_gain_step(move |channel, delta| {
        let Some(ch) = channel_of(channel) else { return };
        let delta = delta.clamp(-1, 1);
        let climb = with(&w, |s| s.climb.clone());
        record(
            &w,
            &e,
            format!("gain:{ch}"),
            tr!("gain of channel {channel}", channel = name_of(&w, ch)),
            move |tree| {
                let Some(id) = inputs::channel_source(tree, ch) else { return Vec::new() };
                climbing(tree, ch, inputs::nudge_gain(tree, id, delta), &climb)
            },
        );
    });

    let w = weak.clone();
    page.on_assist_start(move |channel| {
        if let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) {
            assist_start(&ui, ch);
        }
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_assist_apply(move |channel| {
        if let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) {
            assist_apply(&ui, &e, ch);
        }
    });
    let w = weak.clone();
    page.on_assist_cancel(move || {
        if let Some(ui) = w.upgrade() {
            cancel_assist(&ui);
        }
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_phantom_changed(move |channel, on| {
        let Some(ch) = channel_of(channel) else { return };
        record(
            &w,
            &e,
            format!("phantom:{ch}"),
            tr!("48 V on channel {channel}", channel = name_of(&w, ch)),
            move |tree| {
                let Some(id) = inputs::channel_source(tree, ch) else { return Vec::new() };
                inputs::phantom_power_write(tree, id, on).into_iter().collect()
            },
        );
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_phase_changed(move |channel, flipped| {
        let Some(ch) = channel_of(channel) else { return };
        record(
            &w,
            &e,
            format!("phase:{ch}"),
            tr!("phase of channel {channel}", channel = name_of(&w, ch)),
            move |tree| {
                let Some(id) = inputs::channel_source(tree, ch) else { return Vec::new() };
                inputs::phase_flip_write(tree, id, flipped).into_iter().collect()
            },
        );
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_colour_changed(move |channel, text| {
        let (Some(ch), Some(argb)) = (channel_of(channel), parse_hex(&text)) else { return };
        send_colour(&w, &e, ch, argb);
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_palette_selected(move |channel, index| {
        let Some(ch) = channel_of(channel) else { return };
        let Some(tree) = last_tree(&w) else { return };
        let palette = render::palette(&render::sorted_inputs(&tree));
        let Some((argb, _)) = usize::try_from(index).ok().and_then(|i| palette.get(i).cloned()) else {
            return;
        };
        send_colour(&w, &e, ch, argb);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_bypass_changed(move |channel, on| {
        let Some(ch) = channel_of(channel) else { return };
        with_mut(&w, |s| {
            if s.before == Some(ch) {
                s.before = None;
            }
        });
        record(
            &w,
            &e,
            format!("bypass:{ch}"),
            tr!("voice processing of channel {channel}", channel = name_of(&w, ch)),
            move |tree| {
                param_change(tree, ch, "channelBypassProcessing", ParamValue::Bool(on)).into_iter().collect()
            },
        );
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_before_changed(move |channel, on| {
        let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) else { return };
        if on {
            let free = last_tree(&w).and_then(|t| flag_is(&t, ch, "channelBypassProcessing")) == Some(false);
            if !free {
                return;
            }
            with_mut(&w, |s| s.before = Some(ch));
            send(&e, move |tree| {
                param_change(tree, ch, "channelBypassProcessing", ParamValue::Bool(true))
                    .into_iter()
                    .collect()
            });
        } else {
            release_before(&w, &e);
        }
        ui.global::<ChannelsPage>().set_before(on);
        rerender(&ui);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_preset_selected(move |channel, index| {
        let Some(ch) = channel_of(channel) else { return };
        record(
            &w,
            &e,
            format!("preset:{ch}"),
            tr!("preset of channel {channel}", channel = name_of(&w, ch)),
            move |tree| preset_change(tree, ch, index),
        );
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_processor_toggled(move |channel, id, on| {
        let (Some(ch), Some(section)) = (channel_of(channel), render::section_by_id(id)) else { return };
        let Some(switch) = section.switch() else { return };
        let label = tr!(
            "{section} of channel {channel}",
            section = render::title(section),
            channel = name_of(&w, ch)
        );
        record(&w, &e, format!("switch:{ch}:{switch}"), label, move |tree| {
            processing_edit(tree, ch, switch, ParamValue::Bool(on))
        });
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_processor_reset(move |channel, id| {
        let (Some(ch), Some(section), Some(ui)) =
            (channel_of(channel), render::section_by_id(id), w.upgrade())
        else {
            return;
        };
        let label = tr!(
            "reset of {section} on channel {channel}",
            section = render::title(section),
            channel = name_of(&w, ch)
        );
        record(&w, &e, format!("reset:{ch}:{id}"), label, move |tree| {
            let mut changes = channel_state::reset(tree, ch, section);
            if !changes.is_empty() {
                changes.extend(follow_ups(tree, ch, section));
            }
            changes
        });
        say_undoable(&ui, tr!("{section} reset", section = render::title(section)));
    });
    let w = weak.clone();
    page.on_processor_copied(move |channel, id| {
        let (Some(ch), Some(section), Some(ui), Some(tree)) =
            (channel_of(channel), render::section_by_id(id), w.upgrade(), last_tree(&w))
        else {
            return;
        };
        let mut values = channel_state::capture(&tree, ch, &[section]);
        values.retain(|(n, _)| n != channel_state::EDITOR);
        let label = tr!(
            "{section} of channel {channel}",
            section = render::title(section),
            channel = name_of(&w, ch)
        );
        with_mut(&w, |s| s.clipboard = Some(Clip { label: label.clone(), values }));
        say(&ui, ToastKind::Info, tr!("Copied {label}", label = label));
        rerender(&ui);
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_processor_pasted(move |channel, id| {
        let (Some(ch), Some(section), Some(ui)) =
            (channel_of(channel), render::section_by_id(id), w.upgrade())
        else {
            return;
        };
        let Some(clip) = with(&w, |s| s.clipboard.clone()) else { return };
        let names: Vec<&str> = processing::section_params(section).map(|p| p.name).collect();
        let values: Values =
            clip.values.iter().filter(|(n, _)| names.contains(&n.as_str())).cloned().collect();
        if values.is_empty() {
            return;
        }
        let label = tr!(
            "paste of {section} on channel {channel}",
            section = render::title(section),
            channel = name_of(&w, ch)
        );
        record(&w, &e, format!("paste:{ch}:{id}"), label, move |tree| {
            channel_state::restore(tree, ch, &values)
        });
        say_undoable(
            &ui,
            tr!("Pasted {label} onto channel {channel}", label = clip.label, channel = name_of(&w, ch)),
        );
    });
    let w = weak.clone();
    page.on_channel_copied(move |channel| {
        let (Some(ch), Some(ui), Some(tree)) = (channel_of(channel), w.upgrade(), last_tree(&w)) else {
            return;
        };
        let values = channel_state::capture_with_preset(&tree, ch, &channel_state::SOUND_SECTIONS);
        let label = tr!("the sound of channel {channel}", channel = name_of(&w, ch));
        with_mut(&w, |s| s.clipboard = Some(Clip { label: label.clone(), values }));
        say(&ui, ToastKind::Info, tr!("Copied {label}", label = label));
        rerender(&ui);
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_channel_pasted(move |channel| {
        let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) else { return };
        let Some(clip) = with(&w, |s| s.clipboard.clone()) else { return };
        let values = clip.values.clone();
        record(
            &w,
            &e,
            format!("paste:{ch}"),
            tr!("paste on channel {channel}", channel = name_of(&w, ch)),
            move |tree| channel_state::restore(tree, ch, &values),
        );
        say_undoable(
            &ui,
            tr!("Pasted {label} onto channel {channel}", label = clip.label, channel = name_of(&w, ch)),
        );
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_param_toggled(move |channel, name, on| {
        let Some(ch) = channel_of(channel) else { return };
        let name = name.to_string();
        let label = tr!(
            "{parameter} of channel {channel}",
            parameter = param_label(&name).to_lowercase(),
            channel = name_of(&w, ch)
        );
        record(&w, &e, format!("param:{ch}:{name}"), label, move |tree| {
            processing_edit(tree, ch, &name, ParamValue::Bool(on))
        });
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_param_moved(move |channel, name, raw| {
        let Some(ch) = channel_of(channel) else { return };
        let name = name.to_string();
        let raw = f64::from(raw);
        let label = tr!(
            "{parameter} of channel {channel}",
            parameter = param_label(&name).to_lowercase(),
            channel = name_of(&w, ch)
        );
        record(&w, &e, format!("param:{ch}:{name}"), label, move |tree| {
            param_edit(tree, ch, &name, ParamValue::Float(raw))
        });
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_param_text(move |channel, name, typed| {
        let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) else { return };
        let name = name.to_string();
        let Some(raw) = processing::param(&name).and_then(|p| p.parse(&typed)) else {
            say(
                &ui,
                ToastKind::Warning,
                tr!("\"{typed}\" is not a value for this setting. Type a number, with its unit if you like, such as 120 Hz.", typed = typed),
            );
            rerender(&ui);
            return;
        };
        let label = tr!("{parameter} of channel {channel}", parameter = param_label(&name).to_lowercase(), channel = name_of(&w, ch));
        record(&w, &e, format!("param:{ch}:{name}"), label, move |tree| {
            param_edit(tree, ch, &name, ParamValue::Float(raw))
        });
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_eq_moved(move |channel, band, x, y| {
        let (Some(ch), Ok(band)) = (channel_of(channel), usize::try_from(band)) else { return };
        let (x, y) = (f64::from(x), f64::from(y));
        record(
            &w,
            &e,
            format!("eq:{ch}:{band}"),
            tr!("EQ of channel {channel}", channel = name_of(&w, ch)),
            move |tree| eq_move(tree, ch, band, x, y),
        );
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_eq_scrolled(move |channel, band, direction| {
        let (Some(ch), Ok(band)) = (channel_of(channel), usize::try_from(band)) else { return };
        record(
            &w,
            &e,
            format!("eq:{ch}:{band}:q"),
            tr!("EQ of channel {channel}", channel = name_of(&w, ch)),
            move |tree| eq_width(tree, ch, band, direction),
        );
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_finding_fixed(move |channel, index| {
        let (Some(ch), Some(ui), Ok(i)) = (channel_of(channel), w.upgrade(), usize::try_from(index)) else {
            return;
        };
        let Some(fix) = with(&w, |s| s.findings.get(i).and_then(|f| f.fix.clone())) else { return };
        match fix {
            Fix::MeasureGain => assist_start(&ui, ch),
            Fix::Apply { plan, .. } if plan.risks.is_empty() => apply_fix(&ui, &e, ch, i),
            Fix::Apply { plan, .. } => {
                let page = ui.global::<ChannelsPage>();
                page.set_confirm_fix_text(listing(&plan.risks).into());
                page.set_confirm_fix(index);
            }
        }
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_finding_confirmed(move |channel, index| {
        let (Some(ch), Some(ui), Ok(i)) = (channel_of(channel), w.upgrade(), usize::try_from(index)) else {
            return;
        };
        apply_fix(&ui, &e, ch, i);
    });

    let (w, e) = (weak.clone(), edit.clone());
    page.on_undo(move || {
        if let Some(ui) = w.upgrade() {
            step_history(&ui, &e, true, false);
        }
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_redo(move || {
        if let Some(ui) = w.upgrade() {
            step_history(&ui, &e, false, false);
        }
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_step_confirmed(move |redo| {
        if let Some(ui) = w.upgrade() {
            step_history(&ui, &e, !redo, true);
        }
    });
    let e = edit.clone();
    super::on_toast_action(ui, super::ToastOwner::Channels, move |ui| {
        if ui.global::<Ui>().get_toast_action().as_str() == super::undo_action() {
            step_history(ui, &e, true, false);
        }
    });

    handles::wire(ui, &edit);
    arrange::wire(ui, &edit);
    wire_presets(ui, &weak, &edit);
}

fn send_colour(at: &impl At, edit: &Editor, channel: usize, argb: u32) {
    record(
        at,
        edit,
        format!("colour:{channel}"),
        tr!("colour of channel {channel}", channel = name_of(at, channel)),
        move |tree| {
            let Some(id) = inputs::channel_source(tree, channel) else { return Vec::new() };
            inputs::colour_write(tree, id, argb).into_iter().collect()
        },
    );
}

fn send_model(at: &impl At, edit: &Editor, channel: usize, id: i64, kind: MicrophoneType) {
    record(
        at,
        edit,
        format!("model:{channel}"),
        tr!("microphone of channel {channel}", channel = name_of(at, channel)),
        move |tree| inputs::microphone_type_plan(tree, id, kind).map(|p| p.changes).unwrap_or_default(),
    );
}

fn apply_fix(ui: &AppWindow, edit: &Editor, channel: usize, index: usize) {
    let Some(Fix::Apply { label, plan }) = with(ui, |s| s.findings.get(index).and_then(|f| f.fix.clone()))
    else {
        return;
    };
    let changes = plan.changes;
    let text =
        tr!("{action} on channel {channel}", action = label.to_lowercase(), channel = name_of(ui, channel));
    record(ui, edit, format!("fix:{channel}:{index}"), text, move |_| changes);
    say_undoable(ui, label);
}

/// Takes a step of the history back, or makes it again. When it would turn 48 V on, raise a gain by a
/// lot or bring a source where it is heard at once, the user is asked first; `answered` says that they
/// were and accepted. A step that would put a source on two channels is left alone: the console was
/// changed since.
fn step_history(ui: &AppWindow, edit: &Editor, undo: bool, answered: bool) {
    let Some(tree) = last_tree(ui) else { return };
    if arrange::retrace(ui, edit, undo, answered) {
        return;
    }
    let history = with(ui, |s| s.history.clone());
    let Some(changes) = history.lock().ok().and_then(|h| h.peek(undo).map(<[Change]>::to_vec)) else {
        return;
    };
    let (now, then) = (Arrangement::of(&tree), Arrangement::of(&mixes::carried_out(&tree, &changes)));
    if now.check().is_ok() && then.check().is_err() {
        return arrange::left_alone(ui, undo);
    }
    let risks = inputs::risks_of(&tree, &changes);
    let heard = arrange::heard(ui, &tree, &now, &then);
    let told = arrange::accepted(ui, &heard, answered);
    if told && (answered || risks.is_empty()) {
        return take_step(ui, edit, undo);
    }
    let mut question = Vec::new();
    if !risks.is_empty() {
        question.push(listing(&risks));
    }
    if !heard.is_empty() {
        question.push(arrange::question(ui, &tree, &then, &heard, answered));
    }
    ask_step(ui, undo, &question.join("\n\n"));
}

/// Asks before a step of the history, on the page that can show the question: the step may have been
/// asked for from the message of another one.
fn ask_step(ui: &AppWindow, undo: bool, question: &str) {
    ui.set_page(ui.global::<Pages>().get_channels());
    let page = ui.global::<ChannelsPage>();
    page.set_confirm_step_text(question.into());
    page.set_confirm_step_redo(!undo);
    page.set_confirm_step(true);
}

/// Asks before a source arrives where it is heard at once, on the page that shows the question: the
/// choice may have been made on the Console page.
fn ask_source(ui: &AppWindow, question: &str) {
    ui.set_page(ui.global::<Pages>().get_channels());
    let page = ui.global::<ChannelsPage>();
    page.set_confirm_source_text(question.into());
    page.set_confirm_source(true);
}

fn take_step(ui: &AppWindow, edit: &Editor, undo: bool) {
    let step = with(ui, |s| s.history.lock().ok().and_then(|mut h| if undo { h.undo() } else { h.redo() }));
    let Some((changes, label)) = step else { return };
    send(edit, move |_| changes);
    say(
        ui,
        ToastKind::Info,
        if undo { tr!("Undone: {label}", label = label) } else { tr!("Redone: {label}", label = label) },
    );
    rerender(ui);
}

fn release_before(at: &impl At, edit: &Editor) {
    let Some(channel) = with_mut(at, |s| s.before.take()) else { return };
    send(edit, move |tree| {
        param_change(tree, channel, "channelBypassProcessing", ParamValue::Bool(false)).into_iter().collect()
    });
}

fn wire_presets(ui: &AppWindow, weak: &WeakWindow, edit: &Editor) {
    let page = ui.global::<ChannelsPage>();
    let w = weak.clone();
    page.on_preset_saved(move |channel, name| {
        let (Some(ch), Some(ui), Some(tree)) = (channel_of(channel), w.upgrade(), last_tree(&w)) else {
            return;
        };
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let values = channel_state::capture(&tree, ch, &channel_state::SOUND_SECTIONS);
        let message = match presets::save(&presets::dir(), &presets::to_file(&name, &values)) {
            Ok(_) => tr!("Saved \"{name}\".", name = name),
            Err(e) => tr!("Could not save the preset: {error}", error = e),
        };
        refresh_own(&ui, message);
    });
    let (w, e) = (weak.clone(), edit.clone());
    page.on_preset_applied(move |channel, index| {
        let (Some(ch), Some(ui)) = (channel_of(channel), w.upgrade()) else { return };
        let Some(entry) = usize::try_from(index).ok().and_then(|i| with(&w, |s| s.own.get(i).cloned()))
        else {
            return;
        };
        match presets::read(&entry.path) {
            Ok(file) => {
                let values = presets::to_values(&file);
                let label = tr!(
                    "preset \"{name}\" on channel {channel}",
                    name = entry.name,
                    channel = name_of(&w, ch)
                );
                record(&w, &e, format!("own:{ch}"), label, move |tree| {
                    channel_state::restore(tree, ch, &values)
                });
                say_undoable(
                    &ui,
                    tr!(
                        "Applied \"{name}\" to channel {channel}",
                        name = entry.name,
                        channel = name_of(&w, ch)
                    ),
                );
            }
            Err(e) => refresh_own(&ui, tr!("Could not read the preset: {error}", error = e)),
        }
    });
    let w = weak.clone();
    page.on_preset_deleted(move |index| {
        let Some(ui) = w.upgrade() else { return };
        let Some(entry) = usize::try_from(index).ok().and_then(|i| with(&w, |s| s.own.get(i).cloned()))
        else {
            return;
        };
        let message = match presets::delete(&presets::dir(), &entry.path) {
            Ok(()) => tr!("Deleted \"{name}\".", name = entry.name),
            Err(e) => tr!("Could not delete the preset: {error}", error = e),
        };
        refresh_own(&ui, message);
    });
    let w = weak.clone();
    page.on_preset_exported(move |index| {
        let Some(entry) = usize::try_from(index).ok().and_then(|i| with(&w, |s| s.own.get(i).cloned()))
        else {
            return;
        };
        let w = w.clone();
        std::thread::spawn(move || {
            let request = Request::SavePreset { name: format!("{}.json", entry.name) };
            let Some(destination) = Picker::find().and_then(|p| p.ask_one(&request)) else { return };
            let message = match presets::export(&entry.path, &destination) {
                Ok(()) => tr!("Exported \"{name}\".", name = entry.name),
                Err(e) => tr!("Could not export the preset: {error}", error = e),
            };
            let _ = w.upgrade_in_event_loop(move |ui| refresh_own(&ui, message));
        });
    });
    let w = weak.clone();
    page.on_preset_imported(move || {
        let w = w.clone();
        std::thread::spawn(move || {
            let Some(source) = Picker::find().and_then(|p| p.ask_one(&Request::OpenPreset)) else { return };
            let message = match presets::import(&presets::dir(), &source) {
                Ok((_, name)) => tr!("Imported \"{name}\".", name = name),
                Err(e) => tr!("Could not import the preset: {error}", error = e),
            };
            let _ = w.upgrade_in_event_loop(move |ui| refresh_own(&ui, message));
        });
    });
    let w = weak.clone();
    page.on_presets_folder_opened(move || {
        let Some(ui) = w.upgrade() else { return };
        if let Err(e) = crate::paths::open_folder(&presets::dir()) {
            refresh_own(&ui, tr!("The folder could not be opened: {error}", error = e));
        }
    });
}

fn refresh_own(ui: &AppWindow, message: String) {
    with_mut(ui, |s| {
        s.own = presets::list(&presets::dir());
        s.message = message;
    });
    rerender(ui);
}

fn fraction(db: f32) -> f32 {
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// The console is no longer on screen: what only lasts while it is watched ends.
pub fn hidden(ui: &AppWindow) {
    let editor = with(ui, |s| s.editor.clone());
    if let Some(editor) = editor {
        release_before(ui, &editor);
    }
    ui.global::<ChannelsPage>().set_before(false);
}

/// Shows the level of the selected channel, collects it for the gain assistant and notices
/// clipping.
pub fn meters(ui: &AppWindow, frame: &MeterFrame) {
    let page = ui.global::<ChannelsPage>();
    let Ok(selected) = usize::try_from(page.get_selected()) else { return };
    let Some(level) = frame.strips.get(selected).copied() else { return };
    let now = Instant::now();
    let (flipped, holding) = with_mut(ui, |s| {
        s.last_frame = Some(now);
        let was = s.clip_until.is_some_and(|t| t > now);
        if level.clip {
            s.clip_until = Some(now + CLIP_HOLD);
        }
        let is = s.clip_until.is_some_and(|t| t > now);
        if let Some(Assist { channel, phase: Phase::Listening { acc, .. } }) = &mut s.assist
            && *channel == selected
        {
            acc.push(level.peak_db, level.rms_db, level.clip);
        }
        (was != is, s.before.is_some())
    });
    if holding && ui.get_page() != ui.global::<Pages>().get_channels() {
        let editor = with(ui, |s| s.editor.clone());
        if let Some(editor) = editor {
            release_before(ui, &editor);
        }
    }
    if !page.get_live_known() {
        page.set_live_known(true);
    }
    let moved = |current: f32, next: f32| (current - next).abs() > 0.002;
    let (peak, hold, rms) = (fraction(level.peak_db), fraction(level.hold_db), fraction(level.rms_db));
    if moved(page.get_live_peak(), peak) {
        page.set_live_peak(peak);
    }
    if moved(page.get_live_hold(), hold) {
        page.set_live_hold(hold);
    }
    if moved(page.get_live_rms(), rms) {
        page.set_live_rms(rms);
    }
    if page.get_live_clip() != level.clip {
        page.set_live_clip(level.clip);
    }
    if (page.get_live_db() - level.peak_db).abs() > 0.05 {
        page.set_live_db(level.peak_db);
    }
    let reading = if level.peak_db > -89.0 {
        tr!("{level} dB", level = i18n::decimal(f64::from(level.peak_db), 0))
    } else {
        tr!("–")
    };
    if page.get_live_text() != reading.as_str() {
        page.set_live_text(reading.into());
    }
    if flipped && let Some(tree) = last_tree(ui) {
        render::render_findings(ui, &page, &tree, selected);
    }
}

fn set_assist(ui: &AppWindow, state: i32, text: impl Into<String>, progress: f32, can_apply: bool) {
    let page = ui.global::<ChannelsPage>();
    page.set_assist_state(state);
    page.set_assist_text(text.into().into());
    page.set_assist_progress(progress);
    page.set_assist_can_apply(can_apply);
}

/// Forgets what was about the console that was connected: its history, the questions about it and
/// the gain being set. A "before" that was being listened to ends as soon as the same console is
/// back. The clipboard holds values by name, so it stays.
pub fn forget(ui: &AppWindow) {
    with_mut(ui, |s| {
        let console = s.last.take().as_ref().and_then(identity);
        if let Some(channel) = s.before.take() {
            s.left_before = console.map(|c| (channel, c));
        }
        s.findings.clear();
        s.measures.clear();
        if let Ok(mut history) = s.history.lock() {
            history.clear();
        }
    });
    cancel_assist(ui);
    arrange::forgotten(ui);
    let page = ui.global::<ChannelsPage>();
    page.set_before(false);
    page.set_can_undo(false);
    page.set_can_redo(false);
    page.set_confirm_step(false);
    page.set_confirm_source(false);
    page.set_confirm_phantom(false);
    page.set_confirm_model(false);
    page.set_confirm_fix(-1);
}

fn cancel_assist(ui: &AppWindow) {
    with_mut(ui, |s| {
        s.assist = None;
        s.listen_timer.stop();
        s.step_timer.stop();
    });
    set_assist(ui, 0, "", 0.0, false);
}

/// Starts listening to the channel for [`LISTEN`], to suggest a gain.
pub fn assist_start(ui: &AppWindow, channel: usize) {
    if !ui.global::<ChannelsPage>().get_live_known() {
        return;
    }
    with_mut(ui, |s| {
        s.step_timer.stop();
        s.assist = Some(Assist {
            channel,
            phase: Phase::Listening { started: Instant::now(), acc: Accumulator::new() },
        });
    });
    set_assist(ui, 1, tr!("Speak normally for 5 seconds."), 0.0, false);
    let weak = ui.as_weak();
    with_mut(ui, |s| {
        s.listen_timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
            if let Some(ui) = weak.upgrade() {
                assist_tick(&ui);
            }
        });
    });
}

fn assist_tick(ui: &AppWindow) {
    let elapsed = with(ui, |s| match &s.assist {
        Some(Assist { phase: Phase::Listening { started, .. }, .. }) => Some(started.elapsed()),
        _ => None,
    });
    let Some(elapsed) = elapsed else {
        with_mut(ui, |s| s.listen_timer.stop());
        return;
    };
    if elapsed < LISTEN {
        let left = (LISTEN - elapsed).as_secs() + 1;
        let text = tr!("Speak normally, {left} more seconds.", left = left);
        set_assist(ui, 1, text, elapsed.as_secs_f32() / LISTEN.as_secs_f32(), false);
        return;
    }
    assist_finish(ui);
}

fn assist_finish(ui: &AppWindow) {
    let (channel, measure) = with_mut(ui, |s| {
        s.listen_timer.stop();
        match s.assist.take() {
            Some(Assist { channel, phase: Phase::Listening { acc, .. } }) => (Some(channel), acc.finish()),
            other => {
                s.assist = other;
                (None, None)
            }
        }
    });
    let Some(channel) = channel else { return };
    let Some(measure) = measure else {
        let text =
            tr!("Too few readings arrived to measure. Check that the console's audio reaches this computer.");
        set_assist(ui, 2, text, 1.0, false);
        return;
    };
    let Some(tree) = last_tree(ui) else { return };
    let Some(input) = inputs::channel_source(&tree, channel).and_then(|id| inputs::input(&tree, id)) else {
        return;
    };
    let (Some(stage), Some(current)) = (input.gain_stage(), input.gain()) else { return };
    let suggestion = advice::suggest(&measure, i32::try_from(current).unwrap_or(0), &stage.range());
    with_mut(ui, |s| {
        s.measures.insert(channel, measure);
    });
    let peak = measure.peak_db;
    let (text, can_apply) = match suggestion.verdict {
        Verdict::Silent => (
            tr!(
                "Nothing was heard. Check that the microphone is plugged in, that the channel is not muted and that its fader is up."
            ),
            false,
        ),
        Verdict::Good => (
            tr!(
                "Your voice peaks at {peak} dB, inside the zone. The gain stays at {gain} dB.",
                peak = i18n::decimal(peak, 0),
                gain = suggestion.from_db
            ),
            false,
        ),
        Verdict::Raise | Verdict::Lower => {
            let mut sentences = vec![tr!("Your voice peaks at {peak} dB.", peak = i18n::decimal(peak, 0))];
            if measure.clipped {
                sentences.push(tr!("The level reached full scale."));
            }
            let (from, to, change) =
                (suggestion.from_db, suggestion.to_db, format!("{:+}", suggestion.delta_db()));
            sentences.push(if suggestion.verdict == Verdict::Raise {
                tr!(
                    "Raise the gain from {from} to {to} dB ({change} dB)?",
                    from = from,
                    to = to,
                    change = change
                )
            } else {
                tr!(
                    "Lower the gain from {from} to {to} dB ({change} dB)?",
                    from = from,
                    to = to,
                    change = change
                )
            });
            if suggestion.delta_db().abs() > advice::STEP_LIMIT_DB {
                sentences.push(tr!("It is done {step} dB at a time.", step = advice::STEP_LIMIT_DB));
            }
            (sentences.join(" "), true)
        }
    };
    with_mut(ui, |s| s.assist = Some(Assist { channel, phase: Phase::Review { suggestion } }));
    set_assist(ui, 2, text, 1.0, can_apply);
    render::render_findings(ui, &ui.global::<ChannelsPage>(), &tree, channel);
}

/// Applies the gain the assistant suggested, a few dB at a time.
pub fn assist_apply(ui: &AppWindow, edit: &Editor, channel: usize) {
    let target = with_mut(ui, |s| match &s.assist {
        Some(Assist { channel: c, phase: Phase::Review { suggestion } }) if *c == channel => {
            let (target, current) = (suggestion.to_db, suggestion.from_db);
            s.assist = Some(Assist { channel, phase: Phase::Applying { target, current } });
            Some(target)
        }
        _ => None,
    });
    let Some(target) = target else { return };
    set_assist(
        ui,
        3,
        tr!("Setting the gain to {target} dB, a few dB at a time.", target = target),
        1.0,
        false,
    );
    assist_step(ui, edit);
    let (weak, edit) = (ui.as_weak(), edit.clone());
    with_mut(ui, |s| {
        s.step_timer.start(TimerMode::Repeated, STEP_PAUSE, move || {
            if let Some(ui) = weak.upgrade() {
                assist_step(&ui, &edit);
            }
        });
    });
}

fn assist_step(ui: &AppWindow, edit: &Editor) {
    let next = with_mut(ui, |s| match &mut s.assist {
        Some(Assist { channel, phase: Phase::Applying { target, current } }) => {
            let step = advice::next_step(*current, *target, advice::STEP_LIMIT_DB);
            if let Some(n) = step {
                *current = n;
            }
            Some((*channel, *target, step))
        }
        _ => None,
    });
    let Some((channel, target, step)) = next else {
        with_mut(ui, |s| s.step_timer.stop());
        return;
    };
    match step {
        Some(db) => {
            let label = tr!("gain of channel {channel} by the assistant", channel = name_of(ui, channel));
            record(ui, edit, format!("assist:{channel}"), label, move |tree| {
                let Some(id) = inputs::channel_source(tree, channel) else { return Vec::new() };
                inputs::gain_write(tree, id, db).into_iter().collect()
            });
        }
        None => {
            with_mut(ui, |s| {
                s.assist = None;
                s.step_timer.stop();
            });
            set_assist(ui, 0, "", 0.0, false);
            say_undoable(ui, tr!("Gain set to {target} dB", target = target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::processing::Section;

    #[test]
    fn hex_colours_are_parsed() {
        assert_eq!(parse_hex("#00ff00"), Some(0xff00_ff00));
        assert_eq!(parse_hex("8000FF00"), Some(0x8000_ff00));
        assert_eq!(parse_hex("00ff0"), None);
    }

    #[test]
    fn channels_are_labelled_like_the_console() {
        assert_eq!(channel_label_for(0, 6), "1");
        assert_eq!(channel_label_for(6, 6), "V1");
        assert_eq!(channel_label_for(4, 4), "V1");
        assert_eq!(channel_label_for(3, 4), "4");
    }

    #[test]
    fn labels_are_readable() {
        assert_eq!(param_label("compressorThreshold"), "Threshold");
        assert_eq!(param_label("eqLowGain"), "Low gain");
        assert_eq!(param_label("eqMidBell"), "Mid frequency");
        assert_eq!(param_label("hpfFrequency"), "Frequency");
        assert_eq!(param_label("channelDepth"), "Depth");
        assert_eq!(param_label("reverbLowCut"), "Low cut");
    }

    #[test]
    fn sections_have_stable_ids() {
        for section in Section::ALL {
            assert_eq!(render::section_by_id(render::section_id(section)), Some(section));
        }
        assert_eq!(render::section_id(Section::Simple), 2, "the voice section of the page reads id 2");
        assert!(render::section_by_id(-1).is_none() && render::section_by_id(99).is_none());
    }

    #[test]
    fn pairs_are_not_in_the_source_list_unless_played() {
        let tree = openstentor_device::SimulatedConsole::realistic().tree.expect("tree");
        let offered = render::source_choices(&tree, 0);
        assert!(!offered.contains(&4), "pairs are made with the link button");
        assert!(offered.contains(&0) && offered.contains(&7));
    }
}
