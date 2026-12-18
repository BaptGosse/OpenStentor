//! A simulated computer for the demo mode: the engine's recorded samples, changed in memory by
//! a stand-in for `pw-metadata` and `wpctl`. The real PipeWire is never touched.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use openstentor_computer::Controller;
use openstentor_computer::apps::{AppIdentity, Direction};
use openstentor_computer::console::{PlaybackChannel, VENDOR_ID};
use openstentor_computer::demo::{BASIC, DYNAMIC};
use openstentor_computer::diagnosis::UsbDevice;
use openstentor_computer::graph::Graph;
use openstentor_computer::rules::{RuleStore, RuleTarget};
use openstentor_computer::tools::{CommandOutput, Runner, Tool, ToolReport, Tools};
use serde_json::{Value, json};

use super::{Backend, Polled};

const CONSOLE_DEVICE: u64 = 107;
const PLUGIN: &str = "libdeep_filter_ladspa.so";

/// What the demo computer shows, for the screenshots and the tests of every state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scenario {
    /// A console in dynamic multitrack mode with a few applications.
    #[default]
    Normal,
    /// The console is in basic stereo mode.
    Basic,
    /// The console's card uses a profile that hides its channels.
    Profile,
    /// No console on the computer.
    Absent,
    /// PipeWire's command line tools are not installed.
    Tools,
}

impl Scenario {
    pub fn parse(text: &str) -> Option<Scenario> {
        Some(match text {
            "normal" => Scenario::Normal,
            "basic" => Scenario::Basic,
            "profile" => Scenario::Profile,
            "absent" => Scenario::Absent,
            "tools" => Scenario::Tools,
            _ => return None,
        })
    }
}

/// The routing a person who just started would find useful.
pub fn seed_rules(store: &mut RuleStore) {
    let id = |name: &str| AppIdentity { name: Some(name.into()), binary: Some(name.into()), app_id: None };
    store.remember(
        &id("spotify"),
        Direction::Playback,
        RuleTarget::Playback { channel: PlaybackChannel::Music },
    );
    store.remember(
        &id("Discord"),
        Direction::Playback,
        RuleTarget::Playback { channel: PlaybackChannel::Chat },
    );
}

struct State {
    objects: Vec<Value>,
    hidden: Vec<Value>,
    generation: u64,
    next_id: u64,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(|p| p.into_inner())
}

fn id_of(object: &Value) -> u64 {
    object.get("id").and_then(Value::as_u64).unwrap_or(0)
}

fn kind_of(object: &Value) -> &str {
    object.get("type").and_then(Value::as_str).unwrap_or("").rsplit(':').next().unwrap_or("")
}

fn link_ends(object: &Value) -> Option<(u64, u64)> {
    let info = object.get("info")?;
    Some((info.get("output-node-id")?.as_u64()?, info.get("input-node-id")?.as_u64()?))
}

fn node_props(object: &Value) -> Option<&Value> {
    object.get("info")?.get("props")
}

impl State {
    fn node(&mut self, id: u64) -> Option<&mut Value> {
        self.objects.iter_mut().find(|o| kind_of(o) == "Node" && id_of(o) == id)
    }

    fn metadata(&mut self) -> Option<&mut Vec<Value>> {
        self.objects
            .iter_mut()
            .find(|o| kind_of(o) == "Metadata" && o["props"]["metadata.name"] == "default")
            .and_then(|o| o.get_mut("metadata"))
            .and_then(Value::as_array_mut)
    }

    fn default_node(&mut self, key: &str) -> Option<u64> {
        let name = self
            .metadata()?
            .iter()
            .find(|e| e["subject"] == 0 && e["key"] == key)
            .and_then(|e| e["value"]["name"].as_str().map(str::to_owned))?;
        self.objects
            .iter()
            .find(|o| kind_of(o) == "Node" && node_props(o).is_some_and(|p| p["node.name"] == name.as_str()))
            .map(id_of)
    }

    fn relink(&mut self, stream: u64, target: u64) {
        let playback = self
            .node(stream)
            .and_then(|n| {
                node_props(n).and_then(|p| p["media.class"].as_str().map(|c| c.starts_with("Stream/Output")))
            })
            .unwrap_or(true);
        self.objects.retain(|o| {
            kind_of(o) != "Link"
                || link_ends(o).is_none_or(|(out, input)| (if playback { out } else { input }) != stream)
        });
        let (output, input) = if playback { (stream, target) } else { (target, stream) };
        let id = self.next_id;
        self.next_id += 1;
        self.objects.push(json!({
            "id": id,
            "type": "PipeWire:Interface:Link",
            "info": {"output-node-id": output, "input-node-id": input, "state": "active"}
        }));
    }

