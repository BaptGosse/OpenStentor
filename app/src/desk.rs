//! The windows, and the console each of them shows.
//!
//! Every session has a window component for as long as it lives. The main window shows one console;
//! the others wait in windows that are not visible, or have a window of their own. To show another
//! console in the main window, the desk exchanges what the two windows contain: a program cannot put
//! a window where another one was on Wayland.
//!
//! The desk lives on the interface thread. What happens elsewhere reaches it through [`Post`].

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use openstentor_computer::system::ROUTING;
use openstentor_device::{Capabilities, Capability};
use openstentor_i18n::tr;
use slint::{
    CloseRequestResponse, ComponentHandle, Model, ModelRc, PlatformError, SharedString, Timer, TimerMode,
    VecModel,
};

use crate::api::Roster;
use crate::computer::{self, Claim, ComputerWorker, Mode, RULES_FILE, Scenario, Shares};
use crate::connection::ConnectionInfo;
use crate::consoles::{Home, Registry};
use crate::fleet::{self, Remote, SessionEvent, SessionId};
use crate::goxlr;
use crate::mixer::{self, Family};
use crate::pages::app_settings::Shared as Settings;
use crate::pages::{self, ToastOwner, files, pads, shows, trim};
use crate::prefs::Preferences;
use crate::shows::DesktopTrash;
use crate::view::ConsoleState;
use crate::window::{Component, Session};
use crate::worker::{Command, Link, Update};
use crate::{
    AppWindow, BoardStep, ChannelsPage, ComputerPage, Connection, ConsoleAlarm, ConsoleTab, Consoles,
    MixesPage, PadConfirm, PadsPage, RecordingsPage, ShowRestore, ShowsPage, StorageQuestion, Theme,
    ToastKind, Ui, VirtualChannels, bridge, cli, gui, language, meters, platform, theme, zoom,
};

#[allow(clippy::all)]
mod content {
    use super::{Component, Step};
    use slint::ComponentHandle;

    include!(concat!(env!("OUT_DIR"), "/content.rs"));
}

/// Puts a part of what a console shows in a window.
type Step = Box<dyn Fn(&Component)>;

/// How often the consoles that are not shown are looked at.
const GLANCE: Duration = Duration::from_millis(500);

/// Button of a message about a console that is not shown.
fn show_action() -> String {
    tr!("Show")
}

/// What the user has not finished on the page shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unfinished {
    Typing,
    Question,
}

/// The audio of the computer the Computer page works with.
#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    Real,
    /// A simulated computer for each console.
    Demo(Scenario),
    /// None, in tests.
    Absent,
}

/// What every window starts from.
pub struct Setup {
    pub registry: Arc<Registry>,
    pub roster: Arc<Roster>,
    pub preferences: PathBuf,
    /// The consoles are simulated.
    pub demo: bool,
    /// Advanced mode, whatever the preferences say.
    pub advanced: bool,
    pub size: Option<(u32, u32)>,
    pub sound: Sound,
}

/// One console.
struct View {
    session: Session,
    remote: Remote,
    /// Index of its window.
    pane: usize,
    /// The folders its pages were connected with.
    home: Home,
    link: Link,
    /// Last state received while nobody could see it.
    late: Option<ConsoleState>,
    /// The sound card its worker was told to follow.
    card: Option<Option<String>>,
    computer: Option<ComputerWorker>,
    /// The last state and the last account of the connection, to write again when the language changes.
    last: Option<ConsoleState>,
    explained: Option<ConnectionInfo>,
    /// Offered in the switcher; false for a mixer whose support is turned off.
    listed: bool,
}

impl View {
    fn is_rode(&self) -> bool {
        self.remote.seat().kind().family() == Family::Rode
    }

    /// The seat that waits for the first RØDE console.
    fn is_vacant(&self) -> bool {
        self.remote.seat().key().is_none()
    }
}

struct Pane {
    window: Component,
    visible: bool,
    /// Last message seen in this window while it was hidden.
    toast: i32,
}

/// A message of a console that is not shown.
struct Heard {
    from: SessionId,
    kind: ToastKind,
    text: SharedString,
}

#[derive(Default)]
struct State {
    views: Vec<View>,
    panes: Vec<Pane>,
    /// The window that shows any console; the others show one only.
    main: usize,
    heard: VecDeque<Heard>,
    /// The console the message on screen is about.
    announced: Option<SessionId>,
}

impl State {
    fn view(&self, id: SessionId) -> Option<&View> {
        self.views.iter().find(|v| v.session.id() == id)
    }

    fn view_mut(&mut self, id: SessionId) -> Option<&mut View> {
        self.views.iter_mut().find(|v| v.session.id() == id)
    }

    fn in_pane(&self, pane: usize) -> Option<&View> {
        self.views.iter().find(|v| v.pane == pane)
    }

    fn is_watched(&self, view: &View) -> bool {
        view.pane == self.main || self.panes.get(view.pane).is_some_and(|p| p.visible)
    }

    /// Whether the switcher offers a session. The vacant seat is offered only while nothing else is.
    fn is_listed(&self, view: &View) -> bool {
        view.listed && (!view.is_vacant() || !self.views.iter().any(|v| v.listed && !v.is_vacant()))
    }

    /// Whether only one RØDE console has a session: its worker then follows the sound card the system
    /// chose. Mixers of other families do not count.
    fn rode_alone(&self) -> bool {
        self.views.iter().filter(|v| v.is_rode()).count() == 1
    }
}

thread_local! {
    static DESK: RefCell<Weak<Desk>> = const { RefCell::new(Weak::new()) };
}

/// Runs `f` with the desk of this thread, if there is one.
pub fn with(f: impl FnOnce(&Desk)) {
    let desk = DESK.with_borrow(Weak::upgrade);
    if let Some(desk) = desk {
        f(&desk);
    }
}

/// Brings the main window to the front.
pub fn raise() {
    with(Desk::raise);
}

type Letters = Arc<Mutex<VecDeque<(SessionId, SessionEvent)>>>;

/// Carries what happens to the sessions to the interface thread, in order.
#[derive(Clone, Default)]
pub struct Post {
    letters: Letters,
}

impl Post {
    pub fn send(&self, id: SessionId, event: SessionEvent) {
        self.letters().push_back((id, event));
        let post = self.clone();
        let _ = slint::invoke_from_event_loop(move || post.deliver());
    }

    /// Gives the desk of this thread what had arrived when it was called. What comes meanwhile waits
    /// for the next time: consoles that tell more than a slow computer can show would never let it end.
    pub fn deliver(&self) {
        self.deliver_to(|id, event| with(|desk| desk.event(id, event)));
    }

