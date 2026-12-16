use opencaster_protocol::{Change, Node, Value};

use super::labels::format_value;
use super::*;
use crate::controls;
use crate::pads::{self, PadType};
use crate::simulator::SimulatedConsole;
use crate::snapshot::ExportOptions;

fn live() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

fn show_of(tree: &Node) -> Show {
    Show::from_tree(tree, "Test", Some("1.7.7"), ExportOptions::default())
}

fn set(tree: &mut Node, node: &str, nth: usize, key: &str, value: Value) {
    let index = tree.children_named(node).nth(nth).map(|(i, _)| i).expect("node");
    tree.children[index].set(key, value);
}

fn get(tree: &Node, node: &str, nth: usize, key: &str) -> Value {
    tree.children_named(node).nth(nth).and_then(|(_, n)| n.prop(key).cloned()).expect("property")
}

fn pads_node(tree: &mut Node) -> &mut Node {
    let (path, _) = tree.find("SOUNDPADS").expect("pads");
    tree.at_mut(&path).expect("pads")
}

fn input_index(tree: &Node, id: i64) -> usize {
    tree.children_named("INPUTSOURCE")
        .find(|(_, n)| n.prop("inputId").and_then(Value::as_i64) == Some(id))
        .map(|(i, _)| i)
        .expect("input")
}

#[test]
fn a_show_of_the_same_state_plans_nothing() {
    let tree = live();
    let plan = plan(&tree, &show_of(&tree), Some("1.7.7"));
    assert!(plan.is_identical(), "{:?}", plan.steps.first());
    assert!(plan.not_restorable.is_empty(), "{:?}", plan.not_restorable);
    assert!(plan.firmware.is_none());
    assert!(plan.redacted > 0);
}

#[test]
fn settings_are_planned_with_category_stage_and_words() {
    let tree = live();
    let mut saved = tree.clone();
    let before = get(&tree, "CHANNEL", 2, "compressorOn");
    set(&mut saved, "CHANNEL", 2, "compressorOn", Value::Bool(false));
    set(&mut saved, "MASTERCHANNEL", 0, "masterDelayOn", Value::Bool(true));
    set(&mut saved, "GUI", 0, "screenDimAfterSeconds", Value::Int(60));
    set(&mut saved, "THEME", 0, "themeId", Value::Int(1));
    set(&mut saved, "SYSTEM", 0, "systemHapticSetting", Value::Int(0));
    set(&mut saved, "HEADPHONE", 1, "headphoneType", Value::Int(2));
    let plan = plan(&tree, &show_of(&saved), None);
    assert_eq!(plan.steps.len(), 6, "{:#?}", plan.steps);
    assert_eq!(plan.count(Category::Channels), 1);
    assert_eq!(plan.count(Category::Processing), 1);
    assert_eq!(plan.count(Category::Mixes), 1);
    assert_eq!(plan.count(Category::Screen), 2);
    assert_eq!(plan.count(Category::Other), 1);
    let channel = plan.in_category(Category::Channels).next().expect("step");
    assert_eq!(
        channel.description,
        format!("Channel 3 · Compressor {} → off", format_value("compressorOn", &before))
    );
    assert!(plan.steps.iter().any(|s| s.description == "Headphones 2 · Type 0 → 2"));
    let stages: Vec<Stage> = plan.steps.iter().map(|s| s.stage).collect();
    let mut sorted = stages.clone();
    sorted.sort();
    assert_eq!(stages, sorted);
    assert_eq!(plan.stages().last(), Some(&Stage::Settings));
}

