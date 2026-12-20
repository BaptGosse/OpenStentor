use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::pages::{EditFn, Editor, settings};
use openstentor_app::{AppWindow, SettingsPage, UnderTest, gui};
use openstentor_device::{DemoScene, SimulatedConsole};
use openstentor_protocol::{Change, Node, Value};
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
            ("autoBrightness", Value::Int(0)),
        ],
    ));
    root.children
        .push(with("RECORDER", &[("recordState", Value::Int(2)), ("recordTimeMs", Value::Int(65_000))]));
    let mut system = with(
        "SYSTEM",
        &[
            ("systemFirmwareVersion", s("1.7.7")),
            ("systemName", s("Studio desk")),
            ("systemHapticSetting", Value::Int(1)),
            ("systemDateTimezone", Value::Int(51)),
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
    let element = ElementHandle::find_by_accessible_label(&**ui, label).next();
    element.unwrap_or_else(|| panic!("no element labelled {label}")).invoke_accessible_default_action();
}

fn slider(ui: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Slider))
        .unwrap_or_else(|| panic!("no slider labelled {label}"))
}

fn rows_text(model: slint::ModelRc<openstentor_app::SettingsRow>) -> String {
    model.iter().map(|r| format!("{}={}|{};", r.label, r.value, r.raw)).collect()
}

fn page_text(page: &SettingsPage) -> String {
    [
        rows_text(page.get_screen_rows()),
        rows_text(page.get_behaviour_rows()),
        rows_text(page.get_system_rows()),
        rows_text(page.get_recording_rows()),
        rows_text(page.get_network_rows()),
        rows_text(page.get_calls_rows()),
        rows_text(page.get_firmware_rows()),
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
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));

    let queued: Rc<RefCell<Vec<EditFn>>> = Rc::default();
    let sink = queued.clone();
    let editor: Editor = Rc::new(move |edit| sink.borrow_mut().push(edit));
    settings::wire(&ui, editor);
    ui.set_page(6);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(1));

    let mut tree = console();
    settings::apply(&ui, &tree);
    let page = ui.global::<SettingsPage>();
    assert!(page.get_has_data());
    assert_eq!(page.get_brightness(), 100);
    assert_eq!(page.get_buttons_brightness(), 44);
    assert_eq!(page.get_dim_index(), 3);
    assert!(page.get_auto_known() && !page.get_auto_brightness());
    assert_eq!(page.get_haptics(), 1);
    assert!(page.get_recording_active());
    assert_eq!(page.get_volumes().row_count(), 1);
    let firmware = rows_text(page.get_firmware_rows());
    assert!(firmware.contains("Installed=1.7.7|") && firmware.contains("Up to date"));
    assert_eq!(page.get_updater_app_available(), cfg!(any(target_os = "windows", target_os = "macos")));
    assert!(rows_text(page.get_system_rows()).contains("Studio desk"));
    assert!(
        rows_text(page.get_behaviour_rows())
            .contains("Time zone=Set on the console|Zone 51 of 137, from west to east")
    );

    let hidden = page_text(&page);
    for secret in ["198.51.100.7", "fake-network", "fake-wifi-key", "XX0000000"] {
        assert!(!hidden.contains(secret), "a secret is visible before reveal");
    }
    assert!(rows_text(page.get_network_rows()).contains("Wi-Fi network=Hidden"));

    page.set_section(3);
    click(&ui, "Show the network name and addresses");
    assert!(page.get_reveal_names());
    let revealed = page_text(&page);
    assert!(revealed.contains("198.51.100.7") && revealed.contains("fake-network"));
    for secret in ["fake-wifi-key", "XX0000000"] {
        assert!(!revealed.contains(secret), "a credential is visible after reveal");
    }
    settings::apply(&ui, &tree);
    assert!(page_text(&page).contains("fake-network"));
    click(&ui, "Hide the network name and addresses");
    assert!(!page_text(&page).contains("198.51.100.7"));

    page.set_section(0);
    click(&ui, "1 min");
    assert_eq!(page.get_dim_index(), 2);
    slider(&ui, "Screen brightness").set_accessible_value("50");
    assert_eq!(page.get_brightness(), 50);
    slider(&ui, "Screen brightness").set_accessible_value("0");
    assert_eq!(page.get_brightness(), 3);
    slider(&ui, "Unlit keys brightness").set_accessible_value("100");
    page.set_section(1);
    click(&ui, "Always");
    assert_eq!(page.get_haptics(), 2);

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
            prop(vec![0], "hwScreenBrightness", Value::Int(128)),
            prop(vec![1], "screenBrightness", Value::Int(128)),
            prop(vec![0], "hwScreenBrightness", Value::Int(8)),
            prop(vec![1], "screenBrightness", Value::Int(8)),
            prop(vec![1], "inactiveButtonsBrightness", Value::Int(255)),
            prop(vec![3], "systemHapticSetting", Value::Int(2)),
        ]
    );
    for change in &changes {
        let Change::PropertyChanged { name, .. } = change else { unreachable!() };
        assert!(!openstentor_device::is_sensitive(name));
    }
    tree.children[1].set("screenDimAfterSeconds", Value::Int(60));
    settings::apply(&ui, &tree);
    assert_eq!(page.get_dim_index(), 2);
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
    assert!(!page.get_brightness_known() && !page.get_network_known() && !page.get_haptics_known());
    assert!(rows_text(page.get_firmware_rows()).contains("Installed=Unknown"));
    assert_eq!(page.get_volumes().row_count(), 0);
    assert_eq!(page.get_calls_rows().row_count(), 0);
    assert!(ElementHandle::find_by_accessible_label(&*ui, "Haptic feedback").next().is_none());
}

