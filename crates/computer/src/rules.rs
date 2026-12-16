//! Remembered routing: which console channel each application goes to.
//!
//! Rules are our own JSON file and are applied by OpenStentor when a stream appears. An
//! application is recognised by several traits so that a renamed or replaced binary
//! (`chrome (deleted)` after an update) still matches. A rule is applied once per stream: if the
//! user moves the stream afterwards, or the application keeps its own device, we leave it alone
//! and report instead of fighting.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::actions::Controller;
use crate::apps::{AppIdentity, Application, Destination, Direction, Overview, PinReason, Stream, normalise};
use crate::console::{CaptureChannel, ChannelRef, PlaybackChannel};
use crate::error::{Error, FileError};
use crate::graph::{Graph, NodeId, TargetRef};

/// Binaries shared by many unrelated programs; never enough to recognise an application alone.
const GENERIC_BINARIES: &[&str] = &[
    "electron",
    "java",
    "python",
    "python3",
    "node",
    "nodejs",
    "wine",
    "wine64",
    "winepreloader",
    "wine64preloader",
    "flatpak",
    "bwrap",
    "proton",
    "mono",
    "dotnet",
];

/// How strongly `app` matches `rule`: 0 for no match, higher for more certain.
pub fn match_score(rule: &AppIdentity, app: &AppIdentity) -> u32 {
    let same = |a: &Option<String>, b: &Option<String>| match (a, b) {
        (Some(a), Some(b)) => {
            let (a, b) = (normalise(a), normalise(b));
            !a.is_empty() && a == b
        }
        _ => false,
    };
    let mut score = 0;
    if let (Some(a), Some(b)) = (&rule.app_id, &app.app_id)
        && a.eq_ignore_ascii_case(b)
    {
        score += 4;
    }
    if same(&rule.name, &app.name) {
        score += 2;
    }
    if same(&rule.binary, &app.binary) {
        let generic =
            rule.binary.as_deref().is_some_and(|b| GENERIC_BINARIES.contains(&normalise(b).as_str()));
        if !generic {
            score += 1;
        }
    }
    score
}

/// Whether what is remembered for one of them applies to the other.
pub fn same_application(rule: &AppIdentity, app: &AppIdentity) -> bool {
    match_score(rule, app) > 0
}

/// Where a rule sends an application.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RuleTarget {
    /// A console playback channel.
    Playback { channel: PlaybackChannel },
    /// A console capture channel.
    Capture { channel: CaptureChannel },
    /// Any other device or source, by node name, such as a combined microphone source.
    Node { name: String },
}

impl RuleTarget {
    pub fn describe(&self) -> String {
        match self {
            RuleTarget::Playback { channel } => channel.display_name().to_owned(),
            RuleTarget::Capture { channel } => channel.display_name(),
            RuleTarget::Node { name } => name.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteRule {
    pub id: String,
    pub app: AppIdentity,
    pub direction: Direction,
    pub target: RuleTarget,
}

const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Document {
    version: u32,
    rules: Vec<RouteRule>,
}

/// The saved rules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleStore {
    rules: Vec<RouteRule>,
}

/// `$XDG_CONFIG_HOME/openstentor/computer-audio.json`, or under `~/.config`.
pub fn default_rules_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("openstentor").join("computer-audio.json"))
}

impl RuleStore {
    pub fn new() -> RuleStore {
        RuleStore::default()
    }

    pub fn rules(&self) -> &[RouteRule] {
        &self.rules
    }

