use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::mock_elapsed_time;
use openstentor_app::pages::{
    EditFn, Editor, Gesture, GuardedEdit, GuardedEditFn, GuardedEditor, mixes as page,
};
use openstentor_app::{AppWindow, MixesPage, Ui};
use openstentor_device::guard::Danger;
use openstentor_device::mixes::{self, OUTPUTS, OutputMode};
use openstentor_protocol::{Change, Node, Value, apply};
use slint::{ComponentHandle, Model};

const SOURCES: usize = 4;
const MIXES_PAGE: i32 = 5;

fn node(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

fn console() -> Node {
    console_with(SOURCES)
}

fn console_with(sources: usize) -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = Node::new("PHYSICALINTERFACE");
    for _ in 0..2 {
        panel.children.push(node("FADER", &[("faderMax", Value::Int(127)), ("faderLevel", Value::Int(0))]));
    }
    root.children.push(panel);
    root.children.push(node("DUCKER", &[("duckerDepth", Value::Double(-9.0))]));
    root.children.push(node("EMERGENCYMUTE", &[("emergencyMuteActive", Value::Bool(false))]));
    for _ in 0..4 {
        root.children.push(node(
            "HEADPHONE",
            &[("headphoneType", Value::Int(0)), ("headphoneColour", Value::String("ff7aa5ff".into()))],
        ));
    }
    root.children.push(node(
        "OUTPUT",
        &[
            ("outputMonMute", Value::Bool(false)),
            ("outputMonAutoMute", Value::Bool(true)),
            ("outputMonLevel", Value::Double(0.25)),
            ("outputBTLevel", Value::Double(0.5)),
            ("outputBTMute", Value::Bool(false)),
        ],
    ));
    for i in 0..3 {
        root.children.push(node(
            "STREAMERXMIXPRESET",
            &[
                ("streamerXPresetName", Value::String(format!("Show {}", i + 1))),
                ("streamerXPresetCreated", Value::Bool(i < 2)),
            ],
        ));
    }
    for i in 0..OUTPUTS {
        root.children
            .push(node("MIXMINUSES", &[("outputMixMinus", Value::Int(i32::from(i == 6 || i >= 8)))]));
    }
    for source in 0..sources {
        for _ in 0..OUTPUTS {
            let text = if source < 2 { "0.5|0.5" } else { "-1|0" };
            root.children.push(node(
                "MIX",
                &[
                    ("mixLevelWithAnchor", Value::String(text.into())),
                    ("mixLink", Value::Bool(true)),
                    ("mixMute", Value::Bool(false)),
                    ("mixDisabled", Value::Bool(false)),
                ],
            ));
        }
    }
    for id in 0..sources {
        root.children.push(node("INPUTSOURCE", &[("inputId", Value::Int(id as i32))]));
    }
    for source in [1, 0] {
        root.children.push(node("CHANNEL", &[("channelInputSource", Value::Int(source))]));
    }
    root.children.push(node("MASTERCHANNEL", &[("masterCompellorOn", Value::Bool(true))]));
    root.children.push(node("AUDIO", &[("activeStreamerXMixPreset", Value::Int(0))]));
    root
}

type Queue = Rc<RefCell<Vec<GuardedEdit>>>;

fn harness() -> (AppWindow, Queue) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let queue: Queue = Rc::default();
    let (plain, sink) = (queue.clone(), queue.clone());
    let editor: Editor = Rc::new(move |edit: EditFn| {
        let make: GuardedEditFn = Box::new(move |tree| (edit(tree), Vec::new()));
        plain.borrow_mut().push(GuardedEdit { make, gesture: None });
    });
    let guarded: GuardedEditor = Rc::new(move |edit| sink.borrow_mut().push(edit));
    page::wire(&ui, editor, guarded);
    ui.window().set_size(slint::LogicalSize::new(1600.0, 2400.0));
    ui.set_page(MIXES_PAGE);
    (ui, queue)
}

fn run(queue: &Queue, tree: &mut Node) -> (Vec<Change>, Vec<Danger>) {
    let mut slot = Some(tree.clone());
    let mut all = Vec::new();
    let mut dangers = Vec::new();
    for edit in queue.borrow_mut().drain(..) {
        let (changes, wanted) = (edit.make)(slot.as_ref().expect("tree"));
        for change in &changes {
            assert!(apply(&mut slot, change), "apply");
        }
        all.extend(changes);
        dangers.extend(wanted);
    }
    *tree = slot.expect("tree");
    (all, dangers)
}

/// Like [`run`], on a console that links and unlinks its cells when it is asked to.
fn carry_out(queue: &Queue, tree: &mut Node) -> Vec<Change> {
    let mut all = Vec::new();
    for edit in queue.borrow_mut().drain(..) {
        let (changes, _) = (edit.make)(tree);
        *tree = mixes::carried_out(tree, &changes);
        all.extend(changes);
    }
    all
}

