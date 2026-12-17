use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::mock_elapsed_time;
use openstentor_app::pages::{
    EditFn, Editor, GuardedEditor, ReadFn, Reader, channels, forget_console, mixes,
};
use openstentor_app::{AppWindow, ArrangePage, ChannelsPage, MixesPage, Ui};
use openstentor_device::arrange::Arrangement;
use openstentor_device::{controls, inputs};
use openstentor_protocol::{Change, Node, Value, apply};
use slint::{ComponentHandle, Model};

type Queue = Rc<RefCell<Vec<EditFn>>>;

const OUTPUTS: usize = 13;

fn source(id: i32) -> Node {
    let mut s = Node::new("INPUTSOURCE");
    s.set("inputId", Value::Int(id));
    s.set("inputColour", Value::String("ffd43580".into()));
    s.set("inputPower", Value::Int(-1));
    s.set("inputType", Value::Int(-1));
    s
}

/// A console whose faders all stand at `level`. As on a real one, only the sources they play tell it for
/// the six physical faders.
fn tree(level: i32) -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = Node::new("PHYSICALINTERFACE");
    for index in 0..9 {
        let mut fader = Node::new("FADER");
        fader.set("faderMax", Value::Int(127));
        fader.set("faderLevel", Value::Int(if index < 6 { 0 } else { level }));
        panel.children.push(fader);
    }
    root.children.push(panel);
    for sources in [0, 1, 7, 13, -1, -1, 12, -1, -1, -1] {
        let mut channel = Node::new("CHANNEL");
        channel.set("channelInputSource", Value::Int(sources));
        channel.set("channelOutputMute", Value::Bool(false));
        channel.set("channelCueEnable", Value::Bool(false));
        root.children.push(channel);
    }
    for id in 0..14 {
        root.children.push(source(id));
    }
    for _ in 0..OUTPUTS {
        let mut output = Node::new("MIXMINUSES");
        output.set("outputMixMinus", Value::Int(0));
        root.children.push(output);
    }
    for _ in 0..14 * OUTPUTS {
        let mut cell = Node::new("MIX");
        cell.set("mixLink", Value::Bool(true));
        cell.set("mixLevelWithAnchor", at(level));
        root.children.push(cell);
    }
    root
}

/// What an output says of a source whose fader stands at `level`.
fn at(level: i32) -> Value {
    let place = f64::from(level) / 127.0;
    Value::String(format!("{place:.6}|{place:.6}"))
}

/// Moves the fader that plays `source`, by hand.
fn raise(tree: &mut Node, source: usize, level: i32) {
    let cells: Vec<usize> = tree.children_named("MIX").map(|(i, _)| i).collect();
    for cell in &cells[source * OUTPUTS..(source + 1) * OUTPUTS] {
        tree.children[*cell].set("mixLevelWithAnchor", at(level));
    }
}

fn window() -> (AppWindow, Queue) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.set_page(3);
    ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
    let queue: Queue = Rc::default();
    channels::wire(&ui, editor_of(&queue));
    let q = queue.clone();
    let reader: Reader = Rc::new(move |read| {
        q.borrow_mut().push(Box::new(move |tree| {
            read(Some(tree));
            Vec::new()
        }));
    });
    channels::wire_reader(&ui, &reader);
    (ui, queue)
}

fn editor_of(queue: &Queue) -> Editor {
    let q = queue.clone();
    Rc::new(move |edit| q.borrow_mut().push(edit))
}

/// The console answers with `tree`, and each of its physical faders is moved and put back, which tells
/// their places.
fn connect(ui: &AppWindow, tree: &Node) {
    let mut moved = tree.clone();
    for strip in controls::strips(tree).iter().filter(|s| !s.is_virtual) {
        if let Some(source) = strip.source.and_then(|s| usize::try_from(s).ok()) {
            raise(&mut moved, source, 45);
        }
    }
    for state in [tree, &moved, tree] {
        channels::apply(ui, state);
    }
}

fn take(queue: &Queue) -> Vec<EditFn> {
    queue.borrow_mut().drain(..).collect()
}

fn set(tree: &mut Node, change: &Change) {
    let mut root = Some(tree.clone());
    assert!(apply(&mut root, change));
    *tree = root.expect("tree");
}

