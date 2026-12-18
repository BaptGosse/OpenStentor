use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::backend::Backend;
use openstentor_app::pages::{Editor, pads as page};
use openstentor_app::{AppWindow, PadsPage};
use openstentor_device::SimulatedConsole;
use openstentor_protocol::{Change, Node, Value};
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

fn node(name: &str, props: Vec<(&str, Value)>) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v);
    }
    n
}

fn tree(hold: bool) -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel = Node::new("PHYSICALINTERFACE");
    for _ in 0..8 {
        panel.children.push(node("PADBUTTON", vec![("padButtonPressed", Value::Bool(false))]));
    }
    root.children.push(panel);
    root.children.push(node("GUI", vec![("selectedBank", Value::Int(0))]));
    let mut pads = Node::new("SOUNDPADS");
    pads.children.push(node(
        "PAD",
        vec![
            ("padIdx", Value::Int(0)),
            ("padType", Value::Int(1)),
            ("padName", Value::String("Applause".into())),
            ("padColourIndex", Value::Int(4)),
            ("padFilePath", Value::String("/Application/emmc-data/pads/1/applause.wav".into())),
            ("padEnvStop", Value::Double(1.0)),
            ("padEnvFadeOut", Value::Double(1.0)),
            ("padPlayMode", Value::Int(if hold { 1 } else { 0 })),
            ("padActive", Value::Bool(true)),
            ("padProgress", Value::Double(0.25)),
        ],
    ));
    pads.children.push(node(
        "PAD",
        vec![
            ("padIdx", Value::Int(9)),
            ("padType", Value::Int(2)),
            ("padName", Value::String("Robot".into())),
        ],
    ));
    root.children.push(pads);
    root.children.push(Node::new("PADEFFECTS"));
    root.children.push(node("SYSTEM", vec![("systemSerialNumber", Value::String("XX0".into()))]));
    root
}

fn setup(hold: bool) -> (AppWindow, Console) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    ui.set_page(4);
    let console = SimulatedConsole::new("Test", tree(hold));
    let backend = Backend::connect(console, None, Duration::from_secs(1)).expect("connect");
    let backend: Console = Rc::new(RefCell::new(backend));
    let b = backend.clone();
    let editor: Editor = Rc::new(move |edit| b.borrow_mut().edit(edit).expect("edit"));
    page::wire(&ui, editor);
    refresh(&ui, &backend);
    (ui, backend)
}

fn refresh(ui: &AppWindow, backend: &Console) {
    let b = backend.borrow();
    page::apply(ui, b.tree().expect("tree"));
}

fn element(ui: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| {
            matches!(
                e.accessible_role(),
                Some(
                    AccessibleRole::Button
                        | AccessibleRole::Checkbox
                        | AccessibleRole::RadioButton
                        | AccessibleRole::Switch
                        | AccessibleRole::Slider
                )
            )
        })
        .unwrap_or_else(|| panic!("no control labelled {label}"))
}

fn click(ui: &AppWindow, label: &str) {
    element(ui, label).invoke_accessible_default_action();
}

fn sent(backend: &Console) -> Vec<Change> {
    std::mem::take(&mut backend.borrow_mut().transport_mut().received)
}

