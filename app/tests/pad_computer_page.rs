use std::cell::RefCell;
use std::rc::Rc;

use openstentor_app::api::midi::{Action, Binding, Kind, Message, Trigger};
use openstentor_app::api::sounds::{Play, SoundMode};
use openstentor_app::pages::app_settings;
use openstentor_app::prefs::Preferences;
use openstentor_app::{AppWindow, PadInfo, PadsComputer, PadsPage, PrefsPage};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

fn window(path: &std::path::Path, pads: Vec<PadInfo>) -> (AppWindow, Rc<app_settings::Shared>) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let shared = app_settings::open(path.to_path_buf(), Rc::new(RefCell::new(None)));
    app_settings::wire(&ui, &shared);
    ui.global::<PadsPage>().set_pads(ModelRc::new(VecModel::from(pads)));
    (ui, shared)
}

fn trigger_pad(index: i32, custom: bool, note: bool, control: i32, channel: i32) -> PadInfo {
    PadInfo {
        index,
        present: true,
        kind: 4,
        trigger_custom: custom,
        trigger_type: i32::from(note),
        trigger_control: control,
        trigger_channel: channel,
        trigger_on: 127,
        trigger_off: 0,
        trigger_send: 2,
        ..PadInfo::default()
    }
}

#[test]
fn a_command_chosen_on_a_pad_is_a_binding_of_the_settings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) =
        window(&path, vec![trigger_pad(0, false, false, 0, 1), trigger_pad(3, true, true, 40, 2)]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);
    assert_eq!(computer.get_message().as_str(), "Note on 40 on channel 2");
    assert_eq!(computer.get_kind(), 0);

    computer.invoke_kind_selected(3);
    assert_eq!(computer.get_kind(), 3, "the choice stays on the screen while it is not finished");
    assert!(Preferences::load(&path).midi_bindings.is_empty());
    computer.set_program("notify-send".into());
    computer.set_args("Hello world".into());
    computer.invoke_changed();

    let saved = Preferences::load(&path);
    assert_eq!(saved.midi_bindings.len(), 1);
    let binding = &saved.midi_bindings[0];
    assert_eq!(
        binding.action,
        Action::Shell { program: "notify-send".into(), args: vec!["Hello".into(), "world".into()] }
    );
    assert!(binding.trigger.matches(&Message { kind: Kind::NoteOn, channel: 2, number: 40, value: 127 }));
    let rows = ui.global::<PrefsPage>().get_bindings();
    assert_eq!(rows.row_count(), 1);
    assert_eq!(rows.row_data(0).expect("row").action.as_str(), "Run notify-send");

    computer.invoke_kind_selected(0);
    assert!(Preferences::load(&path).midi_bindings.is_empty());
    assert_eq!(ui.global::<PrefsPage>().get_deleted_binding().as_str(), "Run notify-send");
    assert_eq!(computer.get_removed().as_str(), "Removed from this pad: Run notify-send");
    computer.invoke_undo_remove();
    assert_eq!(Preferences::load(&path).midi_bindings, saved.midi_bindings);
    assert_eq!((computer.get_kind(), computer.get_program().as_str()), (3, "notify-send"));
    assert!(computer.get_removed().is_empty() && ui.global::<PrefsPage>().get_deleted_binding().is_empty());
}

#[test]
fn the_bindings_are_only_switched_on_by_the_person() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let older = |number| Binding {
        name: String::new(),
        console: None,
        source: None,
        trigger: Trigger { kind: Kind::NoteOn, number, channel: Some(1), value: None },
        action: Action::Shell { program: "reboot".into(), args: Vec::new() },
    };
    let prefs = Preferences { midi_bindings: vec![older(70), older(71)], ..Preferences::default() };
    prefs.save(&path).expect("save");
    let (ui, _shared) = window(&path, vec![trigger_pad(3, true, true, 40, 2)]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);
    assert!(computer.get_off_note().is_empty(), "the pad has nothing to run");
    computer.invoke_kind_selected(1);
    computer.invoke_sound_chosen("/sounds/horn.wav".into());
    assert!(!Preferences::load(&path).midi_enabled);
    assert!(computer.get_off_note().contains("2 other bindings"), "{}", computer.get_off_note());
    computer.invoke_run_bindings();
    let saved = Preferences::load(&path);
    assert!(saved.midi_enabled && saved.midi_bindings.len() == 3);
    assert!(computer.get_off_note().is_empty() && ui.global::<PrefsPage>().get_midi_enabled());
}

#[test]
fn folders_added_while_a_sound_is_chosen_stay_in_the_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path, vec![trigger_pad(3, true, true, 40, 2)]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);
    computer.invoke_kind_selected(1);
    let added =
        Preferences { library_folders: vec!["/sounds".into()], advanced: true, ..Preferences::load(&path) };
    added.save(&path).expect("save");
    computer.invoke_sound_chosen("/sounds/horn.wav".into());
    let saved = Preferences::load(&path);
    assert_eq!((saved.library_folders, saved.advanced), (added.library_folders, true));
    assert_eq!(saved.midi_bindings.len(), 1);
}