    /// Reads the rules; a missing file is an empty store.
    pub fn load(path: &Path) -> Result<RuleStore, FileError> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(RuleStore::new()),
            Err(source) => return Err(FileError::Io { path: path.to_path_buf(), source }),
        };
        let doc: Document = serde_json::from_str(&text)
            .map_err(|source| FileError::Json { path: path.to_path_buf(), source })?;
        if doc.version > FORMAT_VERSION {
            return Err(FileError::UnsupportedVersion { path: path.to_path_buf(), found: doc.version });
        }
        Ok(RuleStore { rules: doc.rules })
    }

    /// Writes the rules atomically (a temporary file next to the target, then a rename).
    pub fn save(&self, path: &Path) -> Result<(), FileError> {
        let io = |source| FileError::Io { path: path.to_path_buf(), source };
        let doc = Document { version: FORMAT_VERSION, rules: self.rules.clone() };
        let text = serde_json::to_string_pretty(&doc)
            .map_err(|source| FileError::Json { path: path.to_path_buf(), source })?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let tmp = path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp).map_err(io)?;
        file.write_all(text.as_bytes()).map_err(io)?;
        file.write_all(b"\n").map_err(io)?;
        file.sync_all().map_err(io)?;
        std::fs::rename(&tmp, path).map_err(io)
    }

    /// Best rule for an application and direction.
    pub fn rule_for(&self, app: &AppIdentity, direction: Direction) -> Option<&RouteRule> {
        self.rules
            .iter()
            .filter(|r| r.direction == direction)
            .map(|r| (match_score(&r.app, app), r))
            .filter(|(score, _)| *score > 0)
            .max_by_key(|(score, _)| *score)
            .map(|(_, r)| r)
    }

    /// Remembers that `app` goes to `target`, replacing any rule that already matches it.
    pub fn remember(&mut self, app: &AppIdentity, direction: Direction, target: RuleTarget) -> &RouteRule {
        let existing = self
            .rules
            .iter()
            .enumerate()
            .filter(|(_, r)| r.direction == direction)
            .map(|(i, r)| (match_score(&r.app, app), i))
            .filter(|(score, _)| *score > 0)
            .max_by_key(|(score, _)| *score)
            .map(|(_, i)| i);
        match existing {
            Some(i) => {
                let rule = &mut self.rules[i];
                rule.target = target;
                rule.app.name = rule.app.name.take().or_else(|| app.name.clone());
                rule.app.binary = rule.app.binary.take().or_else(|| app.binary.clone());
                rule.app.app_id = rule.app.app_id.take().or_else(|| app.app_id.clone());
                &self.rules[i]
            }
            None => {
                let id = self.fresh_id(app, direction);
                self.rules.push(RouteRule { id, app: app.clone(), direction, target });
                &self.rules[self.rules.len() - 1]
            }
        }
    }

    /// Forgets a rule by id.
    pub fn forget(&mut self, id: &str) -> bool {
        let before = self.rules.len();
        self.rules.retain(|r| r.id != id);
        self.rules.len() != before
    }

    fn fresh_id(&self, app: &AppIdentity, direction: Direction) -> String {
        let base = [app.app_id.as_deref(), app.name.as_deref(), app.binary.as_deref()]
            .into_iter()
            .flatten()
            .map(normalise)
            .find(|n| !n.is_empty())
            .unwrap_or_else(|| "app".to_owned());
        let suffix = if direction == Direction::Playback { "out" } else { "in" };
        let mut id = format!("{base}-{suffix}");
        let mut n = 2;
        while self.rules.iter().any(|r| r.id == id) {
            id = format!("{base}-{suffix}-{n}");
            n += 1;
        }
        id
    }
}

/// A move the reconciler wants performed.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedMove {
    pub rule_id: String,
    pub app: String,
    pub stream: Stream,
    pub target: NodeId,
    pub target_label: String,
}

/// Why a rule could not be enforced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConflictReason {
    /// The stream refuses moves.
    Pinned(PinReason),
    /// The move was sent and the stream did not follow.
    Ignored,
}

/// An application that does not obey its rule; reported once, never retried in a loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub rule_id: String,
    pub app: String,
    pub node_id: NodeId,
    pub wanted: String,
    pub actual: String,
    pub reason: ConflictReason,
}

