mod shows_common;

use std::path::PathBuf;

use openstentor_app::ShowKind;
use openstentor_app::backups::{self, Settings, Vault};
use openstentor_app::connection::{LentWhy, StorageLent};
use openstentor_app::shows::{DesktopTrash, ShowsEvent};
use openstentor_app::worker::Update;
use openstentor_device::pads::{self, PadType};
use openstentor_device::{Show, audio_cache};
use openstentor_protocol::Value;
use shows_common::{Fixture, buttons, click, close, element, lines};
use slint::Model;

fn path_of(f: &Fixture) -> PathBuf {
    PathBuf::from(f.library().get_selected().path.as_str())
}

#[test]
fn saving_takes_one_action_with_a_name_already_there() {
    let f = Fixture::new();
    let page = f.library();
    assert_eq!(page.get_new_name(), page.get_console_show());
    click(&f.ui, "Save show");
    assert_eq!(page.get_total(), 1);
    assert_eq!(page.get_selected().name, page.get_console_show());
    assert!(page.get_just_saved(), "the options are offered after");
    assert_eq!(page.get_new_name(), format!("{} 2", page.get_console_show()), "never twice the same");
    assert!(page.get_selected().redacted, "passwords are left out unless asked");
}

#[test]
fn a_name_being_typed_is_not_replaced_by_the_console() {
    let f = Fixture::new();
    f.library().set_new_name("Friday".into());
    f.library().invoke_name_edited("Friday".into());
    f.follow();
    assert_eq!(f.library().get_new_name(), "Friday");
    click(&f.ui, "Save show");
    assert_eq!(f.names(), ["Friday"]);
}

#[test]
fn a_show_is_named_annotated_tagged_and_found_again() {
    let f = Fixture::new();
    f.save("Solo");
    f.save("Guests");
    let page = f.library();
    page.invoke_rename("Two guests".into());
    page.invoke_annotate("Lea on channel 2\nKarim on 3".into());
    page.invoke_tag("podcast, friday".into());
    let shown = page.get_selected();
    assert_eq!((shown.name.as_str(), shown.tags.as_str()), ("Two guests", "podcast, friday"));
    assert!(shown.notes.contains("Karim"));
    for query in ["karim", "FRIDAY", "two gu"] {
        page.invoke_search(query.into());
        assert_eq!(f.names(), ["Two guests"], "{query}");
    }
    page.invoke_search("nothing like this".into());
    assert!(f.names().is_empty() && page.get_total() == 2);
}

#[test]
fn a_show_is_recognised_by_its_picture() {
    let f = Fixture::new();
    f.save("Solo");
    let picture = f.library().get_selected();
    assert_eq!((picture.strips.row_count(), picture.pads.row_count()), (10, 8));
    let first = picture.strips.row_data(0).expect("strip");
    let live = f.ui.get_physical_strips().row_data(0).expect("strip");
    assert_eq!((first.label, first.name, first.colour), (live.label, live.name, live.colour));
    let cached = f.library().get_shows().row_data(0).expect("show");
    assert_eq!(cached.strips.row_count(), 10, "also when read from the index");
}

#[test]
fn duplicate_export_import_and_trash() {
    let f = Fixture::new();
    f.save("Solo");
    click(&f.ui, "Duplicate");
    assert_eq!(f.library().get_selected().name, "Solo copy");
    let copy = path_of(&f);

    let out = tempfile::tempdir().expect("dir");
    let file = out.path().join("solo.osshow");
    click(&f.ui, "Export…");
    assert!(f.library().get_ask_export(), "without a file chooser the path is typed");
    f.library().set_ask_export(false);
    f.library().invoke_export(file.to_string_lossy().as_ref().into());
    assert!(file.exists());

    click(&f.ui, "Move to trash…");
    assert!(copy.exists(), "asked once before");
    click(&f.ui, "Move to trash");
    assert!(!copy.exists());
    assert!(f.trash_dir.join(copy.file_name().expect("name")).exists());
    assert_eq!(f.names(), ["Solo"]);

    f.library().invoke_import(file.to_string_lossy().as_ref().into());
    assert_eq!(f.library().get_total(), 2);
    std::fs::write(out.path().join("not a show.json"), "{}").expect("write");
    f.library().invoke_import(out.path().join("not a show.json").to_string_lossy().as_ref().into());
    assert_eq!(f.library().get_total(), 2, "a stranger is refused");
}

#[test]
fn two_shows_are_compared_from_the_older_to_the_newer() {
    let f = Fixture::new();
    f.save("Solo");
    f.turn(0, "eqOn", Value::Bool(false));
    std::thread::sleep(std::time::Duration::from_millis(5));
    f.save("Two guests");
    click(&f.ui, "Compare with…");
    assert_eq!(f.library().get_comparing(), "Two guests");
    element(&f.ui, "Solo").invoke_accessible_default_action();
    let panel = f.panel();
    assert!(panel.get_open() && !panel.get_can_apply() && !panel.get_with_console());
    assert_eq!((panel.get_show_name().as_str(), panel.get_other_name().as_str()), ("Solo", "Two guests"));
    let item = panel.get_categories().row_data(0).and_then(|c| c.items.row_data(0)).expect("item");
    assert_eq!(lines(item.lines), ["EQ turned off"]);
    assert!(f.library().get_comparing().is_empty());
}

