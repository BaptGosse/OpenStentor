//! The Computer page: what the computer's audio worker reports, shown against the console's own
//! channels, and what the user does about it.

use openstentor_i18n::{self as i18n, tr, trn};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use openstentor_computer::combined::DEEPFILTER_HINT;
use openstentor_computer::console::{CaptureChannel, PlaybackChannel};
use openstentor_computer::fold;
use openstentor_computer::system::Routing;
use openstentor_device::channel_names::ChannelNames;
use openstentor_device::controls;
use openstentor_device::inputs::{self, Source};
use openstentor_device::layout::Layout;
use openstentor_protocol::Node;
use slint::{
    Color, ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel,
};

use super::computer_sources;
use super::pad_actions::Output;
use crate::channel_sources::{Row, State};
use crate::computer::{
    AppView, CombinedStatus, Command, ComputerState, Installed, Lane, Level, ListenView, OfferView,
    PresetPreview, RecipeCheck, RecipeRequest, SourceChoice, SourceId, SourceKind, Update,
};
use crate::meters::Source as MeterSource;
use crate::pages::settings::open_url;
use crate::platform::now_playing::{self, Player, Watch};
use crate::prefs::{self, Preferences};
use crate::window::At;
use crate::{
    AppItem, AppWindow, CombinedItem, ComputerPage, FindingItem, GuestItem, ListenItem, OfferItem, Pages,
    PickItem, PresetItem, PreviewItem, RuleItem, ToastKind, Ui,
};

/// How long what the user just did is shown before the computer is believed again.
const HOLD: Duration = Duration::from_millis(1600);

/// More applications than this and the Playback tab offers a search.
const SEARCH_FROM: usize = 8;

/// `ComputerPage.phase` where the system chooses where applications play.
const ELSEWHERE: i32 = 4;

/// What the console says about one fader.
#[derive(Clone, Debug, PartialEq)]
pub struct FaderInfo {
    pub channel: CaptureChannel,
    /// As printed on the console: `4` or `V2`.
    pub label: String,
    pub source: String,
    pub colour: Option<u32>,
    pub microphone: bool,
    pub pads: bool,
}

/// What the console says about one playback channel of the computer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaneInfo {
    pub fader: Option<String>,
    pub colour: Option<u32>,
}

/// The console's faders and what carries each channel, read from its state tree.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsoleLayout {
    pub lanes: Vec<(PlaybackChannel, LaneInfo)>,
    pub faders: Vec<FaderInfo>,
}

fn source_id(channel: PlaybackChannel) -> i64 {
    match channel {
        PlaybackChannel::System => Source::Usb1.id(),
        PlaybackChannel::Chat => Source::Usb1Chat.id(),
        PlaybackChannel::Game => Source::Virtual(1).id(),
        PlaybackChannel::Music => Source::Virtual(2).id(),
        PlaybackChannel::VirtualA => Source::Virtual(3).id(),
        PlaybackChannel::VirtualB => Source::Virtual(4).id(),
    }
}

fn colour_of(all: &[inputs::Input], id: i64) -> Option<u32> {
    all.iter().find(|i| i.id == id).and_then(|i| i.colour).filter(|c| c & 0x00ff_ffff != 0)
}

/// What the console shows for each fader, by the channel of the multitrack that carries it: the
/// given name or the name of its source, empty when the fader carries nothing.
pub fn offer_names(tree: &Node, names: &ChannelNames) -> Vec<(MeterSource, String)> {
    let layout = Layout::of(tree);
    controls::strips(tree)
        .iter()
        .filter_map(|strip| {
            let source = if strip.index < layout.physical_faders {
                MeterSource::Fader(u8::try_from(strip.index + 1).ok()?)
            } else {
                MeterSource::VirtualFader(u8::try_from(strip.index - layout.physical_faders + 1).ok()?)
            };
            let carries = strip.source.map(Source::from_id).is_some_and(|s| s != Source::None);
            Some((source, if carries { names.shown(tree, &layout, strip.index) } else { String::new() }))
        })
        .collect()
}

/// Which fader carries each playback channel, with the console's names and colours.
pub fn layout_of(tree: &Node, names: &ChannelNames) -> ConsoleLayout {
    let strips = controls::strips(tree);
    let layout = Layout::of(tree);
    let all = inputs::inputs(tree);
    let physical = layout.physical_faders;
    let faders: Vec<FaderInfo> = strips
        .iter()
        .filter_map(|strip| {
            let channel = if strip.index < physical {
                u8::try_from(strip.index + 1)
                    .ok()
                    .filter(|n| (1..=6).contains(n))
                    .map(CaptureChannel::Fader)?
            } else {
                u8::try_from(strip.index - physical + 1)
                    .ok()
                    .filter(|n| (1..=3).contains(n))
                    .map(CaptureChannel::VirtualFader)?
            };
            let source = strip.source.map(Source::from_id).filter(|s| *s != Source::None);
            Some(FaderInfo {
                channel,
                label: if strip.is_virtual {
                    format!("V{}", strip.index - physical + 1)
                } else {
                    (strip.index + 1).to_string()
                },
                source: source.map(|_| names.shown(tree, &layout, strip.index)).unwrap_or_default(),
                colour: strip.source.and_then(|id| colour_of(&all, id)),
                microphone: source
                    .is_some_and(|s| s.is_microphone_input() || matches!(s, Source::Wireless(_))),
                pads: source == Some(Source::Pads),
            })
        })
        .collect();
    let lanes = PlaybackChannel::ALL
        .into_iter()
        .map(|channel| {
            let id = source_id(channel);
            let strip = strips.iter().find(|s| s.source == Some(id));
            let fader = strip.map(|s| {
                if s.is_virtual {
                    format!("V{}", s.index.saturating_sub(physical) + 1)
                } else {
                    (s.index + 1).to_string()
                }
            });
            (channel, LaneInfo { fader, colour: colour_of(&all, id) })
        })
        .collect();
    ConsoleLayout { lanes, faders }
}