#[test]
fn the_page_shows_the_faders_and_the_sources_that_are_on_none() {
    let (ui, _) = window();
    let tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    assert!(page.get_open());
    let faders = page.get_faders();
    assert_eq!(faders.row_count(), 9);
    let numbers: Vec<String> = faders.iter().map(|f| f.number.to_string()).collect();
    assert_eq!(numbers, ["1", "2", "3", "4", "5", "6", "V1", "V2", "V3"]);
    assert!(faders.row_data(4).expect("fader").empty);
    assert_eq!(faders.row_data(0).expect("fader").title, "Input 1");
    assert_eq!(faders.row_data(0).expect("fader").heading, "Physical faders");
    assert_eq!(faders.row_data(6).expect("fader").heading, "Virtual faders");
    assert_eq!(page.get_changes().row_count(), 0);
    assert!(!page.get_can_apply());
    let pool: Vec<String> = page.get_pool().iter().map(|s| s.title.to_string()).collect();
    assert!(pool.is_empty() || pool.iter().all(|t| !t.is_empty()), "{pool:?}");
}

#[test]
fn nothing_is_written_while_the_faders_are_arranged() {
    let (ui, queue) = window();
    let tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(0);
    page.invoke_fader_pressed(1);
    page.invoke_fader_pressed(2);
    page.invoke_fader_pressed(4);
    assert!(take(&queue).is_empty(), "choosing and dropping write nothing");
    let lines: Vec<String> = page.get_changes().iter().map(|l| l.to_string()).collect();
    assert_eq!(
        lines,
        [
            "Fader 1: Input 2 instead of Input 1",
            "Fader 2: Input 1 instead of Input 2",
            "Fader 3: free, USB 1 leaves",
            "Fader 5: USB 1 on a fader that was free",
        ]
    );
    assert!(page.get_can_apply());
    page.invoke_reset();
    assert_eq!(page.get_changes().row_count(), 0);
}

fn toast(ui: &AppWindow) -> String {
    ui.global::<Ui>().get_toast_text().to_string()
}

fn sources(tree: &Node) -> Vec<Option<i64>> {
    (0..2).map(|channel| inputs::channel_source(tree, channel)).collect()
}

/// Lets the page write what it has to, one step after the other, until it has nothing more to give.
/// `hears` stands for the console: what it does with each write. Returns the writes it was sent.
fn carry_out_with(
    ui: &AppWindow,
    queue: &Queue,
    tree: &mut Node,
    mut hears: impl FnMut(&mut Node, usize, &Change),
) -> usize {
    let (mut written, mut idle) = (0, 0);
    while idle < 15 {
        let edits = take(queue);
        assert!(edits.len() <= 1, "a step leaves once the one before was answered");
        idle = if edits.is_empty() { idle + 1 } else { 0 };
        for edit in edits {
            for change in edit(tree) {
                hears(tree, written, &change);
                written += 1;
                assert!(Arrangement::of(tree).check().is_ok(), "a source is on two faders");
            }
            channels::apply(ui, tree);
        }
        mock_elapsed_time(Duration::from_millis(100));
    }
    written
}

fn carry_out(ui: &AppWindow, queue: &Queue, tree: &mut Node) -> usize {
    carry_out_with(ui, queue, tree, |tree, _, change| set(tree, change))
}

/// Opens the page, swaps faders 1 and 2 in the draft and presses Apply.
fn swap_the_first_two(ui: &AppWindow) {
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(0);
    page.invoke_fader_pressed(1);
    page.invoke_applied();
}

#[test]
fn applying_writes_one_step_at_a_time_and_never_a_source_twice() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    let page = ui.global::<ArrangePage>();
    assert!(!page.get_confirm(), "no fader is up");
    assert_eq!(carry_out(&ui, &queue, &mut tree), 3);
    assert_eq!(sources(&tree), [Some(1), Some(0)]);
    assert!(!page.get_open() && toast(&ui).contains("Channels arranged"), "{}", toast(&ui));
}

#[test]
fn nothing_is_said_to_be_done_before_the_console_had_time_to_answer() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    carry_out_with(&ui, &queue, &mut tree, |tree, written, change| {
        set(tree, change);
        if written == 2 {
            let back = Change::PropertyChanged {
                path: inputs::channel_path(tree, 0).expect("channel"),
                name: "channelInputSource".into(),
                value: Value::Int(-1),
            };
            set(tree, &back);
        }
    });
    let page = ui.global::<ArrangePage>();
    assert!(page.get_open() && !toast(&ui).contains("Channels arranged"), "{}", toast(&ui));
    assert!(page.get_report().contains("stopped after"), "{}", page.get_report());
}