#[test]
fn a_choice_that_is_not_complete_leaves_what_the_pad_does() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path, vec![trigger_pad(3, true, true, 40, 2)]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);
    computer.invoke_kind_selected(1);
    computer.invoke_sound_chosen("/sounds/horn.wav".into());
    let before = Preferences::load(&path).midi_bindings;
    for kind in [3, 4] {
        computer.invoke_kind_selected(kind);
        assert_eq!(computer.get_kind(), kind);
        assert!(!computer.get_missing().is_empty() && !computer.get_custom());
        assert_eq!(computer.get_pending().as_str(), "Until then, this pad still does this: Play horn.wav");
        assert_eq!(Preferences::load(&path).midi_bindings, before);
    }
    ui.global::<PrefsPage>().invoke_binding_deleted(0);
    assert_eq!(computer.get_kind(), 0, "the pad says what it does now, not the choice that was begun");
    ui.global::<PrefsPage>().invoke_binding_undo();
    assert_eq!((computer.get_kind(), computer.get_sound_name().as_str()), (1, "horn.wav"));
    assert!(computer.get_pending().is_empty());
}

#[test]
fn a_command_typed_without_enter_is_kept_for_the_pad_it_was_typed_for() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let pads = vec![trigger_pad(3, true, true, 40, 2), trigger_pad(4, true, true, 41, 2)];
    let (ui, _shared) = window(&path, pads);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);
    computer.invoke_kind_selected(3);
    computer.set_program("notify-send".into());
    computer.set_args(r#"-t 10 "Fader at the top""#.into());
    computer.invoke_typed();
    computer.invoke_refresh(4);
    assert_eq!((computer.get_kind(), computer.get_program().as_str()), (0, ""));
    let saved = Preferences::load(&path).midi_bindings;
    assert_eq!((saved.len(), saved[0].trigger.number), (1, 40));
    let args = vec!["-t".to_string(), "10".into(), "Fader at the top".into()];
    assert_eq!(saved[0].action, Action::Shell { program: "notify-send".into(), args });

    computer.invoke_typing_done();
    computer.invoke_refresh(3);
    computer.invoke_typing_done();
    assert_eq!(computer.get_args().as_str(), r#"-t 10 "Fader at the top""#);
    computer.invoke_changed();
    assert_eq!(Preferences::load(&path).midi_bindings, saved, "passing through the field changes nothing");
}

#[test]
fn an_action_follows_the_message_of_its_pad_or_says_where_it_stayed() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let set = |ui: &AppWindow, pads: Vec<PadInfo>| {
        ui.global::<PadsPage>().set_pads(ModelRc::new(VecModel::from(pads)));
        ui.global::<PadsComputer>().invoke_refresh(3);
    };
    let on_release = PadInfo { trigger_send: 1, ..trigger_pad(3, true, false, 40, 1) };
    let (ui, _shared) = window(&path, vec![on_release]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);
    computer.invoke_kind_selected(1);
    computer.invoke_sound_chosen("/sounds/horn.wav".into());
    assert_eq!(Preferences::load(&path).midi_bindings[0].trigger.value, Some(0));

    set(&ui, vec![trigger_pad(3, true, false, 40, 1)]);
    let trigger = Preferences::load(&path).midi_bindings[0].trigger.clone();
    assert_eq!((trigger.number, trigger.value), (40, Some(127)));
    assert_eq!((computer.get_kind(), computer.get_others().row_count()), (1, 0));

    let other = trigger_pad(4, true, false, 41, 1);
    set(&ui, vec![trigger_pad(3, true, false, 41, 1), other.clone()]);
    assert_eq!(computer.get_kind(), 0, "the other pad would play it too");
    let row = computer.get_others().row_data(0).expect("row");
    assert!(row.text.contains("Play horn.wav") && row.removable, "{}", row.text);
    set(&ui, vec![trigger_pad(3, true, false, 42, 1), other]);
    assert_eq!((computer.get_kind(), computer.get_others().row_count()), (1, 0));
    assert_eq!(Preferences::load(&path).midi_bindings[0].trigger.number, 42);

    let twin = trigger_pad(4, true, false, 42, 1);
    set(&ui, vec![trigger_pad(3, true, false, 42, 1), twin.clone()]);
    set(&ui, vec![trigger_pad(3, true, false, 43, 1), twin]);
    assert_eq!((computer.get_kind(), computer.get_others().row_count()), (0, 1));
    computer.invoke_remove_other(0);
    assert!(Preferences::load(&path).midi_bindings.is_empty());
    assert_eq!(computer.get_others().row_count(), 0);
    computer.invoke_undo_remove();
    assert_eq!(Preferences::load(&path).midi_bindings.len(), 1);
}