    fn deliver_to(&self, mut read: impl FnMut(SessionId, SessionEvent)) {
        let mut left = self.letters().len();
        while left > 0 {
            let letter = {
                let mut letters = self.letters();
                let before = letters.len();
                let letter = next_letter(&mut letters);
                left = left.saturating_sub(before - letters.len());
                letter
            };
            let Some((id, event)) = letter else { return };
            read(id, event);
        }
    }

    fn letters(&self) -> MutexGuard<'_, VecDeque<(SessionId, SessionEvent)>> {
        self.letters.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The oldest letter, without the states of a console that a newer one already replaces.
fn next_letter(letters: &mut VecDeque<(SessionId, SessionEvent)>) -> Option<(SessionId, SessionEvent)> {
    loop {
        let (id, event) = letters.pop_front()?;
        if !is_state(&event) || !is_replaced(id, letters) {
            return Some((id, event));
        }
    }
}

fn is_state(event: &SessionEvent) -> bool {
    matches!(event, SessionEvent::Update(Update::State(_)))
}

/// Whether the next thing said about this console, its levels aside, is another state.
fn is_replaced(id: SessionId, later: &VecDeque<(SessionId, SessionEvent)>) -> bool {
    later
        .iter()
        .find(|(of, event)| *of == id && !matches!(event, SessionEvent::Update(Update::Meters(_))))
        .is_some_and(|(_, event)| is_state(event))
}

pub struct Desk {
    setup: Setup,
    state: RefCell<State>,
    settings: RefCell<Option<Rc<Settings>>>,
    shares: Arc<Shares>,
    glance: Timer,
    /// A console is about to come in the main window.
    changing: Cell<bool>,
    /// The desktop asks for less motion.
    still: Cell<bool>,
    theme: Cell<theme::Choice>,
    /// Size of the interface in percent.
    size: Cell<u32>,
    contrast: Cell<theme::Contrast>,
    /// The desktop asks for more contrast.
    firm: Cell<bool>,
}

impl Desk {
    /// Makes the main window, not visible yet, and the desk of this thread.
    pub fn open(setup: Setup) -> Result<Rc<Desk>, PlatformError> {
        let desk = Rc::new(Desk {
            setup,
            state: RefCell::default(),
            settings: RefCell::default(),
            shares: Arc::default(),
            glance: Timer::default(),
            changing: Cell::new(false),
            still: Cell::new(false),
            theme: Cell::default(),
            size: Cell::new(zoom::DEFAULT),
            contrast: Cell::default(),
            firm: Cell::new(false),
        });
        DESK.set(Rc::downgrade(&desk));
        desk.add_pane()?;
        Ok(desk)
    }

    fn add_pane(&self) -> Result<usize, PlatformError> {
        let window = Component::new()?;
        gui::dress(&window);
        window.global::<Theme>().set_reduced_motion(self.still.get());
        theme::apply(&window, self.theme.get());
        zoom::dress(&window, self.size.get());
        theme::apply_contrast(&window, self.contrast.get());
        window.global::<Theme>().set_system_contrast(self.firm.get());
        language::dress(&window);
        theme::keep_frame(&window);
        gui::wire_preferences(&window, self.setup.preferences.clone(), self.setup.advanced);
        if let Some((w, h)) = self.setup.size {
            window.window().set_size(slint::LogicalSize::new(w as f32, h as f32));
        }
        goxlr::with(|goxlr| goxlr.attach(&window));
        let index = self.state.borrow().panes.len();
        let consoles = window.global::<Consoles>();
        consoles.on_choose(move |id| with(|desk| desk.choose_number(index, id)));
        consoles.on_open_window(|id| with(|desk| desk.with_number(id, Desk::open_window)));
        consoles.on_close_window(|id| with(|desk| desk.with_number(id, Desk::close_window)));
        consoles.on_rename(|id, name| with(|desk| desk.with_number(id, |d, id| d.rename(id, &name))));
        window.window().on_close_requested(move || {
            let mut answer = CloseRequestResponse::HideWindow;
            with(|desk| answer = desk.close(index));
            answer
        });
        self.state.borrow_mut().panes.push(Pane { window, visible: false, toast: 0 });
        Ok(index)
    }

    /// Connects the settings of the application to every window, now and later.
    /// The settings of the application, once they are connected.
    pub fn settings(&self) -> Option<Rc<Settings>> {
        self.settings.borrow().clone()
    }

    pub fn set_settings(&self, settings: Rc<Settings>) {
        let windows: Vec<AppWindow> = self.ids().into_iter().filter_map(|id| self.window_of(id)).collect();
        for ui in &windows {
            pages::app_settings::wire(ui, &settings);
        }
        self.settings.replace(Some(settings));
    }

    fn ids(&self) -> Vec<SessionId> {
        self.state.borrow().views.iter().map(|v| v.session.id()).collect()
    }

    /// The window a console is in, visible or not.
    pub fn window_of(&self, id: SessionId) -> Option<AppWindow> {
        let state = self.state.borrow();
        let view = state.view(id)?;
        Some(view.session.enter(&state.panes.get(view.pane)?.window))
    }

    /// The main window, with the console it shows.
    pub fn main_window(&self) -> Option<AppWindow> {
        let id = self.shown()?;
        self.window_of(id)
    }

    /// The console of the main window.
    pub fn shown(&self) -> Option<SessionId> {
        let state = self.state.borrow();
        state.in_pane(state.main).map(|v| v.session.id())
    }

    /// Whether somebody can see this console.
    pub fn is_visible(&self, id: SessionId) -> bool {
        let state = self.state.borrow();
        state.view(id).and_then(|v| state.panes.get(v.pane)).is_some_and(|p| p.visible)
    }

    /// Runs `f` on every window, visible or not.
    pub fn each_window(&self, f: impl Fn(&Component)) {
        self.state.borrow().panes.iter().for_each(|pane| f(&pane.window));
    }

    /// Removes the transitions, in every window to come as well.
    pub fn set_reduced_motion(&self, reduced: bool) {
        self.still.set(reduced);
        self.each_window(|window| window.global::<Theme>().set_reduced_motion(reduced));
    }

    /// Puts the program in a language, `saved` being a code or empty for the one of the computer: the
    /// interface switches at once, and what Rust made of the last state of each console is made again.
    pub fn set_language(&self, saved: &str) {
        language::choose(saved);
        self.each_window(language::dress);
        goxlr::with(goxlr::Goxlr::show);
        let again: Vec<_> = self
            .state
            .borrow()
            .views
            .iter()
            .map(|v| {
                (
                    v.session.id(),
                    v.last.clone(),
                    v.explained.clone(),
                    v.is_rode().then(|| v.home.shows.clone()),
                )
            })
            .collect();
        for (id, state, info, shows_dir) in again {
            let Some(ui) = self.window_of(id) else { continue };
            if let Some(shows_dir) = shows_dir {
                if let Some(info) = info {
                    bridge::show_connection(&ui, &ConnectionInfo { dropped_commands: 0, ..info });
                }
                if let Some(state) = state {
                    bridge::apply(&ui, Update::State(state), &shows_dir);
                }
                pages::shows::refresh(&ui, &shows_dir);
            }
            pages::settings::retext(&ui);
        }
        if let Some(settings) = self.settings.borrow().clone() {
            settings.retext();
        }
    }

