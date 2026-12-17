use std::cell::RefCell;
use std::rc::Rc;

use openstentor_app::pages::channels;
use openstentor_app::pages::{EditFn, Editor};
use openstentor_app::{AppWindow, ArrangePage};
use openstentor_device::arrange::Arrangement;
use openstentor_device::inputs;
use openstentor_protocol::{Change, Node, Value, apply};
use slint::{ComponentHandle, Model};

type Queue = Rc<RefCell<Vec<EditFn>>>;

fn source(id: i32) -> Node {
    let mut s = Node::new("INPUTSOURCE");
    s.set("inputId", Value::Int(id));
    s.set("inputColour", Value::String("ffd43580".into()));
    s.set("inputPower", Value::Int(-1));
    s.set("inputType", Value::Int(-1));
    s
}

fn tree(level: i32) -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = Node::new("PHYSICALINTERFACE");
    for _ in 0..9 {
        let mut fader = Node::new("FADER");
        fader.set("faderMax", Value::Int(127));
        fader.set("faderLevel", Value::Int(level));
        panel.children.push(fader);
    }
    root.children.push(panel);
    for sources in [0, 1, 7, 13, -1, -1, 12, -1, -1, -1] {
        let mut channel = Node::new("CHANNEL");
        channel.set("channelInputSource", Value::Int(sources));
        channel.set("channelOutputMute", Value::Bool(false));
        root.children.push(channel);
    }
    for id in [0, 1, 7, 12, 13] {
        root.children.push(source(id));
    }
    root
}

fn window() -> (AppWindow, Queue) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.set_page(3);
    ui.window().set_size(slint::LogicalSize::new(1400.0, 900.0));
    let queue: Queue = Rc::default();
    let q = queue.clone();
    let editor: Editor = Rc::new(move |edit| q.borrow_mut().push(edit));
    channels::wire(&ui, editor);
    (ui, queue)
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

#[test]
fn applying_writes_one_step_at_a_time_and_never_a_source_twice() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(0);
    page.invoke_fader_pressed(1);
    page.invoke_applied();
    assert!(!page.get_confirm(), "no fader is up");
    let edits = take(&queue);
    assert_eq!(edits.len(), 4, "three steps and the closing one");
    for edit in edits {
        for change in edit(&tree) {
            set(&mut tree, &change);
            assert!(Arrangement::of(&tree).check().is_ok());
        }
    }
    assert_eq!(inputs::channel_source(&tree, 0), Some(1));
    assert_eq!(inputs::channel_source(&tree, 1), Some(0));
}

#[test]
fn a_fader_that_is_up_asks_before_a_source_arrives_on_it() {
    let (ui, queue) = window();
    let tree = tree(90);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(2);
    page.invoke_fader_pressed(3);
    assert!(!page.get_warning().is_empty());
    page.invoke_applied();
    assert!(page.get_confirm());
    assert!(page.get_confirm_text().contains("Fader 3"));
    assert!(take(&queue).is_empty(), "nothing is written before the answer");
    page.invoke_apply_confirmed();
    assert!(!take(&queue).is_empty());
}

#[test]
fn a_refused_step_stops_everything_after_it() {
    let (ui, queue) = window();
    let mut tree = tree(0);
    channels::apply(&ui, &tree);
    let page = ui.global::<ArrangePage>();
    page.invoke_requested();
    page.invoke_fader_pressed(0);
    page.invoke_fader_pressed(1);
    page.invoke_applied();
    let edits = take(&queue);
    let mut written = 0;
    for (i, edit) in edits.into_iter().enumerate() {
        let changes = edit(&tree);
        if i == 1 {
            continue;
        }
        for change in changes {
            set(&mut tree, &change);
            written += 1;
        }
    }
    assert_eq!(written, 1, "the first step was taken, the second was refused, the rest was not written");
    assert_eq!(inputs::channel_source(&tree, 0), None);
    assert_eq!(inputs::channel_source(&tree, 1), Some(1));
}
