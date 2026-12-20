//! Light or dark: the choice kept in the preferences, the one of a command line, and the frame of
//! the window, which has to match. The desktop itself is followed by the interface, in `Theme`.

use std::cell::Cell;
use std::rc::Rc;

use clap::ValueEnum;
use openstentor_i18n::tr_noop;
use slint::ComponentHandle;
use slint::winit_030::winit::window::{Theme as Frame, WindowId};
use slint::winit_030::{EventResult, WinitWindowAccessor};

use crate::window::Component;
use crate::{ContrastChoice, Theme, ThemeChoice};

/// The choices in the order of the settings, with the word kept in the preferences.
pub const CHOICES: [(Choice, &str, &str); 3] = [
    (Choice::System, "", tr_noop!("System")),
    (Choice::Light, "light", tr_noop!("Light")),
    (Choice::Dark, "dark", tr_noop!("Dark")),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Choice {
    /// The theme of the desktop; light when it does not say
    #[default]
    System,
    Light,
    Dark,
}

impl Choice {
    /// The choice kept in the preferences; a word of another version follows the system.
    pub fn from_saved(word: &str) -> Choice {
        CHOICES.iter().find(|(_, saved, _)| *saved == word).map_or(Choice::System, |(choice, ..)| *choice)
    }

    pub fn from_index(index: i32) -> Choice {
        usize::try_from(index)
            .ok()
            .and_then(|i| CHOICES.get(i))
            .map_or(Choice::System, |(choice, ..)| *choice)
    }

    pub fn index(self) -> i32 {
        CHOICES.iter().position(|(choice, ..)| *choice == self).map_or(0, |i| i as i32)
    }

    pub fn saved(self) -> &'static str {
        CHOICES.iter().find(|(choice, ..)| *choice == self).map_or("", |(_, saved, _)| saved)
    }

    /// The choice to start with. The demo and the pictures do not depend on the computer that runs
    /// them: they are light unless `asked` says otherwise.
    pub fn at_start(asked: Option<Choice>, pictured: bool, saved: &str) -> Choice {
        asked.unwrap_or(if pictured { Choice::Light } else { Choice::from_saved(saved) })
    }
}

impl From<Choice> for ThemeChoice {
    fn from(choice: Choice) -> ThemeChoice {
        match choice {
            Choice::System => ThemeChoice::System,
            Choice::Light => ThemeChoice::Light,
            Choice::Dark => ThemeChoice::Dark,
        }
    }
}

/// More contrast, in the order of the settings, with the word kept in the preferences.
pub const CONTRASTS: [(Contrast, &str, &str); 3] = [
    (Contrast::System, "", tr_noop!("System")),
    (Contrast::On, "on", tr_noop!("On")),
    (Contrast::Off, "off", tr_noop!("Off")),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Contrast {
    /// What the desktop asks for
    #[default]
    System,
    On,
    Off,
}

impl Contrast {
    /// The choice kept in the preferences; a word of another version follows the system.
    pub fn from_saved(word: &str) -> Contrast {
        CONTRASTS.iter().find(|(_, saved, _)| *saved == word).map_or(Contrast::System, |(choice, ..)| *choice)
    }

    pub fn from_index(index: i32) -> Contrast {
        usize::try_from(index)
            .ok()
            .and_then(|i| CONTRASTS.get(i))
            .map_or(Contrast::System, |(choice, ..)| *choice)
    }

    pub fn index(self) -> i32 {
        CONTRASTS.iter().position(|(choice, ..)| *choice == self).map_or(0, |i| i as i32)
    }

    pub fn saved(self) -> &'static str {
        CONTRASTS.iter().find(|(choice, ..)| *choice == self).map_or("", |(_, saved, _)| saved)
    }

    /// The choice to start with: `--state contrast` (more contrast), `contrast=off` or
    /// `contrast=system` over the saved one.
    pub fn at_start(states: &[String], saved: &str) -> Contrast {
        states
            .iter()
            .find_map(|state| match state.as_str() {
                "contrast" | "contrast=on" => Some(Contrast::On),
                "contrast=off" => Some(Contrast::Off),
                "contrast=system" => Some(Contrast::System),
                _ => None,
            })
            .unwrap_or_else(|| Contrast::from_saved(saved))
    }
}

impl From<Contrast> for ContrastChoice {
    fn from(choice: Contrast) -> ContrastChoice {
        match choice {
            Contrast::System => ContrastChoice::System,
            Contrast::On => ContrastChoice::On,
            Contrast::Off => ContrastChoice::Off,
        }
    }
}

/// Asks the system whether it wants more contrast, away from the interface thread, and tells the desk.
pub fn ask_system_contrast() {
    std::thread::spawn(|| {
        let firm = crate::platform::increased_contrast();
        let _ = slint::invoke_from_event_loop(move || {
            crate::desk::with(|desk| desk.set_system_contrast(firm));
        });
    });
}

pub fn apply_contrast(ui: &Component, choice: Contrast) {
    ui.global::<Theme>().set_contrast(choice.into());
}

/// The choice in force in this window.
pub fn contrast_of(ui: &Component) -> Contrast {
    match ui.global::<Theme>().get_contrast() {
        ContrastChoice::System => Contrast::System,
        ContrastChoice::On => Contrast::On,
        ContrastChoice::Off => Contrast::Off,
    }
}