    fn set_target(&mut self, stream: u64, key: &str, value: u64) {
        if let Some(entries) = self.metadata() {
            entries.retain(|e| !(e["subject"] == stream && e["key"] == key));
            entries.push(json!({"subject": stream, "key": key, "type": "Spa:Id", "value": value}));
        }
        if key == "target.node" {
            self.relink(stream, value);
        }
    }

    fn clear_target(&mut self, stream: u64, key: &str) {
        if let Some(entries) = self.metadata() {
            entries.retain(|e| !(e["subject"] == stream && e["key"] == key));
        }
        if key == "target.node" {
            let capture = self
                .node(stream)
                .and_then(|n| {
                    node_props(n)
                        .and_then(|p| p["media.class"].as_str().map(|c| c.starts_with("Stream/Input")))
                })
                .unwrap_or(false);
            let default =
                self.default_node(if capture { "default.audio.source" } else { "default.audio.sink" });
            if let Some(target) = default {
                self.relink(stream, target);
            }
        }
    }

    fn set_param(&mut self, node: u64, key: &str, value: Value) {
        if let Some(props) = self
            .node(node)
            .and_then(|n| n.get_mut("info"))
            .and_then(|i| i.get_mut("params"))
            .and_then(|p| p.get_mut("Props"))
            .and_then(Value::as_array_mut)
            .and_then(|list| list.first_mut())
        {
            props[key] = value;
        }
    }

    fn set_profile(&mut self, device: u64, index: u64) {
        let chosen = self
            .objects
            .iter()
            .find(|o| kind_of(o) == "Device" && id_of(o) == device)
            .and_then(|o| o["info"]["params"]["EnumProfile"].as_array())
            .and_then(|list| list.iter().find(|p| p["index"] == index).cloned());
        if let (Some(profile), Some(object)) =
            (chosen, self.objects.iter_mut().find(|o| kind_of(o) == "Device" && id_of(o) == device))
        {
            object["info"]["params"]["Profile"] = json!([profile]);
        }
        if device == CONSOLE_DEVICE && index != 0 {
            let back = std::mem::take(&mut self.hidden);
            self.objects.extend(back);
        }
    }

    fn hide_console(&mut self) {
        let console_nodes: Vec<u64> = self
            .objects
            .iter()
            .filter(|o| {
                kind_of(o) == "Node" && node_props(o).is_some_and(|p| p["device.id"] == CONSOLE_DEVICE)
            })
            .map(id_of)
            .collect();
        let (gone, kept): (Vec<Value>, Vec<Value>) =
            std::mem::take(&mut self.objects).into_iter().partition(|o| {
                (kind_of(o) == "Node" && console_nodes.contains(&id_of(o)))
                    || (kind_of(o) == "Link"
                        && link_ends(o)
                            .is_some_and(|(a, b)| console_nodes.contains(&a) || console_nodes.contains(&b)))
            });
        self.objects = kept;
        self.hidden = gone;
    }
}

fn podcast_player() -> [Value; 2] {
    [
        json!({
            "id": 640, "type": "PipeWire:Interface:Node",
            "info": {"state": "running", "props": {
                "media.class": "Stream/Output/Audio", "node.name": "Podcast Player", "object.serial": 1640,
                "media.name": "Episode", "application.name": "Podcast Player",
                "application.process.binary": "podcast-player", "application.process.id": 640,
                "node.autoconnect": true, "stream.is-live": true, "application.icon-name": "multimedia-audio-player"
            }, "params": {"Props": [{"volume": 0.512, "mute": false, "channelVolumes": [1.0, 1.0]}]}}
        }),
        json!({
            "id": 961, "type": "PipeWire:Interface:Link",
            "info": {"output-node-id": 640, "input-node-id": 530, "state": "active"}
        }),
    ]
}

/// The fixtures describe a Pro II; a Duo calls its USB outputs by its own product name.
fn fixture(scenario: Scenario, duo: bool) -> String {
    let text = if scenario == Scenario::Basic { BASIC } else { DYNAMIC };
    if duo { text.replace("RODECaster Pro II", "RODECaster Duo") } else { text.to_string() }
}

fn initial(scenario: Scenario, duo: bool) -> State {
    let objects: Vec<Value> = serde_json::from_str(&fixture(scenario, duo)).unwrap_or_default();
    let mut state = State { objects, hidden: Vec::new(), generation: 1, next_id: 2000 };
    state.objects.extend(podcast_player());
    match scenario {
        Scenario::Profile | Scenario::Absent => {
            state.hide_console();
            if scenario == Scenario::Profile
                && let Some(device) =
                    state.objects.iter_mut().find(|o| kind_of(o) == "Device" && id_of(o) == CONSOLE_DEVICE)
            {
                device["info"]["params"]["Profile"] =
                    json!([{"index": 0, "name": "off", "description": "Off"}]);
            } else {
                state.objects.retain(|o| !(kind_of(o) == "Device" && id_of(o) == CONSOLE_DEVICE));
                state.hidden.clear();
            }
        }
        _ => {}
    }
    state
}

