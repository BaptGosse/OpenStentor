use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use jiff::tz::TimeZone;
use openstentor_app::backend::Backend;
use openstentor_app::pages::{EditFn, Editor, recordings as page};
use openstentor_app::{AppWindow, RecordingsPage};
use openstentor_device::SimulatedConsole;
use openstentor_device::recordings;
use openstentor_protocol::{Change, Node, Value};
use slint::{ComponentHandle, Model};

type Console = Rc<RefCell<Backend<SimulatedConsole>>>;

fn window() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    ui.set_page(7);
    ui
}

fn connected() -> (AppWindow, Console) {
    let ui = window();
    let backend =
        Backend::connect(SimulatedConsole::realistic(), None, Duration::from_secs(1)).expect("connect");
    let backend: Console = Rc::new(RefCell::new(backend));
    let b = backend.clone();
    let editor: Editor = Rc::new(move |edit| b.borrow_mut().edit(edit).expect("edit"));
    page::wire(&ui, editor);
    refresh(&ui, &backend);
    (ui, backend)
}

fn refresh(ui: &AppWindow, backend: &Console) {
    while backend.borrow_mut().pump(Duration::from_millis(5)).expect("pump") {}
    page::apply_in(ui, backend.borrow().tree().expect("tree"), &TimeZone::UTC);
}

fn control(ui: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("no button labelled {label}"))
}

fn enabled(ui: &AppWindow, label: &str) -> bool {
    control(ui, label).accessible_enabled() == Some(true)
}

fn shows_text(ui: &AppWindow, text: &str) -> bool {
    ElementHandle::find_by_accessible_label(&**ui, text).next().is_some()
}

fn with(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

/// A console without SD card, as read before one was inserted.
fn no_card() -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(with("RECBUTTON", &[("recButtonPressed", Value::Int(0))]));
    root.children.push(with(
        "RECORDER",
        &[
            ("recordState", Value::Int(3)),
            ("recordTimeMs", Value::Int(0)),
            ("requestRecordState", Value::Int(255)),
            ("requestDropMarker", Value::Int(0)),
            ("recordBytesPerSecond", Value::Int(384_000)),
        ],
    ));
    let mut system = Node::new("SYSTEM");
    for (state, destination) in
        [("0|0|0|0|0", true), ("0|0|0|0|0", false), ("5277638656|5241630720|0|1|1", false)]
    {
        system.children.push(with(
            "STORAGEVOLUME",
            &[
                ("storageVolumeState", Value::String(state.into())),
                ("storageVolumeRecDestination", Value::Bool(destination)),
            ],
        ));
    }
    root.children.push(system);
    root.children.push(with(
        "RECORDINGS",
        &[("recordingTotalCount", Value::Int(0)), ("recordingTotalDuration", Value::Int(0))],
    ));
    root
}

#[test]
fn the_table_lists_the_recordings() {
    let (ui, _backend) = connected();
    let page = ui.global::<RecordingsPage>();
    assert!(page.get_has_data());
    let rows = page.get_recordings();
    assert_eq!(rows.row_count(), 3);
    let first = rows.row_data(0).expect("row");
    assert_eq!(first.name, "Recording 1");
    assert_eq!(first.duration, "00:07");
    assert_eq!(first.folder, "1 - 27 Oct 2026");
    assert_eq!(first.date, "27 Oct 2026, 20:55");
    assert_eq!(rows.row_data(2).expect("row").duration, "52:01");
    assert_eq!(page.get_totals(), "3 recordings, 1:22:52");
    assert!(shows_text(&ui, "Recording 3"));

    let volumes = page.get_volumes();
    assert_eq!(volumes.row_count(), 3);
    let sd = volumes.row_data(0).expect("sd");
    assert!(sd.present && sd.destination);
    assert_eq!(sd.name, "SD card");
    assert!(!volumes.row_data(1).expect("usb").present);
    assert_eq!(page.get_destination(), "SD card");
    assert_eq!(page.get_remaining(), "92 h 42 min left");
    assert!(page.get_room_text().starts_with("SD card, ") && page.get_room_text().contains(" free of "));
    assert!(page.get_room_used() > 0.0 && page.get_room_used() < 1.0);
    assert!(shows_text(&ui, page.get_room_text().as_str()));
    assert!(shows_text(&ui, "Ready"), "the title of the page is the state of the recorder");
}

