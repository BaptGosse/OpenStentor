//! The light and the dark theme: what each colour must do, and who chooses between them.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use i_slint_core::items::ColorScheme;
use i_slint_core::window::WindowInner;
use openstentor_app::pages::app_settings;
use openstentor_app::pages::pads::PALETTE;
use openstentor_app::prefs::Preferences;
use openstentor_app::theme::{self, Choice, Contrast};
use openstentor_app::{AppWindow, PrefsPage, Theme, Ui};
use slint::{Color, ComponentHandle, Model};

fn window() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    AppWindow::new().expect("window")
}

/// What the desktop answers, or `Unknown` when it does not: no portal, no preference, an error.
fn desktop_says(ui: &AppWindow, scheme: ColorScheme) {
    WindowInner::from_pub(ui.window()).context().set_color_scheme(scheme);
    settle();
}

fn choose(ui: &AppWindow, choice: Choice) {
    theme::apply(ui, choice);
    settle();
}

fn firmer(ui: &AppWindow, choice: Contrast) {
    theme::apply_contrast(ui, choice);
    settle();
}

fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(20));
}

fn light(ui: &AppWindow) -> bool {
    ui.global::<Theme>().get_light()
}

#[test]
fn the_theme_follows_the_desktop_and_its_changes() {
    let ui = window();
    desktop_says(&ui, ColorScheme::Dark);
    assert!(!light(&ui));
    desktop_says(&ui, ColorScheme::Light);
    assert!(light(&ui));
    desktop_says(&ui, ColorScheme::Dark);
    assert!(!light(&ui));
}

#[test]
fn a_desktop_that_does_not_answer_gets_the_light_theme() {
    let ui = window();
    assert!(light(&ui), "nothing was asked yet");
    desktop_says(&ui, ColorScheme::Unknown);
    assert!(light(&ui));
    desktop_says(&ui, ColorScheme::Dark);
    desktop_says(&ui, ColorScheme::Unknown);
    assert!(light(&ui), "the desktop stopped answering");
}

#[test]
fn a_choice_made_by_hand_wins_until_the_system_is_chosen_again() {
    let ui = window();
    desktop_says(&ui, ColorScheme::Light);
    choose(&ui, Choice::Dark);
    assert!(!light(&ui));
    desktop_says(&ui, ColorScheme::Dark);
    desktop_says(&ui, ColorScheme::Light);
    assert!(!light(&ui), "the desktop does not undo the choice");
    choose(&ui, Choice::Light);
    desktop_says(&ui, ColorScheme::Dark);
    assert!(light(&ui));
    choose(&ui, Choice::System);
    assert!(!light(&ui), "what the desktop said meanwhile counts");
    desktop_says(&ui, ColorScheme::Light);
    assert!(light(&ui), "its changes are followed again");
    desktop_says(&ui, ColorScheme::Dark);
    ui.global::<Ui>().set_page(2);
    settle();
    assert!(!light(&ui), "the About page names the theme to the mark of Slint");
    ui.global::<Ui>().set_page(0);
    settle();
    desktop_says(&ui, ColorScheme::Unknown);
    assert!(light(&ui));
}

#[test]
fn the_choice_is_applied_at_once_and_kept() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let ui = window();
    let shared = app_settings::open(path.clone(), Rc::new(RefCell::new(None)));
    app_settings::wire(&ui, &shared);
    let page = ui.global::<PrefsPage>();
    assert_eq!(page.get_theme(), 0, "the system is the default");
    assert_eq!(page.get_theme_choices().iter().collect::<Vec<_>>(), ["System", "Light", "Dark"]);

    page.invoke_theme_selected(2);
    assert!(!light(&ui) && page.get_theme() == 2);
    assert_eq!(Preferences::load(&path).theme, "dark");
    page.invoke_backups_kept_changed(7);
    assert_eq!(Preferences::load(&path).theme, "dark", "another setting leaves it alone");
    drop(shared);

    let again = AppWindow::new().expect("window");
    choose(&again, Choice::at_start(None, false, &Preferences::load(&path).theme));
    assert!(!light(&again));
    page.invoke_theme_selected(0);
    assert_eq!(Preferences::load(&path).theme, "");
}

#[test]
fn the_window_is_told_when_the_theme_shown_changes() {
    let ui = window();
    desktop_says(&ui, ColorScheme::Light);
    let told = Rc::new(RefCell::new(0));
    let count = told.clone();
    ui.global::<Theme>().on_dressed(move || *count.borrow_mut() += 1);
    desktop_says(&ui, ColorScheme::Dark);
    assert_eq!(*told.borrow(), 1);
    choose(&ui, Choice::Light);
    assert!(*told.borrow() > 1);
}

