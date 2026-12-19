//! Pressing keys for a pad on Linux: the RemoteDesktop portal when the desktop has one, else the X
//! server of an X11 session. A Wayland session without the portal cannot, and says so.

use super::route::{Route, choose, x11_now};
use super::{native_keys as native, portal_keys as portal};

static ROUTE: std::sync::OnceLock<Route> = std::sync::OnceLock::new();

fn route() -> Route {
    *ROUTE.get_or_init(|| choose(portal::offered(), x11_now()))
}

/// Whether some way to press keys exists here. Waits for the session bus the first time.
pub fn offered() -> bool {
    match route() {
        Route::Portal => true,
        Route::Native => native::offered(),
        Route::Nothing => false,
    }
}

/// Whether the person has allowed it, or nothing has to be allowed. Never waits.
pub fn allowed() -> bool {
    match ROUTE.get() {
        Some(Route::Portal) => portal::allowed(),
        Some(Route::Native) => native::allowed(),
        _ => false,
    }
}

pub fn allow() -> Result<(), String> {
    match route() {
        Route::Portal => portal::allow(),
        Route::Native => native::allow(),
        Route::Nothing => Err(crate::platform::unavailable("Pressing a key").to_string()),
    }
}

pub fn press(sequence: &[i32]) -> Result<(), String> {
    match route() {
        Route::Portal => portal::press(sequence),
        Route::Native => native::press(sequence),
        Route::Nothing => Err(crate::platform::unavailable("Pressing a key").to_string()),
    }
}
