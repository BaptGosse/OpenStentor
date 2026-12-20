//! OpenStentor among the other programs of the desktop: its notifications, its global shortcuts
//! and what its icon in the notification area says.
//!
//! Everything here listens to the same events as a program on the local socket would, and acts
//! through the same API. Nothing is written to the console.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use openstentor_i18n::tr;
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, Timer, TimerMode};

use crate::api::hub::{Filter, Whose};
use crate::api::types::Event;
use crate::api::{Api, Roster};
use crate::background::{Tray, TrayAction, TrayState};
use crate::notices::{Finished, Kind, Notice, Offer, Policy, Switches, presence};
use crate::platform::{self, Shortcut, ShortcutEvent, Toast};
use crate::prefs::Preferences;
use crate::shortcuts::{self, Action, Emergency};
use crate::{ToastKind, Ui, desk};

/// Name of the variable that brings the demo to a state for pictures: words separated by commas.
/// `shortcuts-bound`, `shortcuts-none`, `shortcuts-failed`; `notifications-none`.
pub const STATE_VARIABLE: &str = "OPENSTENTOR_DESKTOP_STATE";
/// Time a portal that stopped has to be there again.
const PORTAL_BACK: Duration = Duration::from_secs(2);
/// A portal that stops again this soon is not asked by itself any more.
const STEADY: Duration = Duration::from_secs(60);

/// How the global shortcuts stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keys {
    /// Not known yet: the desktop is being asked.
    Asking,
    /// The desktop has no portal for them.
    NoPortal,
    /// The portal is there and nothing was chosen.
    NotChosen,
    /// The desktop is showing its dialog.
    Waiting,
    /// The shortcuts are registered; each has the key the desktop gave it, or none.
    Bound,
    Failed(String),
    /// The shortcuts answered, and the desktop ended them.
    Stopped,
}

/// What the page of the shortcuts shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutView {
    pub keys: Keys,
    /// Every action with its key, empty when it has none.
    pub rows: Vec<(Action, String)>,
}

#[derive(Default)]
struct Seen {
    live: Option<bool>,
    recording: bool,
    paused: bool,
    muted: HashMap<u8, bool>,
}

/// The session with the portal. Each time one is asked for has its number: what an earlier one still
/// says is ignored.
#[derive(Default)]
struct Link {
    serial: u32,
    session: Option<Arc<platform::shortcuts::Session>>,
    /// When the portal was last asked again because it had stopped.
    again: Option<Instant>,
}

struct Inner {
    demo: bool,
    policy: Mutex<Policy>,
    front: AtomicBool,
    seen: Mutex<HashMap<String, Seen>>,
    tray: Mutex<Option<Tray>>,
    sent: Mutex<Vec<Notice>>,
    keys: Mutex<(Keys, HashMap<String, String>)>,
    /// The keys chosen in OpenStentor, for a system where the desktop does not choose them.
    chosen: Mutex<HashMap<String, String>>,
    link: Mutex<Link>,
    /// 0 not known, 1 the desktop shows notifications, 2 it does not.
    service: AtomicU8,
}

static ACTIVE: OnceLock<Arc<Inner>> = OnceLock::new();
static FAILURE_TOLD: AtomicBool = AtomicBool::new(false);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The keys a demonstration shows once the shortcuts are registered.
fn sample_keys() -> HashMap<String, String> {
    [
        ("record", "Ctrl+Alt+R"),
        ("marker", "Ctrl+Alt+M"),
        ("mute-all", "Ctrl+Alt+Space"),
        ("mute-1", "Ctrl+Alt+1"),
        ("mute-2", "Ctrl+Alt+2"),
        ("pad-1", "Ctrl+Alt+F1"),
    ]
    .into_iter()
    .map(|(id, key)| (id.to_string(), key.to_string()))
    .collect()
}

impl Inner {
    fn new(prefs: &Preferences, demo: bool) -> Inner {
        Inner {
            demo,
            policy: Mutex::new(Policy::new(Switches::of(prefs))),
            front: AtomicBool::new(false),
            seen: Mutex::default(),
            tray: Mutex::default(),
            sent: Mutex::default(),
            keys: Mutex::new((Keys::Asking, HashMap::new())),
            chosen: Mutex::new(prefs.shortcut_keys.clone().into_iter().collect()),
            link: Mutex::default(),
            service: AtomicU8::new(0),
        }
    }

