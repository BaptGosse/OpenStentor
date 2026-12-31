//! What each operating system does its own way, behind one interface.
//!
//! One file per system provides the same items; the rest of the crate never asks which system it
//! runs on.
//!
//! | Item | Role |
//! |------|------|
//! | `bus` | where consoles come from |
//! | `protection`, `holders`, `boot_env`, `running_quirks` | freeze protection |
//! | `HAS_BOOT_PROTECTION`, `HAS_ACCESS_RULE`, `HAS_DEVD_RULE` | what the advice may ask for |
//! | `storage`, `free_space`, `volume_mark` | the storage a console lends to the computer |
//! | `console_place`, `port_name`, `sound_thing` | where things are plugged in, on Windows and macOS |
//! | `program_file`, `program_dirs`, `quiet`, `install_hint` | helper programs such as ffmpeg |
//! | `uptime`, `os_name`, `kernel_release`, `host_name` | facts for the watchdog and diagnostics |
//! | `BUSY_CODES`, `GONE_CODES` | error numbers |

#[cfg_attr(target_os = "linux", path = "platform/linux.rs")]
#[cfg_attr(target_os = "macos", path = "platform/macos.rs")]
#[cfg_attr(target_os = "windows", path = "platform/windows.rs")]
#[cfg_attr(target_os = "freebsd", path = "platform/freebsd.rs")]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", target_os = "windows", target_os = "freebsd")),
    path = "platform/other.rs"
)]
mod system;

#[cfg(unix)]
mod unix;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "freebsd", test))]
pub mod volumes;

pub use system::*;

/// Whether a `devd` rule and a group give the user access to the console.
pub const HAS_DEVD_RULE: bool = cfg!(target_os = "freebsd");

use std::path::{Path, PathBuf};
use std::process::Command;

/// A command that starts `program` without opening a console window.
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    quiet(&mut command);
    command
}

/// Looks for a program in `PATH`, then where this system usually installs it: applications
/// started from a menu do not always see the `PATH` of a terminal. An empty or relative entry of
/// `PATH` stands for the current folder, which anybody may fill: it is skipped.
pub fn find_program(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    find_in(&program_file(name), std::env::split_paths(&path).chain(program_dirs()))
}

fn find_in(file: &Path, dirs: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    dirs.into_iter().filter(|dir| dir.is_absolute()).map(|dir| dir.join(file)).find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absolute_entries_of_the_path_are_searched() {
        let dir = tempfile::tempdir().expect("dir");
        let program = dir.path().join("tool");
        std::fs::write(&program, "").expect("file");
        let file = Path::new("tool");
        assert_eq!(find_in(file, [dir.path().to_path_buf()]), Some(program.clone()));
        assert_eq!(find_in(file, [PathBuf::new()]), None);
        assert_eq!(find_in(file, [PathBuf::from(".")]), None);
        assert_eq!(find_in(file, [PathBuf::from("relative/bin")]), None);
        assert_eq!(
            find_in(file, [PathBuf::new(), PathBuf::from("."), dir.path().to_path_buf()]),
            Some(program)
        );
    }

    #[test]
    fn a_program_that_does_not_exist_is_not_found() {
        assert_eq!(find_program("openstentor-no-such-program"), None);
    }

    #[test]
    fn the_free_space_of_the_temporary_folder_is_known() {
        assert!(free_space(&std::env::temp_dir()).is_some_and(|n| n > 0));
        assert_eq!(free_space(&std::env::temp_dir().join("openstentor-no-such-folder")), None);
    }

    #[test]
    fn the_system_has_a_name() {
        assert!(!os_name().is_empty());
        assert!(install_hint("ffmpeg").is_some());
    }
}
