//! Global keyboard shortcuts that OpenStentor registers itself, with the `global-hotkey` crate: Windows,
//! macOS and X11 desktops that have no portal. The person chooses the keys in the settings, and they
//! are kept in the preferences, so the same shortcuts answer on every system.
//!
//! The registrations are made on the interface thread, which runs the event loop the crate needs on
//! Windows and macOS. What it hears goes to one thread that gives it to the application in order.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Once, OnceLock, PoisonError};
use std::time::Duration;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{Error, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use openstentor_i18n::tr;

use crate::chord::{Chord, Key};
use crate::platform::{Shortcut, ShortcutEvent};

/// Time the interface thread has to do what it is asked.
const ANSWER: Duration = Duration::from_secs(20);

type OnEvent = Arc<dyn Fn(ShortcutEvent) + Send + Sync>;

/// Whether this system lets the program register shortcuts.
pub fn offered() -> bool {
    true
}

/// The keys are chosen in OpenStentor, not by the desktop.
pub fn own_keys() -> bool {
    true
}

const LETTERS: [Code; 26] = [
    Code::KeyA,
    Code::KeyB,
    Code::KeyC,
    Code::KeyD,
    Code::KeyE,
    Code::KeyF,
    Code::KeyG,
    Code::KeyH,
    Code::KeyI,
    Code::KeyJ,
    Code::KeyK,
    Code::KeyL,
    Code::KeyM,
    Code::KeyN,
    Code::KeyO,
    Code::KeyP,
    Code::KeyQ,
    Code::KeyR,
    Code::KeyS,
    Code::KeyT,
    Code::KeyU,
    Code::KeyV,
    Code::KeyW,
    Code::KeyX,
    Code::KeyY,
    Code::KeyZ,
];

const DIGITS: [Code; 10] = [
    Code::Digit0,
    Code::Digit1,
    Code::Digit2,
    Code::Digit3,
    Code::Digit4,
    Code::Digit5,
    Code::Digit6,
    Code::Digit7,
    Code::Digit8,
    Code::Digit9,
];

const FUNCTIONS: [Code; 24] = [
    Code::F1,
    Code::F2,
    Code::F3,
    Code::F4,
    Code::F5,
    Code::F6,
    Code::F7,
    Code::F8,
    Code::F9,
    Code::F10,
    Code::F11,
    Code::F12,
    Code::F13,
    Code::F14,
    Code::F15,
    Code::F16,
    Code::F17,
    Code::F18,
    Code::F19,
    Code::F20,
    Code::F21,
    Code::F22,
    Code::F23,
    Code::F24,
];

/// The keys of the main block that are signs, by the key that bears them on a US keyboard.
const SIGNS: [(char, Code); 11] = [
    ('-', Code::Minus),
    ('=', Code::Equal),
    ('[', Code::BracketLeft),
    (']', Code::BracketRight),
    ('\\', Code::Backslash),
    (';', Code::Semicolon),
    ('\'', Code::Quote),
    (',', Code::Comma),
    ('.', Code::Period),
    ('/', Code::Slash),
    ('`', Code::Backquote),
];

const NAMED: [(&str, Code); 19] = [
    ("Space", Code::Space),
    ("Enter", Code::Enter),
    ("Tab", Code::Tab),
    ("Escape", Code::Escape),
    ("Backspace", Code::Backspace),
    ("Delete", Code::Delete),
    ("Insert", Code::Insert),
    ("Home", Code::Home),
    ("End", Code::End),
    ("Page Up", Code::PageUp),
    ("Page Down", Code::PageDown),
    ("Left", Code::ArrowLeft),
    ("Up", Code::ArrowUp),
    ("Right", Code::ArrowRight),
    ("Down", Code::ArrowDown),
    ("Menu", Code::ContextMenu),
    ("Pause", Code::Pause),
    ("Scroll Lock", Code::ScrollLock),
    ("Print Screen", Code::PrintScreen),
];

/// The key of the crate that a shortcut's key stands for; `None` for one the crate has no name for,
/// such as a letter with an accent.
pub fn code_of(key: &Key) -> Option<Code> {
    match key {
        Key::Char(c) if c.is_ascii_lowercase() => Some(LETTERS[usize::from(*c as u8 - b'a')]),
        Key::Char(c) if c.is_ascii_digit() => Some(DIGITS[usize::from(*c as u8 - b'0')]),
        Key::Char(c) => SIGNS.iter().find(|(sign, _)| sign == c).map(|(_, code)| *code),
        Key::Named(name) => {
            if let Some((_, code)) = NAMED.iter().find(|(word, _)| word == name) {
                return Some(*code);
            }
            let number: usize = name.strip_prefix('F')?.parse().ok()?;
            FUNCTIONS.get(number.checked_sub(1)?).copied()
        }
    }
}

/// The modifiers of the crate for those a shortcut holds.
pub fn modifiers_of(chord: &Chord) -> Modifiers {
    let held = chord.modifiers;
    let mut modifiers = Modifiers::empty();
    for (on, flag) in [
        (held.ctrl, Modifiers::CONTROL),
        (held.alt, Modifiers::ALT),
        (held.shift, Modifiers::SHIFT),
        (held.meta, Modifiers::META),
    ] {
        if on {
            modifiers |= flag;
        }
    }
    modifiers
}

/// The shortcut as the crate registers it, or what is wrong with it.
pub fn hotkey_of(text: &str) -> Result<HotKey, String> {
    let chord = Chord::parse(text).map_err(|_| tr!("{keys} is not a shortcut", keys = text))?;
    if !chord.is_global_safe() {
        return Err(tr!(
            "{keys} would take a key from every program: add Ctrl, Alt or Super",
            keys = chord.shown()
        ));
    }
    let code = code_of(&chord.key)
        .ok_or_else(|| tr!("{keys} cannot be a global shortcut on this system", keys = chord.shown()))?;
    Ok(HotKey::new(Some(modifiers_of(&chord)), code))
}

/// One shortcut ready to register.
#[derive(Debug, PartialEq, Eq)]
struct Planned {
    id: String,
    keys: String,
    hotkey: HotKey,
}

/// What to register for the shortcuts that have keys; the others stay without. Two shortcuts with the same
/// keys are refused, so that neither silently wins.
fn plan(wanted: &[Shortcut]) -> Result<Vec<Planned>, String> {
    let mut planned: Vec<(Planned, &str)> = Vec::new();
    for shortcut in wanted {
        let Some(text) = shortcut.key.as_deref().filter(|text| !text.trim().is_empty()) else { continue };
        let hotkey = hotkey_of(text)?;
        if let Some((_, other)) = planned.iter().find(|(p, _)| p.hotkey.id() == hotkey.id()) {
            return Err(tr!(
                "The same keys are chosen for {first} and {second}",
                first = other,
                second = shortcut.description.as_str()
            ));
        }
        let keys = Chord::parse(text).map(|chord| chord.text()).unwrap_or_else(|_| text.to_string());
        planned.push((Planned { id: shortcut.id.clone(), keys, hotkey }, shortcut.description.as_str()));
    }
    Ok(planned.into_iter().map(|(p, _)| p).collect())
}

/// What an event of the crate says to the application, kept for the session in use.
#[derive(Default)]
struct Routes {
    generation: u64,
    names: HashMap<u32, String>,
    on_event: Option<OnEvent>,
}

static ROUTES: LazyLock<Mutex<Routes>> = LazyLock::new(Mutex::default);
static GENERATIONS: AtomicU64 = AtomicU64::new(1);
static HANDLER: Once = Once::new();
static HEARD: OnceLock<Sender<(OnEvent, ShortcutEvent)>> = OnceLock::new();

fn routes() -> MutexGuard<'static, Routes> {
    ROUTES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Gives what the crate heard to the application, in order, away from the interface thread.
fn deliver(event: GlobalHotKeyEvent) {
    let (name, on_event) = {
        let routes = routes();
        let (Some(name), Some(on_event)) = (routes.names.get(&event.id), routes.on_event.clone()) else {
            return;
        };
        (name.clone(), on_event)
    };
    let heard = match event.state {
        HotKeyState::Pressed => ShortcutEvent::Pressed(name),
        HotKeyState::Released => ShortcutEvent::Released(name),
    };
    let sender = HEARD.get_or_init(|| {
        let (tell, told) = mpsc::channel::<(OnEvent, ShortcutEvent)>();
        std::thread::spawn(move || {
            for (on_event, event) in told {
                on_event(event);
            }
        });
        tell
    });
    let _ = sender.send((on_event, heard));
}

thread_local! {
    static MANAGER: RefCell<Option<GlobalHotKeyManager>> = const { RefCell::new(None) };
}

/// Runs `job` on the interface thread and waits for what it gives. Never call it from that thread.
fn on_interface<R: Send + 'static>(job: impl FnOnce() -> R + Send + 'static) -> Result<R, String> {
    let (tell, told) = mpsc::channel();
    slint::invoke_from_event_loop(move || {
        let _ = tell.send(job());
    })
    .map_err(|_| tr!("the window is not running"))?;
    told.recv_timeout(ANSWER).map_err(|_| tr!("the system did not answer"))
}

