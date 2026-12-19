//! Runs a composition: its steps one after another on a worker thread, with a progress that the
//! window, the API and the phone follow. The steps themselves are done by [`Hands`], which the
//! application fills with the executors that already exist (the bindings, OBS, the interface), and
//! which a test fills with a fake.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use openstentor_i18n::{tr, trn};

use super::catalogue::{describe, problem};
use super::{Composition, Reference, Task};
use crate::api::hub::Feed;
use crate::api::obs::{self, Do};
use crate::api::types::{CompositionInfo, Event};
use crate::api::{Api, midi};

/// How long a question waits for its answer before the composition ends.
pub const ANSWER_WAIT: Duration = Duration::from_secs(120);
/// How often a wait looks at the stop key.
const TICK: Duration = Duration::from_millis(50);

/// What the person answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    /// The composition was stopped, or nobody answered in time.
    Gone,
}

/// Does what the steps say.
pub trait Hands {
    /// Does a step that is not a wait or a question; the error says in words why it failed.
    fn perform(&mut self, task: &Task) -> Result<(), String>;
    /// Waits `ms` milliseconds; false when the composition was stopped meanwhile.
    fn pause(&mut self, ms: u32) -> bool;
    fn ask(&mut self, message: &str) -> Answer;
    fn stopped(&self) -> bool;
}

/// How a run ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// It went to the end, with the steps that failed on the way (the composition goes on after an error).
    DoneWith {
        failed: usize,
    },
    /// The step `at` (from 1) failed and the composition stopped there.
    Failed {
        at: usize,
        why: String,
    },
    Stopped {
        at: usize,
    },
    Declined {
        at: usize,
    },
}

/// What a run tells while it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Started {
        total: usize,
    },
    Step {
        at: usize,
        total: usize,
        text: String,
    },
    Asking {
        at: usize,
        total: usize,
        message: String,
    },
    /// A step failed and the composition goes on.
    Slipped {
        at: usize,
        total: usize,
        why: String,
    },
    Ended(Outcome),
}

/// Runs the steps of `composition` in order. The first step that fails stops it, unless the
/// composition goes on after an error.
pub fn run(composition: &Composition, hands: &mut dyn Hands, tell: &mut dyn FnMut(Progress)) -> Outcome {
    let total = composition.steps.len();
    tell(Progress::Started { total });
    let mut failed = 0;
    let outcome = 'steps: {
        for (i, task) in composition.steps.iter().enumerate() {
            let at = i + 1;
            if hands.stopped() {
                break 'steps Outcome::Stopped { at };
            }
            match task {
                Task::Wait { ms } => {
                    tell(Progress::Step { at, total, text: describe(task) });
                    if !hands.pause(*ms) {
                        break 'steps Outcome::Stopped { at };
                    }
                }
                Task::Confirm { message } => {
                    tell(Progress::Asking { at, total, message: message.clone() });
                    match hands.ask(message) {
                        Answer::Yes => {}
                        Answer::No => break 'steps Outcome::Declined { at },
                        Answer::Gone => break 'steps Outcome::Stopped { at },
                    }
                }
                _ => {
                    tell(Progress::Step { at, total, text: describe(task) });
                    if let Err(why) = hands.perform(task) {
                        if composition.keep_going {
                            failed += 1;
                            tell(Progress::Slipped { at, total, why });
                        } else {
                            break 'steps Outcome::Failed { at, why };
                        }
                    }
                }
            }
        }
        if failed == 0 { Outcome::Done } else { Outcome::DoneWith { failed } }
    };
    tell(Progress::Ended(outcome.clone()));
    outcome
}

/// What a run is doing now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub id: u32,
    pub name: String,
    pub at: usize,
    pub total: usize,
    pub text: String,
    /// The question it waits for an answer to.
    pub asking: Option<String>,
}

