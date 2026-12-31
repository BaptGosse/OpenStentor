//! A mixer that is not a RØDE console beside the RØDE ones: a row of the switcher and a window of its
//! own, without taking anything that belongs to a RØDE console.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use i_slint_backend_testing::mock_elapsed_time;
use openstentor_app::api::Roster;
use openstentor_app::connection::{Platform, Timings};
use openstentor_app::consoles::{Bases, Registry};
use openstentor_app::desk::{Desk, Post, Setup, Sound};
use openstentor_app::fleet::{Fleet, Remote, Seat, SessionId};
use openstentor_app::mixer::Kind;
use openstentor_app::pages::app_settings;
use openstentor_app::prefs::Preferences;
use openstentor_app::worker::Source;
use openstentor_app::{
    AppWindow, BroadcastPage, ConsoleTab, Consoles, Mixer, MixerKind, ObsPage, PadsComputer,
};
use openstentor_device::place::Census;
use openstentor_device::reconnect::{Backoff, Patience, SystemClock};
use openstentor_device::transfer::{self, Storage};
use openstentor_device::transport::scripted::{Device, ScriptedBus};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model};

const LIMIT: Duration = Duration::from_secs(10);
const MULTITRACK: u16 = 0x0094;

struct NoStorage;

impl Storage for NoStorage {
    fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<transfer::Volume, transfer::Error> {
        Err(transfer::Error::VolumeNotFound)
    }

    fn detach(&mut self) -> Result<(), transfer::Error> {
        Ok(())
    }

    fn release(&mut self) -> Result<(), transfer::Error> {
        Ok(())
    }
}

fn timings() -> Timings {
    Timings {
        patience: Patience {
            idle_before_probe: Duration::from_millis(100),
            probe_deadline: Duration::from_millis(150),
            decode_streak: 6,
            sleep_gap: Duration::from_secs(3),
        },
        backoff: Backoff::new(Duration::from_millis(20), Duration::from_millis(100)),
        connect_timeout: Duration::from_secs(1),
        settle: Duration::from_millis(10),
        rescan: Duration::from_millis(400),
        recheck: Duration::from_millis(100),
        stable: Duration::ZERO,
    }
}

struct Rig {
    desk: Rc<Desk>,
    post: Post,
    roster: Arc<Roster>,
    registry: Arc<Registry>,
    fleet: Option<Fleet>,
    bus: ScriptedBus,
    dir: tempfile::TempDir,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.desk.stop();
        if let Some(fleet) = self.fleet.take() {
            fleet.stop();
        }
    }
}

impl Rig {
    /// Simulated RØDE consoles, or none: then the seat that waits for one.
    fn new(models: &[Source]) -> Rig {
        static PLATFORM: std::sync::Once = std::sync::Once::new();
        PLATFORM.call_once(i_slint_backend_testing::init_no_event_loop);
        let dir = tempfile::tempdir().expect("dir");
        let registry = Arc::new(Registry::open(Bases::below(dir.path())));
        let roster = Roster::new();
        let desk = Desk::open(Setup {
            registry: registry.clone(),
            roster: roster.clone(),
            preferences: dir.path().join("preferences.json"),
            demo: !models.is_empty(),
            advanced: false,
            size: None,
            sound: Sound::Absent,
        })
        .expect("window");
        let post = Post::default();
        let (letters, record) = (post.clone(), roster.clone());
        let notify = move |id, event| {
            record.record(id, &event);
            letters.send(id, event);
        };
        let bus = ScriptedBus::new();
        let fleet = if models.is_empty() {
            let platform = Platform {
                bus: Arc::new(bus.clone()),
                clock: Arc::new(SystemClock),
                timings: timings(),
                storage: Arc::new(|_, _, _| Box::new(NoStorage)),
                census: Census::default(),
                meters: false,
            };
            Fleet::start(platform, registry.clone(), notify)
        } else {
            Fleet::demo(models, registry.clone(), notify)
        };
        let rig = Rig { desk, post, roster, registry, fleet: Some(fleet), bus, dir };
        rig.post.deliver();
        rig.desk.raise();
        let count = models.len();
        rig.until("every console to answer", |rig| {
            (0..count).all(|i| !rig.ui(rig.rode(i)).get_device_name().is_empty())
        });
        rig
    }

