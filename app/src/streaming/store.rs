//! What is kept between runs: the destinations and the settings of the page in `streaming.json`,
//! and the passwords apart, in files that only the user can read. Nothing secret is in the first
//! file, in `preferences.json` or in any error.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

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
    /// The application whose song is the "now playing" text while it plays, empty for none.
    pub song_from: String,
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

#[cfg(test)]
static READS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn secrets_in(dir: &Path) -> BTreeMap<String, Stored> {
    #[cfg(test)]
    READS.lock().unwrap_or_else(|e| e.into_inner()).push(dir.to_path_buf());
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

/// What the file looked like when it was read: when it changed and how long it is.
type Stamp = Option<(SystemTime, u64)>;

/// What is known of the secrets file of each folder.
/// The secrets of each folder, with the stamp of the file they were read from.
type Known = BTreeMap<PathBuf, (Stamp, BTreeMap<String, Stored>)>;

static KNOWN: Mutex<Known> = Mutex::new(BTreeMap::new());

fn stamp_of(dir: &Path) -> Stamp {
    let meta = fs::metadata(dir.join(SECRETS_FILE)).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

fn forget_known(dir: &Path) {
    KNOWN.lock().unwrap_or_else(|e| e.into_inner()).remove(dir);
}

/// Like [`secret_in`], for what is asked often (the page is looked at several times a second while
/// something listens): the file is read again only when it has changed.
pub fn secret_cached_in(dir: &Path, id: &str) -> Secret {
    let stamp = stamp_of(dir);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if !known.get(dir).is_some_and(|(seen, _)| *seen == stamp) {
        known.insert(dir.to_path_buf(), (stamp, secrets_in(dir)));
    }
    known
        .get(dir)
        .and_then(|(_, all)| all.get(id))
        .map(|s| Secret { password: s.password.clone(), admin_password: s.admin_password.clone() })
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
    forget_known(dir);
    let written = write_private(&dir.join(SECRETS_FILE), text.as_bytes());
    forget_known(dir);
    written
}

/// The origin (`https://panel.example:8443`) a panel address stands for: the same server is always
/// written the same way. `None` when the address is not one of a web page.
pub fn origin_of(base: &str) -> Option<String> {
    let text = base.trim();
    let (scheme, rest) = match text.split_once("://") {
        Some((s, r)) if s.eq_ignore_ascii_case("https") => ("https", r),
        Some((s, r)) if s.eq_ignore_ascii_case("http") => ("http", r),
        _ => return None,
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let hostport = authority.rsplit_once('@').map_or(authority, |(_, h)| h).to_ascii_lowercase();
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !h.ends_with(':') && p.bytes().all(|b| b.is_ascii_digit()) && !p.is_empty() => {
            (h.to_string(), Some(p.parse::<u16>().ok()?))
        }
        Some((_, "")) => return None,
        _ => (hostport.clone(), None),
    };
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    let default = if scheme == "https" { 443 } else { 80 };
    Some(match port.filter(|p| *p != default) {
        Some(p) => format!("{scheme}://{host}:{p}"),
        None => format!("{scheme}://{host}"),
    })
}

/// What the key file holds: the origin the key was saved for, then the key.
fn key_parts(dir: &Path) -> Option<(String, String)> {
    let text = fs::read_to_string(dir.join(AZURACAST_KEY_FILE)).ok()?;
    let (origin, key) = text.split_once('\n')?;
    let (origin, key) = (origin.trim(), key.trim());
    (!origin.is_empty() && !key.is_empty()).then(|| (origin.to_string(), key.to_string()))
}

/// The API key of AzuraCast, only when it was saved for the server `base` is the address of. A key
/// of an older version, kept without a server, is never given: it would go wherever it is asked.
pub fn azuracast_key_in(dir: &Path, base: &str) -> String {
    match (key_parts(dir), origin_of(base)) {
        (Some((saved, key)), Some(asked)) if saved == asked => key,
        _ => String::new(),
    }
}

/// The server the kept key belongs to.
pub fn azuracast_key_origin_in(dir: &Path) -> Option<String> {
    key_parts(dir).map(|(origin, _)| origin)
}

/// Keeps the API key of AzuraCast with the server `base` is the address of; an empty one removes
/// the file.
pub fn save_azuracast_key_in(dir: &Path, base: &str, key: &str) -> io::Result<()> {
    let path = dir.join(AZURACAST_KEY_FILE);
    if key.trim().is_empty() {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let origin = origin_of(base).ok_or_else(|| io::Error::other("the address is not a web address"))?;
    write_private(&path, format!("{origin}\n{}\n", key.trim()).as_bytes())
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
    secret_cached_in(&dir(), id)
}

pub fn save_secret(id: &str, secret: &Secret) -> io::Result<()> {
    save_secret_in(&dir(), id, secret)
}

pub fn azuracast_key(base: &str) -> String {
    azuracast_key_in(&dir(), base)
}

pub fn save_azuracast_key(base: &str, key: &str) -> io::Result<()> {
    save_azuracast_key_in(&dir(), base, key)
}

/// Whether a key is kept for a server, without reading it.
pub fn azuracast_key_set() -> bool {
    azuracast_key_origin_in(&dir()).is_some()
}

/// Whether the key kept is the one of the server `base` is the address of.
pub fn azuracast_key_fits(base: &str) -> bool {
    azuracast_key_origin_in(&dir()).is_some_and(|saved| origin_of(base).is_some_and(|asked| saved == asked))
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
        let mut changed = s.destinations.iter().find(|d| d.id == "d1").cloned().expect("d1");
        changed.name = "New".into();
        assert_eq!(s.put(changed), "d1");
        assert_eq!(s.destinations.len(), 2);
        assert_eq!(s.destinations.iter().find(|d| d.id == "d1").map(|d| d.name.as_str()), Some("New"));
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

    #[test]
    fn the_passwords_are_read_again_only_when_the_file_changed() {
        let dir = tempfile::tempdir().expect("dir");
        let reads =
            || READS.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|d| *d == dir.path()).count();
        assert_eq!(secret_cached_in(dir.path(), "d1").password, "");
        let first = reads();
        for _ in 0..20 {
            assert_eq!(secret_cached_in(dir.path(), "d1").password, "");
        }
        assert_eq!(reads(), first, "a file that is not there is not read again and again");
        save_secret_in(dir.path(), "d1", &secret("one")).expect("save");
        let after_save = reads();
        for _ in 0..20 {
            assert_eq!(secret_cached_in(dir.path(), "d1").password, "one");
        }
        assert_eq!(reads(), after_save + 1);
        save_secret_in(dir.path(), "d1", &secret("two")).expect("save");
        assert_eq!(secret_cached_in(dir.path(), "d1").password, "two");
        save_secret_in(dir.path(), "d1", &Secret::default()).expect("remove");
        assert_eq!(secret_cached_in(dir.path(), "d1").password, "");
    }

    #[cfg(unix)]
    #[test]
    fn the_azuracast_key_is_kept_apart() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("dir");
        let panel = "https://panel.example";
        assert_eq!(azuracast_key_in(dir.path(), panel), "");
        save_azuracast_key_in(dir.path(), panel, " abc:def \n").expect("save");
        assert_eq!(azuracast_key_in(dir.path(), panel), "abc:def");
        let mode = fs::metadata(dir.path().join(AZURACAST_KEY_FILE)).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        save_azuracast_key_in(dir.path(), panel, "").expect("remove");
        assert_eq!(azuracast_key_in(dir.path(), panel), "");
        save_azuracast_key_in(dir.path(), panel, "").expect("again");
    }

    #[test]
    fn the_azuracast_key_is_given_to_the_server_it_was_saved_for_only() {
        let dir = tempfile::tempdir().expect("dir");
        save_azuracast_key_in(dir.path(), "https://Panel.Example:443/dashboard", "secret-key").expect("save");
        for same in ["https://panel.example", "https://panel.example/", "HTTPS://PANEL.EXAMPLE:443/api"] {
            assert_eq!(azuracast_key_in(dir.path(), same), "secret-key", "{same}");
        }
        for other in [
            "https://panel.example:8443",
            "http://panel.example",
            "https://other.example",
            "https://panel.example.evil.example",
            "https://user@evil.example",
            "not an address",
            "",
        ] {
            assert_eq!(azuracast_key_in(dir.path(), other), "", "{other}");
        }
        assert_eq!(azuracast_key_origin_in(dir.path()).as_deref(), Some("https://panel.example"));
        assert!(save_azuracast_key_in(dir.path(), "panel.example", "k").is_err());
        assert_eq!(azuracast_key_in(dir.path(), "https://panel.example"), "secret-key");
    }

    #[test]
    fn a_key_of_an_older_version_has_no_server_and_goes_nowhere() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(dir.path().join(AZURACAST_KEY_FILE), "abc:def\n").expect("write");
        assert_eq!(azuracast_key_in(dir.path(), "https://panel.example"), "");
        assert_eq!(azuracast_key_origin_in(dir.path()), None);
    }

    #[test]
    fn an_origin_is_written_the_same_way_for_the_same_server() {
        assert_eq!(origin_of("https://a.example:443").as_deref(), Some("https://a.example"));
        assert_eq!(origin_of("http://a.example:80/x").as_deref(), Some("http://a.example"));
        assert_eq!(origin_of("http://a.example:8080").as_deref(), Some("http://a.example:8080"));
        assert_eq!(origin_of("https://[::1]:8443/x").as_deref(), Some("https://[::1]:8443"));
        assert_eq!(origin_of("https://"), None);
        assert_eq!(origin_of("ftp://a.example"), None);
        assert_eq!(origin_of("https://a.example:"), None);
    }
}
