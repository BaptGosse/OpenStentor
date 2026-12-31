//! Compositions: a named sequence of actions that one press runs. They are kept in
//! `compositions.json` of the data folder, never on the console. Nothing here runs anything: the
//! steps are described by [`Task`], run by [`run`], and shown and edited through [`catalogue`].

pub mod catalogue;
pub mod run;

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::api::midi::Action;
use crate::{paths, portable};

pub const FILE: &str = "compositions.json";
/// The version of the file this program writes. A file with a higher one is read as far as it can
/// be and never written over.
pub const VERSION: u32 = 1;
/// The colours of a composition are the pad colours of the console, counted from 0.
pub const COLOURS: u8 = 12;
/// The longest name, in characters.
pub const MAX_NAME: usize = 40;
/// The most compositions kept.
pub const MOST: usize = 100;
/// The most steps of one composition.
pub const MOST_STEPS: usize = 60;
/// The longest wait of one step, in milliseconds.
pub const MAX_WAIT_MS: u32 = 600_000;

/// What one step does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Task {
    /// Waits, then goes on.
    Wait { ms: u32 },
    /// Stops until the person says yes on this computer; no, or no answer, ends the composition.
    Confirm {
        #[serde(default)]
        message: String,
    },
    /// Anything the bindings can do: a command of the interface (console, OBS scenes, radio
    /// streaming, local network, mixes, sounds of the computer), OBS requests, a sound, keys, a program.
    Action { action: Action },
    /// Takes the preview of the studio mode on air with a cut.
    ObsCut,
    /// Puts the scene on air with a fade.
    ObsFade { scene: String },
    /// Restarts a media source of OBS, or stops it when it plays.
    ObsMedia { input: String },
    /// Sets the volume of an input of OBS, in decibels.
    ObsVolume { input: String, db: f64 },
    /// Turns studio mode on or off.
    ObsStudio { on: bool },
}

/// A named sequence of steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Composition {
    /// Never changes and is never given twice: pads, shortcuts and video pads find it by it.
    pub id: u32,
    pub name: String,
    /// Index of the colour, 0 to [`COLOURS`] - 1.
    #[serde(default)]
    pub colour: u8,
    #[serde(default)]
    pub steps: Vec<Task>,
    /// A step that fails does not stop the ones after it.
    #[serde(default)]
    pub keep_going: bool,
}

/// Why a change was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    EmptyName,
    Taken(String),
    TooMany,
    Unknown,
}

impl Fault {
    pub fn text(&self) -> String {
        match self {
            Fault::EmptyName => tr!("Give the composition a name."),
            Fault::Taken(name) => tr!("A composition is already called {name}.", name = name),
            Fault::TooMany => tr!("There are too many compositions."),
            Fault::Unknown => tr!("This composition no longer exists."),
        }
    }
}

/// How something names a composition: by its number, or by its name whatever the case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reference {
    Id(u32),
    Name(String),
}

