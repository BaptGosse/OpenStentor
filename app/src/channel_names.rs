//! The names of the channels of one console, kept on this computer in `channel-names.json` of the
//! settings folder of that console. Nothing here reaches the console.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use openstentor_device::channel_names::{ChannelNames, Given};
use openstentor_i18n::tr;
use openstentor_protocol::Node;
use serde::{Deserialize, Serialize};

use crate::fleet::Seat;
use crate::portable;
use crate::window::At;

pub const FILE: &str = "channel-names.json";

/// What a window without a console keeps in memory.
#[derive(Default)]
struct Fallback(Names);

/// The names of the console of a window; a window that has none keeps its own, in memory only.
pub fn of(at: &impl At) -> Names {
    let session = at.session();
    match session.seat().and_then(Seat::names) {
        Some(names) => names,
        None => at.state::<Fallback>().borrow().0.clone(),
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    channels: BTreeMap<String, Entry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    name: String,
    source: i64,
}

impl Saved {
    fn of(names: &ChannelNames) -> Saved {
        let channels = names
            .entries()
            .map(|(channel, given)| {
                (channel.to_string(), Entry { name: given.name.clone(), source: given.source })
            })
            .collect();
        Saved { channels }
    }

    fn names(self) -> ChannelNames {
        ChannelNames::from_entries(self.channels.into_iter().filter_map(|(channel, entry)| {
            Some((channel.parse().ok()?, Given { name: entry.name, source: entry.source }))
        }))
    }
}

#[derive(Debug, Default)]
struct Inner {
    names: ChannelNames,
    file: Option<PathBuf>,
    damaged: bool,
}

/// The names of one console, shared by everything that shows or resolves them. Without a folder
/// they are kept in memory only.
#[derive(Clone, Debug, Default)]
pub struct Names(Arc<Mutex<Inner>>);

impl Names {
    /// Names that are not kept: for a window that has no console.
    pub fn memory() -> Names {
        Names::default()
    }

    /// The names kept in `dir`. A file that cannot be read is left alone and nothing is written over it.
    pub fn in_folder(dir: &Path) -> Names {
        let file = dir.join(FILE);
        let (names, damaged) = match fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<Saved>(&text) {
                Ok(saved) => (saved.names(), false),
                Err(_) => (ChannelNames::default(), true),
            },
            Err(e) => (ChannelNames::default(), !portable::is_missing(&e)),
        };
        Names(Arc::new(Mutex::new(Inner { names, file: Some(file), damaged })))
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What is known now.
    pub fn get(&self) -> ChannelNames {
        self.lock().names.clone()
    }

    /// Gives `channel` a name, or takes it away with an empty one. True when something changed. When
    /// the file cannot be written the name still holds until the program ends, and the error says why.
    pub fn rename(&self, tree: &Node, channel: usize, name: &str) -> io::Result<bool> {
        let mut inner = self.lock();
        let changed = inner.names.set(tree, channel, name);
        if !changed {
            return Ok(false);
        }
        let Some(file) = inner.file.clone() else { return Ok(true) };
        if inner.damaged {
            return Err(io::Error::other(tr!(
                "{file} cannot be read, so it was left alone",
                file = file.display()
            )));
        }
        write(&file, &inner.names).map(|()| true)
    }
}

fn write(file: &Path, names: &ChannelNames) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_string_pretty(&Saved::of(names)).map_err(io::Error::other)?;
    let partial = file.with_extension("json.new");
    fs::write(&partial, text)?;
    fs::rename(&partial, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;

    fn tree() -> Node {
        SimulatedConsole::sample().tree.expect("sample tree")
    }

    #[test]
    fn names_survive_a_restart_and_can_be_taken_back() {
        let dir = tempfile::tempdir().expect("dir");
        let tree = tree();
        let names = Names::in_folder(dir.path());
        assert_eq!(names.rename(&tree, 0, "  Alice ").expect("rename"), true);
        assert_eq!(names.rename(&tree, 0, "Alice").expect("rename"), false);
        let again = Names::in_folder(dir.path());
        assert_eq!(again.get().name(&tree, 0), Some("Alice"));
        assert_eq!(again.rename(&tree, 0, "").expect("rename"), true);
        assert!(Names::in_folder(dir.path()).get().is_empty());
    }

    #[test]
    fn each_console_has_its_own_names() {
        let (one, two) = (tempfile::tempdir().expect("dir"), tempfile::tempdir().expect("dir"));
        let tree = tree();
        Names::in_folder(one.path()).rename(&tree, 0, "Alice").expect("rename");
        assert!(Names::in_folder(two.path()).get().is_empty());
    }

    #[test]
    fn a_damaged_file_is_never_replaced() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(dir.path().join(FILE), "{ not json").expect("write");
        let names = Names::in_folder(dir.path());
        assert!(names.rename(&tree(), 0, "Alice").is_err());
        assert_eq!(fs::read_to_string(dir.path().join(FILE)).expect("read"), "{ not json");
        assert_eq!(names.get().name(&tree(), 0), Some("Alice"), "it still holds until the program ends");
    }

    #[test]
    fn a_file_that_cannot_be_read_is_never_replaced_either() {
        let dir = tempfile::tempdir().expect("dir");
        fs::create_dir(dir.path().join(FILE)).expect("dir in place of the file");
        let names = Names::in_folder(dir.path());
        assert!(names.rename(&tree(), 0, "Alice").is_err());
        assert!(dir.path().join(FILE).is_dir());
    }

    #[test]
    fn a_missing_file_means_no_names_and_can_be_written() {
        let dir = tempfile::tempdir().expect("dir");
        let names = Names::in_folder(dir.path());
        assert!(names.get().is_empty());
        assert!(names.rename(&tree(), 0, "Alice").expect("rename"));
        assert!(dir.path().join(FILE).is_file());
    }

    #[test]
    fn names_that_are_only_in_memory_are_not_written_anywhere() {
        let names = Names::memory();
        assert!(names.rename(&tree(), 1, "Guest").expect("rename"));
        assert_eq!(names.get().name(&tree(), 1), Some("Guest"));
    }

    #[test]
    fn a_file_from_the_future_or_with_odd_keys_still_loads() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(
            dir.path().join(FILE),
            r#"{ "channels": { "0": { "name": "Alice", "source": 0 }, "x": { "name": "?", "source": 1 } }, "later": 1 }"#,
        )
        .expect("write");
        let names = Names::in_folder(dir.path()).get();
        assert_eq!(names.entries().count(), 1);
    }
}
