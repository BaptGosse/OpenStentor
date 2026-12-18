//! The real PipeWire backend, and the conversion of the engine's overview into what the page shows.

use openstentor_i18n::{self as i18n, tr, tr_noop, trn};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use openstentor_computer::Controller;
use openstentor_computer::apps::{
    AppIdentity, Application, Destination, Direction, OtherDevice, Overview, PinReason, Stream, normalise,
};
use openstentor_computer::combined::{self, InstallStatus, InstalledSource};
use openstentor_computer::console::{CaptureChannel, ChannelRef, Console, PlaybackChannel};
use openstentor_computer::diagnosis::{self, UsbDevice};
use openstentor_computer::flow::{ExistingSource, find_existing_sources};
use openstentor_computer::graph::{Graph, NodeId, NodeState, TargetRef};
use openstentor_computer::guest;
use openstentor_computer::monitor::{Monitor, MonitorEvent};
use openstentor_computer::presets::{self, AppKind, PRESETS};
use openstentor_computer::rules::{Conflict, RuleStore, RuleTarget};
use openstentor_computer::tools::{SystemRunner, ToolReport, path_dirs};

use super::icons::IconCache;
use super::{
    AppView, Backend, CombinedStatus, CombinedView, ComputerState, ConsoleView, GuestApp, Lane, ListenView,
    Polled, PresetView, RuleView, SourceChoice, SourceId, SourceKind, finding_views,
};

/// PipeWire through the engine's monitor and command line tools.
pub(crate) struct RealBackend {
    controller: Option<Controller>,
    monitor: Option<Monitor>,
    report: ToolReport,
    plugin: Option<PathBuf>,
}

impl RealBackend {
    /// Looks for the tools and, when they are all there, starts following PipeWire. Reading only.
    pub fn start() -> RealBackend {
        let report = ToolReport::probe(&SystemRunner::default(), &path_dirs());
        let plugin = combined::detect_deepfilter();
        match report.clone().require() {
            Ok(tools) => {
                let monitor = Monitor::start(&tools).ok();
                RealBackend { controller: Some(Controller::new(tools)), monitor, report, plugin }
            }
            Err(_) => RealBackend { controller: None, monitor: None, report, plugin },
        }
    }
}

impl Backend for RealBackend {
    fn poll(&mut self) -> Polled {
        let mut polled = Polled::default();
        if let Some(monitor) = &self.monitor {
            for event in monitor.events().try_iter() {
                polled.changed = true;
                polled.restarted |= matches!(event, MonitorEvent::Restarted);
            }
        }
        polled
    }

    fn graph(&mut self) -> Graph {
        self.monitor.as_ref().map(Monitor::graph).unwrap_or_default()
    }

    fn controller(&self) -> Option<Controller> {
        self.controller.clone()
    }

    fn usb(&self) -> Vec<UsbDevice> {
        diagnosis::scan_usb(&diagnosis::default_usb_root()).unwrap_or_default()
    }

    fn tools(&self) -> Option<ToolReport> {
        Some(self.report.clone())
    }

    fn noise_plugin(&self) -> Option<PathBuf> {
        self.plugin.clone()
    }
}

pub(crate) fn kind_name(kind: AppKind) -> &'static str {
    match kind {
        AppKind::Chat => tr_noop!("Chat"),
        AppKind::Music => tr_noop!("Music"),
        AppKind::Game => tr_noop!("Game"),
        AppKind::Browser => tr_noop!("Browser"),
        AppKind::System => tr_noop!("System sounds"),
        AppKind::Other => tr_noop!("Other"),
    }
}

pub(crate) struct Input<'a> {
    pub graph: &'a Graph,
    pub overview: &'a Overview,
    pub usb: &'a [UsbDevice],
    pub tools: Option<&'a ToolReport>,
    pub rules: &'a RuleStore,
    pub conflicts: &'a BTreeMap<NodeId, (String, Conflict)>,
    pub installed: &'a [InstalledSource],
    pub config_dir: &'a Path,
    pub noise_plugin: Option<PathBuf>,
    pub icons: &'a mut IconCache,
    pub demo: bool,
}

