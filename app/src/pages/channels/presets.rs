//! The user's own voice presets: one small JSON file each in the data folder.

use openstentor_i18n::tr;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use openstentor_device::channel_state::Values;
use openstentor_device::processing::{self, Kind, ParamValue};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

pub const FORMAT: &str = "openstentor-voice-preset";
/// Format of the presets saved under the former name of the application, still read.
const FORMER_FORMAT: &str = "opencaster-voice-preset";
pub const VERSION: u32 = 1;
pub const EXTENSION: &str = "json";
/// Name of the folder inside the data folder.
pub const FOLDER: &str = "presets";

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// Not a preset of this application, or from a newer version.
    Format(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Format(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct File {
    pub format: String,
    pub version: u32,
    pub name: String,
    /// Raw values by property name: numbers for positions, booleans for switches.
    pub values: BTreeMap<String, Json>,
}

/// A preset found in the folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub values: usize,
}

pub fn dir() -> PathBuf {
    crate::paths::data_dir().join(FOLDER)
}

/// The file of `values` under `name`. Properties that are not processing ones are left out.
pub fn to_file(name: &str, values: &Values) -> File {
    let values = values
        .iter()
        .filter(|(n, _)| n != openstentor_device::channel_state::PRESET)
        .filter_map(|(name, value)| {
            let param = processing::param(name)?;
            let json = match (param.kind, value) {
                (Kind::Bool, v) => Json::Bool(v.as_bool()),
                (_, v) => serde_json::Number::from_f64(v.as_f64()).map(Json::Number)?,
            };
            Some((name.clone(), json))
        })
        .collect();
    File { format: FORMAT.into(), version: VERSION, name: name.trim().into(), values }
}

/// The values of a file, for the properties this version knows. Switches and numbers of the
/// wrong type are ignored.
pub fn to_values(file: &File) -> Values {
    file.values
        .iter()
        .filter_map(|(name, json)| {
            let param = processing::param(name)?;
            let value = match (param.kind, json) {
                (Kind::Bool, Json::Bool(b)) => ParamValue::Bool(*b),
                (Kind::Float, Json::Number(n)) => ParamValue::Float(n.as_f64()?),
                (Kind::Int, Json::Number(n)) => ParamValue::Int(n.as_i64()?),
                _ => return None,
            };
            Some((name.clone(), param.coerce(value)))
        })
        .collect()
}

pub fn parse(text: &str) -> Result<File, Error> {
    let file: File = serde_json::from_str(text)
        .map_err(|e| Error::Format(tr!("not a voice preset: {error}", error = e)))?;
    if ![FORMAT, FORMER_FORMAT].contains(&file.format.as_str()) {
        return Err(Error::Format(tr!("this file is not a voice preset of OpenStentor").into()));
    }
    if file.version > VERSION {
        return Err(Error::Format(tr!("this preset was made by a newer version of OpenStentor").into()));
    }
    if file.name.trim().is_empty() {
        return Err(Error::Format(tr!("the preset has no name").into()));
    }
    if to_values(&file).is_empty() {
        return Err(Error::Format(tr!("the preset holds no setting this version knows").into()));
    }
    Ok(file)
}

pub fn read(path: &Path) -> Result<File, Error> {
    parse(&fs::read_to_string(path)?)
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "preset".into() } else { out }
}

fn write_file(path: &Path, file: &File) -> Result<(), Error> {
    let text = serde_json::to_string_pretty(file).map_err(|e| Error::Format(e.to_string()))?;
    let partial = path.with_extension("json.partial");
    fs::write(&partial, text)?;
    fs::rename(&partial, path)?;
    Ok(())
}

/// Every preset of the folder, by name.
pub fn list(folder: &Path) -> Vec<Entry> {
    let Ok(found) = fs::read_dir(folder) else { return Vec::new() };
    let mut entries: Vec<Entry> = found
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|path| {
            let file = read(&path).ok()?;
            Some(Entry { values: to_values(&file).len(), name: file.name, path })
        })
        .collect();
    entries.sort_by_key(|e| e.name.to_lowercase());
    entries
}

/// Saves `file` in `folder`. The same name replaces its file; another name never takes a file
/// that is not its own.
pub fn save(folder: &Path, file: &File) -> Result<PathBuf, Error> {
    fs::create_dir_all(folder)?;
    let base = slug(&file.name);
    for n in 1..1000 {
        let stem = if n == 1 { base.clone() } else { format!("{base}-{n}") };
        let path = folder.join(format!("{stem}.{EXTENSION}"));
        let ours = match read(&path) {
            Ok(existing) => existing.name == file.name,
            Err(_) => !path.exists(),
        };
        if ours {
            write_file(&path, file)?;
            return Ok(path);
        }
    }
    Err(Error::Format(tr!("too many presets share this name").into()))
}