#[derive(Default)]
struct Held {
    lane: HashMap<String, (usize, Instant)>,
    volume: HashMap<String, (f32, Instant)>,
    mute: HashMap<String, (bool, Instant)>,
    source: HashMap<String, (usize, Instant)>,
}

fn fresh<T: Copy>(map: &HashMap<String, (T, Instant)>, key: &str) -> Option<T> {
    map.get(key).filter(|(_, at)| at.elapsed() < HOLD).map(|(v, _)| *v)
}

#[derive(Default)]
struct Form {
    microphones: Vec<(CaptureChannel, bool)>,
    pads: Option<CaptureChannel>,
    pads_on: bool,
    noise_available: bool,
    noise_on: bool,
}

#[derive(Default)]
struct Memory {
    state: Option<ComputerState>,
    layout: ConsoleLayout,
    held: Held,
    form: Form,
    images: HashMap<usize, Image>,
    send: Option<Sender<Command>>,
    unfolded: HashSet<usize>,
    offered_names: Option<Vec<(MeterSource, String)>>,
    watch: Option<Watch>,
    players: Vec<Player>,
}

fn with<R>(at: &impl At, f: impl FnOnce(&mut Memory) -> R) -> R {
    f(&mut at.state::<Memory>().borrow_mut())
}

fn rgb(argb: u32) -> Color {
    Color::from_rgb_u8((argb >> 16) as u8, (argb >> 8) as u8, argb as u8)
}

fn put_rows<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    if let Some(model) = current.as_any().downcast_ref::<VecModel<T>>()
        && model.row_count() == rows.len()
    {
        for (i, row) in rows.into_iter().enumerate() {
            if model.row_data(i).as_ref() != Some(&row) {
                model.set_row_data(i, row);
            }
        }
        return;
    }
    set(ModelRc::new(VecModel::from(rows)));
}

/// Puts the applications that play nothing after the others, and counts them.
fn quiet_last(items: &mut [GuestItem]) -> i32 {
    items.sort_by_key(|g| !(g.active || g.routed));
    items.iter().filter(|g| !(g.active || g.routed)).count() as i32
}

fn letter(name: &str) -> SharedString {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_default()
        .into()
}

fn lane_note(state: &ComputerState) -> String {
    match &state.console {
        None => tr!("No console"),
        Some(c) if !c.routing && c.mode != "dynamic multitrack" => tr!("Not in this mode"),
        Some(c) if !c.routing => tr!("Card profile"),
        Some(_) => tr!("Not listed"),
    }
}

/// What the board shows of one lane: how many applications, and what happens to the silent ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shape {
    count: usize,
    silent: usize,
    foldable: bool,
    unfolded: bool,
}

/// Puts the applications in the order of the board, playing first, and hides the silent ones of a
/// lane that has too many; says what each lane then holds. `filtering` shows every match.
fn arranged(
    mut items: Vec<AppItem>,
    lanes: usize,
    unfolded: &HashSet<usize>,
    filtering: bool,
) -> (Vec<AppItem>, Vec<Shape>) {
    fold::playing_first(&mut items, |a| a.active, |a| a.name.to_string());
    let mut shapes = vec![Shape::default(); lanes];
    let mut folded = vec![false; lanes];
    for (lane, shape) in shapes.iter_mut().enumerate() {
        let on_it = items.iter().filter(|a| a.lane as usize == lane);
        let (count, silent) = on_it.fold((0, 0), |(n, q), a| (n + 1, q + usize::from(!a.active)));
        let folding = fold::folding(silent, unfolded.contains(&lane), filtering);
        folded[lane] = folding.folded;
        *shape = Shape {
            count,
            silent,
            foldable: folding.foldable,
            unfolded: folding.foldable && !folding.folded,
        };
    }
    for item in &mut items {
        item.hidden = !item.active && folded.get(item.lane as usize).copied().unwrap_or(false);
    }
    (items, shapes)
}

fn lanes(memory: &Memory, state: &ComputerState, shapes: &[Shape]) -> Vec<crate::Lane> {
    let shape = |i: usize| shapes.get(i).copied().unwrap_or_default();
    let mut out = vec![crate::Lane {
        name: tr!("Other outputs").into(),
        fader: state.default_output.as_str().into(),
        label: SharedString::default(),
        colour: Color::default(),
        has_colour: false,
        available: true,
        note: SharedString::default(),
        count: shape(0).count as i32,
        silent_count: if shape(0).foldable { shape(0).silent as i32 } else { 0 },
        unfolded: shape(0).unfolded,
        band: true,
    }];
    for (n, channel) in PlaybackChannel::ALL.into_iter().enumerate() {
        let info = memory
            .layout
            .lanes
            .iter()
            .find(|(c, _)| *c == channel)
            .map(|(_, i)| i.clone())
            .unwrap_or_default();
        let available = state.console.as_ref().is_some_and(|c| c.routing && c.available.contains(&channel));
        let shape = shape(n + 1);
        out.push(crate::Lane {
            name: channel.display_name().into(),
            fader: info.fader.as_ref().map(|f| tr!("Fader {fader}", fader = f)).unwrap_or_default().into(),
            label: info.fader.clone().unwrap_or_default().into(),
            colour: info.colour.map(rgb).unwrap_or_default(),
            has_colour: info.colour.is_some(),
            available,
            note: if available { SharedString::default() } else { lane_note(state).into() },
            count: shape.count as i32,
            silent_count: if shape.foldable { shape.silent as i32 } else { 0 },
            unfolded: shape.unfolded,
            band: info.fader.is_some() || shape.count > 0,
        });
    }
    out
}

/// "No fader on the console: Virtual A, Virtual B.", or nothing when every lane has one.
fn faderless(lanes: &[crate::Lane]) -> String {
    let names: Vec<&str> = lanes.iter().filter(|l| !l.band).map(|l| l.name.as_str()).collect();
    if names.is_empty() {
        String::new()
    } else {
        tr!("No fader on the console: {names}.", names = names.join(", "))
    }
}