fn prop(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

fn key(ui: &AppWindow, key: Key, backend: &Console) {
    let window = ui.window();
    window.dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    window.dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    refresh(ui, backend);
}

fn present(ui: &AppWindow) {
    click(ui, "Presentation");
    assert!(ui.global::<PadsPage>().get_presenting());
    ui.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
}

#[test]
fn the_presentation_plays_a_pad_changes_bank_and_leaves() {
    let (ui, backend) = setup(false);
    let page = ui.global::<PadsPage>();
    assert!(!page.get_presenting());
    present(&ui);
    assert!(sent(&backend).is_empty(), "entering the mode writes nothing");

    click(&ui, "Pad 1");
    assert_eq!(
        sent(&backend),
        vec![
            prop(&[0, 0], "padButtonPressed", Value::Bool(true)),
            prop(&[0, 0], "padButtonPressed", Value::Bool(false)),
        ]
    );

    click(&ui, "Next bank");
    assert_eq!(page.get_bank(), 1);
    assert_eq!(sent(&backend), vec![prop(&[1], "selectedBank", Value::Int(1))]);
    refresh(&ui, &backend);
    assert_eq!(element(&ui, "Pad 2").accessible_description().as_deref(), Some("Robot"));

    key(&ui, Key::PageUp, &backend);
    assert_eq!(page.get_bank(), 0);
    assert_eq!(sent(&backend), vec![prop(&[1], "selectedBank", Value::Int(0))]);
    key(&ui, Key::PageDown, &backend);
    assert_eq!(page.get_bank(), 1);
    assert_eq!(sent(&backend), vec![prop(&[1], "selectedBank", Value::Int(1))]);

    click(&ui, "Leave the presentation");
    assert!(!page.get_presenting());
    click(&ui, "Presentation");
    assert!(page.get_presenting());
    key(&ui, Key::Escape, &backend);
    assert!(!page.get_presenting());
    assert!(sent(&backend).is_empty());
    assert_eq!(page.get_bank(), 1, "leaving keeps the bank that was shown");
    assert_eq!(element(&ui, "Pad 1").accessible_description().as_deref(), Some("Empty"));
    assert_eq!(element(&ui, "Pad 2").accessible_description().as_deref(), Some("Robot"));
}

#[test]
fn the_presentation_keeps_the_numbering_of_the_console_and_turns_with_the_window() {
    let (ui, _backend) = setup(false);
    present(&ui);
    ui.window().set_size(slint::LogicalSize::new(760.0, 1120.0));
    let pos = |n: usize| element(&ui, &format!("Pad {n}")).absolute_position();
    let (p1, p2, p4, p5) = (pos(1), pos(2), pos(4), pos(5));
    assert!((p1.x - p2.x).abs() < 0.5 && p2.y > p1.y, "tall: pad 2 is under pad 1");
    assert!((p4.x - p1.x).abs() < 0.5 && p4.y > p2.y, "tall: pad 4 ends the left column");
    assert!((p5.y - p1.y).abs() < 0.5 && p5.x > p1.x, "tall: pad 5 starts the right column");

    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    let (p1, p2, p4, p5) = (pos(1), pos(2), pos(4), pos(5));
    assert!((p1.y - p2.y).abs() < 0.5 && p2.x > p1.x, "wide: pad 2 is right of pad 1");
    assert!((p4.y - p1.y).abs() < 0.5 && p4.x > p2.x, "wide: pad 4 ends the top row");
    assert!((p5.x - p1.x).abs() < 0.5 && p5.y > p1.y, "wide: pad 5 starts the second row");
}

#[test]
fn the_arrows_move_and_enter_presses_a_pad_held_while_enter_is_down() {
    let (ui, backend) = setup(true);
    present(&ui);
    ui.window().set_size(slint::LogicalSize::new(760.0, 1120.0));
    key(&ui, Key::RightArrow, &backend);
    assert_eq!(element(&ui, "Pad 5").accessible_checked(), Some(true));
    assert_eq!(element(&ui, "Pad 1").accessible_checked(), Some(false));
    key(&ui, Key::LeftArrow, &backend);
    assert_eq!(element(&ui, "Pad 1").accessible_checked(), Some(true));
    key(&ui, Key::UpArrow, &backend);
    assert_eq!(element(&ui, "Pad 1").accessible_checked(), Some(true), "no pad above the first");

    let window = ui.window();
    window.dispatch_event(WindowEvent::KeyPressed { text: Key::Return.into() });
    assert_eq!(sent(&backend), vec![prop(&[0, 0], "padButtonPressed", Value::Bool(true))]);
    window.dispatch_event(WindowEvent::KeyReleased { text: Key::Return.into() });
    assert_eq!(sent(&backend), vec![prop(&[0, 0], "padButtonPressed", Value::Bool(false))]);
    key(&ui, Key::Escape, &backend);
    assert!(!ui.global::<PadsPage>().get_presenting());
}