    /// Light, dark or as the desktop, in every window to come as well.
    pub fn set_theme(&self, choice: theme::Choice) {
        self.theme.set(choice);
        self.each_window(|window| theme::apply(window, choice));
    }

    /// More contrast, always, never or as the desktop says, in every window to come as well.
    pub fn set_contrast(&self, choice: theme::Contrast) {
        self.contrast.set(choice);
        self.each_window(|window| theme::apply_contrast(window, choice));
    }

    /// What the desktop says about contrast.
    pub fn set_system_contrast(&self, firm: bool) {
        self.firm.set(firm);
        self.each_window(|window| window.global::<Theme>().set_system_contrast(firm));
    }

    /// The size of the interface, in every window to come as well.
    pub fn set_size(&self, percent: u32) {
        let percent = zoom::nearest(percent);
        self.size.set(percent);
        self.each_window(|window| zoom::dress(window, percent));
    }

    pub fn size(&self) -> u32 {
        self.size.get()
    }

    // ---- What happens to the sessions

    pub fn event(&self, id: SessionId, event: SessionEvent) {
        match event {
            SessionEvent::Opened(remote) => {
                if let Err(e) = self.receive(remote) {
                    eprintln!("openstentor: no window could be made for a console: {e}");
                }
            }
            SessionEvent::Assigned => {
                self.last_in_line(id);
                self.settle(id);
                if self.shown() == Some(id) {
                    self.remember_shown();
                }
                self.give_back_window(id);
                self.yield_main();
                self.aim();
                self.refresh();
            }
            SessionEvent::Update(update) => self.update(id, update),
        }
    }

    /// Gives a window to a mixer that is not a RØDE console. Its session has no worker; what it shows
    /// is written by whoever drives it, and [`Desk::set_link`] tells its state to the switcher.
    pub fn open_mixer(&self, remote: Remote) -> Result<(), PlatformError> {
        self.receive(remote)
    }

    /// Whether a mixer is offered in the switcher. One that is not leaves the main window to another
    /// session and its own window closes; offered again, it finds its own window again.
    pub fn set_listed(&self, id: SessionId, listed: bool) {
        let own = {
            let mut state = self.state.borrow_mut();
            let main = state.main;
            let Some(view) = state.view_mut(id).filter(|v| v.listed != listed) else { return };
            view.listed = listed;
            let pane = view.pane;
            let visible = state.panes.get(pane).is_some_and(|p| p.visible);
            (!listed && pane != main && visible).then_some(pane)
        };
        if let Some(pane) = own
            && let Some(ui) = self.window_of(id)
        {
            ui.invoke_leave_field();
            pages::hidden(&ui);
            if let Some(pane) = self.state.borrow_mut().panes.get_mut(pane) {
                pane.visible = false;
            }
            let _ = ui.hide();
        }
        if listed {
            self.give_back_window(id);
        }
        self.yield_main();
        self.refresh();
    }

    /// The state of the link to a mixer that is not a RØDE console, for its lamp in the switcher.
    pub fn set_link(&self, id: SessionId, link: Link) {
        if let Some(view) = self.state.borrow_mut().view_mut(id) {
            view.link = link;
        }
        self.refresh();
    }

    /// The vacant seat was given a console while the switcher offered others: it comes last in it, so
    /// that the rows already there keep their place and their number.
    fn last_in_line(&self, id: SessionId) {
        let mut state = self.state.borrow_mut();
        let others = state.views.iter().any(|v| v.session.id() != id && v.listed && !v.is_vacant());
        if let Some(at) = state.views.iter().position(|v| v.session.id() == id).filter(|_| others) {
            let view = state.views.remove(at);
            state.views.push(view);
        }
    }

    /// The main window shows a session the switcher does not offer: the first one it offers, and that
    /// nobody sees, takes its place.
    fn yield_main(&self) {
        let next = {
            let state = self.state.borrow();
            let Some(shown) = state.in_pane(state.main) else { return };
            if state.is_listed(shown) {
                return;
            }
            state.views.iter().find(|v| state.is_listed(v) && !state.is_watched(v)).map(|v| v.session.id())
        };
        if let Some(id) = next {
            self.change(id, None);
        }
    }

    fn receive(&self, remote: Remote) -> Result<(), PlatformError> {
        let first = self.state.borrow().views.is_empty();
        let pane = if first { self.state.borrow().main } else { self.add_pane()? };
        let id = remote.id();
        let view = View {
            session: Session::new(Some(remote.clone())),
            home: remote.seat().home(),
            remote,
            pane,
            link: Link::Searching,
            late: None,
            card: None,
            computer: None,
            last: None,
            explained: None,
            listed: true,
        };
        self.state.borrow_mut().views.push(view);
        let settings = self.settings.borrow().clone();
        if let (Some(settings), Some(ui)) = (settings, self.window_of(id)) {
            pages::app_settings::wire(&ui, &settings);
        }
        self.connect(id);
        if first {
            self.remember_shown();
        } else {
            self.give_back_window(id);
            self.glance.start(TimerMode::Repeated, GLANCE, || with(Desk::look));
        }
        self.yield_main();
        self.aim();
        self.refresh();
        Ok(())
    }

    /// Opens the window a console had of its own the last time, unless it is the one shown. While
    /// the application is in the background, that waits for [`Desk::raise`].
    fn give_back_window(&self, id: SessionId) {
        let key = {
            let state = self.state.borrow();
            state.view(id).filter(|v| state.is_listed(v)).and_then(|v| v.remote.seat().key())
        };
        let wanted = key.is_some_and(|key| self.setup.registry.own_window(key));
        if wanted && self.main_is_visible() && self.shown() != Some(id) && !self.is_visible(id) {
            self.reveal(id);
        }
    }

    fn main_is_visible(&self) -> bool {
        let state = self.state.borrow();
        state.panes.get(state.main).is_some_and(|p| p.visible)
    }

