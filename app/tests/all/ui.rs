use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{ElementHandle, mock_elapsed_time};
use openstentor_app::backend::Backend;
use openstentor_app::mixer::{self, Kind};
use openstentor_app::worker::{Link, Update};
use openstentor_app::{AppWindow, ShowsPage, Soundboard, Status, bridge, gui};
use openstentor_device::SimulatedConsole;
use openstentor_protocol::{Change, Value};
use slint::{ComponentHandle, Model};

fn click(ui: &AppWindow, label: &str) {
    let element = ElementHandle::find_by_accessible_label(&**ui, label).next();
    element.unwrap_or_else(|| panic!("no element labelled {label}")).invoke_accessible_default_action();
}

fn decibels(position: f64) -> String {
    use openstentor_device::level::{FLOOR_DB, position_to_db};
    format!("{:.1}", position_to_db(position).max(FLOOR_DB) as f32)
}

#[test]
fn simulated_console_drives_the_window() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let shows_dir = dir.path().to_path_buf();
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, &shows_dir);
    assert_eq!(ui.get_status(), Status::Searching);
    assert!(ui.get_kernel_parameter().contains("0x19f7:0x0094"));
    assert_eq!(ui.global::<ShowsPage>().get_total(), 0);

    let console = SimulatedConsole::sample();
    let backend = Backend::connect(console, Some("1.7.7".into()), Duration::from_secs(1)).expect("connect");
    let backend = Rc::new(RefCell::new(backend));
    bridge::apply(&ui, Update::Link { link: Link::Demo, detail: String::new() }, &shows_dir);
    bridge::apply(&ui, Update::State(backend.borrow().state()), &shows_dir);
    assert_eq!(ui.get_status(), Status::Demo);
    assert_eq!(ui.get_show_name(), "Studio");
    assert_eq!(ui.get_firmware(), "1.7.7");

    let physical = ui.get_physical_strips();
    assert_eq!(physical.row_count(), 6);
    let virtual_strips = ui.get_virtual_strips();
    assert_eq!(virtual_strips.row_count(), 3);
    assert!(physical.row_data(1).expect("strip").muted);
    let fader = ElementHandle::find_by_accessible_label(&*ui, "Fader V3").next().expect("fader V3");
    assert_eq!(fader.accessible_value().as_deref(), Some(decibels(64.0 / 127.0).as_str()));
    assert_eq!(fader.accessible_value_minimum(), Some(-90.0));
    assert_eq!(fader.accessible_value_maximum(), Some(6.0));

    backend.borrow_mut().transport_mut().change(Change::PropertyChanged {
        path: vec![0, 8],
        name: "faderLevel".into(),
        value: Value::Int(127),
    });
    assert!(backend.borrow_mut().pump(Duration::from_millis(5)).expect("pump"));
    bridge::apply(&ui, Update::State(backend.borrow().state()), &shows_dir);
    let level = virtual_strips.row_data(2).expect("strip").level;
    assert!((level - 1.0).abs() < f32::EPSILON, "rows are updated in place");
    assert_eq!(fader.accessible_value().as_deref(), Some(decibels(1.0).as_str()));

    let weak = ui.as_weak();
    let dir_for_save = shows_dir.clone();
    let backend_for_save = backend.clone();
    ui.global::<ShowsPage>().on_save(move || {
        let result = backend_for_save.borrow().export(&dir_for_save, false);
        if let Some(ui) = weak.upgrade() {
            bridge::apply(&ui, Update::Saved(result), &dir_for_save);
        }
    });

    click(&ui, "Shows");
    assert_eq!(ui.get_page(), 1);
    click(&ui, "Save show");
    let shows = ui.global::<ShowsPage>().get_shows();
    assert_eq!(shows.row_count(), 1);
    let entry = shows.row_data(0).expect("show");
    assert_eq!(entry.name, "Studio");
    assert!(entry.redacted);
    assert!(ui.get_message().starts_with("Studio saved"));

    click(&ui, "About");
    assert_eq!(ui.get_page(), 2);
    assert_eq!(ui.get_version(), env!("CARGO_PKG_VERSION"));

    click(&ui, "Console");
    assert_eq!(ui.get_page(), 0);
}

#[test]
fn protection_screen_shows_the_kernel_parameter() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, dir.path());
    bridge::apply(&ui, Update::Link { link: Link::ProtectionNeeded, detail: String::new() }, dir.path());
    assert_eq!(ui.get_status(), Status::ProtectionNeeded);
    assert_eq!(ui.get_kernel_parameter().matches("0x19f7:").count(), 4, "what the kernel takes");
    let command = ui.get_kernel_command();
    assert!(command.is_empty() || command.contains("usbhid.quirks="), "{command}");
}