/// Carries out the first `kept` writes only, as a console that leaves in the middle.
fn carry_out_a_part(queue: &Queue, tree: &mut Node, kept: usize) {
    for edit in queue.borrow_mut().drain(..) {
        let (changes, _) = (edit.make)(tree);
        let kept = kept.min(changes.len());
        *tree = mixes::carried_out(tree, &changes[..kept]);
    }
}

fn set_mode(tree: &mut Node, output: usize, mode: i32) {
    let (i, _) = tree.children_named("MIXMINUSES").nth(output).expect("output");
    tree.children[i].set("outputMixMinus", Value::Int(mode));
}

fn set_cell(tree: &mut Node, source: i64, output: usize, key: &str, value: Value) {
    let path = mixes::mix_path(tree, source, output).expect("cell");
    tree.at_mut(&path).expect("cell").set(key, value);
}

fn level(text: &str) -> Value {
    Value::String(text.into())
}

fn toast(ui: &AppWindow) -> String {
    ui.global::<Ui>().get_toast_text().to_string()
}

fn names(changes: &[Change]) -> Vec<&str> {
    changes
        .iter()
        .map(|c| match c {
            Change::PropertyChanged { name, .. } => name.as_str(),
            _ => panic!("property writes only"),
        })
        .collect()
}

#[test]
fn outputs_are_people_and_places_and_sources_follow_the_faders() {
    let (ui, _) = harness();
    let tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    assert!(g.get_has_data() && g.get_has_matrix());
    assert_eq!(g.get_outputs().row_count(), OUTPUTS);
    assert_eq!(g.get_outputs().row_data(4).expect("speakers").name.as_str(), "Speakers");
    assert_eq!(g.get_outputs().row_data(8).expect("chat").name.as_str(), "Chat");
    assert_eq!(g.get_current().name.as_str(), "Headphones 1");
    assert_eq!(g.get_current().mode, 0);
    let strips = g.get_strips();
    assert_eq!(strips.row_count(), 2, "only the sources on a fader");
    assert_eq!(strips.row_data(0).expect("strip").source, 1, "fader order");
    assert!(strips.row_data(0).expect("strip").heard);
    assert!((strips.row_data(0).expect("strip").fader - 0.5).abs() < 1e-6, "the fader of the console");
    assert_eq!((g.get_headphone_outputs(), g.get_caller_outputs()), (4, 3));
    assert_eq!(g.get_hidden_sources(), (SOURCES - 2) as i32);
    assert_eq!(g.get_columns().row_count(), OUTPUTS);
    assert_eq!(g.get_rows().row_count(), 2);
    assert_eq!(g.get_headphones().row_count(), 4);
    assert!(g.get_presets().row_count() == 0, "no Streamer X behind 13 outputs");
    assert!((g.get_ducker_depth() + 9.0).abs() < 1e-6);
}

#[test]
fn the_mute_of_a_strip_can_be_reached_in_the_smallest_window() {
    let (ui, _queue) = harness();
    page::apply(&ui, &console());
    let settle = || mock_elapsed_time(Duration::from_millis(200));
    let foot = || {
        let page = ui.global::<MixesPage>();
        let strip = page.get_strips().row_data(0).expect("a strip");
        let label = format!(
            "Take {} out of {} only. The channel stays on everywhere else.",
            strip.name,
            page.get_current().name
        );
        let key = i_slint_backend_testing::ElementHandle::find_by_accessible_label(&*ui, &label)
            .next()
            .expect("the mute of the first strip");
        key.absolute_position().y + key.size().height
    };
    ui.set_page(5);
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    settle();
    let whole = foot();
    assert!(whole > 600.0 && whole <= 800.0, "the strips fill the page: {whole}");
    ui.window().set_size(slint::LogicalSize::new(900.0, 600.0));
    settle();
    let position = slint::LogicalPosition::new(500.0, 560.0);
    ui.window().dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
    ui.window().dispatch_event(slint::platform::WindowEvent::PointerScrolled {
        position,
        delta_x: 0.0,
        delta_y: -600.0,
    });
    settle();
    let low = foot();
    assert!(low > 64.0 && low <= 600.0, "scrolled to its end, the page shows the mute: {low}");
}

#[test]
fn a_mix_minus_output_is_said_in_words_and_leaves_out_its_own_source() {
    let (ui, _) = harness();
    let tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.set_selected_output(8);
    g.invoke_refresh();
    assert_eq!(g.get_current().mode, 1);
    assert!(g.get_current().mix_minus);
    assert_eq!(g.get_echo_name().as_str(), "USB 1 chat");
    g.set_selected_output(0);
    g.invoke_refresh();
    assert!(!g.get_echo_name().as_str().contains("USB"));
}

