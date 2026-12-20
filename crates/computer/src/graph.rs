//! Live model of the PipeWire graph, built from `pw-dump` output.
//!
//! `pw-dump` prints the whole graph as a JSON array, then, with `--monitor`, one array per change.
//! An object whose `info` is `null` was removed; any other object replaces the previous one.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::error::Error;

pub type NodeId = u32;

/// Properties of a PipeWire object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Props(Map<String, Value>);

impl Props {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.get(key)
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
    }

    /// An unsigned number, written either as a number or as a string.
    pub fn u64(&self, key: &str) -> Option<u64> {
        match self.0.get(key)? {
            Value::Number(n) => n.as_u64(),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        }
    }

    pub fn bool(&self, key: &str) -> Option<bool> {
        match self.0.get(key)? {
            Value::Bool(b) => Some(*b),
            Value::String(s) => match s.as_str() {
                "true" | "1" => Some(true),
                "false" | "0" => Some(false),
                _ => None,
            },
            Value::Number(n) => n.as_u64().map(|n| n != 0),
            _ => None,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.0.iter()
    }
}

/// Run state of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    Running,
    Idle,
    Suspended,
    Creating,
    Error,
    Unknown,
}

impl NodeState {
    fn parse(text: &str) -> NodeState {
        match text {
            "running" => NodeState::Running,
            "idle" => NodeState::Idle,
            "suspended" => NodeState::Suspended,
            "creating" => NodeState::Creating,
            "error" => NodeState::Error,
            _ => NodeState::Unknown,
        }
    }
}

/// Volume and mute of a node, as in its `Props` parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeState {
    /// Linear gain: the master volume times the loudest channel.
    pub linear: f32,
    pub mute: bool,
}

impl VolumeState {
    /// Position on the scale users see in volume controls (the cube root of the gain).
    pub fn perceptual(self) -> f32 {
        self.linear.max(0.0).cbrt()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub serial: Option<u64>,
    pub name: String,
    pub description: Option<String>,
    pub media_class: String,
    pub state: NodeState,
    pub props: Props,
    pub volume: Option<VolumeState>,
}

impl Node {
    /// Playback stream of an application (not the adapter streams PipeWire creates for devices).
    pub fn is_output_stream(&self) -> bool {
        self.media_class.starts_with("Stream/Output/Audio") && !self.media_class.ends_with("/Internal")
    }

    /// Capture stream of an application.
    pub fn is_input_stream(&self) -> bool {
        self.media_class.starts_with("Stream/Input/Audio") && !self.media_class.ends_with("/Internal")
    }

    pub fn is_sink(&self) -> bool {
        self.media_class == "Audio/Sink"
    }

    pub fn is_source(&self) -> bool {
        self.media_class == "Audio/Source"
    }

    /// Device the node belongs to, when it is a hardware node.
    pub fn device_id(&self) -> Option<u32> {
        self.props.u64("device.id").and_then(|v| u32::try_from(v).ok())
    }

    /// Group shared by the nodes created by one module instance (loopback, filter, combine).
    pub fn link_group(&self) -> Option<&str> {
        self.props.str("node.link-group")
    }

