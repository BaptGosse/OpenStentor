//! The page of the GoXLR against the fake daemon: the navigation, the drawn mixer and what happens
//! when the daemon goes away.

use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use openstentor_app::goxlr::{Config, Goxlr, Report};
use openstentor_app::{
    AppWindow, GoxlrDrawing, GoxlrMute, GoxlrUtility, MixerPage, SettingsPage, Status, Ui,
};
use openstentor_goxlr::types::{FaderName, SampleButtons};
use openstentor_goxlr::{FakeDaemon, Fixture};
use serde_json::Value;
use slint::{ComponentHandle, Model};

const FULL: &str = "S000000000001";
const PAGE: i32 = 11;

struct Harness {
    ui: AppWindow,
    goxlr: Goxlr,
    reports: Receiver<Report>,
    daemon: Option<FakeDaemon>,
}

fn config(address: String) -> Config {
    Config { enabled: true, address, usb: None, names: Default::default(), connects: true }
}

fn start_at(address: String, daemon: Option<FakeDaemon>) -> Harness {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    let (tx, reports) = mpsc::channel();
    let goxlr = Goxlr::new(config(address), move |report| {
        let _ = tx.send(report);
    });
    goxlr.attach(&ui);
    Harness { ui, goxlr, reports, daemon }
}

fn start(fixture: Fixture) -> Harness {
    let daemon = FakeDaemon::start(fixture).expect("fake daemon");
    let mut h = start_at(daemon.address(), Some(daemon));
    h.pump_until("the mixer", |h| h.utility().get_phase() == 0);
    h.ui.set_page(PAGE);
    h
}

impl Harness {
    fn utility(&self) -> GoxlrUtility<'_> {
        self.ui.global::<GoxlrUtility>()
    }

    fn drawing(&self) -> GoxlrDrawing<'_> {
        self.ui.global::<GoxlrDrawing>()
    }

    fn rows(&self) -> MixerPage<'_> {
        self.ui.global::<MixerPage>()
    }

    fn daemon(&self) -> &FakeDaemon {
        self.daemon.as_ref().expect("a daemon")
    }

    fn pump_until(&mut self, what: &str, done: impl Fn(&Harness) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline {
            if done(self) {
                return;
            }
            if let Ok(report) = self.reports.recv_timeout(Duration::from_millis(50)) {
                self.goxlr.handle(report);
            }
        }
        panic!("timed out waiting for: {what}; phase {}", self.utility().get_phase());
    }

    fn told(&self, path: &str) -> Value {
        let status = self.daemon().status();
        status.pointer(&format!("/mixers/{FULL}{path}")).cloned().unwrap_or_default()
    }

    fn find(&self, label: &str, role: AccessibleRole) -> Option<ElementHandle> {
        ElementHandle::find_by_accessible_label(&*self.ui, label).find(|e| e.accessible_role() == Some(role))
    }

    fn element(&self, label: &str, role: AccessibleRole) -> ElementHandle {
        self.find(label, role).unwrap_or_else(|| panic!("no {role:?} labelled {label}"))
    }

    fn press(&self, label: &str) {
        self.element(label, AccessibleRole::Button).invoke_accessible_default_action();
    }

    fn value(&self, label: &str) -> String {
        let value = self.element(label, AccessibleRole::Slider).accessible_value();
        value.map(|v| v.to_string()).unwrap_or_default()
    }

    fn says(&self, text: &str) -> bool {
        ElementHandle::find_by_accessible_label(&*self.ui, text).next().is_some()
    }
}

fn wait(milliseconds: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(milliseconds));
}

#[test]
fn there_is_no_item_without_the_daemon() {
    let closed = FakeDaemon::start(Fixture::Full).expect("fake daemon").address();
    let mut h = start_at(closed, None);
    h.pump_until("the refusal", |h| h.utility().get_phase() == 1);
    assert!(!h.utility().get_present());
    assert!(h.find("GoXLR", AccessibleRole::Button).is_none());
    h.ui.set_page(PAGE);
    assert!(h.says("GoXLR Utility does not answer."));
}

#[test]
fn the_switch_of_the_settings_takes_the_item_away() {
    let mut h = start(Fixture::Full);
    h.ui.set_page(0);
    assert!(h.find("GoXLR", AccessibleRole::Button).is_some());
    h.utility().invoke_switched(false);
    assert!(!h.utility().get_present() && h.utility().get_phase() == 5);
    assert!(h.find("GoXLR", AccessibleRole::Button).is_none());
    h.utility().invoke_switched(true);
    h.pump_until("the mixer again", |h| h.utility().get_phase() == 0);
    assert!(h.utility().get_present());
}