#[test]
fn turning_a_source_off_on_the_main_mix_gives_the_output_its_own_choice() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(1, 1, false);
    let (changes, dangers) = run(&queue, &mut tree);
    assert_eq!(names(&changes).last().copied(), Some("outputMixMinus"), "heard once its cells are right");
    assert!(dangers.is_empty());
    assert_eq!(mixes::output_mode(&tree, 1), Some(OutputMode::Custom));
    let m = mixes::read(&tree);
    assert!(m.matrix[1].cells[1].disabled());
    assert!(m.matrix[1].cells[2].linked(), "other outputs are untouched");

    page::apply(&ui, &tree);
    assert!(g.get_can_undo());
    g.set_selected_output(1);
    g.invoke_refresh();
    assert_eq!(g.get_current().mode, 2);
    let strip = g.get_strips().row_data(0).expect("strip");
    assert!(!strip.on && !strip.heard);

    g.invoke_undo();
    let (undo, _) = run(&queue, &mut tree);
    assert!(!undo.is_empty());
    assert_eq!(mixes::output_mode(&tree, 1), Some(OutputMode::MainMix));
    assert!(!mixes::read(&tree).matrix[1].cells[1].disabled());
}

#[test]
fn im8_undo_asks_before_it_touches_a_mix_that_was_changed_since() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(1, 1, false);
    run(&queue, &mut tree);
    set_mode(&mut tree, 1, 1);
    page::apply(&ui, &tree);
    assert!(g.get_can_undo());
    g.invoke_undo();
    assert!(g.get_asking() && g.get_ask_message().contains("changed meanwhile"));
    g.invoke_ask_cancelled();
    assert!(queue.borrow().is_empty(), "the newer choice stays");
    page::apply(&ui, &tree);
    assert!(g.get_can_undo(), "a step that was not sent is still there");

    g.invoke_undo();
    g.invoke_ask_accepted();
    run(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 1), Some(OutputMode::MainMix));
    assert!(!mixes::read(&tree).matrix[1].cells[1].disabled());
    page::apply(&ui, &tree);
    assert!(!g.get_can_undo(), "it leaves once it is sent");

    g.invoke_power(0, 1, false);
    run(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.invoke_undo();
    assert!(!g.get_asking());
    let (changes, _) = run(&queue, &mut tree);
    assert!(!changes.is_empty(), "a mix nobody touched goes back");
    assert_eq!(mixes::output_mode(&tree, 1), Some(OutputMode::MainMix));
}

#[test]
fn im8_a_step_that_was_put_back_by_hand_leaves_without_a_write() {
    let (ui, queue) = harness();
    let before = console();
    let mut tree = before.clone();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(1, 1, false);
    run(&queue, &mut tree);
    page::apply(&ui, &before);
    g.invoke_undo();
    assert!(!g.get_asking() && queue.borrow().is_empty());
    assert!(toast(&ui).contains("changed since"));
    assert!(!g.get_can_undo());
}

#[test]
fn im8_a_fader_that_moved_does_not_stop_the_undo_and_its_source_is_left_alone() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_level(0, 1, 0.2);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.invoke_power(1, 1, false);
    carry_out(&queue, &mut tree);
    for moved in ["0.6|0.9", "0.2|0.9"] {
        let mut tree = tree.clone();
        set_cell(&mut tree, 0, 1, "mixLevelWithAnchor", level(moved));
        page::apply(&ui, &tree);
        g.invoke_undo();
        assert!(!g.get_asking(), "{moved}: only the fader moved");
        let kept = queue.borrow_mut().split_off(1);
        let (changes, _) = run(&queue, &mut tree);
        assert_eq!(names(&changes), ["mixLinkRequest", "mixDisabled"], "{moved}: no level is written");
        drop(kept);
    }
}

#[test]
fn a_level_is_written_through_the_engine_and_asks_for_the_cell_consent() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_level(0, 4, 0.3);
    let (changes, dangers) = run(&queue, &mut tree);
    let written = names(&changes);
    assert_eq!(written, ["mixUnlinkRequest", "mixLevelWithAnchor", "outputMixMinus"]);
    assert_eq!(dangers, vec![Danger::CellLevel]);
    assert_eq!(mixes::output_mode(&tree, 4), Some(OutputMode::Custom));

    page::apply(&ui, &tree);
    g.invoke_level(1, 4, 0.2);
    let (changes, dangers) = run(&queue, &mut tree);
    assert_eq!(names(&changes), ["mixUnlinkRequest", "mixLevelWithAnchor"]);
    assert_eq!(dangers, vec![Danger::CellLevel]);
}

#[test]
fn the_check_names_the_cause_and_offers_the_button() {
    let (ui, queue) = harness();
    let mut tree = console();
    let (i, _) = tree.children_named("CHANNEL").next().expect("channel");
    tree.children[i].set("channelOutputMute", Value::Bool(true));
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_why(1, 5);
    let check = g.get_check();
    assert!(check.ok && !check.heard);
    assert!(check.sentence.as_str().contains("muted"));
    assert_eq!(check.fix.as_str(), "Unmute channel");
    assert_eq!(g.get_tab(), 2);
    g.invoke_fix(check.source, check.output);
    let (changes, _) = run(&queue, &mut tree);
    assert_eq!(names(&changes), ["channelOutputMute"]);
    page::apply(&ui, &tree);
    assert!(g.get_check().heard);
}