fn image_of(memory: &mut Memory, icon: &Option<Arc<crate::computer::IconImage>>) -> (Image, bool) {
    let Some(icon) = icon else { return (Image::default(), false) };
    let key = Arc::as_ptr(icon) as usize;
    let image = memory
        .images
        .entry(key)
        .or_insert_with(|| {
            let buffer =
                SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&icon.rgba, icon.width, icon.height);
            Image::from_rgba8(buffer)
        })
        .clone();
    (image, true)
}

fn guest_item(memory: &mut Memory, g: &crate::computer::GuestApp) -> GuestItem {
    let (icon, has_icon) = image_of(memory, &g.icon);
    GuestItem {
        key: g.key.as_str().into(),
        name: g.name.as_str().into(),
        letter: letter(&g.name),
        icon,
        has_icon,
        browser: g.browser,
        active: g.active,
        routed: g.routed,
    }
}

/// The songs of the demo, which tells nothing of what this computer plays.
fn demo_players() -> Vec<Player> {
    let (name, artist, title) = ("spotify".to_string(), "The Paper Boats".into(), "Harbour Lights".into());
    vec![Player { id: name.clone(), name, playing: true, artist, title, ..Player::default() }]
}

/// Looks at what the applications are playing while the Playback tab is open, and shows what changed.
pub fn follow_songs(ui: &AppWindow) {
    let page = ui.global::<ComputerPage>();
    let here = ui.get_page() == ui.global::<Pages>().get_computer() && page.get_tab() == 0;
    let changed = with(ui, |m| {
        let demo = m.state.as_ref().is_some_and(|s| s.demo);
        if !here || demo || !now_playing::KNOWN {
            m.watch = None;
        }
        if !here {
            return false;
        }
        let players = if demo {
            demo_players()
        } else if now_playing::KNOWN {
            m.watch.get_or_insert_with(Watch::start).every_player()
        } else {
            Vec::new()
        };
        let changed = players != m.players;
        m.players = players;
        changed
    });
    if changed {
        render(ui);
    }
}

fn app_item(memory: &mut Memory, app: &AppView) -> AppItem {
    let (icon, has_icon) = image_of(memory, &app.icon);
    let lane = fresh(&memory.held.lane, &app.key).unwrap_or_else(|| app.lane.index());
    let volume = fresh(&memory.held.volume, &app.key).or(app.volume);
    let muted = fresh(&memory.held.mute, &app.key).unwrap_or(app.muted);
    AppItem {
        key: app.key.as_str().into(),
        name: app.name.as_str().into(),
        letter: letter(&app.name),
        icon,
        has_icon,
        lane: lane as i32,
        device: app.device.as_str().into(),
        active: app.active,
        song: if app.apart {
            SharedString::default()
        } else {
            now_playing::song_of(&memory.players, app.process, &app.known_as).into()
        },
        apart: app.apart,
        several: app.apart || app.streams > 1,
        volume: volume.unwrap_or(0.0),
        has_volume: volume.is_some(),
        muted,
        remembered: app.remembered.map_or(-1, |c| Lane::Channel(c).index() as i32),
        rule_id: app.rule_id.clone().unwrap_or_default().into(),
        own_device: app.own_device.clone().unwrap_or_default().into(),
        conflict: app.conflict.clone().unwrap_or_default().into(),
        split: app.split,
        hidden: false,
        detail: trn!(
            "{n} stream, node {node}, {kind}",
            "{n} streams, node {node}, {kind}",
            app.streams,
            node = app.node,
            kind = i18n::t(app.kind).to_lowercase()
        )
        .into(),
    }
}

/// What a fader is called in a list: its number, and what the console puts on it.
fn fader_name(layout: &ConsoleLayout, channel: CaptureChannel) -> Option<(String, String)> {
    let info = layout.faders.iter().find(|f| f.channel == channel)?;
    let name = if info.source.is_empty() {
        channel.display_name()
    } else {
        format!("{} ({})", channel.display_name(), info.source)
    };
    let detail = if info.source.is_empty() {
        String::new()
    } else {
        tr!("Only {source}, as it comes in on this fader.", source = info.source)
    };
    Some((name, detail))
}

fn source_texts(layout: &ConsoleLayout, sources: &[SourceChoice]) -> (Vec<SharedString>, Vec<SharedString>) {
    sources
        .iter()
        .map(|s| {
            let (mut name, mut detail) = (s.name.clone(), s.detail.clone());
            if let SourceId::Console(channel) = &s.id
                && s.kind == SourceKind::Fader
                && let Some((n, d)) = fader_name(layout, *channel)
            {
                name = n;
                if !d.is_empty() {
                    detail = d;
                }
            }
            if s.recommended {
                detail = tr!("Recommended. {detail}", detail = detail);
            }
            (SharedString::from(name), SharedString::from(detail))
        })
        .unzip()
}

fn listen_item(memory: &mut Memory, view: &ListenView) -> ListenItem {
    let (icon, has_icon) = image_of(memory, &view.icon);
    let current = fresh(&memory.held.source, &view.key)
        .map_or_else(|| view.current.map_or(-1, |i| i as i32), |i| i as i32);
    let (row, slot) =
        memory.state.as_ref().map_or((-1, -1), |s| computer_sources::arrange(&s.sources).place(current));
    ListenItem {
        row,
        slot,
        key: view.key.as_str().into(),
        name: view.name.as_str().into(),
        letter: letter(&view.name),
        icon,
        has_icon,
        active: view.active,
        current,
        listening: view.listening.as_str().into(),
        explanation: view.explanation.as_str().into(),
        warning: view.warning.clone().unwrap_or_default().into(),
        remembered: view.remembered.clone().unwrap_or_default().into(),
        rule_id: view.rule_id.clone().unwrap_or_default().into(),
        own_device: view.own_device.clone().unwrap_or_default().into(),
        suggestion: view.suggestion.map_or(-1, |i| i as i32),
        suggestion_text: view.suggestion_text.as_str().into(),
        detail: format!("{}, {}", view.detail, i18n::t(view.kind).to_lowercase()).into(),
    }
}