#[test]
fn a_physical_fader_that_is_up_asks_before_a_source_arrives_on_it() {
    let (ui, queue) = window();
    let mut tree = tree(90);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(2);
    page.invoke_fader_pressed(3);
    assert!(!page.get_warning().is_empty());
    page.invoke_applied();
    assert!(page.get_confirm());
    assert!(page.get_confirm_text().contains("Fader 3"));
    assert!(page.get_confirm_text().contains("stay with the fader"), "{}", page.get_confirm_text());
    assert!(take(&queue).is_empty(), "nothing is written before the answer");
    page.set_confirm(false);
    page.invoke_apply_confirmed();
    assert!(!page.get_confirm());
    assert_eq!(carry_out(&ui, &queue, &mut tree), 3);
}

#[test]
fn a_free_physical_fader_asks_since_nothing_tells_its_place() {
    let (ui, queue) = window();
    let tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(0);
    page.invoke_fader_pressed(4);
    page.invoke_applied();
    assert!(page.get_confirm());
    assert!(page.get_confirm_text().contains("whether fader 5 is up"), "{}", page.get_confirm_text());
    assert!(take(&queue).is_empty());
}

#[test]
fn a_fader_raised_while_the_question_is_open_is_asked_about_in_its_turn() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    raise(&mut tree, 0, 90);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    let page = ui.global::<ArrangePage>();
    assert!(page.get_confirm() && !page.get_confirm_text().contains("Fader 2"));
    raise(&mut tree, 1, 90);
    channels::apply(&ui, &tree);
    page.set_confirm(false);
    page.invoke_apply_confirmed();
    assert!(page.get_confirm() && page.get_confirm_text().contains("Fader 2"));
    assert!(page.get_confirm_text().contains("Something changed"), "{}", page.get_confirm_text());
    assert!(take(&queue).is_empty(), "the first answer does not count for it");
    page.set_confirm(false);
    page.invoke_apply_confirmed();
    assert_eq!(carry_out(&ui, &queue, &mut tree), 3);
}

#[test]
fn an_undo_is_planned_from_the_console_and_asks_when_a_fader_was_raised_since() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    carry_out(&ui, &queue, &mut tree);
    let page = ui.global::<ChannelsPage>();
    assert!(page.get_can_undo());
    raise(&mut tree, 1, 90);
    channels::apply(&ui, &tree);
    page.invoke_undo();
    assert!(page.get_confirm_step() && !page.get_confirm_step_redo());
    assert!(
        page.get_confirm_step_text().contains("Fader 1 is up: Input 1"),
        "{}",
        page.get_confirm_step_text()
    );
    assert!(take(&queue).is_empty(), "nothing is written before the answer");
    page.set_confirm_step(false);
    page.invoke_step_confirmed(false);
    assert_eq!(carry_out(&ui, &queue, &mut tree), 3, "one step at a time too");
    assert_eq!(sources(&tree), [Some(0), Some(1)]);
    assert!(toast(&ui).contains("Undone"), "{}", toast(&ui));
    assert!(!page.get_can_undo() && page.get_can_redo());
    raise(&mut tree, 0, 45);
    channels::apply(&ui, &tree);
    raise(&mut tree, 0, 0);
    raise(&mut tree, 1, 0);
    channels::apply(&ui, &tree);
    page.invoke_redo();
    assert!(!page.get_confirm_step());
    assert_eq!(carry_out(&ui, &queue, &mut tree), 3);
    assert_eq!(sources(&tree), [Some(1), Some(0)]);
}

#[test]
fn an_undo_is_left_alone_when_the_faders_changed_since_and_the_former_arrangement_is_kept() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    carry_out(&ui, &queue, &mut tree);
    let moved = inputs::channel_source_write(&tree, 4, Some(8)).expect("write");
    set(&mut tree, &moved);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_undo();
    assert_eq!(carry_out(&ui, &queue, &mut tree), 0, "nothing is written");
    assert!(toast(&ui).contains("no longer arranged"), "{}", toast(&ui));
    assert!(!page.get_can_undo());
    let arrange = ui.global::<ArrangePage>();
    arrange.invoke_requested();
    assert!(arrange.get_has_former() && !arrange.get_report().is_empty());
    arrange.invoke_former_applied();
    assert!(!arrange.get_has_former(), "it is in the draft");
    let lines: Vec<String> = arrange.get_changes().iter().map(|l| l.to_string()).collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
}