    fn until(&self, what: &str, ready: impl Fn(&Rig) -> bool) {
        let deadline = Instant::now() + LIMIT;
        while Instant::now() < deadline {
            self.post.deliver();
            mock_elapsed_time(Duration::from_millis(500));
            if ready(self) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for: {what}");
    }

    /// The session of a RØDE console, or of the seat that waits for one.
    fn rode(&self, console: usize) -> SessionId {
        self.roster.entries()[console].remote.id()
    }

    /// Gives a session to a GoXLR.
    fn goxlr(&self, serial: &str) -> SessionId {
        let seat = Seat::for_mixer(SessionId::next(), self.registry.clone(), Kind::Goxlr, serial);
        let remote = Remote::without_worker(Arc::new(seat));
        let id = remote.id();
        self.desk.open_mixer(remote).expect("a window");
        turn();
        id
    }

    fn ui(&self, id: SessionId) -> AppWindow {
        self.desk.window_of(id).expect("a window")
    }

    fn main(&self) -> AppWindow {
        self.desk.main_window().expect("the main window")
    }

    fn choose(&self, id: SessionId) {
        self.main().global::<Consoles>().invoke_choose(id.number());
        turn();
    }

    fn tabs(&self) -> Vec<ConsoleTab> {
        self.main().global::<Consoles>().get_list().iter().collect()
    }

    fn rows(&self) -> Vec<i32> {
        self.tabs().iter().map(|t| t.id).collect()
    }

    fn ctrl(&self, digit: &str) {
        let main = self.main();
        let window = main.window();
        window.dispatch_event(WindowEvent::WindowActiveChanged(true));
        window.dispatch_event(WindowEvent::KeyPressed { text: Key::Control.into() });
        window.dispatch_event(WindowEvent::KeyPressed { text: digit.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: digit.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: Key::Control.into() });
        turn();
    }
}

/// Lets what was put off happen.
fn turn() {
    for _ in 0..3 {
        mock_elapsed_time(Duration::from_millis(1));
    }
}

#[test]
fn a_mixer_takes_the_window_of_the_seat_that_waits_and_needs_no_switcher() {
    let rig = Rig::new(&[]);
    let vacant = rig.desk.shown().expect("the seat that waits");
    let goxlr = rig.goxlr("S1");
    assert_eq!(rig.desk.shown(), Some(goxlr));
    assert!(!rig.desk.is_visible(vacant));
    let main = rig.main();
    assert_eq!(main.global::<Mixer>().get_kind(), MixerKind::Goxlr);
    assert!(!main.global::<Mixer>().get_computer());
    assert_eq!(rig.rows(), [goxlr.number()], "no switcher for one mixer");
    assert_eq!(main.global::<Consoles>().get_current(), 0);
    assert_eq!(main.global::<Consoles>().get_title(), "OpenStentor");
    assert_eq!(rig.roster.shown().map(|e| e.remote.id()), Some(vacant));
}

#[test]
fn a_rode_console_plugged_after_a_mixer_comes_second_and_leaves_the_screen_alone() {
    let rig = Rig::new(&[]);
    let vacant = rig.desk.shown().expect("the seat that waits");
    let goxlr = rig.goxlr("S1");
    let _device: Device = rig.bus.plug(MULTITRACK, "A", "1-1");
    rig.until("the console in the switcher", |rig| rig.tabs().len() == 2);
    assert_eq!(rig.desk.shown(), Some(goxlr));
    assert_eq!(rig.rows(), [goxlr.number(), vacant.number()]);
    rig.until("the console to answer", |rig| !rig.ui(vacant).get_device_name().is_empty());
    assert_eq!(rig.desk.shown(), Some(goxlr), "the screen is left alone");

    rig.ctrl("2");
    assert_eq!(rig.desk.shown(), Some(vacant));
    assert_eq!(rig.main().global::<Mixer>().get_kind(), MixerKind::ProIi);
    assert_eq!(rig.registry.last(), rig.roster.entries()[0].remote.seat().key());
    rig.ctrl("1");
    assert_eq!(rig.desk.shown(), Some(goxlr));
    assert_eq!(rig.main().global::<Consoles>().get_current(), 0);
}

#[test]
fn showing_a_mixer_leaves_the_commands_the_last_console_and_the_mixes_to_the_rode_console() {
    let rig = Rig::new(&[Source::Demo]);
    let rode = rig.rode(0);
    let home = rig.roster.entries()[0].remote.seat().home();
    let key = rig.roster.entries()[0].remote.seat().key();
    let mixes = openstentor_app::softmix::shared();
    rig.until("the mixes of the console", |_| mixes.folder().as_deref() == Some(home.config.as_path()));

    let goxlr = rig.goxlr("S1");
    assert_eq!(rig.desk.shown(), Some(rode), "a mixer that comes does not take the screen");
    assert_eq!(rig.rows(), [rode.number(), goxlr.number()]);
    rig.choose(goxlr);
    assert_eq!(rig.desk.shown(), Some(goxlr));
    assert_eq!(rig.roster.shown().map(|e| e.remote.id()), Some(rode));
    assert_eq!(rig.registry.last(), key);
    assert_eq!(mixes.folder().as_deref(), Some(home.config.as_path()));
    assert_eq!(rig.registry.count(), 1, "a mixer is not a console of its own");

    rig.choose(rode);
    assert_eq!(rig.desk.shown(), Some(rode));
    assert_eq!(rig.main().global::<Mixer>().get_kind(), MixerKind::ProIi);
}

#[test]
fn the_pages_of_the_application_answer_in_the_window_of_a_mixer_and_after_a_switch() {
    let rig = Rig::new(&[Source::Demo]);
    let path = rig.dir.path().join("preferences.json");
    rig.desk.set_settings(app_settings::open(path.clone(), Rc::new(RefCell::new(None))));
    let mixes = openstentor_app::softmix::shared();
    let goxlr = rig.goxlr("S1");
    rig.choose(goxlr);
    let main = rig.main();
    assert_eq!(main.global::<Mixer>().get_kind(), MixerKind::Goxlr);
    main.global::<ObsPage>().invoke_control_toggled(true);
    assert!(Preferences::load(&path).obs_control, "OBS");
    let before = mixes.list().len();
    main.global::<BroadcastPage>().invoke_desk_pressed("mix.new".into());
    assert_eq!(mixes.list().len(), before + 1, "the desk of Broadcast");
    main.global::<PadsComputer>().invoke_refresh(3);
    assert_eq!(main.global::<PadsComputer>().get_pad(), 3, "the soundboard");

    rig.choose(rig.rode(0));
    rig.main().global::<BroadcastPage>().invoke_desk_pressed("mix.new".into());
    assert_eq!(mixes.list().len(), before + 2, "the desk of Broadcast for the console after a switch");
}

#[test]
fn a_mixer_turned_off_leaves_the_switcher_and_its_place_and_comes_back() {
    let rig = Rig::new(&[Source::Demo]);
    let rode = rig.rode(0);
    let goxlr = rig.goxlr("S1");
    rig.choose(goxlr);
    rig.desk.set_listed(goxlr, false);
    turn();
    assert_eq!(rig.desk.shown(), Some(rode));
    assert_eq!(rig.rows(), [rode.number()]);
    rig.ctrl("2");
    assert_eq!(rig.desk.shown(), Some(rode), "nothing to choose");
    rig.desk.set_listed(goxlr, true);
    assert_eq!(rig.rows(), [rode.number(), goxlr.number()]);
    assert_eq!(rig.desk.shown(), Some(rode));
}

#[test]
fn the_seat_that_waits_comes_back_when_the_only_mixer_is_turned_off() {
    let rig = Rig::new(&[]);
    let vacant = rig.desk.shown().expect("the seat that waits");
    let goxlr = rig.goxlr("S1");
    rig.desk.set_listed(goxlr, false);
    turn();
    assert_eq!(rig.desk.shown(), Some(vacant));
    assert_eq!(rig.rows(), [vacant.number()]);
    assert_eq!(rig.main().global::<Mixer>().get_kind(), MixerKind::Vacant);
    rig.desk.set_listed(goxlr, true);
    turn();
    assert_eq!(rig.desk.shown(), Some(goxlr));
}
