//! The computer side of the console: which application plays on which console channel, what
//! each application listens to, combined microphone sources, and what is wrong in between.
//!
//! Everything runs in its own thread, like the connection worker: the interface sends a
//! [`Command`] and receives typed [`Update`]s. The thread follows PipeWire with the engine's
//! monitor, applies the remembered rules (only when the user made some) and never writes
//! anything else without a command. The demo mode replaces PipeWire by a simulated computer.

use openstentor_i18n::tr;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_computer::actions::Controller;
use openstentor_computer::apps::AppIdentity;
use openstentor_computer::apps::{Application, Direction, Overview, PinReason};
use openstentor_computer::combined::{
    self, Approved, Check, CombinedSourceRecipe, NoiseReduction, Overrides,
};
use openstentor_computer::console::{CaptureChannel, ChannelRef, PlaybackChannel};
use openstentor_computer::diagnosis::{self, Finding, Severity, UsbDevice};
use openstentor_computer::flow;
use openstentor_computer::graph::{Graph, NodeId};
use openstentor_computer::guest::{self, Previous};
use openstentor_computer::presets;
use openstentor_computer::rules::{
    Conflict, Reconciler, RuleStore, RuleTarget, apply_plan, same_application,
};
use openstentor_computer::sounds;
use openstentor_computer::tools::ToolReport;

use crate::channel_sources::{self, Offering};
use crate::meters::{self, Capture, Source as MeterSource};

mod demo;
mod icons;
mod snapshot;

pub use demo::Scenario;
pub use icons::IconImage;

/// How long changes are gathered before the interface is told, so that a burst is one update.
const SETTLE: Duration = Duration::from_millis(90);
/// How often commands and PipeWire events are looked at.
const TICK: Duration = Duration::from_millis(40);
/// Name of the file of the remembered applications, in the settings folder of a console.
pub const RULES_FILE: &str = "computer-audio.json";
/// The command that makes PipeWire read its configuration again. Offered to copy, never run.
pub const RESTART_COMMAND: &str = "systemctl --user restart pipewire pipewire-pulse wireplumber";
/// How often the console's sound input is looked at while its channels are offered.
const OFFER_EVERY: Duration = Duration::from_secs(3);

/// The console channel an application plays on, or the computer's other outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Other,
    Channel(PlaybackChannel),
}

impl Lane {
    /// 0 for the other outputs, then 1 to 6 in the console's order.
    pub fn index(self) -> usize {
        match self {
            Lane::Other => 0,
            Lane::Channel(c) => 1 + PlaybackChannel::ALL.iter().position(|x| *x == c).unwrap_or(0),
        }
    }

    pub fn from_index(index: usize) -> Option<Lane> {
        match index {
            0 => Some(Lane::Other),
            n => PlaybackChannel::ALL.get(n - 1).copied().map(Lane::Channel),
        }
    }
}

/// An application that plays sound.
#[derive(Clone, Debug, PartialEq)]
pub struct AppView {
    pub key: String,
    pub name: String,
    /// The process its sound comes from, and what it is called by the system: they tell its song.
    pub process: Option<u32>,
    pub known_as: Vec<String>,
    /// The line is about one sound of the application, the others have their own.
    pub apart: bool,
    pub icon: Option<Arc<IconImage>>,
    pub lane: Lane,
    /// Where it plays when it is not on the console: the device's name.
    pub device: String,
    pub active: bool,
    /// Volume on the scale volume controls show, 1.0 being 100 %.
    pub volume: Option<f32>,
    pub muted: bool,
    pub streams: usize,
    pub node: NodeId,
    /// Channel it is sent to whenever it appears, when the user asked for that.
    pub remembered: Option<PlaybackChannel>,
    pub rule_id: Option<String>,
    /// Why it cannot be moved from here, with the place to change it.
    pub own_device: Option<String>,
    /// A remembered rule it does not obey.
    pub conflict: Option<String>,
    /// Its streams are not all on the same channel.
    pub split: bool,
    pub kind: &'static str,
}

/// What a capture stream can listen to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SourceId {
    /// Whatever the system picks as its default input.
    Default,
    Console(CaptureChannel),
    /// A source that is not the console's own, by node name.
    Node(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    /// A virtual channel made in OpenStentor.
    Virtual,
    Default,
    Combined,
    Chat,
    Main,
    Fader,
    Device,
}

/// One entry of the list every capture application chooses from.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceChoice {
    pub id: SourceId,
    pub name: String,
    /// What it carries, in plain words.
    pub detail: String,
    pub kind: SourceKind,
    pub recommended: bool,
    /// Why it does not carry what its name says, or empty.
    pub trouble: String,
}

/// An application that listens to a source.
#[derive(Clone, Debug, PartialEq)]
pub struct ListenView {
    pub key: String,
    pub name: String,
    pub icon: Option<Arc<IconImage>>,
    pub active: bool,
    /// Index in [`ComputerState::sources`] of what it listens to now.
    pub current: Option<usize>,
    /// What it listens to now, in words, when it is not in the list.
    pub listening: String,
    pub explanation: String,
    /// Something the user probably does not want, such as a call that hears the music.
    pub warning: Option<String>,
    /// The source remembered for it, as a name.
    pub remembered: Option<String>,
    pub rule_id: Option<String>,
    /// Streams, node and kind, for the advanced view.
    pub detail: String,
    pub own_device: Option<String>,
    /// A better source than the current one, as an index in the list.
    pub suggestion: Option<usize>,
    pub suggestion_text: String,
    pub kind: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Ok,
    Info,
    Success,
    Warning,
    Error,
}

