//! Pressing keys for a pad of the console, through the RemoteDesktop portal, which GNOME and KDE
//! offer. The desktop asks the person once; the token it gives back is kept so that the next
//! start is not asked again. Nothing is pressed without that permission, nor long after the pad was
//! pressed, when another window may have taken the place of the one the keys were for.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use openstentor_i18n::tr;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, Value};

use super::portal_shortcuts::{ANSWER, CHOICE, DESTINATION, NoAnswer, PATH, ask, connect, token, wrong};
use crate::{paths, platform};

const INTERFACE: &str = "org.freedesktop.portal.RemoteDesktop";
const SESSION: &str = "org.freedesktop.portal.Session";
/// The bit of the keyboard in the device types of the portal.
const KEYBOARD: u32 = 1;
/// The permission stays until the person withdraws it.
const UNTIL_REVOKED: u32 = 2;
const TOKEN_FILE: &str = "keyboard-token";
/// Time between two events, so that the desktop sees them in order.
const BETWEEN: Duration = Duration::from_millis(12);
/// Longest time between the press of the pad and the one of the keys; a later press is dropped.
const LATE: Duration = Duration::from_secs(1);

/// A session of the portal, open for as long as the desktop keeps it.
struct Open {
    connection: Connection,
    handle: OwnedObjectPath,
    closed: Arc<AtomicBool>,
}

/// Held for as long as the desktop asks the person, which can be minutes.
static OPEN: Mutex<Option<Open>> = Mutex::new(None);
/// Whether [`OPEN`] holds a session in use, for those who cannot wait.
static READY: AtomicBool = AtomicBool::new(false);

fn lock() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// [`lock`], given up when the keys would come too late after `asked`.
fn lock_in_time(asked: Instant) -> Option<MutexGuard<'static, Option<Open>>> {
    loop {
        match OPEN.try_lock() {
            Ok(open) => return Some(open),
            Err(TryLockError::Poisoned(open)) => return Some(open.into_inner()),
            Err(TryLockError::WouldBlock) if asked.elapsed() < LATE => thread::sleep(BETWEEN),
            Err(TryLockError::WouldBlock) => return None,
        }
    }
}

fn token_path() -> PathBuf {
    paths::state_dir().join(TOKEN_FILE)
}

fn saved_token() -> Option<String> {
    fs::read_to_string(token_path()).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Keeps the token in a file that only the user can read, whatever the rights of the one before.
fn keep_token(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let partial = path.with_extension("new");
    let _ = fs::remove_file(&partial);
    platform::create_private(&partial)?.write_all(text.as_bytes())?;
    fs::rename(&partial, path)
}

/// The desktop no longer takes the token, so the person is to be asked again.
fn forget_token() {
    let _ = fs::remove_file(token_path());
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

/// Whether the person has already allowed it, or a session is open. Never waits for the desktop.
pub fn allowed() -> bool {
    READY.load(Ordering::Relaxed) || saved_token().is_some()
}

fn close(open: &Open) {
    READY.store(false, Ordering::Relaxed);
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

fn begin(connection: &Connection, limit: Duration) -> Result<Open, NoAnswer> {
    let portal = Proxy::new(connection, DESTINATION, PATH, INTERFACE).map_err(wrong)?;
    let types: u32 = portal.get_property("AvailableDeviceTypes").map_err(wrong)?;
    if types & KEYBOARD == 0 {
        return Err(tr!("This desktop does not let an application press keys.").into());
    }
    let (first, second) = (token("keys_create"), token("keys_session"));
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(first.clone()));
    options.insert("session_handle_token", Value::from(second));
    let results = ask(connection, INTERFACE, "CreateSession", &first, &(options,), ANSWER)
        .map_err(|why| NoAnswer::Broken(why.into()))?;
    let handle = text(&results, "session_handle").ok_or_else(|| wrong(tr!("the portal gave no session")))?;
    let handle = OwnedObjectPath::try_from(handle).map_err(wrong)?;

    let closed = Arc::new(AtomicBool::new(false));
    let session = Proxy::new(connection, DESTINATION, handle.as_str().to_string(), SESSION).map_err(wrong)?;
    let mut signals = session.receive_signal("Closed").map_err(wrong)?;
    let flag = closed.clone();
    thread::spawn(move || {
        if signals.next().is_some() {
            flag.store(true, Ordering::Relaxed);
            READY.store(false, Ordering::Relaxed);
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
    let results =
        ask(connection, INTERFACE, "Start", &starting, &(&handle, "", options), limit).map_err(|why| {
            match why {
                NoAnswer::Late(text) => NoAnswer::Refused(text),
                why => why,
            }
        })?;
    if number(&results, "devices").is_some_and(|devices| devices & KEYBOARD == 0) {
        return Err(NoAnswer::Refused(tr!("The desktop did not allow the keyboard.")));
    }
    match text(&results, "restore_token") {
        Some(next) if keep_token(&token_path(), &next).is_ok() => {}
        _ => forget_token(),
    }
    Ok(Open { connection: connection.clone(), handle, closed })
}

/// Opens a session, which the desktop asks the person about unless a token says that it already
/// did. A refusal, or a question nobody answers, ends the permission: the pad offers to ask again.
fn open_session(limit: Duration) -> Result<Open, String> {
    let connection = connect()?;
    let open = begin(&connection, limit).map_err(|why| {
        if matches!(why, NoAnswer::Refused(_)) {
            forget_token();
        }
        let _ = connection.close();
        String::from(why)
    })?;
    READY.store(!open.closed.load(Ordering::Relaxed), Ordering::Relaxed);
    Ok(open)
}

/// Asks the desktop for the permission now. It shows its own dialog the first time and waits for
/// the answer, so this is not for the interface thread.
pub fn allow() -> Result<(), String> {
    let mut open = lock();
    if open.as_ref().is_some_and(|o| !o.closed.load(Ordering::Relaxed)) {
        READY.store(true, Ordering::Relaxed);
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
/// permission given before, or while the desktop is asking for it, it presses nothing and says so.
pub fn press(sequence: &[i32]) -> Result<(), String> {
    if sequence.is_empty() {
        return Ok(());
    }
    let asked = Instant::now();
    let mut last = Err(tr!("The desktop did not answer."));
    let Some(mut open) = lock_in_time(asked) else { return last };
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
        if asked.elapsed() >= LATE {
            return last;
        }
        last = send(session, sequence);
        if last.is_ok() {
            return last;
        }
        close(session);
        *open = None;
    }
    last
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn the_token_is_kept_for_the_user_only() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("state").join(TOKEN_FILE);
        let mode = || fs::metadata(&path).expect("file").permissions().mode() & 0o777;
        keep_token(&path, "first").expect("keep");
        assert_eq!((fs::read_to_string(&path).expect("read").as_str(), mode()), ("first", 0o600));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644))
            .expect("as an earlier version wrote it");
        fs::write(path.with_extension("new"), "left behind").expect("write");
        keep_token(&path, "second").expect("keep");
        assert_eq!((fs::read_to_string(&path).expect("read").as_str(), mode()), ("second", 0o600));
    }

    #[test]
    fn keys_that_would_come_too_late_are_dropped() {
        let held = lock();
        let asked = Instant::now();
        allowed();
        assert!(asked.elapsed() < LATE, "the page never waits for the desktop");
        assert!(lock_in_time(asked).is_none());
        assert!(asked.elapsed() >= LATE);
        drop(held);
        assert!(lock_in_time(asked).is_some(), "the next press goes through");
    }
}
