//! Interruptions of the connection, played on the scripted bus of simulated consoles.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use opencaster_device::discovery::{Bus, Choice, Console, Presence, UsbMode, choose, diff};
use opencaster_device::reconnect::{Patience, Reason, Stall, SystemClock, Watchdog};
use opencaster_device::safety::Protection;
use opencaster_device::transport::scripted::{Device, ScriptedBus, ScriptedClock};
use opencaster_device::transport::{OpenError, Transport, is_disconnect};
use opencaster_device::{Event, Session, SessionError};
use opencaster_protocol::{Change, Value};

const WAIT: Duration = Duration::from_millis(10);
const MULTITRACK: u16 = 0x0094;
const STANDARD: u16 = 0x0037;

fn quick() -> Patience {
    Patience {
        idle_before_probe: Duration::from_millis(100),
        probe_deadline: Duration::from_millis(150),
        decode_streak: 6,
        sleep_gap: Duration::from_secs(3),
    }
}

fn first(bus: &ScriptedBus) -> Console {
    bus.scan().into_iter().next().expect("a console")
}

fn session(bus: &ScriptedBus, console: &Console) -> Session<Box<dyn Transport>> {
    let transport = bus.open(console).expect("open");
    let mut session = Session::new(transport);
    session.set_watchdog(Watchdog::new(quick(), Arc::new(SystemClock)));
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(2)).expect("full sync");
    session
}

fn drain_until_error(session: &mut Session<Box<dyn Transport>>, limit: Duration) -> Option<SessionError> {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if let Err(e) = session.drain(WAIT) {
            return Some(e);
        }
    }
    None
}

fn plugged() -> (ScriptedBus, Device) {
    let bus = ScriptedBus::new();
    let device = bus.plug(MULTITRACK, "SERIAL-A", "1-1");
    (bus, device)
}

#[test]
fn unplugging_fails_reads_and_writes_at_once() {
    let (bus, device) = plugged();
    let mut s = session(&bus, &first(&bus));
    device.unplug();
    assert!(bus.scan().is_empty());
    let Some(SessionError::Io(e)) = drain_until_error(&mut s, Duration::from_secs(1)) else {
        panic!("expected an I/O error");
    };
    assert!(is_disconnect(&e));
    assert!(matches!(s.set_property(vec![1], "selectedBank", Value::Int(2)), Err(SessionError::Io(_))));
}

#[test]
fn a_restart_comes_back_with_the_state_and_a_new_session_syncs_fully() {
    let (bus, device) = plugged();
    let mut old = session(&bus, &first(&bus));
    device.with_console(|c| {
        c.change(Change::PropertyChanged {
            path: vec![0, 0],
            name: "faderLevel".into(),
            value: Value::Int(11),
        });
    });
    old.drain(WAIT).expect("drain");
    device.restart(Duration::from_millis(60));
    assert!(drain_until_error(&mut old, Duration::from_secs(1)).is_some());
    let deadline = Instant::now() + Duration::from_secs(2);
    while !device.is_present() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(device.is_present());
    let fresh = session(&bus, &first(&bus));
    let level = fresh.tree().and_then(|t| t.at(&[0, 0])).and_then(|n| n.prop("faderLevel").cloned());
    assert_eq!(level, Some(Value::Int(11)), "the console state survives its restart");
    assert!(drain_until_error(&mut old, Duration::from_millis(50)).is_some(), "the old session stays dead");
}

#[test]
fn a_frozen_console_is_probed_then_declared_stalled() {
    let (bus, device) = plugged();
    let mut s = session(&bus, &first(&bus));
    device.stall(true);
    let error = drain_until_error(&mut s, Duration::from_secs(3));
    assert!(matches!(error, Some(SessionError::Stalled(Stall::NoAnswer))), "{error:?}");
    assert!(s.health().probes >= 1);
}

#[test]
fn a_console_that_answers_the_probe_is_never_declared_stalled() {
    let (bus, _device) = plugged();
    let mut s = session(&bus, &first(&bus));
    assert!(drain_until_error(&mut s, Duration::from_millis(900)).is_none());
    assert!(s.health().probes >= 1, "a quiet console is probed");
}

#[test]
fn a_thaw_before_the_deadline_is_forgiven() {
    let (bus, device) = plugged();
    let mut s = session(&bus, &first(&bus));
    device.stall(true);
    let deadline = Instant::now() + Duration::from_secs(2);
    while s.health().probes == 0 && Instant::now() < deadline {
        s.drain(WAIT).expect("drain");
    }
    device.stall(false);
    assert!(drain_until_error(&mut s, Duration::from_millis(600)).is_none());
}

#[test]
fn a_streak_of_undecodable_messages_is_a_stall() {
    let (bus, device) = plugged();
    let mut s = session(&bus, &first(&bus));
    device.garbage(10);
    let error = drain_until_error(&mut s, Duration::from_secs(1));
    assert!(matches!(error, Some(SessionError::Stalled(Stall::DecodeErrors))), "{error:?}");
    assert!(s.health().rejected >= 6);
}

