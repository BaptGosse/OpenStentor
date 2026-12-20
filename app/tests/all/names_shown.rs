//! The names the program makes are shown in the language of the person and stay English where a
//! program reads them: the labels of the coded values, the API and the command line are keys.

use std::sync::{MutexGuard, PoisonError};

use openstentor_app::pages::pads::session::remedy;
use openstentor_app::pages::settings;
use openstentor_app::transfers::{advised, failure_text};
use openstentor_app::{AppWindow, SettingsPage};
use openstentor_device::SimulatedConsole;
use openstentor_device::inputs::{MicrophoneType, Source};
use openstentor_device::layout::{Layout, Model};
use openstentor_device::mixes::{CellState, HeadphoneType, OutputKind};
use openstentor_device::processing;
use openstentor_device::recordings::VolumeKind;
use openstentor_device::transfer::{Advice, Error};
use openstentor_i18n::{self as i18n, tr};
use slint::{ComponentHandle, Model as _};

use crate::process_lock::LANGUAGE;

fn in_language(code: &str) -> MutexGuard<'static, ()> {
    let guard = LANGUAGE.lock().unwrap_or_else(PoisonError::into_inner);
    i18n::set(code);
    guard
}

fn english() -> MutexGuard<'static, ()> {
    in_language("en")
}

#[test]
fn the_outputs_are_named_in_the_language_of_the_person() {
    let _language = in_language("fr");
    assert_eq!(OutputKind::Monitor.plain_name(), tr!("Speakers"));
    assert_ne!(OutputKind::Monitor.plain_name(), "Speakers");
    assert_eq!(OutputKind::Headphones(2).plain_name(), tr!("Headphones {number}", number = 2));
    assert_ne!(OutputKind::Usb2.plain_name(), "Second computer");
    assert_ne!(OutputKind::Recording.plain_name(), "Recording");
    assert_ne!(OutputKind::CallMe(1).plain_name(), "Caller 1");
}

#[test]
fn the_name_under_an_output_key_is_short_in_french() {
    let _language = in_language("fr");
    assert_eq!(OutputKind::Recording.key_name(), "Enreg.");
    assert_eq!(OutputKind::Bluetooth.key_name(), OutputKind::Bluetooth.plain_name());
    drop(_language);
    let _language = english();
    assert_eq!(OutputKind::Recording.key_name(), "Recording");
}

#[test]
fn the_values_of_the_processing_are_written_as_the_language_writes_numbers() {
    let shown = |name: &str, raw: f64| processing::param(name).expect(name).format(raw);
    let _language = in_language("fr");
    assert_eq!(shown("eqLowGain", 0.58), "+1,9 dB");
    assert_eq!(shown("compressorThreshold", 2.0 / 3.0), "-19,8 dB");
    assert_eq!(shown("channelDepth", 0.6), tr!("{percent}%", percent = 60));
    assert_ne!(shown("channelDepth", 0.6), "60%");
    let threshold = processing::param("compressorThreshold").expect("threshold");
    let read = threshold.parse(&threshold.format(2.0 / 3.0)).expect("what is shown can be typed back");
    assert!((threshold.to_display(read) + 19.8).abs() < 0.05);
    drop(_language);
    let _language = english();
    assert_eq!(shown("eqLowGain", 0.58), "+1.9 dB");
    assert_eq!(shown("channelDepth", 0.6), "60%");
}

#[test]
fn the_generic_sources_are_translated_and_the_consoles_own_names_stay() {
    let _language = in_language("de");
    let layout = Layout::of(&openstentor_protocol::Node::new("ROOT"));
    assert_ne!(Source::Pads.shown(), "Sound pads");
    assert_eq!(Source::Combo(1).shown(), tr!("Input {number}", number = 1));
    assert_eq!(Source::Virtual(1).shown(), "Game");
    assert_eq!(Source::Virtual(2).shown(), "Music");
    assert_eq!(Source::Virtual(3).shown(), "Virtual A");
    assert_eq!(Source::Virtual(4).shown(), "Virtual B");
    assert_eq!(Source::Combo(1).shown_on(&layout), Source::Combo(1).shown());
    let duo = Layout { model: Model::Duo, ..layout };
    assert_eq!(Source::Combo(2).shown_on(&duo), tr!("Headset"));
}

#[test]
fn the_machine_names_never_change_with_the_language() {
    let _language = in_language("ru");
    assert_eq!(Source::Combo(1).name(), "Input 1");
    assert_eq!(Source::Pads.name(), "Sound pads");
    assert_eq!(MicrophoneType::Condenser.model(), "Condenser microphone");
    assert_eq!(VolumeKind::Sd.label(), "SD card");
    assert_eq!(CellState::Unlinked.label(), "Own level");
    assert_eq!(HeadphoneType::LowSensitivity.label(), "Low sensitivity");
    assert_eq!(openstentor_device::mixes::output_info(4).name, "Monitor");
    assert_eq!(openstentor_device::inputs::source_label(0).text, Source::from_id(0).name());
}