    fn update(&self, id: SessionId, update: Update) {
        let Some(ui) = self.window_of(id) else { return };
        if let Some(view) = self.state.borrow_mut().view_mut(id) {
            match &update {
                Update::State(state) => view.last = Some(state.clone()),
                Update::Connection(info) => view.explained = Some(info.clone()),
                _ => {}
            }
        }
        let watched = {
            let state = self.state.borrow();
            state.view(id).is_some_and(|v| state.is_watched(v))
        };
        if !watched {
            match update {
                Update::State(state) if !pages::channels::must_end_before(&ui) => {
                    if let Some(view) = self.state.borrow_mut().view_mut(id) {
                        view.late = Some(state);
                    }
                    return;
                }
                Update::Meters(frame) => {
                    files::meters(&ui, frame.main.peak_db, Instant::now());
                    return;
                }
                _ => self.catch_up(id),
            }
        }
        let frequent = matches!(update, Update::Meters(_));
        if let Update::Link { link, .. } = &update
            && let Some(view) = self.state.borrow_mut().view_mut(id)
        {
            view.link = *link;
        }
        if matches!(update, Update::Link { .. } | Update::Connection(_)) {
            let kind = self.state.borrow().view(id).map(|v| v.remote.seat().kind());
            if let Some(kind) = kind {
                mixer::show(&ui, kind);
            }
            self.settle(id);
            self.aim();
        }
        if matches!(update, Update::State(_)) && self.shown() == Some(id) {
            pages::own_mixes(&ui);
        }
        let shows_dir = self.state.borrow().view(id).map(|v| v.home.shows.clone());
        bridge::apply(&ui, update, &shows_dir.unwrap_or_default());
        if !frequent {
            if !watched {
                self.overhear();
            }
            self.refresh();
        }
    }

    /// Puts in the window the state that arrived while nobody could see it.
    fn catch_up(&self, id: SessionId) {
        let late =
            self.state.borrow_mut().view_mut(id).and_then(|v| Some((v.late.take()?, v.home.shows.clone())));
        if let (Some((state, shows_dir)), Some(ui)) = (late, self.window_of(id)) {
            bridge::apply(&ui, Update::State(state), &shows_dir);
        }
    }

    /// Connects the pages again when the console turns out to have other folders than those shown
    /// while it was not known.
    fn settle(&self, id: SessionId) {
        let changed = {
            let mut state = self.state.borrow_mut();
            let Some(view) = state.view_mut(id) else { return };
            let home = view.remote.seat().home();
            if home == view.home {
                return;
            }
            view.home = home;
            view.card = None;
            (view.session.clone(), view.computer.take())
        };
        let (session, worker) = changed;
        files::shutdown(&session);
        session.forget();
        if let Some(worker) = worker {
            worker.stop();
        }
        self.connect(id);
    }

    /// Tells the worker of each console which sound card is its own.
    fn aim(&self) {
        let mut state = self.state.borrow_mut();
        let alone = state.rode_alone() || self.setup.demo;
        for view in &mut state.views {
            let card = sound_card(&view.remote, alone);
            if view.card.as_ref() != Some(&card)
                && let Some(worker) = &view.computer
            {
                let _ = worker.sender().send(computer::Command::Console(card.clone()));
                view.card = Some(card);
            }
        }
    }

    /// Tells every console which behaviour under test is switched on now.
    pub fn allow(&self, capabilities: Capabilities) {
        for view in &self.state.borrow().views {
            view.remote.send(Command::Allow(capabilities));
        }
    }

    /// An application is now remembered for `id`: the other consoles forget it.
    pub fn claim(&self, id: SessionId, claims: &[Claim]) {
        for view in self.state.borrow().views.iter().filter(|v| v.session.id() != id) {
            if let Some(worker) = &view.computer {
                let _ = worker.sender().send(computer::Command::Release(claims.to_vec()));
            }
        }
    }

    // ---- Connecting the pages

    /// Connects the pages of a console to the window it is in and to its session. Whatever was
    /// connected to this window before is not any more.
    fn connect(&self, id: SessionId) {
        let Some(ui) = self.window_of(id) else { return };
        content::silence(&ui);
        self.wire(id, &ui);
        let absent = self.state.borrow().view(id).is_some_and(|v| v.is_rode() && v.computer.is_none());
        if absent {
            let worker = self.start_computer(id, &ui);
            if let Some(view) = self.state.borrow_mut().view_mut(id) {
                view.computer = worker;
            }
            self.wire_computer(id, &ui);
        }
    }

    /// True when the system does not let a program choose where the others play. The simulated
    /// computer of a demonstration does.
    fn chosen_elsewhere(&self) -> bool {
        !ROUTING.by_openstentor && self.setup.sound == Sound::Real
    }

    fn wire_computer(&self, id: SessionId, ui: &AppWindow) {
        pages::virtual_channels::wire(ui);
        if self.chosen_elsewhere() {
            return pages::computer::show_elsewhere(ui, &ROUTING);
        }
        let state = self.state.borrow();
        if let Some(worker) = state.view(id).and_then(|v| v.computer.as_ref()) {
            pages::computer::wire(ui, worker.sender());
            if Preferences::load(&self.setup.preferences).offer_channels {
                let _ = worker.sender().send(computer::Command::Offer(true));
            }
        }
    }

    fn wire(&self, id: SessionId, ui: &AppWindow) {
        let known = self.state.borrow().view(id).map(|v| (v.remote.clone(), v.home.clone()));
        let Some((remote, home)) = known else { return };
        let kind = remote.seat().kind();
        mixer::show(ui, kind);
        match kind.family() {
            Family::Rode => self.wire_rode(id, ui, remote, home),
            Family::Goxlr => self.wire_other(ui),
        }
    }

    /// Connects a window whose mixer is not a RØDE console: the pages of the application and the search
    /// of the settings. What they would ask a console goes nowhere.
    fn wire_other(&self, ui: &AppWindow) {
        let nowhere: pages::Editor = Rc::new(|_| {});
        pages::settings::wire(ui, nowhere.clone());
        pages::wire_app(ui, &nowhere);
        if let Some(settings) = self.settings() {
            pages::app_settings::connect_console(ui, &settings);
        }
        pages::on_toast_action(ui, ToastOwner::Desk, |_| with(Desk::follow));
    }

