use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::backend::Backend;
use openstentor_app::pages::{Editor, pads as page};
use openstentor_app::{AppWindow, PadConfirm, PadsPage};
use openstentor_device::SimulatedConsole;
use openstentor_device::pads::{self, Envelope, PadType};
use openstentor_protocol::{Change, Node, Value};
use slint::{ComponentHandle, Model};

type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

fn node(name: &str, props: Vec<(&str, Value)>) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v);
    }
    n
}

fn tree() -> Node {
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

fn setup() -> (AppWindow, Console) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    ui.set_page(4);
    let console = SimulatedConsole::new("Test", tree());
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

#[test]
fn the_pads_and_their_banks_fit_in_the_smallest_window() {
    let (ui, _backend) = setup();
    let settle = || i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(200));
    for advanced in [false, true] {
        ui.global::<openstentor_app::Ui>().invoke_set_advanced(advanced);
        for (width, height) in [(900.0, 600.0), (1280.0, 800.0), (900.0, 600.0)] {
            ui.set_page(0);
            ui.window().set_size(slint::LogicalSize::new(width, height));
            settle();
            ui.set_page(4);
            settle();
            settle();
            let board = ElementHandle::find_by_accessible_label(&*ui, "Pads")
                .find(|e| e.accessible_role() == Some(AccessibleRole::Groupbox))
                .expect("the board");
            let foot = board.absolute_position().y + board.size().height;
            assert!(foot <= height, "{width}x{height}, advanced {advanced}: the board ends at {foot}");
        }
    }
}

fn sent(backend: &Console) -> Vec<Change> {
    std::mem::take(&mut backend.borrow_mut().transport_mut().received)
}

fn prop(path: &[usize], name: &str, value: Value) -> Change {
    Change::PropertyChanged { path: path.to_vec(), name: name.into(), value }
}

#[test]
fn pads_fill_every_slot_of_every_bank() {
    let (ui, _backend) = setup();
    let page = ui.global::<PadsPage>();
    let rows = page.get_pads();
    assert_eq!(rows.row_count(), 64);
    let first = rows.row_data(0).expect("pad 0");
    assert!(first.present && first.active);
    assert_eq!(first.name, "Applause");
    assert_eq!(first.kind, 1);
    assert_eq!(first.colour_index, 4);
    assert_eq!(first.file_name, "applause.wav");
    assert!((first.progress - 0.25).abs() < 1e-6);
    assert!((first.gain + 12.0).abs() < 1e-6);
    assert!(!rows.row_data(1).expect("pad 1").present);
    assert_eq!(rows.row_data(9).expect("pad 9").name, "Robot");
    assert_eq!(page.get_palette().row_count(), 12);
    assert_eq!(page.get_bank(), 0);
}

#[test]
fn grid_is_numbered_column_by_column() {
    let (ui, _backend) = setup();
    let slots: Vec<i32> = ui.global::<PadsPage>().get_grid_slots().iter().collect();
    assert_eq!(slots, vec![0, 4, 1, 5, 2, 6, 3, 7]);
    let pos = |n: usize| element(&ui, &format!("Pad {n}")).absolute_position();
    let (p1, p2, p4, p5, p8) = (pos(1), pos(2), pos(4), pos(5), pos(8));
    assert!((p1.x - p2.x).abs() < 0.5 && p2.y > p1.y, "pad 2 is under pad 1");
    assert!(p4.y > p2.y && (p4.x - p1.x).abs() < 0.5, "pad 4 ends the left column");
    assert!((p5.y - p1.y).abs() < 0.5 && p5.x > p1.x, "pad 5 starts the right column");
    assert!((p8.y - p4.y).abs() < 0.5 && (p8.x - p5.x).abs() < 0.5);
}