impl From<Severity> for Level {
    fn from(s: Severity) -> Level {
        match s {
            Severity::Ok => Level::Ok,
            Severity::Info => Level::Info,
            Severity::Warning => Level::Warning,
            Severity::Error => Level::Error,
        }
    }
}

/// What the user can do about a finding, beyond reading it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindingAction {
    /// Select the card profile that exposes the console's channels.
    SwitchProfile,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FindingView {
    pub level: Level,
    pub title: String,
    pub fix: Option<String>,
    pub action: Option<FindingAction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuleView {
    pub id: String,
    pub app: String,
    pub playback: bool,
    pub target: String,
    /// Empty when the rule can be followed now.
    pub problem: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombinedStatus {
    NotInstalled,
    PendingRestart,
    Active,
    RemovalPending,
    MadeByUser,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombinedView {
    pub slug: String,
    pub name: String,
    pub summary: String,
    pub status: CombinedStatus,
    pub status_text: String,
    pub path: String,
    /// A source the user made, which OpenStentor only recognises.
    pub recognised: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetView {
    pub id: String,
    pub name: String,
    pub description: String,
}

/// An application that can take part in a call with a remote guest.
#[derive(Clone, Debug, PartialEq)]
pub struct GuestApp {
    pub key: String,
    pub name: String,
    pub icon: Option<Arc<IconImage>>,
    /// A web browser, which is where a VDO.Ninja link is opened.
    pub browser: bool,
    pub active: bool,
    /// It plays on Chat and listens to USB 1 chat, and is remembered for it.
    pub routed: bool,
}

/// The console as the computer sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleView {
    pub mode: String,
    pub routing: bool,
    pub profile: String,
    /// Channels PipeWire lists, which can receive an application.
    pub available: Vec<PlaybackChannel>,
    /// The name each of them has in PipeWire, which a sound is aimed at.
    pub nodes: Vec<(PlaybackChannel, String)>,
}

/// The channels offered to other software, as the page lists them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfferView {
    pub on: bool,
    pub rows: Vec<channel_sources::Row>,
    /// The console's multitrack input is not there.
    pub waiting: bool,
}

/// Everything the page shows, rebuilt whenever the computer's audio changes.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputerState {
    /// PipeWire answers.
    pub connected: bool,
    /// A tool the integration needs is missing.
    pub tools_missing: bool,
    pub console: Option<ConsoleView>,
    pub playback: Vec<AppView>,
    pub listeners: Vec<ListenView>,
    pub sources: Vec<SourceChoice>,
    pub findings: Vec<FindingView>,
    pub rules: Vec<RuleView>,
    pub combined: Vec<CombinedView>,
    pub presets: Vec<PresetView>,
    pub guests: Vec<GuestApp>,
    pub default_output: String,
    pub default_input: String,
    /// The noise reduction plugin, when it is installed.
    pub noise_plugin: Option<String>,
    pub config_dir: String,
    pub demo: bool,
}

/// A suggested routing, shown before it is applied.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetPreview {
    pub id: String,
    pub name: String,
    pub description: String,
    pub moves: Vec<PreviewRow>,
    pub skipped: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviewRow {
    pub app: String,
    pub kind: &'static str,
    pub channel: PlaybackChannel,
    pub already_there: bool,
}

/// What the user chose in the combined source form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeRequest {
    pub microphones: Vec<CaptureChannel>,
    pub pads: Vec<CaptureChannel>,
    pub noise_reduction: bool,
}

/// Outcome of the checks of a combined source, nothing written.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeCheck {
    pub request: RecipeRequest,
    pub name: String,
    pub summary: String,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
    /// A source that already does the job: name and node.
    pub equivalent: Option<(String, String)>,
    pub path: String,
    pub contents: String,
    pub usage: String,
    pub replaces: bool,
}

impl RecipeCheck {
    /// Nothing but an equivalent source stands in the way, which the user may override.
    pub fn installable(&self) -> bool {
        self.blockers.is_empty()
    }
}

/// A source was written to disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub name: String,
    pub path: String,
    pub restart_command: String,
}

pub enum Command {
    /// Sends every stream of an application to a channel; `None` gives the default output back.
    Move {
        key: String,
        to: Option<PlaybackChannel>,
    },
    /// Gives each sound of an application its own line, or puts them together again.
    Separate {
        key: String,
        on: bool,
    },
    Remember {
        key: String,
        channel: PlaybackChannel,
    },
    Forget {
        rule_id: String,
    },
    SetVolume {
        key: String,
        volume: f32,
    },
    SetMute {
        key: String,
        mute: bool,
    },
    Listen {
        key: String,
        source: SourceId,
    },
    RememberListen {
        key: String,
        source: SourceId,
    },
    SwitchProfile,
    /// Sends an application to Chat and gives it USB 1 chat to listen to, for a call with a guest.
    GuestRoute {
        key: String,
    },
    /// Takes the call's routing of an application away.
    GuestUnroute {
        key: String,
    },
    PreviewPreset {
        id: String,
    },
    ApplyPreset {
        id: String,
    },
    Check(RecipeRequest),
    Install {
        request: RecipeRequest,
        ignore_equivalent: bool,
    },
    Uninstall {
        slug: String,
    },
    Refresh,
    /// Follows the sound card of one console, as [`Graph::set_console`] says.
    Console(Option<String>),
    /// Another console now has these applications: they are forgotten here.
    Release(Vec<Claim>),
    /// Offers each channel of the console to other software, or stops doing it.
    Offer(bool),
    /// What the application shows for each fader of the console, empty for one that carries nothing.
    Names(Vec<(MeterSource, String)>),
}