pub(crate) fn status_number(status: CombinedStatus) -> i32 {
    match status {
        CombinedStatus::NotInstalled => 0,
        CombinedStatus::PendingRestart => 1,
        CombinedStatus::Active => 2,
        CombinedStatus::RemovalPending => 3,
        CombinedStatus::MadeByUser => 4,
    }
}

fn level_number(level: Level) -> i32 {
    match level {
        Level::Ok | Level::Success => 0,
        Level::Info => 1,
        Level::Warning => 2,
        Level::Error => 3,
    }
}

/// Puts the worker's state, the console's layout and what the user just did on the page.
pub fn render(ui: &AppWindow) {
    let page = ui.global::<ComputerPage>();
    if page.get_phase() == ELSEWHERE {
        return;
    }
    with(ui, |memory| {
        let Some(state) = memory.state.clone() else {
            page.set_phase(0);
            return;
        };
        let phase = if state.tools_missing {
            2
        } else if !state.connected {
            3
        } else {
            1
        };
        page.set_phase(phase);
        page.set_demo(state.demo);
        page.set_has_console(state.console.is_some());
        page.set_routing(state.console.as_ref().is_some_and(|c| c.routing));
        page.set_default_output(state.default_output.as_str().into());
        page.set_default_input(state.default_input.as_str().into());
        page.set_console_mode(state.console.as_ref().map(|c| c.mode.clone()).unwrap_or_default().into());
        page.set_console_profile(
            state.console.as_ref().map(|c| c.profile.clone()).unwrap_or_default().into(),
        );
        page.set_noise_plugin(state.noise_plugin.clone().unwrap_or_default().into());
        page.set_config_dir(state.config_dir.as_str().into());

        let searchable = state.playback.len() > SEARCH_FROM;
        let needle = if searchable { page.get_filter().trim().to_lowercase() } else { String::new() };
        if !searchable && !page.get_filter().is_empty() {
            page.set_filter(SharedString::default());
        }
        page.set_searchable(searchable);
        let items: Vec<AppItem> = state
            .playback
            .iter()
            .filter(|a| fold::matches(&a.name, &needle))
            .map(|a| app_item(memory, a))
            .collect();
        let (items, shapes) =
            arranged(items, 1 + PlaybackChannel::ALL.len(), &memory.unfolded, !needle.is_empty());
        let rows = lanes(memory, &state, &shapes);
        page.set_faderless(faderless(&rows).into());
        put_rows(page.get_lanes(), rows, |m| page.set_lanes(m));
        put_rows(page.get_apps(), items, |m| page.set_apps(m));

        let (names, details) = source_texts(&memory.layout, &state.sources);
        let arrangement = computer_sources::arrange(&state.sources);
        let (lines, keys) = computer_sources::rows(
            &arrangement,
            &state.sources,
            &names,
            &details,
            &memory.layout,
            &state.combined,
        );
        put_rows(page.get_source_names(), names, |m| page.set_source_names(m));
        put_rows(page.get_source_details(), details, |m| page.set_source_details(m));
        put_rows(page.get_source_rows(), lines, |m| page.set_source_rows(m));
        put_rows(page.get_source_keys(), keys, |m| page.set_source_keys(m));
        page.set_group_row(arrangement.group());
        let mut listeners: Vec<&ListenView> = state.listeners.iter().collect();
        listeners.sort_by_key(|a| a.name.to_lowercase());
        let items: Vec<ListenItem> = listeners.into_iter().map(|l| listen_item(memory, l)).collect();
        put_rows(page.get_listeners(), items, |m| page.set_listeners(m));
        let combined: Vec<CombinedItem> = state
            .combined
            .iter()
            .map(|c| CombinedItem {
                slug: c.slug.as_str().into(),
                name: c.name.as_str().into(),
                summary: c.summary.as_str().into(),
                status: status_number(c.status),
                status_text: c.status_text.as_str().into(),
                path: c.path.as_str().into(),
            })
            .collect();
        put_rows(page.get_combined(), combined, |m| page.set_combined(m));

        let findings: Vec<FindingItem> = state
            .findings
            .iter()
            .map(|f| FindingItem {
                level: level_number(f.level),
                title: f.title.as_str().into(),
                fix: f.fix.clone().unwrap_or_default().into(),
                action: if f.action.is_some() { "profile".into() } else { SharedString::default() },
            })
            .collect();
        let worst = state.findings.iter().map(|f| f.level).max().unwrap_or(Level::Ok);
        page.set_worst(level_number(worst));
        page.set_banner(
            state
                .findings
                .iter()
                .find(|f| f.level == worst && worst >= Level::Warning)
                .map(|f| f.title.clone())
                .unwrap_or_default()
                .into(),
        );
        put_rows(page.get_findings(), findings, |m| page.set_findings(m));
        let rules: Vec<RuleItem> = state
            .rules
            .iter()
            .map(|r| RuleItem {
                id: r.id.as_str().into(),
                app: r.app.as_str().into(),
                target: r.target.as_str().into(),
                listening: !r.playback,
                problem: r.problem.as_str().into(),
            })
            .collect();
        put_rows(page.get_rules(), rules, |m| page.set_rules(m));
        let presets: Vec<PresetItem> = state
            .presets
            .iter()
            .map(|p| PresetItem {
                id: p.id.as_str().into(),
                name: p.name.as_str().into(),
                description: p.description.as_str().into(),
            })
            .collect();
        put_rows(page.get_presets(), presets, |m| page.set_presets(m));
        let (browsers, others): (Vec<_>, Vec<_>) = state.guests.iter().partition(|g| g.browser);
        let mut browsers: Vec<GuestItem> = browsers.into_iter().map(|g| guest_item(memory, g)).collect();
        let mut others: Vec<GuestItem> = others.into_iter().map(|g| guest_item(memory, g)).collect();
        page.set_guests_quiet(quiet_last(&mut browsers));
        page.set_guest_others_quiet(quiet_last(&mut others));
        put_rows(page.get_guests(), browsers, |m| page.set_guests(m));
        put_rows(page.get_guest_others(), others, |m| page.set_guest_others(m));
    });
}