#[test]
fn live_state_identity_network_and_credentials_are_never_written() {
    let tree = live();
    let mut saved = tree.clone();
    set(&mut saved, "NETWORK", 0, "wifiSSID", Value::String("elsewhere".into()));
    set(&mut saved, "NETWORK", 0, "staticIpSet", Value::Bool(true));
    set(&mut saved, "SYSTEM", 0, "systemSerialNumber", Value::String("YY".into()));
    set(&mut saved, "SYSTEM", 0, "transferModeType", Value::Int(2));
    set(&mut saved, "SYSTEM", 0, "remountPadStorage", Value::Bool(true));
    set(&mut saved, "SYSTEM", 0, "osUpdateAvailable", Value::Bool(true));
    set(&mut saved, "RECORDER", 0, "recordState", Value::Int(1));
    set(&mut saved, "OAUTH", 0, "hasValidToken", Value::Bool(true));
    set(&mut saved, "BUILD", 0, "buildGuiVersion", Value::String("9".into()));
    set(&mut saved, "GUI", 0, "screenTouched", Value::Bool(true));
    set(&mut saved, "GUI", 0, "broadcastMeters", Value::Bool(true));
    set(&mut saved, "GUI", 0, "selectedBank", Value::Int(5));
    set(&mut saved, "CHANNEL", 0, "channelCueEnable", Value::Bool(true));
    set(&mut saved, "MIX", 3, "mixLinkRequest", Value::Bool(true));
    set(&mut saved, "MIX", 3, "mixLevelWithAnchor", Value::String("0.1|0.1".into()));
    set(&mut saved, "MIX", 3, "mixLink", Value::Bool(false));
    set(&mut saved, "SIPADVANCED", 0, "icecastBitrate", Value::Int(1));
    set(&mut saved, "INPUTSOURCE", 0, "inputType", Value::Int(2));
    let (panel, _) = saved.find("PHYSICALINTERFACE").expect("panel");
    let panel = saved.at_mut(&panel).expect("panel");
    for child in &mut panel.children {
        for (k, v) in &mut child.props {
            match k.as_str() {
                "meterPeakL" | "potLevel" => *v = Value::Double(0.5),
                "padButtonPressed" | "soloPressed" => *v = Value::Bool(true),
                _ => {}
            }
        }
    }
    let list = pads_node(&mut saved);
    list.children[0].set("padActive", Value::Bool(true));
    list.children[0].set("padProgress", Value::Double(0.5));
    let plan = plan(&tree, &show_of(&saved), Some("1.7.7"));
    assert!(plan.is_empty(), "{:#?}", plan.steps);
    assert!(plan.dangerous.is_empty());
    assert!(plan.faders.is_empty());
    assert!(plan.not_restorable.is_empty(), "{:?}", plan.not_restorable);
}

#[test]
fn properties_in_no_list_are_reported_and_never_written() {
    let tree = live();
    let mut saved = tree.clone();
    set(&mut saved, "SYSTEM", 0, "systemBetaMode", Value::Bool(true));
    set(&mut saved, "CHANNEL", 1, "channelHologram", Value::Int(1));
    let mut console = tree.clone();
    set(&mut console, "CHANNEL", 1, "channelHologram", Value::Int(0));
    let plan = plan(&console, &show_of(&saved), None);
    assert!(plan.is_empty());
    let reported: Vec<&str> =
        plan.not_restorable.iter().filter(|n| n.unclassified).map(|n| n.what.as_str()).collect();
    assert_eq!(reported.len(), 2, "{:?}", plan.not_restorable);
    assert!(reported.iter().any(|w| w.contains("systemBetaMode")));
}

#[test]
fn redacted_properties_are_left_alone() {
    let tree = live();
    let mut saved = tree.clone();
    set(&mut saved, "GUI", 0, "lang", Value::String("fr".into()));
    let mut show = show_of(&saved);
    show.redacted.push("GUI.lang".into());
    assert!(plan(&tree, &show, None).is_empty());
}

