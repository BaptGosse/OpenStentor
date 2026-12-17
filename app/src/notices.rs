//! Notifications of the desktop: when one is worth sending, and what it says.
//!
//! The rules live here and know nothing of the desktop: they are told what happens to each console
//! and answer with the notice to show, if any. The first two kinds may speak while a recording
//! runs; the others wait for it to end. Nothing is said about what the person has just done in the
//! window, and nothing twice for the same event.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use openstentor_i18n::{tr, trn};

use crate::pages::recordings::clock_text;
use crate::prefs::Preferences;

/// Recording time left under which the space is said to be nearly full.
pub const NEARLY_FULL_S: u64 = 15 * 60;
/// How long a copy or an export has to take before its end is worth a notice.
pub const LONG_JOB: Duration = Duration::from_secs(20);
/// Two notices of one kind closer than this are one event told twice.
const REPEAT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// The console went away during a recording.
    Lost,
    /// The recording space is nearly full.
    Full,
    /// A recording ended.
    Ended,
    /// A long copy or export is finished.
    Copied,
    /// The console is back.
    Back,
}

impl Kind {
    /// Whether it may be said while a recording runs.
    fn may_interrupt(self) -> bool {
        matches!(self, Kind::Lost | Kind::Full)
    }

    /// Whether it is about something the person does in the window.
    fn follows_the_window(self) -> bool {
        matches!(self, Kind::Ended | Kind::Copied)
    }
}

/// Which kinds the person wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    pub lost: bool,
    pub full: bool,
    pub ended: bool,
    pub copied: bool,
    pub back: bool,
}

impl Switches {
    pub fn of(prefs: &Preferences) -> Switches {
        Switches {
            lost: prefs.notify_lost,
            full: prefs.notify_full,
            ended: prefs.notify_ended,
            copied: prefs.notify_copied,
            back: prefs.notify_back,
        }
    }

    fn wants(self, kind: Kind) -> bool {
        match kind {
            Kind::Lost => self.lost,
            Kind::Full => self.full,
            Kind::Ended => self.ended,
            Kind::Copied => self.copied,
            Kind::Back => self.back,
        }
    }
}

/// What a button of a notice does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Opens the copy of the last recording of this console, which is not started.
    CopyRecording { console: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub kind: Kind,
    pub title: String,
    pub body: String,
    pub offer: Option<Offer>,
    /// The words of the button of `offer`.
    pub button: Option<String>,
}

/// A copy or an export that is over.
#[derive(Clone, Debug, PartialEq)]
pub struct Finished {
    pub text: String,
    pub failed: bool,
    pub took: Duration,
}

/// What is known of one console between two events.
#[derive(Default)]
struct Memory {
    /// Whether it answered at the last word of its link; unknown before the first one.
    live: Option<bool>,
    recording: bool,
    elapsed_ms: i64,
    warned: bool,
    away: bool,
}

#[derive(Default)]
pub struct Policy {
    switches: Option<Switches>,
    consoles: HashMap<String, Memory>,
    told: HashMap<Kind, Instant>,
}

/// Whether a state of the link of the API says that the console answers; `None` while it is only
/// coming back or being read again, which says nothing.
pub fn presence(state: &str) -> Option<bool> {
    match state {
        "connected" | "demo" => Some(true),
        "connecting" | "resyncing" => None,
        _ => Some(false),
    }
}

fn name_of(console: &str) -> String {
    if console.is_empty() { tr!("The console") } else { console.to_string() }
}

impl Policy {
    pub fn new(switches: Switches) -> Policy {
        Policy { switches: Some(switches), ..Policy::default() }
    }

    pub fn set_switches(&mut self, switches: Switches) {
        self.switches = Some(switches);
    }

    /// Whether any console records or has a recording paused.
    pub fn recording(&self) -> bool {
        self.consoles.values().any(|m| m.recording)
    }

    /// Lets a notice through unless the rules hold it back, and remembers that it was told.
    fn allow(&mut self, kind: Kind, front: bool, quiet: bool, now: Instant) -> bool {
        let wanted = self.switches.is_some_and(|s| s.wants(kind));
        let hidden = front && kind.follows_the_window();
        let silenced = quiet && !kind.may_interrupt();
        let again = self.told.get(&kind).is_some_and(|at| now.saturating_duration_since(*at) < REPEAT);
        if !wanted || hidden || silenced || again {
            return false;
        }
        self.told.insert(kind, now);
        true
    }