    /// Human readable name: description, else nick, else node name.
    pub fn label(&self) -> &str {
        self.description.as_deref().or_else(|| self.props.str("node.nick")).unwrap_or(&self.name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub id: u32,
    pub output_node: NodeId,
    pub input_node: NodeId,
    pub active: bool,
}

/// One profile of a sound card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub index: u32,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: u32,
    pub props: Props,
    pub active_profile: Option<Profile>,
    pub profiles: Vec<Profile>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MetadataEntry {
    pub subject: u32,
    pub key: String,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Metadata {
    pub id: u32,
    pub name: Option<String>,
    pub entries: Vec<MetadataEntry>,
}

/// How a stream names the device it wants.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TargetRef {
    Serial(u64),
    Name(String),
}

impl TargetRef {
    fn from_value(value: &Value) -> Option<TargetRef> {
        match value {
            Value::Number(n) => n.as_u64().map(TargetRef::Serial),
            Value::String(s) if s.is_empty() => None,
            Value::String(s) => {
                Some(s.parse().map(TargetRef::Serial).unwrap_or_else(|_| TargetRef::Name(s.clone())))
            }
            _ => None,
        }
    }
}

/// The graph at one moment.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    nodes: BTreeMap<NodeId, Node>,
    links: BTreeMap<u32, Link>,
    devices: BTreeMap<u32, Device>,
    metadata: BTreeMap<u32, Metadata>,
    cookie: Option<i64>,
    version: Option<String>,
    generation: u64,
    console: Option<String>,
}

/// What an update changed beyond the objects themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// The daemon identity changed: PipeWire restarted and everything before was dropped.
    pub restarted: bool,
}

const NODE: &str = "PipeWire:Interface:Node";
const LINK: &str = "PipeWire:Interface:Link";
const DEVICE: &str = "PipeWire:Interface:Device";
const METADATA: &str = "PipeWire:Interface:Metadata";
const CORE: &str = "PipeWire:Interface:Core";

impl Graph {
    pub fn new() -> Graph {
        Graph::default()
    }

    /// Looks at one console only: the USB device (`8-1.1`) its sound card has to be a part of. An
    /// empty name looks at none; `None` takes the console that is there.
    pub fn set_console(&mut self, usb_device: Option<String>) {
        self.console = usb_device;
    }

    /// What [`Graph::set_console`] was given.
    pub fn console(&self) -> Option<&str> {
        self.console.as_deref()
    }

    /// Parses the output of a single `pw-dump`.
    pub fn from_dump(text: &str) -> Result<Graph, Error> {
        let value: Value = serde_json::from_str(text).map_err(|e| Error::Parse(e.to_string()))?;
        let objects = value.as_array().ok_or_else(|| Error::Parse("expected a JSON array".into()))?;
        let mut graph = Graph::new();
        graph.apply_snapshot(objects);
        Ok(graph)
    }

    /// Forgets everything, as when the connection to PipeWire is lost.
    pub fn clear(&mut self) {
        let generation = self.generation + 1;
        *self = Graph { generation, console: self.console.take(), ..Graph::default() };
    }

    /// Replaces the whole graph with a full dump.
    pub fn apply_snapshot(&mut self, objects: &[Value]) -> Applied {
        self.clear();
        let mut applied = self.apply_update(objects);
        applied.restarted = false;
        applied
    }

    /// Merges an incremental dump.
    pub fn apply_update(&mut self, objects: &[Value]) -> Applied {
        let mut applied = Applied::default();
        for object in objects {
            let Some(id) = object.get("id").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok())
            else {
                continue;
            };
            // What goes away comes as `{"id": 756, "info": null}`, without a type.
            if object.get("info").is_some_and(Value::is_null) {
                self.remove(id);
                continue;
            }
            let Some(kind) = object.get("type").and_then(Value::as_str) else { continue };
            if kind == CORE {
                applied.restarted |= self.apply_core(object);
                continue;
            }
            match kind {
                NODE => self.upsert_node(object),
                LINK => self.upsert_link(object),
                DEVICE => self.upsert_device(object),
                METADATA => self.upsert_metadata(object),
                _ => {}
            }
        }
        self.generation += 1;
        applied
    }

    fn apply_core(&mut self, object: &Value) -> bool {
        let info = object.get("info");
        let cookie = info.and_then(|i| i.get("cookie")).and_then(Value::as_i64);
        let restarted = matches!((self.cookie, cookie), (Some(old), Some(new)) if old != new);
        if restarted {
            self.clear();
        }
        if cookie.is_some() {
            self.cookie = cookie;
        }
        if let Some(v) = info.and_then(|i| i.get("version")).and_then(Value::as_str) {
            self.version = Some(v.to_owned());
        }
        restarted
    }

    fn remove(&mut self, id: u32) {
        self.nodes.remove(&id);
        self.links.remove(&id);
        self.devices.remove(&id);
        self.metadata.remove(&id);
    }