#[test]
fn banks_follow_and_drive_the_console() {
    let (ui, backend) = setup();
    let page = ui.global::<PadsPage>();
    click(&ui, "Bank 2");
    assert_eq!(page.get_bank(), 1);
    assert_eq!(sent(&backend), vec![prop(&[1], "selectedBank", Value::Int(1))]);
    refresh(&ui, &backend);
    assert_eq!(page.get_bank(), 1);
    click(&ui, "Pad 2");
    assert_eq!(page.get_selected_slot(), 1);
    assert_eq!(element(&ui, "Pad 2").accessible_description().as_deref(), Some("Robot"));

    backend.borrow_mut().transport_mut().change(prop(&[1], "selectedBank", Value::Int(5)));
    assert!(backend.borrow_mut().pump(Duration::from_millis(5)).expect("pump"));
    refresh(&ui, &backend);
    assert_eq!(page.get_bank(), 5);
}

#[test]
fn a_sound_pad_is_played_and_edited() {
    let (ui, backend) = setup();
    click(&ui, "Pad 1");
    assert_eq!(
        sent(&backend),
        vec![
            prop(&[0, 0], "padButtonPressed", Value::Bool(true)),
            prop(&[0, 0], "padButtonPressed", Value::Bool(false)),
        ],
        "pressing a pad plays it and selects it"
    );
    assert_eq!(ui.global::<PadsPage>().get_selected_slot(), 0);
    let pad = [2, 0];
    click(&ui, "Pad colour");
    click(&ui, "Amber");
    click(&ui, "Hold");
    click(&ui, "Loop");
    click(&ui, "Replay");
    element(&ui, "Gain").set_accessible_value("-6");
    ui.global::<PadsPage>().invoke_commit_position(0, 1, "40 %".into(), 0.0);
    assert_eq!(
        sent(&backend),
        vec![
            prop(&pad, "padColourIndex", Value::Int(2)),
            prop(&pad, "padPlayMode", Value::Int(1)),
            prop(&pad, "padLoop", Value::Bool(true)),
            prop(&pad, "padReplay", Value::Bool(true)),
            prop(&pad, "padGain", Value::Double(-6.0)),
            prop(&pad, "padEnvFadeIn", Value::Double(0.4)),
        ]
    );
    refresh(&ui, &backend);
    let row = ui.global::<PadsPage>().get_pads().row_data(0).expect("pad 0");
    assert!(row.looped && row.replay && row.play_mode == 1 && row.colour_index == 2);

    let page = ui.global::<PadsPage>();
    page.invoke_rename(0, "  Intro ".into());
    page.invoke_set_trigger(0, 5, 20);
    page.invoke_set_trigger(0, 3, 1);
    page.invoke_set_envelope(0, 3, 0.1);
    assert_eq!(
        sent(&backend),
        vec![
            prop(&pad, "padName", Value::String("Intro".into())),
            prop(&pad, "padTriggerChannel", Value::Int(16)),
            prop(&pad, "padTriggerCustom", Value::Bool(true)),
        ]
    );
}

#[test]
fn an_empty_pad_becomes_a_typed_pad_at_once_and_a_typed_one_asks_first() {
    let (ui, backend) = setup();
    let page = ui.global::<PadsPage>();
    click(&ui, "Pad 3");
    assert!(sent(&backend).is_empty(), "an empty pad is not played");
    click(&ui, "Sound pad");
    let writes = sent(&backend);
    assert_eq!(writes[0], Change::ChildAdded { path: vec![2], index: 2, node: Node::new("PAD") });
    assert!(writes.contains(&prop(&[2, 2], "padName", Value::String("Sound 3".into()))));
    refresh(&ui, &backend);
    let row = page.get_pads().row_data(2).expect("pad 2");
    assert!(row.present && row.kind == 1);

    click(&ui, "Effects pad");
    assert_eq!(page.get_confirm(), PadConfirm::ChangeType);
    assert!(page.get_confirm_loss().contains("loses"), "{}", page.get_confirm_loss());
    assert!(sent(&backend).is_empty());
    click(&ui, "Keep type");
    assert_eq!(page.get_confirm(), PadConfirm::None);
    assert!(sent(&backend).is_empty());
    click(&ui, "Effects pad");
    click(&ui, "Change the type now");
    assert_eq!(sent(&backend)[0], Change::ChildRemoved { path: vec![2], index: 2 });
    assert_eq!(page.get_undo_label(), "Undo type change");
    refresh(&ui, &backend);
    assert_eq!(page.get_pads().row_data(2).expect("pad 2").kind, 2);
    assert!(page.get_options().row_count() > 5, "an effects pad lists its settings");

    click(&ui, "Clear pad");
    assert_eq!(page.get_confirm(), PadConfirm::Clear);
    click(&ui, "Keep pad");
    assert_eq!(page.get_confirm(), PadConfirm::None);
    assert!(sent(&backend).is_empty());
}