#[derive(Default)]
struct State {
    running: Option<Running>,
    stop: Option<Arc<AtomicBool>>,
    answer: Option<bool>,
    /// What the last run said at its end, in words.
    last: Option<String>,
}

/// The one composition that runs at a time.
pub struct Runner {
    state: Mutex<State>,
    wake: Condvar,
    api: Mutex<Option<Arc<Api>>>,
    feed: Mutex<Option<Arc<Feed>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

static RUNNER: LazyLock<Runner> = LazyLock::new(|| Runner {
    state: Mutex::new(State::default()),
    wake: Condvar::new(),
    api: Mutex::new(None),
    feed: Mutex::new(None),
});

pub fn runner() -> &'static Runner {
    &RUNNER
}

/// What a request to run gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub id: u32,
    pub name: String,
    pub steps: usize,
}

/// Words for the end of a run.
pub fn words(name: &str, outcome: &Outcome) -> String {
    match outcome {
        Outcome::Done => tr!("{name} is done.", name = name),
        Outcome::DoneWith { failed } => {
            trn!(
                "{name} is done, but {n} step failed.",
                "{name} is done, but {n} steps failed.",
                *failed,
                name = name
            )
        }
        Outcome::Failed { at, why } => {
            tr!("{name} stopped at step {at}: {why}", name = name, at = at, why = why)
        }
        Outcome::Stopped { at } => tr!("{name} was stopped at step {at}.", name = name, at = at),
        Outcome::Declined { at } => {
            tr!("{name} was stopped at step {at}: the answer was no.", name = name, at = at)
        }
    }
}

impl Runner {
    /// Gives the runner what it needs to act: the interface of the console and the feed of events.
    pub fn bind(&self, api: Arc<Api>, feed: Arc<Feed>) {
        *lock(&self.api) = Some(api);
        *lock(&self.feed) = Some(feed);
    }

    /// Lets go of them, and stops what runs.
    pub fn unbind(&self) {
        self.stop();
        *lock(&self.api) = None;
        *lock(&self.feed) = None;
    }

    pub fn running(&self) -> Option<Running> {
        lock(&self.state).running.clone()
    }

    pub fn last(&self) -> Option<String> {
        lock(&self.state).last.clone()
    }

    /// Stops the composition that runs; it ends at the step it is on.
    pub fn stop(&self) {
        let state = lock(&self.state);
        if let Some(stop) = &state.stop {
            stop.store(true, Ordering::SeqCst);
        }
        self.wake.notify_all();
    }

    /// Gives the answer to the question that waits. False when none waits.
    pub fn answer(&self, yes: bool) -> bool {
        let mut state = lock(&self.state);
        if state.running.as_ref().is_none_or(|r| r.asking.is_none()) {
            return false;
        }
        state.answer = Some(yes);
        self.wake.notify_all();
        true
    }

    fn emit(&self, info: CompositionInfo) {
        if let Some(feed) = lock(&self.feed).clone() {
            feed.emit_application(Event::Composition(info));
        }
    }