    fn wire_rode(&self, id: SessionId, ui: &AppWindow, remote: Remote, home: Home) {
        let real = self.setup.sound != Sound::Absent;
        let picker = platform::Picker::find().filter(|_| real);
        let r = remote.clone();
        let send = move |command: Command| {
            r.send(command);
        };

        let s = send.clone();
        ui.global::<Connection>().on_diagnose(move || s(Command::Diagnose));
        gui::wire_storage(ui, send.clone());
        let setup = shows::Setup {
            shows_dir: home.shows.clone(),
            sounds_dir: home.sounds(),
            trash: Rc::new(DesktopTrash),
            picker: picker.clone(),
            background: real,
        };
        shows::wire(ui, setup, send.clone());
        let s = send.clone();
        let editor: pages::Editor = Rc::new(move |edit| s(Command::Edit(edit)));
        pages::wire_all(ui, &editor);
        let s = send.clone();
        let guarded: pages::GuardedEditor = Rc::new(move |edit| s(Command::EditGuarded(edit)));
        pages::wire_guarded(ui, &editor, &guarded);
        let s = send.clone();
        let reader: pages::Reader = Rc::new(move |read| s(Command::ReadAgain(read)));
        pages::wire_reader(ui, &reader);

        let r = remote.clone();
        let shared: pads::Sender = Arc::new(move |command| {
            r.send(command);
        });
        let recording = self.files_env(shared.clone(), &remote, &home);
        pads::record::wire(ui, shared.clone(), &recording, self.setup.demo);
        files::wire(ui, recording);
        let options = trim::Options {
            dir: home.sounds(),
            player: platform::player().filter(|_| real),
            background: real,
        };
        trim::wire(ui, shared.clone(), options);
        pads::wire_transfer(ui, shared, picker);
        gui::wire_console(ui, Rc::new(send));
        let allowed = Preferences::load(&self.setup.preferences).capabilities();
        ui.set_physical_level(allowed.has(Capability::PhysicalLevel));
        if real {
            pads::sounds::scan_at_start(ui);
        }
        self.wire_computer(id, ui);
        if let Some(settings) = self.settings() {
            pages::app_settings::connect_console(ui, &settings);
        }
        pages::on_toast_action(ui, ToastOwner::Desk, |_| with(Desk::follow));
    }

    fn files_env(&self, sender: files::Sender, remote: &Remote, home: &Home) -> files::Env {
        if self.setup.demo {
            return files::Env::demo(sender, &home.config);
        }
        let (seat, roster) = (remote.seat().clone(), self.setup.roster.clone());
        let captures: files::Captures = Arc::new(move || {
            if !platform::RECORDS {
                return Vec::new();
            }
            let owner = seat.owner();
            if owner.is_none() && roster.entries().len() > 1 {
                return Vec::new();
            }
            meters::captures_of(owner.as_ref()).unwrap_or_default()
        });
        files::Env::system(sender, &home.config, captures)
    }

    /// Starts the thread that follows the computer's audio for one console. The real PipeWire is
    /// only read until the user asks for a change; the demo never touches it.
    fn start_computer(&self, id: SessionId, ui: &AppWindow) -> Option<ComputerWorker> {
        if self.chosen_elsewhere() {
            return None;
        }
        let (home, console, duo) = {
            let state = self.state.borrow();
            let view = state.view(id).filter(|v| v.is_rode())?;
            let duo = view.remote.seat().model().contains("Duo");
            (view.home.clone(), sound_card(&view.remote, state.rode_alone()), duo)
        };
        let mode = match self.setup.sound {
            Sound::Absent => return None,
            Sound::Real => Mode::Real { rules: home.config.join(RULES_FILE), console },
            Sound::Demo(scenario) => Mode::Demo { dir: home.cache.join("computer-demo"), scenario, duo },
        };
        let weak = ui.as_weak();
        Some(ComputerWorker::sharing(self.shares.clone(), mode, move |update| {
            let _ = match update {
                computer::Update::Claimed(claims) => {
                    slint::invoke_from_event_loop(move || with(|desk| desk.claim(id, &claims)))
                }
                update => weak.upgrade_in_event_loop(move |ui| pages::computer::handle(&ui, update)),
            };
        }))
    }

    // ---- Which console is shown

    /// The session behind a number given to the interface.
    fn with_number(&self, number: i32, f: impl FnOnce(&Desk, SessionId)) {
        let id = self.state.borrow().views.iter().map(|v| v.session.id()).find(|id| id.number() == number);
        if let Some(id) = id {
            f(self, id);
        }
    }

    fn choose_number(&self, from: usize, number: i32) {
        self.with_number(number, |desk, id| {
            let own_window = desk.shown() != Some(id) && desk.is_visible(id);
            desk.choose(id);
            let asked_in = desk.state.borrow().in_pane(from).map(|v| v.session.id());
            if let Some(ui) =
                asked_in.filter(|asked| own_window && *asked != id).and_then(|a| desk.window_of(a))
            {
                let text = tr!("{console} is in its own window.", console = desk.label(id));
                ui.global::<Ui>().invoke_notify(ToastKind::Info, text.into());
            }
        });
    }

    /// Shows a console: in its own window if it has one, else in the main window. When something is
    /// being typed there or a question waits for an answer, that stays where it is and the console
    /// opens in its own window.
    pub fn choose(&self, id: SessionId) {
        if self.shown() == Some(id) {
            return self.raise();
        }
        if self.is_visible(id) {
            return self.bring_forward(id);
        }
        let Some(main) = self.main_window() else { return };
        match unfinished(&main) {
            Some(why) => {
                self.reveal(id);
                let console = self.label(id);
                let text = match why {
                    Unfinished::Typing => {
                        tr!(
                            "{console} opened in its own window: a text is being typed here.",
                            console = console
                        )
                    }
                    Unfinished::Question => tr!(
                        "{console} opened in its own window: a question waits for an answer here.",
                        console = console
                    ),
                };
                main.global::<Ui>().invoke_notify(ToastKind::Info, text.into());
            }
            None => self.change(id, None),
        }
    }

    /// Shows the recordings of a console and offers to copy its latest one, on that console in whatever
    /// window it ends up: the main window only takes it two turns later. Without a console, on the one
    /// shown.
    pub fn offer_latest_recording(&self, id: Option<SessionId>) {
        if let Some(id) = id {
            self.choose(id);
        }
        self.raise();
        let Some(id) = id.or_else(|| self.shown()) else { return };
        let Some(ui) = self.window_of(id) else { return };
        let page = cli::Page::Recordings.index();
        if !self.is_visible(id)
            && let Some(main) = self.main_window()
        {
            main.set_page(page);
        }
        ui.set_page(page);
        self.catch_up(id);
        files::offer_latest(&ui);
    }

    /// Shows the console the message on screen is about.
    fn follow(&self) {
        let about = self.state.borrow_mut().announced.take();
        if let Some(id) = about {
            self.choose(id);
        }
    }

    /// Puts `id` in the main window, then opens the window of `reveal`.
    ///
    /// It takes two turns of the event loop. In the first one the field that has the keyboard is
    /// left, as by a click elsewhere. What that causes, such as saving a name, runs at the end of that
    /// turn, after the timers: in a single turn it would reach the console that comes in.
    fn change(&self, id: SessionId, reveal: Option<SessionId>) {
        if self.changing.replace(true) {
            return;
        }
        Timer::single_shot(Duration::ZERO, move || {
            with(|desk| {
                for ui in [desk.main_window(), desk.window_of(id)].into_iter().flatten() {
                    ui.invoke_leave_field();
                }
            });
            Timer::single_shot(Duration::ZERO, move || {
                with(|desk| {
                    desk.changing.set(false);
                    desk.exchange(id);
                    if let Some(id) = reveal {
                        desk.reveal(id);
                    }
                });
            });
        });
    }

