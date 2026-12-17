use std::time::Duration;

use openstentor_device::pads::{self, PadType};
use openstentor_device::restore::execute::{Controls, Pace, Request, run};
use openstentor_device::restore::{self, Category, Danger, ItemRef, Options, Selection, Write};
use openstentor_device::{Capabilities, Capability, ExportOptions, Session, Show, SimulatedConsole};
use openstentor_protocol::{Change, Node, Value};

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

    let options = Options::allowing(Danger::GainRaise)
        .with(Danger::Louder)
        .capable(Capabilities::none().with(Capability::ClockDisplay));
    let plan = restore::plan_with(&live, &show, Some("1.7.7"), &options, &Selection::all());
    assert!(plan.firmware.is_none());
    assert_eq!(plan.count(Category::Channels), 4, "{:#?}", plan.steps);
    assert_eq!(plan.count(Category::Processing), 2);
    assert_eq!(plan.count(Category::Mixes), 1);
    assert_eq!(plan.dangerous.len(), 2, "{:#?}", plan.dangerous);
    assert_eq!(plan.count(Category::Screen), 1);
    assert_eq!(plan.count(Category::Other), 1);
    assert_eq!(plan.count(Category::Pads), 5, "{:#?}", plan.in_category(Category::Pads).collect::<Vec<_>>());
    assert_eq!(plan.faders.len(), 1);
    assert_eq!(plan.faders[0].label, "Fader 2");
    assert!((plan.faders[0].target - 20.0 / 127.0).abs() < 1e-4);
    let reported: Vec<String> =
        plan.not_restorable.iter().map(|n| format!("{}: {}", n.what, n.reason)).collect();
    assert_eq!(reported.len(), 2, "{reported:#?}");
    assert!(reported.iter().any(|r| r.starts_with("Pad 1 \"Applause\": padFilePath")));
    assert!(reported.iter().any(|r| r.contains("themeId")));

    let mut request = Request::new(&show);
    request.options = options;
    request.pace = Pace::INSTANT;
    request.firmware = Some("1.7.7".into());
    let keep = |_: &mut Show, _: &[ItemRef]| -> Result<(), String> { Ok(()) };
    let report = run(&mut session, &request, &Controls::new(), &mut { keep }, &mut |_| {});
    assert!(report.is_complete() && report.verified, "{:?} {:#?}", report.interruption, report.remaining);
    assert_eq!(report.faders, plan.faders);
    assert_eq!(report.declined.len(), 2);

    let console = session.transport_mut();
    let restored = console.tree.clone().expect("tree");
    assert_eq!(get(&restored, "CHANNEL", 0, "eqOn"), Some(Value::Bool(false)));
    let (_, restored_pads) = restored.find("SOUNDPADS").expect("pads");
    assert!(
        restored_pads.children.iter().all(|p| p.prop("padName").and_then(Value::as_str) != Some("Fade out"))
    );
    let scene = pads::find_pad(&restored, 20).expect("created pad");
    assert_eq!(
        (scene.kind, scene.name.as_str(), scene.colour, scene.trigger.control),
        (PadType::Trigger, "Scene", 5, 77)
    );

    let creation: Vec<Change> = plan
        .writes()
        .filter(|w| matches!(w, Write::AddPad(_)))
        .flat_map(|w| w.compile(&live).expect("compile"))
        .collect();
    assert!(!creation.is_empty());
    let built = |c: &Change| {
        creation.iter().any(|made| match (made, c) {
            (Change::PropertyChanged { name, .. }, Change::PropertyChanged { name: sent, .. }) => {
                name == sent
            }
            _ => false,
        })
    };
    for change in console.received.iter().filter(|c| !built(c)) {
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
        ("THEME", "themeId"),
    ] {
        assert_eq!(get(&restored, node, 0, key), get(&live, node, 0, key), "{node}.{key}");
    }
    assert_eq!(get(&restored, "MIX", 39, "mixLevelWithAnchor"), get(&live, "MIX", 39, "mixLevelWithAnchor"));
    let robot = pads::pads(&restored).into_iter().find(|p| p.name == "Robot").expect("robot");
    assert!(!robot.active);
    let first = pads::find_pad(&restored, 0).expect("first pad");
    assert_eq!(first.file_path, pads::find_pad(&live, 0).expect("first pad").file_path);
    assert!((robot.gain + 3.0).abs() < 1e-9);
}

#[test]
fn the_clock_is_left_alone_while_its_switch_is_off() {
    let mut session = connect();
    let live = session.tree().expect("tree").clone();
    let mut saved = live.clone();
    for key in ["systemDateTime24h", "systemDateTimeOnHome"] {
        let on = get(&live, "SYSTEM", 0, key).and_then(|v| v.as_bool()).expect("a switch of the console");
        set(&mut saved, "SYSTEM", 0, key, Value::Bool(!on));
    }
    set(&mut saved, "GUI", 0, "screenBrightness", Value::Int(128));
    let show = Show::from_tree(&saved, "Test", Some("1.7.7"), ExportOptions::default());
    let plan = restore::plan(&live, &show, Some("1.7.7"));
    assert_eq!(plan.steps.len(), 1, "{:#?}", plan.steps);
    let left: Vec<&str> = plan.not_restorable.iter().map(|n| n.reason.as_str()).collect();
    assert_eq!(left.len(), 2, "{left:?}");
    assert!(left.iter().all(|reason| reason.contains("Under test")), "{left:?}");
    assert!(restore::differs(&live, &show), "a backup still sees the difference");

    let mut request = Request::new(&show);
    request.pace = Pace::INSTANT;
    let keep = |_: &mut Show, _: &[ItemRef]| -> Result<(), String> { Ok(()) };
    let report = run(&mut session, &request, &Controls::new(), &mut { keep }, &mut |_| {});
    assert!(report.is_complete() && !report.is_exact(), "{:?}", report.interruption);
    let written = |c: &Change| match c {
        Change::PropertyChanged { name, .. } => Some(name.clone()),
        _ => None,
    };
    let names: Vec<String> = session.transport_mut().received.iter().filter_map(written).collect();
    assert_eq!(names, ["screenBrightness"]);

    let on = Options::default().capable(Capabilities::none().with(Capability::ClockDisplay));
    let plan = restore::plan_with(&live, &show, Some("1.7.7"), &on, &Selection::all());
    assert_eq!(plan.steps.len(), 3, "{:#?}", plan.steps);
    assert!(plan.not_restorable.is_empty());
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