impl Conflict {
    /// Sentence for the user.
    pub fn message(&self) -> String {
        match &self.reason {
            ConflictReason::Pinned(PinReason::DontMove) => format!(
                "{} cannot be moved to {}: it asked not to be moved. Choose the device inside the application instead.",
                self.app, self.wanted
            ),
            ConflictReason::Pinned(PinReason::ClientTarget(device)) => format!(
                "{} keeps choosing its own device ({device}) and overrides OpenStentor. Pick {} in the application's audio settings.",
                self.app, self.wanted
            ),
            ConflictReason::Ignored => format!(
                "{} stays on {} although its rule says {}: it probably selects its own device. Pick {} in the application's audio settings.",
                self.app, self.actual, self.wanted, self.wanted
            ),
        }
    }
}

/// A rule whose target does not exist right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unresolved {
    pub rule_id: String,
    pub app: String,
    pub wanted: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub moves: Vec<PlannedMove>,
    pub conflicts: Vec<Conflict>,
    pub unresolved: Vec<Unresolved>,
}

#[derive(Clone, Copy, Debug)]
enum StreamState {
    Pending { attempts: u32, last: Instant },
    Satisfied,
    Reported,
}

/// Decides, from the live graph, which remembered rules to apply.
#[derive(Debug)]
pub struct Reconciler {
    states: HashMap<u64, StreamState>,
    /// How long to wait for a stream to follow a move before trying again.
    pub grace: Duration,
    /// Moves sent per stream before the application is reported as a conflict.
    pub max_attempts: u32,
}

impl Default for Reconciler {
    fn default() -> Self {
        Reconciler { states: HashMap::new(), grace: Duration::from_millis(1500), max_attempts: 2 }
    }
}

fn target_node(rule: &RouteRule, overview: &Overview, graph: &Graph) -> Option<(NodeId, String)> {
    let console = overview.console.as_ref();
    match &rule.target {
        RuleTarget::Playback { channel } => {
            console?.playback_node(*channel).map(|c| (c.node_id, channel.display_name().to_owned()))
        }
        RuleTarget::Capture { channel } => {
            console?.capture_node(*channel).map(|c| (c.node_id, channel.display_name()))
        }
        RuleTarget::Node { name } => {
            let node = graph.node_by_name(name)?;
            let fits = match rule.direction {
                Direction::Playback => node.is_sink(),
                Direction::Capture => node.is_source(),
            };
            fits.then(|| (node.id, node.label().to_owned()))
        }
    }
}

fn is_on(stream: &Stream, rule: &RouteRule, target: NodeId) -> bool {
    match (&stream.destination, &rule.target) {
        (Destination::Console(ChannelRef::Playback(a)), RuleTarget::Playback { channel }) => a == channel,
        (Destination::Console(ChannelRef::Capture(a)), RuleTarget::Capture { channel }) => a == channel,
        (Destination::Device { node_id, .. }, _) => *node_id == target,
        _ => false,
    }
}

fn describe_destination(stream: &Stream) -> String {
    match &stream.destination {
        Destination::Unlinked => "no device".to_owned(),
        Destination::Console(c) => c.display_name(),
        Destination::Device { description, .. } => description.clone(),
    }
}

fn declared_name(stream: &Stream, graph: &Graph) -> Option<String> {
    let target = stream.declared.as_ref()?;
    Some(match target {
        TargetRef::Name(n) => n.clone(),
        TargetRef::Serial(_) => graph.resolve(target)?.label().to_owned(),
    })
}

impl Reconciler {
    pub fn new() -> Reconciler {
        Reconciler::default()
    }