    /// Starts the composition `reference` names and returns at once. The words say why it did not.
    pub fn start(&'static self, reference: &Reference) -> Result<Started, String> {
        let api = lock(&self.api).clone().ok_or_else(|| tr!("OpenStentor is not ready yet."))?;
        let composition = super::find(reference).ok_or_else(|| match reference {
            Reference::Id(_) => tr!("This composition no longer exists."),
            Reference::Name(name) => tr!("No composition is called {name}.", name = name),
        })?;
        if composition.steps.is_empty() {
            return Err(tr!("{name} has no step yet.", name = composition.name));
        }
        if let Some((n, why)) =
            composition.steps.iter().enumerate().find_map(|(i, t)| problem(t).map(|why| (i + 1, why)))
        {
            return Err(tr!(
                "Step {n} of {name} is not finished: {why}",
                n = n,
                name = composition.name,
                why = why
            ));
        }
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut state = lock(&self.state);
            if let Some(running) = &state.running {
                return Err(tr!("{name} is still running.", name = running.name));
            }
            state.running = Some(Running {
                id: composition.id,
                name: composition.name.clone(),
                at: 0,
                total: composition.steps.len(),
                text: String::new(),
                asking: None,
            });
            state.stop = Some(stop.clone());
            state.answer = None;
        }
        let started =
            Started { id: composition.id, name: composition.name.clone(), steps: composition.steps.len() };
        let spawned = std::thread::Builder::new().name("composition".into()).spawn(move || {
            let mut hands = Live { api, stop, runner: self };
            let mut tell = |progress: Progress| self.progress(&composition, &progress);
            run(&composition, &mut hands, &mut tell);
        });
        if spawned.is_err() {
            let mut state = lock(&self.state);
            state.running = None;
            state.stop = None;
            return Err(tr!("The composition could not start."));
        }
        Ok(started)
    }

    fn progress(&self, composition: &Composition, progress: &Progress) {
        let info = |state: &str, step: usize, text: String| CompositionInfo {
            id: composition.id,
            name: composition.name.clone(),
            state: state.into(),
            step: u32::try_from(step).unwrap_or(u32::MAX),
            steps: u32::try_from(composition.steps.len()).unwrap_or(u32::MAX),
            text,
        };
        let event = match progress {
            Progress::Started { .. } => info("started", 0, String::new()),
            Progress::Step { at, text, .. } => {
                if let Some(running) = lock(&self.state).running.as_mut() {
                    running.at = *at;
                    running.text = text.clone();
                    running.asking = None;
                }
                info("step", *at, text.clone())
            }
            Progress::Asking { at, message, .. } => {
                let question = if message.trim().is_empty() { tr!("Go on?") } else { message.clone() };
                if let Some(running) = lock(&self.state).running.as_mut() {
                    running.at = *at;
                    running.text = question.clone();
                    running.asking = Some(question.clone());
                }
                crate::desktop::say(tr!(
                    "{name} asks: {question} Answer in Broadcast, Compositions.",
                    name = composition.name,
                    question = question
                ));
                info("waiting", *at, question)
            }
            Progress::Slipped { at, why, .. } => info("failed", *at, why.clone()),
            Progress::Ended(outcome) => {
                let text = words(&composition.name, outcome);
                {
                    let mut state = lock(&self.state);
                    state.running = None;
                    state.stop = None;
                    state.answer = None;
                    state.last = Some(text.clone());
                }
                if matches!(outcome, Outcome::Failed { .. } | Outcome::DoneWith { .. }) {
                    crate::desktop::say(text.clone());
                }
                let (word, at) = match outcome {
                    Outcome::Done | Outcome::DoneWith { .. } => ("done", composition.steps.len()),
                    Outcome::Failed { at, .. } => ("failed", *at),
                    Outcome::Stopped { at } => ("stopped", *at),
                    Outcome::Declined { at } => ("declined", *at),
                };
                info(word, at, text)
            }
        };
        self.emit(event);
    }
}

/// The hands of the application: what the bindings, OBS and the interface already do.
struct Live {
    api: Arc<Api>,
    stop: Arc<AtomicBool>,
    runner: &'static Runner,
}

fn obs_failure(request: &Do) -> Result<(), String> {
    obs::global().perform(request).map_err(|failure| failure.text())
}

impl Hands for Live {
    fn perform(&mut self, task: &Task) -> Result<(), String> {
        match task {
            Task::Action { action } => midi::execute(action, None, &self.api),
            Task::ObsCut => obs_failure(&Do::Cut),
            Task::ObsFade { scene } => obs_failure(&Do::Fade(scene.clone())),
            Task::ObsMedia { input } => obs_failure(&Do::MediaToggle(input.clone())),
            Task::ObsVolume { input, db } => {
                obs_failure(&Do::Volume { input: input.clone(), db: obs::volume_for_obs(*db) })
            }
            Task::ObsStudio { on } => obs_failure(&Do::Studio(*on)),
            Task::Wait { .. } | Task::Confirm { .. } => Ok(()),
        }
    }

