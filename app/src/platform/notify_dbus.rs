//! Notifications through the service of the desktop, `org.freedesktop.Notifications`: GNOME, KDE
//! and the others answer it, and a Flatpak may talk to it. The buttons come back as the
//! `ActionInvoked` signal, read on a thread that lives with the connection.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

use crate::background::APP_ID;
use crate::platform::Toast;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

type Callback = Box<dyn FnOnce() + Send>;
type Buttons = Arc<Mutex<HashMap<u32, Callback>>>;

struct Link {
    proxy: Proxy<'static>,
    buttons: Buttons,
}

static LINK: OnceLock<Result<Link, String>> = OnceLock::new();

fn lock(buttons: &Buttons) -> std::sync::MutexGuard<'_, HashMap<u32, Callback>> {
    buttons.lock().unwrap_or_else(PoisonError::into_inner)
}

fn connect() -> Result<Link, String> {
    let wrong = |e: zbus::Error| e.to_string();
    let connection = Connection::session().map_err(wrong)?;
    let proxy = Proxy::new(&connection, SERVICE, PATH, SERVICE).map_err(wrong)?;
    let capabilities: Vec<String> = proxy.call("GetCapabilities", &()).map_err(wrong)?;
    drop(capabilities);
    let buttons: Buttons = Arc::default();
    let signals = proxy.receive_all_signals().map_err(wrong)?;
    let table = buttons.clone();
    std::thread::spawn(move || {
        for message in signals {
            let header = message.header();
            let Some(member) = header.member() else { continue };
            match member.as_str() {
                "ActionInvoked" => {
                    if let Ok((id, _)) = message.body().deserialize::<(u32, String)>() {
                        let found = lock(&table).remove(&id);
                        if let Some(run) = found {
                            run();
                        }
                    }
                }
                "NotificationClosed" => {
                    if let Ok((id, _)) = message.body().deserialize::<(u32, u32)>() {
                        lock(&table).remove(&id);
                    }
                }
                _ => {}
            }
        }
    });
    Ok(Link { proxy, buttons })
}

fn link() -> Result<&'static Link, String> {
    LINK.get_or_init(connect).as_ref().map_err(Clone::clone)
}

/// Whether the desktop has a service that shows notifications.
pub fn available() -> bool {
    link().is_ok()
}

/// Shows `toast`; `on_button` runs when its button, or the notification itself, is pressed.
pub fn send(toast: Toast, on_button: Callback) -> Result<(), String> {
    let link = link()?;
    let mut hints: HashMap<&str, Value<'_>> = HashMap::new();
    hints.insert("desktop-entry", Value::from(APP_ID));
    hints.insert("urgency", Value::from(if toast.urgent { 2u8 } else { 1u8 }));
    let actions: Vec<String> = match &toast.button {
        Some(label) => vec!["copy".into(), label.clone(), "default".into(), String::new()],
        None => Vec::new(),
    };
    let wanted = !actions.is_empty();
    let id: u32 = link
        .proxy
        .call("Notify", &("OpenStentor", 0u32, APP_ID, toast.title, toast.body, actions, hints, -1i32))
        .map_err(|e| e.to_string())?;
    if wanted {
        lock(&link.buttons).insert(id, on_button);
    }
    Ok(())
}
