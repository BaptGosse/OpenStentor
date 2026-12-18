//! The mixes of one console, in `software-mixes.json` of its settings folder. Nothing here
//! reaches the console.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use super::model::{MOST_MIXES, Mix, Strip, clean_name};
use crate::lan::bus::{MOST_MIX_ID, source_from_slug, source_slug};
use crate::portable;

pub const FILE: &str = "software-mixes.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    mixes: Vec<Entry>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct Entry {
    id: u16,
    name: String,
    stereo: bool,
    limiter: bool,
    offer: bool,
    strips: Vec<Channel>,
}

impl Default for Entry {
    fn default() -> Entry {
        Entry { id: 0, name: String::new(), stereo: true, limiter: true, offer: false, strips: Vec::new() }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct Channel {
    source: String,
    in_mix: bool,
    mute: bool,
    level_db: f32,
    pan: f32,
}

impl Default for Channel {
    fn default() -> Channel {
        Channel { source: String::new(), in_mix: true, mute: false, level_db: 0.0, pan: 0.0 }
    }
}

impl Saved {
    fn of(mixes: &[Mix]) -> Saved {
        Saved {
            mixes: mixes
                .iter()
                .map(|m| Entry {
                    id: m.id,
                    name: m.name.clone(),
                    stereo: m.stereo,
                    limiter: m.limiter,
                    offer: m.offer,
                    strips: m
                        .strips
                        .iter()
                        .map(|s| Channel {
                            source: source_slug(s.source),
                            in_mix: s.in_mix,
                            mute: s.mute,
                            level_db: s.level_db,
                            pan: s.pan,
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    fn mixes(self) -> Vec<Mix> {
        let mut seen: Vec<u16> = Vec::new();
        self.mixes
            .into_iter()
            .filter_map(|entry| {
                let name = clean_name(&entry.name);
                if name.is_empty()
                    || entry.id == 0
                    || entry.id > MOST_MIX_ID
                    || seen.contains(&entry.id)
                {
                    return None;
                }
                seen.push(entry.id);
                let mut strips: Vec<Strip> = Vec::new();
                for c in entry.strips {
                    let Some(source) = source_from_slug(&c.source) else { continue };
                    if strips.iter().any(|s| s.source == source) {
                        continue;
                    }
                    strips.push(
                        Strip { source, in_mix: c.in_mix, mute: c.mute, level_db: c.level_db, pan: c.pan }
                            .clamped(),
                    );
                }
                Some(Mix {
                    id: entry.id,
                    name,
                    stereo: entry.stereo,
                    limiter: entry.limiter,
                    offer: entry.offer,
                    strips,
                })
            })
            .take(MOST_MIXES)
            .collect()
    }
}

/// The file of the mixes of one console. Without a folder they are kept in memory only.
#[derive(Debug, Default)]
pub struct Store {
    file: Option<PathBuf>,
    damaged: bool,
}

impl Store {
    pub fn memory() -> Store {
        Store::default()
    }

    /// The mixes kept in `dir`. A file that cannot be read is left alone and nothing is written
    /// over it.
    pub fn in_folder(dir: &Path) -> (Store, Vec<Mix>) {
        let file = dir.join(FILE);
        let (list, damaged) = match fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<Saved>(&text) {
                Ok(saved) => (saved.mixes(), false),
                Err(_) => (Vec::new(), true),
            },
            Err(e) => (Vec::new(), !portable::is_missing(&e)),
        };
        (Store { file: Some(file), damaged }, list)
    }

    pub fn keep(&self, mixes: &[Mix]) -> io::Result<()> {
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
        let text = serde_json::to_string_pretty(&Saved::of(mixes)).map_err(io::Error::other)?;
        let partial = file.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meters::Source;

    fn mix(id: u16, name: &str) -> Mix {
        let mut m = Mix::new(
            id,
            name,
            &[Source::MainMix, Source::Fader(1), Source::Combo(2), Source::VirtualFader(3)],
        );
        m.stereo = false;
        m.offer = true;
        m.strips[1].level_db = -7.5;
        m.strips[1].pan = -0.25;
        m.strips[2].mute = true;
        m.strips[3].in_mix = false;
        m
    }

    #[test]
    fn mixes_survive_a_restart_with_every_setting() {
        let dir = tempfile::tempdir().expect("dir");
        let (store, none) = Store::in_folder(dir.path());
        assert!(none.is_empty());
        let list = vec![mix(1, "Radio mix"), mix(4, "Intercom")];
        store.keep(&list).expect("kept");
        let (_, again) = Store::in_folder(dir.path());
        assert_eq!(again, list);
    }

    #[test]
    fn each_console_has_its_own_file() {
        let (one, two) = (tempfile::tempdir().expect("dir"), tempfile::tempdir().expect("dir"));
        let (store, _) = Store::in_folder(one.path());
        store.keep(&[mix(1, "A")]).expect("kept");
        assert!(Store::in_folder(two.path()).1.is_empty());
    }

    #[test]
    fn a_damaged_file_is_never_replaced() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(dir.path().join(FILE), "{ not json").expect("write");
        let (store, list) = Store::in_folder(dir.path());
        assert!(list.is_empty());
        assert!(store.keep(&[mix(1, "A")]).is_err());
        assert_eq!(fs::read_to_string(dir.path().join(FILE)).expect("read"), "{ not json");
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_not_taken_for_an_empty_one() {
        let dir = tempfile::tempdir().expect("dir");
        fs::create_dir(dir.path().join(FILE)).expect("something in the way");
        let (store, _) = Store::in_folder(dir.path());
        assert!(store.keep(&[mix(1, "A")]).is_err());
    }

    #[test]
    fn a_file_written_by_hand_is_brought_back_into_range() {
        let dir = tempfile::tempdir().expect("dir");
        fs::write(
            dir.path().join(FILE),
            r#"{ "mixes": [
                { "id": 2, "name": "  X ", "strips": [
                    { "source": "fader-1", "level_db": 99.0, "pan": 7.0 },
                    { "source": "fader-1" },
                    { "source": "nonsense" } ] },
                { "id": 2, "name": "Same id" },
                { "id": 3, "name": "   " },
                { "id": 0, "name": "Zero" },
                { "id": 4096, "name": "Too high" },
                { "id": 65535, "name": "Far too high" } ] }"#,
        )
        .expect("write");
        let (_, list) = Store::in_folder(dir.path());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "X");
        assert!(list[0].stereo && list[0].limiter);
        assert_eq!(list[0].strips.len(), 1);
        assert_eq!((list[0].strips[0].level_db, list[0].strips[0].pan), (10.0, 1.0));
    }
}
