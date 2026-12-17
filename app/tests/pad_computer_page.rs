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
    assert!(saved.midi_enabled, "choosing something turns the bindings on");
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
        console: None,
        trigger: Trigger { kind: Kind::ControlChange, number: 7, channel: None, value: None },
        action: Action::Shell { program: "ls".into(), args: vec!["-l".into()] },
    };
    let prefs = Preferences { midi_enabled: true, midi_bindings: vec![made], ..Preferences::default() };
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
    assert_eq!(saved.midi_bindings.len(), 1);
    assert_eq!(saved.midi_bindings[0].name, "List", "the name given in the settings is kept");
    assert_eq!(saved.midi_bindings[0].trigger.channel, None, "so is the trigger");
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
