//! Pressing keys for a pad of the console with the `enigo` crate: Windows, macOS, and X11 desktops that
//! have no RemoteDesktop portal. macOS asks the person once, in System Settings, for the Accessibility
//! permission; without it nothing is pressed, and the text says where to give it.

use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use enigo::{Direction, Enigo, Key, Keyboard, NewConError, Settings};
use openstentor_i18n::tr;

/// Time between two events, so that the system sees them in order.
const BETWEEN: Duration = Duration::from_millis(12);

/// One sequence at a time, so that two pads do not mix their keys.
static PRESSING: Mutex<()> = Mutex::new(());

const FIRST_FUNCTION: i32 = 0xffbe;
const LAST_COMMON_FUNCTION: i32 = 20;

const COMMON: [(i32, Key); 18] = [
    (0x20, Key::Space),
    (0xff0d, Key::Return),
    (0xff09, Key::Tab),
    (0xff1b, Key::Escape),
    (0xff08, Key::Backspace),
    (0xffff, Key::Delete),
    (0xff50, Key::Home),
    (0xff57, Key::End),
    (0xff55, Key::PageUp),
    (0xff56, Key::PageDown),
    (0xff51, Key::LeftArrow),
    (0xff52, Key::UpArrow),
    (0xff53, Key::RightArrow),
    (0xff54, Key::DownArrow),
    (0xffe3, Key::Control),
    (0xffe9, Key::Alt),
    (0xffe1, Key::Shift),
    (0xffeb, Key::Meta),
];

const FUNCTIONS: [Key; 20] = [
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
    Key::F13,
    Key::F14,
    Key::F15,
    Key::F16,
    Key::F17,
    Key::F18,
    Key::F19,
    Key::F20,
];

/// The keys only some systems have.
#[cfg(target_os = "macos")]
fn extra(_symbol: i32) -> Option<Key> {
    None
}

