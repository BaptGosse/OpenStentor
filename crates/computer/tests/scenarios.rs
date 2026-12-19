//! Scenarios over recorded, anonymised `pw-dump` samples (see `tests/fixtures/generate.py`).

use std::sync::Mutex;
use std::time::Instant;

use openstentor_computer::apps::{AppIdentity, Destination, Direction, Overview};
use openstentor_computer::console::{CaptureChannel, ChannelRef, Console, PlaybackChannel, UsbMode};
use openstentor_computer::graph::Graph;
use openstentor_computer::monitor::{MonitorEvent, consume};
use openstentor_computer::rules::{Reconciler, RuleStore, RuleTarget};
use serde_json::Value;

const DYNAMIC: &str = include_str!("fixtures/dynamic.json");
const BASIC: &str = include_str!("fixtures/basic.json");
const APPEARS: &str = include_str!("fixtures/update-appears.json");
const MOVED: &str = include_str!("fixtures/update-moved.json");
const DISAPPEARS: &str = include_str!("fixtures/update-disappears.json");
const RESTART: &str = include_str!("fixtures/restart.json");

fn objects(text: &str) -> Vec<Value> {
    serde_json::from_str(text).expect("the fixture is valid JSON")
}

fn app<'a>(overview: &'a Overview, name: &str) -> Option<&'a openstentor_computer::Application> {
    overview.applications.iter().find(|a| a.display_name == name)
}

fn values_of<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let marker = format!("\"{key}\": \"");
    text.split(marker.as_str()).skip(1).filter_map(|rest| rest.split('"').next()).collect()
}

#[test]
fn fixtures_carry_no_personal_data() {
    for text in [DYNAMIC, BASIC, APPEARS, MOVED, DISAPPEARS, RESTART] {
        for (key, allowed) in [
            ("application.process.user", "testuser"),
            ("application.process.host", "testhost"),
            ("application.process.machine-id", "00000000000000000000000000000000"),
            ("api.bluez5.address", "00:11:22:33:44:55"),
            ("device.serial", "RØDE_RODECaster_Pro_II_TESTSERIAL0"),
        ] {
            for value in values_of(text, key) {
                assert_eq!(value, allowed, "{key}");
            }
        }
        for node in values_of(text, "node.name").iter().filter(|n| n.contains("RODECaster_Pro_II_")) {
            assert!(node.contains("RODECaster_Pro_II_TESTSERIAL0"), "{node}");
        }
    }
}

#[test]
fn dynamic_mode_lists_six_playback_and_the_capture_channels() {
    let graph = Graph::from_dump(DYNAMIC).unwrap();
    let console = Console::detect(&graph).unwrap();
    assert_eq!(console.card.mode, UsbMode::DynamicMultitrack);
    assert_eq!(console.card.product_id, 0x0094);
    assert!(console.card.profile_is_routing());
    let playback: Vec<_> = console.playback.iter().map(|c| c.channel.display_name()).collect();
    assert_eq!(playback, ["System", "Chat", "Game", "Music", "Virtual A", "Virtual B"]);
    let capture: Vec<_> = console.capture.iter().map(|c| c.channel.display_name()).collect();
    assert_eq!(
        capture,
        [
            "Main mix",
            "Fader 1",
            "Fader 2",
            "Fader 3",
            "Fader 4",
            "Fader 5",
            "Fader 6",
            "Virtual fader 1",
            "Virtual fader 2",
            "Virtual fader 3",
            "Chat send"
        ]
    );
    assert!(console.missing_playback().is_empty());
}

#[test]
fn basic_mode_only_offers_the_stereo_pair() {
    let graph = Graph::from_dump(BASIC).unwrap();
    let console = Console::detect(&graph).unwrap();
    assert_eq!(console.card.mode, UsbMode::Basic);
    assert!(console.playback_node(PlaybackChannel::Game).is_none());
    assert!(console.capture_node(CaptureChannel::Fader(1)).is_none());
    assert!(console.capture_node(CaptureChannel::Main).is_some());
    assert!(console.missing_playback().is_empty());
}

#[test]
fn applications_show_their_current_channel() {
    let graph = Graph::from_dump(DYNAMIC).unwrap();
    let overview = Overview::from_graph(&graph);
    let on = |name: &str| -> Destination { app(&overview, name).unwrap().playback[0].destination.clone() };
    assert_eq!(on("Discord"), Destination::Console(ChannelRef::Playback(PlaybackChannel::Chat)));
    assert_eq!(on("spotify"), Destination::Console(ChannelRef::Playback(PlaybackChannel::System)));
    assert_eq!(on("Google Chrome"), Destination::Console(ChannelRef::Playback(PlaybackChannel::Music)));
    let zen = app(&overview, "Zen").unwrap();
    assert_eq!(zen.playback.len(), 2);
    assert_eq!(zen.icon_name.as_deref(), Some("app.zen_browser.zen"));
    assert_eq!(zen.playback[0].volume.map(|v| (v - 1.0).abs() < 1e-6), Some(true));
    let discord = app(&overview, "Discord").unwrap();
    assert_eq!(discord.capture.len(), 1);
    assert!(matches!(discord.capture[0].destination, Destination::Device { .. }));
    assert_eq!(discord.icon_name.as_deref(), Some("discord"));
    assert!(app(&overview, "loopback-internal").is_none());
    assert!(overview.applications.iter().all(|a| !a.display_name.starts_with("Monitor")));
}