    fn upsert_node(&mut self, object: &Value) {
        if let Some(mut node) = parse_node(object) {
            if node.volume.is_none() {
                node.volume = self.nodes.get(&node.id).and_then(|old| old.volume);
            }
            self.nodes.insert(node.id, node);
        }
    }

    fn upsert_link(&mut self, object: &Value) {
        if let Some(link) = parse_link(object) {
            self.links.insert(link.id, link);
        }
    }

    fn upsert_device(&mut self, object: &Value) {
        if let Some(mut device) = parse_device(object) {
            if let Some(old) = self.devices.get(&device.id) {
                if device.active_profile.is_none() {
                    device.active_profile = old.active_profile.clone();
                }
                if device.profiles.is_empty() {
                    device.profiles = old.profiles.clone();
                }
            }
            self.devices.insert(device.id, device);
        }
    }

    fn upsert_metadata(&mut self, object: &Value) {
        if let Some(meta) = parse_metadata(object) {
            self.metadata.insert(meta.id, meta);
        }
    }

    /// Counter that changes with every applied update.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// PipeWire version of the daemon.
    pub fn daemon_version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    /// Whether anything was received from a daemon.
    pub fn is_connected(&self) -> bool {
        self.cookie.is_some()
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    pub fn node_by_serial(&self, serial: u64) -> Option<&Node> {
        self.nodes.values().find(|n| n.serial == Some(serial))
    }

    pub fn node_by_name(&self, name: &str) -> Option<&Node> {
        self.nodes.values().find(|n| n.name == name)
    }

    pub fn links(&self) -> impl Iterator<Item = &Link> {
        self.links.values()
    }

    pub fn devices(&self) -> impl Iterator<Item = &Device> {
        self.devices.values()
    }

    pub fn device(&self, id: u32) -> Option<&Device> {
        self.devices.get(&id)
    }

    pub fn metadata(&self) -> impl Iterator<Item = &Metadata> {
        self.metadata.values()
    }

    fn named_metadata(&self, name: &str) -> Option<&Metadata> {
        self.metadata.values().find(|m| m.name.as_deref() == Some(name))
    }

    /// Name of the default sink or source set in the `default` metadata.
    fn default_node(&self, key: &str) -> Option<String> {
        let entry =
            self.named_metadata("default")?.entries.iter().find(|e| e.subject == 0 && e.key == key)?;
        match &entry.value {
            Value::Object(o) => o.get("name").and_then(Value::as_str).map(str::to_owned),
            Value::String(s) => serde_json::from_str::<Value>(s)
                .ok()
                .and_then(|v| v.get("name").and_then(Value::as_str).map(str::to_owned)),
            _ => None,
        }
    }

    pub fn default_sink_name(&self) -> Option<String> {
        self.default_node("default.audio.sink")
    }

    pub fn default_source_name(&self) -> Option<String> {
        self.default_node("default.audio.source")
    }

    /// Target a client or a session manager asked for through metadata, if any.
    pub fn metadata_target(&self, node: NodeId) -> Option<TargetRef> {
        let meta = self.named_metadata("default")?;
        ["target.object", "target.node"].into_iter().find_map(|key| {
            let entry = meta.entries.iter().find(|e| e.subject == node && e.key == key)?;
            TargetRef::from_value(&entry.value)
        })
    }

    /// The node a reference points to.
    pub fn resolve(&self, target: &TargetRef) -> Option<&Node> {
        match target {
            TargetRef::Serial(serial) => self.node_by_serial(*serial),
            TargetRef::Name(name) => self.node_by_name(name),
        }
    }

    /// Distinct nodes linked from `node`'s outputs (where its audio goes).
    pub fn downstream(&self, node: NodeId) -> Vec<NodeId> {
        distinct(self.links.values().filter(|l| l.output_node == node).map(|l| l.input_node))
    }

    /// Distinct nodes linked to `node`'s inputs (where its audio comes from).
    pub fn upstream(&self, node: NodeId) -> Vec<NodeId> {
        distinct(self.links.values().filter(|l| l.input_node == node).map(|l| l.output_node))
    }
}

fn distinct(ids: impl Iterator<Item = NodeId>) -> Vec<NodeId> {
    let mut out: Vec<NodeId> = Vec::new();
    for id in ids {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

fn id_of(object: &Value) -> Option<u32> {
    object.get("id").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok())
}

fn props_of(object: &Value, under_info: bool) -> Option<Props> {
    let holder = if under_info { object.get("info")? } else { object };
    holder.get("props").and_then(Value::as_object).map(|m| Props(m.clone()))
}

fn first_param<'a>(object: &'a Value, name: &str) -> Option<&'a Value> {
    object.get("info")?.get("params")?.get(name)?.as_array()?.first()
}