#[cfg(target_os = "windows")]
fn extra(symbol: i32) -> Option<Key> {
    match symbol {
        0xff63 => Some(Key::Insert),
        0xff13 => Some(Key::Pause),
        0xff61 => Some(Key::PrintScr),
        0xff14 => Some(Key::Scroll),
        0xff67 => Some(Key::Apps),
        0xffd2 => Some(Key::F21),
        0xffd3 => Some(Key::F22),
        0xffd4 => Some(Key::F23),
        0xffd5 => Some(Key::F24),
        _ => None,
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn extra(symbol: i32) -> Option<Key> {
    match symbol {
        0xff63 => Some(Key::Insert),
        0xff13 => Some(Key::Pause),
        0xff61 => Some(Key::PrintScr),
        0xff14 => Some(Key::ScrollLock),
        0xff67 => Some(Key::Other(0xff67)),
        0xffd2 => Some(Key::F21),
        0xffd3 => Some(Key::F22),
        0xffd4 => Some(Key::F23),
        0xffd5 => Some(Key::F24),
        _ => None,
    }
}

/// The key of the crate for an X11 key symbol, which is what a shortcut holds; `None` for one this
/// system cannot press.
pub fn key_of(symbol: i32) -> Option<Key> {
    if let Some((_, key)) = COMMON.iter().find(|(known, _)| *known == symbol) {
        return Some(*key);
    }
    let function = symbol - FIRST_FUNCTION;
    if (0..LAST_COMMON_FUNCTION).contains(&function) {
        return FUNCTIONS.get(usize::try_from(function).ok()?).copied();
    }
    match symbol {
        0x21..=0x7e | 0xa0..=0xff => char::from_u32(symbol as u32).map(Key::Unicode),
        0x0100_0000..=0x0110_ffff => char::from_u32(symbol as u32 - 0x0100_0000).map(Key::Unicode),
        _ => extra(symbol),
    }
}

/// What to do when macOS has not given the permission.
fn permission_text() -> String {
    tr!(
        "macOS has not allowed OpenStentor to press keys. Open System Settings, Privacy & Security, Accessibility, and switch OpenStentor on"
    )
}

/// A connection to press keys. With `prompt`, macOS shows its own question when the permission is
/// missing; the other systems never ask.
fn connect(prompt: bool) -> Result<Enigo, String> {
    let settings = Settings { open_prompt_to_get_permissions: prompt, ..Settings::default() };
    Enigo::new(&settings).map_err(|why| match why {
        NewConError::NoPermission => permission_text(),
        other => other.to_string(),
    })
}

/// Whether this system lets an application press keys. The Linux desktop that comes here has no portal
/// for it and is an X11 one.
pub fn offered() -> bool {
    !crate::paths::is_demo()
}

/// Whether nothing stands in the way: only macOS keeps a permission to give.
pub fn allowed() -> bool {
    !cfg!(target_os = "macos") || connect(false).is_ok()
}

/// Asks for the permission now. macOS shows its question and the person answers in System Settings, so
/// the answer is for the next time; the text says where.
pub fn allow() -> Result<(), String> {
    connect(true).map(|_| ())
}

/// Presses the keys of `sequence` in order, then releases them in the opposite order.
pub fn press(sequence: &[i32]) -> Result<(), String> {
    if sequence.is_empty() {
        return Ok(());
    }
    let keys = sequence
        .iter()
        .map(|symbol| key_of(*symbol).ok_or_else(|| tr!("This key cannot be pressed on this system")))
        .collect::<Result<Vec<Key>, String>>()?;
    let _one_at_a_time = PRESSING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut enigo = connect(false)?;
    let mut pressed = Ok(());
    let mut down = 0;
    for key in &keys {
        pressed = enigo.key(*key, Direction::Press).map_err(|e| e.to_string());
        if pressed.is_err() {
            break;
        }
        down += 1;
        thread::sleep(BETWEEN);
    }
    for key in keys[..down].iter().rev() {
        let _ = enigo.key(*key, Direction::Release);
        thread::sleep(BETWEEN);
    }
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_and_named_keys_are_known_everywhere() {
        assert_eq!(key_of(0xffe3), Some(Key::Control));
        assert_eq!(key_of(0xffe1), Some(Key::Shift));
        assert_eq!(key_of(0xffe9), Some(Key::Alt));
        assert_eq!(key_of(0xffeb), Some(Key::Meta));
        assert_eq!(key_of(0xff0d), Some(Key::Return));
        assert_eq!(key_of(0xff55), Some(Key::PageUp));
        assert_eq!(key_of(0x20), Some(Key::Space));
    }

    #[test]
    fn function_keys_follow_the_x11_numbers() {
        assert_eq!(key_of(0xffbe), Some(Key::F1));
        assert_eq!(key_of(0xffc9), Some(Key::F12));
        assert_eq!(key_of(0xffd1), Some(Key::F20));
    }

    #[test]
    fn characters_are_typed_by_their_unicode() {
        assert_eq!(key_of(0x61), Some(Key::Unicode('a')));
        assert_eq!(key_of(0x31), Some(Key::Unicode('1')));
        assert_eq!(key_of(0xe9), Some(Key::Unicode('\u{e9}')));
        assert_eq!(key_of(0x0100_20ac), Some(Key::Unicode('\u{20ac}')));
    }

    #[test]
    fn what_no_key_stands_for_is_refused() {
        assert_eq!(key_of(0), None);
        assert_eq!(key_of(0x7f), None);
        assert_eq!(key_of(0xfffe), None);
    }

    #[test]
    fn every_shortcut_a_pad_can_press_has_keys() {
        use crate::chord::Chord;
        for text in ["Ctrl+Alt+Shift+Super+x", "F5", "Ctrl+Page Down", "Alt+Left", "Ctrl+Shift+M", "Space"] {
            let chord = Chord::parse(text).expect("parse");
            assert!(chord.sequence().iter().all(|symbol| key_of(*symbol).is_some()), "{text}");
        }
    }

    #[test]
    fn nothing_is_pressed_for_an_empty_sequence() {
        assert_eq!(press(&[]), Ok(()));
    }
}