/// Builds the form of the combined source from what the console and the computer offer.
fn prepare_form(memory: &mut Memory) {
    let state = memory.state.clone();
    let layout = &memory.layout;
    let mut faders: Vec<(CaptureChannel, bool, bool)> =
        layout.faders.iter().map(|f| (f.channel, f.microphone, f.pads)).collect();
    if faders.is_empty()
        && let Some(state) = &state
    {
        faders = state
            .sources
            .iter()
            .filter_map(|s| match s.id {
                SourceId::Console(c) if s.kind == SourceKind::Fader => Some((c, false, false)),
                _ => None,
            })
            .collect();
    }
    let pads = faders.iter().find(|(_, _, p)| *p).map(|(c, _, _)| *c);
    let noise_available = state.as_ref().is_some_and(|s| s.noise_plugin.is_some());
    memory.form = Form {
        microphones: faders.iter().filter(|(_, _, p)| !*p).map(|(c, mic, _)| (*c, *mic)).collect(),
        pads,
        pads_on: pads.is_some(),
        noise_available,
        noise_on: noise_available,
    };
}

fn request_of(form: &Form) -> RecipeRequest {
    RecipeRequest {
        microphones: form.microphones.iter().filter(|(_, on)| *on).map(|(c, _)| *c).collect(),
        pads: form.pads.filter(|_| form.pads_on).into_iter().collect(),
        noise_reduction: form.noise_on && form.noise_available,
    }
}

fn render_form(ui: &AppWindow) {
    let page = ui.global::<ComputerPage>();
    with(ui, |memory| {
        let form = &memory.form;
        let picks: Vec<PickItem> = form
            .microphones
            .iter()
            .map(|(channel, on)| {
                let info = memory.layout.faders.iter().find(|f| f.channel == *channel);
                PickItem {
                    label: channel.display_name().into(),
                    detail: info.map(|i| i.source.clone()).unwrap_or_default().into(),
                    colour: info.and_then(|i| i.colour).map(rgb).unwrap_or_default(),
                    has_colour: info.is_some_and(|i| i.colour.is_some()),
                    checked: *on,
                }
            })
            .collect();
        put_rows(page.get_mic_picks(), picks, |m| page.set_mic_picks(m));
        page.set_pads_available(form.pads.is_some());
        page.set_pads_on(form.pads_on && form.pads.is_some());
        page.set_pads_note(
            match form.pads {
                Some(c) => tr!("{channel} carries the sound pads.", channel = c.display_name()),
                None => {
                    tr!("No fader carries the sound pads. Put Sound pads on a fader on the Channels page first.")
                }
            }
            .into(),
        );
        page.set_noise_available(form.noise_available);
        page.set_noise_on(form.noise_on && form.noise_available);
        page.set_noise_note(if form.noise_available {
            SharedString::default()
        } else {
            i18n::t(DEEPFILTER_HINT).into()
        });
    });
}

fn start_check(ui: &AppWindow, send: &Sender<Command>) {
    let request = with(ui, |m| request_of(&m.form));
    let page = ui.global::<ComputerPage>();
    page.set_checking(true);
    if request.microphones.is_empty() {
        page.set_checking(false);
        page.set_check_installable(false);
        page.set_check_summary(SharedString::default());
        page.set_check_contents(SharedString::default());
        page.set_check_blockers(ModelRc::new(VecModel::from(vec![SharedString::from(tr!(
            "Choose at least one microphone."
        ))])));
        page.set_check_warnings(ModelRc::default());
        page.set_check_equivalent(SharedString::default());
        return;
    }
    let _ = send.send(Command::Check(request));
}

fn show_check(ui: &AppWindow, check: &RecipeCheck) {
    let current = with(ui, |m| request_of(&m.form));
    if check.request != current {
        return;
    }
    let page = ui.global::<ComputerPage>();
    page.set_checking(false);
    page.set_check_name(check.name.as_str().into());
    page.set_check_summary(check.summary.as_str().into());
    page.set_check_installable(check.installable());
    page.set_check_path(check.path.as_str().into());
    page.set_check_contents(check.contents.as_str().into());
    page.set_check_usage(check.usage.as_str().into());
    page.set_check_replaces(check.replaces);
    let list = |lines: &[String]| -> ModelRc<SharedString> {
        ModelRc::new(VecModel::from(lines.iter().map(|l| SharedString::from(l.as_str())).collect::<Vec<_>>()))
    };
    page.set_check_blockers(list(&check.blockers));
    page.set_check_warnings(list(&check.warnings));
    page.set_check_equivalent(
        check
            .equivalent
            .as_ref()
            .map(|(name, _)| {
                tr!("A source that does the same already exists: \"{name}\". Choose it in your applications instead of adding a second noise filter.", name = name)
            })
            .unwrap_or_default()
            .into(),
    );
}

fn show_preview(ui: &AppWindow, preview: &PresetPreview) {
    let page = ui.global::<ComputerPage>();
    page.set_preview_id(preview.id.as_str().into());
    page.set_preview_name(preview.name.as_str().into());
    page.set_preview_text(preview.description.as_str().into());
    let rows: Vec<PreviewItem> = preview
        .moves
        .iter()
        .map(|r| PreviewItem {
            app: r.app.as_str().into(),
            kind: i18n::t(r.kind).into(),
            lane: Lane::Channel(r.channel).index() as i32,
            already: r.already_there,
        })
        .collect();
    page.set_preview_rows(ModelRc::new(VecModel::from(rows)));
    let skipped = if preview.skipped.is_empty() {
        String::new()
    } else {
        let list: Vec<String> = preview.skipped.iter().map(|(app, why)| format!("{app}: {why}")).collect();
        tr!("Left alone: {list}.", list = list.join("; "))
    };
    page.set_preview_skipped(skipped.into());
    page.set_preview_open(true);
}

