//! The language of the interface: the choice in Settings, the texts of Slint and the ones Rust makes.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use openstentor_app::language;
use openstentor_app::pages::app_settings;
use openstentor_app::prefs::Preferences;
use openstentor_app::{AppWindow, PrefsPage, UnderTest};
use openstentor_i18n::{self as i18n, tr};
use slint::{ComponentHandle, Model};

/// The language is one for the whole program: the tests that change it wait for each other.
static LANGUAGE: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    LANGUAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn window(path: &std::path::Path) -> (AppWindow, Rc<app_settings::Shared>) {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    let shared = app_settings::open(path.to_path_buf(), Rc::new(RefCell::new(None)));
    app_settings::wire(&ui, &shared);
    ui.set_page(6);
    (ui, shared)
}

/// A text of the interface that Slint translates, read through a property of a global.
fn notice(ui: &AppWindow) -> String {
    ui.global::<UnderTest>().get_notice().to_string()
}

#[test]
fn the_settings_offer_the_computer_then_the_nine_languages_in_their_own_names() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, _shared) = window(&dir.path().join("preferences.json"));
    let names: Vec<String> =
        ui.global::<PrefsPage>().get_language_choices().iter().map(|s| s.to_string()).collect();
    assert_eq!(names.len(), 10);
    assert_eq!(names[0], "Follow the computer");
    assert_eq!(
        &names[1..],
        [
            "English",
            "Français",
            "Deutsch",
            "Nederlands",
            "Italiano",
            "Español",
            "简体中文",
            "Русский",
            "Dansk"
        ]
    );
    assert!(!names.iter().any(|n| n.contains("qps")));
}

#[test]
fn a_choice_is_kept_with_the_other_preferences_and_the_computer_comes_back() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let (ui, _shared) = window(&path);
    let page = ui.global::<PrefsPage>();
    assert_eq!(page.get_language(), 0);
    page.invoke_language_selected(2);
    assert_eq!(Preferences::load(&path).language, "fr");
    assert_eq!(page.get_language(), 2);
    page.invoke_language_selected(0);
    assert_eq!(Preferences::load(&path).language, "");
    assert_eq!(page.get_language(), 0);
}

#[test]
fn the_texts_of_the_interface_and_the_ones_of_rust_change_together_without_a_restart() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, _shared) = window(&dir.path().join("preferences.json"));
    assert_eq!(language::choose("en"), "en");
    assert!(!notice(&ui).starts_with('['));
    assert_eq!(tr!("Quit"), "Quit");
    assert_eq!(language::choose("qps"), "qps");
    assert!(notice(&ui).starts_with('['), "Slint switched its texts");
    assert!(tr!("Quit").starts_with('['), "the texts of Rust follow");
    assert_eq!(i18n::current(), "qps");
    language::choose("en");
    assert!(!notice(&ui).starts_with('['));
    assert_eq!(tr!("Quit"), "Quit");
}

#[test]
fn a_text_without_a_translation_is_shown_in_english() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("temp dir");
    let (ui, _shared) = window(&dir.path().join("preferences.json"));
    assert_eq!(language::choose("ru"), "ru");
    assert!(!notice(&ui).is_empty() && !notice(&ui).starts_with('['));
    assert_eq!(tr!("A text that no catalogue holds {n}", n = 3), "A text that no catalogue holds 3");
    language::choose("en");
}

#[test]
fn an_unknown_choice_is_english() {
    let _alone = alone();
    assert_eq!(language::choose("klingon"), "en");
    assert_eq!(language::choose("fr-CA"), "fr");
    language::choose("en");
}
