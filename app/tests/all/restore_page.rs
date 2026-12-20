use std::time::Duration;

use crate::shows_common::{Fixture, buttons, checkbox, click, close, element, lines, tick};
use openstentor_app::shows::{RestoreEvent, RestoreOutcome, ShowsEvent, StageSummary};
use openstentor_app::worker::{Purpose, Update};
use openstentor_app::{AppWindow, UnderTest};
use openstentor_device::restore::execute::Progress;
use openstentor_device::restore::{Category, ItemRef, Selection, Stage};
use openstentor_protocol::{Change, Value};
use slint::{ComponentHandle, Model};

fn undo(ui: &AppWindow) {
    click(ui, "Undo the restore");
    click(ui, "Confirm the undo");
}

/// A saved show, then the EQ of channel 1 turned off and fader 3 moved by hand.
fn saved_and_changed() -> Fixture {
    let f = Fixture::new();
    f.save("Solo");
    f.turn(0, "eqOn", Value::Bool(false));
    let mut b = f.backend.borrow_mut();
    b.transport_mut().move_fader(2, 10);
    b.pump(Duration::from_millis(5)).expect("pump");
    drop(b);
    f.follow();
    assert!(f.sent().is_empty());
    f
}

/// A saved show, then channel 1 muted: the show unmutes it.
fn saved_then_muted() -> Fixture {
    let f = Fixture::new();
    f.save("Solo");
    f.turn(0, "channelOutputMute", Value::Bool(true));
    f
}

#[test]
fn a_restore_stays_a_preview_until_it_is_switched_on_in_the_settings() {
    let f = saved_and_changed();
    f.ui.global::<UnderTest>().set_restore(false);
    let panel = f.panel();
    click(&f.ui, "Restore…");
    assert!(panel.get_open() && panel.get_can_apply());
    assert_eq!(panel.get_change_count(), 1, "the preview is complete");
    let key = buttons(&f.ui, "Restore 1 change").into_iter().next().expect("the key");
    assert_eq!(key.accessible_enabled(), Some(false));
    element(&f.ui, "Not proven on a real console yet. Turn it on in Settings, Under test.");
    panel.invoke_confirm(panel.get_path());
    assert!(f.asked.borrow().is_none() && f.sent().is_empty() && !panel.get_pending());
    f.ui.global::<UnderTest>().set_restore(true);
    click(&f.ui, "Restore 1 change");
    assert!(f.asked.borrow().is_some());
}

#[test]
fn going_back_to_a_show_is_previewed_then_checked_on_the_console_and_undone() {
    let f = saved_and_changed();
    let panel = f.panel();
    click(&f.ui, "Restore…");
    assert!(panel.get_open() && panel.get_can_apply());
    assert_eq!(panel.get_error(), "");
    assert_eq!(panel.get_show_name(), "Solo");
    assert_eq!(panel.get_change_count(), 1);
    assert_eq!(panel.get_summary(), "1 change on 1 channel.");
    assert!(panel.get_aside().contains("1 fader is to move by hand"), "{}", panel.get_aside());
    let category = panel.get_categories().row_data(0).expect("category");
    let item = category.items.row_data(0).expect("item");
    assert_eq!((category.category, item.title.as_str()), (0, "Channel 1"));
    assert_eq!(lines(item.lines), ["EQ turned on"]);
    let fader = lines(panel.get_faders());
    assert!(fader.len() == 1 && fader[0].starts_with("Fader 3: move to ") && fader[0].contains("dB"));
    assert!(f.sent().is_empty(), "opening the preview sends nothing");
    let marks = panel.get_strip_marks();
    assert!(marks.row_data(0).expect("channel 1").lit, "what the restore writes is lit on the picture");
    let by_hand = marks.row_data(2).expect("fader 3");
    assert!(by_hand.hand && by_hand.lit && by_hand.now != by_hand.target);
    assert_eq!(panel.get_hands().row_count(), 1);
    assert!(panel.get_hands().row_data(0).expect("hand").target.contains("dB"));

    click(&f.ui, "Restore 1 change");
    assert_eq!(*f.asked.borrow(), Some(Selection::all()));
    let set = |name: &str, value: Value| Change::PropertyChanged {
        path: f.channel_path(0),
        name: name.into(),
        value,
    };
    assert_eq!(
        f.sent(),
        vec![set("eqOn", Value::Bool(true)), set("channelCurrentFxPreset", Value::Int(1))],
        "the preset is written again after a value of its channel"
    );
    assert!(panel.get_finished() && panel.get_outcome_good() && !panel.get_pending());
    assert!(!panel.get_stopped());
    assert!(panel.get_outcome().contains("1 difference is left"), "{}", panel.get_outcome());
    assert_eq!(panel.get_by_hand().row_count(), 1, "the hand-moved fader is still reported");
    assert!(buttons(&f.ui, "Restore 1 change").is_empty());

    undo(&f.ui);
    assert_eq!(f.channel(0, "eqOn"), Some(Value::Bool(false)));
    assert!(panel.get_outcome().contains("undone"), "{}", panel.get_outcome());
    assert!(!panel.get_can_undo());
    close(&f.ui);
    assert!(!panel.get_open());
    assert_eq!(buttons(&f.ui, "Save show").len(), 1);
}