#[test]
fn strips_drive_the_console() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let shows_dir = dir.path().to_path_buf();
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, &shows_dir);
    let console = SimulatedConsole::sample();
    let backend = Backend::connect(console, None, Duration::from_secs(1)).expect("connect");
    let backend = Rc::new(RefCell::new(backend));
    bridge::apply(&ui, Update::Link { link: Link::Demo, detail: String::new() }, &shows_dir);
    bridge::apply(&ui, Update::State(backend.borrow().state()), &shows_dir);

    let (weak, b, d) = (ui.as_weak(), backend.clone(), shows_dir.clone());
    ui.on_mute_toggled(move |strip| {
        b.borrow_mut().toggle_mute(strip as usize).expect("mute");
        if let Some(ui) = weak.upgrade() {
            bridge::apply(&ui, Update::State(b.borrow().state()), &d);
        }
    });
    let (weak, b, d) = (ui.as_weak(), backend.clone(), shows_dir.clone());
    ui.on_level_changed(move |strip, level| {
        b.borrow_mut().set_level(strip as usize, level).expect("level");
        if let Some(ui) = weak.upgrade() {
            bridge::apply(&ui, Update::State(b.borrow().state()), &d);
        }
    });

    click(&ui, "Mute 1");
    assert!(ui.get_physical_strips().row_data(0).expect("strip").muted);
    click(&ui, "Mute 1");
    assert!(!ui.get_physical_strips().row_data(0).expect("strip").muted);

    let v1 = ElementHandle::find_by_accessible_label(&*ui, "Fader V1").next().expect("fader V1");
    v1.set_accessible_value(decibels(0.25));
    let level = ui.get_virtual_strips().row_data(0).expect("strip").level;
    assert!((level - 32.0 / 127.0).abs() < 1e-6, "level {level}");

    let console = &mut *backend.borrow_mut();
    let received = &console.transport_mut().received;
    assert_eq!(received.len(), 3);
    assert_eq!(
        received[2],
        Change::PropertyChanged { path: vec![0, 6], name: "faderLevel".into(), value: Value::Int(32) }
    );
}

#[test]
fn connection_states_explain_what_to_do() {
    use openstentor_app::connection::ConnectionInfo;
    use openstentor_app::{Connection, Pages, Ui};

    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, dir.path());
    ui.set_page(ui.global::<Pages>().get_mixes());
    let info = ConnectionInfo {
        link: Link::NoAccess,
        reason: None,
        console: None,
        remedy: Some(openstentor_device::remedy::no_access()),
        attempt: 1,
        retry_in: Some(Duration::from_secs(3)),
        protection: None,
        dropped_commands: 0,
    };
    bridge::apply(&ui, Update::Link { link: Link::NoAccess, detail: String::new() }, dir.path());
    bridge::apply(&ui, Update::Connection(info.clone()), dir.path());
    assert_eq!(ui.get_status(), Status::NoAccess);
    assert!(!ui.global::<Ui>().get_live());
    let help = ui.global::<Connection>();
    assert_eq!(help.get_steps().row_count(), 3);
    let first = help.get_steps().row_data(0).expect("step");
    if cfg!(target_os = "linux") {
        assert!(first.command.contains("udev"));
    } else {
        assert!(first.command.is_empty() && !first.text.is_empty());
    }
    click(&ui, "What to do");
    assert_eq!(ui.get_page(), 0);
    let copy = ElementHandle::find_by_accessible_label(&*ui, "Copy the command").next().is_some();
    assert_eq!(copy, cfg!(target_os = "linux"), "a command to copy only where the remedy is a command");

    let back = ConnectionInfo { link: Link::Connected, remedy: None, dropped_commands: 2, ..info };
    bridge::apply(&ui, Update::Connection(back), dir.path());
    assert!(ui.global::<Ui>().get_toast_text().starts_with("2 changes"));
}

#[test]
fn the_interface_mode_is_kept() {
    use openstentor_app::Ui;
    use openstentor_app::prefs::{FILE, Preferences};

    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join(FILE);
    Preferences { language: "fr".into(), ..Preferences::default() }.save(&path).expect("save");
    let ui = AppWindow::new().expect("window");
    gui::wire_preferences(&ui, path.clone(), false);
    assert!(!ui.global::<Ui>().get_advanced());
    ui.global::<Ui>().invoke_set_advanced(true);
    let saved = Preferences::load(&path);
    assert!(saved.advanced && saved.language == "fr");
}

#[test]
fn a_page_is_only_offered_when_the_mixer_has_it() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().expect("temp dir");
    let ui = AppWindow::new().expect("window");
    gui::prepare(&ui, dir.path());
    let offered = |label: &str| ElementHandle::find_by_accessible_label(&*ui, label).next().is_some();
    let turn = || {
        for _ in 0..3 {
            mock_elapsed_time(Duration::from_millis(1));
        }
    };
    let all = ["Console", "Channels", "Pads", "Mixes", "Recordings", "Shows", "Computer", "Broadcast"];
    for kind in [Kind::Vacant, Kind::ProII, Kind::Duo] {
        mixer::show(&ui, kind);
        turn();
        for label in all {
            assert!(offered(label), "{kind:?} {label}");
        }
    }

    for page in [7, 8, 101] {
        mixer::show(&ui, Kind::ProII);
        ui.set_page(page);
        turn();
        assert_eq!(ui.get_page(), page);
        mixer::show(&ui, Kind::Goxlr);
        turn();
        assert_eq!(ui.get_page(), 0, "page {page}");
    }
    assert!(!offered("Recordings") && !offered("Computer"));
    assert!(offered("Console") && offered("Pads") && offered("Shows") && offered("Broadcast"));

    mixer::show(&ui, Kind::GoxlrMini);
    ui.set_page(4);
    turn();
    assert!(!offered("On the console"));
    assert!(ui.global::<Soundboard>().get_open());
    assert_eq!(ui.get_page(), 4);
}
