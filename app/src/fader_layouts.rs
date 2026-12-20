//! The arrangements of the faders that a person kept under a name, in `fader-layouts.json` of the
//! settings folder of their console. Nothing here reaches the console.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use openstentor_device::channel_names::clean;
use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::portable;

pub const FILE: &str = "fader-layouts.json";

/// Form of the file that this version reads and writes; a file without a number is of the first one.
/// Raised whenever something is added to the file: an older version leaves a newer file alone instead
/// of dropping what it does not know.
pub const VERSION: u32 = 1;

/// The most arrangements kept for one console.
pub const MOST: usize = 50;

/// One arrangement: the source of each fader in the order of the faders, `-1` for a free fader.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub name: String,
    pub faders: Vec<i64>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    version: u32,
    layouts: Vec<Kept>,
}

/// Whether the file may be written over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Ours,
    Damaged,
    Newer,
}

impl Saved {
    fn layouts(self) -> Vec<Kept> {
        self.layouts
            .into_iter()
            .filter_map(|kept| {
                let name = clean(&kept.name);
                let faders: Vec<i64> = kept.faders.into_iter().map(|id| id.max(-1)).collect();
                (!name.is_empty() && !faders.is_empty()).then_some(Kept { name, faders })
            })
            .take(MOST)
            .collect()
    }
}

/// The arrangements of one console. Without a folder they are kept in memory only.
#[derive(Debug, Default)]
pub struct Layouts {
    list: Vec<Kept>,
    file: Option<PathBuf>,
    state: State,
}

impl Layouts {
    pub fn memory() -> Layouts {
        Layouts::default()
    }

