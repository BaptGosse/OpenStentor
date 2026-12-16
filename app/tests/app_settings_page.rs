use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use opencaster_app::pages::app_settings;
use opencaster_app::prefs::Preferences;
use opencaster_app::{AppWindow, PrefsPage, Ui};
use slint::{ComponentHandle, Model};

fn window(path: &std::path::Path) -> (AppWindow, Rc<app_settings::Shared>) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let shared = app_settings::wire(&ui, path.to_path_buf(), Rc::new(RefCell::new(None)), Rc::new(|_| {}));
    ui.set_page(6);
    (ui, shared)
}

#[test]
fn preferences_are_saved_at_each_change() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path);
    let page = ui.global::<PrefsPage>();
    assert!(page.get_auto_backup());
    assert!(!page.get_ws_enabled() && !page.get_osc_enabled() && !page.get_physical_level());

    page.invoke_auto_backup_toggled(false);
    page.invoke_backups_kept_changed(7);
    page.invoke_hidden_toggled(true);
    page.invoke_physical_level_toggled(true);
    page.invoke_language_selected(1);
    let saved = Preferences::load(&path);
    assert!(!saved.auto_backup && saved.start_hidden && saved.physical_level);
    assert_eq!((saved.backups_kept, saved.language.as_str()), (7, "en"));
    assert!(!page.get_auto_backup() && page.get_physical_level() && page.get_language() == 1);
}

#[test]
fn bridge_settings_are_checked_before_they_are_kept() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path);
    let page = ui.global::<PrefsPage>();

    page.invoke_listen_applied("not an address".into());
    assert_eq!(Preferences::load(&path).bridge_listen, "127.0.0.1");
    assert!(ui.global::<Ui>().get_toast_text().contains("not an IP address"));
    page.invoke_listen_applied("0.0.0.0".into());
    assert!(page.get_listen_exposed());

    page.invoke_origin_added("dock.example.com".into());
    assert!(Preferences::load(&path).websocket_origins.is_empty());
    page.invoke_origin_added("https://dock.example.com/".into());
    page.invoke_origin_added("https://dock.example.com".into());
    assert_eq!(Preferences::load(&path).websocket_origins, vec!["https://dock.example.com".to_string()]);
    assert_eq!(page.get_origins().row_count(), 1);
    page.invoke_origin_removed(0);
    assert!(Preferences::load(&path).websocket_origins.is_empty());

    page.invoke_ws_port_changed(9300);
    page.invoke_osc_port_changed(9301);
    let saved = Preferences::load(&path);
    assert_eq!((saved.websocket_port, saved.osc_port), (9300, 9301));
}

#[test]
fn a_midi_binding_is_created_edited_deleted_and_restored() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path);
    let page = ui.global::<PrefsPage>();

    page.invoke_binding_new();
    assert!(page.get_editing() && page.get_editing_new());
    page.set_e_name("Mute the mic".into());
    page.set_e_number(36);
    page.set_e_channel(10);
    page.set_e_action(0);
    page.set_e_p1(2);
    page.invoke_binding_saved();
    assert!(!page.get_editing());
    let saved = Preferences::load(&path);
    assert_eq!(saved.midi_bindings.len(), 1);
    assert_eq!(saved.midi_bindings[0].trigger.channel, Some(10));
    assert_eq!(page.get_bindings().row_data(0).expect("row").action, "Mute channel 2");

    page.invoke_binding_edit(0);
    assert!(!page.get_editing_new());
    assert_eq!(page.get_e_p1(), 2);
    page.set_e_action(13);
    page.set_e_program(" ".into());
    page.invoke_binding_saved();
    assert!(page.get_editing());
    assert!(page.get_e_error().contains("program"));
    page.set_e_program("notify-send".into());
    page.set_e_args("Hello world".into());
    page.invoke_binding_saved();
    assert_eq!(page.get_bindings().row_data(0).expect("row").action, "Run notify-send");

    page.invoke_binding_deleted(0);
    assert_eq!(Preferences::load(&path).midi_bindings.len(), 0);
    assert_eq!(page.get_deleted_binding(), "Mute the mic");
    page.invoke_binding_undo();
    assert_eq!(Preferences::load(&path).midi_bindings.len(), 1);
}

#[test]
fn the_page_shows_what_each_control_does() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, shared) = window(&path);
    let page = ui.global::<PrefsPage>();
    assert!(!shared.keeps_running());
    assert_eq!(page.get_folders().row_count(), 5);
    assert!(!page.get_version().is_empty());
    assert!(page.get_protection_state().contains("once a console is connected"));
    ui.global::<opencaster_app::SettingsPage>().set_section(13);
    assert!(ElementHandle::find_by_accessible_label(&ui, "Prepare the report").next().is_some());
}
