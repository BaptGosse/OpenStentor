//! Show snapshots: the full console state saved to a portable JSON file.
//!
//! Credentials stored by the console (Wi-Fi key, SIP account…) and identifying data (serial
//! number, nearby networks) are blanked by default.

use std::fs;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use opencaster_protocol::value::Reader;
use opencaster_protocol::{Node, Value};
use serde_json::{Value as Json, json};

pub const FORMAT: &str = "opencaster-show";
pub const VERSION: u64 = 1;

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
];

/// True for properties that may hold credentials or identifying data
/// (network, Bluetooth, SIP, streaming, proxy and account settings, serial number).
pub fn is_sensitive(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SENSITIVE_WORDS.iter().any(|w| lower.contains(w))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExportOptions {
    pub include_sensitive: bool,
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
        }
    }

    pub fn to_json(&self) -> Json {
        let mut bytes = Vec::new();
        self.tree.write(&mut bytes);
        json!({
            "format": FORMAT,
            "version": VERSION,
            "device": self.device,
            "firmware": self.firmware,
            "show": self.name,
            "uuid": self.uuid,
            "exported": self.exported_at,
            "redacted": self.redacted,
            "state": STANDARD.encode(bytes),
        })
    }

    pub fn from_json(v: &Json) -> Result<Show, String> {
        if v.get("format").and_then(Json::as_str) != Some(FORMAT) {
            return Err("not an OpenCaster show file".into());
        }
        if v.get("version").and_then(Json::as_u64) != Some(VERSION) {
            return Err("unsupported show file version".into());
        }
        let text = |k: &str| v.get(k).and_then(Json::as_str).map(str::to_string);
        let bytes = STANDARD.decode(text("state").ok_or("missing state")?).map_err(|e| e.to_string())?;
        let tree = Node::read(&mut Reader::new(&bytes)).map_err(|e| e.to_string())?;
        Ok(Show {
            device: text("device").unwrap_or_default(),
            firmware: text("firmware"),
            name: text("show").unwrap_or_default(),
            uuid: text("uuid"),
            exported_at: text("exported"),
            redacted: v
                .get("redacted")
                .and_then(Json::as_array)
                .map(|a| a.iter().filter_map(Json::as_str).map(str::to_string).collect())
                .unwrap_or_default(),
            tree,
        })
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(&self.to_json()).map_err(std::io::Error::other)?;
        fs::write(path, text + "\n")
    }

    pub fn load(path: &Path) -> Result<Show, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let v: Json = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        Show::from_json(&v)
    }
}