fn perceptual(linear: f32) -> f32 {
    linear.max(0.0).cbrt()
}

/// Where the application's own audio settings are, for the few that are well known.
fn settings_path(app: &Application, capture: bool) -> String {
    let names: Vec<String> = [app.identity.name.as_deref(), app.identity.binary.as_deref()]
        .into_iter()
        .flatten()
        .map(normalise)
        .collect();
    let is = |keys: &[&str]| names.iter().any(|n| keys.iter().any(|k| n.starts_with(k)));
    let (output, input) = if is(&["discord", "vesktop", "legcord", "equibop"]) {
        ("User Settings, Voice and Video, Output Device", "User Settings, Voice and Video, Input Device")
    } else if is(&["steam"]) {
        ("Settings, Voice, Voice Output Device", "Settings, Voice, Voice Input Device")
    } else if is(&["zoom"]) {
        ("Settings, Audio, Speaker", "Settings, Audio, Microphone")
    } else if is(&["teams"]) {
        ("Settings, Devices, Speaker", "Settings, Devices, Microphone")
    } else if is(&["obs"]) {
        ("Settings, Audio, Advanced, Monitoring Device", "Settings, Audio, Mic/Auxiliary Audio")
    } else if is(&["mumble"]) {
        ("Configure, Settings, Audio Output", "Configure, Settings, Audio Input")
    } else if is(&["teamspeak", "ts3client"]) {
        ("Tools, Options, Playback", "Tools, Options, Capture")
    } else {
        return tr!("the audio settings of {app}", app = app.display_name);
    };
    format!("{}: {}", app.display_name, if capture { input } else { output })
}

fn own_device_text(app: &Application, capture: bool, graph: &Graph, console: Option<&Console>) -> String {
    let place = settings_path(app, capture);
    let example = console
        .and_then(|c| c.playback_node(PlaybackChannel::Game))
        .and_then(|n| graph.node(n.node_id))
        .map(|n| n.label().to_owned());
    let name = &app.display_name;
    if capture {
        tr!(
            "{name} picks its own input, so it cannot be changed from here. Open {place} and choose the source you want.",
            name = name,
            place = place
        )
    } else {
        let sample =
            example.map(|e| tr!(" (for the Game channel: \"{error}\")", error = e)).unwrap_or_default();
        tr!(
            "{name} picks its own output, so it cannot be moved from here. Open {place} and choose the console channel you want{sample}.",
            name = name,
            place = place,
            sample = sample
        )
    }
}

fn pinned(app: &Application, direction: Direction) -> bool {
    app.streams().any(|s| s.direction == direction && s.pin == Some(PinReason::DontMove))
}

fn resolved_target(graph: &Graph, console: Option<&Console>, target: &TargetRef) -> Option<(Lane, String)> {
    let node = graph.resolve(target)?;
    Some(match console.and_then(|c| c.channel_of_node(node.id)) {
        Some(ChannelRef::Playback(c)) => (Lane::Channel(c), String::new()),
        _ => (Lane::Other, node.label().to_owned()),
    })
}

/// Where a playback stream is: its link, or the place it is going to when it is not linked.
fn lane_of(stream: &Stream, graph: &Graph, console: Option<&Console>) -> (Lane, String) {
    match &stream.destination {
        Destination::Console(ChannelRef::Playback(c)) => (Lane::Channel(*c), String::new()),
        Destination::Console(ChannelRef::Capture(_)) => (Lane::Other, tr!("A console input")),
        Destination::Device { description, .. } => (Lane::Other, description.clone()),
        Destination::Unlinked => [stream.requested.as_ref(), stream.declared.as_ref()]
            .into_iter()
            .flatten()
            .find_map(|t| resolved_target(graph, console, t))
            .unwrap_or((Lane::Other, tr!("Not connected"))),
    }
}

