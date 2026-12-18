//! The mixes of one console, in `software-mixes.json` of its settings folder. Nothing here
//! reaches the console.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use super::model::{Fx, MOST_MIXES, Mix, Strip, clean_name};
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
    master_db: f32,
    delay_ms: u16,
    strips: Vec<Channel>,
}

impl Default for Entry {
    fn default() -> Entry {
        Entry {
            id: 0,
            name: String::new(),
            stereo: true,
            limiter: true,
            offer: false,
            master_db: 0.0,
            delay_ms: 0,
            strips: Vec::new(),
        }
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
    trim_db: f32,
    hpf: bool,
    low_db: f32,
    mid_db: f32,
    high_db: f32,
    comp: bool,
}

impl Default for Channel {
    fn default() -> Channel {
        Channel {
            source: String::new(),
            in_mix: true,
            mute: false,
            level_db: 0.0,
            pan: 0.0,
            trim_db: 0.0,
            hpf: false,
            low_db: 0.0,
            mid_db: 0.0,
            high_db: 0.0,
            comp: false,
        }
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
                    master_db: m.master_db,
                    delay_ms: m.delay_ms,
                    strips: m
                        .strips
                        .iter()
                        .map(|s| Channel {
                            source: source_slug(s.source),
                            in_mix: s.in_mix,
                            mute: s.mute,
                            level_db: s.level_db,
                            pan: s.pan,
                            trim_db: s.trim_db,
                            hpf: s.fx.hpf,
                            low_db: s.fx.low_db,
                            mid_db: s.fx.mid_db,
                            high_db: s.fx.high_db,
                            comp: s.fx.comp,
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
                if name.is_empty() || entry.id == 0 || entry.id > MOST_MIX_ID || seen.contains(&entry.id) {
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
                        Strip {
                            source,
                            in_mix: c.in_mix,
                            mute: c.mute,
                            level_db: c.level_db,
                            pan: c.pan,
                            trim_db: c.trim_db,
                            fx: Fx {
                                hpf: c.hpf,
                                low_db: c.low_db,
                                mid_db: c.mid_db,
                                high_db: c.high_db,
                                comp: c.comp,
                            },
                        }
                        .clamped(),
                    );
                }
                Some(
                    Mix {
                        id: entry.id,
                        name,
                        stereo: entry.stereo,
                        limiter: entry.limiter,
                        offer: entry.offer,
                        master_db: entry.master_db,
                        delay_ms: entry.delay_ms,
                        strips,
                    }
                    .clamped(),
                )
            })
            .take(MOST_MIXES)
            .collect()
    }
}

/// The mixes as the text of a file; their numbers are made again.
pub(super) fn to_json(mixes: &[Mix]) -> String {
    let numbered: Vec<Mix> =
        mixes.iter().enumerate().map(|(i, m)| Mix { id: i as u16 + 1, ..m.clone() }).collect();
    serde_json::to_string_pretty(&Saved::of(&numbered)).unwrap_or_default()
}

/// The mixes of a text written by [`to_json`]; a text that is not one gives none.
pub(super) fn from_json(text: &str) -> Vec<Mix> {
    serde_json::from_str::<Saved>(text).map(Saved::mixes).unwrap_or_default()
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
        m.master_db = -3.0;
        m.delay_ms = 120;
        m.strips[1].trim_db = 4.5;
        m.strips[1].fx = Fx { hpf: true, low_db: 2.0, mid_db: -1.5, high_db: 3.0, comp: true };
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
