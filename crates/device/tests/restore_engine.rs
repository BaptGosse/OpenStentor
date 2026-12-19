use std::io;
use std::time::Duration;

use openstentor_device::pads::{self, PadType};
use openstentor_device::restore::execute::{Controls, Interruption, Pace, Progress, Report, Request, run};
use openstentor_device::restore::{self, Category, Danger, ItemRef, Options, Selection, Stage};
use openstentor_device::{
    Capabilities, Capability, ExportOptions, Session, Show, SimulatedConsole, Transport, is_sensitive,
};
use openstentor_protocol::{Change, Node, Value, usb};
use proptest::prelude::*;

const FAST: Pace = Pace { sync_timeout: Duration::from_millis(150), ..Pace::INSTANT };

/// A console behind a wire that can break or go deaf after a number of writes.
struct Wire {
    inner: SimulatedConsole,
    change_writes: usize,
    break_after: Option<usize>,
    deaf_after: Option<usize>,
}

impl Wire {
    fn new(inner: SimulatedConsole) -> Wire {
        Wire { inner, change_writes: 0, break_after: None, deaf_after: None }
    }
}

impl Transport for Wire {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        let is_open = report.get(5..9) == Some(&usb::SESSION_OPEN[..]);
        if report.first() == Some(&usb::REPORT_ID_OUT) && !is_open {
            if self.break_after.is_some_and(|n| self.change_writes >= n) {
                return Err(io::Error::from(io::ErrorKind::BrokenPipe));
            }
            self.change_writes += 1;
        }
        if is_open && self.deaf_after.is_some_and(|n| self.change_writes >= n) {
            return Ok(());
        }
        self.inner.write_report(report)
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        self.inner.read_report(timeout)
    }
}

fn keep(_: &mut Show, _: &[ItemRef]) -> Result<(), String> {
    Ok(())
}