#[test]
fn other_devices_exclude_the_console_and_flag_virtual_sources() {
    let graph = Graph::from_dump(DYNAMIC).unwrap();
    let overview = Overview::from_graph(&graph);
    assert!(overview.devices.iter().all(|d| !d.name.contains("RODECaster")));
    let headset = overview.devices.iter().find(|d| d.name.starts_with("bluez_output")).unwrap();
    assert_eq!(headset.direction, Direction::Playback);
    let micros = overview.devices.iter().find(|d| d.name == "Micros").unwrap();
    assert!(micros.is_virtual);
}

#[test]
fn a_stream_appears_moves_and_disappears() {
    let mut graph = Graph::from_dump(DYNAMIC).unwrap();
    assert!(app(&Overview::from_graph(&graph), "Late Player").is_none());

    graph.apply_update(&objects(APPEARS));
    let overview = Overview::from_graph(&graph);
    let late = app(&overview, "Late Player").unwrap();
    assert_eq!(
        late.playback[0].destination,
        Destination::Console(ChannelRef::Playback(PlaybackChannel::System))
    );

    graph.apply_update(&objects(MOVED));
    let overview = Overview::from_graph(&graph);
    let late = app(&overview, "Late Player").unwrap();
    assert_eq!(
        late.playback[0].destination,
        Destination::Console(ChannelRef::Playback(PlaybackChannel::Music))
    );

    graph.apply_update(&objects(DISAPPEARS));
    assert!(app(&Overview::from_graph(&graph), "Late Player").is_none());
    assert!(graph.node(620).is_none());
}

#[test]
fn a_remembered_rule_applies_when_the_stream_appears_and_stops_once_satisfied() {
    let mut graph = Graph::from_dump(DYNAMIC).unwrap();
    graph.apply_update(&objects(APPEARS));
    let identity =
        AppIdentity { name: Some("Late Player".into()), binary: Some("late-player".into()), app_id: None };
    let mut rules = RuleStore::new();
    rules.remember(&identity, Direction::Playback, RuleTarget::Playback { channel: PlaybackChannel::Music });
    let mut reconciler = Reconciler::new();

    let overview = Overview::from_graph(&graph);
    let plan = reconciler.plan(&overview, &graph, &rules, Instant::now());
    assert_eq!(plan.moves.len(), 1);
    assert_eq!(plan.moves[0].app, "Late Player");

    graph.apply_update(&objects(MOVED));
    let overview = Overview::from_graph(&graph);
    let plan = reconciler.plan(&overview, &graph, &rules, Instant::now());
    assert!(plan.moves.is_empty() && plan.conflicts.is_empty());
}

#[test]
fn a_stream_with_a_renamed_binary_still_matches_its_rule() {
    let graph = Graph::from_dump(DYNAMIC).unwrap();
    let overview = Overview::from_graph(&graph);
    let mut rules = RuleStore::new();
    let before_update =
        AppIdentity { name: Some("Google Chrome".into()), binary: Some("chrome".into()), app_id: None };
    rules.remember(
        &before_update,
        Direction::Playback,
        RuleTarget::Playback { channel: PlaybackChannel::Game },
    );
    let chrome = app(&overview, "Google Chrome").unwrap();
    assert_eq!(chrome.identity.binary.as_deref(), Some("chrome (deleted)"));
    assert!(rules.rule_for(&chrome.identity, Direction::Playback).is_some());
    let plan = Reconciler::new().plan(&overview, &graph, &rules, Instant::now());
    assert_eq!(plan.moves.len(), 1);
    assert_eq!(plan.moves[0].target_label, "Game");
}

#[test]
fn pipewire_restart_inside_one_monitor_stream_rebuilds_the_graph() {
    let stream = format!("{DYNAMIC}\n{APPEARS}\n{RESTART}\n{APPEARS}\n");
    let graph = Mutex::new(Graph::new());
    let mut events = Vec::new();
    consume(stream.as_bytes(), &graph, |e| events.push(e)).unwrap();
    let graph = graph.into_inner().unwrap();
    let names: Vec<String> = events.iter().map(|e| format!("{e:?}")).collect();
    assert_eq!(names, ["Connected", "Updated", "Restarted", "Updated", "Updated"]);
    assert!(matches!(events[2], MonitorEvent::Restarted));
    let overview = Overview::from_graph(&graph);
    assert!(app(&overview, "Discord").is_none(), "streams from before the restart are gone");
    assert!(app(&overview, "Late Player").is_some());
    assert!(Console::detect(&graph).is_some());
}

#[test]
fn defaults_and_requested_targets_come_from_the_default_metadata() {
    let mut graph = Graph::from_dump(DYNAMIC).unwrap();
    assert!(graph.default_sink_name().unwrap().ends_with("HiFi__Speaker__sink"));
    assert_eq!(graph.default_source_name().as_deref(), Some("bluez_input.00:11:22:33:44:55"));
    graph.apply_update(&objects(APPEARS));
    let music = graph
        .nodes()
        .find(|n| n.name.ends_with("HiFi__Line11__sink") && n.is_sink())
        .and_then(|n| n.serial)
        .unwrap();
    let update = serde_json::json!([{
        "id": 98, "type": "PipeWire:Interface:Metadata", "props": {"metadata.name": "default"},
        "metadata": [{"subject": 620, "key": "target.object", "type": "Spa:Id", "value": music}]
    }]);
    graph.apply_update(update.as_array().unwrap());
    let overview = Overview::from_graph(&graph);
    let late = app(&overview, "Late Player").unwrap();
    assert_eq!(late.playback[0].requested, Some(openstentor_computer::graph::TargetRef::Serial(music)));
}