    /// The arrangements kept in `dir`. A file that cannot be read, or that a newer version wrote, is left
    /// alone and nothing is written over it; only a file that is not there means none.
    pub fn in_folder(dir: &Path) -> Layouts {
        let file = dir.join(FILE);
        let (list, state) = match fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<Saved>(&text) {
                Ok(saved) if saved.version > VERSION => (saved.layouts(), State::Newer),
                Ok(saved) => (saved.layouts(), State::Ours),
                Err(_) => (Vec::new(), State::Damaged),
            },
            Err(e) if portable::is_missing(&e) => (Vec::new(), State::Ours),
            Err(_) => (Vec::new(), State::Damaged),
        };
        Layouts { list, file: Some(file), state }
    }

    pub fn list(&self) -> &[Kept] {
        &self.list
    }

    fn keep(&self) -> io::Result<()> {
        let Some(file) = &self.file else { return Ok(()) };
        match self.state {
            State::Ours => {}
            State::Damaged => {
                return Err(io::Error::other(tr!(
                    "{file} cannot be read, so it was left alone",
                    file = file.display()
                )));
            }
            State::Newer => {
                return Err(io::Error::other(tr!(
                    "{file} was written by a newer version of OpenStentor, so it was left alone",
                    file = file.display()
                )));
            }
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let saved = Saved { version: VERSION, layouts: self.list.clone() };
        let text = serde_json::to_string_pretty(&saved).map_err(io::Error::other)?;
        let partial = file.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, file)
    }

    /// Keeps `faders` under `name`, in the place of the arrangement that has the same name, whatever the
    /// case. True when it replaced one. An empty name keeps nothing.
    pub fn save(&mut self, name: &str, faders: Vec<i64>) -> io::Result<bool> {
        let name = clean(name);
        if name.is_empty() {
            return Err(io::Error::other(tr!("Give the arrangement a name first.")));
        }
        let same = |k: &Kept| k.name.to_lowercase() == name.to_lowercase();
        let previous = self.list.clone();
        let replaced = match self.list.iter().position(same) {
            Some(at) => {
                self.list[at] = Kept { name, faders };
                true
            }
            None if self.list.len() >= MOST => {
                return Err(io::Error::other(tr!(
                    "{n} arrangements are kept already: delete one first.",
                    n = MOST
                )));
            }
            None => {
                self.list.push(Kept { name, faders });
                false
            }
        };
        match self.keep() {
            Ok(()) => Ok(replaced),
            Err(e) => {
                self.list = previous;
                Err(e)
            }
        }
    }

    /// Forgets the arrangement at `index`.
    pub fn delete(&mut self, index: usize) -> io::Result<()> {
        if index >= self.list.len() {
            return Ok(());
        }
        let removed = self.list.remove(index);
        self.keep().inspect_err(|_| self.list.insert(index, removed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrangements_survive_a_restart() {
        let dir = tempfile::tempdir().expect("dir");
        let mut kept = Layouts::in_folder(dir.path());
        assert!(!kept.save("Podcast", vec![0, 1, -1, 12]).expect("save"));
        assert!(!kept.save("  Live  ", vec![3, 2]).expect("save"));
        let again = Layouts::in_folder(dir.path());
        assert_eq!(again.list(), kept.list());
        assert_eq!(again.list()[1].name, "Live");
        assert_eq!(again.list()[0].faders, [0, 1, -1, 12]);
    }

    #[test]
    fn a_name_used_again_replaces_the_arrangement_whatever_its_case() {
        let mut kept = Layouts::memory();
        kept.save("Podcast", vec![0]).expect("save");
        assert!(kept.save("PODCAST", vec![1]).expect("save"));
        assert_eq!(kept.list().len(), 1);
        assert_eq!(kept.list()[0].faders, [1]);
        assert!(kept.save("   ", vec![1]).is_err());
    }

    #[test]
    fn an_arrangement_can_be_deleted_and_the_others_stay() {
        let dir = tempfile::tempdir().expect("dir");
        let mut kept = Layouts::in_folder(dir.path());
        kept.save("A", vec![0]).expect("save");
        kept.save("B", vec![1]).expect("save");
        kept.delete(0).expect("delete");
        kept.delete(7).expect("nothing there");
        let names: Vec<_> = Layouts::in_folder(dir.path()).list().iter().map(|k| k.name.clone()).collect();
        assert_eq!(names, ["B"]);
    }

    #[test]
    fn a_damaged_file_is_never_replaced_and_each_console_has_its_own() {
        let (one, two) = (tempfile::tempdir().expect("dir"), tempfile::tempdir().expect("dir"));
        fs::write(one.path().join(FILE), "{ not json").expect("write");
        let mut kept = Layouts::in_folder(one.path());
        assert!(kept.save("A", vec![0]).is_err());
        assert!(kept.list().is_empty(), "what could not be kept is not shown as kept");
        assert_eq!(fs::read_to_string(one.path().join(FILE)).expect("read"), "{ not json");
        assert!(Layouts::in_folder(two.path()).list().is_empty());
    }

    #[test]
    fn a_file_of_a_newer_version_is_read_and_never_replaced() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join(FILE);
        let newer = r#"{ "version": 2, "layouts": [ { "name": "Live", "faders": [0], "colour": 3 } ] }"#;
        fs::write(&file, newer).expect("write");
        let mut kept = Layouts::in_folder(dir.path());
        assert_eq!(kept.list().len(), 1, "what is known of it can still be brought back");
        let refused = kept.save("A", vec![0]).expect_err("left alone");
        assert!(refused.to_string().contains("newer version"), "{refused}");
        assert!(kept.delete(0).is_err());
        assert_eq!(kept.list().len(), 1);
        assert_eq!(fs::read_to_string(&file).expect("read"), newer);
    }

    #[test]
    fn a_file_carries_its_version_and_one_without_is_the_first() {
        let dir = tempfile::tempdir().expect("dir");
        let file = dir.path().join(FILE);
        fs::write(&file, r#"{ "layouts": [ { "name": "Old", "faders": [1] } ] }"#).expect("write");
        Layouts::in_folder(dir.path()).save("New", vec![0]).expect("save");
        let text = fs::read_to_string(&file).expect("read");
        assert!(text.contains(&format!("\"version\": {VERSION}")), "{text}");
        assert_eq!(Layouts::in_folder(dir.path()).list().len(), 2);
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_taken_for_an_empty_one() {
        let dir = tempfile::tempdir().expect("dir");
        fs::create_dir(dir.path().join(FILE)).expect("something in the way");
        let mut kept = Layouts::in_folder(dir.path());
        assert!(kept.save("A", vec![0]).is_err());
        assert!(dir.path().join(FILE).is_dir());
    }

    #[test]
    fn a_missing_file_means_none_and_can_be_written() {
        let dir = tempfile::tempdir().expect("dir");
        let mut kept = Layouts::in_folder(dir.path());
        assert!(kept.list().is_empty());
        kept.save("A", vec![0]).expect("save");
        assert!(dir.path().join(FILE).is_file());
    }

    #[test]
    fn a_file_with_odd_entries_still_loads_what_it_can() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(
            dir.path().join(FILE),
            r#"{ "layouts": [ { "name": "  ", "faders": [1] }, { "name": "Empty", "faders": [] },
                { "name": "Ok", "faders": [0, -7, 12] } ], "later": 1 }"#,
        )
        .expect("write");
        let kept = Layouts::in_folder(dir.path());
        assert_eq!(kept.list().len(), 1);
        assert_eq!(kept.list()[0].faders, [0, -1, 12]);
    }
}
