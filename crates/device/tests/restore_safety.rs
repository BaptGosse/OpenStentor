//! One test for each way the restore engine could have hurt a real console, on a simulated
//! console that behaves like one: it answers some writes by itself, late, it is edited while the
//! restore runs, and it does not obey every write. The names start with the finding of the
//! review they protect against.

use std::sync::Arc;
use std::time::Duration;

use openstentor_device::pads::{self, PadType};
use openstentor_device::reconnect::{Patience, Reason, Watchdog};
use openstentor_device::restore::execute::{
    Controls, Host, Interruption, Pace, Progress, Report, Request, run,
};
use openstentor_device::restore::{self, Danger, ItemRef, Options};
use openstentor_device::simulator::Quirks;
use openstentor_device::transport::scripted::ScriptedClock;
use openstentor_device::{ExportOptions, Session, Show, SimulatedConsole};
use openstentor_protocol::{Change, Node, Value};

const FAST: Pace = Pace { reaction: Duration::from_millis(120), ..Pace::INSTANT };

fn realistic() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

fn connect(console: SimulatedConsole) -> Session<SimulatedConsole> {
    let mut session = Session::new(console);
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

fn on(tree: &Node, quirks: Quirks) -> Session<SimulatedConsole> {
    connect(SimulatedConsole::new("Sim", tree.clone()).with_quirks(quirks))
}

fn show_of(tree: &Node) -> Show {
    Show::from_tree(tree, "Test", Some("1.7.7"), ExportOptions::default())
}

fn keep(_: &mut Show, _: &[ItemRef]) -> Result<(), String> {
    Ok(())
}

fn restore_with(session: &mut Session<SimulatedConsole>, show: &Show, options: Options) -> Report {
    let mut request = Request::new(show);
    request.pace = FAST;
    request.options = options;
    run(session, &request, &Controls::new(), &mut keep, &mut |_| {})
}

fn console(session: &mut Session<SimulatedConsole>) -> Node {
    session.transport_mut().tree.clone().expect("tree")
}

fn nth<'t>(tree: &'t mut Node, node: &str, n: usize) -> &'t mut Node {
    let index = tree.children_named(node).nth(n).map(|(i, _)| i).expect("node");
    &mut tree.children[index]
}

fn input(tree: &mut Node, id: i64) -> &mut Node {
    tree.children.iter_mut().find(|n| n.prop("inputId").and_then(Value::as_i64) == Some(id)).expect("input")
}

fn number(node: &Node, name: &str) -> Option<i64> {
    node.prop(name).and_then(Value::as_i64)
}

fn pad_list(tree: &mut Node) -> &mut Node {
    let (path, _) = tree.find("SOUNDPADS").expect("pads");
    tree.at_mut(&path).expect("pads")
}

fn written(session: &mut Session<SimulatedConsole>, name: &str) -> Vec<Value> {
    session
        .transport_mut()
        .received
        .iter()
        .filter_map(|c| match c {
            Change::PropertyChanged { name: n, value, .. } if n == name => Some(value.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn b2_a_console_without_a_card_can_be_restored_and_a_recording_cannot_be_disturbed() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let show = show_of(&saved);
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()).without_card());
    let report = restore_with(&mut session, &show, Options::default());
    assert!(report.verified, "{:?}", report.interruption);

    for state in [1, 2] {
        let mut recording = live.clone();
        nth(&mut recording, "RECORDER", 0).set("recordState", Value::Int(state));
        let mut session = on(&recording, Quirks::real());
        let report = restore_with(&mut session, &show, Options::default());
        assert!(matches!(report.interruption, Some(Interruption::Refused(_))), "state {state}");
        assert_eq!(report.written, 0);
    }
}

#[test]
fn b2_a_recording_started_during_the_restore_stops_it() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "CHANNEL", 0).set("eqOn", Value::Bool(false));
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let (path, _) = live.find("RECORDER").expect("recorder");
    let start = Change::PropertyChanged { path, name: "recordState".into(), value: Value::Int(2) };
    let mut quirks = Quirks::real();
    quirks.script.insert(1, vec![start]);
    let mut session = on(&live, quirks);
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert!(matches!(report.interruption, Some(Interruption::Busy(_))), "{:?}", report.interruption);
    assert!(written(&mut session, "screenBrightness").is_empty());
}