#[test]
fn marker_is_disabled_while_idle() {
    let (ui, backend) = connected();
    let page = ui.global::<RecordingsPage>();
    assert!(!page.get_recording());
    assert_eq!(page.get_elapsed(), "00:00");
    assert!(!enabled(&ui, "Marker"));
    control(&ui, "Marker").invoke_accessible_default_action();
    assert!(backend.borrow_mut().transport_mut().received.is_empty());
}

/// The seconds of a time shown as `01:05` or `1:23:57`.
fn seconds(shown: &str) -> i32 {
    shown.split(':').fold(0, |sum, part| sum * 60 + part.parse::<i32>().expect("a number"))
}

#[test]
fn the_record_button_drives_the_console() {
    let (ui, backend) = connected();
    let page = ui.global::<RecordingsPage>();
    assert!(enabled(&ui, "Start recording"));
    control(&ui, "Start recording").invoke_accessible_default_action();
    let sent = std::mem::take(&mut backend.borrow_mut().transport_mut().received);
    let request =
        Change::PropertyChanged { path: vec![3], name: "requestRecordState".into(), value: Value::Int(2) };
    assert_eq!(sent, vec![request]);

    refresh(&ui, &backend);
    assert!(page.get_recording() && ui.get_recording());
    assert_eq!(page.get_state_text(), "Recording");
    assert!(enabled(&ui, "Marker"));
    backend.borrow_mut().transport_mut().age_recording(Duration::from_secs(65));
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while page.get_elapsed_seconds() < 65 && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
        refresh(&ui, &backend);
    }
    let shown = page.get_elapsed_seconds();
    assert!((65..80).contains(&shown), "the bars around the record key count these: {shown}");
    assert_eq!(seconds(&page.get_elapsed()), shown);

    control(&ui, "Marker").invoke_accessible_default_action();
    refresh(&ui, &backend);
    assert_eq!(backend.borrow_mut().transport_mut().markers(), 1);

    control(&ui, "Stop recording").invoke_accessible_default_action();
    refresh(&ui, &backend);
    assert!(!page.get_recording());
    assert_eq!(page.get_recordings().row_count(), 4);
    let kept = seconds(&page.get_recordings().row_data(3).expect("new").duration);
    assert!((shown..80).contains(&kept), "the recording lasts as long as the page counted: {kept}");
    let totals = page.get_totals();
    let total = seconds(totals.strip_prefix("4 recordings, ").expect("four recordings"));
    assert!((0..=1).contains(&(total - (3600 + 22 * 60 + 52) - kept)), "{totals}");
}

#[test]
fn without_a_card_nothing_can_be_recorded() {
    let ui = window();
    let queued: Rc<RefCell<Vec<EditFn>>> = Rc::default();
    let sink = queued.clone();
    page::wire(&ui, Rc::new(move |edit| sink.borrow_mut().push(edit)));
    let tree = no_card();
    page::apply_in(&ui, &tree, &TimeZone::UTC);
    let page = ui.global::<RecordingsPage>();
    assert!(!page.get_can_record());
    assert_eq!(page.get_state_text(), "No storage");
    assert_eq!(page.get_room_text(), "");
    assert_eq!(page.get_destination(), "");
    assert_eq!(page.get_recordings().row_count(), 0);
    assert_eq!(page.get_totals(), "0 recordings, 00:00");
    assert!(!page.get_volumes().row_data(0).expect("sd").present);
    assert!(shows_text(&ui, "No storage"));
    assert!(shows_text(&ui, "No recording on the card"));
    assert!(!enabled(&ui, "Start recording"));
    control(&ui, "Start recording").invoke_accessible_default_action();
    assert!(queued.borrow().is_empty());

    ui.invoke_record_pressed();
    let edits: Vec<EditFn> = queued.borrow_mut().drain(..).collect();
    let changes: Vec<Change> = edits.into_iter().flat_map(|e| e(&tree)).collect();
    assert!(changes.is_empty(), "there is nowhere to record to");
}