/// An application and what it does with the console it is remembered for.
pub type Claim = (AppIdentity, Direction);

pub enum Update {
    State(Box<ComputerState>),
    Notice {
        level: Level,
        text: String,
    },
    Preview(Box<PresetPreview>),
    Checked(Box<RecipeCheck>),
    Installed(Box<Installed>),
    /// These applications are now remembered for this console, so for no other.
    Claimed(Vec<Claim>),
    Offered(Box<OfferView>),
}

/// Where the computer comes from.
#[derive(Clone, Debug)]
pub enum Mode {
    /// The real PipeWire, read only until the user asks for something. What the user asked to
    /// remember is in `rules`; `console` is the one to follow, as for [`Command::Console`].
    Real { rules: PathBuf, console: Option<String> },
    /// A simulated computer; nothing outside `dir` is touched.
    Demo { dir: PathBuf, scenario: Scenario, duo: bool },
}

impl Mode {
    pub fn is_demo(&self) -> bool {
        matches!(self, Mode::Demo { .. })
    }
}

/// What a backend reports since it was last asked.
#[derive(Default)]
pub(crate) struct Polled {
    pub changed: bool,
    pub restarted: bool,
}

/// PipeWire, real or simulated.
pub(crate) trait Backend: Send {
    fn poll(&mut self) -> Polled;
    fn graph(&mut self) -> Graph;
    fn controller(&self) -> Option<Controller>;
    fn usb(&self) -> Vec<UsbDevice>;
    fn tools(&self) -> Option<ToolReport>;
    fn noise_plugin(&self) -> Option<PathBuf>;
}

/// Who has each remembered application while several consoles remember the same one: the console
/// that was connected first. The others leave it alone until that one is gone, and forget nothing.
#[derive(Debug, Default)]
pub struct Shares(Mutex<Vec<(u32, Claim)>>);

impl Shares {
    /// The rules `who` may apply; it holds their applications from now on.
    fn hold(&self, who: u32, rules: &RuleStore) -> RuleStore {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.retain(|(holder, _)| *holder != who);
        let mut own = rules.clone();
        for rule in rules.rules() {
            let taken = held.iter().any(|(_, (app, direction))| {
                *direction == rule.direction
                    && (same_application(app, &rule.app) || same_application(&rule.app, app))
            });
            if taken {
                own.forget(&rule.id);
            }
        }
        held.extend(own.rules().iter().map(|r| (who, (r.app.clone(), r.direction))));
        own
    }

    fn leave(&self, who: u32) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).retain(|(holder, _)| *holder != who);
    }
}

