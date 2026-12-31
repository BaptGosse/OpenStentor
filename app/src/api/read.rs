//! Read-only views of the console state, in the shapes of [`super::types`].

use openstentor_device::recordings::{self, RecorderState};
use openstentor_device::{controls, inputs, pads};
use openstentor_protocol::{Node, Value};

use super::types::{
    ChannelInfo, ConnectionInfo, ConsoleInfo, PadBankInfo, PadInfo, PadSlotInfo, RecorderInfo, RecordingInfo,
    RecordingsInfo, StateInfo, VERSION, VolumeInfo,
};
use crate::view::ConsoleState;
use crate::worker::Link;

pub fn link_name(link: Link) -> &'static str {
    match link {
        Link::Searching => "searching",
        Link::ProtectionNeeded => "protection_needed",
        Link::Connecting => "connecting",
        Link::Resyncing => "resyncing",
        Link::NoAccess => "no_access",
        Link::Busy => "busy",
        Link::Connected => "connected",
        Link::Demo => "demo",
        Link::Unsupported => "unsupported",
        Link::Failed => "failed",
    }
}

pub fn connection(link: Link, detail: &str) -> ConnectionInfo {
    ConnectionInfo { state: link_name(link).into(), detail: detail.into() }
}

fn round(value: f32) -> f32 {
    (value * 1000.0).round() / 1000.0
}

/// What each strip plays, in strip order.
pub fn source_names(tree: &Node) -> Vec<String> {
    controls::strips(tree)
        .iter()
        .map(|s| s.source.and_then(|id| inputs::input(tree, id)).map(|i| i.label().text).unwrap_or_default())
        .collect()
}

pub fn channels(state: &ConsoleState) -> Vec<ChannelInfo> {
    let names = state.tree.as_deref().map(source_names).unwrap_or_default();
    state
        .strips
        .iter()
        .enumerate()
        .map(|(i, s)| ChannelInfo {
            channel: u8::try_from(i + 1).unwrap_or(u8::MAX),
            label: s.label.clone(),
            name: names.get(i).cloned().unwrap_or_default(),
            title: if s.given { s.name.clone() } else { String::new() },
            is_virtual: s.is_virtual,
            muted: s.muted,
            listening: s.listening,
            level: round(s.level),
        })
        .collect()
}

pub fn pad_bank(state: &ConsoleState) -> PadBankInfo {
    PadBankInfo {
        bank: u8::try_from(state.bank + 1).unwrap_or(u8::MAX),
        slots: state
            .pads
            .iter()
            .enumerate()
            .map(|(i, p)| PadSlotInfo {
                pad: u8::try_from(i + 1).unwrap_or(u8::MAX),
                name: p.label.clone(),
                assigned: p.assigned,
                active: p.active,
                colour: p.colour,
                hold: p.hold,
            })
            .collect(),
    }
}

pub fn state_name(state: RecorderState) -> &'static str {
    match state {
        RecorderState::Idle => "idle",
        RecorderState::Recording => "recording",
        RecorderState::Paused => "paused",
        RecorderState::Unavailable => "unavailable",
        RecorderState::Unknown(_) => "unknown",
    }
}

pub fn recorder(tree: Option<&Node>) -> RecorderInfo {
    let Some(tree) = tree else {
        return RecorderInfo { state: "unknown".into(), elapsed_ms: 0, destination: None, remaining_s: None };
    };
    let r = recordings::recorder(tree);
    RecorderInfo {
        state: state_name(r.state).into(),
        elapsed_ms: r.elapsed_ms,
        destination: r.destination.map(|k| k.label().to_string()),
        remaining_s: r.remaining_s,
    }
}

pub fn state(link: Link, detail: &str, state: &ConsoleState) -> StateInfo {
    StateInfo {
        api_version: VERSION,
        connection: connection(link, detail),
        console: ConsoleInfo {
            device: state.device.clone(),
            firmware: state.firmware.clone(),
            show: state.show.clone(),
        },
        channels: channels(state),
        pads: pad_bank(state),
        recorder: recorder(state.tree.as_deref()),
    }
}

/// Every assigned pad of every bank.
pub fn pad_list(tree: &Node) -> Vec<PadInfo> {
    let grid = pads::Grid::of(tree);
    pads::pads(tree)
        .into_iter()
        .map(|p| PadInfo {
            bank: p.bank_in(grid).map_or(0, |b| u8::try_from(b + 1).unwrap_or(u8::MAX)),
            pad: p.slot_in(grid).map_or(0, |s| u8::try_from(s + 1).unwrap_or(u8::MAX)),
            kind: format!("{:?}", p.kind).to_lowercase(),
            name: p.name,
            active: p.active,
            file: p.file_path,
        })
        .collect()
}

pub fn recordings(tree: &Node) -> RecordingsInfo {
    RecordingsInfo {
        volumes: recordings::volumes(tree)
            .into_iter()
            .map(|v| VolumeInfo {
                kind: v.kind.label().into(),
                present: v.present,
                capacity: v.capacity,
                free: v.free,
                destination: v.is_rec_destination && v.present,
            })
            .collect(),
        recorder: recorder(Some(tree)),
        recordings: recordings::recordings(tree)
            .into_iter()
            .map(|r| RecordingInfo {
                uid: r.uid,
                name: r.name,
                created_ms: r.created_ms,
                duration_s: r.duration_s,
                folder: r.folder,
            })
            .collect(),
    }
}

/// A property as JSON; binary data and arrays are summarised, never dumped.
pub fn value_json(value: &Value) -> serde_json::Value {
    use serde_json::json;
    match value {
        Value::Bool(b) => json!(b),
        Value::Int(i) => json!(i),
        Value::Int64(i) => json!(i),
        Value::Double(d) => json!(d),
        Value::String(s) => json!(s),
        Value::Array(a) => json!(format!("<array of {}>", a.len())),
        Value::Binary(b) => json!(format!("<{} bytes>", b.len())),
        Value::Void | Value::Undefined => serde_json::Value::Null,
    }
}