#[test]
fn emergency_mute_is_shown_everywhere_and_cannot_be_switched_from_here() {
    let (ui, _) = harness();
    let mut tree = console();
    let (i, _) = tree.children_named("EMERGENCYMUTE").next().expect("node");
    tree.children[i].set("emergencyMuteActive", Value::Bool(true));
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    assert!(g.get_has_emergency_mute() && g.get_emergency_mute());
    g.invoke_why(1, 0);
    assert!(!g.get_check().heard);
    assert!(g.get_check().fix.is_empty());
}

fn master_delay(tree: &Node) -> f64 {
    let (_, master) = tree.find("MASTERCHANNEL").expect("master channel");
    master.prop("masterDelaySeconds").and_then(Value::as_f64).expect("delay")
}

#[test]
fn the_output_delay_goes_by_the_millisecond_and_by_a_hundred_up_to_two_seconds() {
    let (ui, queue) = harness();
    let mut tree = console();
    let (i, _) = tree.children_named("MASTERCHANNEL").next().expect("master");
    tree.children[i].set("masterDelayOn", Value::Bool(true));
    tree.children[i].set("masterDelaySeconds", Value::Double(0.0));
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    assert!(g.get_has_delay() && g.get_delay_on());
    assert_eq!(g.get_delay_ms(), 0.0);

    for (asked, stored) in
        [(100.0, 0.1), (200.0, 0.2), (201.0, 0.201), (1.0, 0.001), (2000.0, 2.0), (2100.0, 2.0)]
    {
        g.invoke_delay_changed(asked);
        run(&queue, &mut tree);
        assert!((master_delay(&tree) - stored).abs() < 1e-9, "{asked} ms gives {}", master_delay(&tree));
        page::apply(&ui, &tree);
        assert!((g.get_delay_ms() - stored as f32 * 1000.0).abs() < 0.01);
    }
    g.invoke_delay_changed(-100.0);
    run(&queue, &mut tree);
    assert_eq!(master_delay(&tree), 0.0, "never below nothing");
}

#[test]
fn risky_settings_wait_for_the_answer_of_the_dialog() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_monitor_fixed_clicked();
    assert!(g.get_asking() && g.get_ask_danger());
    assert!(queue.borrow().is_empty(), "nothing is sent before the answer");
    g.invoke_ask_cancelled();
    assert!(!g.get_asking() && queue.borrow().is_empty());

    g.invoke_usb_mode_selected(2);
    assert!(g.get_asking());
    assert!(g.get_ask_message().as_str().contains("disconnects"));
    g.invoke_ask_accepted();
    let (changes, dangers) = run(&queue, &mut tree);
    assert_eq!(names(&changes), ["outputMultiMode"]);
    assert_eq!(dangers, vec![Danger::UsbReenumerate]);
}

#[test]
fn the_matrix_copies_and_resets_columns() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_copy_column(0, 5);
    run(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 5), Some(OutputMode::Custom));
    g.invoke_reset_column(5);
    run(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 5), Some(OutputMode::Custom), "a reset keeps the mode");
}

#[test]
fn a_bare_tree_shows_empty_states() {
    let (ui, _) = harness();
    page::apply(&ui, &Node::new("Rodecaster"));
    let g = ui.global::<MixesPage>();
    assert!(g.get_has_data());
    assert!(!g.get_has_matrix() && !g.get_has_output() && !g.get_has_ducker());
    assert_eq!(g.get_rows().row_count(), 0);
    assert_eq!(g.get_outputs().row_count(), 0);
    assert!(!g.get_check().ok);
}

fn with_listen_buttons(tree: &mut Node, cued: &[usize]) {
    if tree.children_named("SYSTEM").next().is_none() {
        tree.children.push(node("SYSTEM", &[("boardType", Value::Int(0))]));
    }
    let (panel, _) = tree.children_named("PHYSICALINTERFACE").next().expect("panel");
    for _ in 0..2 {
        tree.children[panel].children.push(node("SOLOMUTEBUTTON", &[("soloPressed", Value::Bool(false))]));
    }
    let channels: Vec<usize> = tree.children_named("CHANNEL").map(|(i, _)| i).collect();
    for strip in cued {
        tree.children[channels[*strip]].set("channelCueEnable", Value::Bool(true));
    }
}

fn set_listening(tree: &mut Node, strips: &[usize], on: bool) {
    let channels: Vec<usize> = tree.children_named("CHANNEL").map(|(i, _)| i).collect();
    for strip in strips {
        tree.children[channels[*strip]].set("channelCueEnable", Value::Bool(on));
    }
}