    /// Plans the moves for streams that match a rule and are not where it says.
    pub fn plan(&mut self, overview: &Overview, graph: &Graph, rules: &RuleStore, now: Instant) -> Plan {
        let mut plan = Plan::default();
        let mut seen = Vec::new();
        for app in &overview.applications {
            for stream in app.streams() {
                seen.push(stream.serial);
                let Some(rule) = rules.rule_for(&app.identity, stream.direction) else { continue };
                self.plan_stream(overview, graph, app, stream, rule, now, &mut plan);
            }
        }
        self.states.retain(|serial, _| seen.contains(serial));
        plan
    }

    #[allow(clippy::too_many_arguments)]
    fn plan_stream(
        &mut self,
        overview: &Overview,
        graph: &Graph,
        app: &Application,
        stream: &Stream,
        rule: &RouteRule,
        now: Instant,
        plan: &mut Plan,
    ) {
        let wanted = rule.target.describe();
        let Some((target, label)) = target_node(rule, overview, graph) else {
            plan.unresolved.push(Unresolved {
                rule_id: rule.id.clone(),
                app: app.display_name.clone(),
                wanted,
            });
            return;
        };
        if is_on(stream, rule, target) {
            self.states.insert(stream.serial, StreamState::Satisfied);
            return;
        }
        let conflict = |reason| Conflict {
            rule_id: rule.id.clone(),
            app: app.display_name.clone(),
            node_id: stream.node_id,
            wanted: label.clone(),
            actual: describe_destination(stream),
            reason,
        };
        let state = self.states.get(&stream.serial).copied();
        match state {
            Some(StreamState::Satisfied | StreamState::Reported) => {}
            None => {
                if let Some(pin) = &stream.pin {
                    plan.conflicts.push(conflict(ConflictReason::Pinned(pin.clone())));
                    self.states.insert(stream.serial, StreamState::Reported);
                } else {
                    plan.moves.push(planned(rule, app, stream, target, &label));
                    self.states.insert(stream.serial, StreamState::Pending { attempts: 1, last: now });
                }
            }
            Some(StreamState::Pending { attempts, last }) => {
                if now.saturating_duration_since(last) < self.grace {
                    return;
                }
                if attempts >= self.max_attempts {
                    let reason = match declared_name(stream, graph) {
                        Some(device) if stream.declared.is_some() => {
                            ConflictReason::Pinned(PinReason::ClientTarget(device))
                        }
                        _ => ConflictReason::Ignored,
                    };
                    plan.conflicts.push(conflict(reason));
                    self.states.insert(stream.serial, StreamState::Reported);
                } else {
                    plan.moves.push(planned(rule, app, stream, target, &label));
                    self.states
                        .insert(stream.serial, StreamState::Pending { attempts: attempts + 1, last: now });
                }
            }
        }
    }

    /// Forgets what happened to the streams, so that every rule applies again.
    pub fn reset(&mut self) {
        self.states.clear();
    }
}

fn planned(rule: &RouteRule, app: &Application, stream: &Stream, target: NodeId, label: &str) -> PlannedMove {
    PlannedMove {
        rule_id: rule.id.clone(),
        app: app.display_name.clone(),
        stream: stream.clone(),
        target,
        target_label: label.to_owned(),
    }
}