#[test]
fn a_disconnection_half_way_writes_nothing_more_and_offers_the_former_arrangement() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    let mut system = Node::new("SYSTEM");
    system.set("systemSerialNumber", Value::String("XX0000000".into()));
    tree.children.push(system);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    for edit in take(&queue) {
        for change in edit(&tree) {
            set(&mut tree, &change);
        }
    }
    channels::apply(&ui, &tree);
    let mut waiting = Vec::new();
    for _ in 0..5 {
        mock_elapsed_time(Duration::from_millis(100));
        waiting.extend(take(&queue));
    }
    assert_eq!(waiting.len(), 1);
    forget_console(&ui);
    for edit in waiting {
        assert!(edit(&tree).is_empty(), "a step that waited is not written on the next connection");
    }
    assert!(toast(&ui).contains("1 of 3") && toast(&ui).contains("former arrangement"), "{}", toast(&ui));
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    assert!(page.get_has_former());
    page.invoke_former_applied();
    assert_eq!(page.get_changes().row_count(), 1, "the fader that was emptied gets its source back");
    assert!(page.get_can_apply() && take(&queue).is_empty());
}

#[test]
fn a_step_the_console_takes_back_stops_everything_after_it() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    connect(&ui, &tree);
    swap_the_first_two(&ui);
    let written = carry_out_with(&ui, &queue, &mut tree, |tree, written, change| {
        if written != 1 {
            set(tree, change);
        }
    });
    assert_eq!(written, 2, "the first step was taken, the second was taken back, the rest was not written");
    assert_eq!(sources(&tree), [None, Some(1)]);
    let page = ui.global::<ArrangePage>();
    assert!(page.get_open() && page.get_has_former());
    assert!(page.get_report().contains("1 of 3"), "{}", page.get_report());
    assert_eq!(page.get_changes().row_count(), 2, "what is left stays in the draft");
}

/// [`window`], with the requests for the whole state kept apart: the computer only knows what it asked of
/// the console, and a test answers them with what the console has.
fn window_that_asks() -> (AppWindow, Queue, Rc<RefCell<Vec<ReadFn>>>) {
    let (ui, queue) = window();
    let asked: Rc<RefCell<Vec<ReadFn>>> = Rc::default();
    let kept = asked.clone();
    let reader: Reader = Rc::new(move |read| kept.borrow_mut().push(read));
    channels::wire_reader(&ui, &reader);
    (ui, queue, asked)
}

/// Writes every step in what the computer knows, as a session does since a console answers no write, and
/// in `console` only those that `takes` keeps. The whole state is the one of `console`, or no answer
/// without `answers`. Returns the writes and the requests.
fn carry_out_behind(
    (ui, queue, asked): &(AppWindow, Queue, Rc<RefCell<Vec<ReadFn>>>),
    console: &mut Node,
    answers: bool,
    takes: impl Fn(usize) -> bool,
) -> (usize, usize) {
    let mut known = console.clone();
    let (mut written, mut requests, mut idle) = (0, 0, 0);
    while idle < 15 {
        idle += 1;
        for edit in take(queue) {
            idle = 0;
            for change in edit(&known) {
                set(&mut known, &change);
                if takes(written) {
                    set(console, &change);
                }
                written += 1;
            }
            channels::apply(ui, &known);
        }
        let waiting: Vec<ReadFn> = asked.borrow_mut().drain(..).collect();
        for read in waiting {
            idle = 0;
            requests += 1;
            if answers {
                known = console.clone();
                channels::apply(ui, &known);
            }
            read(answers.then_some(&known));
        }
        mock_elapsed_time(Duration::from_millis(100));
    }
    (written, requests)
}

/// Swaps the first two faders on a console that ignores one of the three steps without a word.
fn swap_with_a_step_ignored(ignored: usize, left: [Option<i64>; 2], said: &str) -> AppWindow {
    let rig = window_that_asks();
    let mut console = tree(0);
    connect(&rig.0, &console);
    swap_the_first_two(&rig.0);
    let done = carry_out_behind(&rig, &mut console, true, |step| step != ignored);
    assert_eq!(done, (3, 1), "the console is asked once, after the last step");
    assert_eq!(sources(&console), left);
    let page = rig.0.global::<ArrangePage>();
    assert!(page.get_open() && !toast(&rig.0).contains("Channels arranged"), "{}", toast(&rig.0));
    assert!(page.get_report().contains(said), "{}", page.get_report());
    rig.0
}

