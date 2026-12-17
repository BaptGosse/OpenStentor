//! macOS: `open`, `defaults` and launch agents; audio, MIDI, dialogs and trash are shared with
//! Windows in `native`.

use std::ffi::OsStr;
use std::io;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use super::Bases;
use super::unix::{answer, home, launch, put_or_remove};

#[path = "no_keys.rs"]
pub mod keys;
#[path = "notify_macos.rs"]
pub mod notify;
#[path = "no_shortcuts.rs"]
pub mod shortcuts;

pub use super::native::*;
pub use super::unix::{create_private, random, report_failure};

const AFPLAY: &str = "/usr/bin/afplay";
const DEFAULTS: &str = "/usr/bin/defaults";

pub fn bases() -> Bases {
    let library = home().join("Library");
    let support = library.join("Application Support");
    Bases { data: support.clone(), cache: library.join("Caches"), config: support.clone(), state: support }
}

/// Opens a file, a folder or a link with the program the user chose for it.
pub fn open(target: &OsStr) -> io::Result<()> {
    launch("/usr/bin/open", target)
}

/// The program that plays previews, part of the system.
pub fn player() -> Option<PathBuf> {
    Some(PathBuf::from(AFPLAY))
}

pub fn player_arguments(_program: &Path) -> &'static [&'static str] {
    &[]
}

/// Whether the volume of a sound played for a pad can be set.
pub const SOUND_VOLUME: bool = true;

/// Whether the output of a sound played for a pad can be chosen: it cannot, `afplay` uses the usual one.
pub const SOUND_OUTPUT: bool = false;

/// What to give [`player`] before the name of the file to play at `volume` (0 to 1).
pub fn sound_arguments(volume: f32, _output: Option<&str>) -> Vec<std::ffi::OsString> {
    vec!["-v".into(), format!("{:.2}", volume.clamp(0.0, 1.0)).into()]
}

/// "Reduce motion" of the accessibility settings.
pub fn reduced_motion() -> bool {
    [("com.apple.Accessibility", "ReduceMotionEnabled"), ("com.apple.universalaccess", "reduceMotion")]
        .iter()
        .any(|(domain, key)| answer(DEFAULTS, &["read", domain, key]).as_deref() == Some("1"))
}

/// "Increase contrast" of the accessibility settings.
pub fn increased_contrast() -> bool {
    answer(DEFAULTS, &["read", "com.apple.universalaccess", "increaseContrast"]).as_deref() == Some("1")
}

/// First preferred language: `defaults` prints the list as `( "fr-FR", "en-US" )`.
pub fn language() -> Option<String> {
    let list = answer(DEFAULTS, &["read", "-g", "AppleLanguages"])?;
    let first = list.split(['(', ')', ',', '"', '\n', ' ']).find(|word| !word.is_empty())?;
    super::language_tag(first)
}

pub fn peer_uid(stream: &UnixStream) -> Option<u32> {
    nix::unistd::getpeereid(stream).ok().map(|(uid, _)| uid.as_raw())
}

fn launch_agent() -> PathBuf {
    home().join("Library/LaunchAgents").join(format!("{}.plist", crate::gui::APP_ID))
}

pub fn autostart_enabled() -> bool {
    launch_agent().is_file()
}

/// Creates or removes the launch agent that starts the program that is running now.
pub fn set_autostart(on: bool) -> io::Result<()> {
    let program = std::env::current_exe()?;
    let agent = on.then(|| agent_text(&program.to_string_lossy()));
    put_or_remove(&launch_agent(), agent.as_deref())
}

fn agent_text(program: &str) -> String {
    let program = program.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let id = crate::gui::APP_ID;
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{id}</string>
  <key>ProgramArguments</key>
  <array><string>{program}</string></array>
  <key>RunAtLoad</key>
  <true/>
  <key>ProcessType</key>
  <string>Interactive</string>
</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_launch_agent_escapes_the_program() {
        let text = agent_text("/Applications/A & B.app/Contents/MacOS/openstentor");
        assert!(text.contains("<string>/Applications/A &amp; B.app/Contents/MacOS/openstentor</string>"));
        assert!(text.contains(crate::gui::APP_ID));
    }
}
