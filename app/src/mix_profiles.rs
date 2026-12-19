//! The mixes of outputs that a person kept under a name, in `mix-profiles.json` of the settings
//! folder of their console. Nothing here reaches the console.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use openstentor_device::mix_profiles::{MixProfile, clean, kept};
use openstentor_device::mixes::{CellMemo, CellState};
use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::portable;

pub const FILE: &str = "mix-profiles.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    profiles: Vec<Entry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    name: String,
    cells: Vec<Cell>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Cell {
    source: i64,
    /// `linked`, `own_level` or `off`.
    state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    level: Option<f32>,
}

fn state_word(state: CellState) -> &'static str {
    match state {
        CellState::Linked => "linked",
        CellState::Unlinked => "own_level",
        CellState::Disabled => "off",
    }
}

fn state_of(word: &str) -> Option<CellState> {
    match word {
        "linked" => Some(CellState::Linked),
        "own_level" => Some(CellState::Unlinked),
        "off" => Some(CellState::Disabled),
        _ => None,
    }
}

impl Saved {
    fn of(profiles: &[MixProfile]) -> Saved {
        let profiles = profiles
            .iter()
            .map(|p| Entry {
                name: p.name.clone(),
                cells: p
                    .cells
                    .iter()
                    .map(|c| Cell { source: c.source, state: state_word(c.state).into(), level: c.level })
                    .collect(),
            })
            .collect();
        Saved { profiles }
    }

    fn profiles(self) -> Vec<MixProfile> {
        self.profiles
            .into_iter()
            .filter_map(|entry| {
                let name = clean(&entry.name);
                let cells: Vec<CellMemo> = entry
                    .cells
                    .into_iter()
                    .filter_map(|c| {
                        let state = state_of(&c.state)?;
                        kept(CellMemo { source: c.source, state, level: c.level, anchor: None })
                    })
                    .collect();
                (!name.is_empty()).then_some(MixProfile { name, cells })
            })
            .collect()
    }
}

/// The profiles of one console. Without a folder they are kept in memory only.
#[derive(Debug, Default)]
pub struct Profiles {
    list: Vec<MixProfile>,
    file: Option<PathBuf>,
    damaged: bool,
}

impl Profiles {
    pub fn memory() -> Profiles {
        Profiles::default()
    }