#[test]
fn dangerous_changes_are_held_back_unless_allowed() {
    let tree = live();
    let id0 = input_index(&tree, 0);
    let gain = tree.children[id0].prop("inputMicrophoneGain").and_then(Value::as_i64).expect("gain");
    let mut saved = tree.clone();
    saved.children[id0].set("inputMicrophoneGain", Value::Int((gain + 10) as i32));
    let id1 = input_index(&tree, 1);
    let gain1 = tree.children[id1].prop("inputMicrophoneGain").and_then(Value::as_i64).expect("gain");
    saved.children[id1].set("inputMicrophoneGain", Value::Int((gain1 + 4) as i32));
    set(&mut saved, "OUTPUT", 0, "outputBTLevel", Value::Double(0.9));
    set(&mut saved, "OUTPUT", 0, "outputMonFixed", Value::Bool(true));
    let show = show_of(&saved);

    let held = plan(&tree, &show, None);
    assert_eq!(held.steps.len(), 1, "{:#?}", held.steps);
    assert_eq!(held.steps[0].danger, None);
    let kinds: BTreeSet<Danger> = held.dangerous.iter().filter_map(|s| s.danger).collect();
    assert_eq!(kinds, BTreeSet::from([Danger::GainRaise, Danger::MonitorLevel, Danger::Speakers]));
    assert!(
        held.changes()
            .iter()
            .all(|c| !matches!(c, Change::PropertyChanged { name, .. } if name == "outputBTLevel"))
    );

    let allowed = plan_with(&tree, &show, None, &Options::allowing(Danger::GainRaise), &Selection::all());
    assert_eq!(allowed.steps.len(), 2);
    assert_eq!(allowed.dangerous.len(), 2);

    let phantom_off = {
        let mut console = tree.clone();
        console.children[id0].set("inputPower", Value::Int(0));
        console
    };
    let on = plan(&phantom_off, &show_of(&tree), None);
    assert!(on.dangerous.iter().any(|s| s.danger == Some(Danger::Phantom)), "{:#?}", on.dangerous);
    let off = plan(&tree, &show_of(&phantom_off), None);
    assert!(off.dangerous.is_empty());
    assert!(off.steps.iter().any(|s| s.label.starts_with("Phantom power")));
}

#[test]
fn the_microphone_type_is_written_before_the_gain_and_the_gain_again_after_it() {
    let tree = live();
    let id0 = input_index(&tree, 0);
    let mut saved = tree.clone();
    saved.children[id0].set("inputMicrophoneType", Value::Int(2));
    let plan = plan(&tree, &show_of(&saved), None);
    let position = |label: &str| plan.steps.iter().position(|s| s.label == label).unwrap_or(usize::MAX);
    assert!(position("Microphone type") < position("Microphone gain"), "{:#?}", plan.steps);
    assert!(plan.steps.iter().all(|s| {
        s.changes.iter().all(|c| !matches!(c, Change::PropertyChanged { name, .. } if name == "inputType"))
    }));
    let mut wireless = tree.clone();
    wireless.children[id0].set("inputMicrophoneType", Value::Int(11));
    let plan = super::plan(&tree, &show_of(&wireless), None);
    assert!(plan.is_empty());
    assert!(!plan.not_restorable.is_empty());
}

#[test]
fn physical_faders_are_reported_and_virtual_faders_written() {
    let tree = live();
    let mut console = SimulatedConsole::new("Test", tree.clone());
    console.move_fader(0, 32);
    console.move_fader(7, 10);
    let moved = console.tree.expect("tree");
    let plan = plan(&moved, &show_of(&tree), None);
    assert_eq!(plan.faders.len(), 1);
    let fader = &plan.faders[0];
    assert_eq!((fader.strip, fader.label.as_str()), (0, "Fader 1"));
    assert!((fader.current - 32.0 / 127.0).abs() < 1e-4);
    assert!((fader.target - 96.0 / 127.0).abs() < 1e-4);
    assert_eq!(plan.steps.len(), 1, "{:#?}", plan.steps);
    assert_eq!(plan.steps[0].description, "Virtual fader V2 · Level 10 → 82");
    assert!(plan.changes().iter().all(|c| !matches!(
        c,
        Change::PropertyChanged { name, .. } if name == "mixLevelWithAnchor"
    )));
}

#[test]
fn the_offset_strip_targets_what_was_heard() {
    let tree = live();
    let strip = controls::strips(&tree)[4].clone();
    let (heard, _) = controls::mix_level(&tree, &strip).expect("level");
    assert!((heard - 0.25).abs() < 1e-4);
}