fn with_manager<R>(job: impl FnOnce(&GlobalHotKeyManager) -> R) -> Result<R, String> {
    MANAGER.with(|cell| {
        let mut manager = cell.borrow_mut();
        if manager.is_none() {
            *manager = Some(GlobalHotKeyManager::new().map_err(|e| e.to_string())?);
        }
        manager.as_ref().map(job).ok_or_else(|| tr!("the system gave no way to register shortcuts"))
    })
}

fn failure(error: &Error, planned: &Planned) -> String {
    match error {
        Error::AlreadyRegistered(_) => {
            tr!("{keys} is already used by another program", keys = planned.keys.as_str())
        }
        other => tr!(
            "{keys} could not be registered: {why}",
            keys = planned.keys.as_str(),
            why = other.to_string()
        ),
    }
}

/// Registers all of them, or none.
fn register(planned: Vec<Planned>) -> Result<Vec<Planned>, String> {
    on_interface(move || {
        with_manager(|manager| {
            for (done, one) in planned.iter().enumerate() {
                if let Err(error) = manager.register(one.hotkey) {
                    for earlier in &planned[..done] {
                        let _ = manager.unregister(earlier.hotkey);
                    }
                    return Err(failure(&error, one));
                }
            }
            Ok(())
        })?
        .map(|()| planned)
    })?
}

