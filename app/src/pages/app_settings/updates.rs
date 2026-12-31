//! The look for a new version in the window: the button, the daily look, and the quiet line.
//!
//! The rules are in [`crate::update`]; this part only starts the look on a thread of its own, reads
//! its answer without blocking the window, and writes what was found into every window.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use slint::{ComponentHandle, TimerMode};

use super::{Panel, Shared};
use crate::pages::settings::open_url;
use crate::update::{self, Failure, Install, Memory, Simulation, Verdict};
use crate::{AppWindow, RecordingsPage, UpdatePage};

/// How often the window asks whether the daily look is due.
const TICK: Duration = Duration::from_secs(30);
/// How often it asks whether a look in progress has an answer.
const POLL: Duration = Duration::from_millis(100);
/// Polls after which a look that never answered is given up: the request itself ends at ten seconds.
const GIVE_UP: u32 = 150;

type Found = (Result<Verdict, Failure>, Install);

/// Who asked for the look, which decides what is said of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    /// The button: the answer is always said, in the page.
    Button,
    /// The daily look: silent unless there is something new.
    Daily,
}

/// What the page remembers of the look.
pub(super) struct State {
    memory: RefCell<Memory>,
    opened: u64,
    looking: Cell<bool>,
    /// The button was pressed while a daily look was under way: its answer is said too.
    said: Cell<bool>,
    poll: slint::Timer,
    tick: slint::Timer,
    result: RefCell<Option<Found>>,
    notice: RefCell<Option<(Verdict, Install)>>,
    simulation: Cell<Option<Simulation>>,
}

impl State {
    pub(super) fn new() -> State {
        State {
            memory: RefCell::new(Memory::load(&update::memory_path())),
            opened: update::now(),
            looking: Cell::new(false),
            said: Cell::new(false),
            poll: slint::Timer::default(),
            tick: slint::Timer::default(),
            result: RefCell::new(None),
            notice: RefCell::new(None),
            simulation: Cell::new(None),
        }
    }
}

/// The simulated look of a demonstration, which never uses the network.
fn simulation(shared: &Shared) -> Option<Simulation> {
    crate::paths::is_demo().then(|| shared.update.simulation.get().unwrap_or(Simulation::Latest))
}

fn recording(shared: &Shared) -> bool {
    shared
        .windows
        .borrow()
        .iter()
        .filter_map(slint::Weak::upgrade)
        .any(|ui| ui.global::<RecordingsPage>().get_recording())
}

/// Connects the page of one window.
pub(super) fn wire(ui: &AppWindow, panel: &Panel) {
    let page = ui.global::<UpdatePage>();
    let s = panel.shared.clone();
    page.on_look(move || look(&s, Asked::Button));
    let s = panel.clone();
    page.on_daily_toggled(move |on| s.change(|p| p.update_daily = on));
    page.on_open_download(|| open_url(update::DOWNLOADS));
    let s = panel.shared.clone();
    page.on_dismiss(move || {
        s.update.notice.replace(None);
        s.render_update();
    });
}

/// Starts the clock of the daily look. The application must be showing: nothing looks by itself
/// in a command that has no window.
pub(super) fn watch(shared: &Rc<Shared>) {
    let weak = Rc::downgrade(shared);
    shared.update.tick.start(TimerMode::Repeated, TICK, move || {
        let Some(shared) = weak.upgrade() else { return };
        let daily = shared.prefs.borrow().update_daily;
        let last = shared.update.memory.borrow().last_look;
        let daily = daily && Install::here().can_look();
        let due = update::due(daily, recording(&shared), last, shared.update.opened, update::now());
        if due && !shared.update.looking.get() {
            look(&shared, Asked::Daily);
        }
    });
}

