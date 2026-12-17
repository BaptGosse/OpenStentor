//! Show snapshots: the full console state saved to a portable file.
//!
//! Credentials stored by the console (Wi-Fi key, SIP account…) and identifying data (serial
//! number, nearby networks) are blanked by default.
//!
//! Two containers hold the same show. A plain JSON file (`.json`) keeps the state as base64 and
//! stays readable by any tool. A zip file (`.osshow`) holds `manifest.json`, `state.bin` and,
//! optionally, the pad sounds. Version 1 files (plain JSON without notes, tags or sounds) are
//! read forever; version 2 is what is written.

pub mod archive;
pub mod manifest;

use openstentor_i18n::tr;
use std::fs::{self, File};
use std::io::{self, Cursor, Read, Seek, Write};
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use openstentor_protocol::value::Reader;
use openstentor_protocol::{Node, Value};
use serde_json::{Map, Value as Json, json};

use self::archive::{ArchiveReader, ArchiveWriter, MAX_DOCUMENT, MAX_SOUND, MAX_SOUNDS};
use self::manifest::{APP_VERSION, Manifest, ManifestFile};

pub const FORMAT: &str = "openstentor-show";
/// Format of the shows saved under the former name of the application, still read.
pub const FORMER_FORMAT: &str = "opencaster-show";
/// Version written.
pub const VERSION: u64 = 2;
/// Oldest version still read.
pub const MIN_VERSION: u64 = 1;
/// Extension of the zip container.
pub const ARCHIVE_EXTENSION: &str = "osshow";
/// Extension of the zip container under the former name of the application, still read.
pub const FORMER_ARCHIVE_EXTENSION: &str = "ocshow";
/// Extension of the plain JSON container.
pub const JSON_EXTENSION: &str = "json";

const MANIFEST_ENTRY: &str = "manifest.json";
const STATE_ENTRY: &str = "state.bin";
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
const MAX_JSON_FILE: u64 = 128 * 1024 * 1024;
const TOO_LARGE: &str = "the file is too large to be a show";

/// Whether the name of a file is the one of a zip container.
pub fn is_archive_name(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == ARCHIVE_EXTENSION || e == FORMER_ARCHIVE_EXTENSION)
}

const SENSITIVE_WORDS: &[&str] = &[
    "password",
    "psk",
    "secret",
    "token",
    "ssid",
    "wifiscan",
    "address",
    "gateway",
    "dns",
    "domain",
    "server",
    "username",
    "serial",
    "wirelesssn",
    "paircode",
    "rodecode",
    "usercode",
    "verificationurl",
    "details",
    "radioid",
    "sipslotcalluuid",
    "sipunitname",
    "devicesn",
    "btpaired",
    "btscan",
    "cellapn",
    "icecastmountpoint",
];

/// True for properties that may hold credentials or identifying data (network, Bluetooth, SIP,
/// streaming, proxy and account settings, serial numbers of the console and of the wireless
/// transmitters, phones that were paired or seen). They are left out of a show unless the user asks,
/// and a restore never writes them.
pub fn is_sensitive(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SENSITIVE_WORDS.iter().any(|w| lower.contains(w))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExportOptions {
    pub include_sensitive: bool,
}

/// A pad sound stored in the show, with where it lived on the console.
#[derive(Clone, PartialEq, Eq)]
pub struct PadSound {
    pub pad_index: i32,
    /// File name as sent to the console (`jingle.wav`).
    pub file_name: String,
    /// `padFilePath` of the pad when the show was saved.
    pub console_path: String,
    pub data: Vec<u8>,
}

impl std::fmt::Debug for PadSound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PadSound")
            .field("pad_index", &self.pad_index)
            .field("file_name", &self.file_name)
            .field("bytes", &self.data.len())
            .finish()
    }
}

/// Counts shown in the library without loading the state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Channels that play a source.
    pub channels: usize,
    /// Pads that are not empty.
    pub pads: usize,
    pub sound_pads: usize,
}