#[test]
fn search_finds_settings_and_jumps_to_their_section() {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let editor: Editor = Rc::new(|_| {});
    settings::wire(&ui, editor);
    ui.set_page(6);
    let page = ui.global::<SettingsPage>();
    page.invoke_query_changed("night".into());
    let first = page.get_hits().row_data(0).expect("a hit");
    assert_eq!(first.key, "brightness");
    assert_eq!(first.section_index, 0);
    assert!(first.console);
    page.invoke_query_changed("obs".into());
    let obs: Vec<_> = page.get_hits().iter().collect();
    assert!(obs.iter().any(|h| h.key == "websocket" && !h.console && h.section_index == 13));
    page.invoke_query_changed("zzzzz".into());
    assert_eq!(page.get_hits().row_count(), 0);
}

fn listed(ui: &AppWindow, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .any(|e| e.accessible_role() == Some(AccessibleRole::ListItem))
}

fn wired_window(width: f32, height: f32) -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(width, height));
    let editor: Editor = Rc::new(|_| {});
    settings::wire(&ui, editor);
    ui.set_page(6);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(1));
    ui
}

#[test]
fn the_first_result_of_the_search_opens_its_section() {
    let ui = wired_window(1280.0, 3000.0);
    let page = ui.global::<SettingsPage>();
    let field = ElementHandle::find_by_accessible_label(&*ui, "Search settings")
        .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput));
    assert!(field.is_some(), "the search field is the first object of the page");
    page.set_query("night".into());
    page.invoke_query_changed("night".into());
    let first = ElementHandle::find_by_accessible_label(&*ui, "Screen brightness")
        .find(|e| e.accessible_role() == Some(AccessibleRole::ListItem))
        .expect("the first result");
    assert_eq!(first.accessible_item_selected(), Some(true));
    assert_eq!(first.accessible_description().as_deref(), Some("Screen and lights"));
    first.invoke_accessible_default_action();
    assert_eq!(page.get_section(), 0);
    assert_eq!(page.get_highlight(), "brightness");
    assert_eq!(page.get_query(), "");
}

#[test]
fn only_the_group_of_the_open_section_lists_its_sections() {
    let ui = wired_window(1280.0, 3000.0);
    let page = ui.global::<SettingsPage>();
    page.set_section(13);
    assert!(listed(&ui, "Diagnostics") && !listed(&ui, "Firmware"));
    page.set_section(0);
    assert!(listed(&ui, "Firmware") && !listed(&ui, "Diagnostics"));
}

#[test]
fn on_a_narrow_window_the_name_of_the_section_opens_the_list() {
    let ui = wired_window(900.0, 3000.0);
    let page = ui.global::<SettingsPage>();
    page.set_section(13);
    assert!(!listed(&ui, "Diagnostics") && !listed(&ui, "Firmware"));
    click(&ui, "Section: Remote control");
    assert!(listed(&ui, "Diagnostics"));
    click(&ui, "Diagnostics");
    assert_eq!(page.get_section(), 19);
    assert!(!listed(&ui, "Diagnostics"));
}

#[test]
fn the_about_page_says_the_licence_the_independence_and_where_to_ask() {
    let ui = wired_window(1280.0, 3000.0);
    ui.set_page(2);
    for label in ["Read the licence", "Project page", "Report a problem"] {
        assert!(ElementHandle::find_by_accessible_label(&*ui, label).next().is_some(), "{label}");
    }
}

fn demo(scene: DemoScene) -> Node {
    SimulatedConsole::realistic().with_demo_connections(scene).tree.expect("tree")
}

fn wired_page(queued: Option<Rc<RefCell<Vec<EditFn>>>>) -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let editor: Editor = match queued {
        Some(sink) => Rc::new(move |edit| sink.borrow_mut().push(edit)),
        None => Rc::new(|_| {}),
    };
    settings::wire(&ui, editor);
    ui.window().set_size(slint::LogicalSize::new(1280.0, 3000.0));
    ui.set_page(6);
    ui
}

