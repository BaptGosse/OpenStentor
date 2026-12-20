use std::time::Duration;

use openstentor_device::codes::Certainty;
use openstentor_device::mixes::{self, DUCKER_DEPTH_DB, OUTPUTS, OutputSwitch};
use openstentor_device::mixes::{CellState, OutputKind, OutputMode};
use openstentor_device::{Session, SimulatedConsole};
use openstentor_protocol::{Change, Node, Value, decode};

const SOURCES: usize = 30;
const WAIT: Duration = Duration::from_millis(10);
const DEFAULT_MIX_MINUS: [i32; OUTPUTS] = [0, 0, 0, 0, 0, 0, 1, 0, 1, 1, 1, 1, 1];

fn node(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

fn mix(text: &str, muted: bool) -> Node {
    node(
        "MIX",
        &[
            ("mixLevelWithAnchor", Value::String(text.into())),
            ("mixLink", Value::Bool(true)),
            ("mixLinkRequest", Value::Bool(false)),
            ("mixUnlinkRequest", Value::Bool(false)),
            ("mixMute", Value::Bool(muted)),
            ("mixDisabled", Value::Bool(false)),
            ("mixRcSyncLevelRequest", Value::Double(0.0)),
        ],
    )
}

fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(node("DUCKER", &[("duckerDepth", Value::Double(-9.0))]));
    root.children.push(node("EMERGENCYMUTE", &[("emergencyMuteActive", Value::Bool(false))]));
    for colour in ["ff7aa5ff", "ffe3a33b", "ff3fb950", "ffececec"] {
        root.children.push(node(
            "HEADPHONE",
            &[("headphoneType", Value::Int(0)), ("headphoneColour", Value::String(colour.into()))],
        ));
    }
    root.children.push(node(
        "OUTPUT",
        &[
            ("outputMonAutoMute", Value::Bool(true)),
            ("outputMonAutoMuteActive", Value::Bool(true)),
            ("outputMonMute", Value::Bool(false)),
            ("outputMonFixed", Value::Bool(false)),
            ("outputMonLevel", Value::Double(0.0)),
            ("outputBTAutoMute", Value::Bool(false)),
            ("outputBTAutoMuteActive", Value::Bool(false)),
            ("outputBTMute", Value::Bool(false)),
            ("outputBTLevel", Value::Double(0.5)),
            ("outputMultiMode", Value::Int(5)),
            ("outputMultiBypass", Value::Bool(false)),
            ("outputPrefader", Value::Bool(false)),
            ("recordingCompressionQuality", Value::Int(0)),
            ("recordingMultitrackMode", Value::Int(2)),
            ("recordingProcessingBypass", Value::Bool(false)),
        ],
    ));
    for i in 0..10 {
        root.children.push(node(
            "STREAMERXMIXPRESET",
            &[
                ("streamerXPresetName", Value::String(format!("Preset {}", i + 1))),
                ("streamerXPresetCreated", Value::Bool(i < 4)),
            ],
        ));
    }
    for on in DEFAULT_MIX_MINUS {
        root.children.push(node("MIXMINUSES", &[("outputMixMinus", Value::Int(on))]));
    }
    for _ in 0..17 {
        root.children.push(node("RCSYNCMIXMINUES", &[("outputMixMinus", Value::Int(0))]));
    }
    for source in 0..SOURCES {
        for output in 0..OUTPUTS {
            let text = if source < 3 { "0.330709|0.330709" } else { "-1|0" };
            root.children.push(mix(text, source == 1 && output == 8));
        }
    }
    for _ in 0..9 * 17 {
        let mut sync = mix("0.7|-1", false);
        sync.name = "RCSYNCMIX".into();
        root.children.push(sync);
    }
    for _ in 0..SOURCES {
        root.children.push(node("STREAMERXSTREAMMIX", &[("streammixmixLevel", Value::Double(0.7))]));
    }
    for id in 0..SOURCES {
        root.children.push(node("INPUTSOURCE", &[("inputId", Value::Int(id as i32))]));
    }
    root.children.push(node(
        "MASTERCHANNEL",
        &[("masterCompellorOn", Value::Bool(true)), ("masterDelaySeconds", Value::Double(0.0))],
    ));
    root.children.push(node("AUDIO", &[("activeStreamerXMixPreset", Value::Int(0))]));
    root.children.push(node(
        "SYSTEM",
        &[("disableAllHeadphoneOutputs", Value::Bool(false)), ("rcSyncState", Value::Int(0))],
    ));
    root
}

