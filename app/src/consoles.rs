//! What is remembered about each console between two runs: its name, its folders, whether it has
//! its own window.
//!
//! One console is the *home* one: it keeps the folders the application used before it knew several,
//! so that nothing that exists is moved, copied or lost. It is the last console used by then, or the
//! first one ever connected. The others have folders named after their key.

use openstentor_i18n::tr;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use openstentor_device::discovery::{Console, ConsoleKey, Memory};
use serde::{Deserialize, Serialize};

use crate::backups::Vault;
use crate::connection::TransferMarker;
use crate::paths;
use crate::transfers::CONVERTED_DIR;

pub const FILE: &str = "consoles.json";
/// Folder that holds one folder for each console that is not the home one.
const DIR: &str = "consoles";
const MAX_NAME: usize = 32;

/// The application folders, before any console is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bases {
    pub config: PathBuf,
    pub shows: PathBuf,
    pub cache: PathBuf,
    pub state: PathBuf,
}

impl Bases {
    pub fn system() -> Bases {
        Bases {
            config: paths::config_dir(),
            shows: paths::shows_dir(),
            cache: paths::cache_dir(),
            state: paths::state_dir(),
        }
    }

    /// Everything below one folder, for tests and demonstrations.
    pub fn below(dir: &Path) -> Bases {
        Bases {
            config: dir.join("config"),
            shows: dir.join("shows"),
            cache: dir.join("cache"),
            state: dir.join("state"),
        }
    }
}

/// The folders of one console. They are only given for a [`ConsoleKey`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// Saved shows, common to every console: they can be restored to any of them.
    pub shows: PathBuf,
    /// Backups made of this console, with the undo of its last restore.
    pub vault: Vault,
    /// Choices made for this console, next to the preferences of the application.
    pub config: PathBuf,
    pub cache: PathBuf,
    pub state: PathBuf,
}

impl Home {
    fn of(bases: &Bases, key: ConsoleKey, home: bool) -> Home {
        let own = |base: &Path| if home { base.to_path_buf() } else { base.join(DIR).join(key.to_hex()) };
        Home {
            shows: bases.shows.clone(),
            vault: Vault::of(&bases.shows, key, home),
            config: own(&bases.config),
            cache: own(&bases.cache),
            state: own(&bases.state),
        }
    }

    /// The folders shown while no console was ever connected.
    fn nobody(bases: &Bases) -> Home {
        Home {
            shows: bases.shows.clone(),
            vault: Vault::below(&bases.shows),
            config: bases.config.clone(),
            cache: bases.cache.clone(),
            state: bases.state.clone(),
        }
    }

    /// Local copies of the sounds of its pads.
    pub fn sounds(&self) -> PathBuf {
        self.cache.join(CONVERTED_DIR)
    }

