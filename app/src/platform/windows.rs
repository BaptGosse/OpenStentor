//! Windows: the registry and the Explorer; audio, MIDI, dialogs and trash are shared with macOS
//! in `native`.

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use openstentor_i18n::tr;
use windows::ApplicationModel::{Package, StartupTask, StartupTaskState};
use windows::Storage::UserDataPaths;
use windows::core::HSTRING;
use windows_registry::CURRENT_USER;

use super::{Bases, PLAY_COMMAND};

#[path = "no_keys.rs"]
pub mod keys;
#[path = "notify_windows.rs"]
pub mod notify;
#[path = "no_shortcuts.rs"]
pub mod shortcuts;

pub use super::native::*;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "OpenStentor";
/// The start-at-login task the MSIX manifest declares.
const STARTUP_TASK: &str = "OpenStentorStartup";

fn folder(variable: &str) -> PathBuf {
    std::env::var_os(variable).map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// Whether this program runs from an MSIX package. Windows gives such a program private registry
/// and AppData folders and removes them with the package.
pub fn packaged() -> bool {
    Package::Current().is_ok()
}

/// Where the MSI and the archive keep their data: the roaming AppData folder.
pub fn unpackaged_data() -> PathBuf {
    folder("APPDATA")
}

/// The Documents folder of the user, wherever Windows or OneDrive put it.
fn documents() -> Option<PathBuf> {
    let path = UserDataPaths::GetDefault().ok()?.Documents().ok()?;
    Some(PathBuf::from(path.to_string()))
}

/// In a package the shows and the library go to Documents, which the package does not own and so
/// never removes. Settings and caches stay in the private AppData folders.
pub fn bases() -> Bases {
    let (roaming, local) = (folder("APPDATA"), folder("LOCALAPPDATA"));
    let data = if packaged() { documents().unwrap_or_else(|| roaming.clone()) } else { roaming.clone() };
    Bases { data, cache: local.clone(), config: roaming, state: local }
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

/// Whether the volume of a sound played for a pad can be set: it cannot, the player has no such option.
pub const SOUND_VOLUME: bool = false;

/// Whether the output of a sound played for a pad can be chosen: it cannot, the player uses the usual one.
pub const SOUND_OUTPUT: bool = false;

pub fn sound_arguments(_volume: f32, _output: Option<&str>) -> Vec<std::ffi::OsString> {
    Vec::new()
}

/// "Animation effects" of the accessibility settings: the second bit of the fifth byte.
pub fn reduced_motion() -> bool {
    CURRENT_USER
        .open(r"Control Panel\Desktop")
        .and_then(|key| key.get_value("UserPreferencesMask"))
        .is_ok_and(|mask| mask.get(4).is_some_and(|byte| byte & 0x02 == 0))
}

/// The high contrast mode of the accessibility settings. Its flags are in the registry, where
/// `SystemParametersInfoW` with `SPI_GETHIGHCONTRAST` reads them: the first bit says it is on.
pub fn increased_contrast() -> bool {
    CURRENT_USER
        .open(r"Control Panel\Accessibility\HighContrast")
        .and_then(|key| key.get_string("Flags"))
        .is_ok_and(|flags| flags.trim().parse::<u32>().is_ok_and(|flags| flags & 1 != 0))
}

pub fn language() -> Option<String> {
    let name = CURRENT_USER.open(r"Control Panel\International").ok()?.get_string("LocaleName").ok()?;
    super::language_tag(&name)
}

fn startup_task() -> io::Result<StartupTask> {
    StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK))
        .and_then(|operation| operation.join())
        .map_err(|e| io::Error::other(e.to_string()))
}

pub fn autostart_enabled() -> bool {
    if packaged() {
        return startup_task()
            .and_then(|task| task.State().map_err(|e| io::Error::other(e.to_string())))
            .is_ok_and(|state| {
                state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy
            });
    }
    CURRENT_USER.open(RUN_KEY).and_then(|key| key.get_string(RUN_NAME)).is_ok()
}

/// Adds or removes the program that is running now among those Windows starts at login.
pub fn set_autostart(on: bool) -> io::Result<()> {
    if packaged() {
        let task = startup_task()?;
        if !on {
            return task.Disable().map_err(|e| io::Error::other(e.to_string()));
        }
        let state = task
            .RequestEnableAsync()
            .and_then(|operation| operation.join())
            .map_err(|e| io::Error::other(e.to_string()))?;
        return if state == StartupTaskState::Enabled {
            Ok(())
        } else {
            Err(io::Error::other(tr!(
                "Windows keeps OpenStentor out of the startup apps: change it in Settings, Apps, Startup"
            )))
        };
    }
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