fn sent(backend: &Console) -> Vec<(String, Value)> {
    std::mem::take(&mut backend.borrow_mut().transport_mut().received)
        .into_iter()
        .filter_map(|c| match c {
            Change::PropertyChanged { name, value, .. } => Some((name, value)),
            _ => None,
        })
        .collect()
}

#[test]
fn recordings_play_pause_resume_and_stop_on_the_console() {
    let (ui, backend) = connected();
    let page = ui.global::<RecordingsPage>();
    let first = page.get_recordings().row_data(0).expect("row");
    assert!(!page.get_player_loaded());
    control(&ui, &format!("Play {}", first.name)).invoke_accessible_default_action();
    assert_eq!(
        sent(&backend),
        vec![
            ("playerFilePath".to_string(), Value::String(first.path.to_string())),
            ("playerState".to_string(), Value::Int(2)),
        ]
    );
    refresh(&ui, &backend);
    let row = page.get_recordings().row_data(0).expect("row");
    assert!(row.playing && !row.paused);
    assert!(page.get_player_loaded() && page.get_player_playing());
    assert_eq!(
        (page.get_player_name().as_str(), page.get_player_state().as_str()),
        (first.name.as_str(), "Playing")
    );

    control(&ui, &format!("Pause {}", first.name)).invoke_accessible_default_action();
    assert_eq!(sent(&backend), vec![("playerState".to_string(), Value::Int(1))]);
    refresh(&ui, &backend);
    let row = page.get_recordings().row_data(0).expect("row");
    assert!(row.paused && !row.playing);
    assert_eq!(page.get_player_state().as_str(), "Paused");

    control(&ui, &format!("Resume {}", first.name)).invoke_accessible_default_action();
    assert_eq!(sent(&backend), vec![("playerState".to_string(), Value::Int(2))]);
    refresh(&ui, &backend);
    assert!(page.get_recordings().row_data(0).expect("row").playing);

    assert!(page.get_player_loaded());
    assert!(shows_text(
        &ui,
        "This sound comes out of the console, in its headphones and speakers, not on this computer."
    ));
    assert!(enabled(&ui, "Back 10 seconds") && enabled(&ui, "Stop playing"));
    assert!(enabled(&ui, "Pause the recording"));
    assert!(enabled(&ui, &format!("Copy {} and listen here", first.name)));
    control(&ui, "Pause the recording").invoke_accessible_default_action();
    refresh(&ui, &backend);
    assert!(page.get_recordings().row_data(0).expect("row").paused);
    control(&ui, "Resume the recording").invoke_accessible_default_action();
    refresh(&ui, &backend);
    assert!(page.get_recordings().row_data(0).expect("row").playing);
    sent(&backend);

    control(&ui, "Stop playing").invoke_accessible_default_action();
    assert_eq!(
        sent(&backend),
        vec![
            ("playerState".to_string(), Value::Int(0)),
            ("playerFilePath".to_string(), Value::String(String::new())),
        ]
    );
    refresh(&ui, &backend);
    let row = page.get_recordings().row_data(0).expect("row");
    assert!(!row.playing && !row.paused);
    assert!(!page.get_player_loaded());
    assert_eq!(recordings::player(backend.borrow().tree().expect("tree")).path, None);
}