#[test]
fn b4_pads_removed_by_hand_during_the_restore_never_make_a_write_reach_another_pad() {
    let live = realistic();
    let mut saved = live.clone();
    for pad in &mut pad_list(&mut saved).children {
        let index = number(pad, "padIdx").expect("index");
        pad.set("padName", Value::String(format!("Pad of {index}")));
    }
    let show = show_of(&saved);
    let (list, _) = live.find("SOUNDPADS").expect("pads");
    let removal = |index: usize| Change::ChildRemoved { path: list.clone(), index };
    let scenario = |after: usize| {
        let mut quirks = Quirks::real();
        quirks.script.insert(after, vec![removal(0)]);
        quirks.script.insert(after + 3, vec![removal(4)]);
        let mut session = on(&live, quirks);
        let report = restore_with(&mut session, &show, Options::default());
        assert_eq!(report.interruption, None, "after {after}");
        let mut tree = console(&mut session);
        let pads = &pad_list(&mut tree).children;
        assert!(pads.len() >= 23, "after {after}");
        for pad in pads {
            let index = number(pad, "padIdx").expect("index");
            let name = pad.prop("padName").and_then(Value::as_str);
            assert_eq!(name, Some(format!("Pad of {index}").as_str()), "after {after}");
        }
    };
    let moments: Vec<usize> = (1..30).collect();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    let scenario = &scenario;
    std::thread::scope(|scope| {
        for chunk in moments.chunks(moments.len().div_ceil(threads)) {
            scope.spawn(move || chunk.iter().copied().for_each(scenario));
        }
    });
}

#[test]
fn b4_the_effects_the_console_removes_by_itself_never_shift_the_next_writes() {
    let live = realistic();
    let free = 20;
    let mut saved = live.clone();
    pad_list(&mut saved).children.retain(|p| !matches!(number(p, "padIdx"), Some(8 | 9)));
    let (effects, _) = saved.find("PADEFFECTS").expect("effects");
    let saved_effects = saved.at_mut(&effects).expect("effects");
    saved_effects.children.retain(|e| !matches!(number(e, "effectsIdx"), Some(8 | 9)));
    let mut new = pads::parse_pad(&Node::new("PAD"), vec![]);
    (new.index, new.kind, new.name, new.colour) = (free, PadType::Effect, "New".into(), 5);
    pad_list(&mut saved).children.push(restore::pad_node(&new));
    let mut own = Node::new("EFFECTS_PARAMETERS");
    for (k, v) in pads::new_effects_properties(free) {
        own.set(k, v);
    }
    own.set("reverbOn", Value::Bool(true));
    saved.at_mut(&effects).expect("effects").children.push(own);
    let show = show_of(&saved);

    for lag in [0, 30, 300] {
        let quirks = Quirks { lag: Duration::from_millis(lag), ..Quirks::real() };
        let mut session = on(&live, quirks);
        let report = restore_with(&mut session, &show, Options::default());
        assert!(report.is_complete(), "lag {lag}: {:?} {:#?}", report.interruption, report.remaining);
        let tree = console(&mut session);
        let (_, list) = tree.find("PADEFFECTS").expect("effects");
        assert!(
            list.children.iter().all(|e| number(e, "effectsIdx").is_some()),
            "lag {lag}: a nameless node"
        );
        let (_, node) = pads::effects_parameters(&tree, free).expect("effects of the new pad");
        assert_eq!(node.prop("reverbOn"), Some(&Value::Bool(true)), "lag {lag}");
        assert!(pads::effects_parameters(&tree, 8).is_none());
        let original = pads::effects_parameters(&live, 10).map(|(_, n)| n.clone());
        assert_eq!(pads::effects_parameters(&tree, 10).map(|(_, n)| n.clone()), original, "lag {lag}");
    }
}