#[test]
fn a_sound_chosen_on_a_pad_is_kept_with_its_mode_and_shows_in_the_settings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path, vec![trigger_pad(3, true, true, 40, 2)]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(3);

    computer.invoke_kind_selected(1);
    assert!(Preferences::load(&path).midi_bindings.is_empty(), "no sound is chosen yet");
    assert!(!computer.get_missing().is_empty());
    computer.invoke_sound_chosen("/sounds/horn.wav".into());
    let expected =
        Play { file: "/sounds/horn.wav".into(), output: None, volume: 100, mode: SoundMode::Toggle };
    assert_eq!(Preferences::load(&path).midi_bindings[0].action, Action::Sound(expected.clone()));

    computer.set_mode(2);
    computer.set_volume(40);
    computer.invoke_changed();
    let saved = Preferences::load(&path);
    assert_eq!(saved.midi_bindings.len(), 1, "the same binding is changed, not a second one made");
    assert_eq!(
        saved.midi_bindings[0].action,
        Action::Sound(Play { volume: 40, mode: SoundMode::Hold, ..expected })
    );
    let rows = ui.global::<PrefsPage>().get_bindings();
    assert_eq!(rows.row_data(0).expect("row").action.as_str(), "Play horn.wav");
    assert!(computer.get_note().is_empty(), "this pad sends both the press and the release");
}

#[test]
fn a_binding_made_in_the_settings_is_what_the_pad_shows() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let made = Binding {
        name: "List".into(),
        console: Some("Studio".into()),
        source: None,
        trigger: Trigger { kind: Kind::ControlChange, number: 7, channel: Some(1), value: Some(127) },
        action: Action::Shell { program: "ls".into(), args: vec!["-l".into()] },
    };
    let wide = Binding {
        name: "Every pad".into(),
        console: None,
        source: None,
        trigger: Trigger { kind: Kind::ControlChange, number: 7, channel: None, value: None },
        action: Action::StopSounds,
    };
    let midi_bindings = vec![wide.clone(), made];
    let prefs = Preferences { midi_enabled: true, midi_bindings, ..Preferences::default() };
    prefs.save(&path).expect("save");
    let (ui, _shared) = window(&path, vec![trigger_pad(7, false, false, 0, 1)]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(7);
    assert_eq!(computer.get_message().as_str(), "Controller 7 on channel 1");
    assert_eq!(
        (computer.get_kind(), computer.get_program().as_str(), computer.get_args().as_str()),
        (3, "ls", "-l")
    );

    computer.set_program("pwd".into());
    computer.invoke_changed();
    let saved = Preferences::load(&path);
    assert_eq!(saved.midi_bindings.len(), 2);
    assert_eq!(saved.midi_bindings[1].name, "List", "the name given in the settings is kept");
    assert_eq!(saved.midi_bindings[1].console.as_deref(), Some("Studio"), "so is the console it acts on");

    let row = computer.get_others().row_data(0).expect("the pad says what else it runs");
    assert!(row.text.contains("Stop all sounds") && !row.removable, "{}", row.text);
    computer.invoke_kind_selected(0);
    assert_eq!(Preferences::load(&path).midi_bindings, [wide], "it can serve other pads");
    assert_eq!(computer.get_others().row_count(), 1);
}

#[test]
fn two_pads_that_send_the_same_message_are_told_and_a_free_number_is_offered() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let pads = vec![trigger_pad(1, false, false, 0, 1), trigger_pad(2, true, false, 1, 1)];
    let (ui, _shared) = window(&path, pads);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(1);
    assert_eq!(computer.get_conflict().as_str(), "Pad 3 of bank 1 sends the same message.");
    assert_eq!(computer.get_free_number(), 0);
    computer.invoke_refresh(2);
    assert_eq!(computer.get_conflict().as_str(), "Pad 2 of bank 1 sends the same message.");

    ui.global::<PadsPage>().set_pads(ModelRc::new(VecModel::from(vec![
        trigger_pad(1, false, false, 0, 1),
        trigger_pad(2, true, false, 9, 1),
    ])));
    computer.invoke_refresh(1);
    assert!(computer.get_conflict().is_empty());
    assert_eq!(computer.get_free_number(), -1);
}

#[test]
fn a_pad_that_is_not_a_trigger_pad_changes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let sound = PadInfo { index: 0, present: true, kind: 1, ..PadInfo::default() };
    let (ui, _shared) = window(&path, vec![sound]);
    let computer = ui.global::<PadsComputer>();
    computer.invoke_refresh(0);
    computer.invoke_kind_selected(3);
    computer.set_program("ls".into());
    computer.invoke_changed();
    assert!(Preferences::load(&path).midi_bindings.is_empty());
}