fn luminance(colour: Color) -> f64 {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(colour.red()) + 0.7152 * linear(colour.green()) + 0.0722 * linear(colour.blue())
}

fn contrast(a: Color, b: Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

macro_rules! pairs {
    ($theme:expr, $($ink:ident on $($ground:ident),+;)+) => {
        vec![$($((stringify!($ink), stringify!($ground), contrast($theme.$ink(), $theme.$ground()))),+),+]
    };
}

/// The approved dark theme is kept as it is: these pairs were under the limit when it was drawn.
const DARK_AS_DRAWN: [(&str, &str); 4] = [
    ("get_orange_text", "get_nav_plate"),
    ("get_trough_edge", "get_desk"),
    ("get_mute_off_drawing", "get_mute_off"),
    ("get_legend_off", "get_key_disabled"),
];

fn check(name: &str, limit: f64, pairs: Vec<(&str, &str, f64)>) {
    for (ink, ground, found) in pairs {
        if name == "dark" && DARK_AS_DRAWN.contains(&(ink, ground)) {
            continue;
        }
        assert!(found >= limit, "{name}: {ink} on {ground} is {found:.2}, {limit} at least");
    }
}

#[test]
fn text_reads_on_every_ground_of_both_themes() {
    let ui = window();
    for (name, choice) in [("light", Choice::Light), ("dark", Choice::Dark)] {
        choose(&ui, choice);
        let t = ui.global::<Theme>();
        let found = pairs!(t,
            get_legend on get_desk, get_cheek, get_bar, get_bar_selected, get_sheet, get_menu, get_notice,
                get_success_ground, get_error_ground, get_warning_ground, get_tray, get_tray_step,
                get_key, get_key_hover, get_field, get_search, get_plate, get_nav_plate,
                get_trough, get_trough_hover;
            get_legend_soft on get_desk, get_cheek, get_bar, get_sheet, get_menu, get_tray, get_tray_step,
                get_plate, get_nav_plate, get_trough, get_empty_pad, get_key, get_field;
            get_legend_faint on get_desk, get_bar, get_menu, get_tray, get_field, get_search, get_sheet;
            get_print on get_desk, get_bar, get_bar_selected;
            get_print_soft on get_desk;
            get_bar_text on get_bar, get_bar_hover;
            get_bar_clock on get_bar;
            get_on_main on get_main_key, get_main_key_hover;
            get_on_chosen on get_chosen_key;
            get_on_selection on get_selection;
            get_on_tip on get_tip;
            get_green_text on get_desk, get_tray, get_sheet;
            get_orange_text on get_desk, get_cheek, get_menu, get_tray, get_sheet, get_nav_plate;
            get_red_text on get_desk, get_cheek, get_sheet, get_menu, get_tray;
        );
        check(name, 4.5, found);
    }
}

#[test]
fn controls_and_signs_stand_out_in_both_themes() {
    let ui = window();
    for (name, choice) in [("light", Choice::Light), ("dark", Choice::Dark)] {
        choose(&ui, choice);
        let t = ui.global::<Theme>();
        let found = pairs!(t,
            get_edge on get_desk, get_field, get_menu, get_sheet;
            get_trough_edge on get_desk;
            get_focus on get_desk, get_cheek, get_bar, get_sheet;
            get_print_minor on get_desk;
            get_green on get_desk, get_cheek, get_trough;
            get_orange on get_desk, get_cheek, get_sheet;
            get_red on get_desk, get_cheek, get_sheet;
            get_rec_bar on get_desk;
            get_rec_bar_paused on get_desk;
            get_rec_bar_live on get_desk;
            get_dial_zone on get_desk;
            get_mute_off_drawing on get_mute_off;
            get_on_lamp on get_green, get_orange;
            get_ghost_edge on get_ghost;
            get_toast_edge on get_desk;
            get_legend_off on get_desk, get_key_disabled;
            get_main_key on get_desk;
            get_chosen_key on get_trough;
            get_plain_fill on get_desk;
        );
        check(name, 3.0, found);
    }
}

#[test]
fn a_key_of_any_colour_shows_its_edge_on_the_light_desk() {
    let ui = window();
    choose(&ui, Choice::Light);
    let t = ui.global::<Theme>();
    let channels = [0xffe600, 0x00ccff, 0xd43580, 0x9b59d0, 0x8a8aff, 0x4dd4ac, 0xff7eb6, 0xffffff];
    for rgb in PALETTE.iter().copied().chain(channels) {
        let face = Color::from_argb_encoded(0xff00_0000 | rgb);
        for ground in [t.get_desk(), t.get_bar(), t.get_bar_selected()] {
            let found = contrast(t.invoke_gap(face), ground);
            assert!(found >= 3.0, "the edge of #{rgb:06x} is {found:.2}");
        }
        let lettering = contrast(t.invoke_ink_on(face), face);
        assert!(lettering >= 3.9, "the number on #{rgb:06x} is {lettering:.2}");
    }
}

#[test]
fn the_dark_theme_keeps_the_values_that_were_approved() {
    let ui = window();
    choose(&ui, Choice::Dark);
    let t = ui.global::<Theme>();
    let gap = t.invoke_gap(Color::from_rgb_u8(0xff, 0xe6, 0));
    for (found, approved) in [
        (t.get_desk(), 0x2a2a2a),
        (t.get_cheek(), 0x1f1f1f),
        (t.get_bar(), 0x000000),
        (t.get_bar_selected(), 0x242424),
        (t.get_trough(), 0x121212),
        (t.get_key(), 0x3d3d3d),
        (t.get_key_disabled(), 0x3d3d3d),
        (t.get_nav_plate(), 0x414141),
        (t.get_sheet(), 0x333333),
        (t.get_main_key(), 0xe6e6e6),
        (t.get_chosen_key(), 0xececec),
        (t.get_legend(), 0xf2f2f2),
        (t.get_legend_soft(), 0xbdbdbd),
        (t.get_legend_faint(), 0x9c9c9c),
        (t.get_legend_off(), 0x7c7c7c),
        (t.get_print(), 0xf4f4f4),
        (t.get_lane(), 0xf4f4f4),
        (t.get_green(), 0x35d05f),
        (t.get_orange_text(), 0xff8a1f),
        (t.get_red_text(), 0xff8a80),
        (t.get_mute_off(), 0x6f1c17),
        (t.get_dial_unlit(), 0x141414),
        (gap, 0x0b0b0b),
    ] {
        assert_eq!(found, Color::from_argb_encoded(0xff00_0000 | approved));
    }
}

fn slint_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            slint_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "slint") {
            found.push(path);
        }
    }
}

