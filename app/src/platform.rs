//! What the application does differently on each operating system, behind one interface.
//!
//! One file per system provides the same items; nothing else in the application asks which
//! system it runs on. What a system does not offer is an error whose text the interface shows.
//!
//! | Item | Role |
//! |------|------|
//! | `ipc` | the private channel of the automation interface and of the single instance |
//! | `bases` | folders of the user |
//! | `open`, `trash`, `Picker` | files: open with the usual program, trash, file dialog |
//! | `create_private`, `random` | the secret of the network interface |
//! | `METERS`, `meter_source` | levels measured on the USB audio of a console |
//! | `captures`, `console_hub`, `open_player` | Windows and macOS: the console's sound devices, one shared stream to read, the intercom's output |
//! | `RECORDS` | whether that audio can be recorded on this computer |
//! | `player`, `player_arguments`, `play` | previews on this computer |
//! | `recording_player`, `play_from` | recordings played from any position |
//! | `midi` | the MIDI ports of the consoles |
//! | `tray` | the icon in the notification area |
//! | `notify` | notifications of the desktop |
//! | `shortcuts` | global keyboard shortcuts: the portal of the desktop, else the keys OpenStentor registers itself (Windows, macOS, X11) |
//! | `keys` | a keyboard shortcut pressed for a pad: the portal of the desktop, else the system's own input (Windows, macOS, X11) |
//! | `autostart_enabled`, `set_autostart` | start at login |
//! | `reduced_motion`, `increased_contrast`, `language` | preferences of the system |
//! | `chinese_font` | the family that draws Simplified Chinese |
//! | `report_failure` | an error that prevents the window from opening |

use std::io;
use std::path::PathBuf;

use openstentor_i18n::tr;

#[cfg_attr(target_os = "linux", path = "platform/linux.rs")]
#[cfg_attr(target_os = "macos", path = "platform/macos.rs")]
#[cfg_attr(target_os = "windows", path = "platform/windows.rs")]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", target_os = "windows")),
    path = "platform/other.rs"
)]
mod system;

#[cfg_attr(windows, path = "platform/pipe.rs")]
#[cfg_attr(unix, path = "platform/socket.rs")]
pub mod ipc;
pub mod now_playing;

#[cfg(all(unix, not(target_os = "macos")))]
mod freedesktop;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod native;
#[cfg(any(target_os = "macos", target_os = "windows"))]
#[path = "platform/audio.rs"]
mod native_audio;
#[cfg(unix)]
mod unix;

pub use system::*;

/// Folders that hold the user's files, before the name of the application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bases {
    pub data: PathBuf,
    pub cache: PathBuf,
    pub config: PathBuf,
    pub state: PathBuf,
}

/// Name of the hidden command that plays a sound file and quits when it ends.
pub const PLAY_COMMAND: &str = "play-file";

/// A notification of the desktop: what it says, the words of its button when it has one, and
/// whether it has to stay until it is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub title: String,
    pub body: String,
    pub button: Option<String>,
    pub urgent: bool,
}

/// A global shortcut the desktop is told about: a name that comes back when it is pressed, and what
/// it does, which the desktop shows when it asks for the keys. `key` is the shortcut the person chose in
/// OpenStentor ("Ctrl+Alt+R"); a desktop that chooses the keys itself ignores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub id: String,
    pub description: String,
    pub key: Option<String>,
}

/// What the desktop says of the shortcuts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutEvent {
    /// The shortcut of this name was pressed; a key held down may say it again.
    Pressed(String),
    Released(String),
    /// The keys changed: each name with its key, empty when it has none.
    Keys(Vec<(String, String)>),
    /// The desktop closed the session: no shortcut answers any more.
    Closed,
    /// The portal stopped or was replaced: the one that comes next knows none of the shortcuts.
    Restarted,
}

/// Whether OBS has no browser docks in this session: on Linux and the BSDs it has them on X11 only.
pub fn obs_hides_its_docks() -> bool {
    cfg!(all(unix, not(target_os = "macos")))
        && wayland_session(std::env::var("XDG_SESSION_TYPE").ok().as_deref())
}

fn wayland_session(session_type: Option<&str>) -> bool {
    session_type.is_some_and(|kind| kind.trim().eq_ignore_ascii_case("wayland"))
}

/// An error for something this system does not offer.
pub fn unavailable(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, tr!("{what} is not available on this system", what = what))
}

/// Turns `fr_FR.UTF-8`, `fr-FR` or `fr` into a language tag; `None` for `C` and `POSIX`.
pub fn language_tag(locale: &str) -> Option<String> {
    let name = locale.split(['.', '@', ':']).next().unwrap_or_default().trim().replace('_', "-");
    let valid = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    (valid && !matches!(name.as_str(), "C" | "POSIX")).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_wayland_session_hides_the_docks_of_obs() {
        for kind in ["wayland", "Wayland", " wayland "] {
            assert!(wayland_session(Some(kind)), "{kind}");
        }
        for kind in [Some("x11"), Some("tty"), Some(""), None] {
            assert!(!wayland_session(kind), "{kind:?}");
        }
    }

    #[test]
    fn locales_become_language_tags() {
        assert_eq!(language_tag("fr_FR.UTF-8").as_deref(), Some("fr-FR"));
        assert_eq!(language_tag("de").as_deref(), Some("de"));
        assert_eq!(language_tag("pt-BR").as_deref(), Some("pt-BR"));
        assert_eq!(language_tag("C.UTF-8"), None);
        assert_eq!(language_tag(""), None);
    }

    #[test]
    fn the_secret_source_gives_different_bytes() {
        let (mut a, mut b) = ([0u8; 32], [0u8; 32]);
        random(&mut a).expect("random");
        random(&mut b).expect("random");
        assert_ne!(a, b);
    }

    #[test]
    fn a_private_file_is_never_overwritten() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("secret");
        create_private(&path).expect("create");
        assert!(create_private(&path).is_err());
    }

    #[test]
    fn what_is_missing_says_so() {
        let e = unavailable("MIDI");
        assert_eq!(e.kind(), io::ErrorKind::Unsupported);
        assert_eq!(e.to_string(), "MIDI is not available on this system");
    }
}