fn connect(console: SimulatedConsole) -> Session<Wire> {
    let mut session = Session::new(Wire::new(console));
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

fn realistic() -> Node {
    SimulatedConsole::realistic().tree.expect("tree")
}

fn set(tree: &mut Node, node: &str, nth: usize, key: &str, value: Value) {
    let index = tree.children_named(node).nth(nth).map(|(i, _)| i).expect("node");
    tree.children[index].set(key, value);
}

fn input_slot(tree: &Node, id: i64) -> usize {
    tree.children_named("INPUTSOURCE")
        .find(|(_, n)| n.prop("inputId").and_then(Value::as_i64) == Some(id))
        .map(|(i, _)| i)
        .expect("input")
}

fn pads_of(tree: &mut Node) -> &mut Node {
    let (path, _) = tree.find("SOUNDPADS").expect("pads");
    tree.at_mut(&path).expect("pads")
}

/// The realistic console with a change in every stage.
fn altered(live: &Node) -> Node {
    let mut saved = live.clone();
    let slot = input_slot(&saved, 2);
    saved.children[slot].set("inputColour", Value::String("ff112233".into()));
    saved.children[slot].set("inputPhaseFlip", Value::Bool(true));
    set(&mut saved, "CHANNEL", 0, "eqOn", Value::Bool(false));
    set(&mut saved, "CHANNEL", 4, "channelOutputMute", Value::Bool(true));
    set(&mut saved, "MASTERCHANNEL", 0, "masterCompellorOn", Value::Bool(false));
    set(&mut saved, "MIX", 10, "mixMute", Value::Bool(true));
    set(&mut saved, "OUTPUT", 0, "outputBTMute", Value::Bool(true));
    set(&mut saved, "GUI", 0, "screenBrightness", Value::Int(128));
    set(&mut saved, "SYSTEM", 0, "systemDateTime24h", Value::Bool(true));
    let list = pads_of(&mut saved);
    list.children[0].set("padLoop", Value::Bool(true));
    let all = pads::pads(live);
    let free = (0..pads::PAD_COUNT as i32).find(|i| !all.iter().any(|p| p.index == *i)).expect("free pad");
    let mut trigger = pads::parse_pad(&Node::new("PAD"), vec![]);
    trigger.index = free;
    trigger.kind = PadType::Trigger;
    trigger.name = "Scene".into();
    trigger.colour = 5;
    let mut node = restore::pad_node(&trigger);
    node.set("padTriggerControl", Value::Int(77));
    list.children.push(node);
    saved
}

fn show_of(tree: &Node) -> Show {
    Show::from_tree(tree, "Test", Some("1.7.7"), ExportOptions::default())
}

fn restore_all(session: &mut Session<Wire>, show: &Show) -> (Report, Vec<Progress>) {
    let mut events = Vec::new();
    let mut request = Request::new(show);
    request.pace = FAST;
    request.firmware = Some("1.7.7".into());
    request.options.capabilities = Capabilities::none().with(Capability::ClockDisplay);
    let report = run(session, &request, &Controls::new(), &mut keep, &mut |p| events.push(p));
    (report, events)
}

fn console_tree(session: &mut Session<Wire>) -> Node {
    session.transport_mut().inner.tree.clone().expect("tree")
}

fn written_names(session: &mut Session<Wire>) -> Vec<String> {
    session
        .transport_mut()
        .inner
        .received
        .iter()
        .filter_map(|c| match c {
            Change::PropertyChanged { name, .. } => Some(name.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_staged_restore_is_applied_and_proven_stage_by_stage() {
    let live = realistic();
    let saved = altered(&live);
    let show = show_of(&saved);
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let (report, events) = restore_all(&mut session, &show);

    assert_eq!(report.interruption, None);
    assert!(report.verified && report.is_complete(), "{:#?}", report.remaining);
    let stages: Vec<Stage> = report.stages.iter().map(|s| s.stage).collect();
    assert_eq!(stages, Stage::ALL.to_vec());
    assert!(report.stages.iter().all(|s| s.written > 0 && s.differing.is_empty()));
    assert_eq!(report.written, report.stages.iter().map(|s| s.written).sum::<usize>());
    assert!(report.backup.is_some());

    let verified: Vec<Stage> = events
        .iter()
        .filter_map(|e| match e {
            Progress::Verified { stage, differing: 0 } => Some(*stage),
            _ => None,
        })
        .collect();
    assert_eq!(verified, Stage::ALL.to_vec());
    assert!(matches!(events.first(), Some(Progress::Syncing)));
    assert!(events.iter().any(|e| matches!(e, Progress::SavingBackup)));
    let after = console_tree(&mut session);
    let left = restore::plan_with(&after, &show, None, &Options::everything(), &Selection::all());
    assert!(left.is_identical(), "{:#?}", left.steps);

    let names = written_names(&mut session);
    assert!(!names.is_empty());
    assert!(names.iter().all(|n| !is_sensitive(n) && n != "mixLevelWithAnchor" && n != "inputType"));
}

#[test]
fn the_safety_backup_is_saved_before_the_first_write_and_failing_to_save_stops_everything() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let mut request = Request::new(&show);
    request.pace = FAST;
    let mut seen_writes = None;
    let mut saved_name = None;
    let mut planned_items = 0;
    let mut refuse = |backup: &mut Show, planned: &[ItemRef]| -> Result<(), String> {
        saved_name = Some(backup.name.clone());
        seen_writes = Some(backup.tags.clone());
        planned_items = planned.len();
        Err("disk full".into())
    };
    let report = run(&mut session, &request, &Controls::new(), &mut refuse, &mut |_| {});
    assert!(planned_items > 5, "what will be touched is known before the first write");
    assert_eq!(report.interruption, Some(Interruption::BackupFailed("disk full".into())));
    assert_eq!(report.written, 0);
    assert!(session.transport_mut().inner.received.is_empty());
    assert_eq!(saved_name.as_deref(), Some("Studio"));
    assert_eq!(seen_writes, Some(vec!["safety-backup".to_string()]));
}

#[test]
fn an_undo_brings_back_the_state_before_the_restore() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let (report, _) = restore_all(&mut session, &show);
    assert!(report.is_complete());
    let backup = report.backup.clone().expect("backup");

    let mut request = Request::undo(&backup, &report.touched, false);
    request.pace = FAST;
    let undo = run(&mut session, &request, &Controls::new(), &mut keep, &mut |_| {});
    assert!(undo.is_complete(), "{:?} {:#?}", undo.interruption, undo.remaining);
    let after = console_tree(&mut session);
    let original = show_of(&live);
    let left = restore::plan_with(&after, &original, None, &Options::everything(), &Selection::all());
    assert!(left.steps.is_empty(), "{:#?}", left.steps);
    assert!(left.dangerous.is_empty());
}

#[test]
fn cancelling_at_each_stage_leaves_a_consistent_console_that_can_be_undone() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let first = restore::plan(&live, &show, None);
    let stages = first.stages();
    assert_eq!(stages, Stage::ALL.to_vec());
    for (n, target) in stages.iter().enumerate() {
        let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
        let controls = Controls::new();
        let mut request = Request::new(&show);
        request.pace = FAST;
        let stop = controls.clone();
        let target = *target;
        let report = run(&mut session, &request, &controls, &mut keep, &mut |p| {
            if matches!(p, Progress::StageStarted { stage, .. } if stage == target) {
                stop.cancel();
            }
        });
        assert_eq!(report.interruption, Some(Interruption::Cancelled), "stage {target:?}");
        let done: Vec<Stage> = report.stages.iter().map(|s| s.stage).collect();
        assert_eq!(done, stages[..n].to_vec(), "stage {target:?}");
        assert!(report.stages.iter().all(|s| s.differing.is_empty()));
        assert!(!report.remaining.is_empty());
        assert!(report.remaining.iter().all(|s| s.stage >= target));

        let backup = report.backup.clone().expect("backup");
        let mut undo = Request::undo(&backup, &report.touched, false);
        undo.pace = FAST;
        let undone = run(&mut session, &undo, &Controls::new(), &mut keep, &mut |_| {});
        assert!(undone.interruption.is_none(), "{:?}", undone.interruption);
        let after = console_tree(&mut session);
        let left =
            restore::plan_with(&after, &show_of(&live), None, &Options::everything(), &Selection::all());
        assert!(left.steps.is_empty(), "stage {target:?}: {:#?}", left.steps);
    }
}

#[test]
fn pausing_holds_the_writes_until_resumed() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let mut session = connect(SimulatedConsole::new("Sim", live));
    let controls = Controls::new();
    controls.pause();
    let resume = controls.clone();
    let mut request = Request::new(&show);
    request.pace = FAST;
    let mut order = Vec::new();
    let mut resumer = None;
    let report = run(&mut session, &request, &controls, &mut keep, &mut |p| {
        if matches!(p, Progress::Paused) && resumer.is_none() {
            let resume = resume.clone();
            resumer = Some(std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(120));
                resume.resume();
            }));
        }
        if matches!(p, Progress::Paused | Progress::Resumed) {
            order.push(p);
        }
    });
    resumer.expect("the restore paused").join().expect("resume thread");
    assert!(report.is_complete());
    assert_eq!(order, vec![Progress::Paused, Progress::Resumed]);
}