#[test]
fn firmware_mismatch_is_reported() {
    let tree = live();
    let mut show = show_of(&tree);
    show.firmware = Some("1.6.0".into());
    let plan = plan(&tree, &show, Some("1.7.7"));
    assert_eq!(plan.firmware, Some(FirmwareMismatch { show: "1.6.0".into(), console: "1.7.7".into() }));
    show.firmware = None;
    assert!(super::plan(&tree, &show, None).firmware.is_none());
}

#[test]
fn nodes_are_matched_by_identity_not_by_position() {
    let tree = live();
    let mut saved = tree.clone();
    let slots: Vec<usize> = tree.children_named("INPUTSOURCE").map(|(i, _)| i).collect();
    let nodes: Vec<Node> = slots.iter().map(|i| saved.children[*i].clone()).collect();
    for (slot, node) in slots.iter().zip(nodes.into_iter().rev()) {
        saved.children[*slot] = node;
    }
    let id5 = input_index(&saved, 5);
    saved.children[id5].set("inputColour", Value::String("ff112233".into()));
    let plan = plan(&tree, &show_of(&saved), None);
    assert_eq!(plan.steps.len(), 1, "{:#?}", plan.steps);
    let live_slot = input_index(&tree, 5);
    assert!(
        matches!(&plan.steps[0].changes[0], Change::PropertyChanged { path, .. } if path == &vec![live_slot])
    );
    assert_eq!(
        plan.steps[0].description,
        format!(
            "{} · Colour {} → #112233",
            plan.steps[0].title,
            format_value("inputColour", &get(&tree, "INPUTSOURCE", 5, "inputColour"))
        )
    );
}

#[test]
fn a_different_layout_restores_what_both_share_and_says_what_it_skipped() {
    let tree = live();
    let mut saved = tree.clone();
    for _ in 0..2 {
        let last = saved.children_named("CHANNEL").last().map(|(i, _)| i).expect("channel");
        saved.children.remove(last);
    }
    set(
        &mut saved,
        "CHANNEL",
        0,
        "eqOn",
        Value::Bool(!matches!(get(&tree, "CHANNEL", 0, "eqOn"), Value::Bool(true))),
    );
    let plan = plan(&tree, &show_of(&saved), None);
    assert_eq!(plan.steps.len(), 1, "{:#?}", plan.steps);
    let skipped = plan.not_restorable.iter().find(|n| n.what == "Channels").expect("reported");
    assert!(skipped.reason.contains("the show has 8 and the console 10"), "{}", skipped.reason);

    let mut other = tree.clone();
    other.name = "Duo".into();
    assert!(super::plan(&tree, &show_of(&other), None).not_restorable.iter().any(|n| n.what == "Show"));
}

#[test]
fn a_selection_limits_the_plan_to_one_channel_or_one_bank() {
    let tree = live();
    let mut saved = tree.clone();
    set(&mut saved, "CHANNEL", 1, "eqOn", Value::Bool(false));
    set(&mut saved, "CHANNEL", 2, "eqOn", Value::Bool(false));
    set(&mut saved, "CHANNEL", 1, "compressorOn", Value::Bool(false));
    set(&mut saved, "GUI", 0, "screenBrightness", Value::Int(100));
    let show = show_of(&saved);
    let all = plan(&tree, &show, None);
    let one = plan_with(&tree, &show, None, &Options::default(), &Selection::of_item(ItemRef::Channel(2)));
    assert!(one.steps.len() < all.steps.len());
    assert!(one.steps.iter().all(|s| s.items.contains(&ItemRef::Channel(2))), "{:#?}", one.steps);
    let screen =
        plan_with(&tree, &show, None, &Options::default(), &Selection::of_category(Category::Screen));
    assert_eq!(screen.steps.len(), 1);

    let mut pads_saved = tree.clone();
    let list = pads_node(&mut pads_saved);
    for pad in list.children.iter_mut() {
        pad.set("padLoop", Value::Bool(true));
    }
    let show = show_of(&pads_saved);
    let bank0 = plan_with(&tree, &show, None, &Options::default(), &Selection::of_item(ItemRef::Bank(0)));
    assert!(!bank0.steps.is_empty());
    assert!(bank0.steps.iter().all(|s| s.items.contains(&ItemRef::Bank(0))));
    assert!(bank0.steps.len() < plan(&tree, &show, None).steps.len());
}

