//! Which way a Linux desktop gives global shortcuts and pressed keys: its portal when it has one,
//! else the X server when the session is an X11 one, else nothing. Wayland without the portal has no
//! other way, and this is said as it is.

use std::env;

/// The way chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The portal of the desktop.
    Portal,
    /// The program grabs the keys itself, or presses them, through the X server.
    Native,
    /// Neither: a Wayland session without the portal.
    Nothing,
}

/// The portal comes first on every desktop that offers it; X11 is the way when it does not.
pub fn choose(portal: bool, x11: bool) -> Route {
    if portal {
        Route::Portal
    } else if x11 {
        Route::Native
    } else {
        Route::Nothing
    }
}

/// Whether a session is an X11 one, from the variables the login sets. `session_type` is
/// `XDG_SESSION_TYPE`; without it, a `DISPLAY` and no `WAYLAND_DISPLAY` say X11.
pub fn is_x11(session_type: Option<&str>, display: bool, wayland_display: bool) -> bool {
    match session_type.map(str::trim) {
        Some(kind) if kind.eq_ignore_ascii_case("x11") => display,
        Some(kind) if kind.eq_ignore_ascii_case("wayland") => false,
        _ => display && !wayland_display,
    }
}

/// [`is_x11`] for the session this program runs in.
pub fn x11_now() -> bool {
    let set = |name: &str| env::var_os(name).is_some_and(|value| !value.is_empty());
    is_x11(env::var("XDG_SESSION_TYPE").ok().as_deref(), set("DISPLAY"), set("WAYLAND_DISPLAY"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_portal_comes_first() {
        assert_eq!(choose(true, true), Route::Portal);
        assert_eq!(choose(true, false), Route::Portal);
        assert_eq!(choose(false, true), Route::Native);
        assert_eq!(choose(false, false), Route::Nothing);
    }

    #[test]
    fn a_session_is_x11_by_its_type_then_by_its_variables() {
        assert!(is_x11(Some("x11"), true, false));
        assert!(is_x11(Some("X11"), true, true));
        assert!(!is_x11(Some("x11"), false, false), "no X server to talk to");
        assert!(!is_x11(Some("wayland"), true, true), "XWayland only reaches the windows of X11 programs");
        assert!(!is_x11(Some("wayland"), true, false));
        assert!(is_x11(None, true, false));
        assert!(is_x11(Some("tty"), true, false));
        assert!(!is_x11(None, true, true));
        assert!(!is_x11(None, false, false));
    }
}