fn parse_node(object: &Value) -> Option<Node> {
    let id = id_of(object)?;
    let props = props_of(object, true)?;
    let state =
        object.get("info")?.get("state").and_then(Value::as_str).map_or(NodeState::Unknown, NodeState::parse);
    let volume = first_param(object, "Props").and_then(|p| {
        let master = p.get("volume").and_then(Value::as_f64);
        let loudest = p
            .get("channelVolumes")
            .and_then(Value::as_array)
            .and_then(|v| v.iter().filter_map(Value::as_f64).reduce(f64::max));
        if master.is_none() && loudest.is_none() {
            return None;
        }
        Some(VolumeState {
            linear: (master.unwrap_or(1.0) * loudest.unwrap_or(1.0)) as f32,
            mute: p.get("mute").and_then(Value::as_bool).unwrap_or(false),
        })
    });
    Some(Node {
        id,
        serial: props.u64("object.serial"),
        name: props.str("node.name").unwrap_or_default().to_owned(),
        description: props.str("node.description").map(str::to_owned),
        media_class: props.str("media.class").unwrap_or_default().to_owned(),
        state,
        props,
        volume,
    })
}

fn parse_link(object: &Value) -> Option<Link> {
    let info = object.get("info")?;
    let node = |key: &str| info.get(key).and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok());
    let state = info.get("state").and_then(Value::as_str).unwrap_or("");
    Some(Link {
        id: id_of(object)?,
        output_node: node("output-node-id")?,
        input_node: node("input-node-id")?,
        active: matches!(state, "active" | "paused" | "idle" | ""),
    })
}

fn parse_profile(value: &Value) -> Option<Profile> {
    Some(Profile {
        index: value.get("index")?.as_u64().and_then(|v| u32::try_from(v).ok())?,
        name: value.get("name")?.as_str()?.to_owned(),
        description: value.get("description").and_then(Value::as_str).unwrap_or_default().to_owned(),
    })
}

fn parse_device(object: &Value) -> Option<Device> {
    let props = props_of(object, true)?;
    let params = object.get("info")?.get("params");
    let active_profile = first_param(object, "Profile").and_then(parse_profile);
    let profiles = params
        .and_then(|p| p.get("EnumProfile"))
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(parse_profile).collect())
        .unwrap_or_default();
    Some(Device { id: id_of(object)?, props, active_profile, profiles })
}