#[test]
fn listen_mode_is_told_where_the_headphones_and_the_speakers_may_play_it() {
    let (ui, _) = harness();
    let mut tree = console();
    let g = ui.global::<MixesPage>();
    page::apply(&ui, &tree);
    assert_eq!((g.get_listen_count(), g.get_listen_kind()), (0, 1), "nothing is listened to: no notice");
    with_listen_buttons(&mut tree, &[0, 1]);
    page::apply(&ui, &tree);
    assert_eq!(g.get_listen_count(), 2);
    assert_eq!(g.get_listen_kind(), 1, "headphones 1 is shown");
    g.set_selected_output(4);
    g.invoke_refresh();
    assert_eq!(g.get_listen_kind(), 2, "the speakers");
    g.set_selected_output(7);
    g.invoke_refresh();
    assert_eq!(g.get_listen_kind(), 0, "the computer plays the mix whatever is listened to");
    g.set_check_output(0);
    g.invoke_refresh();
    assert_eq!(g.get_check_listen_kind(), 1);
    assert_eq!(
        g.invoke_listen_sentence(1, 6).as_str(),
        "Listen is on for 6 channels: the headphones play only these channels, not the mix set here."
    );
    assert_eq!(
        g.invoke_listen_sentence(2, 1).as_str(),
        "Listen is on for 1 channel: the speakers may play it instead of this mix."
    );
}

#[test]
fn turning_listening_off_touches_the_listened_channels_only_and_can_be_undone() {
    let (ui, queue) = harness();
    let mut tree = console();
    with_listen_buttons(&mut tree, &[1]);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_stop_listening();
    let (changes, dangers) = run(&queue, &mut tree);
    assert_eq!(names(&changes), ["soloPressed", "soloPressed"], "one button, pressed and released");
    assert!(dangers.is_empty());
    page::apply(&ui, &tree);
    assert!(!toast(&ui).contains("Listening is off"), "the console still listens to it");
    set_listening(&mut tree, &[1], false);
    page::apply(&ui, &tree);
    assert!(toast(&ui).contains("Listening is off for 1 channel"), "{}", toast(&ui));
    assert_eq!(g.get_listen_count(), 0);
    assert!(g.get_can_undo());
    assert_eq!(g.get_undo_label().as_str(), "Turn listening off");
    g.invoke_undo();
    let (changes, _) = run(&queue, &mut tree);
    assert_eq!(names(&changes), ["soloPressed", "soloPressed"]);
    g.invoke_stop_listening();
    assert!(run(&queue, &mut tree).0.is_empty(), "nothing is in listen mode here: nothing is pressed");
}

#[test]
fn an_undo_of_listening_leaves_a_channel_that_was_set_listening_since() {
    let (ui, queue) = harness();
    let mut tree = console();
    with_listen_buttons(&mut tree, &[0]);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_stop_listening();
    run(&queue, &mut tree);
    set_listening(&mut tree, &[0], false);
    page::apply(&ui, &tree);
    set_listening(&mut tree, &[0], true);
    page::apply(&ui, &tree);
    g.invoke_undo();
    let (changes, _) = run(&queue, &mut tree);
    assert!(changes.is_empty(), "the channel is listened to again: nothing to bring back");
    assert!(ui.global::<Ui>().get_toast_text().contains("changed since"));
}

#[test]
fn a_mix_kept_under_a_name_is_brought_back_after_the_question_and_can_be_undone() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(1, 1, false);
    run(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.set_selected_output(1);
    g.invoke_refresh();
    g.invoke_profile_saved("  Podcast ".into());
    assert_eq!(g.get_profiles().row_count(), 1);
    assert_eq!(g.get_profiles().row_data(0).expect("row").name, "Podcast");
    assert!(queue.borrow().is_empty(), "keeping a mix writes nothing to the console");

    g.set_selected_output(2);
    g.invoke_refresh();
    g.invoke_profile_applied(0);
    assert!(g.get_asking() && !g.get_ask_danger());
    assert!(g.get_ask_message().contains("its own choice of sources"), "{}", g.get_ask_message());
    let rows: Vec<_> =
        g.get_ask_rows().iter().map(|r| (r.level.to_string(), r.detail.to_string(), r.louder)).collect();
    assert_eq!(
        rows,
        [
            ("-6.0 dB".to_string(), "Follows the fader".to_string(), false),
            ("-6.0 dB → off".to_string(), "Off".to_string(), false)
        ],
        "every source on a fader with its level"
    );
    assert!(queue.borrow().is_empty(), "nothing is sent before the answer");
    g.invoke_ask_cancelled();
    assert!(!g.get_asking() && queue.borrow().is_empty());

    g.invoke_profile_applied(0);
    g.invoke_ask_accepted();
    assert!(!toast(&ui).contains("plays “Podcast”"), "nothing is sent yet");
    let (changes, _) = run(&queue, &mut tree);
    assert!(!changes.is_empty());
    assert_eq!(mixes::output_mode(&tree, 2), Some(OutputMode::Custom));
    assert!(mixes::read(&tree).matrix[1].cells[2].disabled());
    assert!(mixes::read(&tree).matrix[0].cells[2].linked(), "the other sources stay as they were");

    page::apply(&ui, &tree);
    assert!(toast(&ui).contains("plays “Podcast”"), "{}", toast(&ui));
    assert!(g.get_can_undo());
    g.invoke_undo();
    run(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 2), Some(OutputMode::MainMix));
    assert!(!mixes::read(&tree).matrix[1].cells[2].disabled());
}