fn playback_view(app: &Application, input: &mut Input<'_>) -> AppView {
    let console = input.overview.console.as_ref();
    let places: Vec<(Lane, String)> = app.playback.iter().map(|s| lane_of(s, input.graph, console)).collect();
    let main = app.playback.iter().position(|s| s.state == NodeState::Running).unwrap_or(0);
    let (lane, device) = places.get(main).cloned().unwrap_or((Lane::Other, String::new()));
    let volumes: Vec<f32> = app.playback.iter().filter_map(|s| s.volume).map(perceptual).collect();
    let muted: Vec<bool> = app.playback.iter().filter_map(|s| s.mute).collect();
    let rule = input.rules.rule_for(&app.identity, Direction::Playback);
    let remembered = rule.and_then(|r| match r.target {
        RuleTarget::Playback { channel } => Some(channel),
        _ => None,
    });
    let conflict =
        app.playback.iter().find_map(|s| input.conflicts.get(&s.node_id)).map(|(_, c)| c.message());
    AppView {
        key: app.key.clone(),
        name: app.display_name.clone(),
        icon: app.icon_name.as_deref().and_then(|n| input.icons.lookup(n)),
        lane,
        device,
        active: app.playback.iter().any(|s| s.state == NodeState::Running),
        volume: volumes.into_iter().reduce(f32::max),
        muted: !muted.is_empty() && muted.iter().all(|m| *m),
        streams: app.playback.len(),
        node: app.playback.first().map_or(0, |s| s.node_id),
        remembered,
        rule_id: rule.map(|r| r.id.clone()),
        own_device: pinned(app, Direction::Playback)
            .then(|| own_device_text(app, false, input.graph, console)),
        conflict,
        split: places.iter().any(|(l, _)| *l != lane),
        kind: kind_name(presets::classify(app)),
    }
}

fn bus_text(device: &OtherDevice) -> &'static str {
    match device.bus.as_deref() {
        Some("usb") => tr_noop!("USB device"),
        Some("bluetooth") => tr_noop!("Bluetooth device"),
        Some("pci") => tr_noop!("Built into the computer"),
        _ => tr_noop!("Sound input of the computer"),
    }
}

fn describe_channels(channels: &std::collections::BTreeSet<CaptureChannel>) -> String {
    channels.iter().map(|c| c.display_name()).collect::<Vec<_>>().join(", ")
}

fn describe_existing(source: &ExistingSource) -> String {
    match (source.filtered.is_empty(), source.unfiltered.is_empty()) {
        (false, false) => tr!(
            "{filtered} cleaned, then {unfiltered} added as they are",
            filtered = describe_channels(&source.filtered),
            unfiltered = describe_channels(&source.unfiltered)
        ),
        (false, true) => tr!("{filtered} cleaned", filtered = describe_channels(&source.filtered)),
        (true, false) => {
            tr!("{unfiltered} mixed as they are", unfiltered = describe_channels(&source.unfiltered))
        }
        (true, true) => String::new(),
    }
}

/// A source that mixes faders without the main mix carries no music by itself.
fn is_recommended(source: &ExistingSource) -> bool {
    let all: Vec<&CaptureChannel> = source.filtered.iter().chain(&source.unfiltered).collect();
    !all.is_empty()
        && all.iter().all(|c| c.is_fader())
        && !source.filtered.is_empty()
        && !source.unfiltered.is_empty()
}