#[test]
fn sounds_are_added_after_saving_when_there_is_a_copy() {
    let f = Fixture::new();
    f.save("Solo");
    let plain = path_of(&f);
    click(&f.ui, "Add the sounds");
    assert_eq!(f.library().get_selected().sounds, 0, "no copy of them yet");
    assert_eq!(path_of(&f), plain);

    let show = Show::load(&plain).expect("show");
    let pad = pads::pads(&show.tree).into_iter().find(|p| p.kind == PadType::Sound).expect("sound pad");
    let local = audio_cache::pad_file(&f.sounds_dir, pad.index);
    std::fs::write(&local, b"RIFF....WAVE").expect("write");
    audio_cache::record(&f.sounds_dir, pad.index, &local, "jingle.wav", &pad.file_path).expect("record");
    click(&f.ui, "Add the sounds");
    let shown = f.library().get_selected();
    assert_eq!((shown.sounds, shown.name.as_str()), (1, "Solo"));
    assert!(path_of(&f).extension().is_some_and(|e| e == "osshow"));
    assert!(f.trash_dir.join(plain.file_name().expect("name")).exists(), "the plain file is not lost");
    assert_eq!(f.library().get_total(), 1);
}

#[test]
fn passwords_are_kept_only_after_a_question_and_only_for_the_show_just_saved() {
    let f = Fixture::new();
    f.save("Solo");
    f.library().set_ask_passwords(true);
    click(&f.ui, "Keep the passwords");
    assert!(!f.library().get_selected().redacted);
    let full = f.backend.borrow().snapshot(true).expect("state");
    assert_eq!(Show::load(&path_of(&f)).expect("show").tree, full.tree);

    f.save("Guests");
    let other = f.library().get_shows().iter().find(|s| s.name == "Guests").expect("show");
    f.library().invoke_select(f.library().get_shows().row_data(1).expect("show").path);
    assert!(!f.library().get_just_saved());
    f.library().invoke_add_passwords();
    f.library().invoke_select(other.path);
    assert!(f.library().get_selected().redacted);
}

#[test]
fn automatic_backups_stay_apart_and_one_can_be_kept() {
    let f = Fixture::new();
    let settings = Settings { enabled: true, kept: 5 };
    let result = f.backend.borrow().auto_backup(&Vault::below(&f.shows_dir), settings, &DesktopTrash);
    f.apply(Update::Shows(ShowsEvent::Backup(result)));
    let page = f.library();
    assert_eq!((page.get_total(), page.get_backups().row_count()), (0, 1));
    let backup = page.get_backups().row_data(0).expect("backup");
    assert_eq!(backup.kind, ShowKind::ConnectionBackup);
    assert!(!page.get_backups_open(), "quiet until opened");

    page.invoke_select(backup.path);
    click(&f.ui, "Keep this backup among the shows");
    assert_eq!((page.get_total(), page.get_backups().row_count()), (1, 1));
    let kept = page.get_selected();
    assert_eq!((kept.kind, kept.tags.as_str()), (ShowKind::Show, ""));
}

#[test]
fn the_backup_an_undo_needs_is_never_thrown_away() {
    let f = Fixture::new();
    f.save("Solo");
    f.turn(0, "eqOn", Value::Bool(false));
    click(&f.ui, "Restore…");
    click(&f.ui, "Restore 1 change");
    close(&f.ui);
    let log = backups::read_log(&Vault::below(&f.shows_dir)).expect("log");
    f.library().invoke_select(log.backup.to_string_lossy().as_ref().into());
    assert!(f.library().get_selected().needed);
    f.library().invoke_trash();
    assert!(log.backup.exists() && f.panel().get_can_undo());
}

#[test]
fn without_a_console_the_library_stays_usable_and_says_why_the_rest_is_off() {
    use openstentor_app::worker::Link;
    let f = Fixture::new();
    f.save("Solo");
    f.apply(Update::Link { link: Link::Searching, detail: String::new() });
    for label in ["Save show", "Restore…", "What changed since"] {
        let enabled = buttons(&f.ui, label)[0].accessible_enabled();
        assert_eq!(enabled, Some(false), "{label}");
    }
    click(&f.ui, "Duplicate");
    assert_eq!(f.library().get_total(), 2);
}

#[test]
fn a_transfer_mode_started_elsewhere_is_a_question_with_its_answers() {
    let f = Fixture::new();
    f.ui.set_page(0);
    let lent = |why| Update::StorageLent(Some(StorageLent { volume: None, why }));
    f.apply(lent(LentWhy::NotOurs));
    assert_eq!(buttons(&f.ui, "Give it back to the console").len(), 1);
    assert!(buttons(&f.ui, "Give it back although it is in use").is_empty());
    f.apply(lent(LentWhy::StillWriting));
    assert_eq!(buttons(&f.ui, "Give it back although it is in use").len(), 1);
    f.apply(Update::StorageLent(None));
    assert!(buttons(&f.ui, "Give it back to the console").is_empty());
}
