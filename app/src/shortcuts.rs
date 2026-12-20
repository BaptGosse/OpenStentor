//! What a global shortcut, an entry of the menu of the tray or a command line does to the console.
//!
//! Every action is made of commands of the local API and goes through [`Api::execute`], with its
//! guards: a console that is not connected, a recording in the wrong state or several consoles
//! that cannot be told apart are refused there, not here. The same action asked twice in a few
//! moments, as when a shortcut and the focus of the window both hear a key, runs once.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use openstentor_i18n::tr;

use crate::api::exec::Access;
use crate::api::roster::Entry;
use crate::api::types::Command;
use crate::api::{Api, read};
use crate::background::APP_ID;
use crate::fleet::SessionId;
use crate::soundboard::{self, Gesture};

/// Channels of a console: six faders and three virtual ones.
pub const CHANNELS: u8 = 9;
/// Pads of a bank on a Pro II; a Duo has six.
pub const PADS: u8 = 8;
/// Channels that have a listen key: the faders.
pub const LISTENS: u8 = 6;
/// The same action heard again within this time is the same press.
pub const SAME_PRESS: Duration = Duration::from_millis(400);
/// A key that is held down speaks again within this time: longer than the delay before its first
/// repetition, 500 to 660 ms on the usual desktops.
pub const HELD: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Starts a recording, or stops the one that runs.
    Record,
    Marker,
    /// Mutes every channel, and unmutes the ones it muted when pressed again.
    MuteAll,
    /// Mutes or unmutes a channel, counted from 1.
    Mute(u8),
    /// Presses a pad of the bank shown on the console, counted from 1.
    Pad(u8),
    /// Listens to a channel, counted from 1.
    Listen(u8),
    /// Stops every sound of this computer.
    StopSounds,
    /// Presses a tile of the soundboard of this computer, by its number.
    Tile(u32),
    /// Runs a composition, by its number.
    Composition(u32),
}

impl Action {
    /// Every action, in the order the page shows them.
    pub fn all() -> Vec<Action> {
        let mut all = vec![Action::Record, Action::Marker, Action::MuteAll];
        all.extend((1..=CHANNELS).map(Action::Mute));
        all.extend((1..=PADS).map(Action::Pad));
        all.extend((1..=LISTENS).map(Action::Listen));
        all.push(Action::StopSounds);
        all.extend(soundboard::snapshot().tiles().filter(|t| t.shortcut).map(|t| Action::Tile(t.id)));
        all.extend(crate::compositions::snapshot().list.iter().map(|c| Action::Composition(c.id)));
        all
    }

