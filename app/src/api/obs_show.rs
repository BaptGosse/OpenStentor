//! Running a show with OBS: a bank of pads that switches the scenes, the tally that lights the pad
//! of the scene on air, and the virtual faders that move the volume of an input of OBS.
//!
//! What is chosen is a [`Setup`], kept in the preferences. The pure parts (which scene a pad
//! holds, which colour a pad takes, the volume of a fader) are functions; the running part is the
//! [`Show`], which the service starts while the person controls OBS.

use std::collections::BTreeMap;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_device::level;
use openstentor_device::pads::{self, Grid};
use openstentor_i18n::tr;
use openstentor_protocol::Node;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use super::dispatch::Api;
use super::exec::Access;
use super::hub::{Filter, Notice, Whose};
use super::midi::{Action, Binding};
use super::obs::{self, Do, Feed, Link, Live, Settings, State, Transition};
use super::types::{Command, Event, Topic};
use super::video_pads::{self, Runner, VideoSetup};
use crate::desktop;
use crate::fleet::SessionId;
use crate::pages::pad_actions::{self, Applied, Built, PadTrigger};
use crate::paths;
use crate::prefs::Preferences;

/// The file, in the state folder, that holds the colours the tally replaced, in case the application
/// stops before it gave them back.
pub const TALLY_FILE: &str = "obs-tally.json";
/// `padColourIndex` of the pad of the scene on air: red.
pub const COLOUR_AIR: i32 = 0;
/// `padColourIndex` of the pad of the scene in preview: green.
pub const COLOUR_PREVIEW: i32 = 5;
/// After a console connects, its faders are read, not moved.
const SETTLE: Duration = Duration::from_millis(1500);
const THROTTLE: Duration = Duration::from_millis(40);
/// The least a volume has to change by to be sent again, in decibels.
const STEP_DB: f64 = 0.1;
/// Virtual faders that can follow an input.
pub const MAX_FADERS: usize = 3;

/// A virtual fader of the console and the input of OBS it moves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaderLink {
    /// The channel, counted from 1 as the interface of automation does: 7 to 9 on a Pro II.
    pub channel: u8,
    pub input: String,
}

/// What the person chose for a show.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    /// "Scenes on ordinary pads": the pads of `bank` switch the scenes.
    pub pads: bool,
    /// The bank of the console that holds the scenes, counted from 0.
    pub bank: u8,
    /// The scene of each pad of the bank by its place, counted from 0; empty for a pad that has none.
    pub scenes: Vec<String>,
    /// The place of the pad that takes the preview on air.
    pub take: Option<u8>,
    pub transition: Transition,
    /// Lights the pads on the console as the scene on air.
    pub tally: bool,
    /// "Volumes of OBS on the virtual faders": the links of `faders` are followed.
    pub faders_on: bool,
    pub faders: Vec<FaderLink>,
    /// What the video pads of the console do in OBS.
    pub video: VideoSetup,
}

impl Setup {
    /// The scene of the pad at `slot`, when it has one; the take pad has none.
    pub fn scene_at(&self, slot: usize) -> Option<&str> {
        if self.take.is_some_and(|t| usize::from(t) == slot) {
            return None;
        }
        self.scenes.get(slot).map(String::as_str).filter(|s| !s.is_empty())
    }

    /// The input chosen for the fader of `channel`.
    pub fn input_chosen(&self, channel: u8) -> Option<&str> {
        self.faders.iter().find(|f| f.channel == channel).map(|f| f.input.as_str()).filter(|i| !i.is_empty())
    }

    /// The input the fader of `channel` moves now.
    pub fn input_of(&self, channel: u8) -> Option<&str> {
        self.input_chosen(channel).filter(|_| self.faders_on)
    }

    /// Whether the pad at `slot` was given a scene or the take.
    pub fn uses(&self, slot: usize) -> bool {
        self.take.is_some_and(|t| usize::from(t) == slot) || self.scene_at(slot).is_some()
    }

    /// For a file written before each function had its own switch: what worked goes on working, and
    /// what the application had filled in by itself without any effect stays off.
    pub fn keep_what_worked(&mut self, control: bool, bindings: &[Binding]) {
        self.pads = control && !self.scenes.is_empty() && bindings.iter().any(|b| is_ours(&b.action));
        self.faders_on = control && !self.faders.is_empty();
        self.video.in_order = self.video.enabled;
        self.transition.own = control;
    }
}