/// Sends the planned moves; each result says whether that move was accepted by the tools.
pub fn apply_plan(controller: &Controller, graph: &Graph, plan: &Plan) -> Vec<(String, Result<(), Error>)> {
    plan.moves
        .iter()
        .map(|m| (m.app.clone(), controller.move_stream(graph, &m.stream, m.target).map(|_| ())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::{RecordingRunner, Tools};
    use std::sync::Arc;

    fn id(name: &str, binary: &str) -> AppIdentity {
        AppIdentity { name: Some(name.into()), binary: Some(binary.into()), app_id: None }
    }

    #[test]
    fn matching_survives_renamed_and_deleted_binaries() {
        let rule = id("Google Chrome", "chrome");
        assert!(match_score(&rule, &id("Google Chrome", "chrome (deleted)")) >= 3);
        assert!(match_score(&rule, &id("Chrome PWA", "/opt/google/chrome/chrome (deleted)")) > 0);
        assert_eq!(match_score(&rule, &id("Firefox", "firefox")), 0);
        let discord = id("Discord", "Discord");
        assert!(match_score(&discord, &id("discord", "discord")) > 0);
    }

    #[test]
    fn generic_binaries_alone_do_not_match() {
        let rule = id("Some Game", "wine64-preloader");
        assert_eq!(match_score(&rule, &id("Other Game", "wine64-preloader")), 0);
        assert!(match_score(&rule, &id("Some Game", "wine64-preloader")) > 0);
        let electron = id("App One", "electron");
        assert_eq!(match_score(&electron, &id("App Two", "electron")), 0);
    }

    #[test]
    fn app_id_is_the_strongest_trait() {
        let rule =
            AppIdentity { name: Some("Old".into()), binary: None, app_id: Some("org.example.App".into()) };
        let app =
            AppIdentity { name: Some("New".into()), binary: None, app_id: Some("ORG.example.app".into()) };
        assert_eq!(match_score(&rule, &app), 4);
    }

    #[test]
    fn store_remembers_replaces_and_forgets() {
        let mut store = RuleStore::new();
        let chrome = id("Google Chrome", "chrome");
        let first = store
            .remember(&chrome, Direction::Playback, RuleTarget::Playback { channel: PlaybackChannel::Music })
            .id
            .clone();
        let again = store
            .remember(
                &id("Google Chrome", "chrome (deleted)"),
                Direction::Playback,
                RuleTarget::Playback { channel: PlaybackChannel::Game },
            )
            .id
            .clone();
        assert_eq!(first, again);
        assert_eq!(store.rules().len(), 1);
        assert_eq!(store.rules()[0].target, RuleTarget::Playback { channel: PlaybackChannel::Game });
        store.remember(&chrome, Direction::Capture, RuleTarget::Node { name: "mic".into() });
        assert_eq!(store.rules().len(), 2);
        assert!(store.forget(&first));
        assert!(!store.forget(&first));
    }

    #[test]
    fn store_round_trips_through_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("rules.json");
        assert_eq!(RuleStore::load(&path).unwrap(), RuleStore::new());
        let mut store = RuleStore::new();
        store.remember(
            &id("Discord", "Discord"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Chat },
        );
        store.remember(
            &id("OBS", "obs"),
            Direction::Capture,
            RuleTarget::Capture { channel: CaptureChannel::Fader(2) },
        );
        store.save(&path).unwrap();
        assert_eq!(RuleStore::load(&path).unwrap(), store);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"channel\": \"chat\"") && text.contains("\"kind\": \"capture\""));
    }

    #[test]
    fn store_rejects_garbage_and_newer_versions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rules.json");
        std::fs::write(&path, "nope").unwrap();
        assert!(matches!(RuleStore::load(&path), Err(FileError::Json { .. })));
        std::fs::write(&path, r#"{"version":99,"rules":[]}"#).unwrap();
        assert!(matches!(RuleStore::load(&path), Err(FileError::UnsupportedVersion { found: 99, .. })));
    }

    fn setup() -> (Graph, Overview) {
        let graph = Graph::from_dump(include_str!("../tests/fixtures/dynamic.json")).unwrap();
        let overview = Overview::from_graph(&graph);
        (graph, overview)
    }

    #[test]
    fn plans_a_move_once_and_leaves_satisfied_streams_alone() {
        let (graph, overview) = setup();
        let mut rules = RuleStore::new();
        rules.remember(
            &id("spotify", "spotify"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Music },
        );
        rules.remember(
            &id("Discord", "Discord"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Chat },
        );
        let mut rec = Reconciler::new();
        let t0 = Instant::now();
        let plan = rec.plan(&overview, &graph, &rules, t0);
        assert_eq!(plan.moves.len(), 1, "{plan:?}");
        assert_eq!(plan.moves[0].app, "spotify");
        assert_eq!(plan.moves[0].target_label, "Music");
        let again = rec.plan(&overview, &graph, &rules, t0 + Duration::from_millis(100));
        assert!(again.moves.is_empty() && again.conflicts.is_empty());
    }

    #[test]
    fn a_stream_that_never_follows_is_reported_once() {
        let (graph, overview) = setup();
        let mut rules = RuleStore::new();
        rules.remember(
            &id("spotify", "spotify"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Music },
        );
        let mut rec = Reconciler::new();
        let t0 = Instant::now();
        assert_eq!(rec.plan(&overview, &graph, &rules, t0).moves.len(), 1);
        assert_eq!(rec.plan(&overview, &graph, &rules, t0 + Duration::from_secs(2)).moves.len(), 1);
        let third = rec.plan(&overview, &graph, &rules, t0 + Duration::from_secs(4));
        assert!(third.moves.is_empty());
        assert_eq!(third.conflicts.len(), 1);
        assert_eq!(third.conflicts[0].reason, ConflictReason::Ignored);
        assert!(third.conflicts[0].message().contains("Music"));
        let fourth = rec.plan(&overview, &graph, &rules, t0 + Duration::from_secs(9));
        assert!(fourth.moves.is_empty() && fourth.conflicts.is_empty());
    }

    #[test]
    fn pinned_streams_are_reported_without_a_move() {
        let (graph, overview) = setup();
        let mut rules = RuleStore::new();
        rules.remember(
            &id("Pinned Recorder", "pinned-recorder"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Game },
        );
        let mut rec = Reconciler::new();
        let plan = rec.plan(&overview, &graph, &rules, Instant::now());
        assert!(plan.moves.is_empty());
        assert_eq!(plan.conflicts[0].reason, ConflictReason::Pinned(PinReason::DontMove));
        assert!(plan.conflicts[0].message().contains("asked not to be moved"));
    }

    #[test]
    fn missing_targets_are_unresolved_not_errors() {
        let graph = Graph::from_dump(include_str!("../tests/fixtures/basic.json")).unwrap();
        let overview = Overview::from_graph(&graph);
        let mut rules = RuleStore::new();
        rules.remember(
            &id("spotify", "spotify"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Music },
        );
        let plan = Reconciler::new().plan(&overview, &graph, &rules, Instant::now());
        assert!(plan.moves.is_empty());
        assert_eq!(plan.unresolved.len(), 1);
        assert_eq!(plan.unresolved[0].wanted, "Music");
    }

    #[test]
    fn user_moves_after_the_first_application_are_respected() {
        let (graph, overview) = setup();
        let mut rules = RuleStore::new();
        rules.remember(
            &id("spotify", "spotify"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::System },
        );
        let mut rec = Reconciler::new();
        let t0 = Instant::now();
        assert!(rec.plan(&overview, &graph, &rules, t0).moves.is_empty());
        rules.remember(
            &id("spotify", "spotify"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Music },
        );
        let later = rec.plan(&overview, &graph, &rules, t0 + Duration::from_secs(1));
        assert!(later.moves.is_empty() && later.conflicts.is_empty());
        rec.reset();
        assert_eq!(rec.plan(&overview, &graph, &rules, t0 + Duration::from_secs(2)).moves.len(), 1);
    }

    #[test]
    fn apply_sends_the_move_through_the_controller() {
        let (graph, overview) = setup();
        let mut rules = RuleStore::new();
        rules.remember(
            &id("spotify", "spotify"),
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Music },
        );
        let plan = Reconciler::new().plan(&overview, &graph, &rules, Instant::now());
        let runner = Arc::new(RecordingRunner::new());
        let controller = Controller::with_runner(Tools::for_tests(), runner.clone());
        let results = apply_plan(&controller, &graph, &plan);
        assert!(results[0].1.is_ok());
        assert!(runner.lines()[0].contains("target.object"));
    }
}