#[test]
fn a_last_write_that_the_console_ignores_without_a_word_is_never_said_to_be_done() {
    swap_with_a_step_ignored(2, [None, Some(0)], "stopped after 2 of 3");
}

#[test]
fn a_write_ignored_between_two_others_is_told_and_the_faders_are_shown_as_the_console_says() {
    let said = "another arrangement than the one you asked for";
    let ui = swap_with_a_step_ignored(1, [Some(1), Some(1)], said);
    let shown = ui.global::<ArrangePage>().get_faders().row_data(1).expect("fader").title;
    assert_eq!(shown, "Input 2");
}

#[test]
fn a_console_that_took_every_step_is_asked_once_and_the_arrangement_is_said_to_be_done() {
    let rig = window_that_asks();
    let mut console = tree(0);
    connect(&rig.0, &console);
    swap_the_first_two(&rig.0);
    assert_eq!(carry_out_behind(&rig, &mut console, true, |_| true), (3, 1));
    assert_eq!(sources(&console), [Some(1), Some(0)]);
    assert!(toast(&rig.0).contains("Channels arranged"), "{}", toast(&rig.0));
}

#[test]
fn a_console_that_does_not_give_its_state_again_confirms_nothing_and_undo_stays() {
    let rig = window_that_asks();
    let mut console = tree(0);
    connect(&rig.0, &console);
    swap_the_first_two(&rig.0);
    assert_eq!(carry_out_behind(&rig, &mut console, false, |_| true), (3, 1));
    let page = rig.0.global::<ArrangePage>();
    assert!(page.get_open() && toast(&rig.0).contains("did not confirm"), "{}", toast(&rig.0));
    assert!(page.get_report().contains("nothing confirms them"), "{}", page.get_report());
    assert!(rig.0.global::<ChannelsPage>().get_can_undo());
}

#[test]
fn a_source_chosen_in_the_list_is_compared_with_the_console_too() {
    let rig = window_that_asks();
    let mut console = tree(0);
    channels::apply(&rig.0, &console);
    let page = rig.0.global::<ChannelsPage>();
    page.invoke_source_selected(7, place_in_list(&console, 7, 12));
    assert!(!page.get_confirm_source(), "a virtual fader tells that it is down");
    assert_eq!(carry_out_behind(&rig, &mut console, true, |_| false), (2, 1));
    assert_eq!(inputs::channel_source(&console, 6), Some(12));
    assert!(toast(&rig.0).contains("Nothing was written"), "{}", toast(&rig.0));
}

#[test]
fn a_fader_that_reads_down_since_the_connection_is_asked_about_until_it_moves() {
    let (ui, queue) = window();
    let tree = tree(0);
    let page = ui.global::<ArrangePage>();
    channels::apply(&ui, &tree);
    swap_the_first_two(&ui);
    assert!(page.get_confirm(), "a source may have arrived on it before the connection");
    assert!(page.get_confirm_text().contains("whether fader 1 is up"), "{}", page.get_confirm_text());
    page.set_confirm(false);
    page.invoke_cancelled();
    connect(&ui, &tree);
    forget_console(&ui);
    channels::apply(&ui, &tree);
    swap_the_first_two(&ui);
    assert!(page.get_confirm(), "what was known went with the connection");
    assert!(take(&queue).is_empty());
}

#[test]
fn a_source_that_the_mixes_put_on_a_fader_is_planned_and_asked_about_as_any_other() {
    let (ui, queue) = window();
    let guarded: GuardedEditor = Rc::new(|_| panic!("nothing is written beside the plan"));
    mixes::wire(&ui, editor_of(&queue), guarded);
    ui.set_page(5);
    let mut tree = tree(0);
    let cells: Vec<usize> = tree.children_named("MIX").map(|(i, _)| i).collect();
    for cell in &cells[2 * OUTPUTS..3 * OUTPUTS] {
        tree.children[*cell].set("mixLevelWithAnchor", Value::String("-1|0".into()));
    }
    let show = |tree: &Node| {
        channels::apply(&ui, tree);
        mixes::apply(&ui, tree);
    };
    show(&tree);
    let (mixes_page, page) = (ui.global::<MixesPage>(), ui.global::<ChannelsPage>());
    mixes_page.invoke_why(2, 0);
    assert_eq!(mixes_page.get_check().fix, "Put it on a fader");
    mixes_page.invoke_fix(2, 0);
    assert!(page.get_confirm_source(), "nothing tells where the free fader 5 stands");
    assert!(page.get_confirm_source_text().contains("feed back"), "{}", page.get_confirm_source_text());
    assert!(take(&queue).is_empty(), "nothing is written before the answer");
    page.set_confirm_source(false);
    page.invoke_source_confirmed();
    assert_eq!(carry_out(&ui, &queue, &mut tree), 1);
    assert_eq!(inputs::channel_source(&tree, 4), Some(2));

    let pair = inputs::channel_source_write(&tree, 4, Some(6)).expect("write");
    set(&mut tree, &pair);
    show(&tree);
    mixes_page.invoke_fix(2, 0);
    assert!(!page.get_confirm_source() && take(&queue).is_empty(), "its input is on fader 5 already");
    assert!(toast(&ui).contains("fader 5 already plays"), "{}", toast(&ui));
}