fn show_installed(ui: &AppWindow, installed: &Installed) {
    let page = ui.global::<ComputerPage>();
    page.set_installed_name(installed.name.as_str().into());
    page.set_installed_path(installed.path.as_str().into());
    page.set_restart_command(installed.restart_command.as_str().into());
    page.set_form_stage(1);
}

fn toast_kind(level: Level) -> ToastKind {
    match level {
        Level::Ok | Level::Info => ToastKind::Info,
        Level::Success => ToastKind::Success,
        Level::Warning => ToastKind::Warning,
        Level::Error => ToastKind::Error,
    }
}

/// Applies something the worker sent. Called on the interface thread.
pub fn handle(ui: &AppWindow, update: Update) {
    match update {
        Update::State(state) => {
            with(ui, |m| m.state = Some(*state));
            render(ui);
        }
        Update::Notice { level, text } => {
            ui.global::<Ui>().invoke_notify(toast_kind(level), text.into());
        }
        Update::Preview(preview) => show_preview(ui, &preview),
        Update::Checked(check) => show_check(ui, &check),
        Update::Installed(installed) => show_installed(ui, &installed),
        Update::Claimed(_) => {}
        Update::Offered(view) => show_offer(ui, &view),
    }
}

fn state_item(row: &Row) -> OfferItem {
    let (state, text) = match &row.state {
        State::Running => (0, tr!("Offered")),
        State::Waiting => (1, tr!("Starting again")),
        State::NoTool => (2, tr!("pw-loopback missing")),
        State::Failed(_) => (3, tr!("Not started")),
    };
    OfferItem { name: row.name.as_str().into(), state, state_text: text.into() }
}

/// Why nothing is offered although the switch is on, in plain words.
fn offer_note(view: &OfferView) -> String {
    if view.rows.iter().any(|r| r.state == State::NoTool) {
        tr!(
            "pw-loopback is not installed. It comes with pipewire-utils on Fedora, pipewire-bin on Debian and Ubuntu, and pipewire on Arch."
        )
    } else if let Some(State::Failed(why)) =
        view.rows.iter().map(|r| &r.state).find(|s| matches!(s, State::Failed(_)))
    {
        tr!("A channel could not be offered: {why}", why = why)
    } else if view.waiting {
        tr!("The console's multitrack sound is not there. Put the console in multitrack mode and plug it in.")
    } else {
        String::new()
    }
}

fn show_offer(ui: &AppWindow, view: &OfferView) {
    let page = ui.global::<ComputerPage>();
    page.set_offer_on(view.on);
    page.set_offer_note(offer_note(view).into());
    let rows: Vec<OfferItem> = view.rows.iter().map(state_item).collect();
    put_rows(page.get_offer_rows(), rows, |m| page.set_offer_rows(m));
}

/// The outputs a sound of this computer can play on, as this page knows them: the usual one of the
/// system, then each channel of the console that can receive a sound, with the fader that carries it.
pub fn outputs(at: &impl At) -> Vec<Output> {
    with(at, |m| {
        let name = m.state.as_ref().map(|s| s.default_output.clone()).unwrap_or_default();
        let usual = if name.is_empty() {
            tr!("Usual output of the computer")
        } else {
            tr!("Usual output of the computer ({name})", name = name)
        };
        let mut list = vec![Output { label: usual, node: None }];
        let Some(console) = m.state.as_ref().and_then(|s| s.console.as_ref()).filter(|c| c.routing) else {
            return list;
        };
        for channel in PlaybackChannel::ALL {
            if !console.available.contains(&channel) {
                continue;
            }
            let Some((_, node)) = console.nodes.iter().find(|(c, _)| *c == channel) else { continue };
            let fader = m.layout.lanes.iter().find(|(c, _)| *c == channel).and_then(|(_, i)| i.fader.clone());
            let label = match fader {
                Some(f) => format!("{} ({})", channel.display_name(), tr!("Fader {fader}", fader = f)),
                None => channel.display_name().to_string(),
            };
            list.push(Output { label, node: Some(node.clone()) });
        }
        list
    })
}

/// Remembers the console's layout and shows it. Called whenever the console's state changes.
pub fn apply(ui: &AppWindow, tree: &Node) {
    let names = crate::channel_names::of(ui).get();
    let layout = layout_of(tree, &names);
    let offered = offer_names(tree, &names);
    with(ui, |m| {
        if m.offered_names.as_ref() != Some(&offered) {
            if let Some(send) = &m.send {
                let _ = send.send(Command::Names(offered.clone()));
            }
            m.offered_names = Some(offered);
        }
    });
    let changed = with(ui, |m| {
        let changed = m.layout != layout;
        if changed {
            m.layout = layout;
        }
        changed
    });
    if changed {
        render(ui);
    }
}

fn source_of(at: &impl At, index: i32) -> Option<SourceId> {
    let index = usize::try_from(index).ok()?;
    with(at, |m| m.state.as_ref().and_then(|s| s.sources.get(index).map(|c| c.id.clone())))
}

fn lane_of(index: i32) -> Option<Lane> {
    Lane::from_index(usize::try_from(index).ok()?)
}