#[test]
fn simple_mode_hides_the_list_behind_one_button_and_never_a_danger() {
    let f = saved_and_changed();
    f.turn(0, "channelOutputMute", Value::Bool(true));
    click(&f.ui, "Restore…");
    assert!(buttons(&f.ui, "See the changes").len() == 1);
    let shown = |label: &str| checkbox(&f.ui, label).is_some();
    assert!(!shown("Channel 1"), "the list is closed");
    assert!(shown("Channels unmuted or turned up"), "the danger is not");
    click(&f.ui, "See the changes");
    assert!(shown("Channel 1"));
}

#[test]
fn the_key_that_restores_stays_inside_a_small_window() {
    let f = saved_and_changed();
    click(&f.ui, "Restore…");
    for width in [1280.0, 1024.0, 900.0] {
        f.ui.window().set_size(slint::LogicalSize::new(width, 700.0));
        let end = |label: &str| {
            let key = buttons(&f.ui, label).into_iter().next().expect(label);
            (key.absolute_position().x, key.absolute_position().x + key.size().width)
        };
        let (restore, see) = (end("Restore 1 change"), end("See the changes"));
        assert!(restore.1 <= width, "the key ends at {} in a window of {width}", restore.1);
        assert!(see.1 <= restore.0, "the two keys overlap in a window of {width}");
    }
}

#[test]
fn b1_dangerous_changes_are_off_until_allowed() {
    let f = saved_then_muted();
    let panel = f.panel();
    click(&f.ui, "Restore…");
    assert_eq!(panel.get_change_count(), 0);
    let risk = panel.get_risks().row_data(0).expect("risk");
    assert_eq!(panel.get_risks().row_count(), 1);
    assert!(!risk.allowed && !risk.reason.is_empty());
    assert_eq!(lines(risk.lines), ["Channel 1: mute turned off"]);
    let touch = risk.touches.row_data(0).expect("what it touches");
    assert_eq!(touch.label, "1");
    assert!(touch.text.contains("turned off"), "{}", touch.text);
    let marks = panel.get_strip_marks();
    assert!(marks.row_data(0).expect("channel 1").mute_ring, "a danger rings the key where it is");
    assert_eq!(panel.get_summary(), "Nothing is restored without your agreement.");
    assert!(buttons(&f.ui, "Restore 1 change").is_empty());

    let agree = || tick(&f.ui, "Channels unmuted or turned up");
    agree();
    assert_eq!(panel.get_change_count(), 1);
    agree();
    assert_eq!(panel.get_change_count(), 0, "an agreement can be taken back");
    agree();
    click(&f.ui, "Restore 1 change");
    assert!(panel.get_outcome_good());
    assert_eq!(f.channel(0, "channelOutputMute"), Some(Value::Bool(false)));

    close(&f.ui);
    f.turn(0, "channelOutputMute", Value::Bool(true));
    click(&f.ui, "Restore…");
    assert_eq!(panel.get_change_count(), 0, "an agreement holds for one restore");
}