fn property(change: Change) -> (Vec<usize>, String, Value) {
    let Change::PropertyChanged { path, name, value } = change else { panic!("property write") };
    (path, name, value)
}

#[test]
fn reads_the_layout_of_firmware_1_7_7() {
    let tree = console();
    let m = mixes::read(&tree);
    assert_eq!(m.matrix.len(), SOURCES);
    assert!(m.matrix.iter().all(|s| s.cells.len() == OUTPUTS));
    assert!(m.matrix[0].cells.iter().all(|c| c.audible() && c.linked()));
    assert!(m.matrix[3].cells.iter().all(|c| c.silent()));
    assert!(m.matrix[1].cells[8].muted && !m.matrix[1].cells[8].audible());
    let enabled: Vec<bool> = m.mix_minuses.iter().map(|x| x.is_mix_minus()).collect();
    assert_eq!(enabled, DEFAULT_MIX_MINUS.map(|v| v == 1));
    assert_eq!(m.headphones.len(), 4);
    assert_eq!(m.headphones[0].colour, Some(0xff7a_a5ff));
    assert_eq!(m.headphones[2].kind, Some(mixes::HeadphoneType::Nth100));
    assert_eq!(m.outputs.monitor.auto_mute_active, Some(true));
    assert_eq!(m.outputs.bluetooth.level, Some(0.5));
    assert_eq!(m.outputs.multitrack, Some(mixes::MultitrackMode::PostFaderExpanded));
    assert_eq!(m.ducker_depth, Some(-9.0));
    assert_eq!(m.emergency_mute, Some(false));
    assert_eq!(m.headphones_disabled, Some(false));
    assert_eq!(m.streamer_x.presets.len(), 10);
    assert_eq!(m.streamer_x.presets.iter().filter(|p| p.created).count(), 4);
    assert_eq!(m.streamer_x.active_preset, Some(0));
    assert_eq!(m.streamer_x.levels.len(), SOURCES);
    assert_eq!(m.rc_sync.mix_minuses.len(), 17);
    assert_eq!(m.rc_sync.blocks.len(), 9);
    assert_eq!(m.rc_sync.state, Some(0));
}

#[test]
fn an_empty_tree_reads_as_nothing() {
    let m = mixes::read(&Node::new("Rodecaster"));
    assert!(m.matrix.is_empty() && m.mix_minuses.is_empty() && m.headphones.is_empty());
    assert_eq!(m.outputs, mixes::Outputs::default());
    assert_eq!(m.ducker_depth, None);
    assert!(mixes::mix_mute_write(&Node::new("Rodecaster"), 0, 0, true).is_none());
    assert!(mixes::ducker_depth_write(&Node::new("Rodecaster"), -6.0).is_none());
}

