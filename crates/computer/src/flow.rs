//! Signal flow over the whole graph: feedback loops and hand-made equivalents of a combined source.
//!
//! Edges come in two kinds of certainty. Links and the pass-through inside a PipeWire module
//! (loopback, filter, combine) are certain. Two hops depend on what the console or an application
//! does with the audio, which PipeWire cannot tell: an application may play what it records, and
//! the console may route a playback channel into any capture channel. Loops that need such a hop
//! are reported as possible.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use openstentor_i18n::tr;

use crate::apps::Overview;
use crate::console::{CaptureChannel, ChannelRef, Console};
use crate::graph::{Graph, Node, NodeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certainty {
    /// Every hop is a link or a module: the loop exists as soon as the source is enabled.
    Certain,
    /// The loop needs an application or the console to route the audio back.
    Possible,
}

/// A feedback loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopFinding {
    pub certainty: Certainty,
    /// Names along the loop, starting and ending on the same element.
    pub path: Vec<String>,
    /// The loop goes through the source being added.
    pub involves_new_source: bool,
}

impl LoopFinding {
    pub fn message(&self) -> String {
        let path = self.path.join(" -> ");
        match (self.certainty, self.involves_new_source) {
            (Certainty::Certain, true) => {
                tr!("Enabling this source would create a feedback loop: {path}.", path = path)
            }
            (Certainty::Certain, false) => {
                tr!("The audio graph already contains a feedback loop: {path}.", path = path)
            }
            (Certainty::Possible, _) => tr!(
                "Feedback is possible if the console sends the playback channel back to a channel used by this source: {path}.",
                path = path
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Link,
    Module,
    App,
    Console,
    Assumed,
}

impl Edge {
    fn certain(self) -> bool {
        matches!(self, Edge::Link | Edge::Module)
    }
}

struct Flow {
    labels: Vec<String>,
    adjacency: Vec<Vec<(usize, Edge)>>,
    by_node: HashMap<NodeId, usize>,
}

impl Flow {
    fn vertex(&mut self, label: String) -> usize {
        self.labels.push(label);
        self.adjacency.push(Vec::new());
        self.labels.len() - 1
    }

    fn edge(&mut self, from: usize, to: usize, kind: Edge) {
        if from != to && !self.adjacency[from].contains(&(to, kind)) {
            self.adjacency[from].push((to, kind));
        }
    }

    fn of_node(&self, id: NodeId) -> Option<usize> {
        self.by_node.get(&id).copied()
    }

    /// Shortest cycle through `start` using edges accepted by `allow`, avoiding `banned` vertices.
    fn cycle_through(
        &self,
        start: usize,
        allow: impl Fn(Edge) -> bool,
        banned: &HashSet<usize>,
    ) -> Option<Vec<usize>> {
        let mut parent: HashMap<usize, usize> = HashMap::new();
        let mut queue = VecDeque::from([start]);
        let mut seen = HashSet::from([start]);
        while let Some(v) = queue.pop_front() {
            for &(next, kind) in &self.adjacency[v] {
                if !allow(kind) || banned.contains(&next) {
                    continue;
                }
                if next == start {
                    let mut path = Vec::new();
                    let mut at = v;
                    while at != start {
                        path.push(at);
                        at = parent[&at];
                    }
                    path.push(start);
                    path.reverse();
                    path.push(start);
                    return Some(path);
                }
                if seen.insert(next) {
                    parent.insert(next, v);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

fn is_stream_input(node: &Node) -> bool {
    node.media_class.starts_with("Stream/Input")
}

fn build(graph: &Graph, overview: &Overview) -> Flow {
    let mut flow = Flow { labels: Vec::new(), adjacency: Vec::new(), by_node: HashMap::new() };
    for node in graph.nodes() {
        let v = flow.vertex(node.label().to_owned());
        flow.by_node.insert(node.id, v);
    }
    for link in graph.links() {
        if let (Some(a), Some(b)) = (flow.of_node(link.output_node), flow.of_node(link.input_node)) {
            flow.edge(a, b, Edge::Link);
        }
    }
    let mut groups: HashMap<&str, Vec<&Node>> = HashMap::new();
    for node in graph.nodes() {
        if let Some(g) = node.link_group() {
            groups.entry(g).or_default().push(node);
        }
    }
    for members in groups.values() {
        for input in members.iter().filter(|n| is_stream_input(n)) {
            for other in members.iter().filter(|n| !is_stream_input(n)) {
                if let (Some(a), Some(b)) = (flow.of_node(input.id), flow.of_node(other.id)) {
                    flow.edge(a, b, Edge::Module);
                }
            }
        }
    }
    for app in &overview.applications {
        for capture in &app.capture {
            for playback in &app.playback {
                if let (Some(a), Some(b)) = (flow.of_node(capture.node_id), flow.of_node(playback.node_id)) {
                    flow.edge(a, b, Edge::App);
                }
            }
        }
    }
    if let Some(console) = &overview.console {
        for sink in &console.playback {
            for source in &console.capture {
                if let (Some(a), Some(b)) = (flow.of_node(sink.node_id), flow.of_node(source.node_id)) {
                    flow.edge(a, b, Edge::Console);
                }
            }
        }
    }
    flow
}

/// A source about to be added, as far as loop detection is concerned.
#[derive(Clone, Debug)]
pub struct PlannedSource {
    pub name: String,
    /// Console capture channels it mixes.
    pub inputs: Vec<CaptureChannel>,
}

/// Looks for loops in the current graph and in the graph with `planned` added.
pub fn find_loops(graph: &Graph, planned: Option<&PlannedSource>) -> Vec<LoopFinding> {
    let overview = Overview::from_graph(graph);
    let mut flow = build(graph, &overview);
    let mut findings = Vec::new();

    let mut reported: Vec<BTreeSet<usize>> = Vec::new();
    for v in 0..flow.labels.len() {
        if let Some(cycle) = flow.cycle_through(v, Edge::certain, &HashSet::new()) {
            let set: BTreeSet<usize> = cycle.iter().copied().collect();
            if !reported.contains(&set) {
                findings.push(LoopFinding {
                    certainty: Certainty::Certain,
                    path: cycle.iter().map(|&i| flow.labels[i].clone()).collect(),
                    involves_new_source: false,
                });
                reported.push(set);
            }
        }
    }

    if let (Some(planned), Some(console)) = (planned, &overview.console) {
        findings.extend(planned_loops(&mut flow, console, &overview, planned));
    }
    findings
}

fn planned_loops(
    flow: &mut Flow,
    console: &Console,
    overview: &Overview,
    planned: &PlannedSource,
) -> Vec<LoopFinding> {
    let source = flow.vertex(planned.name.clone());
    for channel in &planned.inputs {
        if let Some(node) = console.capture_node(*channel).and_then(|c| flow.of_node(c.node_id)) {
            flow.edge(node, source, Edge::Module);
        }
    }
    for app in &overview.applications {
        for capture in &app.capture {
            if let Some(v) = flow.of_node(capture.node_id) {
                flow.edge(source, v, Edge::Assumed);
            }
        }
    }
    let mut findings = Vec::new();
    let mut banned: HashSet<usize> = HashSet::new();
    while let Some(cycle) = flow.cycle_through(source, |_| true, &banned) {
        let certain = flow.adjacency_kinds(&cycle).iter().all(|k| k.certain());
        findings.push(LoopFinding {
            certainty: if certain { Certainty::Certain } else { Certainty::Possible },
            path: cycle.iter().map(|&i| flow.labels[i].clone()).collect(),
            involves_new_source: true,
        });
        match cycle.get(1) {
            Some(&first_hop) => banned.insert(first_hop),
            None => break,
        };
    }
    findings
}

impl Flow {
    fn adjacency_kinds(&self, path: &[usize]) -> Vec<Edge> {
        path.windows(2)
            .filter_map(|w| self.adjacency[w[0]].iter().find(|(to, _)| *to == w[1]).map(|(_, k)| *k))
            .collect()
    }
}

/// An existing virtual source that mixes console channels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingSource {
    pub node_id: NodeId,
    pub node_name: String,
    pub description: String,
    /// Channels that reach it through a filter (noise reduction).
    pub filtered: BTreeSet<CaptureChannel>,
    /// Channels that reach it directly.
    pub unfiltered: BTreeSet<CaptureChannel>,
    /// Other sound inputs of the computer that reach it, by the name people see, and whether they go
    /// through a filter.
    pub strangers: BTreeSet<(String, bool)>,
    /// Sources that one of its parts asks for and that are not there: the system gave that part another
    /// input, or none.
    pub missing: BTreeSet<String>,
    /// Created by OpenStentor (its name starts with `openstentor_`).
    pub ours: bool,
}

impl ExistingSource {
    /// Whether it already provides filtered `mics` and unfiltered `pads`.
    ///
    /// With `needs_filter` false, microphones may arrive filtered or not.
    pub fn covers(&self, mics: &[CaptureChannel], pads: &[CaptureChannel], needs_filter: bool) -> bool {
        let mic_ok =
            mics.iter().all(|m| self.filtered.contains(m) || (!needs_filter && self.unfiltered.contains(m)));
        let pad_ok = pads.iter().all(|p| self.unfiltered.contains(p));
        !mics.is_empty() && mic_ok && pad_ok
    }
}

/// The source a capture stream asks for by name, when no node has that name. The session manager's own
/// streams do not count: the one of a Bluetooth headset waits for a microphone that only exists during
/// a call.
fn lost_target(graph: &Graph, stream: &Node) -> Option<String> {
    if stream.props.str("media.class").is_some_and(|class| class.ends_with("/Internal")) {
        return None;
    }
    let name = stream.props.str("target.object").filter(|n| n.parse::<u64>().is_err())?;
    graph.node_by_name(name).is_none().then(|| name.to_owned())
}

/// Finds the virtual sources that mix console capture channels, following the graph upstream, and those
/// that would if what they ask for were there.
pub fn find_existing_sources(graph: &Graph) -> Vec<ExistingSource> {
    let console = Console::detect(graph);
    let Some(console) = console else { return Vec::new() };
    let mut out = Vec::new();
    for node in graph.nodes().filter(|n| n.is_source() && n.device_id().is_none()) {
        let mut filtered = BTreeSet::new();
        let mut unfiltered = BTreeSet::new();
        let (mut strangers, mut missing) = (BTreeSet::new(), BTreeSet::new());
        let mut seen: HashSet<(NodeId, bool)> = HashSet::new();
        let mut stack = vec![(node.id, false)];
        while let Some((id, through_filter)) = stack.pop() {
            if !seen.insert((id, through_filter)) {
                continue;
            }
            if let Some(ChannelRef::Capture(channel)) = console.channel_of_node(id) {
                if through_filter {
                    filtered.insert(channel)
                } else {
                    unfiltered.insert(channel)
                };
                continue;
            }
            for up in graph.upstream(id) {
                stack.push((up, through_filter));
            }
            let Some(current) = graph.node(id) else { continue };
            if id != node.id && current.is_source() && current.device_id().is_some() {
                strangers.insert((current.label().to_owned(), through_filter));
            }
            if is_stream_input(current) {
                missing.extend(lost_target(graph, current));
            }
            if let Some(group) = current.link_group()
                && !is_stream_input(current)
            {
                let is_filter = group.starts_with("filter-chain");
                for peer in graph.nodes().filter(|n| n.link_group() == Some(group) && is_stream_input(n)) {
                    stack.push((peer.id, through_filter || is_filter));
                }
            }
        }
        if !filtered.is_empty() || !unfiltered.is_empty() || !missing.is_empty() {
            out.push(ExistingSource {
                node_id: node.id,
                node_name: node.name.clone(),
                description: node.label().to_owned(),
                filtered,
                unfiltered,
                strangers,
                missing,
                ours: node.name.starts_with("openstentor_"),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn dynamic() -> Graph {
        Graph::from_dump(include_str!("../tests/fixtures/dynamic.json")).unwrap()
    }

    #[test]
    fn the_recorded_graph_has_no_certain_loop() {
        let loops = find_loops(&dynamic(), None);
        assert!(loops.is_empty(), "{loops:?}");
    }

    #[test]
    fn a_planned_source_that_the_chat_app_may_feed_back_is_a_possible_loop() {
        let planned = PlannedSource {
            name: "new source".into(),
            inputs: vec![CaptureChannel::Fader(1), CaptureChannel::VirtualFader(2)],
        };
        let loops = find_loops(&dynamic(), Some(&planned));
        assert!(!loops.is_empty());
        assert!(loops.iter().all(|l| l.certainty == Certainty::Possible && l.involves_new_source));
        assert!(loops.iter().any(|l| l.path.iter().any(|p| p == "Discord")), "{loops:?}");
        assert!(loops[0].message().contains("Feedback is possible"));
    }

    #[test]
    fn a_loopback_feeding_its_own_source_is_a_certain_loop() {
        let text = include_str!("../tests/fixtures/dynamic.json");
        let mut objects: Vec<Value> = serde_json::from_str(text).unwrap();
        let node = |id: u32, class: &str, name: &str, group: &str| {
            serde_json::json!({"id": id, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {
                "media.class": class, "node.name": name, "node.link-group": group, "object.serial": id + 1000}}})
        };
        let link = |id: u32, from: u32, to: u32| serde_json::json!({"id": id, "type": "PipeWire:Interface:Link", "info": {"output-node-id": from, "input-node-id": to, "state": "active"}});
        objects.push(node(800, "Audio/Source", "mix", "combine-source-x"));
        objects.push(node(801, "Stream/Input/Audio", "mix.in", "combine-source-x"));
        objects.push(node(802, "Stream/Input/Audio", "loop.in", "loopback-x"));
        objects.push(node(803, "Stream/Output/Audio", "loop.out", "loopback-x"));
        objects.push(link(810, 800, 802));
        objects.push(link(811, 803, 801));
        let graph = Graph::from_dump(&serde_json::to_string(&objects).unwrap()).unwrap();
        let loops = find_loops(&graph, None);
        assert_eq!(loops.len(), 1, "{loops:?}");
        assert_eq!(loops[0].certainty, Certainty::Certain);
        assert!(!loops[0].involves_new_source);
        assert_eq!(loops[0].path.first(), loops[0].path.last());
        assert!(loops[0].message().contains("already contains a feedback loop"));
    }

    /// The graph of a hand-made source whose microphones are gone: the filter asks for a source that is
    /// not there, and the system gave it another sound card.
    fn without_its_microphones() -> Graph {
        let text = include_str!("../tests/fixtures/dynamic.json");
        let mut objects: Vec<Value> = serde_json::from_str(text).unwrap();
        let known = dynamic();
        let micros = known.node_by_name("Micros").expect("Micros").id;
        let filter = known.downstream(micros)[0];
        let goes = |o: &Value| {
            let ends = ["output-node-id", "input-node-id"].map(|k| o["info"][k].as_u64());
            o["id"].as_u64() == Some(u64::from(micros)) || ends.contains(&Some(u64::from(micros)))
        };
        objects.retain(|o| !goes(o));
        for object in &mut objects {
            if object["id"].as_u64() == Some(u64::from(filter)) {
                object["info"]["props"]["target.object"] = serde_json::json!("Micros");
            }
        }
        objects.push(serde_json::json!({"id": 900, "type": "PipeWire:Interface:Node", "info": {
            "state": "running", "props": {"media.class": "Audio/Source", "node.name": "alsa_input.turntable",
            "node.description": "Turntable", "device.id": 901, "object.serial": 1900}}}));
        objects.push(serde_json::json!({"id": 902, "type": "PipeWire:Interface:Link", "info": {
            "output-node-id": 900, "input-node-id": filter, "state": "active"}}));
        Graph::from_dump(&serde_json::to_string(&objects).unwrap()).unwrap()
    }

    #[test]
    fn a_source_that_lost_its_microphones_says_which_one_it_asks_for_and_what_it_hears_instead() {
        let sources = find_existing_sources(&without_its_microphones());
        let combined = sources.iter().find(|s| s.node_name == "MicrosPads").expect("MicrosPads");
        assert!(combined.filtered.is_empty());
        assert_eq!(combined.unfiltered, BTreeSet::from([CaptureChannel::VirtualFader(2)]));
        assert_eq!(combined.missing, BTreeSet::from(["Micros".to_owned()]));
        assert!(combined.strangers.contains(&("Turntable".to_owned(), true)), "{combined:?}");
        let whole = find_existing_sources(&dynamic());
        assert!(whole.iter().all(|s| s.missing.is_empty()), "{whole:?}");
    }

    #[test]
    fn finds_the_hand_made_filtered_mics_plus_pads_source() {
        let sources = find_existing_sources(&dynamic());
        let combined = sources.iter().find(|s| s.node_name == "MicrosPads").expect("MicrosPads");
        let faders: BTreeSet<_> = (1..=3).map(CaptureChannel::Fader).collect();
        assert_eq!(combined.filtered, faders);
        assert_eq!(combined.unfiltered, BTreeSet::from([CaptureChannel::VirtualFader(2)]));
        assert!(!combined.ours);
        assert!(combined.covers(&[CaptureChannel::Fader(1)], &[CaptureChannel::VirtualFader(2)], true));
        assert!(!combined.covers(&[CaptureChannel::Fader(4)], &[CaptureChannel::VirtualFader(2)], true));
        assert!(!combined.covers(&[CaptureChannel::Fader(1)], &[CaptureChannel::VirtualFader(1)], true));
        let micros = sources.iter().find(|s| s.node_name == "Micros").expect("Micros");
        assert!(micros.filtered.is_empty());
        assert!(!micros.covers(&[CaptureChannel::Fader(1)], &[], true));
        assert!(micros.covers(&[CaptureChannel::Fader(1)], &[], false));
    }
}