/// Copies the preset at `source` into `folder` after checking it.
pub fn import(folder: &Path, source: &Path) -> Result<(PathBuf, String), Error> {
    let file = read(source)?;
    let path = save(folder, &file)?;
    Ok((path, file.name))
}

/// Copies the preset at `source` to `destination`, which keeps no more than a `.json` name.
pub fn export(source: &Path, destination: &Path) -> Result<(), Error> {
    let file = read(source)?;
    let destination = if destination.extension().is_some_and(|e| e == EXTENSION) {
        destination.to_path_buf()
    } else {
        destination.with_extension(EXTENSION)
    };
    write_file(&destination, &file)
}

/// Removes one preset file of `folder`: the path must be a file directly inside it.
pub fn delete(folder: &Path, path: &Path) -> Result<(), Error> {
    if path.parent() != Some(folder) || path.extension().is_none_or(|e| e != EXTENSION) {
        return Err(Error::Format(tr!("this file is not in the presets folder").into()));
    }
    fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        vec![
            ("eqLowGain".into(), ParamValue::Float(0.6)),
            ("hpfOn".into(), ParamValue::Bool(true)),
            ("channelCurrentFxPreset".into(), ParamValue::Int(1)),
            ("nonsense".into(), ParamValue::Float(1.0)),
        ]
    }

    #[test]
    fn a_file_keeps_processing_values_and_nothing_else() {
        let file = to_file("  Warm voice ", &values());
        assert_eq!(file.name, "Warm voice");
        assert_eq!(file.values.len(), 2);
        let back = to_values(&file);
        assert_eq!(back.len(), 2);
        assert!(back.contains(&("hpfOn".to_string(), ParamValue::Bool(true))));
    }

    #[test]
    fn save_list_import_export_and_delete() {
        let dir = tempfile::tempdir().expect("dir");
        let folder = dir.path().join("presets");
        let path = save(&folder, &to_file("Warm voice", &values())).expect("save");
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("warm-voice.json"));
        let again = save(&folder, &to_file("Warm voice", &values())).expect("save again");
        assert_eq!(again, path, "the same name replaces its file");
        let other = save(&folder, &to_file("Warm  Voice!", &values())).expect("other name");
        assert_eq!(other.file_name().and_then(|n| n.to_str()), Some("warm-voice-2.json"));
        let listed = list(&folder);
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|e| e.values == 2));

        let out = dir.path().join("shared");
        export(&path, &out).expect("export");
        let shared = dir.path().join("shared.json");
        let other_folder = dir.path().join("elsewhere");
        let (imported, name) = import(&other_folder, &shared).expect("import");
        assert_eq!(name, "Warm voice");
        assert!(imported.starts_with(&other_folder));

        delete(&folder, &path).expect("delete");
        assert_eq!(list(&folder).len(), 1);
        assert!(delete(&folder, dir.path()).is_err());
        assert!(delete(&folder, &shared).is_err(), "only files of the folder go");
    }

    #[test]
    fn a_file_that_is_not_a_preset_is_refused_with_a_reason() {
        for bad in [
            "not json",
            r#"{"format":"other","version":1,"name":"x","values":{}}"#,
            r#"{"format":"openstentor-voice-preset","version":99,"name":"x","values":{"hpfOn":true}}"#,
            r#"{"format":"openstentor-voice-preset","version":1,"name":" ","values":{"hpfOn":true}}"#,
            r#"{"format":"openstentor-voice-preset","version":1,"name":"x","values":{"unknown":1}}"#,
        ] {
            assert!(matches!(parse(bad), Err(Error::Format(_))), "{bad}");
        }
    }

    #[test]
    fn presets_saved_under_the_former_name_are_still_read() {
        let mut file = to_file("Voice", &vec![("hpfOn".into(), ParamValue::Bool(true))]);
        file.format = FORMER_FORMAT.into();
        assert_eq!(parse(&serde_json::to_string(&file).expect("text")).expect("preset").name, "Voice");
    }

    #[test]
    fn values_of_the_wrong_type_are_ignored() {
        let text = r#"{"format":"openstentor-voice-preset","version":1,"name":"x","values":{"hpfOn":3,"eqLowGain":true,"eqMidGain":0.4}}"#;
        let file = parse(text).expect("file");
        let values = to_values(&file);
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].0, "eqMidGain");
    }

    #[test]
    fn out_of_range_numbers_are_clamped() {
        let text = r#"{"format":"openstentor-voice-preset","version":1,"name":"x","values":{"eqMidGain":7}}"#;
        let values = to_values(&parse(text).expect("file"));
        assert_eq!(values[0].1, ParamValue::Float(1.0));
    }
}