/// Shows why and how the user chooses where applications play, on a system that keeps that choice for
/// itself.
pub fn show_elsewhere(ui: &AppWindow, routing: &'static Routing) {
    let page = ui.global::<ComputerPage>();
    page.set_phase(ELSEWHERE);
    page.set_elsewhere_title(i18n::t(routing.title).into());
    page.set_elsewhere_text(i18n::t(routing.explanation).into());
    let steps: Vec<SharedString> = routing.steps.iter().map(|s| SharedString::from(i18n::t(s))).collect();
    page.set_elsewhere_steps(ModelRc::new(VecModel::from(steps)));
    page.set_elsewhere_settings(routing.settings.is_some());
    page.on_open_sound_settings(move || {
        if let Some(address) = routing.settings {
            open_url(address);
        }
    });
}

/// Connects the page's callbacks to the worker.
pub fn wire(ui: &AppWindow, send: Sender<Command>) {
    let page = ui.global::<ComputerPage>();
    with(ui, |m| {
        m.send = Some(send.clone());
        m.offered_names = None;
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_offer_toggled(move |on| {
        let _ = tell.send(Command::Offer(on));
        let path = prefs::path();
        let saved = Preferences { offer_channels: on, ..Preferences::load(&path) }.save(&path);
        if let (Err(e), Some(ui)) = (saved, weak.upgrade()) {
            let text = tr!("This choice could not be saved: {error}", error = e);
            ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
        }
    });
    let weak = ui.as_weak();
    let tell = send.clone();
    page.on_move_app(move |key, lane| {
        let Some(lane) = lane_of(lane) else { return };
        with(&weak, |m| m.held.lane.insert(key.to_string(), (lane.index(), Instant::now())));
        let to = match lane {
            Lane::Channel(c) => Some(c),
            Lane::Other => None,
        };
        let _ = tell.send(Command::Move { key: key.to_string(), to });
        if let Some(ui) = weak.upgrade() {
            render(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_toggle_silent(move |lane| {
        let Ok(lane) = usize::try_from(lane) else { return };
        with(&weak, |m| {
            if !m.unfolded.remove(&lane) {
                m.unfolded.insert(lane);
            }
        });
        if let Some(ui) = weak.upgrade() {
            render(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_filter_changed(move |text| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<ComputerPage>().set_filter(text);
            render(&ui);
        }
    });
    let tell = send.clone();
    page.on_remember(move |key, lane| {
        if let Some(Lane::Channel(channel)) = lane_of(lane) {
            let _ = tell.send(Command::Remember { key: key.to_string(), channel });
        }
    });
    let tell = send.clone();
    page.on_forget_rule(move |id| {
        let _ = tell.send(Command::Forget { rule_id: id.to_string() });
    });
    let tell = send.clone();
    page.on_set_apart(move |key, on| {
        let _ = tell.send(Command::Separate { key: key.to_string(), on });
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_set_volume(move |key, volume| {
        with(&weak, |m| m.held.volume.insert(key.to_string(), (volume, Instant::now())));
        let _ = tell.send(Command::SetVolume { key: key.to_string(), volume });
        if let Some(ui) = weak.upgrade() {
            render(&ui);
        }
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_set_mute(move |key, mute| {
        with(&weak, |m| m.held.mute.insert(key.to_string(), (mute, Instant::now())));
        let _ = tell.send(Command::SetMute { key: key.to_string(), mute });
        if let Some(ui) = weak.upgrade() {
            render(&ui);
        }
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_listen(move |key, index| {
        let Some(source) = source_of(&weak, index) else { return };
        with(&weak, |m| {
            m.held.source.insert(key.to_string(), (usize::try_from(index).unwrap_or(0), Instant::now()))
        });
        let _ = tell.send(Command::Listen { key: key.to_string(), source });
        if let Some(ui) = weak.upgrade() {
            render(&ui);
        }
    });
    let (weak, tell) = (ui.as_weak(), send.clone());
    page.on_remember_listen(move |key, index| {
        if let Some(source) = source_of(&weak, index) {
            let _ = tell.send(Command::RememberListen { key: key.to_string(), source });
        }
    });
    let tell = send.clone();
    page.on_guest_route(move |key| {
        let _ = tell.send(Command::GuestRoute { key: key.to_string() });
    });
    let tell = send.clone();
    page.on_guest_unroute(move |key| {
        let _ = tell.send(Command::GuestUnroute { key: key.to_string() });
    });
    let weak = ui.as_weak();
    page.on_invite(move || {
        let Some(ui) = weak.upgrade() else { return };
        match crate::guests::new_invite().and_then(|invite| {
            crate::guests::open_host(&invite)?;
            Ok(invite)
        }) {
            Ok(invite) => ui.global::<ComputerPage>().set_guest_link(invite.guest_link.as_str().into()),
            Err(problem) => ui.global::<Ui>().invoke_notify(ToastKind::Error, problem.into()),
        }
    });
    let tell = send.clone();
    page.on_switch_profile(move || {
        let _ = tell.send(Command::SwitchProfile);
    });
    let tell = send.clone();
    page.on_preview_preset(move |id| {
        let _ = tell.send(Command::PreviewPreset { id: id.to_string() });
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_apply_preset(move |id| {
        let _ = tell.send(Command::ApplyPreset { id: id.to_string() });
        if let Some(ui) = weak.upgrade() {
            let page = ui.global::<ComputerPage>();
            page.set_preview_open(false);
            page.set_presets_open(false);
        }
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_open_form(move || {
        let Some(ui) = weak.upgrade() else { return };
        with(&ui, prepare_form);
        let page = ui.global::<ComputerPage>();
        page.set_form_stage(0);
        page.set_form_open(true);
        render_form(&ui);
        start_check(&ui, &tell);
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_mic_toggled(move |index, on| {
        let Some(ui) = weak.upgrade() else { return };
        with(&ui, |m| {
            if let Some(slot) = usize::try_from(index).ok().and_then(|i| m.form.microphones.get_mut(i)) {
                slot.1 = on;
            }
        });
        render_form(&ui);
        start_check(&ui, &tell);
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_pads_toggled(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        with(&ui, |m| m.form.pads_on = on);
        render_form(&ui);
        start_check(&ui, &tell);
    });
    let tell = send.clone();
    let weak = ui.as_weak();
    page.on_noise_toggled(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        with(&ui, |m| m.form.noise_on = on);
        render_form(&ui);
        start_check(&ui, &tell);
    });
    let (weak, tell) = (ui.as_weak(), send.clone());
    page.on_install(move |ignore_equivalent| {
        let request = with(&weak, |m| request_of(&m.form));
        let _ = tell.send(Command::Install { request, ignore_equivalent });
    });
    let tell = send;
    page.on_uninstall(move |slug| {
        let _ = tell.send(Command::Uninstall { slug: slug.to_string() });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;

    fn item(name: &str, lane: i32, active: bool) -> AppItem {
        AppItem { name: name.into(), lane, active, ..Default::default() }
    }

    fn names_on(items: &[AppItem], lane: i32) -> Vec<String> {
        items.iter().filter(|a| a.lane == lane).map(|a| a.name.to_string()).collect()
    }

    #[test]
    fn what_plays_comes_first_in_each_lane() {
        let items =
            vec![item("zen", 1, false), item("Chrome", 1, true), item("amp", 1, false), item("Vlc", 2, true)];
        let (items, shapes) = arranged(items, 7, &HashSet::new(), false);
        assert_eq!(names_on(&items, 1), ["Chrome", "amp", "zen"]);
        assert_eq!((shapes[1].count, shapes[1].silent, shapes[2].count), (3, 2, 1));
    }

    #[test]
    fn two_silent_applications_stay_and_three_fold_until_opened() {
        let few = vec![item("a", 1, false), item("b", 1, false), item("p", 1, true)];
        let (few, shapes) = arranged(few, 7, &HashSet::new(), false);
        assert!(few.iter().all(|a| !a.hidden) && !shapes[1].foldable);

        let many = vec![item("a", 1, false), item("b", 1, false), item("c", 1, false), item("p", 1, true)];
        let (closed, shapes) = arranged(many.clone(), 7, &HashSet::new(), false);
        assert_eq!(closed.iter().filter(|a| a.hidden).count(), 3);
        assert!(
            closed.iter().find(|a| a.name == "p").is_some_and(|a| !a.hidden),
            "what plays is never folded"
        );
        assert!(shapes[1].foldable && !shapes[1].unfolded);

        let (open, shapes) = arranged(many, 7, &HashSet::from([1]), false);
        assert!(open.iter().all(|a| !a.hidden));
        assert!(shapes[1].foldable && shapes[1].unfolded);
    }

    #[test]
    fn folding_is_kept_per_lane() {
        let items = (0..3)
            .flat_map(|i| [item(&format!("a{i}"), 1, false), item(&format!("b{i}"), 2, false)])
            .collect();
        let (items, _) = arranged(items, 7, &HashSet::from([1]), false);
        assert!(items.iter().filter(|a| a.lane == 1).all(|a| !a.hidden));
        assert!(items.iter().filter(|a| a.lane == 2).all(|a| a.hidden));
    }

    #[test]
    fn a_search_shows_every_match_and_an_empty_lane_counts_zero() {
        let items = vec![item("a", 1, false), item("b", 1, false), item("c", 1, false)];
        let (items, shapes) = arranged(items, 7, &HashSet::new(), true);
        assert!(items.iter().all(|a| !a.hidden));
        assert!(!shapes[1].foldable);
        assert_eq!(shapes[3].count, 0);
    }

    #[test]
    fn lanes_without_fader_or_application_share_one_line() {
        let lane = |name: &str, band| crate::Lane { name: name.into(), band, ..Default::default() };
        let rows = vec![
            lane("Other outputs", true),
            lane("System", true),
            lane("Virtual A", false),
            lane("Virtual B", false),
        ];
        assert_eq!(
            faderless(&rows),
            tr!("No fader on the console: {names}.", names = "Virtual A, Virtual B")
        );
        assert!(faderless(&rows[..2]).is_empty());
    }

    #[test]
    fn each_channel_is_found_on_the_fader_that_carries_it() {
        let layout = layout_of(&SimulatedConsole::realistic().tree.expect("tree"), &ChannelNames::default());
        let lane = |c| layout.lanes.iter().find(|(x, _)| *x == c).map(|(_, i)| i.clone()).expect("lane");
        assert_eq!(lane(PlaybackChannel::System).fader.as_deref(), Some("4"));
        assert_eq!(lane(PlaybackChannel::Music).fader.as_deref(), Some("5"));
        assert_eq!(lane(PlaybackChannel::Chat).fader.as_deref(), Some("6"));
        assert_eq!(lane(PlaybackChannel::Game).fader.as_deref(), Some("V1"));
        assert_eq!(lane(PlaybackChannel::VirtualA).fader, None);
        assert!(lane(PlaybackChannel::Music).colour.is_some());
    }

    #[test]
    fn the_names_offered_follow_the_faders_in_the_consoles_order() {
        let names = offer_names(&SimulatedConsole::realistic().tree.expect("tree"), &ChannelNames::default());
        let sources: Vec<MeterSource> = names.iter().map(|(s, _)| *s).collect();
        let expected: Vec<MeterSource> =
            (1..=6).map(MeterSource::Fader).chain((1..=3).map(MeterSource::VirtualFader)).collect();
        assert_eq!(sources, expected);
        assert_eq!(names[0].1, "Input 1");
    }

    #[test]
    fn faders_are_named_after_what_the_console_puts_on_them() {
        let layout = layout_of(&SimulatedConsole::realistic().tree.expect("tree"), &ChannelNames::default());
        let first = &layout.faders[0];
        assert_eq!(first.channel, CaptureChannel::Fader(1));
        assert_eq!(first.source, "Input 1");
        assert!(first.microphone && !first.pads);
        assert!(layout.faders.iter().any(|f| f.pads && f.channel == CaptureChannel::VirtualFader(2)));
    }
}