fn source_choices(input: &Input<'_>, existing: &[ExistingSource]) -> Vec<SourceChoice> {
    let overview = input.overview;
    let default_input = input
        .graph
        .default_source_name()
        .and_then(|n| input.graph.node_by_name(&n).map(|n| n.label().to_owned()));
    let mut out = vec![SourceChoice {
        id: SourceId::Default,
        name: tr!("System default input"),
        detail: match default_input {
            Some(name) => tr!("Follows the system's choice, now {name}.", name = name),
            None => tr!("Follows the system's choice."),
        },
        kind: SourceKind::Default,
        recommended: false,
    }];
    let mut combined_list: Vec<SourceChoice> = existing
        .iter()
        .map(|s| SourceChoice {
            id: SourceId::Node(s.node_name.clone()),
            name: s.description.clone(),
            detail: describe_existing(s),
            kind: SourceKind::Combined,
            recommended: is_recommended(s),
        })
        .collect();
    combined_list.sort_by_key(|c| !c.recommended);
    out.extend(combined_list);
    if let Some(console) = &overview.console {
        if console.capture_node(CaptureChannel::ChatSend).is_some() {
            out.push(SourceChoice {
                id: SourceId::Console(CaptureChannel::ChatSend),
                name: CaptureChannel::ChatSend.display_name(),
                detail: tr!("The mix the console prepares for calls."),
                kind: SourceKind::Chat,
                recommended: false,
            });
        }
        if console.capture_node(CaptureChannel::Main).is_some() {
            out.push(SourceChoice {
                id: SourceId::Console(CaptureChannel::Main),
                name: CaptureChannel::Main.display_name(),
                detail: tr!("Everything the console plays, music and games included."),
                kind: SourceKind::Main,
                recommended: false,
            });
        }
        for channel in CaptureChannel::dynamic_layout().into_iter().filter(|c| c.is_fader()) {
            if console.capture_node(channel).is_some() {
                out.push(SourceChoice {
                    id: SourceId::Console(channel),
                    name: channel.display_name(),
                    detail: tr!("Only what comes in on this fader."),
                    kind: SourceKind::Fader,
                    recommended: false,
                });
            }
        }
    }
    let known: Vec<&str> = existing.iter().map(|s| s.node_name.as_str()).collect();
    for device in overview.devices.iter().filter(|d| d.direction == Direction::Capture) {
        if known.contains(&device.name.as_str()) {
            continue;
        }
        out.push(SourceChoice {
            id: SourceId::Node(device.name.clone()),
            name: device.description.clone(),
            detail: if device.is_virtual {
                tr!("A source made on this computer.")
            } else {
                i18n::t(bus_text(device))
            },
            kind: SourceKind::Device,
            recommended: false,
        });
    }
    out
}

fn current_source(stream: &Stream, graph: &Graph) -> Option<SourceId> {
    let explicit = stream.requested.is_some() || stream.declared.is_some();
    match &stream.destination {
        Destination::Console(ChannelRef::Capture(c)) => Some(SourceId::Console(*c)),
        Destination::Device { name, .. } => {
            if !explicit && graph.default_source_name().as_deref() == Some(name.as_str()) {
                Some(SourceId::Default)
            } else {
                Some(SourceId::Node(name.clone()))
            }
        }
        _ => None,
    }
}

fn listen_view(app: &Application, sources: &[SourceChoice], input: &mut Input<'_>) -> ListenView {
    let console = input.overview.console.as_ref();
    let stream = app.capture.iter().find(|s| s.state == NodeState::Running).or(app.capture.first());
    let current_id = stream.and_then(|s| current_source(s, input.graph));
    let current = current_id.as_ref().and_then(|id| sources.iter().position(|s| &s.id == id));
    let kind = presets::classify(app);
    let choice = current.and_then(|i| sources.get(i));
    let listening = match (&stream.map(|s| &s.destination), choice) {
        (_, Some(c)) => c.name.clone(),
        (Some(Destination::Device { description, .. }), None) => description.clone(),
        _ => tr!("Nothing right now"),
    };
    let explanation = match choice {
        Some(c) => c.detail.clone(),
        None => String::new(),
    };
    let warning = (kind == AppKind::Chat && choice.is_some_and(|c| c.kind == SourceKind::Main)).then(|| {
        tr!("Everyone on the call hears your music: the main mix carries everything the console plays.")
    });
    let rule = input.rules.rule_for(&app.identity, Direction::Capture);
    let remembered = rule.map(|r| match &r.target {
        RuleTarget::Node { name } => sources
            .iter()
            .find(|s| s.id == SourceId::Node(name.clone()))
            .map_or_else(|| name.clone(), |s| s.name.clone()),
        other => other.describe(),
    });
    let best = sources.iter().position(|s| s.recommended);
    let suggestion = (kind == AppKind::Chat).then_some(best).flatten().filter(|i| Some(*i) != current);
    let suggestion_text = suggestion
        .and_then(|i| sources.get(i))
        .map(|s| tr!("{name} carries your microphones and pads, without the music.", name = s.name))
        .unwrap_or_default();
    ListenView {
        key: app.key.clone(),
        name: app.display_name.clone(),
        icon: app.icon_name.as_deref().and_then(|n| input.icons.lookup(n)),
        active: app.capture.iter().any(|s| s.state == NodeState::Running),
        current,
        listening,
        explanation,
        warning,
        remembered,
        rule_id: rule.map(|r| r.id.clone()),
        detail: trn!(
            "{n} stream, node {node}",
            "{n} streams, node {node}",
            app.capture.len(),
            node = app.capture.first().map_or(0, |s| s.node_id)
        ),
        own_device: pinned(app, Direction::Capture).then(|| own_device_text(app, true, input.graph, console)),
        suggestion,
        suggestion_text,
        kind: kind_name(kind),
    }
}

