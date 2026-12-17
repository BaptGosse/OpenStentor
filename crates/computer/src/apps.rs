//! Applications and their audio streams, and the other audio devices of the computer.

use openstentor_i18n::tr;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::console::{ChannelRef, Console};
use crate::graph::{Graph, Node, NodeId, NodeState, TargetRef};

/// Whether a stream plays sound or records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    Playback,
    Capture,
}

/// What identifies an application across restarts, updates and renamed binaries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AppIdentity {
    /// `application.name`.
    pub name: Option<String>,
    /// `application.process.binary`, as reported (possibly with a ` (deleted)` suffix).
    pub binary: Option<String>,
    /// Flatpak or desktop application id when the client declares one.
    pub app_id: Option<String>,
}

/// Why a stream cannot be moved by us.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinReason {
    /// The stream asked not to be moved (`node.dont-move`).
    DontMove,
    /// The application chose its device itself and put it back after each move.
    ClientTarget(String),
}

/// Where a stream's audio goes or comes from right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// Not linked to anything.
    Unlinked,
    Console(ChannelRef),
    Device {
        node_id: NodeId,
        name: String,
        description: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    pub node_id: NodeId,
    pub serial: u64,
    pub direction: Direction,
    pub state: NodeState,
    pub media_name: Option<String>,
    pub role: Option<String>,
    /// Linear gain.
    pub volume: Option<f32>,
    pub mute: Option<bool>,
    /// Current link, the truth about where the sound goes.
    pub destination: Destination,
    /// Target asked through metadata, by us or by the session manager.
    pub requested: Option<TargetRef>,
    /// Target the application declared in its own properties, which rules may also set.
    pub declared: Option<TargetRef>,
    pub pin: Option<PinReason>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Application {
    /// Stable grouping key.
    pub key: String,
    pub identity: AppIdentity,
    pub display_name: String,
    pub icon_name: Option<String>,
    pub process_id: Option<u32>,
    pub playback: Vec<Stream>,
    pub capture: Vec<Stream>,
}

impl Application {
    pub fn streams(&self) -> impl Iterator<Item = &Stream> {
        self.playback.iter().chain(&self.capture)
    }

    /// Whether any stream is producing or consuming audio now.
    pub fn is_active(&self) -> bool {
        self.streams().any(|s| s.state == NodeState::Running)
    }
}

/// A sound card or virtual device that is not the console.
#[derive(Clone, Debug, PartialEq)]
pub struct OtherDevice {
    pub node_id: NodeId,
    pub name: String,
    pub description: String,
    pub direction: Direction,
    pub bus: Option<String>,
    pub is_default: bool,
    /// Created by a PipeWire module (filter, combine, loopback) rather than by hardware.
    pub is_virtual: bool,
    pub state: NodeState,
}

/// Everything a page needs about the computer's audio.
#[derive(Clone, Debug, PartialEq)]
pub struct Overview {
    pub console: Option<Console>,
    pub applications: Vec<Application>,
    pub devices: Vec<OtherDevice>,
}

impl Overview {
    pub fn from_graph(graph: &Graph) -> Overview {
        let console = Console::detect(graph);
        let applications = applications(graph, console.as_ref());
        let devices = other_devices(graph, console.as_ref());
        Overview { console, applications, devices }
    }

    pub fn application(&self, key: &str) -> Option<&Application> {
        self.applications.iter().find(|a| a.key == key)
    }

    pub fn stream(&self, node_id: NodeId) -> Option<(&Application, &Stream)> {
        self.applications.iter().find_map(|a| a.streams().find(|s| s.node_id == node_id).map(|s| (a, s)))
    }
}

/// Whether a node is an application stream worth showing.
fn is_application_stream(node: &Node) -> bool {
    if !(node.is_output_stream() || node.is_input_stream()) {
        return false;
    }
    let named = node.props.str("application.name").is_some()
        || node.props.str("application.process.binary").is_some();
    let ours =
        node.props.str("application.name").is_some_and(|n| n.to_ascii_lowercase().starts_with("openstentor"));
    named && !ours
}

/// Strips a ` (deleted)` suffix and any directory, lower-cases, keeps letters and digits only.
pub fn normalise(text: &str) -> String {
    let text = text.trim();
    let text = text.strip_suffix("(deleted)").unwrap_or(text).trim();
    let base = text.rsplit('/').next().unwrap_or(text);
    base.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn identity_of(node: &Node) -> AppIdentity {
    let app_id = node
        .props
        .str("pipewire.access.portal.app_id")
        .or_else(|| node.props.str("application.id"))
        .or_else(|| node.props.str("pipewire.flatpak.app_id"))
        .map(str::to_owned);
    AppIdentity {
        name: node.props.str("application.name").map(str::to_owned),
        binary: node.props.str("application.process.binary").map(str::to_owned),
        app_id,
    }
}

fn group_key(identity: &AppIdentity) -> String {
    if let Some(id) = &identity.app_id {
        return format!("id:{}", id.to_ascii_lowercase());
    }
    let name = identity.name.as_deref().map(normalise).unwrap_or_default();
    let binary = identity.binary.as_deref().map(normalise).unwrap_or_default();
    format!("name:{name}|{binary}")
}

fn icon_of(node: &Node, identity: &AppIdentity) -> Option<String> {
    ["application.icon-name", "application.icon_name", "media.icon_name", "window.icon-name"]
        .into_iter()
        .find_map(|k| node.props.str(k))
        .map(str::to_owned)
        .or_else(|| identity.app_id.clone())
        .or_else(|| identity.binary.as_deref().map(|b| normalise(b)).filter(|b| !b.is_empty()))
}

fn destination_of(graph: &Graph, console: Option<&Console>, peer: Option<NodeId>) -> Destination {
    let Some(id) = peer else { return Destination::Unlinked };
    if let Some(channel) = console.and_then(|c| c.channel_of_node(id)) {
        return Destination::Console(channel);
    }
    match graph.node(id) {
        Some(n) => {
            Destination::Device { node_id: id, name: n.name.clone(), description: n.label().to_owned() }
        }
        None => Destination::Unlinked,
    }
}

fn parse_target(node: &Node, key: &str) -> Option<TargetRef> {
    let value = node.props.get(key)?;
    match value {
        serde_json::Value::String(s) if !s.is_empty() => {
            Some(s.parse().map(TargetRef::Serial).unwrap_or_else(|_| TargetRef::Name(s.clone())))
        }
        serde_json::Value::Number(n) => n.as_u64().map(TargetRef::Serial),
        _ => None,
    }
}

fn stream_of(graph: &Graph, console: Option<&Console>, node: &Node) -> Option<Stream> {
    let direction = if node.is_output_stream() { Direction::Playback } else { Direction::Capture };
    let peers = match direction {
        Direction::Playback => graph.downstream(node.id),
        Direction::Capture => graph.upstream(node.id),
    };
    let peer = peers.into_iter().next();
    let declared = parse_target(node, "target.object").or_else(|| parse_target(node, "node.target"));
    Some(Stream {
        node_id: node.id,
        serial: node.serial?,
        direction,
        state: node.state,
        media_name: node.props.str("media.name").map(str::to_owned),
        role: node.props.str("media.role").map(str::to_owned),
        volume: node.volume.map(|v| v.linear),
        mute: node.volume.map(|v| v.mute),
        destination: destination_of(graph, console, peer),
        requested: graph.metadata_target(node.id),
        declared,
        pin: node.props.bool("node.dont-move").unwrap_or(false).then_some(PinReason::DontMove),
    })
}

fn applications(graph: &Graph, console: Option<&Console>) -> Vec<Application> {
    let mut apps: BTreeMap<String, Application> = BTreeMap::new();
    for node in graph.nodes().filter(|n| is_application_stream(n)) {
        let Some(stream) = stream_of(graph, console, node) else { continue };
        let identity = identity_of(node);
        let key = group_key(&identity);
        let app = apps.entry(key.clone()).or_insert_with(|| Application {
            key,
            display_name: identity
                .name
                .clone()
                .or_else(|| identity.binary.clone())
                .unwrap_or_else(|| tr!("Unknown application")),
            icon_name: icon_of(node, &identity),
            process_id: node.props.u64("application.process.id").and_then(|v| u32::try_from(v).ok()),
            identity,
            playback: Vec::new(),
            capture: Vec::new(),
        });
        match stream.direction {
            Direction::Playback => app.playback.push(stream),
            Direction::Capture => app.capture.push(stream),
        }
    }
    let mut list: Vec<Application> = apps.into_values().collect();
    list.sort_by(|a, b| {
        b.is_active()
            .cmp(&a.is_active())
            .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
    });
    list
}

fn other_devices(graph: &Graph, console: Option<&Console>) -> Vec<OtherDevice> {
    let console_card = console.map(|c| c.card.device_id);
    let default_sink = graph.default_sink_name();
    let default_source = graph.default_source_name();
    let mut out = Vec::new();
    for node in graph.nodes() {
        let direction = if node.is_sink() {
            Direction::Playback
        } else if node.is_source() {
            Direction::Capture
        } else {
            continue;
        };
        if console_card.is_some() && node.device_id() == console_card {
            continue;
        }
        let device = node.device_id().and_then(|d| graph.device(d));
        let bus = device
            .and_then(|d| d.props.str("device.bus"))
            .or_else(|| node.props.str("device.bus"))
            .map(str::to_owned);
        let default = match direction {
            Direction::Playback => default_sink.as_deref(),
            Direction::Capture => default_source.as_deref(),
        };
        out.push(OtherDevice {
            node_id: node.id,
            name: node.name.clone(),
            description: node.label().to_owned(),
            direction,
            bus,
            is_default: default == Some(node.name.as_str()),
            is_virtual: node.device_id().is_none(),
            state: node.state,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_normalised_across_renamed_binaries() {
        assert_eq!(normalise("chrome (deleted)"), "chrome");
        assert_eq!(normalise("/opt/google/chrome/chrome (deleted)"), "chrome");
        assert_eq!(normalise("Google Chrome"), "googlechrome");
        assert_eq!(normalise("Discord"), normalise("discord"));
        assert_eq!(normalise(""), "");
    }

    #[test]
    fn group_key_prefers_the_app_id() {
        let with_id = AppIdentity {
            name: Some("Zen".into()),
            binary: Some("zen".into()),
            app_id: Some("App.Zen".into()),
        };
        assert_eq!(group_key(&with_id), "id:app.zen");
        let plain =
            AppIdentity { name: Some("Discord".into()), binary: Some("Discord".into()), app_id: None };
        assert_eq!(group_key(&plain), "name:discord|discord");
    }
}