#[test]
fn wireless_microphones_show_their_state_and_hide_their_serials_until_asked() {
    let ui = wired_page(None);
    settings::apply(&ui, &demo(DemoScene::Connected));
    let page = ui.global::<SettingsPage>();
    assert!(page.get_wireless_known());
    let rows = rows_text(page.get_wireless_rows());
    assert!(rows.contains("Wireless 1=Transmitter connected") && rows.contains("Wireless 2="));
    assert!(rows.contains("Battery=80 %") && rows.contains("Battery=12 %") && rows.contains("Mute=Muted"));
    assert!(rows.contains("Recording=Recording") && rows.contains("Serial number=Hidden"));
    assert!(!rows.contains("DEMO-TX") && !rows.contains("wireless 1=") && !rows.contains("wireless 2="));
    let named: Vec<(String, String)> =
        page.get_wireless_rows().iter().map(|r| (r.key.to_string(), r.full.to_string())).collect();
    assert!(named.contains(&("wireless-1-battery".to_string(), "Battery, wireless 1".to_string())));
    assert!(named.contains(&("wireless-2-mute".to_string(), "Mute, wireless 2".to_string())));
    assert!(page.get_wireless_rows().iter().filter(|r| r.group).count() == 2);
    page.set_section(4);
    click(&ui, "Show the serial numbers");
    assert!(page.get_reveal_serials());
    assert!(rows_text(page.get_wireless_rows()).contains("DEMO-TX-0001"));
    click(&ui, "Hide the serial numbers");
    assert!(!rows_text(page.get_wireless_rows()).contains("DEMO-TX"));
    assert!(!page_text(&page).contains("DEMO-TX"));
}

#[test]
fn a_transmitter_that_is_away_or_missing_says_what_to_do() {
    let ui = wired_page(None);
    settings::apply(&ui, &demo(DemoScene::Offline));
    let rows = rows_text(ui.global::<SettingsPage>().get_wireless_rows());
    assert!(rows.contains("Wireless 1=Paired, not connected") && rows.contains("bring it close"));
    assert!(rows.contains("Wireless 2=No transmitter paired") && rows.contains("Pair a transmitter"));
    assert!(!rows.contains("Battery"), "a transmitter that is not connected has no battery to show");
}

#[test]
fn a_console_on_no_network_is_told_what_to_do() {
    let ui = wired_page(None);
    let page = ui.global::<SettingsPage>();
    settings::apply(&ui, &demo(DemoScene::Offline));
    let rows = rows_text(page.get_network_rows());
    assert!(rows.contains("Network=Not connected to any network"));
    assert!(page.get_network_help().contains("Ethernet cable") && page.get_network_help().contains("phone"));
    settings::apply(&ui, &demo(DemoScene::WifiRefused));
    assert!(page.get_network_help().contains("password was refused"));
    settings::apply(&ui, &demo(DemoScene::Connected));
    assert!(page.get_network_help().is_empty());
    assert!(rows_text(page.get_network_rows()).contains("Connected through Ethernet, Wi-Fi"));
}

#[test]
fn each_call_line_is_said_in_plain_words_without_the_other_side() {
    let ui = wired_page(None);
    settings::apply(&ui, &demo(DemoScene::Connected));
    let rows = rows_text(ui.global::<SettingsPage>().get_calls_rows());
    for line in ["Line 1=In a call", "Line 2=Connecting", "Line 3=Call about to end"] {
        assert!(rows.contains(line), "{line}");
    }
    assert!(!rows.contains("demo-user") && !rows.contains("sip.example"));
}

#[test]
fn the_clock_stays_locked_until_it_is_switched_on_under_test() {
    let queued: Rc<RefCell<Vec<EditFn>>> = Rc::default();
    let ui = wired_page(Some(queued.clone()));
    let mut tree = console();
    tree.children[3].set("systemDateTime24h", Value::Bool(false));
    tree.children[3].set("systemDateTimeOnHome", Value::Bool(true));
    settings::apply(&ui, &tree);
    let page = ui.global::<SettingsPage>();
    assert!(page.get_clock_known() && page.get_clock_home_known() && !page.get_clock_24h());
    page.invoke_clock_24h_selected(true);
    page.invoke_clock_home_toggled(false);
    assert!(queued.borrow().is_empty(), "nothing is written while the switch is off");
    ui.global::<UnderTest>().set_clock_display(true);
    page.invoke_clock_24h_selected(true);
    page.invoke_clock_home_toggled(false);
    let edits: Vec<EditFn> = queued.borrow_mut().drain(..).collect();
    let names: Vec<String> = edits
        .into_iter()
        .flat_map(|edit| edit(&tree))
        .map(|change| match change {
            Change::PropertyChanged { name, .. } => name,
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(names, ["systemDateTime24h", "systemDateTimeOnHome"]);
}

#[test]
fn what_the_console_cannot_say_about_its_clock_is_said_instead_of_guessed() {
    let ui = wired_page(None);
    let mut tree = console();
    tree.children[3].set("systemDateTime24h", Value::Bool(true));
    settings::apply(&ui, &tree);
    let rows = rows_text(ui.global::<SettingsPage>().get_behaviour_rows());
    assert!(rows.contains("Date and time=Not sent by the console|;"));
    let note = ui
        .global::<SettingsPage>()
        .get_behaviour_rows()
        .iter()
        .find(|r| r.label == "Date and time")
        .map(|r| r.note.to_string());
    assert_eq!(note.as_deref(), Some("It has no setting that sends them. Read them on the console."));
    assert!(rows.contains("Time zone=Set on the console"));
}