    /// The profiles kept in `dir`. A file that cannot be read is left alone and nothing is written over it.
    pub fn in_folder(dir: &Path) -> Profiles {
        let file = dir.join(FILE);
        let (list, damaged) = match fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<Saved>(&text) {
                Ok(saved) => (saved.profiles(), false),
                Err(_) => (Vec::new(), true),
            },
            Err(e) => (Vec::new(), !portable::is_missing(&e)),
        };
        Profiles { list, file: Some(file), damaged }
    }

    pub fn list(&self) -> &[MixProfile] {
        &self.list
    }

    fn keep(&self) -> io::Result<()> {
        let Some(file) = &self.file else { return Ok(()) };
        if self.damaged {
            return Err(io::Error::other(tr!(
                "{file} cannot be read, so it was left alone",
                file = file.display()
            )));
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(&Saved::of(&self.list)).map_err(io::Error::other)?;
        let partial = file.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, file)
    }

    /// Keeps `profile`, in the place of the one that has the same name, whatever the case. True when
    /// it replaced one.
    pub fn save(&mut self, profile: MixProfile) -> io::Result<bool> {
        let same = |p: &MixProfile| p.name.to_lowercase() == profile.name.to_lowercase();
        let replaced = match self.list.iter().position(same) {
            Some(at) => {
                self.list[at] = profile;
                true
            }
            None => {
                self.list.push(profile);
                false
            }
        };
        self.keep().map(|()| replaced)
    }

    /// Forgets the profile at `index`.
    pub fn delete(&mut self, index: usize) -> io::Result<()> {
        if index < self.list.len() {
            self.list.remove(index);
            self.keep()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str, level: Option<f32>) -> MixProfile {
        MixProfile {
            name: name.into(),
            cells: vec![
                CellMemo::plain(0, CellState::Linked),
                CellMemo { source: 3, state: CellState::Unlinked, level, anchor: None },
                CellMemo::plain(4, CellState::Disabled),
            ],
        }
    }

    #[test]
    fn profiles_survive_a_restart() {
        let dir = tempfile::tempdir().expect("dir");
        let mut kept = Profiles::in_folder(dir.path());
        assert!(!kept.save(profile("Podcast", Some(0.35))).expect("save"));
        assert!(!kept.save(profile("Live", Some(0.5))).expect("save"));
        let again = Profiles::in_folder(dir.path());
        assert_eq!(again.list(), kept.list());
        assert_eq!(again.list()[0].cells[1].level, Some(0.35));
    }

    #[test]
    fn a_name_used_again_replaces_the_profile_whatever_its_case() {
        let mut kept = Profiles::memory();
        kept.save(profile("Podcast", Some(0.2))).expect("save");
        assert!(kept.save(profile("PODCAST", Some(0.9))).expect("save"));
        assert_eq!(kept.list().len(), 1);
        assert_eq!(kept.list()[0].cells[1].level, Some(0.9));
    }

    #[test]
    fn a_profile_can_be_deleted_and_the_others_stay() {
        let dir = tempfile::tempdir().expect("dir");
        let mut kept = Profiles::in_folder(dir.path());
        kept.save(profile("A", None)).expect("save");
        kept.save(profile("B", None)).expect("save");
        kept.delete(0).expect("delete");
        kept.delete(7).expect("nothing there");
        let names: Vec<_> = Profiles::in_folder(dir.path()).list().iter().map(|p| p.name.clone()).collect();
        assert_eq!(names, ["B"]);
    }

    #[test]
    fn a_damaged_file_is_never_replaced_and_each_console_has_its_own() {
        let (one, two) = (tempfile::tempdir().expect("dir"), tempfile::tempdir().expect("dir"));
        fs::write(one.path().join(FILE), "{ not json").expect("write");
        let mut kept = Profiles::in_folder(one.path());
        assert!(kept.save(profile("A", None)).is_err());
        assert_eq!(fs::read_to_string(one.path().join(FILE)).expect("read"), "{ not json");
        assert!(Profiles::in_folder(two.path()).list().is_empty());
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_taken_for_an_empty_one() {
        let dir = tempfile::tempdir().expect("dir");
        fs::create_dir(dir.path().join(FILE)).expect("something in the way");
        let mut kept = Profiles::in_folder(dir.path());
        assert!(kept.save(profile("A", None)).is_err());
        assert!(dir.path().join(FILE).is_dir());
    }

    #[test]
    fn a_level_of_the_file_stays_within_the_scale_and_an_own_level_needs_one() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(
            dir.path().join(FILE),
            r#"{ "profiles": [ { "name": "X", "cells": [
                { "source": 1, "state": "own_level", "level": 40.0 },
                { "source": 2, "state": "own_level" } ] } ] }"#,
        )
        .expect("write");
        let kept = Profiles::in_folder(dir.path());
        let cells = &kept.list()[0].cells;
        assert_eq!(cells.len(), 1);
        assert_eq!((cells[0].source, cells[0].level), (1, Some(1.0)));
    }

    #[test]
    fn a_state_the_program_does_not_know_is_left_out_of_the_profile() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(
            dir.path().join(FILE),
            r#"{ "profiles": [ { "name": "X", "cells": [
                { "source": 1, "state": "off" }, { "source": 2, "state": "from_the_future" } ] } ] }"#,
        )
        .expect("write");
        let kept = Profiles::in_folder(dir.path());
        assert_eq!(kept.list()[0].cells.len(), 1);
    }
}
