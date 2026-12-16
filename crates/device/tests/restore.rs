use std::time::Duration;

use opencaster_device::pads::{self, PadType};
use opencaster_device::restore::{self, Category, Danger, Options, Selection};
use opencaster_device::{ExportOptions, Session, Show, SimulatedConsole};
use opencaster_protocol::{Change, Node, Value};

fn connect() -> Session<SimulatedConsole> {
    let mut session = Session::new(SimulatedConsole::realistic());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

fn set(tree: &mut Node, node: &str, nth: usize, key: &str, value: Value) {
    let index = tree.children_named(node).nth(nth).map(|(i, _)| i).expect("node");
    tree.children[index].set(key, value);
}

fn get(tree: &Node, node: &str, nth: usize, key: &str) -> Option<Value> {
    tree.children_named(node).nth(nth).and_then(|(_, n)| n.prop(key).cloned())
}

fn pads_of(tree: &mut Node) -> &mut Node {
    let (path, _) = tree.find("SOUNDPADS").expect("pads");
    tree.at_mut(&path).expect("pads")
}

const EXCLUDED: &[&str] = &[
    "mixLevelWithAnchor",
    "wifiSSID",
    "staticIpSet",
    "systemSerialNumber",
    "transferModeType",
    "remountPadStorage",
    "recordState",
    "hasValidToken",
    "screenTouched",
    "padActive",
    "padProgress",
    "padFilePath",
    "channelCueEnable",
    "outputMonLevel",
];

fn saved_show(live: &Node) -> Show {
    let mut console = SimulatedConsole::new("Saved", live.clone());
    console.move_fader(1, 20);
    console.move_fader(6, 100);
    let mut saved = console.tree.expect("tree");
    set(&mut saved, "CHANNEL", 0, "eqOn", Value::Bool(false));
    set(&mut saved, "CHANNEL", 4, "channelOutputMute", Value::Bool(true));
    set(&mut saved, "INPUTSOURCE", 2, "inputMicrophoneGain", Value::Int(42));
    set(&mut saved, "EFFECTS_PARAMETERS", 1, "reverbMix", Value::Double(0.25));
    set(&mut saved, "MASTERCHANNEL", 0, "masterCompellorOn", Value::Bool(false));
    set(&mut saved, "MIX", 10, "mixMute", Value::Bool(true));
    set(&mut saved, "OUTPUT", 0, "outputBTLevel", Value::Double(0.75));
    set(&mut saved, "GUI", 0, "screenBrightness", Value::Int(128));
    set(&mut saved, "THEME", 0, "themeId", Value::Int(1));
    set(&mut saved, "SYSTEM", 0, "systemDateTime24h", Value::Bool(true));

    set(&mut saved, "MIX", 39, "mixLevelWithAnchor", Value::String("0.1|0.1".into()));
    set(&mut saved, "NETWORK", 0, "wifiSSID", Value::String("elsewhere".into()));
    set(&mut saved, "NETWORK", 0, "staticIpSet", Value::Bool(true));
    set(&mut saved, "SYSTEM", 0, "systemSerialNumber", Value::String("YY".into()));
    set(&mut saved, "SYSTEM", 0, "transferModeType", Value::Int(2));
    set(&mut saved, "SYSTEM", 0, "remountPadStorage", Value::Bool(true));
    set(&mut saved, "RECORDER", 0, "recordState", Value::Int(1));
    set(&mut saved, "OAUTH", 0, "hasValidToken", Value::Bool(true));
    set(&mut saved, "GUI", 0, "screenTouched", Value::Bool(true));
    set(&mut saved, "CHANNEL", 1, "channelCueEnable", Value::Bool(true));
    set(&mut saved, "OUTPUT", 0, "outputMonLevel", Value::Double(0.9));

    let list = pads_of(&mut saved);
    let robot = list
        .children
        .iter()
        .position(|p| p.prop("padName").and_then(Value::as_str) == Some("Robot"))
        .expect("robot pad");
    list.children[robot].set("padGain", Value::Double(-3.0));
    list.children[robot].set("padActive", Value::Bool(true));
    list.children[0].set("padFilePath", Value::String("/Application/emmc-data/pads/1/other.wav".into()));
    list.children[0].set("padLoop", Value::Bool(true));
    list.children.retain(|p| p.prop("padName").and_then(Value::as_str) != Some("Fade out"));
    let mut trigger = pads::parse_pad(&Node::new("PAD"), vec![]);
    trigger.index = 20;
    trigger.kind = PadType::Trigger;
    trigger.name = "Scene".into();
    trigger.colour = 5;
    let mut node = restore::pad_node(&trigger);
    node.set("padTriggerControl", Value::Int(77));
    list.children.push(node);

    let mut show = Show::from_tree(&saved, "Test", Some("1.7.7"), ExportOptions::default());
    show.redacted.retain(|r| r != "NETWORK.wifiSSID");
    show
}

#[test]
fn a_restore_brings_the_console_back_to_the_show() {
    let mut session = connect();
    let live = session.tree().expect("tree").clone();
    let show = saved_show(&live);

    let plan = restore::plan_with(
        &live,
        &show,
        Some("1.7.7"),
        &Options::allowing(Danger::GainRaise),
        &Selection::all(),
    );
    assert!(plan.firmware.is_none());
    assert_eq!(plan.count(Category::Channels), 4, "{:#?}", plan.steps);
    assert_eq!(plan.count(Category::Processing), 2);
    assert_eq!(plan.count(Category::Mixes), 1);
    assert_eq!(plan.dangerous.len(), 2, "{:#?}", plan.dangerous);
    assert_eq!(plan.count(Category::Screen), 2);
    assert_eq!(plan.count(Category::Other), 1);
    assert_eq!(plan.count(Category::Pads), 5, "{:#?}", plan.in_category(Category::Pads).collect::<Vec<_>>());
    assert_eq!(plan.faders.len(), 1);
    assert_eq!(plan.faders[0].label, "Fader 2");
    assert!((plan.faders[0].target - 20.0 / 127.0).abs() < 1e-4);
    let reported: Vec<String> =
        plan.not_restorable.iter().map(|n| format!("{}: {}", n.what, n.reason)).collect();
    assert_eq!(reported.len(), 1, "{reported:#?}");
    assert!(reported[0].starts_with("Pad 1 \"Applause\": padFilePath"));

    for change in plan.changes() {
        session.send_change(change).expect("send");
    }
    session.drain(Duration::from_millis(5)).expect("drain");

    let console = session.transport_mut();
    let restored = console.tree.clone().expect("tree");
    let again = restore::plan(&restored, &show, Some("1.7.7"));
    assert!(again.is_empty(), "{:#?}", again.steps);
    assert_eq!(again.faders, plan.faders);
    assert_eq!(get(&restored, "CHANNEL", 0, "eqOn"), Some(Value::Bool(false)));
    assert_eq!(get(&restored, "THEME", 0, "themeId"), Some(Value::Int(1)));
    let (_, restored_pads) = restored.find("SOUNDPADS").expect("pads");
    assert!(
        restored_pads.children.iter().all(|p| p.prop("padName").and_then(Value::as_str) != Some("Fade out"))
    );
    let scene = pads::find_pad(&restored, 20).expect("created pad");
    assert_eq!(
        (scene.kind, scene.name.as_str(), scene.colour, scene.trigger.control),
        (PadType::Trigger, "Scene", 5, 77)
    );

    assert_eq!(console.received, plan.changes());
    let creation: Vec<&Change> =
        plan.steps.iter().filter(|s| s.description.ends_with(": add")).flat_map(|s| &s.changes).collect();
    assert!(!creation.is_empty());
    for change in console.received.iter().filter(|c| !creation.contains(c)) {
        if let Change::PropertyChanged { name, .. } = change {
            assert!(!EXCLUDED.contains(&name.as_str()), "{name} was written");
        }
    }
    for (node, key) in [
        ("NETWORK", "wifiSSID"),
        ("NETWORK", "staticIpSet"),
        ("SYSTEM", "systemSerialNumber"),
        ("SYSTEM", "transferModeType"),
        ("RECORDER", "recordState"),
        ("OAUTH", "hasValidToken"),
        ("GUI", "screenTouched"),
        ("OUTPUT", "outputMonLevel"),
    ] {
        assert_eq!(get(&restored, node, 0, key), get(&live, node, 0, key), "{node}.{key}");
    }
    assert_eq!(get(&restored, "MIX", 39, "mixLevelWithAnchor"), get(&live, "MIX", 39, "mixLevelWithAnchor"));
    let robot = pads::pads(&restored).into_iter().find(|p| p.name == "Robot").expect("robot");
    assert!(!robot.active);
    assert!((robot.gain + 3.0).abs() < 1e-9);
}

#[test]
fn a_restored_console_compares_equal_to_its_own_show() {
    let session = connect();
    let live = session.tree().expect("tree");
    let show = Show::from_tree(live, "Test", Some("1.7.7"), ExportOptions::default());
    let reloaded = Show::from_json(&show.to_json()).expect("json");
    let plan = restore::plan(live, &reloaded, Some("1.7.7"));
    assert!(plan.is_empty());
    assert!(plan.faders.is_empty());
    assert!(plan.not_restorable.is_empty());
}