/// The place of `source` in the list of the Channels page for `channel`.
fn place_in_list(tree: &Node, channel: usize, source: i64) -> i32 {
    (0..30)
        .find(|index| channels::source_pick(tree, channel, *index) == Some(Some(source)))
        .expect("the list offers the source")
}

#[test]
fn a_source_chosen_for_a_fader_that_is_down_leaves_the_channel_that_had_it_without_a_question() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_source_selected(7, place_in_list(&tree, 7, 12));
    assert!(!page.get_confirm_source(), "the fader stands down");
    assert_eq!(carry_out(&ui, &queue, &mut tree), 2);
    assert_eq!((inputs::channel_source(&tree, 6), inputs::channel_source(&tree, 7)), (None, Some(12)));
    assert!(toast(&ui).contains("moved here from channel V1"), "{}", toast(&ui));
}

#[test]
fn a_source_chosen_for_a_fader_that_is_up_asks_first_and_is_computed_again_on_accept() {
    let (ui, queue) = window();
    let mut tree = tree(90);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_source_selected(7, place_in_list(&tree, 7, 12));
    assert!(page.get_confirm_source());
    assert!(page.get_confirm_source_text().contains("Fader V2 is up"), "{}", page.get_confirm_source_text());
    assert!(take(&queue).is_empty(), "nothing is written before the answer");
    page.set_confirm_source(false);
    page.invoke_source_confirmed();
    assert!(!page.get_confirm_source());
    assert_eq!(carry_out(&ui, &queue, &mut tree), 2);
    assert_eq!((inputs::channel_source(&tree, 6), inputs::channel_source(&tree, 7)), (None, Some(12)));
}

#[test]
fn a_source_chosen_for_a_fader_that_is_up_is_asked_again_when_the_console_moved_meanwhile() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_source_selected(4, place_in_list(&tree, 4, 12));
    assert!(page.get_confirm_source(), "nothing tells where a free physical fader stands");
    assert!(!page.get_confirm_source_text().contains("listen mode"));
    let mut moved = tree.clone();
    moved.children[5].set("channelCueEnable", Value::Bool(true));
    channels::apply(&ui, &moved);
    page.set_confirm_source(false);
    page.invoke_source_confirmed();
    assert!(page.get_confirm_source(), "the answer counts for what was told");
    assert!(
        page.get_confirm_source_text().contains("Something changed"),
        "{}",
        page.get_confirm_source_text()
    );
    assert!(take(&queue).is_empty());
    tree = moved;
    page.set_confirm_source(false);
    page.invoke_source_confirmed();
    assert_eq!(carry_out(&ui, &queue, &mut tree), 2);
    assert_eq!(inputs::channel_source(&tree, 4), Some(12));
}

#[test]
fn the_question_about_a_source_goes_away_with_the_console_it_is_about() {
    let (ui, queue) = window();
    let tree = tree(90);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_source_selected(7, place_in_list(&tree, 7, 12));
    assert!(page.get_confirm_source());
    forget_console(&ui);
    assert!(!page.get_confirm_source());
    channels::apply(&ui, &tree);
    page.invoke_source_confirmed();
    assert!(!page.get_confirm_source() && take(&queue).is_empty(), "the answer was about the former console");
}

#[test]
fn a_source_taken_off_a_channel_is_written_alone_and_asks_nothing() {
    let (ui, queue) = window();
    let mut tree = tree(90);
    channels::apply(&ui, &tree);
    let page = ui.global::<ChannelsPage>();
    page.invoke_source_selected(6, 0);
    assert!(!page.get_confirm_source());
    assert_eq!(carry_out(&ui, &queue, &mut tree), 1);
    assert_eq!(inputs::channel_source(&tree, 6), None);
}
