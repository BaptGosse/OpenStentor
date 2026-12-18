use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use openstentor_app::pages::app_settings;
use openstentor_app::prefs::Preferences;
use openstentor_app::{AppWindow, PrefsPage, Ui, UnderTest};
use slint::{ComponentHandle, Model};

fn window(path: &std::path::Path) -> (AppWindow, Rc<app_settings::Shared>) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let shared = app_settings::open(path.to_path_buf(), Rc::new(RefCell::new(None)));
    app_settings::wire(&ui, &shared);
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
    assert!(!saved.restore && !saved.board_import && !saved.unused_files && !saved.voice_effects);
    assert!(!saved.auto_backup && saved.start_hidden && saved.physical_level);
    assert_eq!((saved.backups_kept, saved.language.as_str()), (7, "en"));
    assert!(!page.get_auto_backup() && page.get_physical_level() && page.get_language() == 1);
    assert!(ui.get_physical_level(), "the faders of the physical channels can be moved at once");
}

#[test]
fn what_is_not_proven_on_a_console_is_off_until_it_is_switched_on_one_by_one() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path);
    let test = ui.global::<UnderTest>();
    let state =
        || (test.get_restore(), test.get_board_import(), test.get_unused_files(), test.get_voice_effects());
    assert_eq!(state(), (false, false, false, false));
    test.invoke_restore_toggled(true);
    assert_eq!(state(), (true, false, false, false));
    test.invoke_board_import_toggled(true);
    test.invoke_unused_files_toggled(true);
    assert_eq!(state(), (true, true, true, false));
    test.invoke_restore_toggled(false);
    let saved = Preferences::load(&path);
    assert!(!saved.restore && saved.board_import && saved.unused_files && !saved.voice_effects);
    assert_eq!(state(), (false, true, true, false));
    test.invoke_voice_effects_toggled(true);
    assert_eq!(state(), (false, true, true, true));
    let saved = Preferences::load(&path);
    assert!(saved.voice_effects && saved.board_import);
    test.invoke_voice_effects_toggled(false);
    assert!(!Preferences::load(&path).voice_effects);
    assert!(!test.get_clock_display() && !Preferences::load(&path).clock_display);
    test.invoke_clock_display_toggled(true);
    assert!(test.get_clock_display() && Preferences::load(&path).clock_display);
    assert!(!Preferences::load(&path).voice_effects);
    test.invoke_clock_display_toggled(false);
    assert!(!test.get_clock_display() && !Preferences::load(&path).clock_display);
    assert!(!test.get_player_seek() && !test.get_delete_recordings());
    test.invoke_player_seek_toggled(true);
    assert!(test.get_player_seek() && !test.get_delete_recordings());
    assert!(Preferences::load(&path).player_seek && !Preferences::load(&path).delete_recordings);
    test.invoke_delete_recordings_toggled(true);
    assert!(Preferences::load(&path).delete_recordings && Preferences::load(&path).player_seek);
    test.invoke_player_seek_toggled(false);
    test.invoke_delete_recordings_toggled(false);
    let saved = Preferences::load(&path);
    assert!(!saved.player_seek && !saved.delete_recordings);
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
    ui.global::<openstentor_app::SettingsPage>().set_section(17);
    assert!(ElementHandle::find_by_accessible_label(&*ui, "Prepare the report").next().is_some());
}

#[test]
fn the_notifications_are_on_but_the_return_of_the_console_and_each_switch_is_saved() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path);
    let page = ui.global::<PrefsPage>();
    assert!(
        page.get_notify_lost()
            && page.get_notify_full()
            && page.get_notify_ended()
            && page.get_notify_copied()
    );
    assert!(!page.get_notify_back());

    page.invoke_notify_toggled(2, false);
    page.invoke_notify_toggled(4, true);
    let saved = Preferences::load(&path);
    assert!(saved.notify_lost && saved.notify_full && saved.notify_copied);
    assert!(!saved.notify_ended && saved.notify_back);
    assert!(!page.get_notify_ended() && page.get_notify_back());
}

#[test]
fn every_shortcut_is_listed_with_the_command_that_does_the_same() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, _shared) = window(&dir.path().join("preferences.json"));
    let page = ui.global::<PrefsPage>();
    let rows = page.get_shortcuts();
    assert_eq!(rows.row_count(), openstentor_app::shortcuts::Action::all().len());
    assert_eq!(page.get_shortcut_names().row_count(), rows.row_count());
    let first = rows.row_data(0).expect("first");
    assert!(first.command.ends_with("record toggle"), "{}", first.command);
    assert_eq!(first.key, "", "no key is set at first");
    assert!(!page.get_keys_ok(), "nothing is registered before the person asks");
}
