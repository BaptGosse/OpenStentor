//! The descriptive part shared by every OpenStentor file (`.osshow`, `.osboard`): what the file
//! is, who wrote it, a name, notes and tags, and the files it contains.
//!
//! In a zip container it is `manifest.json`; in a plain show file the same keys sit at the top
//! of the JSON document. Format-specific keys go to [`Manifest::extra`].

use serde_json::{Map, Value as Json, json};

/// Version of OpenStentor that writes the file.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// One file stored in the container next to the manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestFile {
    pub path: String,
    /// What the file is for (`sound`, `state`…), free text defined by the format.
    pub role: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub format: String,
    pub version: u64,
    pub name: String,
    pub notes: String,
    pub tags: Vec<String>,
    pub app_version: Option<String>,
    /// RFC 3339 timestamp of the export.
    pub created: Option<String>,
    pub files: Vec<ManifestFile>,
    pub extra: Map<String, Json>,
}

const KEYS: &[&str] =
    &["format", "version", "show", "name", "notes", "tags", "appVersion", "exported", "files"];

impl Manifest {
    pub fn new(format: &str, version: u64, name: &str) -> Manifest {
        Manifest {
            format: format.to_string(),
            version,
            name: name.to_string(),
            notes: String::new(),
            tags: Vec::new(),
            app_version: Some(APP_VERSION.to_string()),
            created: None,
            files: Vec::new(),
            extra: Map::new(),
        }
    }

    pub fn to_json(&self) -> Json {
        let mut out = Map::new();
        out.insert("format".into(), json!(self.format));
        out.insert("version".into(), json!(self.version));
        out.insert("name".into(), json!(self.name));
        out.insert("notes".into(), json!(self.notes));
        out.insert("tags".into(), json!(self.tags));
        out.insert("appVersion".into(), json!(self.app_version));
        out.insert("exported".into(), json!(self.created));
        if !self.files.is_empty() {
            let files: Vec<Json> = self
                .files
                .iter()
                .map(|f| json!({ "path": f.path, "role": f.role, "size": f.size }))
                .collect();
            out.insert("files".into(), Json::Array(files));
        }
        for (k, v) in &self.extra {
            out.entry(k.clone()).or_insert_with(|| v.clone());
        }
        Json::Object(out)
    }

    /// Reads the common keys; every other key is kept in `extra`. `name` also accepts the
    /// `show` key of version 1 show files.
    pub fn from_json(v: &Json) -> Result<Manifest, String> {
        let object = v.as_object().ok_or("the manifest is not a JSON object")?;
        let text = |k: &str| object.get(k).and_then(Json::as_str).map(str::to_string);
        let format = text("format").ok_or("the manifest has no format")?;
        let version = object.get("version").and_then(Json::as_u64).ok_or("the manifest has no version")?;
        let tags = object
            .get("tags")
            .and_then(Json::as_array)
            .map(|a| a.iter().filter_map(Json::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        let files = object
            .get("files")
            .and_then(Json::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|f| {
                        Some(ManifestFile {
                            path: f.get("path")?.as_str()?.to_string(),
                            role: f.get("role").and_then(Json::as_str).unwrap_or_default().to_string(),
                            size: f.get("size").and_then(Json::as_u64).unwrap_or(0),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let extra = object
            .iter()
            .filter(|(k, _)| !KEYS.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        Ok(Manifest {
            format,
            version,
            name: text("name").or_else(|| text("show")).unwrap_or_default(),
            notes: text("notes").unwrap_or_default(),
            tags,
            app_version: text("appVersion"),
            created: text("exported"),
            files,
            extra,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_round_trips_with_its_extra_keys() {
        let mut m = Manifest::new("openstentor-board", 1, "Sound board");
        m.notes = "for the podcast".into();
        m.tags = vec!["podcast".into(), "intro".into()];
        m.created = Some("2026-12-16T10:00:00Z".into());
        m.files.push(ManifestFile { path: "sounds/1.wav".into(), role: "sound".into(), size: 12 });
        m.extra.insert("pads".into(), json!(8));
        let again = Manifest::from_json(&m.to_json()).expect("parse");
        assert_eq!(again, m);
    }

    #[test]
    fn version_one_show_keys_are_understood() {
        let v = json!({ "format": "openstentor-show", "version": 1, "show": "Old", "device": "x" });
        let m = Manifest::from_json(&v).expect("parse");
        assert_eq!((m.name.as_str(), m.notes.as_str(), m.tags.len()), ("Old", "", 0));
        assert_eq!(m.extra.get("device"), Some(&json!("x")));
        assert!(Manifest::from_json(&json!([1])).is_err());
        assert!(Manifest::from_json(&json!({ "version": 1 })).is_err());
    }
}