#[test]
fn good_messages_break_the_streak() {
    let (bus, device) = plugged();
    let mut s = session(&bus, &first(&bus));
    for _ in 0..3 {
        device.garbage(5);
        device.with_console(|c| {
            c.change(Change::PropertyChanged {
                path: vec![0, 0],
                name: "faderLevel".into(),
                value: Value::Int(7),
            });
        });
        let events = s.drain(WAIT).expect("no stall while good messages come in");
        assert!(events.iter().any(|e| matches!(e, Event::Changed(_))));
    }
    assert_eq!(s.health().decode_streak, 0);
    assert_eq!(s.health().rejected, 15);
}

#[test]
fn a_sleeping_computer_ends_the_session() {
    let (bus, _device) = plugged();
    let clock = ScriptedClock::new();
    let transport = bus.open(&first(&bus)).expect("open");
    let mut s = Session::new(transport);
    s.set_watchdog(Watchdog::new(
        Patience { idle_before_probe: Duration::from_secs(60), ..quick() },
        Arc::new(clock.clone()),
    ));
    s.start().expect("start");
    s.wait_full_sync(Duration::from_secs(2)).expect("sync");
    std::thread::sleep(Duration::from_millis(300));
    s.drain(WAIT).expect("awake");
    clock.suspend(Duration::from_secs(3600));
    std::thread::sleep(Duration::from_millis(300));
    let error = s.drain(WAIT).expect_err("the gap is noticed");
    assert!(matches!(error, SessionError::Stalled(Stall::Slept)));
    assert!(s.health().slept);
    assert_eq!(Reason::from(Stall::Slept), Reason::Slept);
}

#[test]
fn open_errors_say_what_is_wrong() {
    let (bus, device) = plugged();
    let console = first(&bus);
    device.deny_access(true);
    assert!(matches!(bus.open(&console), Err(OpenError::NoAccess)));
    device.deny_access(false);
    device.busy(true);
    assert!(matches!(bus.open(&console), Err(OpenError::Busy)));
    device.busy(false);
    assert!(bus.open(&console).is_ok());
    device.unplug();
    assert!(matches!(bus.open(&console), Err(OpenError::Gone)));
}

#[test]
fn switching_usb_mode_keeps_the_identity_and_changes_the_mode() {
    let (bus, device) = plugged();
    let before = first(&bus);
    assert_eq!(before.mode, UsbMode::Multitrack);
    let mut s = session(&bus, &before);
    device.switch_mode(STANDARD);
    let after = first(&bus);
    assert_eq!(after.mode, UsbMode::Standard);
    assert_eq!(after.key(), before.key());
    assert_eq!(after.port, before.port);
    assert!(drain_until_error(&mut s, Duration::from_secs(1)).is_some(), "the old session is dead");
    assert!(matches!(diff(&[before.clone()], &[after.clone()]).as_slice(), [Presence::ModeChanged { .. }]));
    let mut again = session(&bus, &after);
    assert!(again.drain(WAIT).is_ok());
}

#[test]
fn presence_changes_wake_the_watcher_at_once() {
    let bus = ScriptedBus::new();
    let woken = Arc::new(AtomicUsize::new(0));
    let w = woken.clone();
    let _guard = bus.watch(Arc::new(move || {
        w.fetch_add(1, Ordering::SeqCst);
    }));
    let device = bus.plug(MULTITRACK, "A", "1-1");
    assert_eq!(woken.load(Ordering::SeqCst), 1);
    device.unplug();
    assert_eq!(woken.load(Ordering::SeqCst), 2);
    device.replug();
    assert_eq!(woken.load(Ordering::SeqCst), 3);
    device.switch_mode(STANDARD);
    assert!(woken.load(Ordering::SeqCst) >= 5);
}

#[test]
fn a_dropped_watcher_is_not_woken() {
    let bus = ScriptedBus::new();
    let woken = Arc::new(AtomicUsize::new(0));
    let w = woken.clone();
    let guard = bus.watch(Arc::new(move || {
        w.fetch_add(1, Ordering::SeqCst);
    }));
    drop(guard);
    bus.plug(MULTITRACK, "A", "1-1");
    assert_eq!(woken.load(Ordering::SeqCst), 0);
}

#[test]
fn two_consoles_need_a_choice_and_the_remembered_one_wins() {
    let bus = ScriptedBus::new();
    let a = bus.plug(MULTITRACK, "A", "1-1");
    let b = bus.plug(STANDARD, "B", "1-2");
    let found = bus.scan();
    assert_eq!(found.len(), 2);
    assert!(matches!(choose(&found, None), Choice::Ask(list) if list.len() == 2));
    let remembered = b.console().expect("console").key();
    assert!(matches!(choose(&found, Some(remembered)), Choice::Use(c) if c.key() == remembered));
    b.unplug();
    let alone = bus.scan();
    assert!(
        matches!(choose(&alone, Some(remembered)), Choice::Use(c) if c.key() == a.console().expect("console").key())
    );
}

#[test]
fn protection_and_holders_are_reported_by_the_bus() {
    let (bus, _device) = plugged();
    let console = first(&bus);
    assert_eq!(bus.protection(&console), Protection::KernelQuirk);
    bus.set_protection(Protection::Unprotected);
    assert!(!bus.protection(&console).is_safe());
    bus.set_holders(&["some-program"]);
    assert_eq!(bus.holders(&console), ["some-program"]);
}
