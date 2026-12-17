//! Windows: the registry and the Explorer; audio, MIDI, dialogs and trash are shared with macOS
//! in `native`.

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use windows_registry::CURRENT_USER;

use super::{Bases, PLAY_COMMAND};

#[path = "notify_windows.rs"]
pub mod notify;
#[path = "no_shortcuts.rs"]
pub mod shortcuts;

pub use super::native::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "OpenStentor";

fn folder(variable: &str) -> PathBuf {
    std::env::var_os(variable).map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

pub fn bases() -> Bases {
    let (roaming, local) = (folder("APPDATA"), folder("LOCALAPPDATA"));
    Bases { data: roaming.clone(), cache: local.clone(), config: roaming, state: local }
}

/// Opens a file, a folder or a link with the program the user chose for it.
pub fn open(target: &OsStr) -> io::Result<()> {
    openstentor_device::platform::command("explorer.exe").arg(target).spawn().map(|_| ())
}

/// Creates a file; fails when it exists. The folders of the user are closed to the other
/// accounts, and the file inherits that.
pub fn create_private(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

pub fn random(bytes: &mut [u8]) -> io::Result<()> {
    getrandom::fill(bytes).map_err(|e| io::Error::other(e.to_string()))
}

/// This very program, which Windows has no equivalent of: see [`play`].
pub fn player() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// What to give `program` before the name of the file, when it is [`player`].
pub fn player_arguments(program: &Path) -> &'static [&'static str] {
    if player().as_deref() == Some(program) { &[PLAY_COMMAND] } else { &[] }
}

/// "Animation effects" of the accessibility settings: the second bit of the fifth byte.
pub fn reduced_motion() -> bool {
    CURRENT_USER
        .open(r"Control Panel\Desktop")
        .and_then(|key| key.get_value("UserPreferencesMask"))
        .is_ok_and(|mask| mask.get(4).is_some_and(|byte| byte & 0x02 == 0))
}

pub fn language() -> Option<String> {
    let name = CURRENT_USER.open(r"Control Panel\International").ok()?.get_string("LocaleName").ok()?;
    super::language_tag(&name)
}

pub fn autostart_enabled() -> bool {
    CURRENT_USER.open(RUN_KEY).and_then(|key| key.get_string(RUN_NAME)).is_ok()
}

/// Adds or removes the program that is running now among those Windows starts at login.
pub fn set_autostart(on: bool) -> io::Result<()> {
    let key = CURRENT_USER.create(RUN_KEY)?;
    if on {
        let program = std::env::current_exe()?;
        key.set_string(RUN_NAME, format!("\"{}\"", program.display()))?;
    } else if key.get_string(RUN_NAME).is_ok() {
        key.remove_value(RUN_NAME)?;
    }
    Ok(())
}

/// Tells what prevented the window from opening: there is no terminal to read it in.
pub fn report_failure(message: &str) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("OpenStentor")
        .set_description(message)
        .show();
}