    /// What an event of a console changes, and the notices that follow.
    fn observe(&self, console: &str, event: &Event, now: Instant) -> Vec<Notice> {
        let front = self.front.load(Ordering::Relaxed);
        let mut told = Vec::new();
        {
            let mut seen = lock(&self.seen);
            let seen = seen.entry(console.to_string()).or_default();
            let mut policy = lock(&self.policy);
            match event {
                Event::Connection(link) => {
                    if let Some(live) = presence(&link.state) {
                        seen.live = Some(live);
                    }
                    told.extend(policy.link(console, &link.state, front, now));
                }
                Event::Recorder(recorder) => {
                    seen.recording = recorder.state == "recording";
                    seen.paused = recorder.state == "paused";
                    told.extend(policy.recorder(
                        console,
                        &recorder.state,
                        recorder.elapsed_ms,
                        recorder.remaining_s,
                        front,
                        now,
                    ));
                }
                Event::Channel(channel) => {
                    seen.muted.insert(channel.channel, channel.muted);
                }
                _ => {}
            }
        }
        self.show_in_tray();
        told
    }

    fn tray_state(&self) -> TrayState {
        let mut state = TrayState { emergency: shortcuts::runner().follow(), ..TrayState::default() };
        let seen = lock(&self.seen);
        for console in seen.values() {
            state.recording |= console.recording;
            state.paused |= console.paused;
            state.away |= console.live == Some(false);
            let muted = console.muted.values().filter(|m| **m).count();
            state.muted = state.muted.max(muted);
            state.all_muted |= muted > 0 && muted == console.muted.len();
        }
        state
    }

    fn show_in_tray(&self) {
        let state = self.tray_state();
        if let Some(tray) = lock(&self.tray).as_ref() {
            tray.set_state(state);
        }
    }

    fn deliver(&self, notices: Vec<Notice>) {
        for notice in notices {
            if self.demo {
                lock(&self.sent).push(notice);
                continue;
            }
            let toast = Toast {
                title: notice.title,
                body: notice.body,
                button: notice.button,
                urgent: notice.kind == Kind::Lost,
            };
            let offer = notice.offer;
            std::thread::spawn(move || {
                let pressed = Box::new(move || {
                    if let Some(offer) = offer {
                        let _ = slint::invoke_from_event_loop(move || perform(&offer));
                    }
                });
                if let Err(why) = platform::notify::send(toast, pressed)
                    && !FAILURE_TOLD.swap(true, Ordering::Relaxed)
                {
                    eprintln!("openstentor: the desktop shows no notification: {why}");
                }
            });
        }
    }

    fn set_keys(&self, keys: Keys) {
        lock(&self.keys).0 = keys;
        refresh_page();
    }

    fn heard(self: &Arc<Inner>, event: ShortcutEvent) {
        match event {
            ShortcutEvent::Pressed(id) => {
                if let Some(action) = Action::from_id(&id)
                    && shortcuts::runner().key_down(action, Instant::now())
                {
                    run_and_tell(action);
                }
            }
            ShortcutEvent::Released(id) => {
                if let Some(action) = Action::from_id(&id) {
                    shortcuts::runner().key_up(action);
                }
            }
            ShortcutEvent::Keys(list) => {
                lock(&self.keys).1 = list.into_iter().collect();
                refresh_page();
            }
            ShortcutEvent::Closed => self.ended(false),
            ShortcutEvent::Restarted => self.ended(true),
        }
    }

    /// Stops hearing the session, if there is one, and gives the number of the next one.
    fn let_go(&self) -> (u32, Option<Arc<platform::shortcuts::Session>>) {
        let mut link = lock(&self.link);
        link.serial = link.serial.wrapping_add(1);
        (link.serial, link.session.take())
    }

    /// [`Inner::let_go`], and tells the portal.
    fn end_session(&self) -> u32 {
        let (serial, session) = self.let_go();
        if let Some(session) = session {
            session.close();
        }
        serial
    }

    fn is_current(&self, serial: u32) -> bool {
        lock(&self.link).serial == serial
    }

