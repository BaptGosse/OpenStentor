//! The shared parts of the inner pages, driven through the gallery (`--page gallery`).

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::AppWindow;
use slint::ComponentHandle;

const GALLERY: i32 = 100;

fn window() -> AppWindow {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1280.0, 12000.0));
    ui.set_page(GALLERY);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(1));
    ui
}

fn element(ui: &AppWindow, label: &str, role: AccessibleRole) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&**ui, label)
        .find(|e| e.accessible_role() == Some(role))
        .unwrap_or_else(|| panic!("no {role:?} labelled {label}"))
}

fn value(ui: &AppWindow, label: &str, role: AccessibleRole) -> String {
    element(ui, label, role).accessible_value().map(|v| v.to_string()).unwrap_or_default()
}

#[test]
fn the_gain_dial_is_set_by_keys_and_typed_values_and_stays_in_range() {
    let ui = window();
    let dial = element(&ui, "Microphone gain", AccessibleRole::Slider);
    assert_eq!(dial.accessible_value().as_deref(), Some("39"));
    assert_eq!(dial.accessible_description().as_deref(), Some("dB"), "the unit is not in the value");
    assert_eq!(dial.accessible_value_minimum(), Some(0.0));
    assert_eq!(dial.accessible_value_maximum(), Some(76.0));
    dial.invoke_accessible_increment_action();
    assert_eq!(dial.accessible_value().as_deref(), Some("40"));
    dial.invoke_accessible_decrement_action();
    dial.invoke_accessible_decrement_action();
    assert_eq!(dial.accessible_value().as_deref(), Some("38"));
    dial.set_accessible_value("20");
    assert_eq!(dial.accessible_value().as_deref(), Some("20"));
    dial.set_accessible_value("100");
    assert_eq!(dial.accessible_value().as_deref(), Some("76"), "the top of the preamp");
    dial.set_accessible_value("-5");
    assert_eq!(dial.accessible_value().as_deref(), Some("0"), "the bottom of the preamp");
}

#[test]
fn the_lying_slider_reads_what_it_displays_and_moves_by_its_step() {
    let ui = window();
    let slider = element(&ui, "Brightness", AccessibleRole::Slider);
    assert_eq!(slider.accessible_value().as_deref(), Some("45 %"));
    slider.invoke_accessible_increment_action();
    assert_eq!(value(&ui, "Brightness", AccessibleRole::Slider), "47 %");
    slider.set_accessible_value("0");
    assert_eq!(value(&ui, "Brightness", AccessibleRole::Slider), "0 %");
    slider.set_accessible_value("2");
    assert_eq!(value(&ui, "Brightness", AccessibleRole::Slider), "100 %");
}

#[test]
fn a_slider_around_zero_keeps_its_sign_and_its_decimals() {
    let ui = window();
    assert_eq!(value(&ui, "Tone", AccessibleRole::Slider), "-3.5");
    assert_eq!(element(&ui, "Tone", AccessibleRole::Slider).accessible_description().as_deref(), Some("dB"));
    element(&ui, "Tone", AccessibleRole::Slider).invoke_accessible_increment_action();
    assert_eq!(value(&ui, "Tone", AccessibleRole::Slider), "-3.0");
}

#[test]
fn a_disabled_control_says_so() {
    let ui = window();
    assert_eq!(element(&ui, "Off", AccessibleRole::Slider).accessible_enabled(), Some(false));
    assert_eq!(element(&ui, "Brightness", AccessibleRole::Slider).accessible_enabled(), Some(true));
}

#[test]
fn a_switch_toggles_and_a_choice_keeps_one_segment() {
    let ui = window();
    let voice = element(&ui, "Voice", AccessibleRole::Switch);
    assert_eq!(voice.accessible_checked(), Some(true));
    voice.invoke_accessible_default_action();
    assert_eq!(element(&ui, "Voice", AccessibleRole::Switch).accessible_checked(), Some(false));

    assert_eq!(element(&ui, "Stereo", AccessibleRole::RadioButton).accessible_checked(), Some(true));
    element(&ui, "Mono", AccessibleRole::RadioButton).invoke_accessible_default_action();
    assert_eq!(element(&ui, "Mono", AccessibleRole::RadioButton).accessible_checked(), Some(true));
    assert_eq!(element(&ui, "Stereo", AccessibleRole::RadioButton).accessible_checked(), Some(false));
}

#[test]
fn the_channel_bar_marks_the_selected_channel_and_the_muted_one() {
    let ui = window();
    assert_eq!(element(&ui, "Channel 1", AccessibleRole::Tab).accessible_item_selected(), Some(true));
    assert_eq!(element(&ui, "Channel 2", AccessibleRole::Tab).accessible_item_selected(), Some(false));
    assert_eq!(element(&ui, "Mute channel 2", AccessibleRole::Button).accessible_checked(), Some(true));
    assert_eq!(element(&ui, "Mute channel 1", AccessibleRole::Button).accessible_checked(), Some(false));
}

#[test]
fn the_handles_of_a_curve_have_a_name_a_value_and_a_state() {
    let ui = window();
    assert_eq!(value(&ui, "Mid band", AccessibleRole::Slider), "Mid band, 420 Hz, -3.5 dB");
    assert_eq!(element(&ui, "High band", AccessibleRole::Slider).accessible_enabled(), Some(false));
    assert_eq!(element(&ui, "Low band", AccessibleRole::Slider).accessible_enabled(), Some(true));
}

#[test]
fn the_caps_and_knobs_of_the_gallery_are_reachable_by_name() {
    let ui = window();
    for label in ["Level", "Follows"] {
        let fader = element(&ui, label, AccessibleRole::Slider);
        assert_eq!(fader.accessible_enabled(), Some(true));
    }
    element(&ui, "Level", AccessibleRole::Slider).invoke_accessible_increment_action();
}