impl Summary {
    pub fn of(tree: &Node) -> Summary {
        let channels = tree
            .children_named("CHANNEL")
            .filter(|(_, c)| c.prop("channelInputSource").and_then(Value::as_i64).is_some_and(|s| s >= 0))
            .count();
        let pads = crate::pads::pads(tree);
        Summary {
            channels,
            pads: pads.iter().filter(|p| p.kind != crate::pads::PadType::Empty).count(),
            sound_pads: pads.iter().filter(|p| p.kind == crate::pads::PadType::Sound).count(),
        }
    }

    fn to_json(self) -> Json {
        json!({ "channels": self.channels, "pads": self.pads, "soundPads": self.sound_pads })
    }

    fn from_json(v: &Json) -> Option<Summary> {
        let count = |k: &str| v.get(k).and_then(Json::as_u64).map(|n| n as usize);
        Some(Summary { channels: count("channels")?, pads: count("pads")?, sound_pads: count("soundPads")? })
    }
}

/// Everything about a show except its state; read from a file without decoding the state.
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub version: u64,
    pub name: String,
    pub uuid: Option<String>,
    pub device: String,
    pub firmware: Option<String>,
    pub exported_at: Option<String>,
    pub app_version: Option<String>,
    pub notes: String,
    pub tags: Vec<String>,
    pub redacted: Vec<String>,
    /// Pad indexes and sizes of the sounds embedded in the file.
    pub sounds: Vec<(i32, u64)>,
    /// None for version 1 files, which carry no summary.
    pub summary: Option<Summary>,
    pub archive: bool,
}

impl Header {
    pub fn to_json(&self) -> Json {
        json!({
            "version": self.version, "name": self.name, "uuid": self.uuid, "device": self.device,
            "firmware": self.firmware, "exported": self.exported_at, "appVersion": self.app_version,
            "notes": self.notes, "tags": self.tags, "redacted": self.redacted,
            "sounds": self.sounds.iter().map(|(p, s)| json!([p, s])).collect::<Vec<_>>(),
            "summary": self.summary.map(Summary::to_json), "archive": self.archive,
        })
    }