    fn pause(&mut self, ms: u32) -> bool {
        let end = Instant::now() + Duration::from_millis(u64::from(ms));
        while Instant::now() < end {
            if self.stopped() {
                return false;
            }
            std::thread::sleep(TICK.min(end.saturating_duration_since(Instant::now())));
        }
        !self.stopped()
    }

    fn ask(&mut self, _message: &str) -> Answer {
        let end = Instant::now() + ANSWER_WAIT;
        let mut state = lock(&self.runner.state);
        state.answer = None;
        loop {
            if self.stop.load(Ordering::SeqCst) {
                return Answer::Gone;
            }
            if let Some(yes) = state.answer.take() {
                if let Some(running) = state.running.as_mut() {
                    running.asking = None;
                }
                return if yes { Answer::Yes } else { Answer::No };
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Answer::Gone;
            }
            state = self
                .runner
                .wake
                .wait_timeout(state, left.min(Duration::from_millis(500)))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

/// Runs the composition `id` for a pad, a shortcut or a video pad, and tells the person in the window
/// when it cannot start.
pub fn start_from_pad(id: u32) {
    if let Err(why) = runner().start(&Reference::Id(id)) {
        crate::desktop::say(why);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake {
        done: RefCell<Vec<String>>,
        waited: Vec<u32>,
        fail_on: Vec<usize>,
        answers: Vec<Answer>,
        stop_after: Option<usize>,
        calls: usize,
        stop_during_pause: bool,
    }

    impl Hands for Fake {
        fn perform(&mut self, task: &Task) -> Result<(), String> {
            self.calls += 1;
            self.done.borrow_mut().push(describe(task));
            if self.fail_on.contains(&self.calls) { Err(format!("boom {}", self.calls)) } else { Ok(()) }
        }

        fn pause(&mut self, ms: u32) -> bool {
            self.waited.push(ms);
            !self.stop_during_pause
        }

        fn ask(&mut self, _message: &str) -> Answer {
            if self.answers.is_empty() { Answer::Gone } else { self.answers.remove(0) }
        }

        fn stopped(&self) -> bool {
            self.stop_after.is_some_and(|n| self.calls >= n)
        }
    }

    fn scene(name: &str) -> Task {
        Task::ObsFade { scene: name.into() }
    }

    fn composition(steps: Vec<Task>, keep_going: bool) -> Composition {
        Composition { id: 1, name: "Interview".into(), colour: 0, steps, keep_going }
    }

    fn go(composition: &Composition, hands: &mut Fake) -> (Outcome, Vec<Progress>) {
        let mut told = Vec::new();
        let outcome = run(composition, hands, &mut |p| told.push(p));
        (outcome, told)
    }

    #[test]
    fn the_steps_run_in_order_and_the_waits_are_kept() {
        let c = composition(
            vec![scene("A"), Task::Wait { ms: 250 }, scene("B"), Task::Wait { ms: 10 }, scene("C")],
            false,
        );
        let mut hands = Fake::default();
        let (outcome, told) = go(&c, &mut hands);
        assert_eq!(outcome, Outcome::Done);
        assert_eq!(hands.done.borrow().len(), 3);
        assert!(hands.done.borrow()[0].contains('A') && hands.done.borrow()[2].contains('C'));
        assert_eq!(hands.waited, vec![250, 10]);
        assert_eq!(told.first(), Some(&Progress::Started { total: 5 }));
        assert_eq!(told.last(), Some(&Progress::Ended(Outcome::Done)));
        let steps: Vec<usize> = told
            .iter()
            .filter_map(|p| match p {
                Progress::Step { at, .. } => Some(*at),
                _ => None,
            })
            .collect();
        assert_eq!(steps, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn the_first_failure_stops_the_composition() {
        let c = composition(vec![scene("A"), scene("B"), scene("C")], false);
        let mut hands = Fake { fail_on: vec![2], ..Fake::default() };
        let (outcome, told) = go(&c, &mut hands);
        assert_eq!(outcome, Outcome::Failed { at: 2, why: "boom 2".into() });
        assert_eq!(hands.calls, 2, "the third step never ran");
        assert_eq!(told.last(), Some(&Progress::Ended(outcome)));
    }

    #[test]
    fn a_composition_that_goes_on_after_an_error_runs_every_step() {
        let c = composition(vec![scene("A"), scene("B"), scene("C")], true);
        let mut hands = Fake { fail_on: vec![1, 3], ..Fake::default() };
        let (outcome, told) = go(&c, &mut hands);
        assert_eq!(outcome, Outcome::DoneWith { failed: 2 });
        assert_eq!(hands.calls, 3);
        assert_eq!(told.iter().filter(|p| matches!(p, Progress::Slipped { .. })).count(), 2);
    }

    #[test]
    fn a_stop_ends_it_before_the_next_step() {
        let c = composition(vec![scene("A"), scene("B"), scene("C")], false);
        let mut hands = Fake { stop_after: Some(1), ..Fake::default() };
        assert_eq!(go(&c, &mut hands).0, Outcome::Stopped { at: 2 });
        assert_eq!(hands.calls, 1);
    }

    #[test]
    fn a_stop_during_a_wait_ends_it_there() {
        let c = composition(vec![Task::Wait { ms: 60_000 }, scene("A")], false);
        let mut hands = Fake { stop_during_pause: true, ..Fake::default() };
        assert_eq!(go(&c, &mut hands).0, Outcome::Stopped { at: 1 });
        assert_eq!(hands.calls, 0);
    }

    #[test]
    fn a_question_goes_on_with_yes_and_ends_with_no_or_silence() {
        let c = composition(vec![scene("A"), Task::Confirm { message: "On air?".into() }, scene("B")], false);
        let mut yes = Fake { answers: vec![Answer::Yes], ..Fake::default() };
        assert_eq!(go(&c, &mut yes).0, Outcome::Done);
        assert_eq!(yes.calls, 2);
        let mut no = Fake { answers: vec![Answer::No], ..Fake::default() };
        let (outcome, told) = go(&c, &mut no);
        assert_eq!(outcome, Outcome::Declined { at: 2 });
        assert_eq!(no.calls, 1);
        assert!(told.iter().any(|p| matches!(p, Progress::Asking { message, .. } if message == "On air?")));
        let mut silent = Fake::default();
        assert_eq!(go(&c, &mut silent).0, Outcome::Stopped { at: 2 });
    }

    #[test]
    fn an_empty_composition_is_done_at_once() {
        let mut hands = Fake::default();
        assert_eq!(go(&composition(Vec::new(), false), &mut hands).0, Outcome::Done);
    }

    #[test]
    fn the_end_is_told_in_words_with_the_name() {
        for outcome in [
            Outcome::Done,
            Outcome::DoneWith { failed: 2 },
            Outcome::Failed { at: 3, why: "OBS refused".into() },
            Outcome::Stopped { at: 1 },
            Outcome::Declined { at: 2 },
        ] {
            assert!(words("Pause", &outcome).contains("Pause"));
        }
        assert!(
            words("Pause", &Outcome::Failed { at: 3, why: "OBS refused".into() }).contains("OBS refused")
        );
    }

    #[test]
    fn the_runner_refuses_what_cannot_run() {
        static LOCAL: LazyLock<Runner> = LazyLock::new(|| Runner {
            state: Mutex::new(State::default()),
            wake: Condvar::new(),
            api: Mutex::new(None),
            feed: Mutex::new(None),
        });
        assert!(LOCAL.start(&Reference::Id(1)).is_err(), "no interface bound yet");
        assert!(!LOCAL.answer(true), "nothing waits");
        assert!(LOCAL.running().is_none());
    }
}
