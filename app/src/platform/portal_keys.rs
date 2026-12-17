//! Pressing keys for a pad of the console, through the RemoteDesktop portal, which GNOME and KDE
//! offer. The desktop asks the person once; the token it gives back is kept so that the next
//! start is not asked again. Nothing is pressed without that permission.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use openstentor_i18n::tr;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, Value};

use super::shortcuts::{ANSWER, CHOICE, DESTINATION, PATH, ask, connect, token, wrong};
use crate::paths;

const INTERFACE: &str = "org.freedesktop.portal.RemoteDesktop";
const SESSION: &str = "org.freedesktop.portal.Session";
/// The bit of the keyboard in the device types of the portal.
const KEYBOARD: u32 = 1;
/// The permission stays until the person withdraws it.
const UNTIL_REVOKED: u32 = 2;
const TOKEN_FILE: &str = "keyboard-token";
/// Time between two events, so that the desktop sees them in order.
const BETWEEN: Duration = Duration::from_millis(12);

/// A session of the portal, open for as long as the desktop keeps it.
struct Open {
    connection: Connection,
    handle: OwnedObjectPath,
    closed: Arc<AtomicBool>,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn token_path() -> PathBuf {
    paths::state_dir().join(TOKEN_FILE)
}

fn saved_token() -> Option<String> {
    fs::read_to_string(token_path()).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

fn keep_token(text: &str) {
    let _ = fs::create_dir_all(paths::state_dir());
    let _ = fs::write(token_path(), text);
}

/// Whether the desktop offers to press keys for an application. Never in a demonstration.
pub fn offered() -> bool {
    if paths::is_demo() {
        return false;
    }
    let Ok(connection) = connect() else { return false };
    let Ok(portal) = Proxy::new(&connection, DESTINATION, PATH, INTERFACE) else { return false };
    portal.get_property::<u32>("AvailableDeviceTypes").is_ok_and(|types| types & KEYBOARD != 0)
}

/// Whether the person has already allowed it, or a session is open.
pub fn allowed() -> bool {
    lock().as_ref().is_some_and(|o| !o.closed.load(Ordering::Relaxed)) || saved_token().is_some()
}

fn close(open: &Open) {
    if let Ok(session) = Proxy::new(&open.connection, DESTINATION, open.handle.as_str().to_string(), SESSION)
    {
        let _ = session.call_noreply("Close", &());
    }
    let _ = open.connection.clone().close();
}

fn number(results: &HashMap<String, zbus::zvariant::OwnedValue>, key: &str) -> Option<u32> {
    results.get(key).and_then(|v| v.try_clone().ok()).and_then(|v| u32::try_from(v).ok())
}

fn text(results: &HashMap<String, zbus::zvariant::OwnedValue>, key: &str) -> Option<String> {
    results.get(key).and_then(|v| v.try_clone().ok()).and_then(|v| String::try_from(v).ok())
}

fn begin(connection: &Connection, limit: Duration) -> Result<Open, String> {
    let portal = Proxy::new(connection, DESTINATION, PATH, INTERFACE).map_err(wrong)?;
    let types: u32 = portal.get_property("AvailableDeviceTypes").map_err(wrong)?;
    if types & KEYBOARD == 0 {
        return Err(tr!("This desktop does not let an application press keys."));
    }
    let (first, second) = (token("keys_create"), token("keys_session"));
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(first.clone()));
    options.insert("session_handle_token", Value::from(second));
    let results = ask(connection, INTERFACE, "CreateSession", &first, &(options,), ANSWER)?;
    let handle = text(&results, "session_handle").ok_or_else(|| wrong("the portal gave no session"))?;
    let handle = OwnedObjectPath::try_from(handle).map_err(wrong)?;

    let closed = Arc::new(AtomicBool::new(false));
    let session = Proxy::new(connection, DESTINATION, handle.as_str().to_string(), SESSION).map_err(wrong)?;
    let mut signals = session.receive_signal("Closed").map_err(wrong)?;
    let flag = closed.clone();
    thread::spawn(move || {
        if signals.next().is_some() {
            flag.store(true, Ordering::Relaxed);
        }
    });

    let selecting = token("keys_select");
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(selecting.clone()));
    options.insert("types", Value::from(KEYBOARD));
    options.insert("persist_mode", Value::from(UNTIL_REVOKED));
    if let Some(saved) = saved_token() {
        options.insert("restore_token", Value::from(saved));
    }
    ask(connection, INTERFACE, "SelectDevices", &selecting, &(&handle, options), ANSWER)?;

    let starting = token("keys_start");
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(starting.clone()));
    let results = ask(connection, INTERFACE, "Start", &starting, &(&handle, "", options), limit)?;
    if number(&results, "devices").is_some_and(|devices| devices & KEYBOARD == 0) {
        return Err(tr!("The desktop did not allow the keyboard."));
    }
    if let Some(next) = text(&results, "restore_token") {
        keep_token(&next);
    }
    Ok(Open { connection: connection.clone(), handle, closed })
}

fn open_session(limit: Duration) -> Result<Open, String> {
    let connection = connect()?;
    begin(&connection, limit).inspect_err(|_| {
        let _ = connection.close();
    })
}

/// Asks the desktop for the permission now. It shows its own dialog the first time and waits for
/// the answer, so this is not for the interface thread.
pub fn allow() -> Result<(), String> {
    let mut open = lock();
    if open.as_ref().is_some_and(|o| !o.closed.load(Ordering::Relaxed)) {
        return Ok(());
    }
    *open = Some(open_session(CHOICE)?);
    Ok(())
}

fn send(open: &Open, sequence: &[i32]) -> Result<(), String> {
    let portal = Proxy::new(&open.connection, DESTINATION, PATH, INTERFACE).map_err(wrong)?;
    let event = |symbol: i32, state: u32| -> Result<(), String> {
        let options: HashMap<&str, Value<'_>> = HashMap::new();
        let body = (&open.handle, options, symbol, state);
        portal.call::<_, _, ()>("NotifyKeyboardKeysym", &body).map_err(wrong)
    };
    let mut pressed = Ok(());
    for symbol in sequence {
        pressed = event(*symbol, 1);
        if pressed.is_err() {
            break;
        }
        thread::sleep(BETWEEN);
    }
    for symbol in sequence.iter().rev() {
        let _ = event(*symbol, 0);
        thread::sleep(BETWEEN);
    }
    pressed
}

/// Presses the keys of `sequence` in order, then releases them in the opposite order. Without a
/// permission given before, it presses nothing and says so.
pub fn press(sequence: &[i32]) -> Result<(), String> {
    if sequence.is_empty() {
        return Ok(());
    }
    let mut open = lock();
    let mut last = Err(tr!("The desktop did not answer."));
    for _ in 0..2 {
        if open.as_ref().is_none_or(|o| o.closed.load(Ordering::Relaxed)) {
            if saved_token().is_none() {
                return Err(tr!(
                    "The desktop was never asked: open the pad on the Pads page and choose Allow pressing keys."
                ));
            }
            *open = Some(open_session(ANSWER)?);
        }
        let Some(session) = open.as_ref() else { continue };
        last = send(session, sequence);
        if last.is_ok() {
            return last;
        }
        close(session);
        *open = None;
    }
    last
}
