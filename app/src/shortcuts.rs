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
use crate::api::types::Command;
use crate::api::{Api, read};
use crate::background::APP_ID;

/// Channels of a console: six faders and three virtual ones.
pub const CHANNELS: u8 = 9;
/// Pads of a bank on a Pro II; a Duo has six.
pub const PADS: u8 = 8;
/// Channels that have a listen key: the faders.
pub const LISTENS: u8 = 6;
/// The same action heard again within this time is the same press.
pub const SAME_PRESS: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Starts a recording, or stops the one that runs.
    Record,
    Marker,
    /// Mutes every channel, and puts back what was muted before when pressed again.
    MuteAll,
    /// Mutes or unmutes a channel, counted from 1.
    Mute(u8),
    /// Presses a pad of the bank shown on the console, counted from 1.
    Pad(u8),
    /// Listens to a channel, counted from 1.
    Listen(u8),
}

impl Action {
    /// Every action, in the order the page shows them.
    pub fn all() -> Vec<Action> {
        let mut all = vec![Action::Record, Action::Marker, Action::MuteAll];
        all.extend((1..=CHANNELS).map(Action::Mute));
        all.extend((1..=PADS).map(Action::Pad));
        all.extend((1..=LISTENS).map(Action::Listen));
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
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        let number = |text: &str, most: u8| text.parse::<u8>().ok().filter(|n| (1..=most).contains(n));
        match id {
            "record" => Some(Action::Record),
            "marker" => Some(Action::Marker),
            "mute-all" => Some(Action::MuteAll),
            _ => {
                let (kind, n) = id.split_once('-')?;
                match kind {
                    "mute" => number(n, CHANNELS).map(Action::Mute),
                    "pad" => number(n, PADS).map(Action::Pad),
                    "listen" => number(n, LISTENS).map(Action::Listen),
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
        }
    }
}

/// How the command line is started: by name, or through Flatpak when the application is one.
pub fn program() -> String {
    if std::path::Path::new("/.flatpak-info").exists() {
        format!("flatpak run --command=openstentor {APP_ID}")
    } else {
        "openstentor".into()
    }
}

/// The writes that make the emergency: what to set on each channel, and what to remember to put
/// back. When every channel is muted already, the memory is put back, or everything is unmuted
/// when there is none.
pub fn mute_all_plan(muted: &[bool], saved: Option<&[bool]>) -> (Vec<(usize, bool)>, Option<Vec<bool>>) {
    if !muted.is_empty() && muted.iter().all(|m| *m) {
        let target: Vec<bool> = match saved {
            Some(before) if before.len() == muted.len() => before.to_vec(),
            _ => vec![false; muted.len()],
        };
        let writes =
            target.iter().enumerate().filter(|(i, t)| muted[*i] != **t).map(|(i, t)| (i, *t)).collect();
        (writes, None)
    } else {
        let writes = muted.iter().enumerate().filter(|(_, m)| !**m).map(|(i, _)| (i, true)).collect();
        (writes, Some(muted.to_vec()))
    }
}

/// Runs the actions through the API.
#[derive(Default)]
pub struct Runner {
    api: Mutex<Option<Arc<Api>>>,
    recent: Mutex<HashMap<Action, Instant>>,
    before: Mutex<Option<Vec<bool>>>,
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

    /// Whether this is a new press of `action`, and not the echo of the last one.
    fn fresh(&self, action: Action, now: Instant) -> bool {
        let mut recent = lock(&self.recent);
        if recent.get(&action).is_some_and(|at| now.saturating_duration_since(*at) < SAME_PRESS) {
            return false;
        }
        recent.insert(action, now);
        true
    }

    /// Does what `action` says, once. The error is in words for the person.
    pub fn run(&self, action: Action) -> Result<(), String> {
        if !self.fresh(action, Instant::now()) {
            return Ok(());
        }
        let api = lock(&self.api).clone().ok_or_else(|| tr!("OpenStentor is not ready yet."))?;
        let snapshot = api.roster().shown().ok_or_else(|| tr!("No console is connected."))?.hub.snapshot();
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
            Action::Pad(n) => {
                vec![Command::PadPress { bank: u8::try_from(state.bank + 1).unwrap_or(1), pad: n }]
            }
            Action::MuteAll => {
                let muted: Vec<bool> = state.strips.iter().map(|s| s.muted).collect();
                let (writes, remembered) = mute_all_plan(&muted, lock(&self.before).as_deref());
                *lock(&self.before) = remembered;
                writes
                    .into_iter()
                    .filter_map(|(i, muted)| {
                        let channel = u32::try_from(i + 1).ok()?.into();
                        Some(Command::ChannelMute { channel, muted })
                    })
                    .collect()
            }
        };
        for command in commands {
            api.execute(command, None, Access::Local).map_err(|e| e.message)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_name_that_leads_back_to_it() {
        let all = Action::all();
        assert_eq!(all.len(), 3 + 9 + 8 + 6);
        for action in &all {
            assert_eq!(Action::from_id(&action.id()), Some(*action), "{}", action.id());
        }
        let mut ids: Vec<String> = all.iter().map(|a| a.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
        for wrong in ["", "mute", "mute-0", "mute-10", "pad-9", "listen-7", "mute-x", "volume-1"] {
            assert_eq!(Action::from_id(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_command_line_does_the_same() {
        assert!(Action::Record.command().ends_with("record toggle"));
        assert!(Action::Mute(3).command().ends_with("channel 3 mute toggle"));
        assert!(Action::Pad(4).command().ends_with("pad shown 4"));
        assert!(Action::MuteAll.command().ends_with("mute-all toggle"));
        assert!(Action::all().iter().all(|a| a.command().starts_with("openstentor ")));
    }

    #[test]
    fn the_emergency_mutes_everything_and_the_second_press_puts_back() {
        let (writes, remembered) = mute_all_plan(&[false, true, false], None);
        assert_eq!(writes, vec![(0, true), (2, true)]);
        assert_eq!(remembered, Some(vec![false, true, false]));
        let (back, forgotten) = mute_all_plan(&[true, true, true], remembered.as_deref());
        assert_eq!(back, vec![(0, false), (2, false)]);
        assert_eq!(forgotten, None);
    }

    #[test]
    fn without_a_memory_the_second_press_unmutes_everything() {
        let (writes, remembered) = mute_all_plan(&[true, true], None);
        assert_eq!(writes, vec![(0, false), (1, false)]);
        assert_eq!(remembered, None);
        let (nothing, _) = mute_all_plan(&[], None);
        assert!(nothing.is_empty());
    }

    #[test]
    fn the_same_press_heard_twice_runs_once() {
        let runner = Runner::default();
        let t = Instant::now();
        assert!(runner.fresh(Action::Record, t));
        assert!(!runner.fresh(Action::Record, t + Duration::from_millis(100)));
        assert!(runner.fresh(Action::Marker, t + Duration::from_millis(100)), "another action");
        assert!(runner.fresh(Action::Record, t + Duration::from_millis(900)), "a new press");
    }

    #[test]
    fn an_action_before_the_api_exists_says_so() {
        let runner = Runner::default();
        assert!(runner.run(Action::Marker).is_err());
    }
}
