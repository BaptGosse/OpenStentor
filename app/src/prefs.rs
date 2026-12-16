//! Settings of the application itself, kept in `preferences.json` in the configuration folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::paths;

pub const FILE: &str = "preferences.json";

/// Unknown fields are ignored and missing ones take their default, so that files written by
/// another version still load.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Shows every parameter instead of the essential ones.
    pub advanced: bool,
    /// Interface language as a BCP 47 tag; empty to follow the system.
    pub language: String,
    /// Saves the show each time a console connects.
    pub auto_backup: bool,
    /// Automatic backups kept; older ones are moved to the trash.
    pub backups_kept: u32,
    /// Keeps running in the background when the window is closed.
    pub keep_in_background: bool,
    pub start_hidden: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            advanced: false,
            language: String::new(),
            auto_backup: true,
            backups_kept: 20,
            keep_in_background: false,
            start_hidden: false,
        }
    }
}

pub fn path() -> PathBuf {
    paths::config_dir().join(FILE)
}

impl Preferences {
    /// Reads the preferences; a missing or unreadable file gives the defaults.
    pub fn load(path: &Path) -> Preferences {
        fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    /// Writes a temporary file next to `path`, then renames it, so that a crash never leaves a
    /// truncated file.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        let partial = path.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_survive_a_round_trip_and_partial_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("opencaster").join(FILE);
        assert_eq!(Preferences::load(&path), Preferences::default());
        let prefs = Preferences { advanced: true, language: "fr".into(), ..Preferences::default() };
        prefs.save(&path).expect("save");
        assert_eq!(Preferences::load(&path), prefs);
        fs::write(&path, r#"{ "advanced": true, "from_the_future": 3 }"#).expect("write");
        assert_eq!(Preferences::load(&path), Preferences { advanced: true, ..Preferences::default() });
        fs::write(&path, "not json").expect("write");
        assert_eq!(Preferences::load(&path), Preferences::default());
    }
}