    /// Whether a portal that stopped is worth asking again at `now`.
    fn try_again(&self, now: Instant) -> bool {
        let before = lock(&self.link).again.replace(now);
        before.is_none_or(|at| now.saturating_duration_since(at) >= STEADY)
    }

    /// The session ended by itself. When the portal only started again, the shortcuts are registered
    /// again, as at each start of the application; otherwise the person is told. A registration that
    /// was waiting for its answer says by itself that it failed.
    fn ended(self: &Arc<Inner>, restarted: bool) {
        if lock(&self.keys).0 != Keys::Bound {
            return;
        }
        let (serial, _) = self.let_go();
        if !restarted || !self.try_again(Instant::now()) {
            return self.stopped();
        }
        if self.demo {
            return;
        }
        self.set_keys(Keys::Asking);
        let inner = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(PORTAL_BACK);
            if inner.is_current(serial) && !inner.bind() {
                inner.stopped();
            }
        });
    }

    /// The shortcuts do not answer any more: says it in the settings and in the window.
    fn stopped(&self) {
        *lock(&self.keys) = (Keys::Stopped, HashMap::new());
        refresh_page();
        say_in_window(shortcuts_stopped());
    }

    /// Opens a session with the portal and registers the shortcuts in it. No lock is held while the
    /// desktop and the person answer.
    fn register(self: &Arc<Inner>, serial: u32) -> Result<Vec<(String, String)>, String> {
        let chosen = lock(&self.chosen).clone();
        let wanted: Vec<Shortcut> = Action::all()
            .into_iter()
            .map(|a| Shortcut { id: a.id(), description: a.name(), key: chosen.get(&a.id()).cloned() })
            .collect();
        let weak: Weak<Inner> = Arc::downgrade(self);
        let heard = Arc::new(move |event| {
            if let Some(inner) = weak.upgrade().filter(|inner| inner.is_current(serial)) {
                inner.heard(event);
            }
        });
        let session = Arc::new(platform::shortcuts::open(wanted, heard)?);
        {
            let mut link = lock(&self.link);
            if link.serial == serial {
                link.session = Some(session.clone());
            }
        }
        if !self.is_current(serial) {
            session.close();
            return Err("cancelled".into());
        }
        session.bind()
    }

    /// Registers the shortcuts, which makes the desktop ask for their keys; waits for the answer. A
    /// session takes them once, so that each time has its own, and a failure leaves none. False when
    /// they are not registered, unless another request took the place of this one.
    fn bind(self: &Arc<Inner>) -> bool {
        self.set_keys(Keys::Waiting);
        let serial = self.end_session();
        let outcome = self.register(serial);
        if !self.is_current(serial) {
            return true;
        }
        if outcome.is_err() {
            self.end_session();
        }
        match outcome {
            Ok(list) => {
                {
                    let mut keys = lock(&self.keys);
                    keys.1 = list.into_iter().collect();
                    keys.0 = Keys::Bound;
                }
                let _ = slint::invoke_from_event_loop(|| {
                    desk::with(|desk| {
                        if let Some(settings) = desk.settings() {
                            settings.keys_chosen();
                            settings.show();
                        }
                    });
                });
                true
            }
            Err(why) => {
                self.set_keys(if why == "cancelled" { Keys::NotChosen } else { Keys::Failed(why) });
                false
            }
        }
    }

    /// Finds out what the desktop offers, then registers the shortcuts again when they were chosen.
    fn discover(self: &Arc<Inner>, chosen: bool) {
        let service = if platform::notify::available() { 1 } else { 2 };
        self.service.store(service, Ordering::Relaxed);
        if !platform::shortcuts::offered() {
            self.set_keys(Keys::NoPortal);
            return;
        }
        self.set_keys(Keys::NotChosen);
        if platform::shortcuts::own_keys() {
            if !lock(&self.chosen).is_empty() {
                self.bind();
            }
        } else if chosen {
            self.bind();
        }
    }

    /// The keys chosen in OpenStentor changed: they are registered again, or given back when none is left.
    fn rebind(self: &Arc<Inner>) {
        if self.demo || !matches!(lock(&self.keys).0, Keys::NotChosen | Keys::Bound | Keys::Failed(_)) {
            return;
        }
        if lock(&self.chosen).is_empty() {
            self.end_session();
            *lock(&self.keys) = (Keys::NotChosen, HashMap::new());
            return refresh_page();
        }
        self.bind();
    }

    fn state_for_pictures(&self, words: &[String]) {
        let has = |word: &str| words.iter().any(|w| w == word);
        let (keys, list) = if has("shortcuts-bound") {
            (Keys::Bound, sample_keys())
        } else if has("shortcuts-none") {
            (Keys::NoPortal, HashMap::new())
        } else if has("shortcuts-failed") {
            (Keys::Failed(tr!("the desktop closed the dialog")), HashMap::new())
        } else {
            (Keys::NotChosen, HashMap::new())
        };
        *lock(&self.keys) = (keys, list);
        self.service.store(if has("notifications-none") { 2 } else { 1 }, Ordering::Relaxed);
    }
}