    pub(crate) fn marker(&self) -> TransferMarker {
        TransferMarker::new(&self.state)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Entry {
    /// Name given by the user; empty to use the one of the model.
    name: String,
    model: String,
    /// Shown in its own window the last time.
    own_window: bool,
    /// Not a RØDE console.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    mixer: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    home: Option<String>,
    consoles: BTreeMap<String, Entry>,
}

/// The consoles this computer knows.
#[derive(Debug)]
pub struct Registry {
    bases: Bases,
    memory: Memory,
    saved: Mutex<Saved>,
}

impl Registry {
    /// Reads what is known in `bases`. A file that cannot be read is left alone and nothing is
    /// written over it.
    pub fn open(bases: Bases) -> Registry {
        let saved = fs::read_to_string(bases.config.join(FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Registry { memory: Memory::new(&bases.state), bases, saved: Mutex::new(saved) }
    }

    fn lock(&self) -> MutexGuard<'_, Saved> {
        self.saved.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self, saved: &Saved) -> io::Result<()> {
        let file = self.bases.config.join(FILE);
        if fs::read_to_string(&file).is_ok_and(|t| serde_json::from_str::<Saved>(&t).is_err()) {
            return Err(io::Error::other(tr!(
                "{file} cannot be read, so it was left alone",
                file = file.display()
            )));
        }
        fs::create_dir_all(&self.bases.config)?;
        let text = serde_json::to_string_pretty(saved).map_err(io::Error::other)?;
        let partial = file.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, file)
    }

    pub fn bases(&self) -> &Bases {
        &self.bases
    }

    /// The console shown last, also by versions that knew only one.
    pub fn last(&self) -> Option<ConsoleKey> {
        self.memory.load()
    }

    pub fn set_last(&self, key: ConsoleKey) {
        if self.memory.load() != Some(key) {
            let _ = self.memory.save(key);
        }
    }

    /// Meets a console: remembers its model and gives its folders. The first console ever met
    /// becomes the home one, unless another was used before.
    pub fn meet(&self, console: &Console) -> Home {
        let key = console.key();
        let mut saved = self.lock();
        let before = saved.clone();
        let home = saved.home.get_or_insert_with(|| self.memory.load().unwrap_or(key).to_hex()).clone();
        saved.consoles.entry(key.to_hex()).or_default().model = console.name();
        if *saved != before {
            let _ = self.write(&saved);
        }
        Home::of(&self.bases, key, home == key.to_hex())
    }

    /// Meets a mixer that is not a RØDE console. It never becomes the home one and is never the one
    /// used last: both decide folders that only a RØDE console has used.
    pub fn meet_mixer(&self, key: ConsoleKey, model: &str) -> Home {
        let mut saved = self.lock();
        let before = saved.clone();
        let entry = saved.consoles.entry(key.to_hex()).or_default();
        entry.model = model.to_string();
        entry.mixer = true;
        if *saved != before {
            let _ = self.write(&saved);
        }
        Home::of(&self.bases, key, false)
    }

    /// The folders to show while no console is there: those of the last one.
    pub fn waiting(&self) -> Home {
        let saved = self.lock();
        match self.memory.load() {
            Some(key) => {
                let home = saved.home.as_ref().is_none_or(|h| *h == key.to_hex());
                Home::of(&self.bases, key, home)
            }
            None => Home::nobody(&self.bases),
        }
    }

    /// How many RØDE consoles were met on this computer.
    pub fn count(&self) -> usize {
        self.lock().consoles.values().filter(|e| !e.mixer).count()
    }

    /// The name the user gave to a console, if any.
    pub fn given_name(&self, key: ConsoleKey) -> Option<String> {
        self.lock().consoles.get(&key.to_hex()).map(|e| e.name.clone()).filter(|n| !n.is_empty())
    }

    /// Names a console; an empty name gives back the one of its model.
    pub fn rename(&self, key: ConsoleKey, name: &str) -> io::Result<()> {
        let name: String = name.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
        let mut saved = self.lock();
        saved.consoles.entry(key.to_hex()).or_default().name = name.trim().to_string();
        self.write(&saved)
    }

    pub fn own_window(&self, key: ConsoleKey) -> bool {
        self.lock().consoles.get(&key.to_hex()).is_some_and(|e| e.own_window)
    }

    pub fn set_own_window(&self, key: ConsoleKey, own: bool) -> io::Result<()> {
        let mut saved = self.lock();
        let entry = saved.consoles.entry(key.to_hex()).or_default();
        if entry.own_window == own {
            return Ok(());
        }
        entry.own_window = own;
        self.write(&saved)
    }
}

/// Names that tell several consoles apart: what follows the name is only added to those that would
/// read the same.
pub fn labels(consoles: &[(String, String)]) -> Vec<String> {
    let same = |name: &str| consoles.iter().filter(|(n, _)| n.eq_ignore_ascii_case(name)).count() > 1;
    consoles
        .iter()
        .map(|(name, port)| if same(name) { format!("{name} ({port})") } else { name.clone() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn console(serial: &str, port: &str) -> Console {
        Console::simulated(0x0094, serial, port, PathBuf::from("/dev/null"))
    }

    #[test]
    fn the_last_console_of_the_previous_version_keeps_its_folders() {
        let dir = tempfile::tempdir().expect("dir");
        let bases = Bases::below(dir.path());
        let (old, new) = (console("OLD", "8-1"), console("NEW", "8-2"));
        Memory::new(&bases.state).save(old.key()).expect("save");
        let registry = Registry::open(bases.clone());
        assert_eq!(registry.waiting().cache, bases.cache);
        let other = registry.meet(&new);
        assert_ne!(other.cache, bases.cache, "the new one came first and did not take them");
        assert!(other.cache.starts_with(&bases.cache) && other.state.starts_with(&bases.state));
        assert_eq!(other.shows, bases.shows, "shows are common");
        let home = registry.meet(&old);
        assert_eq!((&home.cache, &home.state), (&bases.cache, &bases.state));
        assert_eq!(home.config, bases.config);
        assert_eq!(home.vault.dir(), Vault::below(&bases.shows).dir());
        let again = Registry::open(bases);
        again.set_last(new.key());
        assert_eq!(again.meet(&old), home, "and that does not change with the console used last");
        assert_eq!(again.meet(&new), other);
        assert_eq!(again.count(), 2);
    }

    #[test]
    fn names_are_kept_and_can_be_taken_back() {
        let dir = tempfile::tempdir().expect("dir");
        let key = console("A", "8-1").key();
        let registry = Registry::open(Bases::below(dir.path()));
        registry.meet(&console("A", "8-1"));
        assert_eq!(registry.given_name(key), None);
        registry.rename(key, "  Studio\n ").expect("rename");
        registry.set_own_window(key, true).expect("window");
        let again = Registry::open(Bases::below(dir.path()));
        assert_eq!(again.given_name(key).as_deref(), Some("Studio"));
        assert!(again.own_window(key));
        again.rename(key, "").expect("rename");
        assert_eq!(again.given_name(key), None);
    }

    #[test]
    fn another_mixer_never_takes_the_folders_of_a_rode_console() {
        let dir = tempfile::tempdir().expect("dir");
        let bases = Bases::below(dir.path());
        let registry = Registry::open(bases.clone());
        let rode = console("SAME", "8-1");
        let key = ConsoleKey::of_mixer("goxlr", "SAME");
        assert_ne!(key, rode.key(), "one serial number, two families");

        let mixer = registry.meet_mixer(key, "GoXLR");
        assert!(mixer.config.starts_with(bases.config.join(DIR)));
        assert!(mixer.cache.starts_with(bases.cache.join(DIR)));
        assert_eq!(mixer.shows, bases.shows);
        assert_eq!(registry.last(), None);
        assert_eq!(registry.count(), 0);
        assert_eq!(registry.waiting().config, bases.config);

        let home = registry.meet(&rode);
        assert_eq!((&home.config, &home.cache, &home.state), (&bases.config, &bases.cache, &bases.state));
        assert_eq!(registry.count(), 1);

        registry.rename(key, "Desk").expect("rename");
        registry.set_own_window(key, true).expect("window");
        let again = Registry::open(bases);
        assert_eq!(again.meet_mixer(key, "GoXLR"), mixer);
        assert_eq!(again.given_name(key).as_deref(), Some("Desk"));
        assert!(again.own_window(key));
        assert_eq!(again.meet(&rode), home);
    }

    #[test]
    fn a_damaged_file_is_never_replaced() {
        let dir = tempfile::tempdir().expect("dir");
        let bases = Bases::below(dir.path());
        fs::create_dir_all(&bases.config).expect("dir");
        fs::write(bases.config.join(FILE), "{ not json").expect("write");
        let registry = Registry::open(bases.clone());
        registry.meet(&console("A", "8-1"));
        assert!(registry.rename(console("A", "8-1").key(), "Studio").is_err());
        assert_eq!(fs::read_to_string(bases.config.join(FILE)).expect("read"), "{ not json");
    }

    #[test]
    fn only_names_that_read_the_same_get_their_port() {
        let pair = |n: &str, p: &str| (n.to_string(), p.to_string());
        assert_eq!(labels(&[pair("Pro II", "usb 8-1"), pair("Duo", "usb 8-2")]), ["Pro II", "Duo"]);
        assert_eq!(
            labels(&[pair("Pro II", "usb 8-1"), pair("pro ii", "usb 8-2"), pair("Duo", "usb 9-1")]),
            ["Pro II (usb 8-1)", "pro ii (usb 8-2)", "Duo"]
        );
    }
}