#[test]
fn a_coded_label_is_shown_in_the_language_and_keeps_its_english_key() {
    let _language = in_language("it");
    let kind = HeadphoneType::HighSensitivity;
    assert_eq!(kind.label(), "High sensitivity");
    assert_eq!(kind.shown(), i18n::t("High sensitivity"));
    assert_ne!(kind.shown(), kind.label());
    assert_eq!(HeadphoneType::Nth100.shown(), "RØDE NTH-100");
    assert_eq!(HeadphoneType::Unknown(9).shown(), i18n::t("Unknown"));
}

#[test]
fn the_models_of_microphones_keep_their_printed_names() {
    let _language = in_language("es");
    for model in [MicrophoneType::PodMic, MicrophoneType::Nt1, MicrophoneType::Re20, MicrophoneType::Sm7b] {
        assert_eq!(model.model_shown(), model.model());
    }
    assert_ne!(MicrophoneType::Condenser.model_shown(), "Condenser microphone");
    assert_ne!(MicrophoneType::LineIn.model_shown(), "Line in");
}

#[test]
fn the_storage_is_named_in_the_language() {
    let _language = in_language("fr");
    assert_ne!(VolumeKind::Sd.shown(), "SD card");
    assert_ne!(VolumeKind::Usb.shown(), "USB drive");
    assert_eq!(VolumeKind::Sd.shown(), i18n::t("SD card"));
}

#[test]
fn the_settings_page_names_the_storage_and_the_empty_receivers_in_the_language() {
    let _language = in_language("fr");
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    settings::apply(&ui, &SimulatedConsole::duo().tree.expect("tree"));
    let page = ui.global::<SettingsPage>();
    let volumes: Vec<String> = page.get_volumes().iter().map(|v| v.name.to_string()).collect();
    for kind in [VolumeKind::Sd, VolumeKind::Internal] {
        assert!(volumes.contains(&kind.shown()), "{volumes:?}");
        assert!(!volumes.iter().any(|name| name == kind.label()), "{volumes:?}");
    }
    let receivers: Vec<String> = page.get_wireless_rows().iter().map(|r| r.raw.to_string()).collect();
    assert!(!receivers.is_empty() && receivers.iter().all(|raw| !raw.contains("None")), "{receivers:?}");
    let firmware: Vec<String> = page.get_system_rows().iter().map(|r| r.label.to_string()).collect();
    assert!(firmware.contains(&tr!("Mixer version")), "{firmware:?}");
    for english in ["Mixer version", "Mixer modules commit", "GUI version", "GUI modules commit"] {
        assert!(!firmware.iter().any(|label| label == english), "{firmware:?}");
    }
}

#[test]
fn the_advice_of_a_failure_does_not_depend_on_the_language_of_its_message() {
    let _language = english();
    let in_english = remedy(&failure_text(&Error::NoSpace { needed: 90_000_000, free: 10_000_000 }));
    for code in ["fr", "de", "nl", "it", "es", "zh", "ru", "da"] {
        i18n::set(code);
        let error = Error::NoSpace { needed: 90_000_000, free: 10_000_000 };
        let message = failure_text(&error);
        assert_eq!(error.advice(), Some(Advice::FreeSpace), "{code}");
        let advice = remedy(&message);
        assert_ne!(
            advice,
            tr!("Try again. If it keeps failing, run the diagnostics from the Console page."),
            "{code}"
        );
        assert_eq!(
            advice,
            i18n::t("Delete unused files (Board menu) or clear pads you no longer need, then send again."),
            "{code}"
        );
    }
    i18n::set("en");
    assert!(in_english.contains("Delete unused"));
}

#[test]
fn every_failure_with_an_advice_gets_its_own_remedy_in_every_language() {
    let _language = english();
    let cases = [
        (
            Error::VolumeNotFound,
            "Check the USB cable and that the console is connected directly, then try again.",
        ),
        (
            Error::CardNotFound,
            "Check the USB cable and that the console is connected directly, then try again.",
        ),
        (
            Error::Conversion("x".into()),
            "Export the sound as a WAV or MP3 file from an audio editor, then add it again.",
        ),
        (
            Error::Verify("x".into()),
            "Send it again. If it fails again, check the USB connection of the console.",
        ),
    ];
    for code in ["fr", "ru", "zh"] {
        i18n::set(code);
        for (error, expected) in &cases {
            assert_eq!(remedy(&failure_text(error)), i18n::t(expected), "{code}: {error}");
        }
    }
    i18n::set("fr");
    let waiting = advised(tr!("another transfer is running"), Some(Advice::WaitForTransfer));
    assert_eq!(remedy(&waiting), i18n::t("Wait for the current transfer to end, then try again."));
    i18n::set("en");
}