    pub fn from_json(v: &Json) -> Option<Header> {
        let text = |k: &str| v.get(k).and_then(Json::as_str).map(str::to_string);
        let strings = |k: &str| -> Vec<String> {
            v.get(k)
                .and_then(Json::as_array)
                .map(|a| a.iter().filter_map(Json::as_str).map(str::to_string).collect())
                .unwrap_or_default()
        };
        Some(Header {
            version: v.get("version")?.as_u64()?,
            name: text("name")?,
            uuid: text("uuid"),
            device: text("device").unwrap_or_default(),
            firmware: text("firmware"),
            exported_at: text("exported"),
            app_version: text("appVersion"),
            notes: text("notes").unwrap_or_default(),
            tags: strings("tags"),
            redacted: strings("redacted"),
            sounds: v
                .get("sounds")
                .and_then(Json::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|s| Some((i32::try_from(s.get(0)?.as_i64()?).ok()?, s.get(1)?.as_u64()?)))
                        .collect()
                })
                .unwrap_or_default(),
            summary: v.get("summary").and_then(Summary::from_json),
            archive: v.get("archive").and_then(Json::as_bool).unwrap_or(false),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Show {
    pub device: String,
    pub firmware: Option<String>,
    pub name: String,
    pub uuid: Option<String>,
    /// RFC 3339 timestamp of the export.
    pub exported_at: Option<String>,
    pub redacted: Vec<String>,
    pub tree: Node,
    pub notes: String,
    pub tags: Vec<String>,
    /// Version of OpenStentor that wrote the file; `None` for version 1 files.
    pub app_version: Option<String>,
    /// Pad sounds stored with the show; they force the zip container.
    pub sounds: Vec<PadSound>,
}

fn redact(node: &mut Node, out: &mut Vec<String>) {
    for (k, v) in node.props.iter_mut() {
        if is_sensitive(k)
            && let Value::String(s) = v
            && !s.is_empty()
        {
            s.clear();
            let entry = format!("{}.{k}", node.name);
            if !out.contains(&entry) {
                out.push(entry);
            }
        }
    }
    for c in node.children.iter_mut() {
        redact(c, out);
    }
}

fn strings(v: &Json, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Json::as_array)
        .map(|a| a.iter().filter_map(Json::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

fn sound_entry_name(index: i32, file_name: &str) -> String {
    let clean: String = file_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let clean = clean.trim_start_matches('.');
    format!("sounds/pad-{index}-{}", if clean.is_empty() { "sound" } else { clean })
}

fn decode_state(bytes: &[u8]) -> Result<Node, String> {
    Node::read(&mut Reader::new(bytes)).map_err(|e| e.to_string())
}

fn check_version(v: &Json) -> Result<u64, String> {
    if !matches!(v.get("format").and_then(Json::as_str), Some(FORMAT | FORMER_FORMAT)) {
        return Err(tr!("not an OpenStentor show file").into());
    }
    match v.get("version").and_then(Json::as_u64) {
        Some(n) if (MIN_VERSION..=VERSION).contains(&n) => Ok(n),
        Some(n) if n > VERSION => Err(tr!("this show was saved by a newer version of OpenStentor").into()),
        _ => Err(tr!("unsupported show file version").into()),
    }
}

/// Whether the sounds of an archive are read or only listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sounds {
    Read,
    /// Listed with an empty `data`.
    List,
}

/// One entry of `sounds` in the manifest of an archive.
struct SoundEntry {
    pad: i32,
    entry: String,
    file: String,
    console: String,
}

/// The sounds a manifest names: each pad and each entry at most once.
fn sound_entries(manifest: &Json) -> Result<Vec<SoundEntry>, String> {
    let list = manifest.get("sounds").and_then(Json::as_array).map(Vec::as_slice).unwrap_or_default();
    if list.len() > MAX_SOUNDS {
        return Err(tr!("the file names more sounds than the console has pads").into());
    }
    let mut out: Vec<SoundEntry> = Vec::with_capacity(list.len());
    for v in list {
        let field = |k: &str| v.get(k).and_then(Json::as_str).unwrap_or_default().to_string();
        let pad = v.get("pad").and_then(Json::as_i64).and_then(|p| i32::try_from(p).ok());
        let Some(pad) = pad.filter(|p| crate::pads::slot_of(*p).is_some()) else {
            return Err(tr!("the file names a sound for a pad that does not exist").into());
        };
        let entry = field("entry");
        if out.iter().any(|s| s.pad == pad || s.entry == entry) {
            return Err(tr!("the file names the same sound or the same pad twice").into());
        }
        out.push(SoundEntry { pad, entry, file: field("file"), console: field("console") });
    }
    Ok(out)
}

impl Show {
    pub fn from_tree(tree: &Node, device: &str, firmware: Option<&str>, options: ExportOptions) -> Show {
        let mut tree = tree.clone();
        let mut redacted = Vec::new();
        if !options.include_sensitive {
            redact(&mut tree, &mut redacted);
        }
        let current = tree.find("CURRENTSHOW").map(|(_, n)| n);
        let field = |k: &str| current.and_then(|n| n.prop(k)).and_then(Value::as_str).map(str::to_string);
        Show {
            device: device.to_string(),
            firmware: firmware.map(str::to_string),
            name: field("currentShowName").unwrap_or_else(|| "Untitled".into()),
            uuid: field("currentShowUUID"),
            exported_at: None,
            redacted,
            tree,
            notes: String::new(),
            tags: Vec::new(),
            app_version: Some(APP_VERSION.to_string()),
            sounds: Vec::new(),
        }
    }

    pub fn summary(&self) -> Summary {
        Summary::of(&self.tree)
    }

    pub fn header(&self) -> Header {
        Header {
            version: VERSION,
            name: self.name.clone(),
            uuid: self.uuid.clone(),
            device: self.device.clone(),
            firmware: self.firmware.clone(),
            exported_at: self.exported_at.clone(),
            app_version: self.app_version.clone(),
            notes: self.notes.clone(),
            tags: self.tags.clone(),
            redacted: self.redacted.clone(),
            sounds: self.sounds.iter().map(|s| (s.pad_index, s.data.len() as u64)).collect(),
            summary: Some(self.summary()),
            archive: !self.sounds.is_empty(),
        }
    }

    /// The sound stored for a pad, if any.
    pub fn sound_for(&self, pad_index: i32) -> Option<&PadSound> {
        self.sounds.iter().find(|s| s.pad_index == pad_index)
    }

    fn state_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        self.tree.write(&mut bytes);
        bytes
    }

    fn manifest_extra(&self, extra: &mut Map<String, Json>) {
        extra.insert("device".into(), json!(self.device));
        extra.insert("firmware".into(), json!(self.firmware));
        extra.insert("uuid".into(), json!(self.uuid));
        extra.insert("redacted".into(), json!(self.redacted));
        extra.insert("summary".into(), self.summary().to_json());
    }

    /// The plain JSON document: the manifest keys plus the state as base64. Embedded sounds are
    /// not part of it; use [`Show::to_archive`] to keep them.
    pub fn to_json(&self) -> Json {
        let mut manifest = Manifest::new(FORMAT, VERSION, &self.name);
        manifest.notes = self.notes.clone();
        manifest.tags = self.tags.clone();
        manifest.app_version = self.app_version.clone();
        manifest.created = self.exported_at.clone();
        self.manifest_extra(&mut manifest.extra);
        let mut doc = manifest.to_json();
        if let Json::Object(o) = &mut doc {
            o.insert("show".into(), json!(self.name));
            o.insert("state".into(), json!(STANDARD.encode(self.state_bytes())));
        }
        doc
    }

    pub fn from_json(v: &Json) -> Result<Show, String> {
        check_version(v)?;
        let text = |k: &str| v.get(k).and_then(Json::as_str).map(str::to_string);
        let bytes = STANDARD.decode(text("state").ok_or("missing state")?).map_err(|e| e.to_string())?;
        Ok(Show {
            device: text("device").unwrap_or_default(),
            firmware: text("firmware"),
            name: text("show").or_else(|| text("name")).unwrap_or_default(),
            uuid: text("uuid"),
            exported_at: text("exported"),
            redacted: strings(v, "redacted"),
            tree: decode_state(&bytes)?,
            notes: text("notes").unwrap_or_default(),
            tags: strings(v, "tags"),
            app_version: text("appVersion"),
            sounds: Vec::new(),
        })
    }

    /// The zip container: manifest, state and the sounds. Fails when [`Show::load`] would refuse
    /// the result.
    pub fn to_archive(&self) -> Result<Vec<u8>, String> {
        let mut out = Cursor::new(Vec::new());
        self.write_archive(&mut out)?;
        Ok(out.into_inner())
    }

    fn write_archive(&self, out: &mut (impl Write + Seek)) -> Result<(), String> {
        let state = self.state_bytes();
        let mut manifest = Manifest::new(FORMAT, VERSION, &self.name);
        manifest.notes = self.notes.clone();
        manifest.tags = self.tags.clone();
        manifest.app_version = self.app_version.clone();
        manifest.created = self.exported_at.clone();
        manifest.files.push(ManifestFile {
            path: STATE_ENTRY.into(),
            role: "state".into(),
            size: state.len() as u64,
        });
        let mut sounds = Vec::new();
        for s in &self.sounds {
            let entry = sound_entry_name(s.pad_index, &s.file_name);
            manifest.files.push(ManifestFile {
                path: entry.clone(),
                role: "sound".into(),
                size: s.data.len() as u64,
            });
            sounds.push(
                json!({ "pad": s.pad_index, "entry": entry, "file": s.file_name, "console": s.console_path }),
            );
        }
        self.manifest_extra(&mut manifest.extra);
        manifest.extra.insert("sounds".into(), Json::Array(sounds));
        let document = manifest.to_json();
        sound_entries(&document)?;
        let manifest_bytes = serde_json::to_vec_pretty(&document).map_err(|e| e.to_string())?;
        let mut writer = ArchiveWriter::new(out);
        writer.add(MANIFEST_ENTRY, &manifest_bytes, true, MAX_DOCUMENT).map_err(|e| e.to_string())?;
        writer.add(STATE_ENTRY, &state, true, MAX_DOCUMENT).map_err(|e| e.to_string())?;
        for s in &self.sounds {
            let entry = sound_entry_name(s.pad_index, &s.file_name);
            writer.add(&entry, &s.data, false, MAX_SOUND).map_err(|e| e.to_string())?;
        }
        writer.finish().map(|_| ()).map_err(|e| e.to_string())
    }

    fn manifest_of(reader: &mut ArchiveReader<impl Read + Seek>) -> Result<(Manifest, Json), String> {
        let bytes = reader.read(MANIFEST_ENTRY, MAX_DOCUMENT).map_err(|e| e.to_string())?;
        let json: Json = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        check_version(&json)?;
        Ok((Manifest::from_json(&json)?, json))
    }

    pub fn from_archive(bytes: &[u8]) -> Result<Show, String> {
        Show::read_archive(Cursor::new(bytes), Sounds::Read)
    }

    fn read_archive(input: impl Read + Seek, content: Sounds) -> Result<Show, String> {
        let mut reader = ArchiveReader::new(input).map_err(|e| e.to_string())?;
        let (manifest, json) = Show::manifest_of(&mut reader)?;
        let state = reader.read(STATE_ENTRY, MAX_DOCUMENT).map_err(|e| e.to_string())?;
        let text = |k: &str| json.get(k).and_then(Json::as_str).map(str::to_string);
        let mut sounds = Vec::new();
        for s in sound_entries(&json)? {
            let data = match content {
                Sounds::Read => reader.read(&s.entry, MAX_SOUND).map_err(|e| e.to_string())?,
                Sounds::List => Vec::new(),
            };
            sounds.push(PadSound { pad_index: s.pad, file_name: s.file, console_path: s.console, data });
        }
        Ok(Show {
            device: text("device").unwrap_or_default(),
            firmware: text("firmware"),
            name: manifest.name,
            uuid: text("uuid"),
            exported_at: manifest.created,
            redacted: strings(&json, "redacted"),
            tree: decode_state(&state)?,
            notes: manifest.notes,
            tags: manifest.tags,
            app_version: manifest.app_version,
            sounds,
        })
    }

    /// Reads a show from the bytes of either container.
    pub fn from_bytes(bytes: &[u8]) -> Result<Show, String> {
        if bytes.starts_with(ZIP_MAGIC) {
            Show::from_archive(bytes)
        } else {
            let v: Json = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            Show::from_json(&v)
        }
    }

    /// Writes the container that fits: zip when sounds are stored or when `archive` is asked,
    /// plain JSON otherwise. Fails when [`Show::load`] would refuse the result.
    pub fn write_to(&self, out: &mut (impl Write + Seek), archive: bool) -> Result<(), String> {
        if archive || !self.sounds.is_empty() {
            return self.write_archive(out);
        }
        let mut text = serde_json::to_string_pretty(&self.to_json()).map_err(|e| e.to_string())?;
        text.push('\n');
        if text.len() as u64 > MAX_JSON_FILE {
            return Err(TOO_LARGE.into());
        }
        out.write_all(text.as_bytes()).map_err(|e| e.to_string())
    }

    /// [`Show::write_to`] in memory.
    pub fn to_bytes(&self, archive: bool) -> Result<Vec<u8>, String> {
        let mut out = Cursor::new(Vec::new());
        self.write_to(&mut out, archive)?;
        Ok(out.into_inner())
    }

    /// Writes the show at `path`, replacing it atomically. The container follows the extension:
    /// `.osshow` is a zip file, anything else plain JSON, unless sounds are stored.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let archive = is_archive_name(path);
        let mut partial = path.as_os_str().to_owned();
        partial.push(".new");
        let partial = PathBuf::from(partial);
        let mut file = File::create(&partial)?;
        self.write_to(&mut file, archive).map_err(io::Error::other)?;
        file.sync_all()?;
        fs::rename(&partial, path)
    }

    pub fn load(path: &Path) -> Result<Show, String> {
        Show::read_file(path, Sounds::Read)
    }

    /// Like [`Show::load`], with the sounds only listed: their `data` is empty. Enough to compare
    /// or restore a show, for the memory of its state alone.
    pub fn load_state(path: &Path) -> Result<Show, String> {
        Show::read_file(path, Sounds::List)
    }

    fn read_file(path: &Path, content: Sounds) -> Result<Show, String> {
        match open_archive(path)? {
            Some(file) => Show::read_archive(file, content),
            None => Show::from_bytes(&read_limited(path)?),
        }
    }

    /// Reads only the descriptive part of a file; the state and the sounds are not decoded.
    pub fn read_header(path: &Path) -> Result<Header, String> {
        if let Some(file) = open_archive(path)? {
            let mut reader = ArchiveReader::new(file).map_err(|e| e.to_string())?;
            let (manifest, json) = Show::manifest_of(&mut reader)?;
            let text = |k: &str| json.get(k).and_then(Json::as_str).map(str::to_string);
            let mut sounds = Vec::new();
            for s in sound_entries(&json)? {
                let size = reader
                    .size_of(&s.entry)
                    .ok_or_else(|| tr!("the file has no {entry}", entry = s.entry))?;
                sounds.push((s.pad, size));
            }
            return Ok(Header {
                version: manifest.version,
                name: manifest.name,
                uuid: text("uuid"),
                device: text("device").unwrap_or_default(),
                firmware: text("firmware"),
                exported_at: manifest.created,
                app_version: manifest.app_version,
                notes: manifest.notes,
                tags: manifest.tags,
                redacted: strings(&json, "redacted"),
                sounds,
                summary: json.get("summary").and_then(Summary::from_json),
                archive: true,
            });
        }
        let v: Json = serde_json::from_slice(&read_limited(path)?).map_err(|e| e.to_string())?;
        let version = check_version(&v)?;
        let text = |k: &str| v.get(k).and_then(Json::as_str).map(str::to_string);
        Ok(Header {
            version,
            name: text("show").or_else(|| text("name")).unwrap_or_default(),
            uuid: text("uuid"),
            device: text("device").unwrap_or_default(),
            firmware: text("firmware"),
            exported_at: text("exported"),
            app_version: text("appVersion"),
            notes: text("notes").unwrap_or_default(),
            tags: strings(&v, "tags"),
            redacted: strings(&v, "redacted"),
            sounds: Vec::new(),
            summary: v.get("summary").and_then(Summary::from_json),
            archive: false,
        })
    }
}

/// The file at `path` when it is a zip archive.
fn open_archive(path: &Path) -> Result<Option<File>, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 4];
    let n = file.read(&mut magic).map_err(|e| e.to_string())?;
    Ok((n == 4 && magic == ZIP_MAGIC).then_some(file))
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_JSON_FILE + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_JSON_FILE {
        return Err(TOO_LARGE.into());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;

    fn sample() -> Show {
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        Show::from_tree(&tree, "Simulated", Some("1.7.7"), ExportOptions::default())
    }

    #[test]
    fn plain_json_round_trips_with_notes_and_tags() {
        let mut show = sample();
        show.notes = "Friday show".into();
        show.tags = vec!["live".into()];
        show.exported_at = Some("2026-12-16T10:00:00Z".into());
        let again = Show::from_bytes(&show.to_bytes(false).expect("bytes")).expect("parse");
        assert_eq!(again, show);
    }

    #[test]
    fn zip_container_keeps_sounds_and_state() {
        let mut show = sample();
        show.sounds.push(PadSound {
            pad_index: 3,
            file_name: "jingle one.wav".into(),
            console_path: "/Application/emmc-data/pads/4/jingle one.wav".into(),
            data: vec![7; 4000],
        });
        let bytes = show.to_bytes(false).expect("bytes");
        assert!(bytes.starts_with(ZIP_MAGIC));
        let again = Show::from_bytes(&bytes).expect("parse");
        assert_eq!(again, show);
        assert_eq!(again.sound_for(3).map(|s| s.data.len()), Some(4000));
    }

    #[test]
    fn version_one_files_are_still_read() {
        let show = sample();
        let mut v = show.to_json();
        let o = v.as_object_mut().expect("object");
        o.insert("version".into(), json!(1));
        for key in ["notes", "tags", "appVersion", "summary", "name"] {
            o.remove(key);
        }
        let old = Show::from_json(&v).expect("version 1");
        assert_eq!(old.name, show.name);
        assert!(old.notes.is_empty() && old.tags.is_empty() && old.app_version.is_none());
        assert_eq!(old.tree, show.tree);
    }

    #[test]
    fn shows_saved_under_the_former_name_are_still_read() {
        let show = sample();
        let mut v = show.to_json();
        v["format"] = json!(FORMER_FORMAT);
        let old = Show::from_json(&v).expect("former format");
        assert_eq!((old.name, old.tree), (show.name.clone(), show.tree.clone()));
        assert_eq!(show.to_json()["format"], json!(FORMAT));
        for extension in [ARCHIVE_EXTENSION, FORMER_ARCHIVE_EXTENSION] {
            assert!(is_archive_name(&Path::new("a").with_extension(extension)));
        }
    }

    #[test]
    fn newer_and_foreign_files_are_refused_with_a_clear_message() {
        let mut v = sample().to_json();
        v["version"] = json!(99);
        assert!(Show::from_json(&v).expect_err("newer").contains("newer version"));
        v["format"] = json!("other");
        assert!(Show::from_json(&v).expect_err("foreign").contains("not an OpenStentor"));
    }

    #[test]
    fn headers_are_read_without_the_state() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut show = sample();
        show.notes = "n".into();
        let json_path = dir.path().join("a.json");
        let zip_path = dir.path().join("b.osshow");
        show.save(&json_path).expect("save json");
        show.save(&zip_path).expect("save zip");
        let from_json = Show::read_header(&json_path).expect("header");
        let from_zip = Show::read_header(&zip_path).expect("header");
        assert!(!from_json.archive && from_zip.archive);
        assert_eq!((from_json.name.as_str(), from_json.notes.as_str()), ("Studio", "n"));
        assert_eq!(from_json.summary, from_zip.summary);
        assert_eq!(from_json.summary, Some(show.summary()));
        assert_eq!(Header::from_json(&from_zip.to_json()), Some(from_zip));
    }

    #[test]
    fn credentials_are_blanked_unless_asked_and_never_in_the_bytes() {
        let tree = SimulatedConsole::sample().tree.expect("tree");
        let safe = Show::from_tree(&tree, "x", None, ExportOptions::default());
        assert!(!safe.redacted.is_empty());
        let text = String::from_utf8(safe.to_bytes(false).expect("bytes")).expect("utf8");
        assert!(!text.contains("not-a-real-key"));
        let raw = safe.to_bytes(true).expect("archive");
        let mut reader = ArchiveReader::new(Cursor::new(raw)).expect("open");
        let state = reader.read(STATE_ENTRY, 1 << 20).expect("state");
        assert!(!state.windows(14).any(|w| w == b"not-a-real-key"));
        let open = Show::from_tree(&tree, "x", None, ExportOptions { include_sensitive: true });
        assert!(open.redacted.is_empty());
    }

    #[test]
    fn what_names_a_transmitter_a_phone_or_a_studio_is_left_out_and_never_restored() {
        let mut tree = SimulatedConsole::realistic().tree.expect("tree");
        let mut node = Node::new("NETWORK");
        let named = [
            "txDeviceSN",
            "btPairedNumber1",
            "btPairedNumber5",
            "btScan1",
            "btScan10",
            "sipUnitName",
            "cellAPN",
            "icecastMountpoint",
        ];
        for name in named {
            node.set(name, Value::String("someone's own".into()));
        }
        node.set("btEnabled", Value::Bool(true));
        tree.children.push(node);
        let show = Show::from_tree(&tree, "x", None, ExportOptions::default());
        let kept = show.tree.children.last().expect("node");
        for name in named {
            assert!(is_sensitive(name), "{name}");
            assert_eq!(kept.prop(name).and_then(Value::as_str), Some(""), "{name}");
            let node = if name == "txDeviceSN" { "INPUTSOURCE" } else { "NETWORK" };
            assert!(matches!(
                crate::restore::classify::classify(node, name),
                crate::restore::Verdict::Deny(crate::restore::Denied::Credential)
            ));
        }
        assert_eq!(kept.prop("btEnabled"), Some(&Value::Bool(true)), "a switch is not a name");
    }

    fn jingle(pad_index: i32) -> PadSound {
        PadSound {
            pad_index,
            file_name: "jingle.wav".into(),
            console_path: "/Application/emmc-data/pads/4/jingle.wav".into(),
            data: vec![7; 4000],
        }
    }

    /// An archive whose manifest lists `sounds`, with one sound entry.
    fn hostile(sounds: Json) -> Vec<u8> {
        let mut show = sample();
        show.sounds.push(jingle(3));
        let entry = sound_entry_name(3, "jingle.wav");
        let bytes = show.to_archive().expect("archive");
        let mut reader = ArchiveReader::new(Cursor::new(bytes)).expect("open");
        let (_, mut manifest) = Show::manifest_of(&mut reader).expect("manifest");
        manifest["sounds"] = sounds;
        let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
        let text = serde_json::to_vec(&manifest).expect("json");
        writer.add(MANIFEST_ENTRY, &text, true, MAX_DOCUMENT).expect("manifest");
        for name in [STATE_ENTRY, entry.as_str()] {
            let data = reader.read(name, MAX_SOUND).expect("entry");
            writer.add(name, &data, true, MAX_SOUND).expect("add");
        }
        writer.finish().expect("finish").into_inner()
    }

    #[test]
    fn i10_an_entry_or_a_pad_named_twice_is_refused_by_every_way_to_read_the_file() {
        let entry = sound_entry_name(3, "jingle.wav");
        let one = |pad: i64| json!({ "pad": pad, "entry": entry, "file": "jingle.wav", "console": "" });
        assert!(Show::from_bytes(&hostile(json!([one(3)]))).is_ok());
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("hostile.osshow");
        let many: Vec<Json> = (0..1000).map(|_| one(3)).collect();
        for sounds in [json!([one(3), one(4)]), json!([one(3), one(3)]), json!([one(64)]), json!(many)] {
            fs::write(&path, hostile(sounds)).expect("write");
            assert!(Show::load(&path).is_err());
            assert!(Show::load_state(&path).is_err());
            assert!(Show::read_header(&path).is_err());
        }
    }

    #[test]
    fn i9_a_show_that_can_be_saved_can_be_loaded_and_the_others_are_not_saved() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.osshow");
        let mut show = sample();
        show.sounds = (0..MAX_SOUNDS as i32).map(jingle).collect();
        show.save(&path).expect("save");
        assert_eq!(Show::load(&path).expect("load"), show);
        show.sounds.push(jingle(3));
        assert!(show.to_bytes(false).is_err());
    }

    #[test]
    fn the_state_is_read_without_the_content_of_the_sounds() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("a.osshow");
        let mut show = sample();
        show.sounds.push(jingle(3));
        show.save(&path).expect("save");
        let state = Show::load_state(&path).expect("load");
        assert_eq!(state.tree, show.tree);
        assert!(state.sound_for(3).is_some_and(|s| s.data.is_empty()));
    }
}
