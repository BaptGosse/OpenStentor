//! Keeping OpenStentor running with its window closed, and starting it at login.
//!
//! The icon in the notification area is the business of `platform::tray`. When there is none the
//! window simply quits when closed, so that the application is never left running without a way to
//! reach it.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::paths;
use crate::platform::{self, tray as icon};
use crate::portable;
use crate::shortcuts::Emergency;

pub use crate::gui::APP_ID;

/// What the switch says in a demonstration, which never changes how the computer starts.
static DEMO_AUTOSTART: AtomicBool = AtomicBool::new(false);

pub fn autostart_enabled() -> bool {
    if portable::root().is_some() {
        return false;
    }
    if paths::is_demo() { DEMO_AUTOSTART.load(Ordering::Relaxed) } else { platform::autostart_enabled() }
}

/// Makes the system start the program that is running now when the user logs in, or no longer.
pub fn set_autostart(on: bool) -> io::Result<()> {
    if portable::root().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            openstentor_i18n::tr!(
                "A portable program leaves nothing in the system, so it cannot start with the session"
            ),
        ));
    }
    if paths::is_demo() {
        DEMO_AUTOSTART.store(on, Ordering::Relaxed);
        return Ok(());
    }
    platform::set_autostart(on)
}

/// What to tell the person on GNOME, which draws no icon of the notification area without an extension.
pub fn gnome_extension_hint() -> String {
    openstentor_i18n::tr!(
        "GNOME shows no icon without its extension “AppIndicator and KStatusNotifierItem Support”: closing the window quits OpenStentor."
    )
}

/// What the icon of the notification area does when it is used.
pub struct TrayActions {
    pub show: Arc<dyn Fn() + Send + Sync>,
    pub quit: Arc<dyn Fn() + Send + Sync>,
    /// One of the three actions of its menu.
    pub act: Arc<dyn Fn(TrayAction) + Send + Sync>,
}

/// The actions of the menu of the icon, besides showing the window and quitting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Record,
    MuteAll,
    Marker,
}

/// What the icon says at a glance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrayState {
    pub recording: bool,
    pub paused: bool,
    /// A console is known and does not answer.
    pub away: bool,
    /// Channels muted on the console shown, and whether that is all of them.
    pub muted: usize,
    pub all_muted: bool,
    /// What the emergency of the menu does now.
    pub emergency: Emergency,
}

/// The icon of the notification area, once it exists.
#[derive(Clone, Default)]
pub struct Tray {
    icon: Arc<Mutex<Option<icon::Handle>>>,
    state: Arc<Mutex<TrayState>>,
}

impl Tray {
    /// Whether the icon is shown. While it is, closing the window keeps the application running.
    pub fn active(&self) -> bool {
        self.icon.lock().is_ok_and(|i| i.is_some())
    }

    /// Creates the icon on a thread of its own, since the desktop may take a while to answer,
    /// then calls `done` with the outcome. Does nothing when the icon already exists.
    pub fn start(&self, actions: TrayActions, done: impl FnOnce(Result<(), String>) + Send + 'static) {
        if self.active() {
            done(Ok(()));
            return;
        }
        let (slot, state) = (self.icon.clone(), self.state.clone());
        std::thread::spawn(move || {
            let outcome = icon::spawn(actions, state).map(|handle| {
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(handle);
                }
            });
            done(outcome);
        });
    }

    /// Tells the icon what to say; it is written again when that changed.
    pub fn set_state(&self, new: TrayState) {
        let changed = match self.state.lock() {
            Ok(mut state) => std::mem::replace(&mut *state, new) != new,
            Err(_) => false,
        };
        if changed {
            self.refresh();
        }
    }

    /// Writes the menu of the icon again, in the language in force.
    pub fn refresh(&self) {
        if let Ok(icon) = self.icon.lock()
            && let Some(handle) = icon.as_ref()
        {
            handle.refresh();
        }
    }

    pub fn stop(&self) {
        let handle = self.icon.lock().ok().and_then(|mut i| i.take());
        if let Some(handle) = handle {
            handle.stop();
        }
    }
}