#[test]
fn b4_a_pad_added_by_hand_while_one_is_created_gets_none_of_its_properties() {
    let live = realistic();
    let mut saved = live.clone();
    let mut new = pads::parse_pad(&Node::new("PAD"), vec![]);
    (new.index, new.kind, new.name, new.colour) = (20, PadType::Trigger, "Scene".into(), 5);
    pad_list(&mut saved).children.push(restore::pad_node(&new));
    let show = show_of(&saved);
    let mut other = pads::parse_pad(&Node::new("PAD"), vec![]);
    (other.index, other.kind, other.name, other.colour) = (30, PadType::Mixer, "By hand".into(), 7);
    let (path, _) = live.find("SOUNDPADS").expect("pads");
    for after in [1, 2, 20, 60] {
        let added = Change::ChildAdded { path: path.clone(), index: 0, node: restore::pad_node(&other) };
        let mut quirks = Quirks::real();
        quirks.script.insert(after, vec![added]);
        let mut session = on(&live, quirks);
        restore_with(&mut session, &show, Options::default());
        let tree = console(&mut session);
        let made = pads::find_pad(&tree, 20).expect("created");
        assert_eq!((made.kind, made.name.as_str(), made.colour), (PadType::Trigger, "Scene", 5));
        let by_hand = pads::find_pad(&tree, 30).expect("a pad no undo could bring back is not removed");
        let seen = (by_hand.kind, by_hand.name.as_str(), by_hand.colour);
        assert_eq!(seen, (PadType::Mixer, "By hand", 7), "after {after}");
        let (_, list) = tree.find("SOUNDPADS").expect("pads");
        assert!(list.children.iter().all(|p| number(p, "padIdx").is_some()), "after {after}");
    }
}

#[test]
fn b5_a_microphone_type_never_brings_a_gain_nobody_agreed_to() {
    let mut live = realistic();
    input(&mut live, 1).set("inputMicrophoneGain", Value::Int(20));
    let mut saved = live.clone();
    input(&mut saved, 1).set("inputMicrophoneType", Value::Int(10));
    input(&mut saved, 1).set("inputMicrophoneGain", Value::Int(60));
    let show = show_of(&saved);
    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show, Options::default());
    assert_eq!(report.written, 0);
    assert_eq!(report.declined.len(), 2);
    assert_eq!(console(&mut session), live);

    let report = restore_with(&mut session, &show, Options::allowing(Danger::GainRaise));
    assert!(report.verified, "{:#?}", report.remaining);
    let mut after = console(&mut session);
    let node = input(&mut after, 1);
    assert_eq!(
        (number(node, "inputMicrophoneType"), number(node, "inputMicrophoneGain")),
        (Some(10), Some(60))
    );
}

#[test]
fn b5_a_gain_that_was_there_before_the_type_comes_back_after_it() {
    let live = realistic();
    let mut saved = live.clone();
    input(&mut saved, 3).set("inputMicrophoneType", Value::Int(7));
    let mut session = on(&live, Quirks { lag: Duration::from_millis(5), ..Quirks::real() });
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert!(report.is_exact(), "{:?} {:#?} {:#?}", report.interruption, report.remaining, report.declined);
    let mut after = console(&mut session);
    let node = input(&mut after, 3);
    assert_eq!(number(node, "inputMicrophoneGain"), Some(50), "30 dB came with the type");
    assert_eq!(number(node, "inputPower"), Some(0));
}

#[test]
fn b5_a_type_that_switches_phantom_power_waits_for_the_user_on_a_duo() {
    let mut live = realistic();
    nth(&mut live, "SYSTEM", 0).set("boardType", Value::Int(1));
    let mut saved = live.clone();
    input(&mut saved, 3).set("inputMicrophoneType", Value::Int(7));
    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert_eq!(report.written, 0);
    assert_eq!(report.declined[0].dangers, vec![Danger::Phantom]);
}

#[test]
fn a_gain_lowered_by_hand_during_the_restore_is_not_raised_back_without_consent() {
    let live = realistic();
    let mut saved = live.clone();
    input(&mut saved, 0).set("inputColour", Value::String("ff112233".into()));
    input(&mut saved, 2).set("inputMicrophoneGain", Value::Int(54));
    let slot = live
        .children_named("INPUTSOURCE")
        .find(|(_, n)| number(n, "inputId") == Some(2))
        .map(|(i, _)| i)
        .expect("input 3");
    let lower = Change::PropertyChanged {
        path: vec![slot],
        name: "inputMicrophoneGain".into(),
        value: Value::Int(10),
    };
    let mut quirks = Quirks::real();
    quirks.script.insert(1, vec![lower]);
    let mut session = on(&live, quirks);
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert!(written(&mut session, "inputMicrophoneGain").is_empty());
    assert_eq!(report.declined.len(), 1, "it is reported as waiting for consent");
}