#[test]
fn a_lost_connection_stops_the_restore_and_says_so() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let mut session = connect(SimulatedConsole::new("Sim", live));
    session.transport_mut().break_after = Some(3);
    let (report, _) = restore_all(&mut session, &show);
    assert!(
        matches!(report.interruption, Some(Interruption::ConnectionLost { .. })),
        "{:?}",
        report.interruption
    );
    assert_eq!(report.written, 3);
    assert!(!report.touched.is_empty());
    assert!(!report.verified);
    assert!(report.backup.is_some());
}

#[test]
fn a_console_that_stops_answering_the_handshake_stops_the_restore_at_that_stage() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    session.transport_mut().deaf_after = Some(2);
    let (report, _) = restore_all(&mut session, &show);
    assert!(
        matches!(report.interruption, Some(Interruption::NotVerified(Some(_)))),
        "{:?}",
        report.interruption
    );
    assert!(report.written > 0 && report.written < restore::plan(&live, &show, None).messages());

    let mut deaf = connect(SimulatedConsole::new("Sim", live));
    deaf.transport_mut().deaf_after = Some(0);
    let (report, _) = restore_all(&mut deaf, &show);
    assert_eq!(report.interruption, Some(Interruption::NotVerified(None)));
    assert_eq!(report.written, 0);
    assert!(deaf.transport_mut().inner.received.is_empty());
}

#[test]
fn a_busy_console_is_left_alone() {
    let live = realistic();
    let show = show_of(&altered(&live));
    let mut recording = live.clone();
    set(&mut recording, "RECORDER", 0, "recordState", Value::Int(2));
    let mut session = connect(SimulatedConsole::new("Sim", recording));
    let (report, _) = restore_all(&mut session, &show);
    assert!(matches!(report.interruption, Some(Interruption::Refused(_))));
    assert!(report.backup.is_none());
    assert!(session.transport_mut().inner.received.is_empty());
}

