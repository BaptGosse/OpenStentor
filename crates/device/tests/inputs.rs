use std::time::Duration;

use openstentor_device::codes::Certainty;
use openstentor_device::controls::strips;
use openstentor_device::inputs::{
    self, MICROPHONE_GAIN_DB, MicrophoneType, NO_SOURCE, Phantom, SignalPath, channel_source_write,
    colour_write, microphone_gain_write, microphone_type_plan, nudge_microphone_gain, phantom_power_write,
    phase_flip_write,
};
use openstentor_device::{Session, SimulatedConsole};
use openstentor_protocol::{Change, Node, Value, apply};

const WAIT: Duration = Duration::from_millis(10);

fn node(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

fn source(id: i32, power: i32, input_type: i32, call_slot: i32) -> Node {
    node(
        "INPUTSOURCE",
        &[
            ("inputId", Value::Int(id)),
            ("inputColour", Value::String("ffd43580".into())),
            ("inputDigitalGain", Value::Int(-12)),
            ("inputInstrumentGain", Value::Int(0)),
            ("inputMicrophoneGain", Value::Int(39)),
            ("inputPower", Value::Int(power)),
            ("inputType", Value::Int(input_type)),
            ("inputPhaseFlip", Value::Bool(false)),
            ("inputMicrophoneType", Value::Int(3)),
            ("inputWirelessSN", Value::String(String::new())),
            ("inputSipCallSlot", Value::Int(call_slot)),
            ("inputRcvAudioSourceType", Value::Int(-1)),
        ],
    )
}

/// A console-shaped tree: panel with faders, ten channels, thirty sources in reverse order.
fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = node("PHYSICALINTERFACE", &[]);
    for _ in 0..10 {
        panel.children.push(node("FADER", &[("faderMax", Value::Int(127)), ("faderLevel", Value::Int(0))]));
    }
    root.children.push(panel);
    for src in [0, 1, 2, 7, 13, 8, 12, 11, 10, -1] {
        root.children.push(node("CHANNEL", &[("channelInputSource", Value::Int(src))]));
    }
    for id in (0..30).rev() {
        let (power, input_type) = match id {
            0 => (1, 0),
            1..=6 => (0, 0),
            19 | 20 => (0, 3),
            _ => (-1, -1),
        };
        let call_slot = if (16..=18).contains(&id) { id - 16 } else { -1 };
        root.children.push(source(id, power, input_type, call_slot));
    }
    root
}

fn applied(tree: &Node, change: &Change) -> Node {
    let mut root = Some(tree.clone());
    assert!(apply(&mut root, change), "change applies: {change:?}");
    root.expect("tree")
}

#[test]
fn every_source_parses_with_its_id() {
    let tree = console();
    let all = inputs::inputs(&tree);
    assert_eq!(all.len(), 30);
    let mut ids: Vec<i64> = all.iter().map(|i| i.id).collect();
    ids.sort_unstable();
    assert_eq!(ids, (0..30).collect::<Vec<_>>());
    let combo = inputs::input(&tree, 0).expect("combo 1");
    assert!(combo.is_combo() && combo.phantom_available() && combo.phantom_on() && combo.has_preamp());
    assert_eq!(combo.colour, Some(0xffd4_3580));
    assert_eq!(combo.microphone_gain, Some(39));
    assert_eq!(combo.digital_gain, Some(-12));
    assert_eq!(combo.instrument_gain, Some(0));
    assert_eq!(combo.microphone_type, Some(MicrophoneType::Condenser));
    assert_eq!(combo.power, Some(Phantom::On));
    assert_eq!(combo.signal_path, Some(SignalPath::Microphone));
    assert_eq!(combo.phase_flip, Some(false));
    assert_eq!(combo.receiver_source_type, Some(-1));
    let usb = inputs::input(&tree, 9).expect("source 10");
    assert!(!usb.is_combo() && !usb.phantom_available() && !usb.has_preamp());
}