#[test]
fn i1_custom_levels_are_written_only_when_asked_only_on_free_cells_and_undone() {
    let mut live = realistic();
    let cell = 3 * 13 + 4;
    nth(&mut live, "MIX", cell).set("mixLevelWithAnchor", Value::String("0.5|0.5".into()));
    let mut saved = live.clone();
    nth(&mut saved, "MIXMINUSES", 4).set("outputMixMinus", Value::Int(2));
    nth(&mut saved, "MIX", cell).set("mixLink", Value::Bool(false));
    nth(&mut saved, "MIX", cell).set("mixLevelWithAnchor", Value::String("0.3|0.9".into()));
    let show = show_of(&saved);

    let mut session = on(&live, Quirks { lag: Duration::from_millis(20), ..Quirks::real() });
    let report = restore_with(&mut session, &show, Options::default());
    assert_eq!(report.written, 0);
    assert!(report.is_complete() && !report.is_exact());

    let report = restore_with(&mut session, &show, Options::allowing(Danger::CustomLevels));
    assert!(report.verified, "{:?} {:#?}", report.interruption, report.remaining);
    assert_eq!(written(&mut session, "mixLevelWithAnchor"), vec![Value::String("0.3|0.5".into())]);
    let backup = report.backup.clone().expect("backup");
    let mut undo = Request::undo(&backup, &report.touched, true);
    undo.pace = FAST;
    let undone = run(&mut session, &undo, &Controls::new(), &mut keep, &mut |_| {});
    assert!(undone.verified, "{:?} {:#?}", undone.interruption, undone.remaining);
    let mut after = console(&mut session);
    assert_eq!(nth(&mut after, "MIX", cell).prop("mixLink"), Some(&Value::Bool(true)));
}

#[test]
fn i1_a_cell_the_console_does_not_free_is_left_alone() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "MIXMINUSES", 4).set("outputMixMinus", Value::Int(2));
    nth(&mut saved, "MIX", 4).set("mixLink", Value::Bool(false));
    nth(&mut saved, "MIX", 4).set("mixLevelWithAnchor", Value::String("0.3|0.9".into()));
    let deaf = Quirks { ignored: ["mixUnlinkRequest".to_string()].into(), ..Quirks::default() };
    let mut session = on(&live, deaf);
    let report = restore_with(&mut session, &show_of(&saved), Options::allowing(Danger::CustomLevels));
    assert!(!written(&mut session, "mixUnlinkRequest").is_empty(), "the cell was asked to be freed");
    assert!(written(&mut session, "mixLevelWithAnchor").is_empty());
    assert!(written(&mut session, "outputMixMinus").is_empty(), "the output keeps its mode");
    assert!(!report.verified && !report.remaining.is_empty());
}

#[test]
fn i2_what_a_restore_left_aside_is_part_of_its_report() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    nth(&mut saved, "OUTPUT", 0).set("outputMultiMode", Value::Int(1));
    nth(&mut saved, "OUTPUT", 0).set("outputBTLevel", Value::Double(0.9));
    let mut session = on(&live, Quirks::real());
    session.transport_mut().move_fader(0, 10);
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert!(report.verified && !report.is_exact());
    assert_eq!(report.declined.len(), 1);
    assert!(report.not_restorable.iter().any(|n| n.what.contains("USB multitrack mode")));
    assert_eq!(report.faders.len(), 1);
    assert!(written(&mut session, "outputMultiMode").is_empty(), "b3");
}

#[test]
fn i4_the_preset_survives_the_values_written_before_it() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "CHANNEL", 1).set("channelCurrentFxPreset", Value::Int(2));
    for channel in [0, 1] {
        nth(&mut saved, "CHANNEL", channel).set("eqLowGain", Value::Double(0.25));
        nth(&mut saved, "CHANNEL", channel).set("noiseGateOn", Value::Bool(false));
    }
    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert!(report.is_exact(), "{:#?}", report.remaining);
    let mut after = console(&mut session);
    assert_eq!(number(nth(&mut after, "CHANNEL", 0), "channelCurrentFxPreset"), Some(1));
    assert_eq!(number(nth(&mut after, "CHANNEL", 1), "channelCurrentFxPreset"), Some(2));
}