#[test]
fn what_is_not_chosen_is_not_written() {
    let f = Fixture::new();
    f.save("Solo");
    f.turn(0, "eqOn", Value::Bool(false));
    let before = f.channel(1, "eqOn").and_then(|v| v.as_bool()).expect("eq");
    f.turn(1, "eqOn", Value::Bool(!before));
    let panel = f.panel();
    click(&f.ui, "Restore…");
    click(&f.ui, "See the changes");
    assert_eq!(panel.get_change_count(), 2);
    tick(&f.ui, "Channel 2");
    assert_eq!(panel.get_change_count(), 1);
    tick(&f.ui, "All of Channels");
    assert_eq!(panel.get_change_count(), 2, "one press chooses the whole category");
    tick(&f.ui, "All of Channels");
    assert_eq!((panel.get_change_count(), panel.get_summary().as_str()), (0, "Nothing is chosen."));
    tick(&f.ui, "Channel 1");
    click(&f.ui, "Restore 1 change");
    let wanted = Selection::of_subjects([(Category::Channels, ItemRef::Channel(0))]);
    assert_eq!(*f.asked.borrow(), Some(wanted));
    assert_eq!(f.channel(0, "eqOn"), Some(Value::Bool(true)));
    assert_eq!(f.channel(1, "eqOn"), Some(Value::Bool(!before)), "left as it is");
}

#[test]
fn knowing_what_changed_since_a_show_writes_nothing() {
    let f = saved_and_changed();
    let panel = f.panel();
    click(&f.ui, "Compare with now");
    assert!(panel.get_open() && !panel.get_can_apply() && panel.get_with_console());
    let item = panel.get_categories().row_data(0).and_then(|c| c.items.row_data(0)).expect("item");
    assert_eq!(lines(item.lines), ["EQ turned off"], "from the show to the console");
    assert!(buttons(&f.ui, "Restore 1 change").is_empty());
    click(&f.ui, "Restore this show");
    assert!(panel.get_can_apply());
    assert!(f.sent().is_empty());
    close(&f.ui);
    assert!(!panel.get_open());
}

#[test]
fn a_missing_show_file_is_reported() {
    let f = Fixture::new();
    let panel = f.panel();
    panel.invoke_compare("/nonexistent/show.json".into(), true);
    assert!(panel.get_open());
    assert!(panel.get_error().starts_with("The show could not be compared"));
    assert!(buttons(&f.ui, "Nothing to restore").is_empty());
    panel.invoke_confirm("/nonexistent/show.json".into());
    assert!(panel.get_finished() && !panel.get_outcome_good() && !panel.get_pending());
    assert!(panel.get_outcome().starts_with("The show could not be read"));
    assert!(f.sent().is_empty());
}

#[test]
fn b1_a_console_that_ignores_the_restore_is_not_said_to_match_the_show() {
    let f = saved_and_changed();
    f.backend.borrow_mut().transport_mut().quirks.ignores_writes = true;
    let panel = f.panel();
    click(&f.ui, "Restore…");
    click(&f.ui, "Restore 1 change");
    assert!(panel.get_finished() && !panel.get_outcome_good());
    assert!(panel.get_outcome().contains("did not take 1"), "{}", panel.get_outcome());
    assert_eq!(lines(panel.get_not_applied()), ["Channel 1: EQ turned on"]);
}