#[test]
fn dangerous_changes_wait_for_the_user_and_an_undo_may_bring_them_back() {
    let live = realistic();
    let mut saved = live.clone();
    let slot = input_slot(&saved, 0);
    let gain = saved.children[slot].prop("inputMicrophoneGain").and_then(Value::as_i64).expect("gain");
    saved.children[slot].set("inputMicrophoneGain", Value::Int((gain + 12) as i32));
    let show = show_of(&saved);

    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let (report, _) = restore_all(&mut session, &show);
    assert_eq!(report.written, 0);
    assert!(session.transport_mut().inner.received.is_empty());
    assert!(report.backup.is_none(), "nothing to write, nothing to undo");
    assert_eq!(report.declined.len(), 1);
    assert!(report.is_complete() && !report.is_exact(), "what was left aside is said");

    let mut request = Request::new(&show);
    request.pace = FAST;
    request.options = Options::allowing(Danger::GainRaise);
    let report = run(&mut session, &request, &Controls::new(), &mut keep, &mut |_| {});
    assert!(report.is_complete());
    assert!(!report.touched.is_empty());
    let backup = report.backup.clone().expect("backup");
    let mut undo = Request::undo(&backup, &report.touched, false);
    undo.pace = FAST;
    run(&mut session, &undo, &Controls::new(), &mut keep, &mut |_| {});
    let after = console_tree(&mut session);
    assert_eq!(
        after.children[slot].prop("inputMicrophoneGain"),
        live.children[slot].prop("inputMicrophoneGain")
    );
}

#[test]
fn a_show_from_another_layout_restores_what_it_shares_by_identity() {
    let live = realistic();
    let mut saved = live.clone();
    let slots: Vec<usize> = live.children_named("INPUTSOURCE").map(|(i, _)| i).collect();
    let nodes: Vec<Node> = slots.iter().map(|i| saved.children[*i].clone()).collect();
    for (slot, node) in slots.iter().zip(nodes.into_iter().rev()) {
        saved.children[*slot] = node;
    }
    let id5 = input_slot(&saved, 5);
    saved.children[id5].set("inputColour", Value::String("ff445566".into()));
    for _ in 0..2 {
        let last = saved.children_named("CHANNEL").last().map(|(i, _)| i).expect("channel");
        saved.children.remove(last);
    }
    set(&mut saved, "CHANNEL", 1, "eqOn", Value::Bool(false));
    let mut show = show_of(&saved);
    show.firmware = Some("1.8.0".into());

    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let (report, _) = restore_all(&mut session, &show);
    assert_eq!(report.interruption, None);
    let after = console_tree(&mut session);
    let slot = input_slot(&after, 5);
    assert_eq!(after.children[slot].prop("inputColour"), Some(&Value::String("ff445566".into())));
    assert_eq!(
        after.children_named("CHANNEL").nth(1).and_then(|(_, c)| c.prop("eqOn").cloned()),
        Some(Value::Bool(false))
    );
    assert_eq!(after.children_named("CHANNEL").count(), 10);
    let plan = restore::plan(&after, &show, None);
    assert!(plan.firmware.is_some());
    assert!(plan.not_restorable.iter().any(|n| n.what == "Channels"));
}

#[test]
fn credentials_are_never_written_even_from_a_file_that_holds_them() {
    let live = realistic();
    let mut saved = live.clone();
    set(&mut saved, "NETWORK", 0, "wifiSSID", Value::String("elsewhere".into()));
    set(&mut saved, "NETWORK", 0, "wifiPSK", Value::String("hunter2-hunter2".into()));
    set(&mut saved, "SIPADVANCED", 0, "sipPassword", Value::String("hunter2-hunter2".into()));
    set(&mut saved, "GUI", 0, "screenBrightness", Value::Int(90));
    let open = Show::from_tree(&saved, "Test", Some("1.7.7"), ExportOptions { include_sensitive: true });
    assert!(open.redacted.is_empty());
    let mut session = connect(SimulatedConsole::new("Sim", live));
    let (report, _) = restore_all(&mut session, &open);
    assert!(report.is_complete());
    let names = written_names(&mut session);
    assert_eq!(names, vec!["screenBrightness".to_string()]);

    let closed = show_of(&saved);
    let bytes = String::from_utf8(closed.to_bytes(false).expect("bytes")).expect("utf8");
    assert!(!bytes.contains("hunter2"));
    let archive = closed.to_bytes(true).expect("archive");
    assert!(!archive.windows(7).any(|w| w == b"hunter2"));
}