/// The first scenes of OBS, in the order the person sees them, for the pads of a bank.
pub fn first_scenes(scenes: &[String], slots: usize) -> Vec<String> {
    (0..slots).map(|i| scenes.get(i).cloned().unwrap_or_default()).collect()
}

/// How a pad of the bank shows what OBS does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lamp {
    /// Its scene is on air.
    Air,
    /// Its scene is in preview in studio mode.
    Preview,
    Off,
}

/// The lamp of the pad at `slot`.
pub fn lamp(setup: &Setup, state: &State, slot: usize) -> Lamp {
    let Some(scene) = setup.scene_at(slot) else { return Lamp::Off };
    if state.program.as_deref() == Some(scene) {
        Lamp::Air
    } else if state.studio && state.preview.as_deref() == Some(scene) {
        Lamp::Preview
    } else {
        Lamp::Off
    }
}

/// The colours the console shows: the pad index and the palette colour of each lit pad.
pub fn tally_colours(setup: &Setup, state: &State, grid: Grid) -> BTreeMap<i32, i32> {
    if !setup.pads || !setup.tally || state.link != Link::Connected {
        return BTreeMap::new();
    }
    (0..grid.per_bank())
        .filter_map(|slot| {
            let colour = match lamp(setup, state, slot) {
                Lamp::Air => COLOUR_AIR,
                Lamp::Preview => COLOUR_PREVIEW,
                Lamp::Off => return None,
            };
            Some((grid.pad_index(usize::from(setup.bank), slot)?, colour))
        })
        .collect()
}

/// The volume in decibels of a virtual fader at `position` (0 to 1), as OBS takes it.
pub fn fader_volume(position: f32) -> f64 {
    obs::volume_for_obs(level::position_to_db(f64::from(position)))
}

/// What setting the pads of the bank up did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Wired {
    /// Pads that now switch a scene or take the preview.
    pub changed: usize,
    /// Places of the pads that already do something else, which were left as they are.
    pub busy: Vec<usize>,
}

fn is_ours(action: &Action) -> bool {
    matches!(action, Action::ObsSwitch { .. } | Action::ObsTake)
}

/// Takes into the setup what the pads already do: a pad without a scene here keeps the scene, or the
/// take, that the editor of a pad gave it.
pub fn adopt(setup: &mut Setup, bindings: &[Binding], pads: &[(usize, PadTrigger)]) {
    for (slot, pad) in pads {
        let Some(own) = pad_actions::own_binding(bindings, pad) else { continue };
        match &bindings[own].action {
            Action::ObsSwitch { scene } if !setup.uses(*slot) => {
                video_pads::put(&mut setup.scenes, *slot, scene);
            }
            Action::ObsTake if setup.take.is_none() && !setup.uses(*slot) => {
                setup.take = u8::try_from(*slot).ok();
            }
            _ => {}
        }
    }
}

/// Gives each pad of the bank its binding: the scene it switches, or the take. A pad that does
/// something else is not touched. A pad that no longer has a scene lets go of its binding, and all of
/// them do when the function is off.
pub fn wire_pads(bindings: &mut Vec<Binding>, pads: &[(usize, PadTrigger)], setup: &Setup) -> Wired {
    let mut wired = Wired::default();
    for (slot, pad) in pads {
        let wanted = if !setup.pads {
            None
        } else if setup.take.is_some_and(|t| usize::from(t) == *slot) {
            Some(Action::ObsTake)
        } else {
            setup.scene_at(*slot).map(|scene| Action::ObsSwitch { scene: scene.to_string() })
        };
        let own = pad_actions::own_binding(bindings, pad);
        let foreign = own.is_some_and(|i| !is_ours(&bindings[i].action));
        match (wanted, foreign) {
            (Some(_), true) => wired.busy.push(*slot),
            (Some(action), false) => {
                if pad_actions::apply(bindings, pad, Built::Set(action)) == Applied::Changed {
                    wired.changed += 1;
                }
            }
            (None, false) => {
                if own.is_some()
                    && !matches!(pad_actions::apply(bindings, pad, Built::Remove), Applied::Unchanged)
                {
                    wired.changed += 1;
                }
            }
            (None, true) => {}
        }
    }
    wired
}