#[test]
fn i5_the_speakers_stay_muted_even_when_the_fixed_level_is_accepted() {
    let mut live = realistic();
    nth(&mut live, "OUTPUT", 0).set("outputMonMute", Value::Bool(true));
    let mut saved = live.clone();
    nth(&mut saved, "OUTPUT", 0).set("outputMonFixed", Value::Bool(true));
    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show_of(&saved), Options::allowing(Danger::Speakers));
    assert!(report.verified, "{:#?}", report.remaining);
    assert_eq!(written(&mut session, "outputMonMute"), vec![Value::Bool(true)]);

    nth(&mut saved, "OUTPUT", 0).set("outputMonMute", Value::Bool(false));
    nth(&mut saved, "OUTPUT", 0).set("outputMonFixed", Value::Bool(false));
    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert_eq!((report.written, report.declined.len()), (0, 1), "unmuting waits for the user");
}

#[test]
fn bl2_the_fixed_level_of_the_speakers_needs_consent_and_never_ends_the_restore() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "CHANNEL", 0).set("eqOn", Value::Bool(false));
    nth(&mut saved, "OUTPUT", 0).set("outputMonFixed", Value::Bool(true));
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let show = show_of(&saved);

    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show, Options::default());
    assert_eq!(report.interruption, None);
    assert!(written(&mut session, "outputMonFixed").is_empty(), "not without consent");
    assert_eq!(report.declined.len(), 1);
    assert_eq!(written(&mut session, "screenBrightness").len(), 1, "the last stage was reached");

    let mut session = on(&live, Quirks::real());
    let report = restore_with(&mut session, &show, Options::allowing(Danger::Speakers));
    assert_eq!(report.interruption, None);
    assert!(report.verified, "{:#?}", report.remaining);
    assert_eq!(written(&mut session, "outputMonFixed"), vec![Value::Bool(true)]);
    assert_eq!(written(&mut session, "screenBrightness").len(), 1);

    let backup = report.backup.expect("backup");
    let mut undo = Request::undo(&backup, &report.touched, false);
    undo.pace = FAST;
    let undone = run(&mut session, &undo, &Controls::new(), &mut keep, &mut |_| {});
    assert_eq!(undone.interruption, None);
    let now = console(&mut session);
    let (_, output) = now.find("OUTPUT").expect("output");
    assert_eq!(output.prop("outputMonFixed"), Some(&Value::Bool(false)));
}

/// Someone asks for a write the guard holds back while the restore runs.
struct Impatient(bool);

impl Host for Impatient {
    fn begin(&mut self, _: &mut Show, _: &[ItemRef]) -> Result<(), String> {
        Ok(())
    }

    fn urgent(&mut self, tree: &Node) -> Vec<Change> {
        if std::mem::replace(&mut self.0, false) {
            let (path, _) = tree.find("OUTPUT").expect("output");
            return vec![Change::PropertyChanged {
                path,
                name: "outputMonFixed".into(),
                value: Value::Bool(true),
            }];
        }
        Vec::new()
    }
}

#[test]
fn bl2_a_write_the_guard_refuses_during_the_restore_does_not_stop_it() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let show = show_of(&saved);
    let mut session = on(&live, Quirks::real());
    let mut request = Request::new(&show);
    request.pace = FAST;
    let report = run(&mut session, &request, &Controls::new(), &mut Impatient(true), &mut |_| {});
    assert!(report.verified, "{:?}", report.interruption);
    assert!(written(&mut session, "outputMonFixed").is_empty());
}

#[test]
fn i7_a_sleep_during_the_restore_is_reported_as_a_lost_connection() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "CHANNEL", 0).set("eqOn", Value::Bool(false));
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let mut session = on(&live, Quirks::real());
    let clock = ScriptedClock::new();
    session.set_watchdog(Watchdog::new(Patience::default(), Arc::new(clock.clone())));
    let show = show_of(&saved);
    let mut request = Request::new(&show);
    request.pace = Pace { stage_gap: Duration::from_millis(400), ..FAST };
    let mut slept = false;
    let report = run(&mut session, &request, &Controls::new(), &mut keep, &mut |p| {
        if matches!(p, Progress::Verified { .. }) && !slept {
            slept = true;
            clock.suspend(Duration::from_secs(3600));
        }
    });
    assert!(
        matches!(report.interruption, Some(Interruption::ConnectionLost { reason: Reason::Slept, .. })),
        "{:?}",
        report.interruption
    );
    assert!(!report.checked && !report.verified);
}