#[test]
fn comparisons_group_differences_by_what_they_belong_to() {
    let tree = live();
    let mut saved = tree.clone();
    let id2 = input_index(&tree, 2);
    saved.children[id2].set("inputMicrophoneGain", Value::Int(42));
    set(&mut saved, "CHANNEL", 1, "eqOn", Value::Bool(false));
    let plan = plan_with(&tree, &show_of(&saved), None, &Options::everything(), &Selection::all());
    let groups = plan.groups();
    assert!(
        groups.iter().any(|g| g.entries.iter().any(|e| e.label == "Microphone gain" && e.to == "42 dB")),
        "{groups:#?}"
    );
    assert!(groups.iter().all(|g| !g.entries.is_empty()));
}

#[test]
fn items_survive_a_round_trip_through_their_text_form() {
    for item in [
        ItemRef::Channel(2),
        ItemRef::Input(-1),
        ItemRef::Pad(12),
        ItemRef::Bank(1),
        ItemRef::Output(4),
        ItemRef::Headphone(0),
        ItemRef::Effects(3),
        ItemRef::Master,
        ItemRef::Ducker,
        ItemRef::Screen,
        ItemRef::System,
        ItemRef::Other("sync mixes".into()),
    ] {
        assert_eq!(ItemRef::parse(&item.key()), Some(item));
    }
    assert_eq!(ItemRef::parse("nonsense"), None);
    assert_eq!(ItemRef::parse("channel:x"), None);
}

#[test]
fn pads_are_added_removed_or_reported() {
    let tree = live();
    let all = pads::pads(&tree);
    let sound = all.iter().find(|p| p.kind == PadType::Sound).expect("sound pad").clone();
    let other = all.iter().find(|p| p.kind != PadType::Sound).expect("other pad").clone();
    let free: Vec<i32> =
        (0..pads::PAD_COUNT as i32).filter(|i| !all.iter().any(|p| p.index == *i)).take(2).collect();

    let mut saved = tree.clone();
    let list = pads_node(&mut saved);
    list.children.retain(|p| {
        let idx = p.prop("padIdx").and_then(Value::as_i64);
        idx != Some(i64::from(sound.index)) && idx != Some(i64::from(other.index))
    });
    let mut trigger = pads::parse_pad(&Node::new("PAD"), vec![]);
    trigger.index = free[0];
    trigger.kind = PadType::Trigger;
    trigger.name = "Scene".into();
    trigger.colour = 3;
    let mut node = pad_node(&trigger);
    node.set("padTriggerControl", Value::Int(77));
    list.children.push(node);
    let mut new_sound = trigger.clone();
    new_sound.index = free[1];
    new_sound.kind = PadType::Sound;
    list.children.push(pad_node(&new_sound));

    let plan = plan(&tree, &show_of(&saved), None);
    let descriptions: Vec<&str> = plan.steps.iter().map(|s| s.description.as_str()).collect();
    assert!(descriptions.contains(&format!("{}: remove", pad_label(other.index, &other.name)).as_str()));
    assert!(descriptions.contains(&format!("{}: add", pad_label(free[0], "Scene")).as_str()));
    assert!(
        descriptions.contains(
            &format!("{} · Trigger control {} → 77", pad_label(free[0], "Scene"), free[0]).as_str()
        ),
        "{descriptions:#?}"
    );
    let reported: Vec<&str> = plan.not_restorable.iter().map(|n| n.what.as_str()).collect();
    assert!(reported.contains(&pad_label(sound.index, &sound.name).as_str()), "{reported:?}");
    assert!(reported.contains(&pad_label(free[1], "Scene").as_str()));
    assert!(plan.steps.iter().all(|s| s.category == Category::Pads));
    let structure: Vec<Stage> = plan.steps.iter().take(2).map(|s| s.stage).collect();
    assert_eq!(structure, vec![Stage::Structure, Stage::Structure]);
}