fn parse_metadata(object: &Value) -> Option<Metadata> {
    let name =
        object.get("props").and_then(|p| p.get("metadata.name")).and_then(Value::as_str).map(str::to_owned);
    let entries = object
        .get("metadata")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|e| {
                    let value = e.get("value")?.clone();
                    if value.is_null() {
                        return None;
                    }
                    Some(MetadataEntry {
                        subject: e.get("subject")?.as_u64().and_then(|v| u32::try_from(v).ok())?,
                        key: e.get("key")?.as_str()?.to_owned(),
                        value,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Metadata { id: id_of(object)?, name, entries })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: u32, extra: &str) -> Value {
        serde_json::from_str(&format!(
            r#"{{"id":{id},"type":"{NODE}","info":{{"state":"running","props":{{"node.name":"n{id}","object.serial":{},"media.class":"Audio/Sink"{extra}}}}}}}"#,
            id + 100
        ))
        .unwrap()
    }

    #[test]
    fn parses_nodes_and_replaces_on_update() {
        let mut g = Graph::new();
        g.apply_snapshot(&[node(5, "")]);
        assert_eq!(g.node(5).unwrap().serial, Some(105));
        g.apply_update(&[node(5, r#","node.description":"Renamed""#)]);
        assert_eq!(g.node(5).unwrap().description.as_deref(), Some("Renamed"));
    }

    #[test]
    fn null_info_removes_and_volume_survives_a_partial_update() {
        let mut g = Graph::new();
        let with_volume: Value = serde_json::from_str(&format!(
            r#"{{"id":7,"type":"{NODE}","info":{{"state":"idle","props":{{"node.name":"s"}},"params":{{"Props":[{{"volume":0.5,"mute":true,"channelVolumes":[1.0,0.5]}}]}}}}}}"#
        ))
        .unwrap();
        g.apply_update(&[with_volume]);
        let v = g.node(7).unwrap().volume.unwrap();
        assert!((v.linear - 0.5).abs() < 1e-6 && v.mute);
        g.apply_update(&[node(7, "")]);
        assert!(g.node(7).unwrap().volume.is_some());
        g.apply_update(&[serde_json::json!({ "id": 7, "info": null })]);
        assert!(g.node(7).is_none(), "PipeWire gives no type with what goes away");
        g.apply_update(&[node(7, "")]);
        g.apply_update(&[serde_json::json!({ "id": 7, "type": NODE, "info": null })]);
        assert!(g.node(7).is_none());
    }

    #[test]
    fn a_stream_that_moved_is_only_where_its_new_links_lead() {
        let link = |id: u32, to: u32| {
            serde_json::json!({ "id": id, "type": LINK, "info": {
                "output-node-id": 20, "output-port-id": id + 1, "input-node-id": to, "input-port-id": id + 2,
                "state": "active", "props": {} } })
        };
        let mut g = Graph::new();
        g.apply_snapshot(&[node(5, ""), node(6, ""), node(20, ""), link(30, 5), link(31, 5)]);
        assert_eq!(g.downstream(20), [5]);
        let gone = |id: u32| serde_json::json!({ "id": id, "info": null });
        g.apply_update(&[gone(30), gone(31)]);
        assert!(g.downstream(20).is_empty());
        g.apply_update(&[link(40, 6), link(41, 6)]);
        assert_eq!(g.downstream(20), [6], "the links to the former channel are forgotten");
    }

    #[test]
    fn cookie_change_means_restart() {
        let core = |cookie: i64| -> Value {
            serde_json::from_str(&format!(
                r#"{{"id":0,"type":"{CORE}","info":{{"cookie":{cookie},"version":"1.6.12"}}}}"#
            ))
            .unwrap()
        };
        let mut g = Graph::new();
        g.apply_snapshot(&[core(1), node(5, "")]);
        assert!(g.is_connected() && g.node(5).is_some());
        let applied = g.apply_update(&[core(1)]);
        assert!(!applied.restarted && g.node(5).is_some());
        let applied = g.apply_update(&[core(2), node(9, "")]);
        assert!(applied.restarted);
        assert!(g.node(5).is_none() && g.node(9).is_some());
    }

    #[test]
    fn rejects_non_arrays() {
        assert!(matches!(Graph::from_dump("{}"), Err(Error::Parse(_))));
        assert!(matches!(Graph::from_dump("nope"), Err(Error::Parse(_))));
    }

    #[test]
    fn target_references() {
        assert_eq!(TargetRef::from_value(&Value::from(42)), Some(TargetRef::Serial(42)));
        assert_eq!(TargetRef::from_value(&Value::from("42")), Some(TargetRef::Serial(42)));
        assert_eq!(
            TargetRef::from_value(&Value::from("alsa_output.x")),
            Some(TargetRef::Name("alsa_output.x".into()))
        );
        assert_eq!(TargetRef::from_value(&Value::from("")), None);
    }

    #[test]
    fn perceptual_volume_is_the_cube_root() {
        let v = VolumeState { linear: 0.125, mute: false };
        assert!((v.perceptual() - 0.5).abs() < 1e-6);
    }
}