/// Stands in for `pw-metadata` and `wpctl`.
struct DemoRunner {
    state: Arc<Mutex<State>>,
}

fn number(text: &str) -> Option<u64> {
    text.parse().ok()
}

impl Runner for DemoRunner {
    fn run(&self, program: &Path, args: &[String]) -> io::Result<CommandOutput> {
        let name = program.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut state = lock(&self.state);
        match (name.as_str(), args.as_slice()) {
            ("pw-metadata", ["-d", id, key]) => {
                if let Some(id) = number(id) {
                    state.clear_target(id, key);
                }
            }
            ("pw-metadata", [id, key, value, _]) => {
                if let (Some(id), Some(value)) = (number(id), number(value)) {
                    state.set_target(id, key, value);
                }
            }
            ("wpctl", ["set-volume", id, value]) => {
                if let (Some(id), Ok(v)) = (number(id), value.parse::<f64>()) {
                    state.set_param(id, "volume", json!(v * v * v));
                }
            }
            ("wpctl", ["set-mute", id, value]) => {
                if let Some(id) = number(id) {
                    state.set_param(id, "mute", json!(*value == "1"));
                }
            }
            ("wpctl", ["set-profile", device, index]) => {
                if let (Some(device), Some(index)) = (number(device), number(index)) {
                    state.set_profile(device, index);
                }
            }
            _ => {}
        }
        state.generation += 1;
        Ok(CommandOutput { status: Some(0), ..CommandOutput::default() })
    }
}

pub(crate) struct DemoBackend {
    state: Arc<Mutex<State>>,
    controller: Option<Controller>,
    scenario: Scenario,
    seen: u64,
    cache: Option<(u64, Graph)>,
    plugin: Option<PathBuf>,
    flipped: Instant,
}

impl DemoBackend {
    pub fn new(scenario: Scenario, duo: bool, dir: &Path) -> DemoBackend {
        let state = Arc::new(Mutex::new(initial(scenario, duo)));
        let controller = (scenario != Scenario::Tools).then(|| {
            Controller::with_runner(Tools::for_tests(), Arc::new(DemoRunner { state: state.clone() }))
        });
        let folder = dir.join("ladspa");
        let file = folder.join(PLUGIN);
        let plugin = (std::fs::create_dir_all(&folder).is_ok()
            && (file.exists() || std::fs::write(&file, b"").is_ok()))
        .then_some(file);
        DemoBackend {
            state,
            controller,
            scenario,
            seen: u64::MAX,
            cache: None,
            plugin,
            flipped: Instant::now(),
        }
    }
}

impl Backend for DemoBackend {
    fn poll(&mut self) -> Polled {
        if self.flipped.elapsed() > Duration::from_secs(6) {
            self.flipped = Instant::now();
            let mut state = lock(&self.state);
            let running = state
                .node(603)
                .and_then(|n| n["info"]["state"].as_str().map(|s| s == "running"))
                .unwrap_or(false);
            if let Some(node) = state.node(603) {
                node["info"]["state"] = json!(if running { "idle" } else { "running" });
            }
            state.generation += 1;
        }
        let generation = lock(&self.state).generation;
        let changed = generation != self.seen;
        self.seen = generation;
        Polled { changed, restarted: false }
    }

    fn graph(&mut self) -> Graph {
        if self.scenario == Scenario::Tools {
            return Graph::new();
        }
        let (generation, text) = {
            let state = lock(&self.state);
            (state.generation, Value::Array(state.objects.clone()).to_string())
        };
        if let Some((seen, graph)) = &self.cache
            && *seen == generation
        {
            return graph.clone();
        }
        let graph = Graph::from_dump(&text).unwrap_or_default();
        self.cache = Some((generation, graph.clone()));
        graph
    }

    fn controller(&self) -> Option<Controller> {
        self.controller.clone()
    }

    fn usb(&self) -> Vec<UsbDevice> {
        let product_id = match self.scenario {
            Scenario::Absent | Scenario::Tools => return Vec::new(),
            Scenario::Basic => 0x0037,
            _ => 0x0094,
        };
        vec![UsbDevice {
            name: "8-1.1".into(),
            vendor_id: VENDOR_ID,
            product_id,
            product: Some("Simulated console".into()),
        }]
    }

    fn tools(&self) -> Option<ToolReport> {
        (self.scenario == Scenario::Tools).then(|| ToolReport {
            found: Vec::new(),
            missing: vec![Tool::PwDump, Tool::PwMetadata, Tool::Wpctl],
            too_old: Vec::new(),
        })
    }

    fn noise_plugin(&self) -> Option<PathBuf> {
        self.plugin.clone()
    }
}
