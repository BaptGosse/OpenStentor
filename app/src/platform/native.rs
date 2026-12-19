//! Shared by Windows and macOS: crates that speak to both systems.

use openstentor_i18n::{tr, tr_noop};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::PLAY_COMMAND;
use crate::dialogs::{Request, Wanted};

pub use super::native_audio::{
    METERS, captures, computer_sources, console_hub, meter_source, open_player, output_names, play, play_on,
};

#[path = "midi.rs"]
pub mod midi;
#[path = "no_icon.rs"]
pub mod tray;

/// Whether the console's USB audio can be recorded to files on this computer.
pub const RECORDS: bool = true;

/// The family the system uses for Simplified Chinese.
pub fn chinese_font() -> Option<String> {
    let family = if cfg!(target_os = "macos") { "PingFang SC" } else { "Microsoft YaHei UI" };
    Some(family.to_string())
}

/// Moves a file to the trash of the system.
pub fn trash(path: &Path) -> io::Result<()> {
    trash::delete(path).map_err(|e| io::Error::other(e.to_string()))
}

/// The file dialog of the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picker;

impl Picker {
    pub fn find() -> Option<Picker> {
        Some(Picker)
    }

    /// Asks; blocks until the dialog closes. Empty when cancelled.
    pub fn ask(&self, request: &Request) -> Vec<PathBuf> {
        let mut dialog = rfd::FileDialog::new().set_title(request.title());
        if let Some(start) = request.start() {
            dialog = dialog.set_directory(start);
        }
        if let Some(kind) = request.kind() {
            dialog = dialog.add_filter(kind.label(), kind.extensions);
        }
        let any = |dialog: rfd::FileDialog| dialog.add_filter(tr!("All files"), &["*"]);
        match request.wanted() {
            Wanted::File => any(dialog).pick_file().into_iter().collect(),
            Wanted::Files => any(dialog).pick_files().unwrap_or_default(),
            Wanted::Folder => dialog.pick_folder().into_iter().collect(),
            Wanted::NewFile(name) => dialog.set_file_name(name).save_file().into_iter().collect(),
        }
    }
}

pub const PLAYER_MISSING: &str = tr_noop!("The program that plays sounds was not found on this computer.");
pub const RECORDING_PLAYER_MISSING: &str = PLAYER_MISSING;

/// The program that plays recordings from any position: this very one.
pub fn recording_player() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// The command that plays `file` from a position.
pub fn play_from(program: &Path, file: &Path, seconds: f64) -> Option<Command> {
    let mut command = openstentor_device::platform::command(program);
    command.arg(PLAY_COMMAND).arg("--from").arg(seconds.to_string()).arg(file);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    Some(command)
}