    /// The name the desktop keeps the shortcut under.
    pub fn id(self) -> String {
        match self {
            Action::Record => "record".into(),
            Action::Marker => "marker".into(),
            Action::MuteAll => "mute-all".into(),
            Action::Mute(n) => format!("mute-{n}"),
            Action::Pad(n) => format!("pad-{n}"),
            Action::Listen(n) => format!("listen-{n}"),
            Action::StopSounds => "stop-sounds".into(),
            Action::Tile(id) => format!("sound-{id}"),
            Action::Composition(id) => format!("composition-{id}"),
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        let number = |text: &str, most: u8| text.parse::<u8>().ok().filter(|n| (1..=most).contains(n));
        match id {
            "record" => Some(Action::Record),
            "marker" => Some(Action::Marker),
            "mute-all" => Some(Action::MuteAll),
            "stop-sounds" => Some(Action::StopSounds),
            _ => {
                let (kind, n) = id.split_once('-')?;
                match kind {
                    "mute" => number(n, CHANNELS).map(Action::Mute),
                    "pad" => number(n, PADS).map(Action::Pad),
                    "listen" => number(n, LISTENS).map(Action::Listen),
                    "sound" => n.parse::<u32>().ok().map(Action::Tile),
                    "composition" => n.parse::<u32>().ok().map(Action::Composition),
                    _ => None,
                }
            }
        }
    }

    /// What it does, in the language in force.
    pub fn name(self) -> String {
        match self {
            Action::Record => tr!("Start or stop recording"),
            Action::Marker => tr!("Add a marker"),
            Action::MuteAll => tr!("Mute everything (emergency)"),
            Action::Mute(n) => tr!("Mute channel {number}", number = n),
            Action::Pad(n) => tr!("Press pad {pad} of the bank shown", pad = n),
            Action::Listen(n) => tr!("Listen to channel {channel}", channel = n),
            Action::StopSounds => tr!("Stop all sounds of this computer"),
            Action::Tile(id) => match tile_name(id) {
                Some(name) => tr!("Play {name} on the soundboard", name = name),
                None => tr!("Play a tile of the soundboard"),
            },
            Action::Composition(id) => match composition_name(id) {
                Some(name) => tr!("Run the composition {name}", name = name),
                None => tr!("Run a composition"),
            },
        }
    }

    /// The line of the command line that does the same, for a desktop that has no portal: bind it
    /// in the keyboard settings of the desktop.
    pub fn command(self) -> String {
        let program = program();
        match self {
            Action::Record => format!("{program} record toggle"),
            Action::Marker => format!("{program} record marker"),
            Action::MuteAll => format!("{program} mute-all toggle"),
            Action::Mute(n) => format!("{program} channel {n} mute toggle"),
            Action::Pad(n) => format!("{program} pad shown {n}"),
            Action::Listen(n) => format!("{program} channel {n} listen toggle"),
            Action::StopSounds => format!("{program} sound stop"),
            Action::Tile(id) => match tile_name(id) {
                Some(name) => format!("{program} sound play {}", quoted(&name)),
                None => format!("{program} sound list"),
            },
            Action::Composition(id) => match composition_name(id) {
                Some(name) => format!("{program} composition run {}", quoted(&name)),
                None => format!("{program} composition list"),
            },
        }
    }
}

/// The name of the composition `id`.
fn composition_name(id: u32) -> Option<String> {
    crate::compositions::find(&crate::compositions::Reference::Id(id)).map(|c| c.name)
}

/// The name of the tile `id` of the soundboard.
fn tile_name(id: u32) -> Option<String> {
    soundboard::with(|s| s.board().tile(id).map(|t| t.name.clone()))
}

/// `text` as one word of a shell.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// How the command line is started: by name, or through Flatpak when the application is one.
pub fn program() -> String {
    if std::path::Path::new("/.flatpak-info").exists() {
        format!("flatpak run --command=openstentor {APP_ID}")
    } else {
        "openstentor".into()
    }
}

/// The channels of `silenced` that are still muted: what the next press of the emergency puts back.
fn to_put_back(muted: &[bool], silenced: &[usize]) -> Vec<usize> {
    silenced.iter().copied().filter(|i| muted.get(*i) == Some(&true)).collect()
}

/// The writes that make the emergency, and the channels it silences, to remember. While channels that
/// an earlier press silenced are still muted, they are unmuted and nothing is remembered; a channel
/// muted by hand stays muted. When everything is muted and nothing is remembered, nothing is written.
pub fn mute_all_plan(muted: &[bool], silenced: &[usize]) -> (Vec<(usize, bool)>, Vec<usize>) {
    let back = to_put_back(muted, silenced);
    if !back.is_empty() {
        return (back.into_iter().map(|i| (i, false)).collect(), Vec::new());
    }
    let open: Vec<usize> = muted.iter().enumerate().filter(|(_, m)| !**m).map(|(i, _)| i).collect();
    (open.iter().map(|i| (*i, true)).collect(), open)
}

/// What the next press of the emergency does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Emergency {
    #[default]
    Mutes,
    PutsBack,
    /// Everything is muted already, and not by the emergency.
    Nothing,
}

/// The channels the emergency silenced on a console, each with whether it was seen muted since: the
/// console takes a moment to obey.
#[derive(Debug, Default)]
struct Silenced(Vec<(usize, bool)>);

impl Silenced {
    /// Forgets the channels that were opened since, by hand or by another program: muted again later,
    /// they are no longer the emergency's to open.
    fn follow(&mut self, muted: &[bool]) {
        self.0.retain_mut(|(channel, seen)| match muted.get(*channel) {
            Some(true) => {
                *seen = true;
                true
            }
            Some(false) => !*seen,
            None => true,
        });
    }