/// A window with the profile "Loud", where source 0 has an own level of 0.8, ready to be brought
/// back on Headphones 3, where the fader of that source is down.
fn with_a_loud_profile() -> (AppWindow, Queue, Node) {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_level(0, 1, 0.8);
    carry_out(&queue, &mut tree);
    set_cell(&mut tree, 0, 2, "mixLevelWithAnchor", level("0|0"));
    page::apply(&ui, &tree);
    g.set_selected_output(1);
    g.invoke_profile_saved("Loud".into());
    g.set_selected_output(2);
    g.invoke_refresh();
    (ui, queue, tree)
}

#[test]
fn the_question_puts_what_becomes_louder_first_and_marks_it() {
    let (ui, _, _) = with_a_loud_profile();
    let g = ui.global::<MixesPage>();
    g.invoke_profile_applied(0);
    let rows = g.get_ask_rows();
    let first = rows.row_data(0).expect("row");
    assert!(first.louder);
    assert_eq!((first.level.as_str(), first.detail.as_str()), ("-inf → +1.5 dB", "Own level"));
    assert!(!rows.row_data(1).expect("row").louder);
}

#[test]
fn a_mix_that_changes_under_the_question_is_asked_again_and_not_written() {
    let (ui, queue, mut tree) = with_a_loud_profile();
    let g = ui.global::<MixesPage>();
    g.invoke_profile_applied(0);
    assert!(!g.get_ask_again());
    set_cell(&mut tree, 1, 2, "mixLevelWithAnchor", level("0.9|0.9"));
    page::apply(&ui, &tree);
    g.invoke_ask_accepted();
    assert!(g.get_asking() && g.get_ask_again() && queue.borrow().is_empty());
    assert!(g.get_ask_message().contains("changed meanwhile"));
    assert!(g.get_ask_rows().iter().any(|r| r.level == "+3.0 dB"));

    g.invoke_ask_accepted();
    assert!(!g.get_asking());
    set_cell(&mut tree, 1, 2, "mixLevelWithAnchor", level("0.5|0.5"));
    assert!(carry_out(&queue, &mut tree).is_empty(), "it changed before the writes were made");
    page::apply(&ui, &tree);
    assert!(g.get_asking() && g.get_ask_again());
    g.invoke_ask_accepted();
    assert!(!carry_out(&queue, &mut tree).is_empty());
    page::apply(&ui, &tree);
    assert!(toast(&ui).contains("plays “Loud”"));
}

#[test]
fn a_profile_that_got_there_in_part_is_told_and_can_be_undone() {
    let (ui, queue, mut tree) = with_a_loud_profile();
    let before = tree.clone();
    let g = ui.global::<MixesPage>();
    g.invoke_profile_applied(0);
    g.invoke_ask_accepted();
    carry_out_a_part(&queue, &mut tree, 1);
    page::apply(&ui, &tree);
    assert!(!toast(&ui).contains("Loud"), "the console may still answer: {}", toast(&ui));
    mock_elapsed_time(Duration::from_millis(1100));
    assert!(toast(&ui).contains("still plays what it played"), "{}", toast(&ui));
    assert_eq!(ui.global::<Ui>().get_toast_action(), "Undo");
    assert!(g.get_can_undo());
    g.invoke_undo();
    assert!(!g.get_asking(), "the step starts from what got there");
    carry_out(&queue, &mut tree);
    assert_eq!(mixes::output_memo(&tree, 2), mixes::output_memo(&before, 2));
}

#[test]
fn a_profile_cut_by_a_disconnection_keeps_its_undo() {
    let (ui, queue, mut tree) = with_a_loud_profile();
    set_mode(&mut tree, 2, 2);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_profile_applied(0);
    g.invoke_ask_accepted();
    carry_out_a_part(&queue, &mut tree, 1);
    page::forget(&ui);
    assert!(!g.get_can_undo());
    page::apply(&ui, &tree);
    assert!(toast(&ui).contains("Only a part of “Loud”"), "{}", toast(&ui));
    assert!(g.get_can_undo());
    g.invoke_undo();
    carry_out(&queue, &mut tree);
    assert!(mixes::read(&tree).matrix[0].cells[2].linked());
}

#[test]
fn a_profile_that_was_never_written_is_told() {
    let (ui, queue, tree) = with_a_loud_profile();
    let g = ui.global::<MixesPage>();
    g.invoke_profile_applied(0);
    g.invoke_ask_accepted();
    queue.borrow_mut().clear();
    page::apply(&ui, &tree);
    assert!(toast(&ui).contains("was not brought back"), "{}", toast(&ui));
}