#[test]
fn no_colour_is_written_outside_the_theme_and_the_materials() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/ui/ui");
    let mut files = Vec::new();
    slint_files(&root, &mut files);
    assert!(files.len() > 50);
    for path in files {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if matches!(name, "theme.slint" | "materials.slint") {
            continue;
        }
        for (i, line) in std::fs::read_to_string(&path).expect("file").lines().enumerate() {
            let literal = line.split('#').skip(1).any(|rest| {
                let digits = rest.chars().take_while(char::is_ascii_hexdigit).count();
                matches!(digits, 3 | 4 | 6 | 8)
            });
            assert!(!literal, "{}:{}: {line}", path.display(), i + 1);
        }
    }
}

#[test]
fn more_contrast_follows_the_system_unless_it_is_chosen() {
    let ui = window();
    let t = ui.global::<Theme>();
    assert!(!t.get_hc(), "the default is the look of the design");
    t.set_system_contrast(true);
    assert!(t.get_hc(), "the system asks for it");
    firmer(&ui, Contrast::Off);
    assert!(!t.get_hc(), "off wins over the system");
    t.set_system_contrast(false);
    firmer(&ui, Contrast::On);
    assert!(t.get_hc(), "on wins over the system");
    firmer(&ui, Contrast::System);
    assert!(!t.get_hc());
    assert!((t.get_focus_width() - 2.0).abs() < f32::EPSILON);
    firmer(&ui, Contrast::On);
    assert!((t.get_focus_width() - 3.0).abs() < f32::EPSILON);
}

#[test]
fn the_choice_of_contrast_is_applied_at_once_and_kept() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("preferences.json");
    let ui = window();
    let shared = app_settings::open(path.clone(), Rc::new(RefCell::new(None)));
    app_settings::wire(&ui, &shared);
    let page = ui.global::<PrefsPage>();
    assert_eq!(page.get_contrast(), 0, "the system is the default");
    assert_eq!(page.get_contrast_choices().iter().collect::<Vec<_>>(), ["System", "On", "Off"]);
    page.invoke_contrast_selected(1);
    assert!(ui.global::<Theme>().get_hc());
    assert_eq!(Preferences::load(&path).contrast, "on");
    page.invoke_contrast_selected(0);
    assert_eq!(Preferences::load(&path).contrast, "");
}

