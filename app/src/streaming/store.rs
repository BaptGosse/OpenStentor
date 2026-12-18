//! What is kept between runs: the destinations and the settings of the page in `streaming.json`,
//! and the passwords apart, in files that only the user can read. Nothing secret is in the first
//! file, in `preferences.json` or in any error.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Destination, Secret};
use crate::{paths, platform};

pub const SETUP_FILE: &str = "streaming.json";
pub const SECRETS_FILE: &str = "streaming-secrets.json";
pub const AZURACAST_KEY_FILE: &str = "azuracast-key";

/// Everything that is kept but the passwords.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub destinations: Vec<Destination>,
    /// The "now playing" text.
    pub show_name: String,
    /// Start streaming when the console starts recording.
    pub follow_recording: bool,
    /// Show the name of the sound pad that plays as the "now playing" text.
    pub pad_names: bool,
    /// The address of the AzuraCast panel last used.
    pub azuracast_url: String,
    /// The software mix that is streamed, 0 for the main mix of the console.
    pub source_mix: u16,
}

impl Setup {
    /// An identifier no destination has.
    pub fn free_id(&self) -> String {
        (1..)
            .map(|n| format!("d{n}"))
            .find(|id| self.destinations.iter().all(|d| &d.id != id))
            .unwrap_or_default()
    }

    /// Adds `destination` (given a new id when it has none) or replaces the one with its id.
    pub fn put(&mut self, mut destination: Destination) -> String {
        if destination.id.is_empty() {
            destination.id = self.free_id();
        }
        let id = destination.id.clone();
        match self.destinations.iter_mut().find(|d| d.id == id) {
            Some(slot) => *slot = destination,
            None => self.destinations.push(destination),
        }
        id
    }

    pub fn remove(&mut self, id: &str) {
        self.destinations.retain(|d| d.id != id);
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    password: String,
    admin_password: String,
}

fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    match fs::remove_file(&tmp) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    platform::create_private(&tmp)?.write_all(bytes)?;
    fs::rename(&tmp, path)
}

fn secrets_in(dir: &Path) -> BTreeMap<String, Stored> {
    fs::read_to_string(dir.join(SECRETS_FILE))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn load_in(dir: &Path) -> Setup {
    fs::read_to_string(dir.join(SETUP_FILE))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_in(dir: &Path, setup: &Setup) -> io::Result<()> {
    let text = serde_json::to_string_pretty(setup).map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    let path = dir.join(SETUP_FILE);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

pub fn secret_in(dir: &Path, id: &str) -> Secret {
    secrets_in(dir)
        .remove(id)
        .map(|s| Secret { password: s.password, admin_password: s.admin_password })
        .unwrap_or_default()
}

/// Keeps the passwords of a destination; empty ones remove the entry.
pub fn save_secret_in(dir: &Path, id: &str, secret: &Secret) -> io::Result<()> {
    let mut all = secrets_in(dir);
    if secret.password.is_empty() && secret.admin_password.is_empty() {
        all.remove(id);
    } else {
        all.insert(
            id.to_string(),
            Stored { password: secret.password.clone(), admin_password: secret.admin_password.clone() },
        );
    }
    let text = serde_json::to_string(&all).map_err(io::Error::other)?;
    write_private(&dir.join(SECRETS_FILE), text.as_bytes())
}

pub fn azuracast_key_in(dir: &Path) -> String {
    fs::read_to_string(dir.join(AZURACAST_KEY_FILE)).map(|t| t.trim().to_string()).unwrap_or_default()
}

/// Keeps the API key of AzuraCast; an empty one removes the file.
pub fn save_azuracast_key_in(dir: &Path, key: &str) -> io::Result<()> {
    let path = dir.join(AZURACAST_KEY_FILE);
    if key.trim().is_empty() {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    write_private(&path, key.trim().as_bytes())
}

fn dir() -> PathBuf {
    paths::config_dir()
}

pub fn load() -> Setup {
    load_in(&dir())
}

pub fn save(setup: &Setup) -> io::Result<()> {
    save_in(&dir(), setup)
}

pub fn secret(id: &str) -> Secret {
    secret_in(&dir(), id)
}

pub fn save_secret(id: &str, secret: &Secret) -> io::Result<()> {
    save_secret_in(&dir(), id, secret)
}

pub fn azuracast_key() -> String {
    azuracast_key_in(&dir())
}

pub fn save_azuracast_key(key: &str) -> io::Result<()> {
    save_azuracast_key_in(&dir(), key)
}

/// Whether a key is kept, without reading it.
pub fn azuracast_key_set() -> bool {
    dir().join(AZURACAST_KEY_FILE).is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(p: &str) -> Secret {
        Secret { password: p.into(), admin_password: String::new() }
    }

    #[test]
    fn ids_are_the_first_free_ones() {
        let mut s = Setup::default();
        assert_eq!(s.put(Destination::default()), "d1");
        assert_eq!(s.put(Destination::default()), "d2");
        s.remove("d1");
        assert_eq!(s.put(Destination::default()), "d1");
        let mut changed = s.destinations[0].clone();
        changed.name = "New".into();
        assert_eq!(s.put(changed), "d1");
        assert_eq!(s.destinations.len(), 2);
        assert_eq!(s.destinations[0].name, "New");
    }

    #[test]
    fn the_setup_round_trips_and_holds_no_password() {
        let dir = tempfile::tempdir().expect("dir");
        let mut s = Setup { show_name: "Late show".into(), follow_recording: true, ..Setup::default() };
        s.put(Destination { host: "radio.example".into(), ..Destination::default() });
        save_in(dir.path(), &s).expect("save");
        save_secret_in(dir.path(), "d1", &secret("hunter2")).expect("secret");
        assert_eq!(load_in(dir.path()), s);
        let text = fs::read_to_string(dir.path().join(SETUP_FILE)).expect("read");
        assert!(!text.contains("hunter2"));
        assert_eq!(load_in(&dir.path().join("nothing")), Setup::default());
    }

    #[cfg(unix)]
    #[test]
    fn passwords_are_in_a_private_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("dir");
        save_secret_in(dir.path(), "d1", &secret("one")).expect("one");
        save_secret_in(dir.path(), "d2", &Secret { password: "two".into(), admin_password: "adm".into() })
            .expect("two");
        let mode = fs::metadata(dir.path().join(SECRETS_FILE)).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(secret_in(dir.path(), "d1").password, "one");
        assert_eq!(secret_in(dir.path(), "d2").admin_password, "adm");
        save_secret_in(dir.path(), "d1", &Secret::default()).expect("clear");
        assert_eq!(secret_in(dir.path(), "d1").password, "");
        assert_eq!(secret_in(dir.path(), "d2").password, "two");
    }

    #[cfg(unix)]
    #[test]
    fn the_azuracast_key_is_kept_apart() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("dir");
        assert_eq!(azuracast_key_in(dir.path()), "");
        save_azuracast_key_in(dir.path(), " abc:def \n").expect("save");
        assert_eq!(azuracast_key_in(dir.path()), "abc:def");
        let mode = fs::metadata(dir.path().join(AZURACAST_KEY_FILE)).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        save_azuracast_key_in(dir.path(), "").expect("remove");
        assert_eq!(azuracast_key_in(dir.path()), "");
        save_azuracast_key_in(dir.path(), "").expect("again");
    }
}
