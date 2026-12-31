//! Mixes kept as presets, to bring a mix back to a known state or to start another one from it.
//! They live in `software-mix-presets.json` next to the mixes of the console and are never sent to it.

use std::fs;
use std::io;
use std::path::Path;

use super::model::{Mix, clean_name};
use super::store;

pub const FILE: &str = "software-mix-presets.json";
/// Most presets kept.
pub const MOST: usize = 32;

/// The presets kept in `dir`, oldest first; a file that cannot be read gives none.
pub fn load(dir: &Path) -> Vec<Mix> {
    fs::read_to_string(dir.join(FILE)).map(|text| store::from_json(&text)).unwrap_or_default()
}

/// Keeps `mix` as a preset called `name`, replacing the one with that name.
pub fn save(dir: &Path, name: &str, mix: &Mix) -> Result<(), String> {
    let name = clean_name(name);
    if name.is_empty() {
        return Err(openstentor_i18n::tr!("The preset needs a name"));
    }
    let mut all = load(dir);
    let preset = Mix { name: name.clone(), ..mix.clone() };
    match all.iter().position(|m| m.name == name) {
        Some(at) => all[at] = preset,
        None if all.len() >= MOST => {
            return Err(openstentor_i18n::tr!("There are already {n} presets", n = MOST));
        }
        None => all.push(preset),
    }
    write(dir, &all).map_err(|e| e.to_string())
}

fn write(dir: &Path, all: &[Mix]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let file = dir.join(FILE);
    let temp = dir.join(format!("{FILE}.part"));
    fs::write(&temp, store::to_json(all))?;
    fs::rename(&temp, &file)
}

/// Puts the settings of `preset` into `mix`, channel by channel: the name, the id, the offer and
/// whether it is stereo stay as they are.
pub fn apply(preset: &Mix, mix: &mut Mix) {
    mix.master_db = preset.master_db;
    mix.delay_ms = preset.delay_ms;
    mix.limiter = preset.limiter;
    mix.chain = preset.chain;
    for strip in &mut mix.strips {
        if let Some(saved) = preset.strips.iter().find(|s| s.source == strip.source) {
            *strip = saved.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meters::Source;

    fn mix() -> Mix {
        let mut m = Mix::new(7, "Radio", &[Source::Fader(1), Source::Fader(2)]);
        m.strips[0].level_db = -6.0;
        m.strips[1].mute = true;
        m.master_db = -2.0;
        m.delay_ms = 80;
        m
    }

    #[test]
    fn a_preset_is_kept_by_name_and_replaced_when_saved_again() {
        let dir = tempfile::tempdir().expect("dir");
        assert!(load(dir.path()).is_empty());
        save(dir.path(), " Calm ", &mix()).expect("save");
        let mut louder = mix();
        louder.master_db = 3.0;
        save(dir.path(), "Calm", &louder).expect("save again");
        save(dir.path(), "Live", &mix()).expect("save");
        let all = load(dir.path());
        assert_eq!(all.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Calm", "Live"]);
        assert_eq!(all[0].master_db, 3.0);
        assert!(save(dir.path(), "  ", &mix()).is_err());
    }

    #[test]
    fn loading_a_preset_changes_the_levels_but_not_the_name_or_the_channels() {
        let preset = mix();
        let mut target = Mix::new(2, "Stage", &[Source::Fader(2), Source::Fader(3)]);
        apply(&preset, &mut target);
        assert_eq!(target.name, "Stage");
        assert_eq!(target.id, 2);
        assert!(target.strips[0].mute);
        assert_eq!(target.strips[1].level_db, 0.0);
        assert_eq!((target.master_db, target.delay_ms), (-2.0, 80));
    }
}