/// Gives the keys back, without waiting.
fn release(hotkeys: Vec<HotKey>) {
    let _ = slint::invoke_from_event_loop(move || {
        let _ = with_manager(|manager| {
            for hotkey in hotkeys {
                let _ = manager.unregister(hotkey);
            }
        });
    });
}

/// The shortcuts of this application, until they are closed.
pub struct Session {
    wanted: Vec<Shortcut>,
    generation: u64,
    held: Mutex<Vec<HotKey>>,
}

/// Starts listening. Nothing is registered before [`Session::bind`].
pub fn open(wanted: Vec<Shortcut>, on_event: OnEvent) -> Result<Session, String> {
    HANDLER.call_once(|| GlobalHotKeyEvent::set_event_handler(Some(deliver)));
    let generation = GENERATIONS.fetch_add(1, Ordering::Relaxed);
    let mut routes = routes();
    *routes = Routes { generation, names: HashMap::new(), on_event: Some(on_event) };
    Ok(Session { wanted, generation, held: Mutex::default() })
}

impl Session {
    /// Registers the shortcuts that have keys and tells which keys each has. Waits for the interface
    /// thread, so it is not for that thread. One that cannot be registered leaves all the others
    /// unregistered, with the reason.
    pub fn bind(&self) -> Result<Vec<(String, String)>, String> {
        let planned = register(plan(&self.wanted)?)?;
        let mut routes = routes();
        if routes.generation == self.generation {
            routes.names = planned.iter().map(|p| (p.hotkey.id(), p.id.clone())).collect();
        }
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) =
            planned.iter().map(|p| p.hotkey).collect();
        Ok(planned.into_iter().map(|p| (p.id, p.keys)).collect())
    }

    /// Gives the keys back and stops listening.
    pub fn close(&self) {
        {
            let mut routes = routes();
            if routes.generation == self.generation {
                *routes = Routes { generation: routes.generation, ..Routes::default() };
            }
        }
        let held = std::mem::take(&mut *self.held.lock().unwrap_or_else(PoisonError::into_inner));
        release(held);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted(id: &str, key: Option<&str>) -> Shortcut {
        Shortcut { id: id.into(), description: id.to_uppercase(), key: key.map(str::to_string) }
    }

    #[test]
    fn letters_digits_and_signs_have_their_keys() {
        assert_eq!(code_of(&Key::Char('a')), Some(Code::KeyA));
        assert_eq!(code_of(&Key::Char('z')), Some(Code::KeyZ));
        assert_eq!(code_of(&Key::Char('0')), Some(Code::Digit0));
        assert_eq!(code_of(&Key::Char('9')), Some(Code::Digit9));
        assert_eq!(code_of(&Key::Char(';')), Some(Code::Semicolon));
        assert_eq!(code_of(&Key::Char('\u{e9}')), None);
        assert_eq!(code_of(&Key::Char('+')), None);
    }

    #[test]
    fn named_keys_and_function_keys_have_their_keys() {
        let named = |name: &str| code_of(&Key::Named(name.into()));
        assert_eq!(named("Page Down"), Some(Code::PageDown));
        assert_eq!(named("Left"), Some(Code::ArrowLeft));
        assert_eq!(named("Menu"), Some(Code::ContextMenu));
        assert_eq!(named("F1"), Some(Code::F1));
        assert_eq!(named("F13"), Some(Code::F13));
        assert_eq!(named("F24"), Some(Code::F24));
        assert_eq!(named("F25"), None);
        assert_eq!(named("F0"), None);
        assert_eq!(named("Nothing"), None);
    }

    #[test]
    fn every_key_a_shortcut_can_have_is_known_or_refused_plainly() {
        for name in ["Space", "Enter", "Tab", "Escape", "Backspace", "Delete", "Pause", "Print Screen"] {
            assert!(code_of(&Key::Named(name.into())).is_some(), "{name}");
        }
    }

    #[test]
    fn a_text_becomes_modifiers_and_a_key() {
        let hotkey = hotkey_of("Ctrl+Alt+Shift+Super+m").expect("hotkey");
        assert_eq!(hotkey.key, Code::KeyM);
        assert_eq!(hotkey.mods, Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT | Modifiers::META);
        assert_eq!(hotkey_of("F5").expect("f5").mods, Modifiers::empty());
        assert_eq!(hotkey_of("ctrl+alt+space").expect("space").key, Code::Space);
    }

    #[test]
    fn a_text_that_is_no_global_shortcut_is_refused() {
        assert!(hotkey_of("").is_err());
        assert!(hotkey_of("Ctrl+").is_err());
        assert!(hotkey_of("M").is_err(), "a lone letter");
        assert!(hotkey_of("Shift+M").is_err(), "Shift alone does not make it safe");
        assert!(hotkey_of("Ctrl+\u{e9}").is_err(), "a letter the crate has no key for");
    }

    #[test]
    fn only_the_shortcuts_with_keys_are_planned() {
        let list = [wanted("record", Some("Ctrl+Alt+R")), wanted("marker", None), wanted("mute", Some("  "))];
        let planned = plan(&list).expect("plan");
        assert_eq!(planned.len(), 1);
        assert_eq!((planned[0].id.as_str(), planned[0].keys.as_str()), ("record", "Ctrl+Alt+R"));
    }

    #[test]
    fn the_text_of_the_keys_is_the_canonical_one() {
        let planned = plan(&[wanted("record", Some("alt+CTRL+r"))]).expect("plan");
        assert_eq!(planned[0].keys, "Ctrl+Alt+R");
    }

    #[test]
    fn the_same_keys_for_two_shortcuts_are_refused() {
        let list = [wanted("record", Some("Ctrl+Alt+R")), wanted("marker", Some("alt+ctrl+r"))];
        let why = plan(&list).expect_err("two shortcuts, one key");
        assert!(why.contains("RECORD") && why.contains("MARKER"), "{why}");
    }

    #[test]
    fn one_wrong_key_stops_the_plan() {
        let list = [wanted("record", Some("Ctrl+Alt+R")), wanted("marker", Some("M"))];
        assert!(plan(&list).is_err());
    }
}
