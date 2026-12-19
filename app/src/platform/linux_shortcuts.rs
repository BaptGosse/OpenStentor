//! Global keyboard shortcuts on Linux: the portal of the desktop when it has one, else the X server
//! of an X11 session. A Wayland session without the portal has none, and says so.

use std::sync::{Arc, OnceLock};

use super::route::{Route, choose, x11_now};
use super::{native_shortcuts as native, portal_shortcuts as portal};
use crate::platform::{Shortcut, ShortcutEvent};

static ROUTE: OnceLock<Route> = OnceLock::new();

/// Asks the desktop once. Waits for the session bus, so it is not for the interface thread.
fn route() -> Route {
    *ROUTE.get_or_init(|| choose(portal::offered(), x11_now()))
}

/// Whether some way to register global shortcuts exists here.
pub fn offered() -> bool {
    match route() {
        Route::Portal => true,
        Route::Native => native::offered(),
        Route::Nothing => false,
    }
}

/// Whether the keys are chosen in OpenStentor. False until [`offered`] has found the way, which never
/// waits here.
pub fn own_keys() -> bool {
    match ROUTE.get() {
        Some(Route::Native) => native::own_keys(),
        _ => portal::own_keys(),
    }
}

/// The shortcuts, in the way found.
pub enum Session {
    Portal(portal::Session),
    Native(native::Session),
}

pub fn open(
    wanted: Vec<Shortcut>,
    on_event: Arc<dyn Fn(ShortcutEvent) + Send + Sync>,
) -> Result<Session, String> {
    match route() {
        Route::Portal => portal::open(wanted, on_event).map(Session::Portal),
        Route::Native => native::open(wanted, on_event).map(Session::Native),
        Route::Nothing => Err(crate::platform::unavailable("A global shortcut").to_string()),
    }
}

impl Session {
    pub fn bind(&self) -> Result<Vec<(String, String)>, String> {
        match self {
            Session::Portal(session) => session.bind(),
            Session::Native(session) => session.bind(),
        }
    }

    pub fn close(&self) {
        match self {
            Session::Portal(session) => session.close(),
            Session::Native(session) => session.close(),
        }
    }
}