fn identity_name(identity: &AppIdentity) -> String {
    identity.name.clone().or_else(|| identity.binary.clone()).unwrap_or_else(|| tr!("An application"))
}

fn rule_views(input: &Input<'_>, sources: &[SourceChoice]) -> Vec<RuleView> {
    let console = input.overview.console.as_ref();
    input
        .rules
        .rules()
        .iter()
        .map(|rule| {
            let missing = match &rule.target {
                RuleTarget::Playback { channel } => {
                    console.is_none_or(|c| c.playback_node(*channel).is_none())
                }
                RuleTarget::Capture { channel } => console.is_none_or(|c| c.capture_node(*channel).is_none()),
                RuleTarget::Node { name } => input.graph.node_by_name(name).is_none(),
            };
            let conflict =
                input.conflicts.values().find(|(_, c)| c.rule_id == rule.id).map(|(_, c)| c.message());
            let target = match &rule.target {
                RuleTarget::Node { name } => sources
                    .iter()
                    .find(|s| s.id == SourceId::Node(name.clone()))
                    .map_or_else(|| name.clone(), |s| s.name.clone()),
                other => other.describe(),
            };
            RuleView {
                id: rule.id.clone(),
                app: identity_name(&rule.app),
                playback: rule.direction == Direction::Playback,
                problem: conflict.unwrap_or_else(|| {
                    if missing {
                        tr!("{target} is not available right now.", target = target)
                    } else {
                        String::new()
                    }
                }),
                target,
            }
        })
        .collect()
}

fn combined_views(input: &Input<'_>, existing: &[ExistingSource]) -> Vec<CombinedView> {
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for item in input.installed {
        let file = item.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let slug = file.trim_start_matches(combined::FILE_PREFIX).trim_end_matches(".conf").to_owned();
        let (name, summary, status) = match &item.recipe {
            Some(recipe) => (
                recipe.description.clone(),
                recipe.summary(),
                InstallStatus::of(recipe, input.config_dir, input.graph),
            ),
            None => (
                slug.clone(),
                tr!("Written by OpenStentor; its description could not be read."),
                InstallStatus::PendingRestart,
            ),
        };
        seen.push(format!("openstentor_{}", slug.replace('-', "_")));
        out.push(CombinedView {
            slug,
            name,
            summary,
            status: match status {
                InstallStatus::NotInstalled => CombinedStatus::NotInstalled,
                InstallStatus::PendingRestart => CombinedStatus::PendingRestart,
                InstallStatus::Active { .. } => CombinedStatus::Active,
                InstallStatus::RemovalPendingRestart => CombinedStatus::RemovalPending,
            },
            status_text: status.message().to_owned(),
            path: item.path.display().to_string(),
            recognised: false,
        });
    }
    for source in existing.iter().filter(|s| s.ours && !seen.contains(&s.node_name)) {
        out.push(CombinedView {
            slug: source.node_name.trim_start_matches("openstentor_").replace('_', "-"),
            name: source.description.clone(),
            summary: describe_existing(source),
            status: CombinedStatus::RemovalPending,
            status_text: InstallStatus::RemovalPendingRestart.message().to_owned(),
            path: String::new(),
            recognised: false,
        });
    }
    for source in existing.iter().filter(|s| !s.ours) {
        out.push(CombinedView {
            slug: String::new(),
            name: source.description.clone(),
            summary: describe_existing(source),
            status: CombinedStatus::MadeByUser,
            status_text: tr!("Made by you. OpenStentor does not change it."),
            path: String::new(),
            recognised: true,
        });
    }
    out
}