#[test]
fn a_copy_to_a_caller_output_keeps_its_own_source_off_and_says_so() {
    let (ui, queue) = harness();
    let mut tree = console_with(9);
    page::apply(&ui, &tree);
    ui.global::<MixesPage>().invoke_copy_column(0, 8);
    assert!(toast(&ui).contains("stays off"), "{}", toast(&ui));
    run(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 8), Some(OutputMode::Custom));
    assert!(mixes::read(&tree).matrix[8].cells[8].disabled());
}

#[test]
fn a_second_copy_and_a_reset_still_keep_the_caller_from_hearing_itself() {
    let (ui, queue) = harness();
    let mut tree = console_with(9);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_copy_column(0, 8);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.invoke_power(0, 8, false);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    assert!(!g.get_asking());

    for again in [true, false] {
        ui.global::<Ui>().set_toast_text("".into());
        if again {
            g.invoke_copy_column(0, 8);
        } else {
            g.invoke_power(0, 8, false);
            carry_out(&queue, &mut tree);
            page::apply(&ui, &tree);
            g.invoke_reset_column(8);
        }
        assert!(toast(&ui).contains("stays off"), "{}", toast(&ui));
        carry_out(&queue, &mut tree);
        page::apply(&ui, &tree);
        assert!(!g.get_asking(), "its own source did not come back: nothing to ask");
        let m = mixes::read(&tree);
        assert!(m.matrix[8].cells[8].disabled());
        assert!(m.matrix[0].cells[8].linked());
    }
}

#[test]
fn a_caller_hears_itself_only_once_the_person_accepted() {
    let (ui, queue) = harness();
    let mut tree = console_with(9);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(8, 8, true);
    assert!(carry_out(&queue, &mut tree).is_empty(), "nothing is sent before the answer");
    page::apply(&ui, &tree);
    assert!(g.get_asking() && g.get_ask_danger());
    assert_eq!(g.get_ask_title(), "Let Chat hear itself?");
    assert!(g.get_ask_message().contains("their own voice back"), "{}", g.get_ask_message());
    assert_eq!(g.get_ask_rows().row_count(), 0);
    g.invoke_ask_cancelled();
    page::apply(&ui, &tree);
    assert!(!g.get_asking() && !g.get_can_undo() && queue.borrow().is_empty());

    g.invoke_power(8, 8, true);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.invoke_ask_accepted();
    assert!(!carry_out(&queue, &mut tree).is_empty());
    assert!(mixes::source_on(&tree, 8, 8));
    page::apply(&ui, &tree);
    assert!(!g.get_asking() && toast(&ui).contains("its own mix"), "{}", toast(&ui));
    g.invoke_undo();
    assert!(!g.get_asking(), "the undo takes the echo away");
    carry_out(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 8), Some(OutputMode::MixMinus));

    page::apply(&ui, &tree);
    g.invoke_set_mode(8, 0);
    assert!(carry_out(&queue, &mut tree).is_empty());
    page::apply(&ui, &tree);
    assert!(g.get_asking(), "everything is also what they say");
    g.invoke_ask_cancelled();
    g.invoke_power(0, 8, false);
    assert!(!carry_out(&queue, &mut tree).is_empty(), "another source asks nothing");
}

#[test]
fn an_undo_that_brings_the_echo_back_asks_first() {
    let (ui, queue) = harness();
    let mut tree = console_with(9);
    set_mode(&mut tree, 8, 0);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_set_mode(8, 1);
    carry_out(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 8), Some(OutputMode::MixMinus));
    page::apply(&ui, &tree);
    g.invoke_undo();
    assert!(g.get_asking() && queue.borrow().is_empty());
    assert!(g.get_ask_message().contains("their own voice back"), "{}", g.get_ask_message());
    assert!(!g.get_ask_message().contains("changed meanwhile"));
    g.invoke_ask_accepted();
    carry_out(&queue, &mut tree);
    assert_eq!(mixes::output_mode(&tree, 8), Some(OutputMode::MainMix));
    page::apply(&ui, &tree);
    assert!(!g.get_can_undo());
}

#[test]
fn the_button_of_the_check_asks_before_a_caller_hears_itself() {
    let (ui, queue) = harness();
    let mut tree = console_with(9);
    let (i, _) = tree.children_named("CHANNEL").next().expect("channel");
    tree.children[i].set("channelInputSource", Value::Int(8));
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_why(8, 8);
    assert_eq!(g.get_check().fix.as_str(), "Hear everything");
    g.invoke_fix(8, 8);
    assert!(carry_out(&queue, &mut tree).is_empty());
    page::apply(&ui, &tree);
    assert_eq!(g.get_ask_title(), "Let Chat hear itself?");
    g.invoke_ask_accepted();
    assert_eq!(names(&carry_out(&queue, &mut tree)), ["outputMixMinus"]);
    assert_eq!(mixes::output_mode(&tree, 8), Some(OutputMode::MainMix));
}

