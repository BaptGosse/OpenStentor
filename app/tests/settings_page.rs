use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use opencaster_app::pages::{EditFn, Editor, settings};
use opencaster_app::{AppWindow, SettingsPage, gui};
use opencaster_protocol::{Change, Node, Value};
use slint::{ComponentHandle, Model};

fn with(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

fn s(v: &str) -> Value {
    Value::String(v.into())
}

fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(with("PHYSICALINTERFACE", &[("hwScreenBrightness", Value::Int(255))]));
    root.children.push(with(
        "GUI",
        &[
            ("screenBrightness", Value::Int(255)),
            ("screenDimAfterSeconds", Value::Int(300)),
            ("inactiveButtonsBrightness", Value::Int(113)),
        ],
    ));
    root.children
        .push(with("RECORDER", &[("recordState", Value::Int(1)), ("recordTimeMs", Value::Int(65_000))]));
    let mut system = with(
        "SYSTEM",
        &[
            ("systemFirmwareVersion", s("1.7.7")),
            ("systemName", s("Studio desk")),
            ("systemSerialNumber", s("XX0000000")),
        ],
    );
    system.children.push(with("STORAGEVOLUME", &[("storageVolumeState", s("2000000000|500000000|0|1|1"))]));
    root.children.push(system);
    root.children.push(with(
        "NETWORK",
        &[
            ("wifi", Value::Bool(true)),
            ("wifiIpAddress", s("198.51.100.7")),
            ("wifiSSID", s("fake-network")),
            ("wifiPSK", s("fake-wifi-key")),
            ("btConnectedAddress", s("")),
        ],
    ));
    root.children.push(with("AUDIO", &[("audioSampleRate", Value::Double(48000.0))]));
    root.children.push(with("THEME", &[("themeId", Value::Int(0))]));
    root
}

fn click(ui: &AppWindow, label: &str) {
    let element = ElementHandle::find_by_accessible_label(ui, label).next();
    element.unwrap_or_else(|| panic!("no element labelled {label}")).invoke_accessible_default_action();
}

fn slider(ui: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(ui, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Slider))
        .unwrap_or_else(|| panic!("no slider labelled {label}"))
}

fn rows_text(model: slint::ModelRc<opencaster_app::SettingsRow>) -> String {
    model.iter().map(|r| format!("{}={};", r.label, r.value)).collect()
}

fn page_text(page: &SettingsPage) -> String {
    [
        rows_text(page.get_system_rows()),
        rows_text(page.get_build_rows()),
        rows_text(page.get_recording_rows()),
        rows_text(page.get_audio_rows()),
        rows_text(page.get_addresses()),
        page.get_network_state().to_string(),
        page.get_bluetooth_state().to_string(),
        page.get_network_warning().to_string(),
        page.get_volumes().iter().map(|v| format!("{}{}", v.name, v.detail)).collect(),
    ]
    .concat()
}

#[test]
fn settings_page_reads_and_writes_safely() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, dir.path());

    let queued: Rc<RefCell<Vec<EditFn>>> = Rc::default();
    let sink = queued.clone();
    let editor: Editor = Rc::new(move |edit| sink.borrow_mut().push(edit));
    settings::wire(&ui, editor);
    ui.set_page(6);

    let mut tree = console();
    settings::apply(&ui, &tree);
    let page = ui.global::<SettingsPage>();
    assert!(page.get_has_data());
    assert_eq!(page.get_brightness(), 100);
    assert_eq!(page.get_buttons_brightness(), 44);
    assert_eq!(page.get_dim_index(), 3);
    assert_eq!(page.get_theme(), 0);
    assert_eq!(page.get_firmware(), "1.7.7");
    assert!(page.get_recording_active());
    assert_eq!(page.get_volumes().row_count(), 1);
    assert!(page.get_network_connected());
    assert!(rows_text(page.get_system_rows()).contains("Studio desk"));

    let hidden = page_text(&page);
    for secret in ["198.51.100.7", "fake-network", "fake-wifi-key", "XX0000000"] {
        assert!(!hidden.contains(secret), "a secret is visible before reveal");
    }

    click(&ui, "Reveal IP addresses");
    assert!(page.get_reveal_addresses());
    assert_eq!(rows_text(page.get_addresses()), "Wi-Fi=198.51.100.7;");
    settings::apply(&ui, &tree);
    assert_eq!(page.get_addresses().row_count(), 1);
    let revealed = page_text(&page);
    for secret in ["fake-network", "fake-wifi-key", "XX0000000"] {
        assert!(!revealed.contains(secret), "a credential is visible after reveal");
    }
    click(&ui, "Hide IP addresses");
    assert_eq!(page.get_addresses().row_count(), 0);

    click(&ui, "1 min");
    assert_eq!(page.get_dim_index(), 1);
    click(&ui, "Theme 2");
    slider(&ui, "Screen brightness").set_accessible_value("50");
    assert_eq!(page.get_brightness(), 50);
    slider(&ui, "Screen brightness").set_accessible_value("0");
    assert_eq!(page.get_brightness(), 10);
    slider(&ui, "Inactive button brightness").set_accessible_value("100");

    let edits: Vec<EditFn> = queued.borrow_mut().drain(..).collect();
    let mut changes = Vec::new();
    for edit in edits {
        changes.extend(edit(&tree));
    }
    let prop = |path: Vec<usize>, name: &str, value: Value| Change::PropertyChanged {
        path,
        name: name.into(),
        value,
    };
    assert_eq!(
        changes,
        vec![
            prop(vec![1], "screenDimAfterSeconds", Value::Int(60)),
            prop(vec![6], "themeId", Value::Int(1)),
            prop(vec![0], "hwScreenBrightness", Value::Int(128)),
            prop(vec![1], "screenBrightness", Value::Int(128)),
            prop(vec![0], "hwScreenBrightness", Value::Int(26)),
            prop(vec![1], "screenBrightness", Value::Int(26)),
            prop(vec![1], "inactiveButtonsBrightness", Value::Int(255)),
        ]
    );
    for change in &changes {
        let Change::PropertyChanged { name, .. } = change else { unreachable!() };
        assert!(!opencaster_device::is_sensitive(name));
    }
    tree.children[1].set("screenDimAfterSeconds", Value::Int(60));
    settings::apply(&ui, &tree);
    assert_eq!(page.get_dim_index(), 1);
}

#[test]
fn settings_page_handles_an_empty_console() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let editor: Editor = Rc::new(|_| {});
    settings::wire(&ui, editor);
    ui.set_page(6);
    let page = ui.global::<SettingsPage>();
    assert!(!page.get_has_data());
    settings::apply(&ui, &Node::new("Rodecaster"));
    assert!(page.get_has_data());
    assert!(!page.get_brightness_known() && !page.get_network_known());
    assert_eq!(page.get_firmware_status(), "Unknown");
    assert_eq!(page.get_volumes().row_count(), 0);
    assert!(ElementHandle::find_by_accessible_label(&ui, "Theme 1").next().is_none());
}