#[test]
fn output_names_follow_the_console_order() {
    let names: Vec<&str> = (0..OUTPUTS).map(|i| mixes::output_info(i).name).collect();
    assert_eq!(names[..4], ["Headphones 1", "Headphones 2", "Headphones 3", "Headphones 4"]);
    assert_eq!(names[4..7], ["Monitor", "Recording", "Bluetooth"]);
    assert_eq!(names[7..10], ["USB 1", "USB 1 chat", "USB 2"]);
    assert_eq!(names[10..], ["CallMe 1", "CallMe 2", "CallMe 3"]);
    for (i, on) in DEFAULT_MIX_MINUS.iter().enumerate() {
        let kind = mixes::output_info(i).kind;
        let leads_to_a_source = matches!(
            kind,
            OutputKind::Bluetooth | OutputKind::Usb1Chat | OutputKind::Usb2 | OutputKind::CallMe(_)
        );
        assert_eq!(*on == 1, leads_to_a_source, "{kind:?}");
    }
    assert!((0..OUTPUTS).all(|i| mixes::output_info(i).certainty >= Certainty::Likely));
    assert_eq!(mixes::output_info(12).certainty, Certainty::Likely);
    assert_eq!(mixes::output_info(13).certainty, Certainty::Unknown);
}

#[test]
fn a_cell_cycles_through_its_three_states_on_the_simulated_console() {
    let mut session = Session::new(SimulatedConsole::new("Simulated RØDECaster", console()));
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let state = |session: &Session<SimulatedConsole>| {
        let tree = session.tree().expect("tree");
        let path = mixes::mix_path(tree, 0, 4).expect("cell");
        mixes::cell_state(tree.at(&path).expect("node"))
    };
    assert_eq!(state(&session), CellState::Linked);
    for expected in [CellState::Unlinked, CellState::Disabled, CellState::Linked] {
        let writes = mixes::cell_cycle_writes(session.tree().expect("tree"), 0, 4);
        assert!(!writes.is_empty());
        for change in writes {
            let (path, name, value) = property(change);
            session.set_property(path, &name, value).expect("write");
        }
        session.drain(WAIT).expect("drain");
        let console = session.transport_mut().tree.clone().expect("console");
        let path = mixes::mix_path(&console, 0, 4).expect("cell");
        assert_eq!(mixes::cell_state(console.at(&path).expect("node")), expected);
        assert_eq!(state(&session), expected, "the mirror follows what the console reports");
    }
}

#[test]
fn the_three_output_modes_are_written_as_codes() {
    let tree = console();
    for (mode, code) in [(OutputMode::MainMix, 0), (OutputMode::MixMinus, 1), (OutputMode::Custom, 2)] {
        let (_, name, value) = property(mixes::output_mode_write(&tree, 3, mode).expect("write"));
        assert_eq!((name.as_str(), value), ("outputMixMinus", Value::Int(code)));
    }
}

#[test]
fn writes_target_switches_never_levels() {
    let tree = console();
    let mute = property(mixes::mix_mute_toggle(&tree, 1, 8).expect("mute"));
    assert_eq!(mute.0, mixes::mix_path(&tree, 1, 8).expect("path"));
    assert_eq!((mute.1.as_str(), mute.2), ("mixMute", Value::Bool(false)));

    let minus = property(mixes::output_mode_write(&tree, 7, OutputMode::MixMinus).expect("mix-minus"));
    assert_eq!((minus.1.as_str(), minus.2), ("outputMixMinus", Value::Int(1)));

    let monitor = property(mixes::output_switch_toggle(&tree, OutputSwitch::MonitorMute).expect("monitor"));
    assert_eq!((monitor.1.as_str(), monitor.2), ("outputMonMute", Value::Bool(true)));
    let auto = property(mixes::output_switch_toggle(&tree, OutputSwitch::BluetoothAutoMute).expect("auto"));
    assert_eq!((auto.1.as_str(), auto.2), ("outputBTAutoMute", Value::Bool(true)));

    let bt = property(mixes::bluetooth_level_write(&tree, 1.4).expect("bt"));
    assert_eq!((bt.1.as_str(), bt.2), ("outputBTLevel", Value::Double(1.0)));
    assert!(mixes::bluetooth_level_write(&tree, f64::NAN).is_none());

    let ducker = property(mixes::ducker_depth_write(&tree, -99.0).expect("ducker"));
    assert_eq!((ducker.1.as_str(), ducker.2), ("duckerDepth", Value::Double(DUCKER_DEPTH_DB.0)));
    let ducker = property(mixes::ducker_depth_write(&tree, -6.44).expect("ducker"));
    assert_eq!(ducker.2, Value::Double(-6.4));

    let preset = property(mixes::streamer_preset_write(&tree, 3).expect("preset"));
    assert_eq!((preset.1.as_str(), preset.2), ("activeStreamerXMixPreset", Value::Int(3)));
    assert!(mixes::streamer_preset_write(&tree, 4).is_none(), "empty slot");
    assert!(mixes::streamer_preset_write(&tree, 10).is_none());

    let all = [
        mixes::mix_mute_write(&tree, 0, 0, true),
        mixes::output_mode_write(&tree, 0, OutputMode::MixMinus),
        mixes::output_switch_write(&tree, OutputSwitch::MonitorAutoMute, false),
        mixes::output_switch_write(&tree, OutputSwitch::BluetoothMute, true),
        mixes::bluetooth_level_write(&tree, 0.2),
        mixes::ducker_depth_write(&tree, -3.0),
        mixes::streamer_preset_write(&tree, 1),
    ];
    let forbidden = [
        "mixLevelWithAnchor",
        "outputMonLevel",
        "outputMonFixed",
        "streammixmixLevel",
        "emergencyMuteActive",
    ];
    for change in all.into_iter().map(|c| c.expect("write")) {
        let (_, name, _) = property(change);
        assert!(!forbidden.contains(&name.as_str()), "{name} must stay read-only");
    }
}