#[test]
fn without_a_rodecaster_the_application_opens_on_the_goxlr() {
    let h = start(Fixture::Full);
    h.ui.set_page(0);
    h.ui.global::<Ui>().set_status(Status::Searching);
    wait(100);
    assert_eq!(h.ui.get_page(), 0, "a console may still be found");
    wait(2000);
    assert_eq!(h.ui.get_page(), PAGE);
    assert!(h.find("Channels", AccessibleRole::Button).is_none());
    assert!(h.find("Computer", AccessibleRole::Button).is_some());

    h.ui.global::<Ui>().set_status(Status::Demo);
    h.ui.set_page(0);
    wait(2000);
    assert_eq!(h.ui.get_page(), 0);
    assert!(h.find("Channels", AccessibleRole::Button).is_some());
}

#[test]
fn a_fader_moved_on_the_screen_changes_the_volume() {
    let mut h = start(Fixture::Full);
    assert_eq!(h.value("Music"), "63 %");
    h.element("Music", AccessibleRole::Slider).set_accessible_value("0.5");
    h.pump_until("the volume of Music", |h| h.told("/levels/volumes/Music") == 128);
    h.pump_until("the screen", |h| h.value("Music") == "50 %");
}

#[test]
fn a_fader_moved_on_the_mixer_moves_on_the_screen() {
    let mut h = start(Fixture::Full);
    h.daemon().move_fader(FULL, FaderName::B, 51).expect("moved");
    h.pump_until("the fader", |h| h.value("Music") == "20 %");
}

#[test]
fn mute_keys_cut_on_both_sides() {
    let mut h = start(Fixture::Full);
    h.press("Mute Music");
    h.pump_until("the mute", |h| h.told("/fader_status/B/mute_state") == "MutedToAll");
    h.pump_until("the lit key", |h| {
        h.element("Mute Music", AccessibleRole::Button).accessible_checked() == Some(true)
    });
    h.daemon().press_mute(FULL, FaderName::B).expect("pressed");
    h.pump_until("the key off", |h| {
        h.element("Mute Music", AccessibleRole::Button).accessible_checked() == Some(false)
    });
    h.press("Mute Chat");
    h.pump_until("the mute to the stream", |h| h.told("/fader_status/C/mute_state") == "MutedToX");
}

#[test]
fn what_the_daemon_refuses_is_said() {
    let mut h = start(Fixture::Full);
    h.press("Mute Music");
    h.pump_until("the mute", |h| h.told("/fader_status/B/mute_state") == "MutedToAll");
    h.drawing().invoke_mute_set(1, GoxlrMute::MutedToX);
    h.pump_until("the message", |h| {
        h.ui.global::<Ui>().get_toast_text().starts_with("GoXLR Utility refused:")
    });
}

#[test]
fn keys_only_the_device_can_press_say_so() {
    let h = start(Fixture::Full);
    h.press("Bleep");
    assert_eq!(h.ui.global::<Ui>().get_toast_text(), "Press it on the GoXLR.");
}

#[test]
fn effects_presets_and_sample_keys_answer() {
    let mut h = start(Fixture::Full);
    h.press("Preset 3");
    h.pump_until("the preset", |h| h.told("/effects/active_preset") == "Preset3");
    h.press("Megaphone");
    h.pump_until("the megaphone", |h| h.told("/effects/current/megaphone/is_enabled") == true);
    h.press("Bank B");
    h.pump_until("the bank", |h| h.told("/sampler/active_bank") == "B");
    h.daemon().press_sampler(FULL, SampleButtons::TopLeft).expect("pressed");
    h.pump_until("the sample playing", |h| {
        h.element("Sample key top left", AccessibleRole::Button).accessible_checked() == Some(true)
    });
}

#[test]
fn a_daemon_that_stops_is_said_and_the_item_stays_while_the_page_is_read() {
    let mut h = start(Fixture::Full);
    h.daemon = None;
    h.pump_until("the loss", |h| h.utility().get_phase() == 2);
    assert!(h.says("The connection to GoXLR Utility was lost."));
    assert!(h.find("GoXLR", AccessibleRole::Button).is_some());
    h.ui.set_page(0);
    assert!(h.find("GoXLR", AccessibleRole::Button).is_none());
}

#[test]
fn two_mixers_are_chosen_at_the_top() {
    let h = start(Fixture::Both);
    let names: Vec<_> = h.utility().get_devices().iter().map(|n| n.to_string()).collect();
    assert_eq!(names, ["GoXLR", "GoXLR Mini"]);
    assert!(h.find("Preset 1", AccessibleRole::Button).is_some());
    h.utility().invoke_chosen(1);
    assert!(h.drawing().get_mini());
    assert_eq!(h.utility().get_title(), "GoXLR Mini");
    assert!(h.find("Preset 1", AccessibleRole::Button).is_none());
    assert!(h.find("Cough", AccessibleRole::Button).is_some());
    h.utility().invoke_named("Desk".into());
    assert_eq!(h.utility().get_title(), "Desk");
}