/// Shows what a command line asked for in a demonstration: the look to simulate, and whether to
/// make it at once, as the button would (`update-looked`) or as the daily look would (`update-banner`).
pub(super) fn simulate(shared: &Rc<Shared>, states: &[String]) {
    if !crate::paths::is_demo() {
        return;
    }
    shared.update.simulation.set(Some(Simulation::from_states(states)));
    if states.iter().any(|s| s == "update-looked") {
        look(shared, Asked::Button);
    }
    if states.iter().any(|s| s == "update-banner") {
        look(shared, Asked::Daily);
    }
}

fn look(shared: &Rc<Shared>, asked: Asked) {
    if shared.update.looking.get() {
        shared.update.said.set(shared.update.said.get() || asked == Asked::Button);
        return;
    }
    shared.update.looking.set(true);
    shared.update.said.set(asked == Asked::Button);
    if asked == Asked::Button {
        shared.update.result.replace(None);
    }
    {
        let mut memory = shared.update.memory.borrow_mut();
        memory.last_look = Some(update::now());
        if !crate::paths::is_demo() {
            let _ = memory.save(&update::memory_path());
        }
    }
    shared.render_update();

    let slot: Arc<Mutex<Option<Found>>> = Arc::default();
    let theirs = slot.clone();
    let simulated = simulation(shared);
    std::thread::spawn(move || {
        let found = update::check(simulated);
        if let Ok(mut slot) = theirs.lock() {
            *slot = Some(found);
        }
    });
    let (weak, mut polls) = (Rc::downgrade(shared), 0u32);
    shared.update.poll.start(TimerMode::Repeated, POLL, move || {
        let Some(shared) = weak.upgrade() else { return };
        polls += 1;
        let ready = slot.lock().ok().and_then(|mut slot| slot.take());
        let found = match ready {
            Some(found) => found,
            None if polls >= GIVE_UP => (Err(Failure::NoAnswer), Install::here()),
            None => return,
        };
        shared.update.poll.stop();
        arrived(&shared, asked, found);
    });
}

fn arrived(shared: &Rc<Shared>, asked: Asked, found: Found) {
    shared.update.looking.set(false);
    let asked = if shared.update.said.get() { Asked::Button } else { asked };
    let (outcome, install) = &found;
    if let Ok(verdict) = outcome
        && verdict.newer
    {
        let first = shared.update.memory.borrow().is_news(&verdict.latest);
        let tell = asked == Asked::Daily && first && !recording(shared);
        if tell || asked == Asked::Button {
            shared.update.memory.borrow_mut().told = verdict.latest.clone();
            if !crate::paths::is_demo() {
                let _ = shared.update.memory.borrow().save(&update::memory_path());
            }
        }
        if tell {
            shared.update.notice.replace(Some((verdict.clone(), *install)));
        }
    }
    if asked == Asked::Button {
        shared.update.result.replace(Some(found));
    }
    shared.render_update();
}

impl Shared {
    /// Writes the state of the look into every window, in the language in force.
    pub(super) fn render_update(&self) {
        let daily = self.prefs.borrow().update_daily;
        let looking = self.update.looking.get();
        let result = self.update.result.borrow().clone();
        let notice = self.update.notice.borrow().clone();
        let can_look = match self.update.simulation.get() {
            Some(simulation) => simulation != Simulation::Enclosed,
            None => Install::here().can_look(),
        };
        self.everywhere(|ui| {
            let page = ui.global::<UpdatePage>();
            page.set_daily(daily);
            page.set_looking(looking);
            page.set_can_look(can_look);
            let (text, download) = match &result {
                Some((Ok(verdict), install)) => {
                    (update::sentence(verdict, *install), verdict.newer && !install.managed())
                }
                Some((Err(failure), _)) => {
                    (update::failure_sentence(*failure), *failure == Failure::Enclosed)
                }
                None => (String::new(), false),
            };
            page.set_result(text.as_str().into());
            page.set_download(download);
            match &notice {
                Some((verdict, install)) => {
                    page.set_notice(update::sentence(verdict, *install).as_str().into());
                    page.set_notice_download(!install.managed());
                    page.set_offered(true);
                }
                None => page.set_offered(false),
            }
        });
    }
}