#[test]
fn b1_a_running_restore_shows_its_stages_pauses_and_is_cancelled() {
    let f = saved_and_changed();
    f.hold.set(true);
    let panel = f.panel();
    click(&f.ui, "Restore…");
    click(&f.ui, "Restore 1 change");
    assert!(panel.get_pending() && !panel.get_finished());
    let progress = |p: Progress| f.apply(Update::Shows(ShowsEvent::Restore(RestoreEvent::Progress(p))));
    progress(Progress::Started { stages: vec![Stage::Inputs, Stage::Processing, Stage::Pads], writes: 4 });
    progress(Progress::StageStarted { stage: Stage::Inputs, writes: 1 });
    progress(Progress::Written { done: 1, total: 4 });
    progress(Progress::Verified { stage: Stage::Inputs, differing: 0 });
    progress(Progress::StageStarted { stage: Stage::Processing, writes: 2 });
    progress(Progress::Written { done: 2, total: 4 });
    assert!((panel.get_progress() - 0.5).abs() < 1e-6);
    let state = |n: usize| panel.get_stages().row_data(n).expect("stage").state;
    use openstentor_app::RestoreStageState as S;
    assert_eq!((state(0), state(1), state(2)), (S::Done, S::Writing, S::Waiting));

    click(&f.ui, "Pause");
    assert!(panel.get_paused());
    click(&f.ui, "Resume");
    assert!(!panel.get_paused());
    click(&f.ui, "Cancel the restore");
    assert!(panel.get_cancelling());
    f.ui.set_page(0);
    assert_eq!(buttons(&f.ui, "Show the restore").len(), 1, "other pages say that a restore runs");

    let outcome = RestoreOutcome {
        show: "Solo".into(),
        written: 2,
        stages: vec![StageSummary { stage: Stage::Inputs, written: 1, differing: Vec::new() }],
        problem: Some("The restore was cancelled.".into()),
        checked: true,
        remaining: vec!["Channel 1: EQ turned on".into()],
        can_undo: true,
        ..RestoreOutcome::default()
    };
    f.apply(Update::Shows(ShowsEvent::Restore(RestoreEvent::Finished(Box::new(outcome)))));
    f.ui.set_page(1);
    assert!(panel.get_stopped() && !panel.get_pending());
    assert_eq!((state(0), state(1), state(2)), (S::Done, S::Stopped, S::Waiting));
    let standing = panel.get_standing();
    assert!(standing.starts_with("2 of 4 messages were sent."), "{standing}");
    assert!(standing.contains("read from the console"), "{standing}");
    assert!(f.sent().is_empty());
}

#[test]
fn a_restore_regretted_later_is_undone_from_the_library() {
    use openstentor_app::Ui;
    use slint::ComponentHandle;
    let f = saved_and_changed();
    click(&f.ui, "Restore…");
    click(&f.ui, "Restore 1 change");
    close(&f.ui);
    let panel = f.panel();
    assert!(panel.get_can_undo() && !panel.get_undo_partial());
    assert!(panel.get_undo_text().starts_with("Solo was restored on "), "{}", panel.get_undo_text());

    assert_ne!(
        f.ui.global::<Ui>().get_toast_text(),
        panel.get_outcome(),
        "the page prints the result: no message repeats it"
    );
    click(&f.ui, "Undo the last restore");
    assert!(panel.get_ask_undo());
    click(&f.ui, "Confirm the undo");
    assert_eq!(f.channel(0, "eqOn"), Some(Value::Bool(false)));
    assert!(!panel.get_can_undo());
}

#[test]
fn a_restore_that_ends_while_another_page_is_open_is_undone_from_its_message() {
    use openstentor_app::Ui;
    use slint::ComponentHandle;
    let f = saved_and_changed();
    click(&f.ui, "Restore…");
    click(&f.ui, "Restore 1 change");
    close(&f.ui);

    f.ui.set_page(0);
    let outcome = RestoreOutcome {
        show: "Solo".into(),
        written: 1,
        checked: true,
        can_undo: true,
        ..RestoreOutcome::default()
    };
    f.apply(Update::Shows(ShowsEvent::Restore(RestoreEvent::Finished(Box::new(outcome)))));
    let state = f.ui.global::<Ui>();
    assert!(state.get_toast_open(), "another page does not print the result");
    assert_eq!(state.get_toast_text(), f.panel().get_outcome());
    f.ui.global::<Ui>().invoke_toast_activated();
    assert_eq!(f.ui.get_page(), 1, "the message leads to the question");
    assert!(f.panel().get_ask_undo());
}

#[test]
fn a_comparison_prepared_by_the_console_thread_opens_the_same_panel() {
    let f = saved_and_changed();
    let path = std::path::PathBuf::from(f.library().get_selected().path.as_str());
    let result = f.backend.borrow().compare(&path).map(Box::new);
    f.apply(Update::Compared { path, purpose: Purpose::Restore, result });
    assert_eq!(f.panel().get_change_count(), 1);
}