#[test]
fn a_console_that_ignores_writes_is_never_said_to_match_the_show() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    nth(&mut saved, "CHANNEL", 0).set("eqOn", Value::Bool(false));
    let show = show_of(&saved);
    let mut session = on(&live, Quirks { ignores_writes: true, ..Quirks::real() });
    let report = restore_with(&mut session, &show, Options::default());
    assert!(report.checked && !report.verified && !report.is_complete());
    assert_eq!(report.remaining.len(), 2);

    let mut some = Quirks::real();
    some.ignored.insert("eqOn".into());
    let mut session = on(&live, some);
    let report = restore_with(&mut session, &show, Options::default());
    let left: Vec<&str> = report.remaining.iter().map(|s| s.description.as_str()).collect();
    assert_eq!(left, ["Channel 1: EQ turned off"]);
}

#[test]
fn a_structure_the_console_refuses_stops_before_the_other_stages() {
    let live = realistic();
    let mut saved = live.clone();
    pad_list(&mut saved).children.retain(|p| number(p, "padIdx") != Some(15));
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let mut session = on(&live, Quirks { ignores_writes: true, ..Quirks::real() });
    let report = restore_with(&mut session, &show_of(&saved), Options::default());
    assert_eq!(report.interruption, Some(Interruption::StructureNotApplied));
    assert!(written(&mut session, "screenBrightness").is_empty());
}

/// Records what the engine asks of the application, and mutes the first channel once.
#[derive(Default)]
struct Recorder {
    planned: Vec<ItemRef>,
    added: Vec<ItemRef>,
    mute: bool,
}

impl Host for Recorder {
    fn begin(&mut self, _: &mut Show, planned: &[ItemRef]) -> Result<(), String> {
        self.planned = planned.to_vec();
        Ok(())
    }

    fn extend(&mut self, items: &[ItemRef]) -> Result<(), String> {
        self.added.extend(items.iter().cloned());
        Ok(())
    }

    fn urgent(&mut self, tree: &Node) -> Vec<Change> {
        let channel = tree.children_named("CHANNEL").next().map(|(i, _)| i);
        let mute = std::mem::take(&mut self.mute);
        channel
            .filter(|_| mute)
            .map(|i| Change::PropertyChanged {
                path: vec![i],
                name: "channelOutputMute".into(),
                value: Value::Bool(true),
            })
            .into_iter()
            .collect()
    }
}

#[test]
fn i3_everything_that_is_touched_was_journaled_first() {
    let live = realistic();
    let mut saved = live.clone();
    for pad in &mut pad_list(&mut saved).children {
        pad.set("padLoop", Value::Bool(true));
    }
    let (path, _) = live.find("SOUNDPADS").expect("pads");
    let mut quirks = Quirks::real();
    quirks.script.insert(2, vec![Change::ChildRemoved { path, index: 8 }]);
    let mut session = on(&live, quirks);
    let show = show_of(&saved);
    let mut request = Request::new(&show);
    request.pace = FAST;
    let mut host = Recorder::default();
    let report = run(&mut session, &request, &Controls::new(), &mut host, &mut |_| {});
    assert!(!host.planned.is_empty());
    assert!(
        report.touched.iter().all(|i| host.planned.contains(i) || host.added.contains(i)),
        "{:?}",
        report.touched
    );
}

#[test]
fn i11_a_mute_asked_during_the_restore_is_sent_at_once_and_kept() {
    let live = realistic();
    let mut saved = live.clone();
    nth(&mut saved, "GUI", 0).set("screenBrightness", Value::Int(90));
    let mut session = on(&live, Quirks::real());
    let show = show_of(&saved);
    let mut request = Request::new(&show);
    request.pace = FAST;
    let mut host = Recorder { mute: true, ..Recorder::default() };
    let report = run(&mut session, &request, &Controls::new(), &mut host, &mut |_| {});
    assert!(report.is_complete());
    let first = session.transport_mut().received.first().cloned();
    assert!(matches!(first, Some(Change::PropertyChanged { name, .. }) if name == "channelOutputMute"));
    let mut after = console(&mut session);
    assert_eq!(nth(&mut after, "CHANNEL", 0).prop("channelOutputMute"), Some(&Value::Bool(true)));
    assert_eq!(report.declined.len(), 1, "the show does not unmute it without consent");
}