fn clean(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect()
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Every composition, in the order the person keeps them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Compositions {
    pub version: u32,
    pub list: Vec<Composition>,
    pub next_id: u32,
}

impl Default for Compositions {
    fn default() -> Self {
        Compositions { version: VERSION, list: Vec::new(), next_id: 1 }
    }
}

impl Compositions {
    /// Reads the compositions from their text. What cannot be kept is put right: a name given twice
    /// is numbered, a number given twice is changed, a colour or a wait out of its scale is brought back.
    pub fn from_text(text: &str) -> Result<Compositions, serde_json::Error> {
        let mut all: Compositions = serde_json::from_str(text)?;
        all.normalise();
        Ok(all)
    }

    pub fn to_text(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    fn normalise(&mut self) {
        let mut ids = HashSet::new();
        let mut highest = self.next_id.max(1);
        for c in &self.list {
            highest = highest.max(c.id.saturating_add(1));
        }
        let mut names: Vec<String> = Vec::new();
        for c in &mut self.list {
            if c.id == 0 || !ids.insert(c.id) {
                c.id = highest;
                highest = highest.saturating_add(1);
                ids.insert(c.id);
            }
            c.colour %= COLOURS;
            let base = Some(clean(&c.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| tr!("Composition"));
            let mut name = base.clone();
            let mut n = 2;
            while names.iter().any(|other| same(other, &name)) {
                name = format!("{base} {n}");
                n += 1;
            }
            names.push(name.clone());
            c.name = name;
            c.steps.truncate(MOST_STEPS);
            for step in &mut c.steps {
                if let Task::Wait { ms } = step {
                    *ms = (*ms).min(MAX_WAIT_MS);
                }
            }
        }
        self.list.truncate(MOST);
        self.next_id = highest;
        self.version = self.version.max(VERSION);
    }

    pub fn get(&self, id: u32) -> Option<&Composition> {
        self.list.iter().find(|c| c.id == id)
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Composition> {
        self.list.iter_mut().find(|c| c.id == id)
    }

    pub fn find(&self, reference: &Reference) -> Option<&Composition> {
        match reference {
            Reference::Id(id) => self.get(*id),
            Reference::Name(name) => self.list.iter().find(|c| same(&c.name, name)),
        }
    }

    pub fn position(&self, id: u32) -> Option<usize> {
        self.list.iter().position(|c| c.id == id)
    }

    fn check_name(&self, name: &str, own: Option<u32>) -> Result<String, Fault> {
        let name = clean(name);
        if name.is_empty() {
            return Err(Fault::EmptyName);
        }
        if self.list.iter().any(|c| Some(c.id) != own && same(&c.name, &name)) {
            return Err(Fault::Taken(name));
        }
        Ok(name)
    }

    /// A name that no composition has yet, from `base`.
    pub fn free_name(&self, base: &str) -> String {
        let base = Some(clean(base)).filter(|n| !n.is_empty()).unwrap_or_else(|| tr!("Composition"));
        let mut name = base.clone();
        let mut n = 2;
        while self.list.iter().any(|c| same(&c.name, &name)) {
            name = format!("{base} {n}");
            n += 1;
        }
        name
    }

    /// Adds an empty composition and gives its number.
    pub fn add(&mut self, name: &str) -> Result<u32, Fault> {
        if self.list.len() >= MOST {
            return Err(Fault::TooMany);
        }
        let name = self.check_name(name, None)?;
        let id = self.next_id.max(1);
        self.next_id = id.saturating_add(1);
        let colour = u8::try_from(self.list.len()).unwrap_or(0) % COLOURS;
        self.list.push(Composition { id, name, colour, steps: Vec::new(), keep_going: false });
        Ok(id)
    }

    /// Adds a copy of `id` under a new name and gives its number.
    pub fn duplicate(&mut self, id: u32) -> Result<u32, Fault> {
        if self.list.len() >= MOST {
            return Err(Fault::TooMany);
        }
        let source = self.get(id).cloned().ok_or(Fault::Unknown)?;
        let name = self.free_name(&source.name);
        let new = self.next_id.max(1);
        self.next_id = new.saturating_add(1);
        self.list.push(Composition { id: new, name, ..source });
        Ok(new)
    }

    pub fn remove(&mut self, id: u32) -> Option<Composition> {
        let at = self.position(id)?;
        Some(self.list.remove(at))
    }

    pub fn rename(&mut self, id: u32, name: &str) -> Result<(), Fault> {
        let name = self.check_name(name, Some(id))?;
        self.get_mut(id).ok_or(Fault::Unknown)?.name = name;
        Ok(())
    }

    pub fn set_colour(&mut self, id: u32, colour: u8) -> Result<(), Fault> {
        self.get_mut(id).ok_or(Fault::Unknown)?.colour = colour % COLOURS;
        Ok(())
    }

    pub fn set_keep_going(&mut self, id: u32, on: bool) -> Result<(), Fault> {
        self.get_mut(id).ok_or(Fault::Unknown)?.keep_going = on;
        Ok(())
    }

    /// Puts `task` at `at` (at the end when beyond it) and gives its place. False when the
    /// composition is full or gone.
    pub fn insert_step(&mut self, id: u32, at: usize, task: Task) -> Option<usize> {
        let c = self.get_mut(id).filter(|c| c.steps.len() < MOST_STEPS)?;
        let at = at.min(c.steps.len());
        c.steps.insert(at, task);
        Some(at)
    }

    pub fn replace_step(&mut self, id: u32, at: usize, task: Task) -> bool {
        match self.get_mut(id).and_then(|c| c.steps.get_mut(at)) {
            Some(step) => {
                *step = task;
                true
            }
            None => false,
        }
    }

    pub fn remove_step(&mut self, id: u32, at: usize) -> Option<Task> {
        let c = self.get_mut(id).filter(|c| at < c.steps.len())?;
        Some(c.steps.remove(at))
    }

    /// Moves a step by `by` places; the place it has now, or `None` when it did not move.
    pub fn move_step(&mut self, id: u32, at: usize, by: i32) -> Option<usize> {
        let c = self.get_mut(id).filter(|c| at < c.steps.len())?;
        let last = i64::try_from(c.steps.len() - 1).unwrap_or(0);
        let to = (i64::try_from(at).unwrap_or(0) + i64::from(by)).clamp(0, last);
        let to = usize::try_from(to).unwrap_or(at);
        if to == at {
            return None;
        }
        let step = c.steps.remove(at);
        c.steps.insert(to, step);
        Some(to)
    }

    /// Moves the composition `id` by `by` places in the list.
    pub fn move_composition(&mut self, id: u32, by: i32) -> bool {
        let Some(at) = self.position(id) else { return false };
        let last = i64::try_from(self.list.len() - 1).unwrap_or(0);
        let to = (i64::try_from(at).unwrap_or(0) + i64::from(by)).clamp(0, last);
        let to = usize::try_from(to).unwrap_or(at);
        if to == at {
            return false;
        }
        let c = self.list.remove(at);
        self.list.insert(to, c);
        true
    }
}

/// The compositions in their file. Without a folder they are kept in memory only.
#[derive(Debug)]
pub struct Store {
    all: Compositions,
    file: Option<PathBuf>,
    damaged: bool,
    /// The file was written by a newer version, which keeps more than this one reads.
    newer: bool,
}

impl Store {
    pub fn memory(all: Compositions) -> Store {
        Store { all, file: None, damaged: false, newer: false }
    }

    /// The compositions kept in `dir`. A missing file is none; a file that cannot be read is left
    /// alone and nothing is written over it.
    pub fn in_folder(dir: &Path) -> Store {
        let file = dir.join(FILE);
        let (all, damaged) = match fs::read_to_string(&file) {
            Ok(text) => match Compositions::from_text(&text) {
                Ok(all) => (all, false),
                Err(_) => (Compositions::default(), true),
            },
            Err(e) => (Compositions::default(), !portable::is_missing(&e)),
        };
        let newer = all.version > VERSION;
        Store { all, file: Some(file), damaged, newer }
    }

    pub fn all(&self) -> &Compositions {
        &self.all
    }

    pub fn damaged(&self) -> bool {
        self.damaged
    }

    pub fn newer(&self) -> bool {
        self.newer
    }

    fn keep(&self) -> io::Result<()> {
        let Some(file) = &self.file else { return Ok(()) };
        if self.newer {
            return Err(io::Error::other(tr!(
                "{file} was saved by a newer version of OpenStentor, so it was left alone",
                file = file.display()
            )));
        }
        if self.damaged {
            return Err(io::Error::other(tr!(
                "{file} cannot be read, so it was left alone",
                file = file.display()
            )));
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = self.all.to_text().map_err(io::Error::other)?;
        let partial = file.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, file)
    }

    /// Applies `change` and keeps the result. The error says why it could not be kept; the change
    /// stays for this session.
    pub fn edit<R>(&mut self, change: impl FnOnce(&mut Compositions) -> R) -> (R, Option<String>) {
        let result = change(&mut self.all);
        let problem = self.keep().err().map(|e| e.to_string());
        (result, problem)
    }
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(|| {
    Mutex::new(if paths::is_demo() {
        Store::memory(Compositions::default())
    } else {
        Store::in_folder(&paths::data_dir())
    })
});

/// Runs `f` on the compositions of this program. Never call this from inside `f`.
pub fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let mut store = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    f(&mut store)
}

/// A copy of the compositions, to read without holding them.
pub fn snapshot() -> Compositions {
    with(|s| s.all().clone())
}

/// The composition `reference` names, as it is now.
pub fn find(reference: &Reference) -> Option<Composition> {
    with(|s| s.all().find(reference).cloned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::types::Command;

    fn sample() -> Compositions {
        let mut all = Compositions::default();
        let id = all.add("Interview").expect("added");
        for task in [
            Task::Action { action: Action::ObsScene { scene: "Interview".into() } },
            Task::Wait { ms: 500 },
            Task::Action {
                action: Action::Api { command: Command::ChannelMute { channel: 2u32.into(), muted: false } },
            },
            Task::Confirm { message: "On air?".into() },
            Task::ObsVolume { input: "Music".into(), db: -20.0 },
            Task::ObsFade { scene: "Be right back".into() },
            Task::ObsCut,
            Task::ObsMedia { input: "Jingle".into() },
            Task::ObsStudio { on: true },
        ] {
            assert!(all.insert_step(id, usize::MAX, task).is_some());
        }
        all
    }

    #[test]
    fn the_file_round_trips() {
        let all = sample();
        let text = all.to_text().expect("text");
        assert_eq!(Compositions::from_text(&text).expect("read"), all);
    }

    #[test]
    fn a_file_without_optional_fields_is_read() {
        let all = Compositions::from_text(r#"{"version":1,"list":[{"id":4,"name":"Pause"}],"next_id":1}"#)
            .expect("read");
        assert_eq!(all.list[0].steps, Vec::<Task>::new());
        assert!(all.next_id > 4, "the next number is above the ones in use");
    }

    #[test]
    fn what_cannot_be_kept_is_put_right() {
        let text = r#"{"version":1,"next_id":1,"list":[
            {"id":1,"name":"  Pause  ","colour":30,"steps":[{"type":"wait","ms":99999999}]},
            {"id":1,"name":"pause"},
            {"id":0,"name":""}]}"#;
        let all = Compositions::from_text(text).expect("read");
        let ids: HashSet<u32> = all.list.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), 3);
        assert!(!ids.contains(&0));
        assert_eq!(all.list[0].name, "Pause");
        assert_eq!(all.list[0].colour, 30 % COLOURS);
        assert_eq!(all.list[0].steps, vec![Task::Wait { ms: MAX_WAIT_MS }]);
        assert_eq!(all.list[1].name, "pause 2");
        assert!(!all.list[2].name.is_empty());
    }

    #[test]
    fn names_are_unique_whatever_the_case() {
        let mut all = Compositions::default();
        let id = all.add("Interview").expect("added");
        assert_eq!(all.add(" interview "), Err(Fault::Taken("interview".into())));
        assert_eq!(all.add("   "), Err(Fault::EmptyName));
        assert_eq!(all.rename(id, "INTERVIEW"), Ok(()));
        let other = all.add("Pause").expect("added");
        assert_eq!(all.rename(other, "interview"), Err(Fault::Taken("interview".into())));
        assert_eq!(all.rename(99, "x"), Err(Fault::Unknown));
    }

    #[test]
    fn a_composition_is_found_by_number_or_by_name() {
        let all = sample();
        let id = all.list[0].id;
        assert_eq!(all.find(&Reference::Id(id)).map(|c| c.id), Some(id));
        assert_eq!(all.find(&Reference::Name("INTERVIEW".into())).map(|c| c.id), Some(id));
        assert!(all.find(&Reference::Name("nothing".into())).is_none());
    }

    #[test]
    fn numbers_are_never_given_twice() {
        let mut all = Compositions::default();
        let a = all.add("A").expect("added");
        all.remove(a);
        let b = all.add("B").expect("added");
        assert_ne!(a, b);
    }

    #[test]
    fn steps_move_and_stop_at_the_ends() {
        let mut all = Compositions::default();
        let id = all.add("A").expect("added");
        for ms in [1, 2, 3] {
            all.insert_step(id, usize::MAX, Task::Wait { ms });
        }
        assert_eq!(all.move_step(id, 0, 1), Some(1));
        assert_eq!(all.move_step(id, 2, 5), None);
        assert_eq!(all.move_step(id, 2, -5), Some(0));
        let order: Vec<u32> = all
            .get(id)
            .expect("there")
            .steps
            .iter()
            .map(|t| match t {
                Task::Wait { ms } => *ms,
                _ => 0,
            })
            .collect();
        assert_eq!(order, vec![3, 2, 1]);
        assert!(all.remove_step(id, 9).is_none());
        assert_eq!(all.remove_step(id, 0), Some(Task::Wait { ms: 3 }));
    }

    #[test]
    fn a_duplicate_has_its_own_name_and_number() {
        let mut all = sample();
        let id = all.list[0].id;
        let copy = all.duplicate(id).expect("copied");
        assert_ne!(copy, id);
        assert_eq!(all.get(copy).map(|c| c.name.as_str()), Some("Interview 2"));
        assert_eq!(all.get(copy).map(|c| c.steps.clone()), all.get(id).map(|c| c.steps.clone()));
    }

    #[test]
    fn a_damaged_file_is_left_alone() {
        let dir = std::env::temp_dir().join(format!("compositions-test-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("folder");
        fs::write(dir.join(FILE), "not json").expect("written");
        let mut store = Store::in_folder(&dir);
        assert!(store.damaged());
        let (_, problem) = store.edit(|all| all.add("A"));
        assert!(problem.is_some());
        assert_eq!(fs::read_to_string(dir.join(FILE)).expect("read"), "not json");
        let _ = fs::remove_file(dir.join(FILE));
        let _ = fs::remove_dir(&dir);
    }

    #[test]
    fn a_file_kept_is_read_back() {
        let dir = std::env::temp_dir().join(format!("compositions-keep-{}", std::process::id()));
        let mut store = Store::in_folder(&dir);
        let (id, problem) = store.edit(|all| all.add("Pause"));
        assert!(problem.is_none());
        let again = Store::in_folder(&dir);
        assert_eq!(again.all().get(id.expect("added")).map(|c| c.name.as_str()), Some("Pause"));
        let _ = fs::remove_file(dir.join(FILE));
        let _ = fs::remove_dir(&dir);
    }
}
