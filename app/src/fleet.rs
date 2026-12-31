//! Every console at once: one session for each, with its own thread, folders and connection.
//!
//! A [`Seat`] is the place of one console. It is given a [`ConsoleKey`] once and never another one,
//! and the connection loop only opens the console its seat names. While nothing was ever plugged in,
//! one seat is vacant: it shows the search, and the first console that appears gets it.
//!
//! What a session tells comes with its [`SessionId`]; what it is asked goes through its [`Remote`].

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{self, JoinHandle};

use openstentor_device::discovery::ConsoleKey;
use openstentor_device::place::Owner;

use crate::channel_names::Names;
use crate::connection::{ConsoleInfo, Platform};
use crate::consoles::{self, Home, Registry};
use crate::mixer::Kind;
use crate::worker::{Command, DemoDesk, Source, Update, Worker};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Names a session for as long as the application runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(u32);

impl SessionId {
    pub fn next() -> SessionId {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        SessionId(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// The same, for the interface.
    pub fn number(self) -> i32 {
        i32::try_from(self.0).unwrap_or(i32::MAX)
    }
}

/// The place of one console among the sessions.
#[derive(Debug)]
pub struct Seat {
    id: SessionId,
    registry: Arc<Registry>,
    key: OnceLock<ConsoleKey>,
    home: Mutex<Option<Home>>,
    names: OnceLock<Names>,
    owner: Mutex<Option<Owner>>,
    /// The console as it was seen last.
    info: Mutex<Option<ConsoleInfo>>,
    /// Set for a mixer that is not a RØDE console.
    mixer: Option<Kind>,
}

impl Seat {
    pub(crate) fn new(id: SessionId, registry: Arc<Registry>) -> Seat {
        Seat {
            id,
            registry,
            key: OnceLock::new(),
            home: Mutex::new(None),
            names: OnceLock::new(),
            owner: Mutex::new(None),
            info: Mutex::new(None),
            mixer: None,
        }
    }

    /// The seat of a mixer that is not a RØDE console. It is known from the start by its serial number,
    /// which also tells two of a kind apart where the port of a console does.
    pub fn for_mixer(id: SessionId, registry: Arc<Registry>, kind: Kind, serial: &str) -> Seat {
        let key = ConsoleKey::of_mixer("goxlr", serial);
        let home = registry.meet_mixer(key, kind.name());
        let info = ConsoleInfo {
            key,
            name: kind.name().to_string(),
            mode: "",
            support: "",
            port: serial.to_string(),
            firmware: None,
        };
        Seat {
            key: OnceLock::from(key),
            home: Mutex::new(Some(home)),
            info: Mutex::new(Some(info)),
            mixer: Some(kind),
            ..Seat::new(id, registry)
        }
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    /// The console of this session; none while the seat is vacant.
    pub fn key(&self) -> Option<ConsoleKey> {
        self.key.get().copied()
    }

    /// Gives the seat to a console; false when it belongs to another one already.
    pub(crate) fn assign(&self, key: ConsoleKey) -> bool {
        *self.key.get_or_init(|| key) == key
    }

    /// The console of this seat is connected: gives its folders. Only the session calls it.
    pub(crate) fn occupy(&self, owner: Owner) -> Home {
        let console = owner.console().clone();
        self.assign(console.key());
        let home = self.registry.meet(&console);
        *lock(&self.info) = Some(ConsoleInfo::of(&console));
        *lock(&self.owner) = Some(owner);
        *lock(&self.home) = Some(home.clone());
        self.names.get_or_init(|| Names::in_folder(&home.config));
        home
    }

    /// The names given to the channels of this console, once it has been connected.
    pub fn names(&self) -> Option<Names> {
        self.names.get().cloned()
    }

    /// The console is no longer connected. The seat stays its own.
    pub(crate) fn vacate(&self) {
        lock(&self.owner).take();
    }

    /// The console as the owner of disks and sound cards, while it is connected.
    pub fn owner(&self) -> Option<Owner> {
        lock(&self.owner).clone()
    }

    /// The folders of the console or, before one is known, those of the last one, to look at.
    pub fn home(&self) -> Home {
        lock(&self.home).clone().unwrap_or_else(|| self.registry.waiting())
    }

    pub fn registry(&self) -> &Arc<Registry> {
        &self.registry
    }

    /// Name given by the user, else the model; none while the seat is vacant.
    pub fn name(&self) -> Option<String> {
        let given = self.key().and_then(|key| self.registry.given_name(key));
        given.or_else(|| lock(&self.info).as_ref().map(|i| i.name.clone()))
    }

    /// The model, whatever name the user gave; empty while the seat is vacant.
    pub fn model(&self) -> String {
        lock(&self.info).as_ref().map(|i| i.name.clone()).unwrap_or_default()
    }

    pub fn kind(&self) -> Kind {
        self.mixer.unwrap_or_else(|| Kind::of_rode(&self.model()))
    }

    /// Where the console was plugged in last, as shown to the user.
    pub fn port(&self) -> String {
        lock(&self.info).as_ref().map(|i| i.port.clone()).unwrap_or_default()
    }
}

/// What asks one session, and only that one, to do something.
#[derive(Clone, Debug)]
pub struct Remote {
    seat: Arc<Seat>,
    /// None for a mixer that has no worker: what a RØDE console is asked is dropped.
    commands: Option<Sender<Command>>,
}

impl Remote {
    pub(crate) fn new(seat: Arc<Seat>, commands: Sender<Command>) -> Remote {
        Remote { seat, commands: Some(commands) }
    }

    pub fn without_worker(seat: Arc<Seat>) -> Remote {
        Remote { seat, commands: None }
    }

    pub fn id(&self) -> SessionId {
        self.seat.id()
    }

    pub fn seat(&self) -> &Arc<Seat> {
        &self.seat
    }

    /// False when the session has ended, or has no worker.
    pub fn send(&self, command: Command) -> bool {
        self.commands.as_ref().is_some_and(|c| c.send(command).is_ok())
    }
}

/// Names of the sessions, made different when two consoles would read the same.
pub fn labels(remotes: &[Remote]) -> Vec<String> {
    let named: Vec<(String, String)> =
        remotes.iter().map(|r| (r.seat().name().unwrap_or_default(), r.seat().port())).collect();
    consoles::labels(&named)
}

/// What happens to a session.
#[derive(Debug)]
pub enum SessionEvent {
    /// It exists from now on; always the first event.
    Opened(Remote),
    /// Its vacant seat was given to a console.
    Assigned,
    Update(Update),
}

type Notify = Arc<dyn Fn(SessionId, SessionEvent) + Send + Sync>;

struct Shared {
    platform: Platform,
    registry: Arc<Registry>,
    notify: Notify,
    sessions: Mutex<Vec<(Remote, Worker)>>,
}

impl Shared {
    fn open(&self, key: Option<ConsoleKey>) -> (Remote, Worker) {
        let seat = Arc::new(Seat::new(SessionId::next(), self.registry.clone()));
        if let Some(key) = key {
            seat.assign(key);
        }
        let platform = self.platform.clone();
        open(&self.notify, seat.clone(), |tell| Worker::spawn(platform, seat, tell))
    }

    /// Gives a session to every console that has none.
    fn seat_all(&self) {
        let mut found = self.platform.bus.scan();
        self.platform.census.note(&found);
        let last = self.registry.last();
        found.sort_by_key(|c| Some(c.key()) != last);
        let mut sessions = lock(&self.sessions);
        for key in found.iter().map(|c| c.key()) {
            if sessions.iter().any(|(r, _)| r.seat().key() == Some(key)) {
                continue;
            }
            let vacant = sessions.iter().map(|(r, _)| r).find(|r| r.seat().key().is_none());
            match vacant {
                Some(remote) if remote.seat().assign(key) => {
                    (self.notify)(remote.id(), SessionEvent::Assigned);
                    remote.send(Command::Presence);
                }
                _ => sessions.push(self.open(Some(key))),
            }
        }
        if sessions.is_empty() {
            sessions.push(self.open(None));
        }
    }
}

/// Announces a session, then starts its worker: nobody hears of a session before it exists.
fn open(
    notify: &Notify,
    seat: Arc<Seat>,
    spawn: impl FnOnce(Box<dyn Fn(Update) + Send>) -> Worker,
) -> (Remote, Worker) {
    let id = seat.id();
    let (gate, opened) = mpsc::channel::<()>();
    let opened = Mutex::new(Some(opened));
    let tell = notify.clone();
    let worker = spawn(Box::new(move |update| {
        if let Some(opened) = lock(&opened).take() {
            let _ = opened.recv();
        }
        tell(id, SessionEvent::Update(update));
    }));
    let remote = Remote::new(seat, worker.sender());
    notify(id, SessionEvent::Opened(remote.clone()));
    drop(gate);
    (remote, worker)
}

enum Signal {
    Changed,
    Stop,
}

/// The sessions of every console of this computer.
pub struct Fleet {
    shared: Arc<Shared>,
    watcher: Option<(Sender<Signal>, JoinHandle<()>)>,
}

impl Fleet {
    /// Opens a session for each console that is connected, then for each one that appears.
    pub fn start(
        platform: Platform,
        registry: Arc<Registry>,
        notify: impl Fn(SessionId, SessionEvent) + Send + Sync + 'static,
    ) -> Fleet {
        let (signals, received) = mpsc::channel();
        let wake = signals.clone();
        let watch = platform.bus.watch(Arc::new(move || {
            let _ = wake.send(Signal::Changed);
        }));
        let timings = platform.timings.clone();
        let supported = platform.bus.supported();
        let shared =
            Arc::new(Shared { platform, registry, notify: Arc::new(notify), sessions: Mutex::default() });
        shared.seat_all();
        let watcher = supported.then(|| {
            let shared = shared.clone();
            let thread = thread::spawn(move || {
                let _watch = watch;
                loop {
                    match received.recv_timeout(timings.rescan) {
                        Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                        Ok(Signal::Changed) => thread::sleep(timings.settle),
                        Err(RecvTimeoutError::Timeout) => {}
                    }
                    if received.try_iter().any(|s| matches!(s, Signal::Stop)) {
                        return;
                    }
                    shared.seat_all();
                }
            });
            (signals, thread)
        });
        Fleet { shared, watcher }
    }

    /// Sessions of simulated consoles, all plugged into one simulated computer.
    pub fn demo(
        models: &[Source],
        registry: Arc<Registry>,
        notify: impl Fn(SessionId, SessionEvent) + Send + Sync + 'static,
    ) -> Fleet {
        let desk = DemoDesk::new(models);
        let notify: Notify = Arc::new(notify);
        let sessions = models
            .iter()
            .enumerate()
            .filter_map(|(i, model)| Some((*model, desk.owner(i)?)))
            .map(|(model, owner)| {
                let seat = Arc::new(Seat::new(SessionId::next(), registry.clone()));
                let home = seat.occupy(owner.clone());
                let names = seat.names().unwrap_or_default();
                let desk = desk.clone();
                open(&notify, seat, |tell| Worker::spawn_demo(model, desk, owner, home, names, tell))
            })
            .collect();
        let platform = Platform { bus: Arc::new(desk), ..Platform::system() };
        let shared = Shared { platform, registry, notify, sessions: Mutex::new(sessions) };
        Fleet { shared: Arc::new(shared), watcher: None }
    }

    /// The sessions, in the order they were opened.
    pub fn remotes(&self) -> Vec<Remote> {
        lock(&self.shared.sessions).iter().map(|(r, _)| r.clone()).collect()
    }

    /// Ends every session together, then waits for all of them.
    pub fn stop(mut self) {
        if let Some((signals, thread)) = self.watcher.take() {
            let _ = signals.send(Signal::Stop);
            let _ = thread.join();
        }
        let sessions = std::mem::take(&mut *lock(&self.shared.sessions));
        sessions.iter().for_each(|(_, worker)| worker.ask_to_stop());
        sessions.into_iter().for_each(|(_, worker)| worker.stop());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consoles::Bases;

    #[test]
    fn a_mixer_has_a_seat_of_its_own_and_takes_no_command_of_a_console() {
        let dir = tempfile::tempdir().expect("dir");
        let registry = Arc::new(Registry::open(Bases::below(dir.path())));
        let seat =
            |serial| Arc::new(Seat::for_mixer(SessionId::next(), registry.clone(), Kind::Goxlr, serial));
        let remotes = [Remote::without_worker(seat("S1")), Remote::without_worker(seat("S2"))];
        assert!(!remotes[0].send(Command::Presence));
        assert_eq!(remotes[0].seat().kind(), Kind::Goxlr);
        assert_eq!(remotes[0].seat().key(), Some(ConsoleKey::of_mixer("goxlr", "S1")));
        assert!(remotes[0].seat().owner().is_none());
        assert_eq!(labels(&remotes), ["GoXLR (S1)", "GoXLR (S2)"]);
    }
}