/// Whether the window is the one the person is looking at.
fn in_front(window: &slint::Window) -> bool {
    window.is_visible()
        && !window.is_minimized()
        && window.with_winit_window(|w| w.has_focus()).unwrap_or(true)
}

fn refresh_page() {
    let _ = slint::invoke_from_event_loop(|| {
        desk::with(|desk| {
            if let Some(settings) = desk.settings() {
                settings.show();
            }
        });
    });
}

fn say_in_window(text: String) {
    let _ = slint::invoke_from_event_loop(move || {
        desk::with(|desk| {
            if let Some(ui) = desk.main_window() {
                ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.into());
            }
        });
    });
}

/// Tells the person something that went wrong away from the window, such as a pad that could not
/// reach OBS.
pub fn say(text: String) {
    say_in_window(text);
}

/// Runs an action and, when the API refuses it, says why in the window.
pub fn run_and_tell(action: Action) {
    if let Err(why) = shortcuts::runner().run(action) {
        say_in_window(why);
    }
}

/// What the menu of the tray asks.
pub fn tray_action(action: TrayAction) {
    run_and_tell(match action {
        TrayAction::Record => Action::Record,
        TrayAction::MuteAll => Action::MuteAll,
        TrayAction::Marker => Action::Marker,
    });
}

/// What the button of a notification does, on the interface thread.
fn perform(offer: &Offer) {
    match offer {
        Offer::CopyRecording { console } => desk::with(|desk| {
            let id =
                ACTIVE.get().filter(|_| !console.is_empty()).and_then(|inner| inner.roster_find(console));
            desk.offer_latest_recording(id);
        }),
    }
}

impl Inner {
    fn roster_find(&self, console: &str) -> Option<crate::fleet::SessionId> {
        let roster = lock(&ROSTER).clone()?;
        roster.find(console).ok().map(|entry| entry.remote.id())
    }
}

static ROSTER: Mutex<Option<Arc<Roster>>> = Mutex::new(None);

/// A copy or an export is over; a notice follows when it was long and the window is not in front.
pub fn job_finished(text: &str, failed: bool, took: Duration) {
    let Some(inner) = ACTIVE.get() else { return };
    let front = inner.front.load(Ordering::Relaxed);
    let job = Finished { text: text.to_string(), failed, took };
    let told = lock(&inner.policy).finished(&job, front, Instant::now());
    inner.deliver(told.into_iter().collect());
}

/// The notices a demonstration would have sent, which it never shows to the desktop.
pub fn sent() -> Vec<Notice> {
    ACTIVE.get().map(|inner| lock(&inner.sent).clone()).unwrap_or_default()
}

/// The switches changed.
pub fn prefs_changed(prefs: &Preferences) {
    if let Some(inner) = ACTIVE.get() {
        lock(&inner.policy).set_switches(Switches::of(prefs));
        let before =
            std::mem::replace(&mut *lock(&inner.chosen), prefs.shortcut_keys.clone().into_iter().collect());
        if before != *lock(&inner.chosen) && platform::shortcuts::own_keys() {
            let inner = inner.clone();
            std::thread::spawn(move || inner.rebind());
        }
    }
}