    fn exchange(&self, to: SessionId) {
        let Some(from) = self.shown().filter(|from| *from != to && !self.is_visible(to)) else { return };
        self.catch_up(to);
        let (Some(leaving), Some(coming)) = (self.window_of(from), self.window_of(to)) else { return };
        pages::hidden(&leaving);
        let (front, back) = (leaving.clone_strong(), coming.clone_strong());
        let (of_leaving, of_coming) = (content::take(&front), content::take(&back));
        content::silence(&front);
        content::silence(&back);
        {
            let mut state = self.state.borrow_mut();
            let main = state.main;
            let Some(hidden) = state.view(to).map(|v| v.pane) else { return };
            for view in &mut state.views {
                if view.session.id() == from {
                    view.pane = hidden;
                } else if view.session.id() == to {
                    view.pane = main;
                }
            }
        }
        for (id, steps, window) in [(to, &of_coming, &front), (from, &of_leaving, &back)] {
            let Some(ui) = self.window_of(id) else { continue };
            put(steps, window);
            self.wire(id, &ui);
            put(steps, window);
            ui.global::<Connection>().set_report(SharedString::new());
            new_stage(window);
        }
        self.remember_shown();
        if let Some(ui) = self.window_of(to) {
            pages::shown(&ui);
            self.rename_message(&leaving, &ui, from);
        }
        self.refresh();
    }

    /// The message on screen was about the console that leaves: it now says so.
    fn rename_message(&self, leaving: &AppWindow, coming: &AppWindow, from: SessionId) {
        let messages = coming.global::<Ui>();
        if !messages.get_toast_open() {
            return;
        }
        if messages.get_toast_action().as_str() == show_action()
            && pages::toast_owner(leaving) == Some(ToastOwner::Desk)
        {
            messages.set_toast_open(false);
            return;
        }
        let text =
            tr!("{console}: {message}", console = self.label(from), message = messages.get_toast_text());
        if messages.get_toast_action().is_empty() {
            messages.set_toast_text(text.into());
        } else {
            self.state.borrow_mut().announced = Some(from);
            pages::notify_action(coming, ToastOwner::Desk, messages.get_toast_kind(), &text, &show_action());
        }
    }

    /// The console of the main window is the one used by commands that name none, and the one shown
    /// first the next time. A mixer of another family in the main window leaves both to the last RØDE
    /// console shown.
    fn remember_shown(&self) {
        let Some(id) = self.shown() else { return };
        if !self.state.borrow().view(id).is_some_and(View::is_rode) {
            return;
        }
        self.setup.roster.show(id);
        let key = self.state.borrow().view(id).and_then(|v| v.remote.seat().key());
        if let Some(key) = key {
            self.setup.registry.set_last(key);
        }
    }

    /// Opens a console in its own window. The one of the main window leaves its place to another.
    pub fn open_window(&self, id: SessionId) {
        if self.shown() != Some(id) {
            return if self.is_visible(id) { self.bring_forward(id) } else { self.reveal(id) };
        }
        let Some(main) = self.main_window() else { return };
        let other = {
            let state = self.state.borrow();
            state.views.iter().find(|v| !state.is_watched(v) && state.is_listed(v)).map(|v| v.session.id())
        };
        match (other, unfinished(&main)) {
            (None, _) => {
                let text = tr!("{console} already has this window for itself.", console = self.label(id));
                main.global::<Ui>().invoke_notify(ToastKind::Info, text.into());
            }
            (Some(_), Some(why)) => {
                let text = match why {
                    Unfinished::Typing => tr!("A text is being typed here. Finish it, then open the window."),
                    Unfinished::Question => {
                        tr!("A question waits for an answer here. Finish it, then open the window.")
                    }
                };
                main.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
            }
            (Some(other), None) => self.change(other, Some(id)),
        }
    }

    /// Makes the window a console is in visible.
    fn reveal(&self, id: SessionId) {
        if self.shown() == Some(id) {
            return;
        }
        self.catch_up(id);
        let (Some(ui), Some(main)) = (self.window_of(id), self.main_window()) else { return };
        let key = {
            let mut state = self.state.borrow_mut();
            let Some((pane, key)) = state.view(id).map(|v| (v.pane, v.remote.seat().key())) else { return };
            if let Some(pane) = state.panes.get_mut(pane) {
                pane.visible = true;
            }
            key
        };
        if let Some(key) = key
            && let Err(e) = self.setup.registry.set_own_window(key, true)
        {
            eprintln!("openstentor: the window of a console could not be remembered: {e}");
        }
        ui.set_page(main.get_page());
        new_stage(&ui);
        pages::shown(&ui);
        self.refresh();
        if let Err(e) = ui.show() {
            eprintln!("openstentor: the window could not be shown: {e}");
        }
    }

    fn bring_forward(&self, id: SessionId) {
        if let Some(ui) = self.window_of(id) {
            let _ = ui.show();
            ui.window().set_minimized(false);
        }
    }

    /// Shows the main window and brings it to the front.
    pub fn raise(&self) {
        {
            let mut state = self.state.borrow_mut();
            let main = state.main;
            if let Some(pane) = state.panes.get_mut(main) {
                pane.visible = true;
            }
        }
        if let Some(id) = self.shown() {
            self.bring_forward(id);
        }
        for id in self.ids() {
            self.give_back_window(id);
        }
    }

    /// Closes the window a console has of its own. The console goes on, in the navigation.
    pub fn close_window(&self, id: SessionId) {
        if self.shown() == Some(id) || !self.is_visible(id) {
            return;
        }
        let Some(ui) = self.window_of(id) else { return };
        ui.invoke_leave_field();
        Timer::single_shot(Duration::ZERO, move || {
            with(|desk| {
                if !desk.main_is_visible() {
                    desk.raise();
                }
                let pane = desk.state.borrow().view(id).map(|v| v.pane);
                if let Some(pane) = pane {
                    desk.close(pane);
                }
                let _ = ui.hide();
            });
        });
    }

