use std::cell::Cell;
use std::rc::Rc;

use openstentor_app::pages::{channels, guide};
use openstentor_app::{AppWindow, GuidePage};
use openstentor_protocol::{Node, Value};
use slint::ComponentHandle;

const GUIDE: i32 = 101;

fn source(id: i32) -> Node {
    let mut s = Node::new("INPUTSOURCE");
    s.set("inputId", Value::Int(id));
    s.set("inputColour", Value::String("ffd43580".into()));
    s.set("inputPower", Value::Int(-1));
    s.set("inputType", Value::Int(-1));
    s
}

fn tree(firmware: &str) -> Node {
    let mut root = Node::new("Rodecaster");
    let mut system = Node::new("SYSTEM");
    system.set("systemFirmwareVersion", Value::String(firmware.into()));
    root.children.push(system);
    for sources in [0, 1, 7, 13, -1, -1, 12, -1, -1, -1] {
        let mut channel = Node::new("CHANNEL");
        channel.set("channelInputSource", Value::Int(sources));
        root.children.push(channel);
    }
    for id in [0, 1, 7, 12, 13] {
        root.children.push(source(id));
    }
    root
}

fn first_channel_plays(tree: &mut Node, id: i32) {
    let channel = tree.children.iter_mut().find(|n| n.name == "CHANNEL").expect("a channel");
    channel.set("channelInputSource", Value::Int(id));
}

fn window() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(900.0, 600.0));
    guide::wire(&ui);
    ui
}

#[test]
fn the_guide_opens_on_its_first_step_and_tells_the_preferences() {
    let ui = window();
    let seen = Rc::new(Cell::new(0));
    let counted = seen.clone();
    let page = ui.global::<GuidePage>();
    page.on_seen(move || counted.set(counted.get() + 1));
    page.set_step(4);
    ui.set_page(3);
    page.invoke_begin();
    assert_eq!(ui.get_page(), GUIDE);
    assert_eq!(page.get_step(), 0);
    assert_eq!(seen.get(), 1);
}

#[test]
fn leaving_the_guide_goes_back_to_the_console_page() {
    let ui = window();
    ui.global::<GuidePage>().invoke_begin();
    ui.global::<GuidePage>().invoke_leave();
    assert_eq!(ui.get_page(), 0);
}

#[test]
fn the_second_step_says_whether_the_firmware_is_the_one_the_application_knows() {
    let ui = window();
    let page = ui.global::<GuidePage>();
    for (firmware, state) in [("1.7.7", 1), ("1.0.0", 2), ("99.0.0", 3)] {
        let tree = tree(firmware);
        channels::apply(&ui, &tree);
        ui.set_page(GUIDE);
        guide::apply(&ui, &tree);
        assert_eq!(page.get_firmware_state(), state, "{firmware}");
    }
}

#[test]
fn the_guide_counts_what_changed_on_the_console_since_it_opened() {
    let ui = window();
    let mut console = tree("1.7.7");
    channels::apply(&ui, &console);
    let page = ui.global::<GuidePage>();
    page.invoke_begin();
    guide::apply(&ui, &console);
    assert_eq!(page.get_faders_changed(), 0);
    assert_eq!(page.get_mics_changed(), 0);
    assert_eq!(page.get_phones_changed(), 0);

    first_channel_plays(&mut console, 12);
    channels::apply(&ui, &console);
    guide::apply(&ui, &console);
    assert_eq!(page.get_faders_changed(), 1);
}

#[test]
fn a_link_that_ends_makes_the_guide_forget_the_console() {
    let ui = window();
    let mut console = tree("1.7.7");
    channels::apply(&ui, &console);
    let page = ui.global::<GuidePage>();
    page.invoke_begin();
    first_channel_plays(&mut console, 12);
    channels::apply(&ui, &console);
    guide::apply(&ui, &console);
    assert_eq!(page.get_faders_changed(), 1);
    guide::forget(&ui);
    assert_eq!(page.get_faders_changed(), 0);
}