    /// The link of a console is `state` (a word of the API). `front` says that the window is in
    /// front.
    pub fn link(&mut self, console: &str, state: &str, front: bool, now: Instant) -> Option<Notice> {
        let live = presence(state)?;
        let memory = self.consoles.entry(console.to_string()).or_default();
        let before = memory.live.replace(live);
        let was_recording = memory.recording;
        let came_back = live && memory.away;
        if live {
            memory.away = false;
        } else if before == Some(true) {
            memory.away = true;
        }
        let lost = before == Some(true) && !live && was_recording;
        let kind = if lost {
            Kind::Lost
        } else if came_back {
            Kind::Back
        } else {
            return None;
        };
        let quiet = self.recording();
        if !self.allow(kind, front, quiet, now) {
            return None;
        }
        let name = name_of(console);
        Some(match kind {
            Kind::Lost => Notice {
                kind,
                title: tr!("{console} went away during a recording", console = name),
                body: tr!("Check the USB cable and the power of the console."),
                offer: None,
                button: None,
            },
            _ => Notice {
                kind,
                title: tr!("{console} is back", console = name),
                body: tr!("OpenStentor is connected to it again."),
                offer: None,
                button: None,
            },
        })
    }

    /// The recorder of a console is in `state` (a word of the API).
    pub fn recorder(
        &mut self,
        console: &str,
        state: &str,
        elapsed_ms: i64,
        remaining_s: Option<u64>,
        front: bool,
        now: Instant,
    ) -> Vec<Notice> {
        let running = matches!(state, "recording" | "paused");
        let idle = state == "idle";
        let memory = self.consoles.entry(console.to_string()).or_default();
        let mut kinds = Vec::new();
        let mut length = 0;
        if running {
            memory.recording = true;
            memory.elapsed_ms = memory.elapsed_ms.max(elapsed_ms);
            if !memory.warned && remaining_s.is_some_and(|left| left < NEARLY_FULL_S) {
                memory.warned = true;
                kinds.push(Kind::Full);
            }
        } else if idle {
            if memory.recording && memory.live != Some(false) {
                kinds.push(Kind::Ended);
                length = memory.elapsed_ms;
            }
            memory.recording = false;
            memory.warned = false;
            memory.elapsed_ms = 0;
        }
        let quiet = self.recording();
        let name = name_of(console);
        let mut notices = Vec::new();
        for kind in kinds {
            if length == 0 && kind == Kind::Ended || !self.allow(kind, front, quiet, now) {
                continue;
            }
            notices.push(match kind {
                Kind::Full => {
                    let minutes = (remaining_s.unwrap_or(0) / 60).max(1);
                    Notice {
                        kind,
                        title: tr!("Recording space nearly full"),
                        body: trn!(
                            "About {n} minute of recording left on {console}.",
                            "About {n} minutes of recording left on {console}.",
                            minutes,
                            console = name
                        ),
                        offer: None,
                        button: None,
                    }
                }
                _ => Notice {
                    kind,
                    title: tr!("Recording ended"),
                    body: tr!("{length} recorded on {console}.", length = clock_text(length), console = name),
                    offer: Some(Offer::CopyRecording { console: console.to_string() }),
                    button: Some(tr!("Copy it")),
                },
            });
        }
        notices
    }

    /// A copy or an export is over.
    pub fn finished(&mut self, job: &Finished, front: bool, now: Instant) -> Option<Notice> {
        if job.took < LONG_JOB {
            return None;
        }
        let quiet = self.recording();
        if !self.allow(Kind::Copied, front, quiet, now) {
            return None;
        }
        let title = if job.failed { tr!("The copy did not finish") } else { tr!("The copy is finished") };
        Some(Notice { kind: Kind::Copied, title, body: job.text.clone(), offer: None, button: None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Switches {
        Switches { lost: true, full: true, ended: true, copied: true, back: true }
    }

    fn later(start: Instant, seconds: u64) -> Instant {
        start + Duration::from_secs(seconds)
    }

    fn recording(policy: &mut Policy, now: Instant, elapsed_ms: i64, left: Option<u64>) -> Vec<Notice> {
        policy.recorder("Studio", "recording", elapsed_ms, left, false, now)
    }

    #[test]
    fn a_lost_console_is_told_only_during_a_recording() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        assert!(policy.link("Studio", "connected", false, t).is_none());
        assert!(policy.link("Studio", "searching", false, t).is_none(), "nothing was recording");
        assert!(policy.link("Studio", "connected", false, later(t, 60)).is_some(), "back, and wanted");

        let mut policy = Policy::new(all());
        policy.link("Studio", "connected", false, t);
        recording(&mut policy, t, 5000, None);
        let lost = policy.link("Studio", "searching", false, later(t, 20)).expect("told");
        assert_eq!(lost.kind, Kind::Lost);
        assert!(lost.title.contains("Studio"));
        assert!(policy.link("Studio", "failed", false, later(t, 21)).is_none(), "once per absence");
    }

    #[test]
    fn a_console_that_is_read_again_is_not_away() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        policy.link("Studio", "connected", false, t);
        recording(&mut policy, t, 1000, None);
        assert!(policy.link("Studio", "resyncing", false, later(t, 1)).is_none());
        assert!(policy.link("Studio", "connected", false, later(t, 2)).is_none());
    }

    #[test]
    fn the_return_is_silent_while_a_recording_runs_and_unwanted_at_first() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        policy.link("Studio", "connected", false, t);
        recording(&mut policy, t, 1000, None);
        policy.link("Studio", "searching", false, later(t, 5));
        assert!(policy.link("Studio", "connected", false, later(t, 30)).is_none(), "a recording runs");

        let mut silent = Policy::new(Switches { back: false, ..all() });
        silent.link("Studio", "connected", false, t);
        silent.link("Studio", "searching", false, later(t, 5));
        assert!(silent.link("Studio", "connected", false, later(t, 30)).is_none());
    }