#[test]
fn the_keys_select_a_pad_and_enter_plays_it() {
    let (ui, backend) = setup();
    let page = ui.global::<PadsPage>();
    click(&ui, "Pad 4");
    assert!(sent(&backend).is_empty());
    ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: "3".into() });
    ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: "3".into() });
    assert_eq!(page.get_selected_slot(), 2);
    ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: "1".into() });
    ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: "1".into() });
    ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: "\n".into() });
    ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: "\n".into() });
    assert_eq!(page.get_selected_slot(), 0);
    assert_eq!(sent(&backend).len(), 2, "Enter pressed and released pad 1");
}

#[test]
fn bank_overviews_show_how_many_pads_each_bank_uses() {
    let (ui, _backend) = setup();
    let banks = ui.global::<PadsPage>().get_bank_overviews();
    assert_eq!(banks.row_count(), 8);
    assert_eq!(banks.row_data(0).expect("bank 1").used, 1);
    assert_eq!(banks.row_data(1).expect("bank 2").used, 1);
    assert_eq!(banks.row_data(2).expect("bank 3").used, 0);
}

#[test]
fn untyped_pads_are_replaced_and_typed_pads_kept() {
    let mut t = tree();
    t.children[2].children.push(node("PAD", vec![("padIdx", Value::Int(5))]));
    let writes = page::create_writes(&t, 5, 3);
    assert_eq!(writes[0], Change::ChildRemoved { path: vec![2], index: 2 });
    assert!(page::create_writes(&t, 0, 1).is_empty());
    assert!(page::create_writes(&t, 6, 0).is_empty());
    assert!(page::create_writes(&t, 64, 1).is_empty());
}

#[test]
fn a_pad_that_changes_type_keeps_its_name_and_its_colour() {
    let t = tree();
    for (index, kind) in [(0, PadType::Effect), (9, PadType::Trigger)] {
        let before = pads::find_pad(&t, index).expect("pad");
        let mut after = Some(t.clone());
        for change in page::change_type_writes(&t, index, kind.raw()) {
            openstentor_protocol::apply(&mut after, &change);
        }
        let pad = pads::find_pad(&after.expect("tree"), index).expect("pad");
        assert_eq!((pad.kind, pad.name, pad.colour), (kind, before.name, before.colour));
    }
}

#[test]
fn envelope_points_stay_in_order() {
    let e = Envelope { start: 0.1, fade_in: 0.2, fade_out: 0.8, stop: 0.9 };
    assert_eq!(page::envelope_with(e, 0, 0.5).map(|e| e.start), Some(0.2));
    assert_eq!(page::envelope_with(e, 1, 0.95).map(|e| e.fade_in), Some(0.8));
    assert_eq!(page::envelope_with(e, 2, 0.0).map(|e| e.fade_out), Some(0.2));
    assert_eq!(page::envelope_with(e, 3, 2.0).map(|e| e.stop), Some(1.0));
    assert_eq!(page::envelope_with(e, 3, 0.5).map(|e| e.stop), Some(0.8));
    assert_eq!(page::envelope_with(e, 4, 0.5), None);
    assert_eq!(page::envelope_with(e, 1, f64::NAN), None);
}