    fn channels(&self) -> Vec<usize> {
        self.0.iter().map(|(channel, _)| *channel).collect()
    }

    fn next(&self, muted: &[bool]) -> Emergency {
        if !to_put_back(muted, &self.channels()).is_empty() {
            Emergency::PutsBack
        } else if !muted.is_empty() && muted.iter().all(|m| *m) {
            Emergency::Nothing
        } else {
            Emergency::Mutes
        }
    }
}

/// Runs the actions through the API.
#[derive(Default)]
pub struct Runner {
    api: Mutex<Option<Arc<Api>>>,
    recent: Mutex<HashMap<Action, Instant>>,
    down: Mutex<HashMap<Action, Instant>>,
    silenced: Mutex<HashMap<SessionId, Silenced>>,
}

static RUNNER: LazyLock<Runner> = LazyLock::new(Runner::default);

/// The runner of the application, which shortcuts and the tray share so that one press is one action.
pub fn runner() -> &'static Runner {
    &RUNNER
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Runner {
    /// Gives the API the actions go through, once it exists.
    pub fn attach(&self, api: Arc<Api>) {
        *lock(&self.api) = Some(api);
    }

    /// Whether this is a new press of `action`, and not the echo of the last one. An echo counts as
    /// the last one too.
    fn fresh(&self, action: Action, now: Instant) -> bool {
        let before = lock(&self.recent).insert(action, now);
        before.is_none_or(|at| now.saturating_duration_since(at) >= SAME_PRESS)
    }

    /// The desktop says that the key of `action` is down: false when it was already, as a key that is
    /// held repeats itself.
    pub fn key_down(&self, action: Action, now: Instant) -> bool {
        let before = lock(&self.down).insert(action, now);
        before.is_none_or(|at| now.saturating_duration_since(at) >= HELD)
    }

    /// The desktop says that the key of `action` is up.
    pub fn key_up(&self, action: Action) {
        lock(&self.down).remove(&action);
    }

    /// What a press of the emergency writes on the console `id`, whose channels are `muted` or not.
    fn emergency(&self, id: SessionId, muted: &[bool]) -> Vec<(usize, bool)> {
        let mut silenced = lock(&self.silenced);
        let memory = silenced.entry(id).or_default();
        memory.follow(muted);
        let (writes, channels) = mute_all_plan(muted, &memory.channels());
        if !writes.is_empty() {
            memory.0 = channels.into_iter().map(|channel| (channel, false)).collect();
        }
        writes
    }

    /// Follows the channels the emergency silenced, on every console, and says what its next press does
    /// on the one shown. To be called when a channel changes.
    pub fn follow(&self) -> Emergency {
        let Some(api) = lock(&self.api).clone() else { return Emergency::default() };
        let muted = |entry: &Entry| -> Vec<bool> {
            entry.hub.snapshot().state.strips.iter().map(|s| s.muted).collect()
        };
        let mut silenced = lock(&self.silenced);
        for entry in api.roster().entries() {
            if let Some(memory) = silenced.get_mut(&entry.remote.id()).filter(|m| !m.0.is_empty()) {
                memory.follow(&muted(&entry));
            }
        }
        let Some(shown) = api.roster().shown() else { return Emergency::default() };
        silenced.entry(shown.remote.id()).or_default().next(&muted(&shown))
    }

    /// Does what `action` says, once. The error is in words for the person.
    pub fn run(&self, action: Action) -> Result<(), String> {
        if !self.fresh(action, Instant::now()) {
            return Ok(());
        }
        match action {
            Action::Tile(id) => return soundboard::trigger(id, Gesture::Whole).map_err(|e| e.to_string()),
            Action::StopSounds => {
                soundboard::stop(None);
                return Ok(());
            }
            Action::Composition(id) => {
                return crate::compositions::run::runner()
                    .start(&crate::compositions::Reference::Id(id))
                    .map(|_| ());
            }
            _ => {}
        }
        let api = lock(&self.api).clone().ok_or_else(|| tr!("OpenStentor is not ready yet."))?;
        let console = api.roster().shown().ok_or_else(|| tr!("No console is connected."))?;
        let snapshot = console.hub.snapshot();
        let state = &snapshot.state;
        let strip = |n: u8| state.strips.get(usize::from(n) - 1);
        let commands = match action {
            Action::Record => {
                let recorder = read::recorder(state.tree.as_deref());
                vec![match recorder.state.as_str() {
                    "idle" => Command::RecorderStart,
                    "recording" | "paused" => Command::RecorderStop,
                    _ => return Err(tr!("The console cannot record now.")),
                }]
            }
            Action::Marker => vec![Command::RecorderMarker],
            Action::Mute(n) => {
                let muted =
                    strip(n).map(|s| s.muted).ok_or_else(|| tr!("This console has no such channel."))?;
                vec![Command::ChannelMute { channel: u32::from(n).into(), muted: !muted }]
            }
            Action::Listen(n) => {
                let on =
                    strip(n).map(|s| s.listening).ok_or_else(|| tr!("This console has no such channel."))?;
                vec![Command::ChannelListen { channel: u32::from(n).into(), on: !on }]
            }
            Action::Tile(_) | Action::StopSounds | Action::Composition(_) => return Ok(()),
            Action::Pad(n) => {
                vec![Command::PadPress { bank: u8::try_from(state.bank + 1).unwrap_or(1), pad: n }]
            }
            Action::MuteAll => {
                let muted: Vec<bool> = state.strips.iter().map(|s| s.muted).collect();
                self.emergency(console.remote.id(), &muted)
                    .into_iter()
                    .filter_map(|(i, muted)| {
                        let channel = u32::try_from(i + 1).ok()?.into();
                        Some(Command::ChannelMute { channel, muted })
                    })
                    .collect()
            }
        };
        for command in commands {
            api.execute_at(console.remote.id(), command, Access::Local).map_err(|e| e.message)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_name_that_leads_back_to_it() {
        let mut all = Action::all();
        all.retain(|a| !matches!(a, Action::Tile(_) | Action::Composition(_)));
        assert_eq!(all.len(), 3 + 9 + 8 + 6 + 1);
        all.push(Action::Tile(12));
        all.push(Action::Composition(3));
        for action in &all {
            assert_eq!(Action::from_id(&action.id()), Some(*action), "{}", action.id());
        }
        let mut ids: Vec<String> = all.iter().map(|a| a.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
        for wrong in [
            "",
            "mute",
            "mute-0",
            "mute-10",
            "pad-9",
            "listen-7",
            "mute-x",
            "volume-1",
            "sound-",
            "sound-x",
            "stop",
            "composition-",
            "composition-x",
        ] {
            assert_eq!(Action::from_id(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_tile_has_its_own_shortcut_and_the_command_that_plays_it() {
        assert_eq!(Action::Tile(12).id(), "sound-12");
        assert_eq!(Action::from_id("sound-12"), Some(Action::Tile(12)));
        assert_eq!(Action::from_id("stop-sounds"), Some(Action::StopSounds));
        assert_eq!(quoted("Sad trombone"), "'Sad trombone'");
        assert_eq!(quoted("Don't"), "'Don'\\''t'");
        assert!(Action::Tile(4_000_000_000).command().ends_with("sound list"), "a tile that is gone");
    }

    #[test]
    fn the_command_line_does_the_same() {
        assert!(Action::Record.command().ends_with("record toggle"));
        assert!(Action::Mute(3).command().ends_with("channel 3 mute toggle"));
        assert!(Action::Pad(4).command().ends_with("pad shown 4"));
        assert!(Action::StopSounds.command().ends_with("sound stop"));
        assert!(Action::MuteAll.command().ends_with("mute-all toggle"));
        assert!(Action::all().iter().all(|a| a.command().starts_with("openstentor ")));
    }

    #[test]
    fn the_emergency_mutes_everything_and_the_second_press_puts_back() {
        let (writes, silenced) = mute_all_plan(&[false, true, false], &[]);
        assert_eq!(writes, vec![(0, true), (2, true)]);
        assert_eq!(silenced, vec![0, 2]);
        let (back, forgotten) = mute_all_plan(&[true, true, true], &silenced);
        assert_eq!(back, vec![(0, false), (2, false)]);
        assert!(forgotten.is_empty());
    }

    #[test]
    fn a_channel_unmuted_by_hand_is_not_muted_again_by_the_second_press() {
        let (_, silenced) = mute_all_plan(&[false, true, false], &[]);
        let (back, forgotten) = mute_all_plan(&[false, true, true], &silenced);
        assert_eq!(back, vec![(2, false)], "the first one stays open, the second one stays muted");
        assert!(forgotten.is_empty());
        let (again, _) = mute_all_plan(&[false, true, false], &silenced);
        assert_eq!(again, vec![(0, true), (2, true)], "all of them were put back by hand");
    }

    #[test]
    fn everything_muted_by_hand_stays_muted() {
        assert_eq!(mute_all_plan(&[true, true], &[]), (Vec::new(), Vec::new()));
        assert_eq!(mute_all_plan(&[], &[]), (Vec::new(), Vec::new()));
    }

    #[test]
    fn each_console_has_its_own_memory_of_the_emergency() {
        let runner = Runner::default();
        let (one, two) = (SessionId::next(), SessionId::next());
        assert_eq!(runner.emergency(one, &[false, true]), vec![(0, true)]);
        assert!(runner.emergency(two, &[true, true]).is_empty(), "nothing was silenced there");
        assert_eq!(runner.emergency(two, &[true, false]), vec![(1, true)]);
        assert!(runner.emergency(one, &[]).is_empty(), "a console that is away forgets nothing");
        assert_eq!(runner.emergency(one, &[true, true]), vec![(0, false)]);
        assert!(runner.emergency(one, &[true, true]).is_empty());
        assert_eq!(runner.emergency(two, &[true, true]), vec![(1, false)]);
    }

    #[test]
    fn a_channel_opened_then_muted_by_hand_is_no_longer_the_emergencys() {
        let mut memory = Silenced(vec![(0, false), (2, false)]);
        assert_eq!(memory.next(&[false, false, false]), Emergency::Mutes);
        memory.follow(&[false, false, false]);
        assert_eq!(memory.channels(), [0, 2], "the console has not obeyed yet");
        memory.follow(&[true, false, true]);
        assert_eq!(memory.next(&[true, false, true]), Emergency::PutsBack);
        memory.follow(&[]);
        memory.follow(&[false, false, true]);
        assert_eq!(memory.channels(), [2]);
        memory.follow(&[false, false, false]);
        assert_eq!(memory.next(&[true, false, false]), Emergency::Mutes);
        assert_eq!(memory.next(&[true, true, true]), Emergency::Nothing);
        assert_eq!(memory.next(&[]), Emergency::Mutes);
    }

    #[test]
    fn the_same_press_heard_twice_runs_once() {
        let runner = Runner::default();
        let t = Instant::now();
        assert!(runner.fresh(Action::Record, t));
        assert!(!runner.fresh(Action::Record, t + Duration::from_millis(100)));
        assert!(runner.fresh(Action::Marker, t + Duration::from_millis(100)), "another action");
        assert!(runner.fresh(Action::Record, t + Duration::from_millis(900)), "a new press");
        assert!(!runner.fresh(Action::Record, t + Duration::from_millis(1200)));
        assert!(!runner.fresh(Action::Record, t + Duration::from_millis(1500)), "an echo of the echo");
    }

    #[test]
    fn a_key_held_down_acts_once() {
        let runner = Runner::default();
        let t = Instant::now();
        let at = |ms: u64| t + Duration::from_millis(ms);
        assert!(runner.key_down(Action::MuteAll, at(0)));
        for ms in (660..3000).step_by(40) {
            assert!(!runner.key_down(Action::MuteAll, at(ms)), "{ms} ms");
        }
        assert!(runner.key_down(Action::Marker, at(3000)), "another key");
        runner.key_up(Action::MuteAll);
        assert!(runner.key_down(Action::MuteAll, at(3100)), "pressed again");
        assert!(runner.key_down(Action::MuteAll, at(4200)), "a desktop that never says a key is up");
    }

    #[test]
    fn an_action_before_the_api_exists_says_so() {
        let runner = Runner::default();
        assert!(runner.run(Action::Marker).is_err());
    }
}