#[test]
fn non_input_nodes_are_rejected() {
    assert!(inputs::Input::from_node(vec![0], &node("CHANNEL", &[("inputId", Value::Int(0))])).is_none());
    assert!(inputs::Input::from_node(vec![0], &node("INPUTSOURCE", &[])).is_none());
    let sparse = inputs::Input::from_node(vec![3], &node("INPUTSOURCE", &[("inputId", Value::Int(5))]))
        .expect("sparse");
    assert_eq!(sparse.id, 5);
    assert_eq!(sparse.colour, None);
    assert!(!sparse.phantom_available() && !sparse.has_preamp());
}

#[test]
fn strips_and_channels_lead_to_their_source() {
    let tree = console();
    let source_index = |id: i64| inputs::input_path(&tree, id).expect("source path");
    assert_eq!(source_index(29), vec![11]);
    assert_eq!(source_index(0), vec![40]);
    let strips = strips(&tree);
    assert_eq!(inputs::strip_input_path(&tree, &strips[0]), Some(source_index(0)));
    assert_eq!(inputs::strip_input_path(&tree, &strips[4]), Some(source_index(13)));
    assert_eq!(inputs::strip_input_path(&tree, &strips[9]), None);
    assert_eq!(inputs::channel_input_path(&tree, 3), Some(source_index(7)));
    assert_eq!(inputs::channel_source(&tree, 9), None);
}

#[test]
fn labels_name_every_source_and_say_how_sure_they_are() {
    let tree = console();
    let label = |id| inputs::input(&tree, id).expect("input").label();
    assert_eq!(label(1).text, "Input 2");
    assert_eq!(label(1).certainty, Certainty::Confirmed);
    assert_eq!(label(17).text, "CallMe 2");
    assert_eq!(label(19).text, "Wireless 1");
    assert_eq!(label(14).text, "Virtual A");
    assert_eq!(label(14).certainty, Certainty::Decoded);
}

#[test]
fn gain_writes_clamp_and_apply() {
    let tree = console();
    let path = inputs::input_path(&tree, 0).expect("path");
    let change = microphone_gain_write(&tree, 0, 40).expect("write");
    assert_eq!(
        change,
        Change::PropertyChanged {
            path: path.clone(),
            name: "inputMicrophoneGain".into(),
            value: Value::Int(40)
        }
    );
    let after = applied(&tree, &change);
    assert_eq!(inputs::input(&after, 0).and_then(|i| i.microphone_gain), Some(40));

    let top = microphone_gain_write(&tree, 0, i32::MAX).expect("top");
    assert_eq!(
        top,
        Change::PropertyChanged {
            path: path.clone(),
            name: "inputMicrophoneGain".into(),
            value: Value::Int(*MICROPHONE_GAIN_DB.end()),
        }
    );
    assert_eq!(microphone_gain_write(&tree, 9, 40), None, "no preamp");
    assert_eq!(microphone_gain_write(&tree, 30, 40), None, "no such input");
}

#[test]
fn nudges_move_from_the_current_gain() {
    let tree = console();
    let down = nudge_microphone_gain(&tree, 0, -1).expect("down");
    let after = applied(&tree, &down);
    assert_eq!(inputs::input(&after, 0).and_then(|i| i.microphone_gain), Some(38));

    let at_top = applied(&tree, &microphone_gain_write(&tree, 0, 76).expect("top"));
    assert_eq!(nudge_microphone_gain(&at_top, 0, 5), None, "already at the top");
    assert_eq!(nudge_microphone_gain(&tree, 9, 1), None, "no preamp");
}

#[test]
fn phantom_power_only_where_available() {
    let tree = console();
    let off = phantom_power_write(&tree, 0, false).expect("off");
    assert!(!inputs::input(&applied(&tree, &off), 0).expect("input").phantom_on());
    let on = phantom_power_write(&tree, 2, true).expect("on");
    assert_eq!(
        on,
        Change::PropertyChanged {
            path: inputs::input_path(&tree, 2).expect("path"),
            name: "inputPower".into(),
            value: Value::Int(1),
        }
    );
    assert_eq!(phantom_power_write(&tree, 12, true), None);
}