#[test]
fn writes_reach_the_simulated_console() {
    let mut session = Session::new(SimulatedConsole::new("Simulated RØDECaster", console()));
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let tree = session.tree().expect("tree").clone();
    let changes = [
        mixes::mix_mute_write(&tree, 2, 4, true).expect("mute"),
        mixes::mix_minus_toggle(&tree, 6).expect("mix-minus"),
        mixes::ducker_depth_write(&tree, -12.0).expect("ducker"),
        mixes::streamer_preset_write(&tree, 2).expect("preset"),
    ];
    for change in changes {
        session.send_change(change).expect("write");
    }
    assert_eq!(session.poll(WAIT).expect("poll"), None);

    for tree in
        [session.transport_mut().tree.clone().expect("console"), session.tree().expect("mirror").clone()]
    {
        let m = mixes::read(&tree);
        assert!(m.matrix[2].cells[4].muted);
        assert!(!m.mix_minuses[6].is_mix_minus());
        assert_eq!(m.ducker_depth, Some(-12.0));
        assert_eq!(m.streamer_x.active_preset, Some(2));
        assert_eq!(m.matrix[2].cells[4].value.map(|v| v.level), Some(0.330_709), "the level is untouched");
    }
}

#[test]
fn real_console_layout() {
    let Some(path) = std::env::var_os("OPENSTENTOR_REAL_STATE") else { return };
    let message = std::fs::read(path).expect("read state file");
    let Ok(Change::FullSync(tree)) = decode(&message) else { panic!("not a full sync") };
    let m = mixes::read(&tree);
    assert_eq!(mixes::outputs_per_source(&tree), OUTPUTS);
    assert_eq!(m.matrix.len(), SOURCES);
    assert_eq!(m.mix_minuses.len(), OUTPUTS);
    assert_eq!(m.headphones.len(), 4);
    assert!(m.headphones.iter().all(|h| h.colour.is_some()));
    assert!(m.outputs.path.is_some() && m.outputs.bluetooth.level.is_some());
    assert!(m.ducker_depth.is_some() && m.emergency_mute.is_some());
    assert_eq!(m.streamer_x.presets.len(), 10);
    assert_eq!(m.streamer_x.levels.len(), SOURCES);
    assert_eq!(m.rc_sync.mix_minuses.len(), 17);
    assert_eq!(m.rc_sync.blocks.len(), 9);
    assert!(m.matrix.iter().flat_map(|s| &s.cells).all(|c| c.value.is_some()));
}