#[test]
fn moving_around_in_a_recording_writes_the_jump() {
    use openstentor_device::controls::trigger_request;
    let (ui, backend) = connected();
    let page = ui.global::<RecordingsPage>();
    let first = page.get_recordings().row_data(0).expect("row");
    control(&ui, &format!("Play {}", first.name)).invoke_accessible_default_action();
    refresh(&ui, &backend);
    sent(&backend);

    assert!(page.get_player_seekable());
    assert!(enabled(&ui, "Forward 10 seconds") && enabled(&ui, "Back 10 seconds"));
    control(&ui, "Forward 10 seconds").invoke_accessible_default_action();
    let writes = sent(&backend);
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].0, "playerJumpToSample");
    assert_eq!(trigger_request(&writes[0].1), Some(Value::Int(357_280)), "held at the end of 7.44 s");
    control(&ui, "Back 10 seconds").invoke_accessible_default_action();
    let writes = sent(&backend);
    assert_eq!(trigger_request(&writes[0].1), Some(Value::Int(0)), "held at the start");
    page.invoke_player_seek(0.5);
    let writes = sent(&backend);
    assert_eq!(trigger_request(&writes[0].1), Some(Value::Int(178_640)));
    refresh(&ui, &backend);
    let position = recordings::player(backend.borrow().tree().expect("tree")).position_s.expect("position");
    assert!((position - 3.721665).abs() < 1e-3, "{position}");
}

fn connected_to_delete() -> (AppWindow, Console) {
    let (ui, backend) = connected();
    let b = backend.clone();
    let guarded: openstentor_app::pages::GuardedEditor =
        Rc::new(move |edit| b.borrow_mut().edit_guarded(edit).expect("edit"));
    page::wire_guarded(&ui, guarded);
    (ui, backend)
}

fn deleted(ui: &AppWindow, backend: &Console) {
    for _ in 0..10 {
        refresh(ui, backend);
        page::delete_tick(ui);
        if !ui.global::<RecordingsPage>().get_delete_busy() {
            break;
        }
    }
    refresh(ui, backend);
}

#[test]
fn a_recording_is_deleted_only_after_a_question_that_names_it() {
    let (ui, backend) = connected_to_delete();
    let page = ui.global::<RecordingsPage>();
    let second = page.get_recordings().row_data(1).expect("row");
    control(&ui, &format!("Delete {}", second.name)).invoke_accessible_default_action();
    assert!(page.get_delete_asking());
    assert_eq!(page.get_delete_title().as_str(), "Delete this recording from the console?");
    let message = page.get_delete_message().to_string();
    assert!(message.contains(&format!("“{}”", second.name)), "{message}");
    assert!(message.contains("This cannot be undone."), "{message}");
    assert!(message.contains("There is no copy of it on this computer."), "{message}");

    page.set_delete_asking(false);
    page.invoke_delete_cancelled();
    page.invoke_delete_confirmed();
    assert!(!page.get_delete_busy());
    assert_eq!(page.get_recordings().row_count(), 3, "cancelling deletes nothing");
    assert!(sent(&backend).iter().all(|(name, _)| name != "requestDeleteUID"));

    page.invoke_delete_asked(1);
    page.set_delete_asking(false);
    page.invoke_delete_confirmed();
    assert!(page.get_delete_busy());
    deleted(&ui, &backend);
    assert!(!page.get_delete_busy() && !page.get_delete_failed());
    assert_eq!(page.get_delete_status().as_str(), "1 recording deleted from the console.");
    let names: Vec<String> = page.get_recordings().iter().map(|r| r.name.to_string()).collect();
    assert_eq!(names.len(), 2);
    assert!(!names.contains(&second.name.to_string()));
    let asked = sent(&backend);
    assert_eq!(asked.iter().filter(|(name, _)| name == "requestDeleteUID").count(), 1);
}