    /// A window is closing. The last one ends the application, or leaves it in the background; the
    /// others give their console back to the navigation.
    fn close(&self, pane: usize) -> CloseRequestResponse {
        let closed = {
            let mut state = self.state.borrow_mut();
            let other = (0..state.panes.len()).find(|i| *i != pane && state.panes[*i].visible);
            let Some(other) = other else {
                state.panes[pane].visible = false;
                drop(state);
                let stays = self.settings.borrow().as_ref().is_some_and(|s| s.keeps_running());
                if !stays {
                    let _ = slint::quit_event_loop();
                }
                return CloseRequestResponse::HideWindow;
            };
            let serial = state.panes[pane].window.global::<Ui>().get_toast_serial();
            (state.panes[pane].visible, state.panes[pane].toast) = (false, serial);
            let own = if pane == state.main { other } else { pane };
            if pane == state.main {
                state.main = other;
            }
            state.in_pane(own).and_then(|v| v.remote.seat().key())
        };
        if let Some(key) = closed {
            let _ = self.setup.registry.set_own_window(key, false);
        }
        let leaving = self.state.borrow().in_pane(pane).map(|v| v.session.id());
        if let Some(ui) = leaving.and_then(|id| self.window_of(id)) {
            pages::hidden(&ui);
        }
        self.remember_shown();
        self.refresh();
        CloseRequestResponse::HideWindow
    }

    // ---- The navigation

    /// Names a console; an empty name gives back the one of its model.
    pub fn rename(&self, id: SessionId, name: &str) {
        let Some(key) = self.state.borrow().view(id).and_then(|v| v.remote.seat().key()) else { return };
        if let Err(e) = self.setup.registry.rename(key, name)
            && let Some(ui) = self.main_window()
        {
            let text = tr!("The name could not be saved: {error}", error = e);
            ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
        }
        self.setup.roster.relabel();
        self.refresh();
    }

    /// How a console is called among the others.
    fn label(&self, id: SessionId) -> String {
        let state = self.state.borrow();
        let remotes: Vec<Remote> = state.views.iter().map(|v| v.remote.clone()).collect();
        let at = state.views.iter().position(|v| v.session.id() == id);
        at.and_then(|i| fleet::labels(&remotes).get(i).cloned()).unwrap_or_default()
    }

    /// Shows the consoles and what they are doing in every window.
    fn refresh(&self) {
        let state = self.state.borrow();
        let remotes: Vec<Remote> = state.views.iter().map(|v| v.remote.clone()).collect();
        let labels = fleet::labels(&remotes);
        let listed: Vec<usize> =
            (0..state.views.len()).filter(|i| state.is_listed(&state.views[*i])).collect();
        let tabs: Vec<ConsoleTab> = listed
            .iter()
            .filter_map(|i| {
                let view = &state.views[*i];
                let pane = state.panes.get(view.pane)?;
                let own_window = pane.visible && view.pane != state.main;
                Some(tab(view, &pane.window, &labels[*i], own_window))
            })
            .collect();
        for (index, pane) in state.panes.iter().enumerate() {
            let consoles = pane.window.global::<Consoles>();
            let here = state.views.iter().position(|v| v.pane == index);
            let row = here.and_then(|i| listed.iter().position(|l| *l == i));
            let given = here.and_then(|i| {
                let seat = state.views[i].remote.seat();
                seat.key().and_then(|key| self.setup.registry.given_name(key))
            });
            let title = match here.filter(|_| row.is_some() && tabs.len() > 1) {
                Some(i) => tr!("{console}, OpenStentor", console = labels[i]),
                None => "OpenStentor".to_string(),
            };
            consoles.set_name(given.unwrap_or_default().into());
            consoles.set_title(title.into());
            consoles.set_current(row.map_or(-1, |i| i as i32));
            put_tabs(&consoles, &tabs);
        }
    }

    /// Looks at the consoles nobody sees.
    fn look(&self) {
        let late: Vec<SessionId> =
            self.state.borrow().views.iter().filter(|v| v.late.is_some()).map(|v| v.session.id()).collect();
        for id in late {
            self.catch_up(id);
        }
        self.overhear();
        self.refresh();
    }

    /// Repeats in the main window what is said in the windows nobody sees. A message that offers
    /// something is left until it goes.
    fn overhear(&self) {
        let next = {
            let mut state = self.state.borrow_mut();
            let unlisted: Vec<SessionId> =
                state.views.iter().filter(|v| !state.is_listed(v)).map(|v| v.session.id()).collect();
            let State { views, panes, main, heard, .. } = &mut *state;
            for view in views.iter().filter(|v| v.pane != *main && !unlisted.contains(&v.session.id())) {
                let Some(pane) = panes.get_mut(view.pane).filter(|p| !p.visible) else { continue };
                let said = pane.window.global::<Ui>();
                if said.get_toast_serial() != pane.toast {
                    pane.toast = said.get_toast_serial();
                    heard.retain(|h| h.from != view.session.id());
                    let (kind, text) = (said.get_toast_kind(), said.get_toast_text());
                    heard.push_back(Heard { from: view.session.id(), kind, text });
                }
            }
            let Some(pane) = panes.get(*main) else { return };
            let shown = pane.window.global::<Ui>();
            if shown.get_toast_open() && !shown.get_toast_action().is_empty() {
                return;
            }
            heard.pop_front()
        };
        if let (Some(heard), Some(ui)) = (next, self.main_window()) {
            let text = tr!("{console}: {message}", console = self.label(heard.from), message = heard.text);
            self.state.borrow_mut().announced = Some(heard.from);
            pages::notify_action(&ui, ToastOwner::Desk, heard.kind, &text, &show_action());
        }
    }

