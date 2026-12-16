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

pub use crate::gui::APP_ID;

/// What the switch says in a demonstration, which never changes how the computer starts.
static DEMO_AUTOSTART: AtomicBool = AtomicBool::new(false);

pub fn autostart_enabled() -> bool {
    if paths::is_demo() { DEMO_AUTOSTART.load(Ordering::Relaxed) } else { platform::autostart_enabled() }
}

/// Makes the system start the program that is running now when the user logs in, or no longer.
pub fn set_autostart(on: bool) -> io::Result<()> {
    if paths::is_demo() {
        DEMO_AUTOSTART.store(on, Ordering::Relaxed);
        return Ok(());
    }
    platform::set_autostart(on)
}

/// What the icon of the notification area does when it is used.
pub struct TrayActions {
    pub show: Arc<dyn Fn() + Send + Sync>,
    pub quit: Arc<dyn Fn() + Send + Sync>,
}

/// The icon of the notification area, once it exists.
#[derive(Clone, Default)]
pub struct Tray {
    icon: Arc<Mutex<Option<icon::Handle>>>,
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
        let slot = self.icon.clone();
        std::thread::spawn(move || {
            let outcome = icon::spawn(actions).map(|handle| {
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(handle);
                }
            });
            done(outcome);
        });
    }

    pub fn stop(&self) {
        let handle = self.icon.lock().ok().and_then(|mut i| i.take());
        if let Some(handle) = handle {
            handle.stop();
        }
    }
}