#[test]
fn only_the_selected_channel_is_restored() {
    let live = realistic();
    let mut saved = live.clone();
    set(&mut saved, "CHANNEL", 1, "eqOn", Value::Bool(false));
    set(&mut saved, "CHANNEL", 2, "eqOn", Value::Bool(false));
    set(&mut saved, "GUI", 0, "screenBrightness", Value::Int(90));
    let show = show_of(&saved);
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let mut request = Request::new(&show);
    request.pace = FAST;
    request.selection = Selection::of_item(ItemRef::Channel(2)).with_category(Category::Channels);
    let report = run(&mut session, &request, &Controls::new(), &mut keep, &mut |_| {});
    assert_eq!(report.interruption, None);
    assert_eq!(written_names(&mut session), ["eqOn", "channelCurrentFxPreset"]);
    let after = console_tree(&mut session);
    let eq = |tree: &Node, n: usize| {
        tree.children_named("CHANNEL").nth(n).and_then(|(_, c)| c.prop("eqOn").cloned())
    };
    assert_eq!(eq(&after, 2), Some(Value::Bool(false)));
    assert_eq!(eq(&after, 1), eq(&live, 1));
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Flag,
    Unit,
    Range(i32, i32),
}

const CATALOG: &[(&str, usize, &str, Kind)] = &[
    ("CHANNEL", 10, "eqOn", Kind::Flag),
    ("CHANNEL", 10, "compressorThreshold", Kind::Unit),
    ("CHANNEL", 10, "channelOutputMute", Kind::Flag),
    ("CHANNEL", 10, "hpfFrequency", Kind::Unit),
    ("INPUTSOURCE", 30, "inputPhaseFlip", Kind::Flag),
    ("MIX", 390, "mixMute", Kind::Flag),
    ("MASTERCHANNEL", 1, "masterCompellorThreshold", Kind::Unit),
    ("EFFECTS_PARAMETERS", 11, "reverbMix", Kind::Unit),
    ("GUI", 1, "screenBrightness", Kind::Range(26, 255)),
    ("GUI", 1, "metering", Kind::Range(0, 1)),
    ("OUTPUT", 1, "outputBTMute", Kind::Flag),
    ("SYSTEM", 1, "systemHapticSetting", Kind::Range(0, 2)),
];

fn value_for(kind: Kind, fraction: f64) -> Value {
    match kind {
        Kind::Flag => Value::Bool(fraction >= 0.5),
        Kind::Unit => Value::Double((fraction * 1000.0).round() / 1000.0),
        Kind::Range(low, high) => Value::Int(low + ((f64::from(high - low) * fraction).round() as i32)),
    }
}

/// Cases of each random restore: each one restores and undoes a whole console, so the default is
/// kept low; `PROPTEST_CASES` asks for more.
fn random_cases() -> u32 {
    std::env::var("PROPTEST_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(5)
}

fn random_restore(picks: Vec<(usize, usize, f64)>) -> Result<(), TestCaseError> {
    let live = realistic();
    let mut saved = live.clone();
    for (entry, nth, fraction) in picks {
        let (node, count, key, kind) = CATALOG[entry];
        let index = saved.children_named(node).nth(nth % count).map(|(i, _)| i).expect("node");
        if saved.children[index].prop(key).is_some() {
            saved.children[index].set(key, value_for(kind, fraction));
        }
    }
    let show = show_of(&saved);
    let mut session = connect(SimulatedConsole::new("Sim", live.clone()));
    let (report, _) = restore_all(&mut session, &show);
    prop_assert_eq!(report.interruption, None);
    prop_assert!(report.verified, "{:#?}", report.remaining);
    prop_assert_eq!(console_tree(&mut session), saved.clone());
    let names = written_names(&mut session);
    prop_assert!(names.iter().all(|n| !is_sensitive(n) && n != "mixLevelWithAnchor"));

    let Some(backup) = report.backup.clone() else {
        prop_assert_eq!(&saved, &live, "no backup only when nothing differs");
        prop_assert!(names.is_empty());
        return Ok(());
    };
    let mut undo = Request::undo(&backup, &report.touched, false);
    undo.pace = FAST;
    run(&mut session, &undo, &Controls::new(), &mut keep, &mut |_| {});
    prop_assert_eq!(console_tree(&mut session), live);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: random_cases(), failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_state_altered_at_random_is_restored_exactly_on_its_restorable_properties(
        picks in proptest::collection::vec((0..CATALOG.len(), 0usize..400, 0.0f64..1.0), 1..16)
    ) {
        random_restore(picks)?;
    }

    #[test]
    fn a_state_altered_at_random_again_is_restored_exactly_on_its_restorable_properties(
        picks in proptest::collection::vec((0..CATALOG.len(), 0usize..400, 0.0f64..1.0), 1..16)
    ) {
        random_restore(picks)?;
    }
}