/// Handle to the thread.
pub struct ComputerWorker {
    commands: Sender<Command>,
    stop: Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl ComputerWorker {
    pub fn spawn(mode: Mode, notify: impl Fn(Update) + Send + 'static) -> ComputerWorker {
        ComputerWorker::sharing(Arc::default(), mode, notify)
    }

    /// The worker of one console among several, which share `shares`.
    pub fn sharing(
        shares: Arc<Shares>,
        mode: Mode,
        notify: impl Fn(Update) + Send + 'static,
    ) -> ComputerWorker {
        let (commands, rx) = mpsc::channel();
        let (stop, stopped) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("computer-audio".into())
            .spawn(move || run(mode, shares, &rx, &stopped, &notify))
            .ok();
        ComputerWorker { commands, stop, thread }
    }

    pub fn sender(&self) -> Sender<Command> {
        self.commands.clone()
    }

    pub fn stop(mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Everything the thread keeps between two commands.
struct Worker<'a> {
    mode: Mode,
    backend: Box<dyn Backend>,
    notify: &'a dyn Fn(Update),
    rules: RuleStore,
    rules_path: PathBuf,
    rules_error: Option<String>,
    reconciler: Reconciler,
    conflicts: BTreeMap<NodeId, (String, Conflict)>,
    /// The applications with one line for each sound.
    apart: HashSet<String>,
    icons: icons::IconCache,
    config_dir: PathBuf,
    installed: Vec<combined::InstalledSource>,
    last: Option<ComputerState>,
    usb: (Instant, Vec<UsbDevice>),
    console: Option<String>,
    shares: Arc<Shares>,
    who: u32,
    /// What each application was remembered for before a call took it over.
    guest_previous: BTreeMap<String, Previous>,
    offer: Offer,
}

/// The channels of the console offered to other software, and what decides them.
struct Offer {
    on: bool,
    names: HashMap<MeterSource, String>,
    offering: Offering,
    checked: Option<Instant>,
    shown: Option<OfferView>,
    swept: bool,
    /// This worker makes the offers of the software mixes.
    mixes: bool,
}

impl Offer {
    fn new(demo: bool) -> Offer {
        let offering = if demo {
            Offering::new(channel_sources::Pretend)
        } else {
            Offering::new(channel_sources::System)
        };
        Offer {
            on: false,
            names: HashMap::new(),
            offering,
            checked: None,
            shown: None,
            swept: demo,
            mixes: false,
        }
    }
}

impl Drop for Worker<'_> {
    fn drop(&mut self) {
        self.shares.leave(self.who);
        if self.offer.mixes {
            crate::softmix::offer::stop_all();
        }
    }
}

fn run(
    mode: Mode,
    shares: Arc<Shares>,
    rx: &Receiver<Command>,
    stopped: &Receiver<()>,
    notify: &dyn Fn(Update),
) {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let (backend, rules_path, config_dir): (Box<dyn Backend>, PathBuf, PathBuf) = match &mode {
        Mode::Real { rules, .. } => (
            Box::new(snapshot::RealBackend::start()),
            rules.clone(),
            combined::default_config_dir().unwrap_or_default(),
        ),
        Mode::Demo { dir, scenario, duo } => (
            Box::new(demo::DemoBackend::new(*scenario, *duo, dir)),
            dir.join(RULES_FILE),
            dir.join("pipewire.conf.d"),
        ),
    };
    let mut worker = Worker {
        mode: mode.clone(),
        backend,
        notify,
        rules: RuleStore::new(),
        rules_path,
        rules_error: None,
        reconciler: Reconciler::new(),
        conflicts: BTreeMap::new(),
        apart: HashSet::new(),
        icons: icons::IconCache::default(),
        config_dir,
        installed: Vec::new(),
        last: None,
        usb: (Instant::now(), Vec::new()),
        console: match &mode {
            Mode::Real { console, .. } => console.clone(),
            Mode::Demo { .. } => None,
        },
        shares,
        who: NEXT.fetch_add(1, Ordering::Relaxed),
        guest_previous: BTreeMap::new(),
        offer: Offer::new(mode.is_demo()),
    };
    worker.load_rules();
    worker.refresh_installed();
    let mut dirty = true;
    let mut since = Instant::now();
    loop {
        if stopped.try_recv().is_ok() {
            return;
        }
        match rx.recv_timeout(TICK) {
            Ok(first) => {
                let mut batch = vec![first];
                batch.extend(rx.try_iter());
                for command in coalesce(batch) {
                    worker.handle(command);
                }
                dirty = true;
                since = Instant::now() - SETTLE;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let polled = worker.backend.poll();
        if polled.restarted {
            worker.reconciler.reset();
            worker.conflicts.clear();
            worker.refresh_installed();
        }
        if polled.changed {
            if !dirty {
                since = Instant::now();
            }
            dirty = true;
        }
        worker.tend_offer();
        if dirty && since.elapsed() >= SETTLE {
            dirty = false;
            worker.publish();
        }
    }
}

/// Keeps only the last volume asked for each application, so that a drag sends one command per
/// look and not one per pixel.
fn coalesce(batch: Vec<Command>) -> Vec<Command> {
    let mut out: Vec<Command> = Vec::new();
    for command in batch {
        if let Command::SetVolume { key, .. } = &command
            && let Some(slot) =
                out.iter_mut().find(|c| matches!(c, Command::SetVolume { key: k, .. } if k == key))
        {
            *slot = command;
            continue;
        }
        out.push(command);
    }
    out
}

impl Worker<'_> {
    fn say(&self, level: Level, text: impl Into<String>) {
        (self.notify)(Update::Notice { level, text: text.into() });
    }

    fn load_rules(&mut self) {
        match RuleStore::load(&self.rules_path) {
            Ok(store) => {
                self.rules = store;
                if self.mode.is_demo() && self.rules.rules().is_empty() && !self.rules_path.exists() {
                    demo::seed_rules(&mut self.rules);
                }
            }
            Err(e) => {
                self.rules_error = Some(e.to_string());
                self.say(
                    Level::Warning,
                    tr!(
                        "Your remembered routing could not be read, so it is not applied. {error}",
                        error = e
                    ),
                );
            }
        }
    }

    fn save_rules(&mut self) -> bool {
        if let Some(problem) = &self.rules_error {
            self.say(Level::Error, tr!("Nothing was remembered: {problem}", problem = problem));
            return false;
        }
        match self.rules.save(&self.rules_path) {
            Ok(()) => true,
            Err(e) => {
                self.say(Level::Error, tr!("The rule could not be saved. {error}", error = e));
                false
            }
        }
    }

    fn refresh_installed(&mut self) {
        match combined::installed(&self.config_dir) {
            Ok(list) => self.installed = list,
            Err(e) => {
                self.installed.clear();
                self.say(Level::Warning, e.to_string());
            }
        }
    }

    fn graph(&mut self) -> Graph {
        let mut graph = self.backend.graph();
        graph.set_console(self.console.clone());
        graph
    }

    /// Forgets what another console now has.
    fn release(&mut self, claims: &[Claim]) {
        let mut changed = false;
        for (app, direction) in claims {
            while let Some(id) = self.rules.rule_for(app, *direction).map(|r| r.id.clone()) {
                if !self.rules.forget(&id) {
                    break;
                }
                changed = true;
            }
        }
        if changed {
            self.save_rules();
        }
    }

    fn usb(&mut self) -> Vec<UsbDevice> {
        if self.usb.1.is_empty() || self.usb.0.elapsed() > Duration::from_secs(3) {
            self.usb = (Instant::now(), self.backend.usb());
        }
        if let Some(console) = &self.console {
            return self.usb.1.iter().filter(|d| d.name == *console).cloned().collect();
        }
        self.usb.1.clone()
    }

    fn publish(&mut self) {
        let graph = self.graph();
        let overview = Overview::from_graph(&graph);
        self.reconcile(&overview, &graph);
        let usb = self.usb();
        let state = snapshot::build(snapshot::Input {
            graph: &graph,
            overview: &overview,
            usb: &usb,
            tools: self.backend.tools().as_ref(),
            rules: &self.rules,
            conflicts: &self.conflicts,
            apart: &self.apart,
            installed: &self.installed,
            config_dir: &self.config_dir,
            noise_plugin: self.backend.noise_plugin(),
            icons: &mut self.icons,
            demo: self.mode.is_demo(),
        });
        if self.last.as_ref() != Some(&state) {
            self.last = Some(state.clone());
            (self.notify)(Update::State(Box::new(state)));
        }
    }

    /// Applies the remembered rules to streams that appeared; nothing happens without rules.
    fn reconcile(&mut self, overview: &Overview, graph: &Graph) {
        if self.rules.rules().is_empty() || overview.console.is_none() {
            self.shares.leave(self.who);
            return;
        }
        let Some(controller) = self.backend.controller() else { return };
        let rules = self.shares.hold(self.who, &self.rules);
        let plan = self.reconciler.plan(overview, graph, &rules, Instant::now());
        for (app, result) in apply_plan(&controller, graph, &plan) {
            if let Err(e) = result {
                self.say(Level::Warning, tr!("{app} could not be moved: {error}", app = app, error = e));
            }
        }
        let present: Vec<NodeId> =
            overview.applications.iter().flat_map(Application::streams).map(|s| s.node_id).collect();
        self.conflicts.retain(|id, _| present.contains(id));
        for conflict in plan.conflicts {
            self.conflicts.insert(conflict.node_id, (conflict.app.clone(), conflict));
        }
        for moved in &plan.moves {
            self.conflicts.remove(&moved.stream.node_id);
        }
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Console(console) => {
                self.console = console;
                self.reconciler.reset();
                self.conflicts.clear();
                self.offer.checked = None;
                return;
            }
            Command::Release(claims) => return self.release(&claims),
            Command::Offer(on) => return self.set_offer(on),
            Command::Names(names) => {
                let names: HashMap<MeterSource, String> = names.into_iter().collect();
                crate::softmix::shared().set_names(names.clone());
                if names != self.offer.names {
                    self.offer.names = names;
                    self.offer.checked = None;
                }
                return;
            }
            _ => {}
        }
        let graph = self.graph();
        let overview = Overview::from_graph(&graph);
        let Some(controller) = self.backend.controller() else {
            if !matches!(command, Command::Refresh) {
                self.say(Level::Error, tr!("PipeWire's tools are missing, so nothing can be changed."));
            }
            return;
        };
        match command {
            Command::Refresh => {
                self.refresh_installed();
                self.last = None;
            }
            Command::Move { key, to } => self.move_app(&controller, &graph, &overview, &key, to),
            Command::Separate { key, on } => {
                let key = sounds::owner(&key);
                if on {
                    self.apart.insert(key.to_owned());
                } else {
                    self.apart.remove(key);
                }
            }
            Command::Remember { key, channel } => self.remember(
                &overview,
                sounds::owner(&key),
                Direction::Playback,
                RuleTarget::Playback { channel },
            ),
            Command::Forget { rule_id } => {
                if self.rules.forget(&rule_id) && self.save_rules() {
                    self.say(
                        Level::Success,
                        tr!("Forgotten. The application goes where the system puts it."),
                    );
                }
            }
            Command::SetVolume { key, volume } => {
                if let Some(app) = sounds::find(&overview, &key) {
                    for stream in &app.playback {
                        if let Err(e) = controller.set_stream_volume(stream, volume) {
                            self.say(Level::Error, e.to_string());
                            break;
                        }
                    }
                }
            }
            Command::SetMute { key, mute } => {
                if let Some(app) = sounds::find(&overview, &key) {
                    for stream in &app.playback {
                        if let Err(e) = controller.set_stream_mute(stream, mute) {
                            self.say(Level::Error, e.to_string());
                            break;
                        }
                    }
                }
            }
            Command::Listen { key, source } => self.listen(&controller, &graph, &overview, &key, &source),
            Command::RememberListen { key, source } => {
                let target = match source {
                    SourceId::Console(channel) => Some(RuleTarget::Capture { channel }),
                    SourceId::Node(name) => Some(RuleTarget::Node { name }),
                    SourceId::Default => None,
                };
                if let Some(target) = target {
                    self.remember(&overview, &key, Direction::Capture, target);
                }
            }
            Command::SwitchProfile => self.switch_profile(&controller, &overview),
            Command::GuestRoute { key } => self.guest_route(&controller, &graph, &overview, &key),
            Command::GuestUnroute { key } => self.guest_unroute(&controller, &overview, &key),
            Command::PreviewPreset { id } => self.preview(&overview, &id),
            Command::ApplyPreset { id } => self.apply_preset(&overview, &id),
            Command::Check(request) => {
                let check = self.check(&request, &graph);
                (self.notify)(Update::Checked(Box::new(check)));
            }
            Command::Install { request, ignore_equivalent } => {
                self.install(&request, &graph, ignore_equivalent)
            }
            Command::Uninstall { slug } => self.uninstall(&slug),
            Command::Console(_) | Command::Release(_) | Command::Offer(_) | Command::Names(_) => {}
        }
    }

    fn set_offer(&mut self, on: bool) {
        if on == self.offer.on {
            return;
        }
        self.offer.on = on;
        self.offer.checked = None;
        if !on {
            self.offer.offering.stop();
            self.offer.shown = None;
            (self.notify)(Update::Offered(Box::default()));
        } else {
            self.sweep();
        }
    }

    /// Once, stops what another run that ended badly left offered.
    fn sweep(&mut self) {
        if !self.offer.swept {
            self.offer.swept = true;
            channel_sources::sweep();
        }
    }

    /// The software mixes are those of the console that is shown: only its worker offers them.
    fn has_the_mixes(&self) -> bool {
        match &self.mode {
            Mode::Real { rules, .. } => crate::softmix::shared().folder().as_deref() == rules.parent(),
            Mode::Demo { .. } => true,
        }
    }

    /// The multitrack input of the console this worker follows.
    fn offered_capture(&self) -> Option<Capture> {
        let captures = match &self.mode {
            Mode::Real { .. } => meters::find_captures().unwrap_or_default(),
            Mode::Demo { duo, .. } => vec![Capture::demo(*duo)],
        };
        let card = captures.first().map(|c| c.sysfs.clone());
        let alone = captures.iter().all(|c| Some(&c.sysfs) == card.as_ref());
        let console = self.console.as_deref();
        channel_sources::pick(captures, |c| match console {
            None => alone,
            Some("") => false,
            Some(device) => c.place().is_some_and(|p| p.device() == device),
        })
    }

    /// Makes the offered sources what the console and the names say, every few seconds.
    fn tend_offer(&mut self) {
        if self.offer.checked.is_some_and(|at| at.elapsed() < OFFER_EVERY) {
            return;
        }
        self.offer.checked = Some(Instant::now());
        let mixes = self.has_the_mixes() && crate::softmix::offer::any();
        if !mixes && self.offer.mixes {
            crate::softmix::offer::stop_all();
        }
        self.offer.mixes = mixes;
        if !self.offer.on && !mixes {
            return;
        }
        self.sweep();
        let capture = self.offered_capture();
        let several = self.console.as_deref().filter(|d| !d.is_empty());
        let named = capture.as_ref().map(|c| {
            let prefix = match (several, meters::is_duo(c.product_id)) {
                (None, _) => "RØDECaster",
                (Some(_), true) => "RØDECaster Duo",
                (Some(_), false) => "RØDECaster Pro II",
            };
            (c, prefix, channel_sources::console_key(c.product_id, several))
        });
        if mixes {
            let wanted = match &named {
                Some((_, prefix, key)) => crate::softmix::offer::wanted(prefix, key),
                None => crate::softmix::offer::wanted("RØDECaster", "pro-ii"),
            };
            match (&self.mode, &named) {
                (Mode::Demo { .. }, _) => crate::softmix::offer::pretend(&wanted),
                (Mode::Real { .. }, Some(_)) => crate::softmix::offer::sync(&wanted),
                (Mode::Real { .. }, None) => crate::softmix::offer::wait(&wanted),
            }
        }
        if !self.offer.on {
            return;
        }
        let wanted = named.as_ref().map_or_else(Vec::new, |(c, prefix, key)| {
            channel_sources::wanted(c, prefix, key, &self.offer.names)
        });
        let rows = self.offer.offering.sync(wanted, Instant::now());
        let view = OfferView { on: true, rows, waiting: capture.is_none() };
        if self.offer.shown.as_ref() != Some(&view) {
            self.offer.shown = Some(view.clone());
            (self.notify)(Update::Offered(Box::new(view)));
        }
    }

    fn move_app(
        &mut self,
        controller: &Controller,
        graph: &Graph,
        overview: &Overview,
        key: &str,
        to: Option<PlaybackChannel>,
    ) {
        let Some(app) = sounds::find(overview, key) else {
            self.say(Level::Warning, tr!("That application is not playing any more."));
            return;
        };
        for stream in &app.playback {
            let result = match to {
                Some(channel) => controller.move_to_channel(graph, stream, channel).map(|_| ()),
                None => controller.reset_stream(stream),
            };
            if let Err(e) = result {
                self.say(Level::Error, e.to_string());
                return;
            }
        }
        let text = match to {
            Some(channel) => {
                tr!("{app} now plays on {channel}.", app = app.display_name, channel = channel.display_name())
            }
            None => tr!("{app} goes where the system puts it.", app = app.display_name),
        };
        self.say(Level::Success, text);
    }

    fn remember(&mut self, overview: &Overview, key: &str, direction: Direction, target: RuleTarget) {
        let Some(app) = overview.application(key) else {
            self.say(Level::Warning, tr!("That application is not running any more."));
            return;
        };
        let pinned = app.streams().any(|s| s.direction == direction && s.pin == Some(PinReason::DontMove));
        if pinned {
            self.say(
                Level::Warning,
                tr!("{app} chooses its own device, a rule cannot change that.", app = app.display_name),
            );
            return;
        }
        let text =
            tr!("{app} will always go to {describe}.", app = app.display_name, describe = target.describe());
        self.rules.remember(&app.identity, direction, target);
        if self.save_rules() {
            (self.notify)(Update::Claimed(vec![(app.identity.clone(), direction)]));
            self.say(Level::Success, text);
        }
    }

    fn guest_route(&mut self, controller: &Controller, graph: &Graph, overview: &Overview, key: &str) {
        let Some(app) = overview.application(key) else {
            self.say(Level::Warning, tr!("That application is not running any more."));
            return;
        };
        if overview.console.is_none() {
            self.say(
                Level::Warning,
                tr!("The console's sound card is not there, so nothing can be sent to it."),
            );
            return;
        }
        if app.streams().any(|s| s.pin == Some(PinReason::DontMove)) {
            self.say(
                Level::Warning,
                tr!("{app} chooses its own device, a rule cannot change that.", app = app.display_name),
            );
            return;
        }
        if !guest::is_routed(&self.rules, &app.identity) {
            let previous = guest::route(&mut self.rules, &app.identity);
            self.guest_previous.insert(app.key.clone(), previous);
        }
        if !self.save_rules() {
            return;
        }
        (self.notify)(Update::Claimed(vec![
            (app.identity.clone(), Direction::Playback),
            (app.identity.clone(), Direction::Capture),
        ]));
        for stream in &app.playback {
            if let Err(e) = controller.move_to_channel(graph, stream, guest::TO_GUEST) {
                self.say(Level::Error, e.to_string());
            }
        }
        for stream in &app.capture {
            if let Err(e) = controller.move_capture_to_channel(graph, stream, guest::FROM_CONSOLE) {
                self.say(Level::Error, e.to_string());
            }
        }
        self.last = None;
        self.say(
            Level::Success,
            tr!(
                "{app} now talks to your guest: it plays on Chat and listens to USB 1 chat.",
                app = app.display_name
            ),
        );
    }

    fn guest_unroute(&mut self, controller: &Controller, overview: &Overview, key: &str) {
        let Some(app) = overview.application(key) else {
            self.say(Level::Warning, tr!("That application is not running any more."));
            return;
        };
        let previous = self.guest_previous.remove(key).unwrap_or_default();
        if guest::unroute(&mut self.rules, &app.identity, &previous) && !self.save_rules() {
            return;
        }
        let ours = |s: &&openstentor_computer::Stream| {
            matches!(
                openstentor_computer::actions::current_channel(s),
                Some(ChannelRef::Playback(guest::TO_GUEST) | ChannelRef::Capture(guest::FROM_CONSOLE))
            )
        };
        for stream in app.streams().filter(ours) {
            if let Err(e) = controller.reset_stream(stream) {
                self.say(Level::Error, e.to_string());
            }
        }
        self.last = None;
        self.say(Level::Success, tr!("{app} goes where the system puts it.", app = app.display_name));
    }

    fn listen(
        &mut self,
        controller: &Controller,
        graph: &Graph,
        overview: &Overview,
        key: &str,
        source: &SourceId,
    ) {
        let Some(app) = overview.application(key) else {
            self.say(Level::Warning, tr!("That application is not running any more."));
            return;
        };
        for stream in &app.capture {
            let result = match source {
                SourceId::Default => controller.reset_stream(stream),
                SourceId::Console(channel) => {
                    controller.move_capture_to_channel(graph, stream, *channel).map(|_| ())
                }
                SourceId::Node(name) => match graph.node_by_name(name) {
                    Some(node) => controller.move_stream(graph, stream, node.id).map(|_| ()),
                    None => Err(openstentor_computer::Error::NotFound(name.clone())),
                },
            };
            if let Err(e) = result {
                self.say(Level::Error, e.to_string());
                return;
            }
        }
        self.say(Level::Success, tr!("{app} listens to the source you chose.", app = app.display_name));
    }

    fn switch_profile(&mut self, controller: &Controller, overview: &Overview) {
        let Some(card) = overview.console.as_ref().map(|c| &c.card) else { return };
        let Some(profile) = card.routing_profile() else {
            self.say(Level::Error, tr!("The console's sound card has no profile that exposes its channels."));
            return;
        };
        match controller.set_card_profile(card.device_id, profile.index) {
            Ok(()) => self.say(Level::Success, tr!("The console's sound card now exposes its channels.")),
            Err(e) => self.say(Level::Error, e.to_string()),
        }
    }

    fn preview(&mut self, overview: &Overview, id: &str) {
        let Some(preset) = presets::preset(id) else { return };
        let proposal = presets::propose(preset, overview);
        let preview = PresetPreview {
            id: preset.id.to_owned(),
            name: openstentor_i18n::t(preset.name),
            description: openstentor_i18n::t(preset.description),
            moves: proposal
                .rules
                .iter()
                .map(|r| PreviewRow {
                    app: r.display_name.clone(),
                    kind: snapshot::kind_name(r.kind),
                    channel: r.channel,
                    already_there: r.already_there,
                })
                .collect(),
            skipped: proposal.skipped.iter().map(|s| (s.display_name.clone(), s.reason.clone())).collect(),
        };
        (self.notify)(Update::Preview(Box::new(preview)));
    }

    fn apply_preset(&mut self, overview: &Overview, id: &str) {
        let Some(preset) = presets::preset(id) else { return };
        let proposal = presets::propose(preset, overview);
        let count = proposal.apply_to(&mut self.rules);
        if self.save_rules() {
            (self.notify)(Update::Claimed(
                self.rules.rules().iter().map(|r| (r.app.clone(), r.direction)).collect(),
            ));
            self.reconciler.reset();
            self.conflicts.clear();
            self.say(
                Level::Success,
                tr!(
                    "{name} applied: {count} applications remembered and moved.",
                    name = openstentor_i18n::t(preset.name),
                    count = count
                ),
            );
        }
    }

    fn recipe(&self, request: &RecipeRequest) -> Result<CombinedSourceRecipe, String> {
        let noise = if request.noise_reduction {
            let plugin =
                self.backend.noise_plugin().ok_or_else(|| openstentor_i18n::t(combined::DEEPFILTER_HINT))?;
            NoiseReduction::deepfilter(plugin)
        } else {
            NoiseReduction::Off
        };
        let mics = &request.microphones;
        let pads = &request.pads;
        Ok(match (request.noise_reduction, pads.is_empty()) {
            (true, false) => CombinedSourceRecipe::clean_microphones_and_pads(mics, pads, noise),
            (true, true) => CombinedSourceRecipe::clean_microphones(mics, noise),
            (false, false) => CombinedSourceRecipe::microphones_and_pads(mics, pads),
            (false, true) => CombinedSourceRecipe {
                microphones: mics.clone(),
                ..CombinedSourceRecipe::new("microphones", "Microphones")
            },
        })
    }

    fn check(&mut self, request: &RecipeRequest, graph: &Graph) -> RecipeCheck {
        let mut out = RecipeCheck {
            request: request.clone(),
            name: String::new(),
            summary: String::new(),
            blockers: Vec::new(),
            warnings: Vec::new(),
            equivalent: None,
            path: String::new(),
            contents: String::new(),
            usage: String::new(),
            replaces: false,
        };
        let recipe = match self.recipe(request) {
            Ok(recipe) => recipe,
            Err(hint) => {
                out.blockers.push(hint);
                return out;
            }
        };
        out.name = recipe.description.clone();
        out.summary = recipe.summary();
        out.usage = recipe.usage_hint();
        out.path = self.config_dir.join(recipe.file_name()).display().to_string();
        out.replaces =
            self.installed.iter().any(|s| s.recipe.as_ref().is_some_and(|r| r.slug == recipe.slug));
        let check = Check::run(&recipe, graph, &self.config_dir);
        if let Some(rendered) = &check.rendered {
            out.contents.clone_from(&rendered.contents);
        }
        out.blockers = check.blockers.iter().map(combined::Blocker::message).collect();
        out.warnings = check.warnings.iter().map(flow::LoopFinding::message).collect();
        out.equivalent = check.recommendation().map(|s| (s.description.clone(), s.node_name.clone()));
        out
    }

    fn approved(
        &mut self,
        request: &RecipeRequest,
        graph: &Graph,
        ignore_equivalent: bool,
    ) -> Result<Approved, String> {
        let recipe = self.recipe(request)?;
        Check::run(&recipe, graph, &self.config_dir)
            .approve(Overrides { ignore_equivalent })
            .map_err(|blockers| blockers.iter().map(combined::Blocker::message).collect::<Vec<_>>().join(" "))
    }

    fn install(&mut self, request: &RecipeRequest, graph: &Graph, ignore_equivalent: bool) {
        let approved = match self.approved(request, graph, ignore_equivalent) {
            Ok(approved) => approved,
            Err(why) => {
                self.say(Level::Error, tr!("Nothing was written. {why}", why = why));
                return;
            }
        };
        match combined::install(&approved) {
            Ok(report) => {
                self.refresh_installed();
                (self.notify)(Update::Installed(Box::new(Installed {
                    name: approved.recipe().description.clone(),
                    path: report.path.display().to_string(),
                    restart_command: RESTART_COMMAND.to_owned(),
                })));
            }
            Err(e) => self.say(Level::Error, tr!("Nothing was written. {error}", error = e)),
        }
    }

    fn uninstall(&mut self, slug: &str) {
        match combined::uninstall(&self.config_dir, slug) {
            Ok(Some(_)) => {
                self.refresh_installed();
                self.say(
                    Level::Success,
                    tr!("The file is removed. The source disappears the next time PipeWire restarts."),
                );
            }
            Ok(None) => self.say(Level::Info, tr!("That source was not installed.")),
            Err(e) => self.say(Level::Error, e.to_string()),
        }
    }
}

/// The findings the page shows, with the action that fixes each when there is one.
pub(crate) fn finding_views(diagnosis: &diagnosis::Diagnosis) -> Vec<FindingView> {
    diagnosis
        .findings
        .iter()
        .map(|f| FindingView {
            level: f.severity().into(),
            title: f.title(),
            fix: f.fix(),
            action: matches!(f, Finding::WrongProfile { routing_index: Some(_), .. })
                .then_some(FindingAction::SwitchProfile),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lanes_keep_the_consoles_order() {
        assert_eq!(Lane::Other.index(), 0);
        for (i, channel) in PlaybackChannel::ALL.into_iter().enumerate() {
            assert_eq!(Lane::Channel(channel).index(), i + 1);
            assert_eq!(Lane::from_index(i + 1), Some(Lane::Channel(channel)));
        }
        assert_eq!(Lane::from_index(7), None);
    }

    #[test]
    fn an_application_two_consoles_remember_goes_to_the_first_one() {
        let app = |name: &str| AppIdentity { name: Some(name.into()), ..AppIdentity::default() };
        let music = RuleTarget::Playback { channel: PlaybackChannel::Music };
        let store = |names: &[&str]| {
            let mut store = RuleStore::new();
            for name in names {
                store.remember(&app(name), Direction::Playback, music.clone());
            }
            store
        };
        let shares = Shares::default();
        let (first, second) = (store(&["Discord", "Spotify"]), store(&["Spotify", "Firefox"]));
        assert_eq!(shares.hold(1, &first).rules().len(), 2);
        let left = shares.hold(2, &second);
        assert_eq!(left.rules().len(), 1);
        assert_eq!(left.rules()[0].app, app("Firefox"));
        assert_eq!(shares.hold(1, &first).rules().len(), 2, "asking again changes nothing");
        shares.leave(1);
        assert_eq!(shares.hold(2, &second).rules().len(), 2, "the first console is gone");
    }

    #[test]
    fn only_the_last_volume_of_a_burst_is_sent() {
        let batch = vec![
            Command::SetVolume { key: "a".into(), volume: 0.1 },
            Command::SetMute { key: "a".into(), mute: true },
            Command::SetVolume { key: "b".into(), volume: 0.2 },
            Command::SetVolume { key: "a".into(), volume: 0.9 },
        ];
        let out = coalesce(batch);
        assert_eq!(out.len(), 3);
        assert!(
            matches!(&out[0], Command::SetVolume { key, volume } if key == "a" && (*volume - 0.9).abs() < 1e-6)
        );
        assert!(matches!(&out[1], Command::SetMute { .. }));
    }
}