/// Whether the desktop shows notifications: `None` while it is being asked.
pub fn notifications_available() -> Option<bool> {
    match ACTIVE.get()?.service.load(Ordering::Relaxed) {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

pub fn shortcut_view() -> ShortcutView {
    let mut keys =
        ACTIVE.get().map(|inner| lock(&inner.keys).clone()).unwrap_or((Keys::Asking, HashMap::new()));
    if platform::shortcuts::own_keys()
        && let Some(inner) = ACTIVE.get().filter(|inner| !inner.demo)
    {
        keys.1 = lock(&inner.chosen).clone();
    }
    let rows = Action::all()
        .into_iter()
        .map(|action| {
            let key = keys.1.get(&action.id()).cloned().unwrap_or_default();
            (action, key)
        })
        .collect();
    ShortcutView { keys: keys.0, rows }
}

/// Asks the desktop for the keys: its dialog opens. Nothing is registered before this.
pub fn choose_keys() {
    let Some(inner) = ACTIVE.get().cloned() else { return };
    if inner.demo {
        return;
    }
    std::thread::spawn(move || {
        inner.bind();
    });
}

/// The state of the tray, when a demonstration is asked for one.
pub fn tray_state_for_pictures(words: &[String]) -> TrayState {
    let has = |word: &str| words.iter().any(|w| w == word);
    TrayState {
        recording: has("tray-recording"),
        away: has("tray-away"),
        all_muted: has("tray-muted"),
        muted: usize::from(has("tray-muted")),
        paused: false,
        emergency: if has("tray-muted") { Emergency::PutsBack } else { Emergency::Mutes },
    }
}

/// The listeners of the application among the programs of the desktop. It lives on the interface
/// thread, for the timer that watches whether the window is in front.
pub struct Desktop {
    inner: Arc<Inner>,
    _watch: Timer,
}

impl Desktop {
    /// Starts listening to the consoles of `roster`. Nothing is asked of the desktop that the person
    /// has not asked for: the shortcuts are registered again only when they were chosen once.
    pub fn start(roster: Arc<Roster>, prefs: &Preferences, demo: bool) -> Desktop {
        let inner = Arc::new(Inner::new(prefs, demo));
        *lock(&ROSTER) = Some(roster.clone());
        let listener = inner.clone();
        roster.feed().subscribe(
            Filter { whose: Whose::All, ..Filter::all() },
            Box::new(move |notice| {
                let told = listener.observe(&notice.console, &notice.event, Instant::now());
                listener.deliver(told);
                true
            }),
        );
        if demo {
            let words: Vec<String> = std::env::var(STATE_VARIABLE)
                .unwrap_or_default()
                .split(',')
                .map(|w| w.trim().to_string())
                .collect();
            inner.state_for_pictures(&words);
        } else {
            let (finder, chosen) = (inner.clone(), prefs.shortcuts_chosen);
            std::thread::spawn(move || finder.discover(chosen));
        }
        let weak = Arc::downgrade(&inner);
        let watch = Timer::default();
        watch.start(TimerMode::Repeated, Duration::from_millis(500), move || {
            let Some(inner) = weak.upgrade() else { return };
            let mut front = false;
            desk::with(|desk| front = desk.main_window().is_some_and(|ui| in_front(ui.window())));
            inner.front.store(front, Ordering::Relaxed);
        });
        let _ = ACTIVE.set(inner.clone());
        Desktop { inner, _watch: watch }
    }

    /// Gives the actions the API they go through.
    pub fn attach(&self, api: Arc<Api>) {
        shortcuts::runner().attach(api);
    }

    /// Gives the icon the states to say.
    pub fn use_tray(&self, tray: Tray) {
        *lock(&self.inner.tray) = Some(tray);
        self.inner.show_in_tray();
    }

    /// Closes what was opened with the desktop.
    pub fn stop(&self) {
        self.inner.end_session();
    }
}

/// What the person reads when the desktop ended the shortcuts.
pub fn shortcuts_stopped() -> String {
    tr!(
        "The global shortcuts stopped working: your desktop ended them. Choose the keys again in the settings."
    )
}

/// What the person reads under the switches: where the notifications go.
pub fn notifications_note() -> String {
    match notifications_available() {
        Some(true) => tr!("Through your desktop"),
        Some(false) => {
            tr!("Your desktop shows no notification: OpenStentor keeps its messages in the window.")
        }
        None => tr!("Looking for the notifications of your desktop"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::types::{ChannelInfo, ConnectionInfo, RecorderInfo};

    fn desktop() -> Inner {
        Inner::new(&Preferences::default(), true)
    }

    fn link(state: &str) -> Event {
        Event::Connection(ConnectionInfo { state: state.into(), detail: String::new() })
    }

    fn recorder(state: &str, elapsed_ms: i64) -> Event {
        Event::Recorder(RecorderInfo {
            state: state.into(),
            elapsed_ms,
            destination: None,
            remaining_s: Some(7200),
        })
    }

    fn channel(number: u8, muted: bool) -> Event {
        Event::Channel(ChannelInfo {
            channel: number,
            label: number.to_string(),
            name: String::new(),
            title: String::new(),
            is_virtual: false,
            muted,
            listening: false,
            level: 0.5,
        })
    }

    #[test]
    fn the_tray_says_a_recording_a_silence_and_an_absence() {
        let inner = desktop();
        let t = Instant::now();
        inner.observe("Studio", &link("connected"), t);
        assert_eq!(inner.tray_state(), TrayState::default());
        inner.observe("Studio", &recorder("recording", 1000), t);
        assert!(inner.tray_state().recording);
        for n in 1..=3 {
            inner.observe("Studio", &channel(n, true), t);
        }
        let state = inner.tray_state();
        assert!(state.all_muted && state.muted == 3);
        inner.observe("Studio", &channel(2, false), t);
        let state = inner.tray_state();
        assert!(!state.all_muted && state.muted == 2);
        inner.observe("Studio", &link("searching"), t);
        assert!(inner.tray_state().away);
        inner.observe("Studio", &link("connected"), t);
        assert!(!inner.tray_state().away);
    }

    #[test]
    fn a_demonstration_keeps_its_notices_to_itself() {
        let inner = desktop();
        let t = Instant::now();
        inner.observe("Studio", &link("connected"), t);
        inner.observe("Studio", &recorder("recording", 5000), t);
        let told = inner.observe("Studio", &link("searching"), t + Duration::from_secs(5));
        assert_eq!(told.len(), 1);
        inner.deliver(told);
        assert_eq!(lock(&inner.sent).len(), 1);
    }

    #[test]
    fn shortcuts_the_desktop_ended_are_said_to_have_stopped() {
        let inner = Arc::new(desktop());
        inner.ended(false);
        assert_eq!(lock(&inner.keys).0, Keys::Asking, "there were none");
        inner.state_for_pictures(&["shortcuts-bound".into()]);
        let before = lock(&inner.link).serial;
        inner.ended(false);
        assert_eq!(*lock(&inner.keys), (Keys::Stopped, HashMap::new()));
        assert!(!inner.is_current(before), "the session that ended is not heard any more");
        assert!(!shortcuts_stopped().is_empty());
    }

    #[test]
    fn a_portal_that_starts_again_is_asked_again_unless_it_keeps_stopping() {
        let inner = Arc::new(desktop());
        let t = Instant::now();
        assert!(inner.try_again(t));
        assert!(!inner.try_again(t + Duration::from_secs(5)));
        assert!(inner.try_again(t + Duration::from_secs(120)));
        inner.state_for_pictures(&["shortcuts-bound".into()]);
        inner.ended(true);
        assert_eq!(lock(&inner.keys).0, Keys::Stopped, "it stopped twice in a row");
    }

    #[test]
    fn the_pictures_have_their_states() {
        let inner = desktop();
        inner.state_for_pictures(&["shortcuts-bound".into()]);
        assert_eq!(lock(&inner.keys).0, Keys::Bound);
        assert_eq!(lock(&inner.keys).1.get("record").map(String::as_str), Some("Ctrl+Alt+R"));
        inner.state_for_pictures(&["shortcuts-none".into(), "notifications-none".into()]);
        assert_eq!(lock(&inner.keys).0, Keys::NoPortal);
        assert_eq!(inner.service.load(Ordering::Relaxed), 2);
        assert!(tray_state_for_pictures(&["tray-recording".into()]).recording);
    }
}