#[test]
fn phase_and_microphone_type_writes() {
    let tree = console();
    let flip = phase_flip_write(&tree, 9, true).expect("flip");
    assert_eq!(inputs::input(&applied(&tree, &flip), 9).and_then(|i| i.phase_flip), Some(true));

    let plan = microphone_type_plan(&tree, 0, MicrophoneType::Sm7b).expect("plan");
    let mut after = tree.clone();
    for change in &plan.changes {
        after = applied(&after, change);
    }
    let input = inputs::input(&after, 0).expect("input");
    assert_eq!(input.microphone_type, Some(MicrophoneType::Sm7b));
    assert_eq!(input.microphone_gain, Some(55));
    assert!(microphone_type_plan(&tree, 9, MicrophoneType::Dynamic).is_none(), "no preamp");
    assert!(microphone_type_plan(&tree, 0, MicrophoneType::Wireless).is_none());
}

#[test]
fn the_signal_path_is_never_written_by_the_session() {
    let mut session = Session::new(SimulatedConsole::sample());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let path = inputs::input_path(session.tree().expect("tree"), 0).expect("path");
    let result = session.set_property(path, "inputType", Value::Int(0));
    assert!(result.is_err(), "the guard refuses inputType");
}

#[test]
fn colour_writes_use_the_console_format() {
    let tree = console();
    let change = colour_write(&tree, 4, 0xff00_47ff).expect("colour");
    match &change {
        Change::PropertyChanged { name, value, .. } => {
            assert_eq!(name, "inputColour");
            assert_eq!(value, &Value::String("ff0047ff".into()));
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(inputs::input(&applied(&tree, &change), 4).and_then(|i| i.colour), Some(0xff00_47ff));
    assert_eq!(colour_write(&tree, 42, 0), None);
}

#[test]
fn channel_sources_can_be_assigned_and_cleared() {
    let tree = console();
    let assign = channel_source_write(&tree, 4, Some(14)).expect("assign");
    assert_eq!(
        assign,
        Change::PropertyChanged { path: vec![5], name: "channelInputSource".into(), value: Value::Int(14) }
    );
    assert_eq!(inputs::channel_source(&applied(&tree, &assign), 4), Some(14));

    let clear = channel_source_write(&tree, 4, None).expect("clear");
    assert_eq!(
        clear,
        Change::PropertyChanged {
            path: vec![5],
            name: "channelInputSource".into(),
            value: Value::Int(NO_SOURCE as i32),
        }
    );
    assert_eq!(channel_source_write(&tree, 4, Some(30)), None, "no such input");
    assert_eq!(channel_source_write(&tree, 10, Some(1)), None, "no such channel");
}

#[test]
fn writes_reach_the_simulated_console() {
    let mut session = Session::new(SimulatedConsole::sample());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    let tree = session.tree().expect("tree").clone();

    let colour = colour_write(&tree, 2, 0xff12_3456).expect("colour");
    let assign = channel_source_write(&tree, 0, Some(3)).expect("assign");
    for change in [colour, assign] {
        let Change::PropertyChanged { path, name, value } = change else { panic!("property write") };
        session.set_property(path, &name, value).expect("write");
    }
    assert_eq!(session.poll(WAIT).expect("poll"), None);

    let console = session.transport_mut().tree.clone().expect("console tree");
    assert_eq!(inputs::input(&console, 2).and_then(|i| i.colour), Some(0xff12_3456));
    assert_eq!(inputs::channel_source(&console, 0), Some(3));
    let mirror = session.tree().expect("mirror");
    assert_eq!(inputs::channel_source(mirror, 0), Some(3));
    let sample = inputs::input(mirror, 0).expect("sample input");
    assert!(!format!("{sample:?}").contains("TX000000"));
}