#[test]
fn ticked_recordings_are_deleted_one_after_the_other_with_one_question() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, backend) = connected_to_delete();
    openstentor_app::pages::files::wire(&ui, files_env(dir.path()));
    refresh(&ui, &backend);
    let page = ui.global::<RecordingsPage>();
    assert!(!enabled(&ui, "Delete the selected recordings from the console"));
    page.invoke_toggle_selected(0);
    page.invoke_toggle_selected(2);
    let (a, c) =
        (page.get_recordings().row_data(0).expect("row"), page.get_recordings().row_data(2).expect("row"));
    assert!(enabled(&ui, "Delete the selected recordings from the console"));
    control(&ui, "Delete the selected recordings from the console").invoke_accessible_default_action();
    assert_eq!(page.get_delete_title().as_str(), "Delete 2 recordings from the console?");
    let message = page.get_delete_message().to_string();
    assert!(message.contains(a.name.as_str()) && message.contains(c.name.as_str()), "{message}");

    page.set_delete_asking(false);
    page.invoke_delete_confirmed();
    deleted(&ui, &backend);
    assert_eq!(page.get_delete_status().as_str(), "2 recordings deleted from the console.");
    assert_eq!(page.get_recordings().row_count(), 1);
    let order: Vec<Value> = sent(&backend)
        .into_iter()
        .filter(|(name, _)| name == "requestDeleteUID")
        .map(|(_, value)| value)
        .collect();
    assert_eq!(order, vec![Value::Int(1), Value::Int(3)], "in the order of the list, one request each");
}

fn files_env(dir: &std::path::Path) -> openstentor_app::pages::files::Env {
    use openstentor_app::pages::files::Env;
    Env {
        settings_path: dir.join("recordings.json"),
        sender: std::sync::Arc::new(|_| {}),
        default_folder: dir.join("copies"),
        picker: None,
        player: None,
        ffmpeg: None,
        tz: TimeZone::UTC,
        captures: std::sync::Arc::new(Vec::new),
        sources: std::sync::Arc::new(|_| Err(std::io::Error::other("no audio in tests"))),
        background: false,
        cache: None,
        demo: false,
    }
}

#[test]
fn copying_needs_a_tick_and_deleting_is_warned_about() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, backend) = connected();
    openstentor_app::pages::files::wire(&ui, files_env(dir.path()));
    refresh(&ui, &backend);
    let page = ui.global::<RecordingsPage>();
    assert!(!enabled(&ui, "Copy the selected recordings to this computer"));
    assert!(!shows_text(&ui, "Deleting cannot be undone."), "nothing is ticked");
    assert!(!shows_text(&ui, "Delete recordings, unavailable"), "no dead key is offered");
    page.invoke_toggle_selected(0);
    assert!(shows_text(&ui, "Deleting cannot be undone."));
    page.invoke_toggle_selected(2);
    assert_eq!(page.get_selected_count(), 2);
    assert!(enabled(&ui, "Copy the selected recordings to this computer"));
    page.invoke_select_all(true);
    assert_eq!(page.get_selected_count(), 3);
    page.invoke_open_copy();
    assert!(page.get_copy_open());
    assert_eq!(page.get_copy_rows().row_count(), 3);
    assert!(page.get_copy_can_start());
    assert!(page.get_copy_rows().row_data(0).expect("row").target.starts_with("2026-10-27"));
    assert_eq!(page.get_copy_rows().row_data(0).expect("row").duration, "00:07");
    assert_eq!(page.get_copy_outcome(), 0);
    assert!(page.get_folder().ends_with("copies"));
}

#[test]
fn nothing_is_heard_while_recording_is_warned_after_ten_seconds() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, backend) = connected();
    openstentor_app::pages::files::wire(&ui, files_env(dir.path()));
    control(&ui, "Start recording").invoke_accessible_default_action();
    refresh(&ui, &backend);
    let now = std::time::Instant::now();
    openstentor_app::pages::files::meters(&ui, -80.0, now);
    openstentor_app::pages::files::meters(&ui, -80.0, now + Duration::from_secs(12));
    let page = ui.global::<RecordingsPage>();
    let texts: Vec<String> = page.get_warnings().iter().map(|w| w.text.to_string()).collect();
    assert!(texts.iter().any(|t| t.contains("Nothing is heard")), "{texts:?}");
    openstentor_app::pages::files::meters(&ui, -20.0, now + Duration::from_secs(13));
    assert!(page.get_warnings().iter().all(|w| !w.text.contains("Nothing is heard")));
}