/// What the connection to OBS is, in words.
pub fn link_words(link: &Link) -> String {
    match link {
        Link::Off => tr!("Control OBS is off."),
        Link::Connecting => tr!("Connecting to OBS…"),
        Link::Connected => tr!("Connected to OBS."),
        Link::Down(failure) => failure.text(),
    }
}

/// The colours the tally replaced, kept in a file until they are given back.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    console: Option<String>,
    colours: BTreeMap<i32, i32>,
}

fn kept_path() -> std::path::PathBuf {
    paths::state_dir().join(TALLY_FILE)
}

fn read_kept() -> Kept {
    std::fs::read_to_string(kept_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_kept(kept: &Kept) {
    if kept.colours.is_empty() {
        let _ = std::fs::remove_file(kept_path());
        return;
    }
    if let Ok(text) = serde_json::to_string(kept) {
        let _ = std::fs::create_dir_all(paths::state_dir());
        let _ = std::fs::write(kept_path(), text);
    }
}

/// Lights the pads of the console shown, and gives their colours back.
struct Tally {
    api: Arc<Api>,
    /// The console the colours were written on.
    console: Option<String>,
    /// The colours the pads had, by pad index.
    originals: BTreeMap<i32, i32>,
    /// The colours written now.
    shown: BTreeMap<i32, i32>,
    /// What an earlier run left in the file was dealt with.
    checked: bool,
}

impl Tally {
    fn new(api: Arc<Api>) -> Tally {
        let kept = read_kept();
        Tally { api, console: kept.console, originals: kept.colours, shown: BTreeMap::new(), checked: false }
    }

    fn paint(&self, id: SessionId, tree: &Node, pad: i32, colour: i32) {
        let Some(found) = pads::find_pad(tree, pad) else { return };
        let command = Command::RawSet {
            path: found.path.clone(),
            name: "padColourIndex".into(),
            value: Json::from(colour),
            allow_unsafe: true,
        };
        let _ = self.api.execute_at(id, command, Access::Local);
    }

    fn save(&self) {
        write_kept(&Kept { console: self.console.clone(), colours: self.originals.clone() });
    }

    /// Makes the pads show `setup` and `state`.
    fn refresh(&mut self, setup: &Setup, state: &State) {
        let Some(entry) = self.api.roster().shown() else { return };
        let snapshot = entry.hub.snapshot();
        let Some(tree) = snapshot.state.tree.as_deref() else { return };
        let key = entry.remote.seat().key().map(|k| k.to_hex());
        let id = entry.remote.id();
        if !self.checked {
            self.checked = true;
            let before = std::mem::take(&mut self.originals);
            if self.console == key {
                for (pad, colour) in before {
                    self.paint(id, tree, pad, colour);
                }
            }
            self.console = key.clone();
            self.save();
        }
        if self.console != key {
            self.shown.clear();
            self.originals.clear();
            self.console = key;
        }
        let all = pads::pads(tree);
        let mut wanted = tally_colours(setup, state, Grid::of(tree));
        wanted.retain(|index, _| all.iter().any(|p| p.index == *index && p.kind == pads::PadType::Trigger));
        if state.link == Link::Connected {
            let found: Vec<(i32, i32)> = all
                .into_iter()
                .filter(|p| p.kind == pads::PadType::Video)
                .map(|p| (p.index, p.rcv_sync_pad_type))
                .collect();
            wanted.extend(video_pads::tally(&setup.video, &state.scenes, state, &found));
        }
        let gone: Vec<i32> = self.shown.keys().filter(|p| !wanted.contains_key(p)).copied().collect();
        for pad in gone {
            if let Some(colour) = self.originals.remove(&pad) {
                self.paint(id, tree, pad, colour);
            }
            self.shown.remove(&pad);
        }
        for (pad, colour) in wanted {
            if self.shown.get(&pad) == Some(&colour) {
                continue;
            }
            if !self.originals.contains_key(&pad)
                && let Some(found) = pads::find_pad(tree, pad)
            {
                self.originals.insert(pad, found.colour);
                self.save();
            }
            self.paint(id, tree, pad, colour);
            self.shown.insert(pad, colour);
        }
        self.save();
    }

    /// Gives every colour back.
    fn restore(&mut self) {
        if let Some(entry) = self.api.roster().shown() {
            let snapshot = entry.hub.snapshot();
            let key = entry.remote.seat().key().map(|k| k.to_hex());
            if let (Some(tree), true) = (snapshot.state.tree.as_deref(), key == self.console) {
                for (pad, colour) in &self.originals {
                    self.paint(entry.remote.id(), tree, *pad, *colour);
                }
                self.originals.clear();
            }
        }
        self.shown.clear();
        self.save();
    }
}

enum Wake {
    Stop,
    /// The state of OBS or the setup changed.
    Refresh,
    /// A console connected.
    Console,
    Fader {
        channel: u8,
        level: f32,
    },
    /// A pad was pressed: its bank and slot, counted from 1.
    Pad {
        bank: u8,
        slot: u8,
    },
}

/// Presses closer than this on the same pad are one press.
const BOUNCE: Duration = Duration::from_millis(250);

/// The `padRCVSyncPadType` of the video pad at `bank` and `slot` (from 1) of the console shown.
fn video_pad(api: &Api, bank: u8, slot: u8) -> Option<i32> {
    let entry = api.roster().shown()?;
    let snapshot = entry.hub.snapshot();
    let tree = snapshot.state.tree.as_deref()?;
    let index =
        Grid::of(tree).pad_index(usize::from(bank.checked_sub(1)?), usize::from(slot.checked_sub(1)?))?;
    let pad = pads::find_pad(tree, index)?;
    (pad.kind == pads::PadType::Video).then_some(pad.rcv_sync_pad_type)
}

struct Worker {
    wake: Sender<Wake>,
    thread: Option<JoinHandle<()>>,
    watch: u64,
    subscription: u64,
    api: Arc<Api>,
}

fn work(inbox: std::sync::mpsc::Receiver<Wake>, api: Arc<Api>, live: Arc<Live>, setup: Arc<Mutex<Setup>>) {
    let mut quiet_until = Instant::now() + SETTLE;
    let mut sent: BTreeMap<u8, f64> = BTreeMap::new();
    let mut told: Option<String> = None;
    let mut runner = Runner::default();
    let mut last_press: Option<(u8, u8, Instant)> = None;
    let video_api = api.clone();
    let mut tally = Tally::new(api);
    while let Ok(first) = inbox.recv() {
        let mut batch = vec![first];
        batch.extend(inbox.try_iter());
        let mut levels: BTreeMap<u8, f32> = BTreeMap::new();
        let mut presses: Vec<(u8, u8)> = Vec::new();
        for wake in batch {
            match wake {
                Wake::Stop => {
                    tally.restore();
                    return;
                }
                Wake::Console => quiet_until = Instant::now() + SETTLE,
                Wake::Refresh => {}
                Wake::Fader { channel, level } => {
                    levels.insert(channel, level);
                }
                Wake::Pad { bank, slot } => presses.push((bank, slot)),
            }
        }
        let current = setup.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let state = live.state();
        tally.refresh(&current, &state);
        if current.video.enabled {
            for (bank, slot) in presses {
                let now = Instant::now();
                if last_press
                    .is_some_and(|(b, s, at)| (b, s) == (bank, slot) && now.duration_since(at) < BOUNCE)
                {
                    continue;
                }
                last_press = Some((bank, slot, now));
                let Some(raw) = video_pad(&video_api, bank, slot) else { continue };
                let Some(step) = video_pads::step_for(&current.video, &state.scenes, raw) else { continue };
                if let video_pads::Step::Composition(id) = step {
                    crate::compositions::run::start_from_pad(id);
                    continue;
                }
                if state.link != Link::Connected {
                    continue;
                }
                if let Some(request) = runner.act(&step, &state) {
                    obs::global().run(request, desktop::say);
                }
            }
        }
        if state.link != Link::Connected || Instant::now() < quiet_until {
            continue;
        }
        for (channel, level) in levels {
            let Some(input) = current.input_of(channel) else { continue };
            let db = fader_volume(level);
            if sent.get(&channel).is_some_and(|last| (last - db).abs() < STEP_DB) {
                continue;
            }
            sent.insert(channel, db);
            match obs::global().perform(&Do::Volume { input: input.to_string(), db }) {
                Ok(()) => told = None,
                Err(failure) => {
                    let text = failure.text();
                    if told.as_deref() != Some(text.as_str()) {
                        desktop::say(text.clone());
                        told = Some(text);
                    }
                }
            }
            thread::sleep(THROTTLE);
        }
    }
    tally.restore();
}

impl Worker {
    fn start(api: Arc<Api>, setup: Arc<Mutex<Setup>>) -> Worker {
        let (wake, inbox) = channel::<Wake>();
        let live = obs::live().clone();
        let tx = wake.clone();
        let watch = live.watch(Arc::new(move |_: &State| {
            let _ = tx.send(Wake::Refresh);
        }));
        let tx = wake.clone();
        let sink = move |notice: &Arc<Notice>| {
            let message = match &notice.event {
                Event::Channel(info) if info.is_virtual => {
                    Some(Wake::Fader { channel: info.channel, level: info.level })
                }
                Event::Connection(_) => Some(Wake::Console),
                Event::Pad { bank, pad, active: true, .. } => Some(Wake::Pad { bank: *bank, slot: *pad }),
                _ => None,
            };
            message.is_none_or(|m| tx.send(m).is_ok())
        };
        let filter = Filter {
            topics: Topic::Connection.bit() | Topic::Channel.bit() | Topic::Pad.bit(),
            whose: Whose::Shown,
            ..Filter::none()
        };
        let subscription = api.roster().feed().subscribe(filter, Box::new(sink));
        let thread = {
            let (api, live) = (api.clone(), live.clone());
            Some(thread::spawn(move || work(inbox, api, live, setup)))
        };
        let _ = wake.send(Wake::Refresh);
        Worker { wake, thread, watch, subscription, api }
    }

    fn stop(mut self) {
        obs::live().unwatch(self.watch);
        self.api.roster().feed().unsubscribe(self.subscription);
        let _ = self.wake.send(Wake::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What runs while the person controls OBS: the feed of events and the worker that lights the pads
/// and moves the volumes.
pub struct Show {
    api: Arc<Api>,
    setup: Arc<Mutex<Setup>>,
    feed: Option<(Settings, Feed)>,
    worker: Option<Worker>,
}

impl Show {
    pub fn new(api: Arc<Api>) -> Show {
        Show { api, setup: Arc::default(), feed: None, worker: None }
    }

    /// Starts or stops what runs so that it matches the preferences.
    pub fn apply(&mut self, prefs: &Preferences) {
        obs::global().set_transition(prefs.obs_setup.transition);
        *self.setup.lock().unwrap_or_else(|e| e.into_inner()) = prefs.obs_setup.clone();
        video_pads::publish(Some(prefs.obs_setup.video.clone()).filter(|v| v.enabled && prefs.obs_control));
        if !prefs.obs_control {
            self.shut();
            return;
        }
        let settings = obs::global().settings();
        if self.feed.as_ref().map(|(s, _)| s) != Some(&settings) {
            if let Some((_, feed)) = self.feed.take() {
                feed.stop();
            }
            self.feed = Some((settings.clone(), Feed::start(settings, obs::live().clone())));
        }
        match &self.worker {
            Some(worker) => {
                let _ = worker.wake.send(Wake::Refresh);
            }
            None => self.worker = Some(Worker::start(self.api.clone(), self.setup.clone())),
        }
    }

    fn shut(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.stop();
        }
        if let Some((_, feed)) = self.feed.take() {
            feed.stop();
        }
    }

    pub fn stop(mut self) {
        self.shut();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::midi::{Kind, Trigger};
    use crate::pages::pad_actions::Sends;

    fn state(program: &str) -> State {
        State {
            link: Link::Connected,
            scenes: vec!["Intro".into(), "Interview".into(), "Outro".into()],
            program: Some(program.into()),
            ..State::default()
        }
    }

    fn setup() -> Setup {
        Setup {
            pads: true,
            bank: 1,
            scenes: vec!["Intro".into(), "Interview".into(), String::new(), "Outro".into()],
            take: Some(3),
            tally: true,
            ..Setup::default()
        }
    }

    fn pad(slot: usize) -> (usize, PadTrigger) {
        let pad = PadTrigger {
            index: 8 + slot as i32,
            console: None,
            alone: true,
            custom: false,
            note: false,
            control: 0,
            channel: 1,
            on: 127,
            off: 0,
            send: Sends::Both,
        };
        (slot, pad)
    }

    #[test]
    fn the_first_scenes_of_obs_fill_the_pads_in_order() {
        let scenes: Vec<String> = ["A", "B", "C"].iter().map(|s| s.to_string()).collect();
        assert_eq!(first_scenes(&scenes, 2), ["A", "B"]);
        assert_eq!(first_scenes(&scenes, 5), ["A", "B", "C", "", ""]);
        assert!(first_scenes(&[], 0).is_empty());
    }

    #[test]
    fn a_pad_is_lit_when_its_scene_is_on_air() {
        let (setup, mut on_air) = (setup(), state("Interview"));
        assert_eq!(lamp(&setup, &on_air, 0), Lamp::Off);
        assert_eq!(lamp(&setup, &on_air, 1), Lamp::Air);
        assert_eq!(lamp(&setup, &on_air, 2), Lamp::Off, "a pad without a scene stays dark");
        assert_eq!(lamp(&setup, &on_air, 3), Lamp::Off, "the take pad has no scene");
        on_air.studio = true;
        on_air.preview = Some("Intro".into());
        assert_eq!(lamp(&setup, &on_air, 0), Lamp::Preview);
        on_air.studio = false;
        assert_eq!(lamp(&setup, &on_air, 0), Lamp::Off, "no preview outside the studio mode");
    }

    #[test]
    fn the_console_is_only_lit_when_asked_and_connected() {
        let grid = Grid::PRO_II;
        let (mut setup, mut state) = (setup(), state("Interview"));
        let colours = tally_colours(&setup, &state, grid);
        assert_eq!(colours, BTreeMap::from([(9, COLOUR_AIR)]), "pad 2 of bank 2");
        state.studio = true;
        state.preview = Some("Intro".into());
        let colours = tally_colours(&setup, &state, grid);
        assert_eq!(colours, BTreeMap::from([(8, COLOUR_PREVIEW), (9, COLOUR_AIR)]));
        setup.tally = false;
        assert!(tally_colours(&setup, &state, grid).is_empty(), "off by default");
        setup.tally = true;
        setup.pads = false;
        assert!(tally_colours(&setup, &state, grid).is_empty(), "the pads do not switch scenes");
        setup.pads = true;
        state.link = Link::Down(obs::Failure::Lost);
        assert!(tally_colours(&setup, &state, grid).is_empty(), "OBS is gone: the colours come back");
        assert_eq!(
            tally_colours(&Setup { bank: 1, ..Setup::default() }, &self::state("x"), Grid::DUO).len(),
            0
        );
    }

    #[test]
    fn a_fader_gives_the_volume_of_the_console_to_obs() {
        assert_eq!(fader_volume(level::UNITY_POSITION as f32), 0.0);
        assert_eq!(fader_volume(1.0), level::MAX_DB);
        assert_eq!(fader_volume(0.0), obs::VOLUME_MIN_DB, "silence is the floor of OBS");
        assert!((fader_volume(0.5) - -6.0).abs() < 1e-6);
        assert!(fader_volume(0.3) > fader_volume(0.2));
    }

    #[test]
    fn the_pads_of_the_bank_get_their_scenes_and_the_take() {
        let (setup, mut list) = (setup(), Vec::new());
        let pads: Vec<_> = (0..4).map(pad).collect();
        let wired = wire_pads(&mut list, &pads, &setup);
        assert_eq!(wired, Wired { changed: 3, busy: Vec::new() });
        assert_eq!(list.len(), 3, "the pad without a scene gets nothing");
        assert_eq!(list[0].action, Action::ObsSwitch { scene: "Intro".into() });
        assert_eq!(list[2].action, Action::ObsTake);
        assert_eq!(
            list[0].trigger,
            Trigger { kind: Kind::ControlChange, number: 8, channel: Some(1), value: Some(127) }
        );
        assert_eq!(wire_pads(&mut list, &pads, &setup).changed, 0, "again changes nothing");

        let moved = Setup { scenes: vec!["Outro".into()], take: None, ..setup };
        let wired = wire_pads(&mut list, &pads, &moved);
        assert_eq!(list[0].action, Action::ObsSwitch { scene: "Outro".into() });
        assert_eq!((wired.changed, list.len()), (3, 1), "the others let go of their binding");

        let off = Setup { pads: false, ..moved };
        assert_eq!(wire_pads(&mut list, &pads, &off).changed, 1);
        assert!(list.is_empty(), "turned off, no pad switches a scene any more");
    }

    #[test]
    fn turning_the_pads_on_keeps_what_the_editor_of_a_pad_had_chosen() {
        let pads: Vec<_> = (0..4).map(pad).collect();
        let mut list = Vec::new();
        wire_pads(&mut list, &pads, &setup());
        let mut fresh = Setup { pads: true, bank: 1, ..Setup::default() };
        adopt(&mut fresh, &list, &pads);
        assert_eq!(fresh.scene_at(0), Some("Intro"));
        assert_eq!((fresh.scene_at(2), fresh.take), (None, Some(3)));
        let mut chosen = Setup { scenes: vec!["Outro".into()], ..fresh };
        adopt(&mut chosen, &list, &pads);
        assert_eq!(chosen.scene_at(0), Some("Outro"), "a choice made here wins");
    }

    #[test]
    fn nothing_is_on_by_itself_and_an_older_file_keeps_what_worked() {
        let fresh = Setup::default();
        assert!(!fresh.pads && !fresh.faders_on && !fresh.tally && !fresh.transition.own);
        assert!(!fresh.video.enabled && !fresh.video.in_order);

        let pads: Vec<_> = (0..4).map(pad).collect();
        let mut bindings = Vec::new();
        wire_pads(&mut bindings, &pads, &setup());
        let faders = vec![FaderLink { channel: 7, input: "Music".into() }];
        let mut linked = Setup { pads: false, faders, ..setup() };
        linked.keep_what_worked(true, &bindings);
        assert!(linked.pads && linked.faders_on && linked.transition.own && !linked.video.in_order);

        let video = VideoSetup { enabled: true, ..VideoSetup::default() };
        let mut filled = Setup { pads: false, video, ..setup() };
        filled.keep_what_worked(true, &[]);
        assert!(!filled.pads, "scenes filled in without a linked pad did nothing");
        assert!(filled.video.in_order, "the video pads go on with the scenes of OBS in their order");
        filled.keep_what_worked(false, &bindings);
        assert!(!filled.pads && !filled.transition.own);
    }

    #[test]
    fn a_pad_that_does_something_else_is_left_alone() {
        let setup = setup();
        let pads: Vec<_> = (0..2).map(pad).collect();
        let mut list = vec![Binding {
            name: "mine".into(),
            console: None,
            source: None,
            trigger: pads[0].1.trigger(),
            action: Action::StopSounds,
        }];
        let wired = wire_pads(&mut list, &pads, &setup);
        assert_eq!(wired, Wired { changed: 1, busy: vec![0] });
        assert_eq!(list[0].action, Action::StopSounds);
        let off = Setup { scenes: Vec::new(), take: None, ..setup };
        wire_pads(&mut list, &pads, &off);
        assert!(list.iter().any(|b| b.action == Action::StopSounds), "it is not ours to remove");
        assert!(list.iter().all(|b| !is_ours(&b.action)));
    }

    #[test]
    fn the_setup_round_trips_and_old_files_still_load() {
        let text = serde_json::to_string(&Setup {
            faders: vec![FaderLink { channel: 7, input: "Music".into() }],
            faders_on: true,
            ..setup()
        })
        .expect("write");
        let back: Setup = serde_json::from_str(&text).expect("read");
        assert_eq!(back.input_of(7), Some("Music"));
        assert_eq!(back.input_of(8), None);
        let off = Setup { faders_on: false, ..back.clone() };
        assert_eq!((off.input_of(7), off.input_chosen(7)), (None, Some("Music")), "kept while it is off");
        assert_eq!(back.take, Some(3));
        let empty: Setup = serde_json::from_str("{}").expect("read");
        assert_eq!(empty, Setup::default());
        assert!(!empty.tally, "off until chosen");
        assert!(!empty.video.enabled, "video pads drive OBS only when asked");
        let video = VideoSetup { enabled: true, overlays: vec!["Logo".into()], ..VideoSetup::default() };
        let text = serde_json::to_string(&Setup { video: video.clone(), ..setup() }).expect("write");
        assert_eq!(serde_json::from_str::<Setup>(&text).expect("read").video, video);
    }

    #[test]
    fn the_connection_is_told_in_words() {
        assert_eq!(link_words(&Link::Connected), "Connected to OBS.");
        assert!(link_words(&Link::Down(obs::Failure::WrongPassword)).contains("password"));
    }
}
