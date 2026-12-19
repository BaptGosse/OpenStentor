//! Global keyboard shortcuts through the GlobalShortcuts portal, which GNOME (from 48) and KDE
//! offer on Wayland. The person chooses the keys in the dialog of the desktop; OpenStentor only
//! says what each shortcut does and is told when one is pressed.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use openstentor_i18n::tr;
use zbus::blocking::{Connection, Proxy, connection};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::background::APP_ID;
use crate::platform::{Shortcut, ShortcutEvent};

pub(super) const DESTINATION: &str = "org.freedesktop.portal.Desktop";
pub(super) const PATH: &str = "/org/freedesktop/portal/desktop";
const INTERFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST: &str = "org.freedesktop.portal.Request";
const SESSION: &str = "org.freedesktop.portal.Session";
/// Time the portal has to answer what it answers by itself.
pub(super) const ANSWER: Duration = Duration::from_secs(20);
/// Time the person has to choose the keys in the dialog of the desktop.
pub(super) const CHOICE: Duration = Duration::from_secs(10 * 60);

static TOKENS: AtomicU32 = AtomicU32::new(1);

pub(super) fn wrong(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Why a request gave nothing.
#[derive(Debug)]
pub(super) enum NoAnswer {
    /// The person or the desktop said no.
    Refused(String),
    /// Nothing came back in the time given.
    Late(String),
    Broken(String),
}

impl From<String> for NoAnswer {
    fn from(why: String) -> NoAnswer {
        NoAnswer::Broken(why)
    }
}

impl From<NoAnswer> for String {
    fn from(why: NoAnswer) -> String {
        match why {
            NoAnswer::Refused(text) | NoAnswer::Late(text) | NoAnswer::Broken(text) => text,
        }
    }
}

pub(super) fn token(what: &str) -> String {
    format!("openstentor_{what}_{}", TOKENS.fetch_add(1, Ordering::Relaxed))
}

/// A connection of its own for each session: closing it ends everything that listens on it.
pub(super) fn connect() -> Result<Connection, String> {
    connection::Builder::session().and_then(|b| b.method_timeout(ANSWER).build()).map_err(wrong)
}

/// Whether the desktop offers the portal.
pub fn offered() -> bool {
    let Ok(connection) = connect() else { return false };
    Proxy::new(&connection, DESTINATION, PATH, INTERFACE)
        .and_then(|proxy| proxy.get_property::<u32>("version"))
        .is_ok()
}

/// Whether the keys are chosen in OpenStentor: with the portal, the desktop chooses them.
pub fn own_keys() -> bool {
    false
}

/// The shortcuts of this application as the portal knows them, until they are closed.
pub struct Session {
    connection: Connection,
    handle: OwnedObjectPath,
    wanted: Vec<Shortcut>,
}

/// Where the answer to a request is sent: the portal builds the path from the name of the caller
/// and the token it gave.
fn request_path(connection: &Connection, token: &str) -> Result<String, String> {
    let name = connection.unique_name().ok_or_else(|| wrong(tr!("the session bus gave no name")))?;
    let sender = name.as_str().trim_start_matches(':').replace('.', "_");
    Ok(format!("/org/freedesktop/portal/desktop/request/{sender}/{token}"))
}

/// Calls `method` of `interface` and waits at most `limit` for the `Response` that follows. The
/// listener is ready before the call, so that a quick answer is not missed.
pub(super) fn ask<B>(
    connection: &Connection,
    interface: &str,
    method: &str,
    token: &str,
    body: &B,
    limit: Duration,
) -> Result<HashMap<String, OwnedValue>, NoAnswer>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let path = request_path(connection, token)?;
    let request = Proxy::new(connection, DESTINATION, path, REQUEST).map_err(wrong)?;
    let mut answers = request.receive_signal("Response").map_err(wrong)?;
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(message) = answers.next() {
            let _ = tell.send(message);
        }
    });
    let portal = Proxy::new(connection, DESTINATION, PATH, interface.to_string()).map_err(wrong)?;
    let _: OwnedObjectPath = portal.call(method, body).map_err(wrong)?;
    let message = told.recv_timeout(limit).map_err(|e| {
        let text = wrong(tr!("the portal did not answer"));
        if e == RecvTimeoutError::Timeout {
            let _ = request.call_noreply("Close", &());
            return NoAnswer::Late(text);
        }
        NoAnswer::Broken(text)
    })?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = message.body().deserialize().map_err(wrong)?;
    match code {
        0 => Ok(results),
        1 => Err(NoAnswer::Refused("cancelled".into())),
        _ => Err(NoAnswer::Refused(tr!("the desktop refused"))),
    }
}

/// The key of each shortcut in a list the portal gave, as the desktop writes it; empty for a
/// shortcut that has none.
fn keys_of(list: Vec<(String, HashMap<String, OwnedValue>)>) -> Vec<(String, String)> {
    list.into_iter()
        .map(|(id, details)| {
            let key = details
                .get("trigger_description")
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| String::try_from(v).ok())
                .unwrap_or_default();
            (id, key)
        })
        .collect()
}

fn keys_in(results: &HashMap<String, OwnedValue>) -> Vec<(String, String)> {
    let list = results.get("shortcuts").and_then(|v| v.try_clone().ok());
    let list: Vec<(String, HashMap<String, OwnedValue>)> =
        list.and_then(|v| v.try_into().ok()).unwrap_or_default();
    keys_of(list)
}