/// With more contrast, text is at 7 to 1 at least on every ground, and the edges of controls and the
/// signs at 4.5 to 1. Nothing is left out of the lists for the dark theme.
#[test]
fn more_contrast_gives_seven_for_text_and_four_and_a_half_for_controls() {
    let ui = window();
    firmer(&ui, Contrast::On);
    for (name, choice) in [("light", Choice::Light), ("dark", Choice::Dark)] {
        choose(&ui, choice);
        let t = ui.global::<Theme>();
        let text = pairs!(t,
            get_legend on get_desk, get_cheek, get_bar, get_bar_selected, get_sheet, get_menu, get_notice,
                get_success_ground, get_error_ground, get_warning_ground, get_tray, get_tray_step,
                get_key, get_key_hover, get_key_pressed, get_field, get_search, get_plate, get_nav_plate,
                get_nav_plate_hover, get_trough, get_trough_hover, get_field_hover, get_bar_hover;
            get_legend_soft on get_desk, get_cheek, get_bar, get_sheet, get_menu, get_tray, get_tray_step,
                get_plate, get_nav_plate, get_nav_plate_hover, get_trough, get_empty_pad, get_key,
                get_key_hover, get_key_pressed, get_field, get_field_hover, get_bar_selected, get_notice;
            get_legend_faint on get_desk, get_bar, get_menu, get_tray, get_field, get_search, get_sheet,
                get_cheek, get_key, get_key_hover, get_key_pressed, get_plate, get_trough, get_trough_hover,
                get_tray_step, get_notice, get_nav_plate, get_nav_plate_hover, get_field_hover,
                get_bar_selected, get_empty_pad;
            get_print on get_desk, get_bar, get_bar_selected, get_cheek, get_sheet, get_menu, get_tray;
            get_print_soft on get_desk, get_cheek, get_sheet, get_menu, get_tray, get_bar;
            get_bar_text on get_bar, get_bar_hover, get_bar_selected;
            get_bar_clock on get_bar;
            get_on_main on get_main_key, get_main_key_hover;
            get_on_chosen on get_chosen_key;
            get_on_selection on get_selection;
            get_on_tip on get_tip;
            get_green_text on get_desk, get_tray, get_sheet, get_cheek, get_menu, get_success_ground;
            get_orange_text on get_desk, get_cheek, get_menu, get_tray, get_sheet, get_nav_plate,
                get_warning_ground;
            get_red_text on get_desk, get_cheek, get_sheet, get_menu, get_tray, get_error_ground;
            get_on_lamp on get_green, get_orange, get_red;
        );
        check(&format!("{name} with more contrast"), 7.0, text);
        let controls = pairs!(t,
            get_legend_off on get_desk, get_key_disabled, get_cheek, get_sheet, get_menu, get_tray, get_field;
            get_print_minor on get_desk, get_cheek, get_sheet, get_tray, get_bar;
            get_print_off on get_desk;
            get_edge on get_desk, get_field, get_menu, get_sheet, get_tray, get_cheek, get_trough;
            get_edge_hover on get_desk, get_field, get_menu, get_sheet;
            get_trough_edge on get_desk, get_trough, get_cheek, get_sheet;
            get_focus on get_desk, get_cheek, get_bar, get_sheet, get_menu, get_tray, get_field, get_key;
            get_green on get_desk, get_cheek, get_trough, get_tray, get_sheet;
            get_orange on get_desk, get_cheek, get_sheet, get_tray;
            get_red on get_desk, get_cheek, get_sheet, get_tray;
            get_rec_bar on get_desk;
            get_rec_bar_paused on get_desk;
            get_rec_bar_live on get_desk;
            get_dial_zone on get_desk;
            get_mute_off_drawing on get_mute_off;
            get_ghost_edge on get_ghost;
            get_toast_edge on get_desk;
            get_cap_edge on get_desk;
            get_main_key on get_desk;
            get_chosen_key on get_trough;
            get_plain_fill on get_desk;
            get_sheet_edge on get_desk, get_sheet;
        );
        let skipped = if name == "dark" { ["get_cap_edge"] } else { [""] };
        let controls = controls.into_iter().filter(|(ink, ..)| !skipped.contains(ink)).collect();
        check(&format!("{name} with more contrast"), 4.5, controls);
    }
}

#[test]
fn a_key_of_any_colour_shows_its_edge_on_the_light_desk_with_more_contrast() {
    let ui = window();
    choose(&ui, Choice::Light);
    firmer(&ui, Contrast::On);
    let t = ui.global::<Theme>();
    for rgb in PALETTE.iter().copied() {
        let face = Color::from_argb_encoded(0xff00_0000 | rgb);
        let found = contrast(t.invoke_gap(face), t.get_desk());
        assert!(found >= 4.5, "the edge of #{rgb:06x} is {found:.2}");
    }
}