fn console_view(console: &Console) -> ConsoleView {
    ConsoleView {
        mode: console.card.mode.name().to_owned(),
        routing: console.card.mode.supports_channel_routing() && console.card.profile_is_routing(),
        profile: console.card.active_profile.as_ref().map_or_else(|| "off".to_owned(), |p| p.name.clone()),
        available: console
            .playback
            .iter()
            .filter_map(|c| match c.channel {
                ChannelRef::Playback(p) => Some(p),
                ChannelRef::Capture(_) => None,
            })
            .collect(),
        nodes: console
            .playback
            .iter()
            .filter_map(|c| match c.channel {
                ChannelRef::Playback(p) => Some((p, c.node_name.clone())),
                ChannelRef::Capture(_) => None,
            })
            .collect(),
    }
}

pub(crate) fn build(mut input: Input<'_>) -> ComputerState {
    let overview = input.overview;
    let diagnosis = diagnosis::diagnose(input.graph, input.usb, input.tools);
    let existing = find_existing_sources(input.graph);
    let sources = source_choices(&input, &existing);
    let playback: Vec<AppView> = overview
        .applications
        .iter()
        .filter(|a| !a.playback.is_empty())
        .map(|a| playback_view(a, &mut input))
        .collect();
    let listeners: Vec<ListenView> = overview
        .applications
        .iter()
        .filter(|a| !a.capture.is_empty())
        .map(|a| listen_view(a, &sources, &mut input))
        .collect();
    let mut guests: Vec<GuestApp> = overview
        .applications
        .iter()
        .filter(|a| !a.playback.is_empty() || !a.capture.is_empty())
        .map(|a| GuestApp {
            key: a.key.clone(),
            name: a.display_name.clone(),
            icon: a.icon_name.as_deref().and_then(|n| input.icons.lookup(n)),
            browser: guest::is_browser(&a.identity),
            active: a.is_active(),
            routed: guest::is_routed(input.rules, &a.identity),
        })
        .collect();
    guests.sort_by_key(|g| !g.browser);
    let device_name = |name: Option<String>| {
        name.and_then(|n| input.graph.node_by_name(&n).map(|n| n.label().to_owned())).unwrap_or_default()
    };
    ComputerState {
        connected: input.graph.is_connected(),
        tools_missing: input.tools.is_some_and(|t| t.missing.iter().any(|m| m.required())),
        console: overview.console.as_ref().map(console_view),
        rules: rule_views(&input, &sources),
        combined: combined_views(&input, &existing),
        presets: PRESETS
            .iter()
            .map(|p| PresetView {
                id: p.id.to_owned(),
                name: p.name.to_owned(),
                description: p.description.to_owned(),
            })
            .collect(),
        guests,
        findings: finding_views(&diagnosis),
        default_output: device_name(input.graph.default_sink_name()),
        default_input: device_name(input.graph.default_source_name()),
        noise_plugin: input.noise_plugin.as_ref().map(|p| p.display().to_string()),
        config_dir: input.config_dir.display().to_string(),
        demo: input.demo,
        playback,
        listeners,
        sources,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computer::demo::{DemoBackend, Scenario};
    use crate::computer::{Backend, Level};
    use openstentor_computer::rules::RuleStore;

    fn state(scenario: Scenario) -> ComputerState {
        state_of(scenario, false)
    }

    fn state_of(scenario: Scenario, duo: bool) -> ComputerState {
        let dir = tempfile::tempdir().expect("dir");
        let mut backend = DemoBackend::new(scenario, duo, dir.path());
        let graph = backend.graph();
        let overview = Overview::from_graph(&graph);
        let tools = backend.tools();
        let usb = backend.usb();
        build(Input {
            graph: &graph,
            overview: &overview,
            usb: &usb,
            tools: tools.as_ref(),
            rules: &RuleStore::new(),
            conflicts: &BTreeMap::new(),
            installed: &[],
            config_dir: dir.path(),
            noise_plugin: backend.noise_plugin(),
            icons: &mut IconCache::default(),
            demo: true,
        })
    }

    #[test]
    fn the_guest_list_puts_browsers_first_and_tells_which_are_routed() {
        let state = state(Scenario::Normal);
        let browsers: Vec<&str> =
            state.guests.iter().filter(|g| g.browser).map(|g| g.name.as_str()).collect();
        assert!(browsers.contains(&"Google Chrome") && browsers.contains(&"Zen"), "{browsers:?}");
        let first_other = state.guests.iter().position(|g| !g.browser).unwrap_or(state.guests.len());
        assert!(state.guests[..first_other].iter().all(|g| g.browser));
        assert!(state.guests.iter().all(|g| !g.routed));
        let discord = state.guests.iter().find(|g| g.name == "Discord").expect("discord");
        assert!(!discord.browser);
    }

    #[test]
    fn applications_are_placed_on_the_channel_they_play_on() {
        let state = state(Scenario::Normal);
        let lane = |name: &str| state.playback.iter().find(|a| a.name == name).map(|a| a.lane);
        assert_eq!(lane("Discord"), Some(Lane::Channel(PlaybackChannel::Chat)));
        assert_eq!(lane("Google Chrome"), Some(Lane::Channel(PlaybackChannel::Music)));
        assert_eq!(lane("Game"), Some(Lane::Channel(PlaybackChannel::System)));
        assert_eq!(lane("Podcast Player"), Some(Lane::Other));
        let zen = state.playback.iter().find(|a| a.name == "Zen").expect("zen");
        assert_eq!(zen.streams, 2);
        assert!(state.findings.iter().all(|f| f.level <= Level::Info));
    }

    #[test]
    fn a_duo_names_its_usb_outputs_after_itself_and_a_pro_ii_does_not() {
        let duo = state_of(Scenario::Normal, true);
        let pro = state_of(Scenario::Normal, false);
        assert!(
            duo.default_output.contains("Duo") && !duo.default_output.contains("Pro II"),
            "{}",
            duo.default_output
        );
        assert!(pro.default_output.contains("Pro II"), "{}", pro.default_output);
    }

    #[test]
    fn an_application_that_refuses_moves_says_where_to_change_it() {
        let state = state(Scenario::Normal);
        let pinned = state.playback.iter().find(|a| a.name == "Pinned Recorder").expect("pinned");
        let text = pinned.own_device.as_deref().expect("explanation");
        assert!(text.contains("Pinned Recorder") && text.contains("RODECaster Pro II Game"), "{text}");
    }

    #[test]
    fn what_discord_hears_is_explained_and_a_better_source_is_suggested_for_calls() {
        let state = state(Scenario::Normal);
        let discord = state.listeners.iter().find(|l| l.name == "Discord").expect("discord");
        let current = discord.current.and_then(|i| state.sources.get(i)).expect("current source");
        assert_eq!(current.name, "Clean microphones and pads");
        assert!(current.recommended);
        assert!(discord.suggestion.is_none());
        assert!(state.combined.iter().any(|c| c.status == CombinedStatus::MadeByUser));
    }

    #[test]
    fn every_scenario_tells_what_is_wrong() {
        assert!(
            state(Scenario::Basic)
                .findings
                .iter()
                .any(|f| f.level == Level::Warning
                    && f.fix.as_deref().is_some_and(|t| t.contains("Multitrack")))
        );
        let profile = state(Scenario::Profile);
        assert!(profile.findings.iter().any(|f| f.action.is_some()));
        assert!(!profile.console.as_ref().expect("console").routing);
        assert!(state(Scenario::Absent).console.is_none());
        let tools = state(Scenario::Tools);
        assert!(tools.tools_missing);
        assert!(tools.findings.iter().all(|f| f.level == Level::Error));
    }
}
