//! A window together with the console it shows.
//!
//! [`AppWindow`] replaces the generated component everywhere in this crate. Pages get one, read and
//! write its properties as usual, and keep what they remember in [`AppWindow::state`] instead of a
//! `thread_local!`: the state belongs to the session, and so does everything that comes back later.
//!
//! [`WeakWindow`] is a handle on the session, not on the component. When the desk puts another
//! console in a window, a thread or a timer started before finds its own console again, in whatever
//! window it is by then.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::{Rc, Weak};

use slint::{ComponentHandle, PlatformError};

use crate::consoles::Home;
use crate::fleet::{Remote, Seat, SessionId};
use crate::worker::Command;

/// The component generated from `ui/app.slint`. Only the desk handles it without a session.
pub type Component = openstentor_ui::AppWindow;

thread_local! {
    static SESSIONS: RefCell<HashMap<SessionId, Weak<Inner>>> = RefCell::default();
}

struct Inner {
    id: SessionId,
    remote: Option<Remote>,
    component: RefCell<slint::Weak<Component>>,
    states: RefCell<HashMap<TypeId, Rc<dyn Any>>>,
}

/// The interface side of one session: what its pages remember.
#[derive(Clone)]
pub struct Session(Rc<Inner>);

impl Session {
    pub(crate) fn new(remote: Option<Remote>) -> Session {
        let id = remote.as_ref().map_or_else(SessionId::next, Remote::id);
        let session =
            Session(Rc::new(Inner { id, remote, component: RefCell::default(), states: RefCell::default() }));
        SESSIONS.with_borrow_mut(|all| {
            all.retain(|_, s| s.strong_count() > 0);
            all.insert(id, Rc::downgrade(&session.0));
        });
        session
    }

    /// A session that no console and no window belongs to.
    pub fn empty() -> Session {
        Session::new(None)
    }

    /// Forgets what the pages remember: the session is about to show other folders.
    pub(crate) fn forget(&self) {
        let states = std::mem::take(&mut *self.0.states.borrow_mut());
        drop(states);
    }

    fn of(id: SessionId) -> Option<Session> {
        SESSIONS.with_borrow(|all| all.get(&id).and_then(Weak::upgrade)).map(Session)
    }

    pub fn id(&self) -> SessionId {
        self.0.id
    }

    /// Asks the console of this session, and no other, to do something.
    pub fn send(&self, command: Command) {
        if let Some(remote) = &self.0.remote {
            remote.send(command);
        }
    }

    pub fn remote(&self) -> Option<&Remote> {
        self.0.remote.as_ref()
    }

    pub fn seat(&self) -> Option<&Seat> {
        self.0.remote.as_ref().map(|r| &**r.seat())
    }

    /// The folders of the console.
    pub fn home(&self) -> Option<Home> {
        self.seat().map(Seat::home)
    }

    /// What a page remembers of this console; made with its default value the first time.
    pub fn state<T: Default + 'static>(&self) -> Rc<RefCell<T>> {
        let kept = self.0.states.borrow().get(&TypeId::of::<T>()).cloned();
        if let Some(state) = kept.and_then(|s| s.downcast::<RefCell<T>>().ok()) {
            return state;
        }
        let state: Rc<RefCell<T>> = Rc::default();
        self.0.states.borrow_mut().insert(TypeId::of::<T>(), state.clone());
        state
    }

    /// Puts the session in a window.
    pub(crate) fn enter(&self, component: &Component) -> AppWindow {
        self.0.component.replace(component.as_weak());
        AppWindow { component: component.clone_strong(), session: self.clone() }
    }

    fn window(&self) -> Option<AppWindow> {
        let component = self.0.component.borrow().upgrade()?;
        Some(AppWindow { component, session: self.clone() })
    }
}

/// The console a window shows now, for what belongs to the window whatever console is in it.
pub fn showing(component: &Component) -> Option<AppWindow> {
    let sessions: Vec<Session> =
        SESSIONS.with_borrow(|all| all.values().filter_map(Weak::upgrade).map(Session).collect());
    sessions.iter().filter_map(Session::window).find(|w| std::ptr::eq(w.window(), component.window()))
}

/// Something that belongs to one session.
pub trait At {
    fn session(&self) -> Session;

    fn state<T: Default + 'static>(&self) -> Rc<RefCell<T>> {
        self.session().state()
    }
}

impl At for Session {
    fn session(&self) -> Session {
        self.clone()
    }
}

/// A window showing one console.
pub struct AppWindow {
    component: Component,
    session: Session,
}

impl AppWindow {
    /// A window of its own session, which no console listens to.
    pub fn new() -> Result<AppWindow, PlatformError> {
        Ok(Session::new(None).enter(&Component::new()?))
    }

    pub fn as_weak(&self) -> WeakWindow {
        WeakWindow { session: self.session.id() }
    }

    pub fn clone_strong(&self) -> AppWindow {
        AppWindow { component: self.component.clone_strong(), session: self.session.clone() }
    }
}

impl Deref for AppWindow {
    type Target = Component;

    fn deref(&self) -> &Component {
        &self.component
    }
}

impl At for AppWindow {
    fn session(&self) -> Session {
        self.session.clone()
    }
}

/// Finds the window of a session again, from any thread and at any time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeakWindow {
    session: SessionId,
}

impl WeakWindow {
    /// The window the console is in now; none once it is closed, or from another thread than the
    /// one of the interface.
    pub fn upgrade(&self) -> Option<AppWindow> {
        Session::of(self.session)?.window()
    }

    /// Runs `f` on the interface thread with the window the console is in by then.
    pub fn upgrade_in_event_loop(
        &self,
        f: impl FnOnce(AppWindow) + Send + 'static,
    ) -> Result<(), slint::EventLoopError> {
        let this = self.clone();
        slint::invoke_from_event_loop(move || {
            if let Some(ui) = this.upgrade() {
                f(ui);
            }
        })
    }
}

impl At for WeakWindow {
    /// The session, or an empty one once it has ended: nothing reaches another console.
    fn session(&self) -> Session {
        Session::of(self.session).unwrap_or_else(Session::empty)
    }
}