#[test]
fn the_setting_is_in_its_section_and_is_kept() {
    let h = start(Fixture::Full);
    let kept = std::rc::Rc::new(std::cell::RefCell::new(None));
    let seen = kept.clone();
    h.goxlr.on_save(move |k| *seen.borrow_mut() = Some(k.clone()));
    h.ui.set_page(6);
    h.ui.global::<SettingsPage>().set_section(15);
    let switch = h.element("Drive a GoXLR through GoXLR Utility", AccessibleRole::Switch);
    switch.invoke_accessible_default_action();
    assert_eq!(kept.borrow().as_ref().map(|k| k.enabled), Some(false));
    assert!(!h.utility().get_enabled());
}

#[test]
fn the_menu_with_the_goxlr_fits_in_the_smallest_window() {
    let h = start(Fixture::Full);
    h.ui.window().set_size(slint::LogicalSize::new(900.0, 600.0));
    h.ui.global::<Ui>().set_compact(true);
    h.ui.global::<Ui>().set_low(true);
    h.ui.global::<Ui>().set_status(Status::Demo);
    for name in ["GoXLR", "About", "Advanced interface"] {
        let bottom = ElementHandle::find_by_accessible_label(&*h.ui, name)
            .filter(|e| e.absolute_position().x < 72.0)
            .map(|e| e.absolute_position().y + e.size().height)
            .fold(0.0, f32::max);
        assert!(bottom > 0.0 && bottom <= 600.0, "{name} ends at {bottom}");
    }
}

#[test]
fn a_channel_and_a_fader_are_set_on_their_tab() {
    let mut h = start(Fixture::Full);
    h.ui.window().set_size(slint::LogicalSize::new(1280.0, 2400.0));
    h.rows().set_tab(1);
    h.element("Line out", AccessibleRole::Slider).set_accessible_value("40");
    h.pump_until("the volume", |h| h.told("/levels/volumes/LineOut") == 102);
    h.element("Channel of fader D", AccessibleRole::Combobox).set_accessible_value("4");
    h.pump_until("the fader", |h| h.told("/fader_status/D/channel") == "Game");
}

#[test]
fn a_cell_of_the_routing_is_switched() {
    let mut h = start(Fixture::Full);
    h.rows().set_tab(2);
    let before = h.told("/router/Music/Headphones") == true;
    h.element("Music to Headphones", AccessibleRole::Checkbox).invoke_accessible_default_action();
    h.pump_until("the route", |h| h.told("/router/Music/Headphones") == !before);
    let chat = h.element("Chat to Voice chat", AccessibleRole::Checkbox);
    assert_eq!(chat.accessible_enabled(), Some(false));
}

#[test]
fn the_gain_of_the_microphone_is_set() {
    let mut h = start(Fixture::Full);
    h.rows().set_tab(3);
    h.element("Gain", AccessibleRole::Slider).set_accessible_value("50");
    h.pump_until("the gain", |h| h.told("/mic_status/mic_gains/Dynamic") == 50);
    assert!(h.find("Gate attack", AccessibleRole::Combobox).is_none());
    h.ui.global::<Ui>().set_advanced(true);
    assert!(h.find("Gate attack", AccessibleRole::Combobox).is_some());
}

#[test]
fn an_effect_and_a_sample_are_played_from_their_tabs() {
    let mut h = start(Fixture::Full);
    h.rows().set_tab(4);
    h.element("Robot", AccessibleRole::Switch).invoke_accessible_default_action();
    h.pump_until("the robot", |h| h.told("/effects/current/robot/is_enabled") == true);
    h.element("Reverb", AccessibleRole::Slider).set_accessible_value("70");
    h.pump_until("the reverb", |h| h.told("/effects/current/reverb/amount") == 70);
    h.rows().set_tab(5);
    h.press("Play next: Top left");
    h.pump_until("the sample", |h| h.told("/sampler/banks/A/TopLeft/is_playing") == true);
    h.pump_until("the key to stop", |h| {
        h.element("Stop: Top left", AccessibleRole::Button).accessible_enabled() == Some(true)
    });
    h.press("Stop: Top left");
    h.pump_until("the silence", |h| h.told("/sampler/banks/A/TopLeft/is_playing") == false);
}

#[test]
fn a_profile_is_loaded_and_saved_under_a_name() {
    let mut h = start(Fixture::Full);
    h.rows().set_tab(6);
    h.element("Profile in use", AccessibleRole::Combobox).set_accessible_value("1");
    h.press("Load: Profile in use");
    h.pump_until("the profile", |h| h.told("/profile_name") == "Stream");
    h.element("Name of a new profile", AccessibleRole::TextInput).set_accessible_value("Podcast");
    h.press("Save as: Name of a new profile");
    h.pump_until("the new profile", |h| h.told("/profile_name") == "Podcast");
}

#[test]
fn a_mini_has_neither_effects_nor_sampler() {
    let h = start(Fixture::Mini);
    assert!(h.find("Effects", AccessibleRole::Tab).is_none());
    assert!(h.find("Profiles", AccessibleRole::Tab).is_some());
    h.rows().set_tab(4);
    assert!(h.find("Robot", AccessibleRole::Switch).is_none());
}