#[test]
fn the_question_names_the_echo_of_an_output_that_plays_its_own_source_on_purpose() {
    let (ui, queue) = harness();
    let mut tree = console_with(9);
    set_mode(&mut tree, 8, 2);
    set_cell(&mut tree, 8, 8, "mixLevelWithAnchor", level("0.5|0.5"));
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(1, 1, false);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.set_selected_output(1);
    g.invoke_profile_saved("Podcast".into());
    g.set_selected_output(8);
    g.invoke_profile_applied(0);
    assert!(g.get_asking());
    assert!(g.get_ask_message().contains("Chat will hear itself"), "{}", g.get_ask_message());
    g.invoke_ask_cancelled();
    set_cell(&mut tree, 8, 8, "mixDisabled", Value::Bool(true));
    page::apply(&ui, &tree);
    g.invoke_profile_applied(0);
    assert!(g.get_ask_message().contains("stays off"), "{}", g.get_ask_message());
    assert!(!g.get_ask_message().contains("will hear itself"));
}

#[test]
fn im7_a_mix_that_was_not_sent_is_not_announced() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_level(0, 4, 0.3);
    assert!(!toast(&ui).contains("its own mix"), "nothing is sent yet");
    for edit in queue.borrow_mut().drain(..) {
        (edit.make)(&tree);
    }
    page::apply(&ui, &tree);
    assert!(!toast(&ui).contains("its own mix"), "it was given up: {}", toast(&ui));
    g.invoke_level(0, 4, 0.3);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    assert!(toast(&ui).contains("Speakers now has its own mix"), "{}", toast(&ui));
    ui.global::<Ui>().set_toast_text("".into());
    g.invoke_level(0, 4, 0.2);
    carry_out(&queue, &mut tree);
    page::apply(&ui, &tree);
    assert_eq!(toast(&ui), "", "said once");
}

#[test]
fn im7_settings_do_not_wait_behind_a_mix_and_a_gesture_is_known() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let plain: Rc<RefCell<Vec<EditFn>>> = Rc::default();
    let queue: Queue = Rc::default();
    let (at_once, in_turn) = (plain.clone(), queue.clone());
    let editor: Editor = Rc::new(move |edit| at_once.borrow_mut().push(edit));
    let guarded: GuardedEditor = Rc::new(move |edit| in_turn.borrow_mut().push(edit));
    page::wire(&ui, editor, guarded);
    let mut tree = console();
    with_listen_buttons(&mut tree, &[0]);
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_monitor_mute_clicked();
    g.invoke_bluetooth_mute_clicked();
    g.invoke_ducker_depth_changed(-6.0);
    let written: Vec<Change> = plain.borrow_mut().drain(..).flat_map(|edit| edit(&tree)).collect();
    assert_eq!(names(&written), ["outputMonMute", "outputBTMute", "duckerDepth"]);
    assert!(queue.borrow().is_empty());

    g.invoke_level(0, 4, 0.3);
    g.invoke_power(1, 4, false);
    g.invoke_stop_listening();
    assert!(plain.borrow().is_empty());
    let gestures: Vec<Option<Gesture>> = queue.borrow().iter().map(|edit| edit.gesture).collect();
    assert_eq!(gestures, [Some(Gesture::Level { source: 0, output: 4 }), None, None]);
}

#[test]
fn bringing_a_mix_back_where_it_already_plays_changes_nothing_and_says_so() {
    let (ui, queue) = harness();
    let mut tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_power(1, 1, false);
    run(&queue, &mut tree);
    page::apply(&ui, &tree);
    g.set_selected_output(1);
    g.invoke_refresh();
    g.invoke_profile_saved("Podcast".into());
    g.invoke_profile_applied(0);
    assert!(!g.get_asking());
    assert!(g.get_profiles_message().contains("Nothing to change"));
    assert!(queue.borrow().is_empty());
}

#[test]
fn a_mix_under_a_name_that_is_used_again_is_replaced_and_a_profile_can_be_deleted() {
    let (ui, _) = harness();
    let tree = console();
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    g.invoke_profile_saved("Live".into());
    g.invoke_profile_saved("LIVE".into());
    assert_eq!(g.get_profiles().row_count(), 1);
    assert!(g.get_profiles_message().contains("Replaced"));
    g.invoke_profile_saved("   ".into());
    assert_eq!(g.get_profiles().row_count(), 1, "a name is needed");
    g.invoke_profile_deleted(0);
    assert_eq!(g.get_profiles().row_count(), 0);
}

#[test]
fn the_sources_are_called_by_the_names_given_to_their_channels() {
    let (ui, _) = harness();
    let tree = console();
    openstentor_app::channel_names::of(&ui).rename(&tree, 0, "Alice").expect("rename");
    page::apply(&ui, &tree);
    let g = ui.global::<MixesPage>();
    let strips: Vec<_> = g.get_strips().iter().map(|s| (s.source, s.name.to_string())).collect();
    assert!(strips.contains(&(1, "Alice".to_string())), "{strips:?}");
    assert!(g.get_check_sources().iter().any(|n| n == "Alice"));
}