pub fn apply(ui: &Component, choice: Choice) {
    ui.global::<Theme>().set_choice(choice.into());
}

/// What the frame of the window is told. Windows and macOS follow their own setting and only say
/// that it changed while no theme is forced; on Linux the frame is always told the theme shown,
/// because a desktop that does not answer would give it a dark frame.
pub fn frame(choice: ThemeChoice, light: bool, follows_by_itself: bool) -> Option<bool> {
    (choice != ThemeChoice::System || !follows_by_itself).then_some(light)
}

fn wanted(ui: &Component) -> Option<Frame> {
    let theme = ui.global::<Theme>();
    let itself = cfg!(any(target_os = "windows", target_os = "macos"));
    frame(theme.get_choice(), theme.get_light(), itself)
        .map(|light| if light { Frame::Light } else { Frame::Dark })
}

/// Keeps the frame of the window in the theme shown: at each change, on each new window (hiding it
/// and showing it again makes another one), and after Slint gave it back to the desktop. The same
/// hook keeps the size of the interface on top of the scale of the screen.
pub fn keep_frame(ui: &Component) {
    let weak = ui.as_weak();
    ui.global::<Theme>().on_dressed(move || {
        if let Some(ui) = weak.upgrade() {
            let wanted = wanted(&ui);
            ui.window().with_winit_window(|window| window.set_theme(wanted));
        }
    });
    let weak = ui.as_weak();
    let dressed: Rc<Cell<Option<WindowId>>> = Rc::default();
    let zoomed = ui.as_weak();
    ui.window().on_winit_window_event(move |window, event| {
        crate::zoom::follow(&zoomed, window, event);
        crate::external_drop::follow(&zoomed, window, event);
        if matches!(event, slint::winit_030::winit::event::WindowEvent::Focused(true)) {
            ask_system_contrast();
        }
        if let Some(wanted) = weak.upgrade().and_then(|ui| wanted(&ui)) {
            window.with_winit_window(|frame| {
                let other = frame.theme().is_some_and(|theme| theme != wanted);
                if other || dressed.replace(Some(frame.id())) != Some(frame.id()) {
                    frame.set_theme(Some(wanted));
                }
            });
        }
        EventResult::Propagate
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_survives_the_preferences_and_its_place_in_the_settings() {
        for (choice, saved, _) in CHOICES {
            assert_eq!(Choice::from_saved(saved), choice);
            assert_eq!(choice.saved(), saved);
            assert_eq!(Choice::from_index(choice.index()), choice);
        }
        assert_eq!(Choice::from_saved("sepia"), Choice::System);
        assert_eq!(Choice::from_index(-1), Choice::System);
        assert_eq!(Choice::from_index(9), Choice::System);
    }

    #[test]
    fn the_demo_and_the_pictures_are_light_unless_asked_otherwise() {
        assert_eq!(Choice::at_start(None, true, "dark"), Choice::Light);
        assert_eq!(Choice::at_start(Some(Choice::Dark), true, ""), Choice::Dark);
        assert_eq!(Choice::at_start(Some(Choice::System), true, "dark"), Choice::System);
    }

    #[test]
    fn the_application_starts_with_the_saved_choice_or_the_system() {
        assert_eq!(Choice::at_start(None, false, ""), Choice::System);
        assert_eq!(Choice::at_start(None, false, "dark"), Choice::Dark);
        assert_eq!(Choice::at_start(Some(Choice::Light), false, "dark"), Choice::Light);
    }

    #[test]
    fn more_contrast_is_kept_with_its_word_and_its_place() {
        for (choice, saved, _) in CONTRASTS {
            assert_eq!(Contrast::from_saved(saved), choice);
            assert_eq!(choice.saved(), saved);
            assert_eq!(Contrast::from_index(choice.index()), choice);
        }
        assert_eq!(Contrast::from_saved("loud"), Contrast::System);
        assert_eq!(Contrast::from_index(-1), Contrast::System);
        assert_eq!(Contrast::from_index(3), Contrast::System);
    }

    #[test]
    fn a_command_line_decides_the_contrast_of_a_session() {
        let said = |words: &[&str]| words.iter().map(|w| (*w).to_string()).collect::<Vec<_>>();
        assert_eq!(Contrast::at_start(&[], ""), Contrast::System);
        assert_eq!(Contrast::at_start(&[], "on"), Contrast::On);
        assert_eq!(Contrast::at_start(&said(&["contrast"]), ""), Contrast::On);
        assert_eq!(Contrast::at_start(&said(&["section=3", "contrast=off"]), "on"), Contrast::Off);
        assert_eq!(Contrast::at_start(&said(&["contrast=system"]), "on"), Contrast::System);
    }

    #[test]
    fn the_frame_is_told_the_theme_shown_unless_the_system_dresses_it() {
        assert_eq!(frame(ThemeChoice::System, true, false), Some(true));
        assert_eq!(frame(ThemeChoice::System, false, false), Some(false));
        assert_eq!(frame(ThemeChoice::System, false, true), None);
        assert_eq!(frame(ThemeChoice::Light, true, true), Some(true));
        assert_eq!(frame(ThemeChoice::Dark, false, true), Some(false));
    }
}