    #[test]
    fn a_nearly_full_space_is_told_once_per_recording() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        assert!(recording(&mut policy, t, 1000, Some(3600)).is_empty());
        let told = recording(&mut policy, later(t, 1), 2000, Some(840));
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].kind, Kind::Full);
        assert!(told[0].body.contains("14"), "{}", told[0].body);
        assert!(recording(&mut policy, later(t, 2), 3000, Some(839)).is_empty());
        policy.recorder("Studio", "idle", 0, None, true, later(t, 3));
        assert_eq!(recording(&mut policy, later(t, 60), 1000, Some(100)).len(), 1, "a new recording");
    }

    #[test]
    fn an_ended_recording_says_its_length_and_offers_the_copy() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        recording(&mut policy, t, 61_000, Some(7200));
        recording(&mut policy, later(t, 2), 63_000, Some(7200));
        let told = policy.recorder("Studio", "idle", 0, None, false, later(t, 3));
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].kind, Kind::Ended);
        assert!(told[0].body.contains("01:03"), "{}", told[0].body);
        assert_eq!(told[0].offer, Some(Offer::CopyRecording { console: "Studio".into() }));
        assert!(told[0].button.is_some());
        assert!(policy.recorder("Studio", "idle", 0, None, false, later(t, 4)).is_empty(), "once");
    }

    #[test]
    fn nothing_is_said_of_what_the_window_just_did() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        recording(&mut policy, t, 9000, None);
        assert!(policy.recorder("Studio", "idle", 0, None, true, later(t, 1)).is_empty());
        let job =
            Finished { text: "3 recordings copied".into(), failed: false, took: Duration::from_secs(90) };
        assert!(policy.finished(&job, true, later(t, 100)).is_none(), "the window is in front");
        assert!(policy.finished(&job, false, later(t, 100)).is_some());
    }

    #[test]
    fn only_a_long_job_is_told() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        let quick = Finished { text: "done".into(), failed: false, took: Duration::from_secs(3) };
        assert!(policy.finished(&quick, false, t).is_none());
        let slow = Finished { text: "done".into(), failed: true, took: Duration::from_secs(45) };
        let told = policy.finished(&slow, false, later(t, 1)).expect("told");
        assert_eq!(told.body, "done");
        assert!(policy.finished(&slow, false, later(t, 2)).is_none(), "one event is one notice");
    }

    #[test]
    fn a_copy_waits_for_the_end_of_a_recording() {
        let t = Instant::now();
        let mut policy = Policy::new(all());
        recording(&mut policy, t, 1000, None);
        let job = Finished { text: "done".into(), failed: false, took: Duration::from_secs(45) };
        assert!(policy.finished(&job, false, later(t, 1)).is_none());
    }

    #[test]
    fn a_switch_that_is_off_silences_its_kind() {
        let t = Instant::now();
        let mut policy = Policy::new(Switches { ended: false, full: false, ..all() });
        assert!(recording(&mut policy, t, 1000, Some(60)).is_empty());
        assert!(policy.recorder("Studio", "idle", 0, None, false, later(t, 1)).is_empty());
        policy.set_switches(all());
        recording(&mut policy, later(t, 30), 1000, None);
        assert_eq!(policy.recorder("Studio", "idle", 0, None, false, later(t, 31)).len(), 1);
    }

    #[test]
    fn the_words_of_the_link_say_who_answers() {
        assert_eq!(presence("connected"), Some(true));
        assert_eq!(presence("demo"), Some(true));
        assert_eq!(presence("searching"), Some(false));
        assert_eq!(presence("failed"), Some(false));
        assert_eq!(presence("resyncing"), None);
        assert_eq!(presence("connecting"), None);
    }
}
