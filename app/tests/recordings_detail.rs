use std::fs;
use std::path::{Path, PathBuf};

use jiff::tz::TimeZone;
use openstentor_app::copies::{Note, Origin, write_note};
use openstentor_app::pages::files::{self, Env};
use openstentor_app::pages::recordings::cuts;
use openstentor_app::pages::recordings::markers::with_markers;
use openstentor_app::{AppWindow, RecordingsPage};
use openstentor_device::simulator::demo_recording;
use slint::{ComponentHandle, Model};

fn env(dir: &Path) -> Env {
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
        cache: Some(dir.join("cache")),
        demo: false,
    }
}

fn recording(copies: &Path) -> PathBuf {
    let dir = copies.join("Episode");
    fs::create_dir_all(&dir).expect("folder");
    let mix = with_markers(demo_recording(2, 4.0, 1), 48_000, &[(1.0, "Intro"), (3.0, "")]);
    fs::write(dir.join("Stereo Mix.wav"), mix).expect("mix");
    fs::write(dir.join("Mic 1.wav"), demo_recording(1, 4.0, 2)).expect("mic");
    fs::write(dir.join("cover.png"), b"not really a picture").expect("cover");
    write_note(&dir, &Note { origin: Origin::Computer, name: "Episode".into(), ..Note::default() })
        .expect("note");
    dir
}

fn open() -> (tempfile::TempDir, AppWindow, PathBuf) {
    let temp = tempfile::tempdir().expect("temp dir");
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1120.0, 760.0));
    ui.set_page(7);
    let dir = recording(&temp.path().join("copies"));
    files::wire(&ui, env(temp.path()));
    let page = ui.global::<RecordingsPage>();
    page.set_tab(1);
    page.invoke_tab_changed(1);
    page.invoke_select_local(0);
    (temp, ui, dir)
}

#[test]
fn the_detail_view_shows_the_markers_and_the_jumps_move_the_head() {
    let (_temp, ui, _dir) = open();
    let page = ui.global::<RecordingsPage>();
    assert_eq!(page.get_wave_state(), 2);
    assert_eq!(page.get_markers().row_count(), 2);
    let first = page.get_markers().row_data(0).expect("marker");
    assert_eq!((first.name.as_str(), first.time.as_str()), ("Intro", "00:01"));
    assert_eq!(page.get_markers().row_data(1).expect("marker").name, "Marker 2");
    assert!((first.fraction - 0.25).abs() < 0.01);
    page.invoke_jump(2.0);
    assert!((page.get_play_fraction() - 0.5).abs() < 0.01);
    page.invoke_jump(-30.0);
    assert_eq!(page.get_play_fraction(), 0.0);
    page.invoke_jump(30.0);
    assert_eq!(page.get_play_fraction(), 1.0);
    assert!(!page.get_speed_available(), "no ffmpeg, no other speed");
}

#[test]
fn cuts_are_listed_undone_and_kept_beside_the_copy_without_touching_the_sound() {
    let (_temp, ui, dir) = open();
    let page = ui.global::<RecordingsPage>();
    let before = fs::read(dir.join("Stereo Mix.wav")).expect("read");
    page.invoke_jump(2.0);
    page.invoke_cut_before();
    assert_eq!(page.get_cuts().row_count(), 1);
    assert_eq!(page.get_cuts().row_data(0).expect("cut").text, "The start, up to 00:02");
    assert_eq!(page.get_cut_zones().row_count(), 1);
    assert!(page.get_can_undo() && !page.get_can_redo());
    assert_eq!(cuts::load(&dir).cuts.len(), 1);
    page.invoke_undo_cut();
    assert_eq!(page.get_cuts().row_count(), 0);
    assert!(cuts::load(&dir).cuts.is_empty());
    page.invoke_redo_cut();
    assert_eq!(page.get_cuts().row_count(), 1);

    page.invoke_jump(0.5);
    page.invoke_passage_from();
    assert!(page.get_passage_shown() && !page.get_can_remove_passage());
    page.invoke_jump(0.5);
    page.invoke_passage_to();
    assert!(page.get_can_remove_passage());
    page.invoke_remove_passage();
    assert_eq!(page.get_cuts().row_count(), 1, "the passage touches the first cut and joins it");
    page.invoke_jump(-1.0);
    page.invoke_passage_from();
    page.invoke_jump(0.2);
    page.invoke_cut_after();
    assert!(page.get_cut_summary().as_str().starts_with("After the cuts"));
    page.invoke_restore_cut(0);
    assert_eq!(fs::read(dir.join("Stereo Mix.wav")).expect("read"), before, "the original is never changed");
}

#[test]
fn an_export_with_cuts_needs_ffmpeg_and_says_so_then_a_plain_one_is_copied() {
    let (temp, ui, _dir) = open();
    let page = ui.global::<RecordingsPage>();
    page.invoke_set_loudness(3);
    page.invoke_jump(2.0);
    page.invoke_cut_before();
    page.invoke_export_tracks();
    assert!(page.get_export_summary().contains("ffmpeg"), "{}", page.get_export_summary());
    assert!(!page.get_export_busy());
    page.invoke_undo_cut();
    page.invoke_export_tracks();
    assert!(page.get_export_summary().starts_with("1 file exported"), "{}", page.get_export_summary());
    let exports = temp.path().join("copies").join("Exports");
    assert!(exports.join("Episode.wav").is_file());
    page.invoke_export_tracks();
    assert!(exports.join("Episode (2).wav").is_file(), "an export never replaces a file");
}

#[test]
fn renaming_keeps_the_cuts_and_the_cover_with_the_recording() {
    let (temp, ui, _dir) = open();
    let page = ui.global::<RecordingsPage>();
    page.invoke_jump(1.0);
    page.invoke_cut_after();
    page.invoke_rename_local("Pilot / take 2".into());
    let renamed = temp.path().join("copies").join("Pilot take 2");
    assert!(renamed.is_dir() && !temp.path().join("copies").join("Episode").exists());
    assert_eq!(cuts::load(&renamed).cuts.len(), 1);
    assert!(renamed.join("cover.png").is_file());
    assert_eq!(page.get_locals().row_data(0).expect("row").name, "Pilot / take 2");
    assert_eq!(page.get_local_selected(), 0);
    assert_eq!(page.get_cuts().row_count(), 1);
}

#[test]
fn several_recordings_ticked_on_the_shelf_are_exported_together() {
    let (temp, ui, _dir) = open();
    let other = temp.path().join("copies").join("Second");
    fs::create_dir_all(&other).expect("folder");
    fs::write(other.join("Mix.wav"), demo_recording(2, 2.0, 5)).expect("mix");
    let page = ui.global::<RecordingsPage>();
    page.invoke_refresh_locals();
    assert_eq!(page.get_locals().row_count(), 2);
    page.invoke_set_loudness(3);
    page.invoke_toggle_local(0);
    page.invoke_toggle_local(1);
    assert_eq!(page.get_export_recordings(), 2);
    assert!(page.get_locals().row_data(1).expect("row").ticked);
    page.invoke_export_tracks();
    assert!(page.get_export_summary().starts_with("2 files exported"), "{}", page.get_export_summary());
}