/// Lets the portal know which application this is when it was not started by the desktop's own
/// launcher, which it learns from. A Flatpak is known already.
fn introduce(connection: &Connection) {
    if std::path::Path::new("/.flatpak-info").exists() {
        return;
    }
    let registry = Proxy::new(
        connection,
        DESTINATION,
        "/org/freedesktop/host/portal/Registry",
        "org.freedesktop.host.portal.Registry",
    );
    if let Ok(registry) = registry {
        let options: HashMap<&str, Value<'_>> = HashMap::new();
        let _ = registry.call_noreply("Register", &(APP_ID, options));
    }
}

type OnEvent = Arc<dyn Fn(ShortcutEvent) + Send + Sync>;

/// Opens a session with the portal and listens to it. `on_event` runs on another thread. A portal that
/// does not answer, or a session that cannot be opened, leaves nothing behind.
pub fn open(wanted: Vec<Shortcut>, on_event: OnEvent) -> Result<Session, String> {
    let connection = connect()?;
    match start(&connection, on_event) {
        Ok(handle) => Ok(Session { connection, handle, wanted }),
        Err(why) => {
            let _ = connection.close();
            Err(why)
        }
    }
}

/// Tells when the portal stops or is replaced: the sessions it had are gone with it.
fn watch_portal(connection: &Connection, on_event: OnEvent) -> Result<(), String> {
    let portal = Proxy::new(connection, DESTINATION, PATH, INTERFACE).map_err(wrong)?;
    let mut owners = portal.receive_owner_changed().map_err(wrong)?;
    let connection = connection.clone();
    std::thread::spawn(move || {
        if owners.next().is_some() {
            on_event(ShortcutEvent::Restarted);
            let _ = connection.close();
        }
    });
    Ok(())
}

/// Tells when the desktop closes the session `handle`.
fn watch_session(connection: &Connection, handle: &OwnedObjectPath, on_event: OnEvent) -> Result<(), String> {
    let session = Proxy::new(connection, DESTINATION, handle.as_str().to_string(), SESSION).map_err(wrong)?;
    let mut closed = session.receive_signal("Closed").map_err(wrong)?;
    let connection = connection.clone();
    std::thread::spawn(move || {
        if closed.next().is_some() {
            on_event(ShortcutEvent::Closed);
            let _ = connection.close();
        }
    });
    Ok(())
}

fn start(connection: &Connection, on_event: OnEvent) -> Result<OwnedObjectPath, String> {
    introduce(connection);
    let portal = Proxy::new(connection, DESTINATION, PATH, INTERFACE).map_err(wrong)?;
    let signals = portal.receive_all_signals().map_err(wrong)?;
    let tell = on_event.clone();
    std::thread::spawn(move || {
        for message in signals {
            let header = message.header();
            let Some(member) = header.member() else { continue };
            match member.as_str() {
                pressed @ ("Activated" | "Deactivated") => {
                    let body = message
                        .body()
                        .deserialize::<(OwnedObjectPath, String, u64, HashMap<String, OwnedValue>)>();
                    if let Ok((_, id, _, _)) = body {
                        tell(if pressed == "Activated" {
                            ShortcutEvent::Pressed(id)
                        } else {
                            ShortcutEvent::Released(id)
                        });
                    }
                }
                "ShortcutsChanged" => {
                    let body = message
                        .body()
                        .deserialize::<(OwnedObjectPath, Vec<(String, HashMap<String, OwnedValue>)>)>();
                    if let Ok((_, list)) = body {
                        tell(ShortcutEvent::Keys(keys_of(list)));
                    }
                }
                _ => {}
            }
        }
    });
    let (first, second) = (token("create"), token("session"));
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    options.insert("handle_token", Value::from(first.clone()));
    options.insert("session_handle_token", Value::from(second));
    let results = ask(connection, INTERFACE, "CreateSession", &first, &(options,), ANSWER)?;
    let handle: String = results
        .get("session_handle")
        .and_then(|v| v.try_clone().ok())
        .and_then(|v| String::try_from(v).ok())
        .ok_or_else(|| wrong(tr!("the portal gave no session")))?;
    let handle = OwnedObjectPath::try_from(handle).map_err(wrong)?;
    watch_session(connection, &handle, on_event.clone())?;
    watch_portal(connection, on_event)?;
    Ok(handle)
}

impl Session {
    /// Tells the portal the shortcuts, which makes the desktop ask for the keys of those that have
    /// none. A session takes them once. Waits for the person to answer the dialog, so it is not for
    /// the interface thread; closing the session ends the wait.
    pub fn bind(&self) -> Result<Vec<(String, String)>, String> {
        let token = token("bind");
        let shortcuts: Vec<(String, HashMap<&str, Value<'_>>)> = self
            .wanted
            .iter()
            .map(|w| {
                let mut details: HashMap<&str, Value<'_>> = HashMap::new();
                details.insert("description", Value::from(w.description.clone()));
                (w.id.clone(), details)
            })
            .collect();
        let mut options: HashMap<&str, Value<'_>> = HashMap::new();
        options.insert("handle_token", Value::from(token.clone()));
        let body = (&self.handle, shortcuts, "", options);
        let results = ask(&self.connection, INTERFACE, "BindShortcuts", &token, &body, CHOICE)?;
        Ok(keys_in(&results))
    }

    /// Ends the session, and everything that listens to it.
    pub fn close(&self) {
        let session = Proxy::new(&self.connection, DESTINATION, self.handle.as_str().to_string(), SESSION);
        if let Ok(session) = session {
            let _ = session.call_noreply("Close", &());
        }
        let _ = self.connection.clone().close();
    }
}