    /// Ends what runs on this computer for every console, as the application closes.
    pub fn stop(&self) {
        self.glance.stop();
        let (sessions, workers): (Vec<Session>, Vec<Option<ComputerWorker>>) = {
            let mut state = self.state.borrow_mut();
            state.views.iter_mut().map(|v| (v.session.clone(), v.computer.take())).unzip()
        };
        sessions.iter().for_each(files::quit);
        workers.into_iter().flatten().for_each(ComputerWorker::stop);
        for pane in &self.state.borrow().panes {
            let _ = pane.window.hide();
        }
    }
}

/// The USB device whose sound card belongs to a console, as [`computer::Command::Console`] takes it.
/// With several consoles, one that is not connected has none.
fn sound_card(remote: &Remote, alone: bool) -> Option<String> {
    let place = |o: openstentor_device::place::Owner| Some(o.console().place.as_ref()?.device().to_string());
    (!alone).then(|| remote.seat().owner().and_then(place).unwrap_or_default())
}

fn put(steps: &[Step], window: &Component) {
    steps.iter().for_each(|step| step(window));
}

/// Makes the page of a window again: what it kept for itself belonged to another console.
fn new_stage(window: &Component) {
    let consoles = window.global::<Consoles>();
    let number = consoles.get_stage().row_data(0).unwrap_or_default();
    consoles.set_stage(ModelRc::new(VecModel::from(vec![number.wrapping_add(1)])));
    consoles.set_typed_on(-1);
}

fn tab(view: &View, window: &Component, label: &str, own_window: bool) -> ConsoleTab {
    let alarm = if window.global::<StorageQuestion>().get_asked() {
        ConsoleAlarm::Storage
    } else if files::records_silence(&view.session) {
        ConsoleAlarm::Silence
    } else {
        ConsoleAlarm::None
    };
    let live = view.link.is_live();
    ConsoleTab {
        id: view.session.id().number(),
        name: label.into(),
        status: window.get_status(),
        recording: live && window.global::<RecordingsPage>().get_recording(),
        restoring: live && window.global::<ShowRestore>().get_pending(),
        alarm,
        own_window,
    }
}

fn put_tabs(consoles: &Consoles<'_>, tabs: &[ConsoleTab]) {
    let list = consoles.get_list();
    if list.row_count() != tabs.len() {
        consoles.set_list(ModelRc::new(VecModel::from(tabs.to_vec())));
        return;
    }
    for (i, tab) in tabs.iter().enumerate() {
        if list.row_data(i).as_ref() != Some(tab) {
            list.set_row_data(i, tab.clone());
        }
    }
}

/// What the user has not finished on the page shown, which would go with another console: a text
/// being typed, or a question that waits for an answer.
fn unfinished(ui: &AppWindow) -> Option<Unfinished> {
    use cli::Page;
    let page = ui.get_page();
    if ui.global::<Consoles>().get_typed_on() == page {
        return Some(Unfinished::Typing);
    }
    let asked = match Page::of(page)? {
        Page::Channels => {
            let page = ui.global::<ChannelsPage>();
            page.get_confirm_model()
                || page.get_confirm_phantom()
                || page.get_confirm_step()
                || page.get_confirm_source()
                || page.get_confirm_fix() >= 0
                || page.get_confirm_delete() >= 0
        }
        Page::Pads => {
            let page = ui.global::<PadsPage>();
            page.get_confirm() != PadConfirm::None || page.get_board_step() != BoardStep::None
        }
        Page::Mixes => ui.global::<MixesPage>().get_asking(),
        Page::Guide => {
            let page = ui.global::<ChannelsPage>();
            page.get_confirm_model()
                || page.get_confirm_phantom()
                || page.get_confirm_step()
                || page.get_confirm_source()
                || ui.global::<MixesPage>().get_asking()
        }
        Page::Shows => {
            let (page, restore) = (ui.global::<ShowsPage>(), ui.global::<ShowRestore>());
            page.get_ask_trash()
                || page.get_ask_passwords()
                || page.get_ask_import()
                || page.get_ask_export()
                || restore.get_ask_undo()
                || (restore.get_open() && !restore.get_pending() && !restore.get_finished())
        }
        Page::Computer => {
            let page = ui.global::<ComputerPage>();
            page.get_confirm_profile()
                || page.get_confirm_install()
                || page.get_confirm_anyway()
                || !page.get_confirm_remove().is_empty()
                || page.get_form_open()
                || ui.global::<VirtualChannels>().get_confirm_delete()
        }
        _ => false,
    };
    asked.then_some(Unfinished::Question)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meters::Level;
    use crate::worker::MeterFrame;

    fn state(show: &str) -> SessionEvent {
        SessionEvent::Update(Update::State(ConsoleState { show: show.into(), ..ConsoleState::default() }))
    }

    fn refused(why: &str) -> SessionEvent {
        SessionEvent::Update(Update::Refused(why.into()))
    }

    fn levels() -> SessionEvent {
        let frame = MeterFrame { strips: Vec::new(), physical: 0, main: Level::SILENT };
        SessionEvent::Update(Update::Meters(frame))
    }

    fn read(post: &Post) -> Vec<(SessionId, String)> {
        let mut seen = Vec::new();
        post.deliver_to(|id, event| {
            let text = match event {
                SessionEvent::Update(Update::State(state)) => state.show,
                SessionEvent::Update(Update::Refused(why)) => why,
                SessionEvent::Update(Update::Meters(_)) => "levels".into(),
                _ => "other".into(),
            };
            seen.push((id, text));
        });
        seen
    }

    #[test]
    fn another_mixer_neither_counts_as_a_console_nor_hides_from_the_switcher() {
        use crate::consoles::Bases;
        use crate::fleet::Seat;
        use crate::mixer::Kind;

        let dir = tempfile::tempdir().expect("dir");
        let registry = Arc::new(Registry::open(Bases::below(dir.path())));
        let view = |remote: Remote| View {
            session: Session::new(Some(remote.clone())),
            home: remote.seat().home(),
            remote,
            pane: 0,
            link: Link::Searching,
            late: None,
            card: None,
            computer: None,
            last: None,
            explained: None,
            listed: true,
        };
        let (commands, _) = std::sync::mpsc::channel();
        let rode = Remote::new(Arc::new(Seat::new(SessionId::next(), registry.clone())), commands);
        let seat = Seat::for_mixer(SessionId::next(), registry, Kind::Goxlr, "S1");
        let mut state = State { views: vec![view(rode.clone())], ..State::default() };
        assert!(state.is_listed(&state.views[0]), "the vacant seat while it is alone");

        state.views.push(view(Remote::without_worker(Arc::new(seat))));
        assert!(state.rode_alone());
        assert_eq!(sound_card(&rode, state.rode_alone()), None, "it keeps the sound card of the system");
        assert!(!state.is_listed(&state.views[0]) && state.is_listed(&state.views[1]));

        state.views[1].listed = false;
        assert!(state.is_listed(&state.views[0]) && !state.is_listed(&state.views[1]));
    }

    #[test]
    fn a_delivery_ends_while_letters_keep_coming() {
        let (post, id) = (Post::default(), SessionId::next());
        post.letters().extend([(id, refused("first")), (id, state("second"))]);
        let mut count = 0;
        post.deliver_to(|_, _| {
            count += 1;
            assert!(count < 10, "the delivery never ends");
            post.letters().extend([(id, refused("more")), (id, refused("and more"))]);
        });
        assert_eq!(count, 2);
        assert_eq!(read(&post).len(), 4);
        assert!(read(&post).is_empty());
    }

    #[test]
    fn a_state_already_replaced_is_not_shown_and_the_order_is_kept() {
        let (post, one, two) = (Post::default(), SessionId::next(), SessionId::next());
        post.letters().extend([
            (one, state("a")),
            (one, levels()),
            (two, state("of the other")),
            (one, state("b")),
            (one, refused("no")),
            (one, state("c")),
            (one, state("d")),
        ]);
        let expected = [(one, "levels"), (two, "of the other"), (one, "b"), (one, "no"), (one, "d")];
        assert_eq!(read(&post), expected.map(|(id, text)| (id, text.to_string())));
    }
}
