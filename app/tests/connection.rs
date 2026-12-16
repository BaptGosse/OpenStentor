//! The worker's connection loop against the scripted bus: every way a console can go away and
//! come back, checked through what the interface would be told.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use opencaster_app::connection::{ConnectionInfo, Platform, Timings};
use opencaster_app::worker::{Command, Link, Update, Worker};
use opencaster_device::discovery::{Bus, ConsoleKey, NoBus};
use opencaster_device::reconnect::{Backoff, Patience, Reason};
use opencaster_device::remedy::Problem;
use opencaster_device::safety::Protection;
use opencaster_device::transfer::{self, Udisks};
use opencaster_device::transport::scripted::{Device, ScriptedBus, ScriptedClock};
use opencaster_protocol::{Change, Value};

const MULTITRACK: u16 = 0x0094;
const STANDARD: u16 = 0x0037;
const SERIAL: &str = "SERIAL-A";
const LIMIT: Duration = Duration::from_secs(8);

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
    worker: Option<Worker>,
    updates: Receiver<Update>,
    bus: ScriptedBus,
    clock: ScriptedClock,
    dir: tempfile::TempDir,
    infos: Vec<ConnectionInfo>,
}

impl Rig {
    fn start(bus: ScriptedBus) -> Rig {
        Rig::start_in(bus, tempfile::tempdir().expect("temp dir"))
    }

    fn start_in(bus: ScriptedBus, dir: tempfile::TempDir) -> Rig {
        let clock = ScriptedClock::new();
        let platform = Platform {
            bus: Arc::new(bus.clone()),
            clock: Arc::new(clock.clone()),
            timings: timings(),
            storage: Arc::new(|_, _| Box::new(Udisks::new())),
            meters: false,
        };
        let (tx, updates) = mpsc::channel();
        let tx = Mutex::new(tx);
        let worker = Worker::spawn_on(
            platform,
            dir.path().join("shows"),
            dir.path().join("cache"),
            dir.path().join("state"),
            move |u| {
                if let Ok(t) = tx.lock() {
                    let _ = t.send(u);
                }
            },
        );
        Rig { worker: Some(worker), updates, bus, clock, dir, infos: Vec::new() }
    }

    fn state_dir(&self) -> PathBuf {
        self.dir.path().join("state")
    }

    fn send(&self, command: Command) {
        if let Some(w) = &self.worker {
            w.sender().send(command).expect("send");
        }
    }

    /// Waits for an update that satisfies `pick`.
    fn until<R>(&mut self, what: &str, mut pick: impl FnMut(&Update) -> Option<R>) -> R {
        let deadline = Instant::now() + LIMIT;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            if let Ok(update) = self.updates.recv_timeout(left) {
                if let Update::Connection(info) = &update {
                    self.infos.push(info.clone());
                }
                if let Some(found) = pick(&update) {
                    return found;
                }
            }
        }
        panic!(
            "timed out waiting for: {what}\nconnection states seen: {:?}",
            self.infos.iter().map(|i| (i.link, i.reason)).collect::<Vec<_>>()
        );
    }

    fn link(&mut self, link: Link) -> ConnectionInfo {
        self.until(&format!("{link:?}"), |u| match u {
            Update::Connection(info) if info.link == link => Some(info.clone()),
            _ => None,
        })
    }

    fn connected(&mut self) -> ConnectionInfo {
        self.link(Link::Connected)
    }

    fn stop(mut self) {
        if let Some(w) = self.worker.take() {
            let started = Instant::now();
            w.stop();
            assert!(started.elapsed() < Duration::from_secs(3), "the worker stops promptly");
        }
    }
}

fn plugged() -> (ScriptedBus, Device) {
    let bus = ScriptedBus::new();
    let device = bus.plug(MULTITRACK, SERIAL, "1-1");
    (bus, device)
}

fn fader(level: i32) -> Change {
    Change::PropertyChanged { path: vec![0, 0], name: "faderLevel".into(), value: Value::Int(level) }
}

fn fader_level(update: &Update) -> Option<Value> {
    let Update::State(state) = update else { return None };
    state.tree.as_ref()?.at(&[0, 0])?.prop("faderLevel").cloned()
}

#[test]
fn a_console_that_is_there_gets_connected() {
    let (bus, _device) = plugged();
    let mut rig = Rig::start(bus);
    let info = rig.connected();
    let console = info.console.expect("console");
    assert_eq!(console.name, "RØDECaster Pro II");
    assert_eq!(console.mode, "multitrack");
    assert_eq!(console.support, "supported");
    assert_eq!(info.protection, Some(Protection::KernelQuirk));
    assert!(info.remedy.is_none() && info.reason.is_none());
    rig.stop();
}

#[test]
fn a_console_plugged_after_start_is_found_at_once() {
    let bus = ScriptedBus::new();
    let mut rig = Rig::start(bus.clone());
    let searching = rig.link(Link::Searching);
    assert_eq!(searching.remedy.as_ref().map(|r| r.problem), Some(Problem::Gone));
    let plugged_at = Instant::now();
    bus.plug(MULTITRACK, SERIAL, "1-1");
    rig.connected();
    assert!(plugged_at.elapsed() < Duration::from_millis(1500), "no waiting for a polling cycle");
    rig.stop();
}

#[test]
fn unplugging_and_replugging_resyncs_everything() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    let before = rig.until("the first state", fader_level);
    assert_ne!(before, Value::Int(127));
    device.unplug();
    let gone = rig.link(Link::Searching);
    assert_eq!(gone.reason, Some(Reason::Unplugged));
    device.with_console(|c| c.change(fader(127)));
    device.replug();
    let back = rig.connected();
    assert!(back.reason.is_none());
    let after = rig.until("the state read again", fader_level);
    assert_eq!(after, Value::Int(127), "the state is read again after the gap, not carried over");
    rig.stop();
}

#[test]
fn a_console_restart_of_a_few_seconds_is_survived() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.restart(Duration::from_millis(300));
    rig.link(Link::Searching);
    let info = rig.connected();
    assert!(info.console.is_some());
    rig.stop();
}

#[test]
fn a_frozen_console_is_reconnected_once_it_answers_again() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.stall(true);
    let info = rig.link(Link::Resyncing);
    assert_eq!(info.reason, Some(Reason::NoAnswer));
    device.stall(false);
    rig.connected();
    rig.stop();
}

#[test]
fn a_streak_of_garbage_forces_a_reconnection() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.garbage(20);
    let info = rig.link(Link::Resyncing);
    assert_eq!(info.reason, Some(Reason::DecodeErrors));
    rig.connected();
    rig.stop();
}

#[test]
fn a_computer_sleep_forces_a_full_resync() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.with_console(|c| c.change(fader(5)));
    rig.clock.suspend(Duration::from_secs(3600));
    let info = rig.link(Link::Resyncing);
    assert_eq!(info.reason, Some(Reason::Slept));
    rig.connected();
    rig.stop();
}

#[test]
fn switching_the_usb_mode_reconnects_with_the_new_mode() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.switch_mode(STANDARD);
    let info = rig.until("the console back in standard mode", |u| match u {
        Update::Connection(i)
            if i.link == Link::Connected && i.console.as_ref().is_some_and(|c| c.mode == "standard") =>
        {
            Some(i.clone())
        }
        _ => None,
    });
    assert!(rig.infos.iter().any(|i| i.reason == Some(Reason::ModeChanged)), "the mode change is explained");
    assert_eq!(info.console.expect("console").support, "supported");
    rig.stop();
}

#[test]
fn a_missing_udev_rule_is_explained_with_the_exact_remedy() {
    let (bus, device) = plugged();
    device.deny_access(true);
    let mut rig = Rig::start(bus);
    let info = rig.link(Link::NoAccess);
    let remedy = info.remedy.expect("remedy");
    assert_eq!(remedy.problem, Problem::NoAccess);
    assert!(remedy.commands().iter().any(|c| c.contains("udevadm")));
    assert!(remedy.commands().iter().any(|c| c.contains("/etc/udev/rules.d/")));
    device.deny_access(false);
    rig.connected();
    rig.stop();
}

#[test]
fn a_console_held_by_another_program_is_busy_then_connects_when_released() {
    let (bus, device) = plugged();
    bus.set_holders(&["rode-central"]);
    device.busy(true);
    let mut rig = Rig::start(bus);
    let info = rig.link(Link::Busy);
    let remedy = info.remedy.expect("remedy");
    assert_eq!(remedy.problem, Problem::Busy);
    assert!(remedy.steps[0].text.contains("rode-central"));
    device.busy(false);
    rig.connected();
    rig.stop();
}

#[test]
fn missing_freeze_protection_comes_with_the_command_to_run() {
    let (bus, _device) = plugged();
    bus.set_protection(Protection::Unprotected);
    let mut rig = Rig::start(bus.clone());
    let info = rig.link(Link::ProtectionNeeded);
    let remedy = info.remedy.expect("remedy");
    assert_eq!(remedy.problem, Problem::Unprotected);
    assert!(remedy.to_text().contains("usbhid.quirks=0x19f7:0x0094:0x00000400"));
    assert!(!remedy.temporary.is_empty());
    assert_eq!(_device.opens(), 0, "an unprotected console is never opened");
    bus.set_protection(Protection::KernelQuirk);
    rig.connected();
    rig.stop();
}

#[test]
fn several_consoles_ask_once_then_remember() {
    let bus = ScriptedBus::new();
    let _a = bus.plug(MULTITRACK, "A", "1-1");
    let b = bus.plug(STANDARD, "B", "1-2");
    let dir = tempfile::tempdir().expect("temp dir");
    let mut rig = Rig::start_in(bus.clone(), dir);
    let ask = rig.link(Link::ChoiceNeeded);
    assert_eq!(ask.choices.len(), 2);
    assert_eq!(rig.bus.scan().len(), 2);
    let wanted: ConsoleKey = ask.choices.iter().find(|c| c.mode == "standard").expect("standard one").key;
    rig.send(Command::ChooseConsole(wanted));
    let info = rig.connected();
    assert_eq!(info.console.expect("console").key, wanted);
    assert_eq!(b.opens(), 1);
    let dir = {
        let state = rig.state_dir();
        assert!(state.join("last-console").exists());
        let Rig { worker, dir, .. } = rig;
        if let Some(w) = worker {
            w.stop();
        }
        dir
    };
    let mut again = Rig::start_in(bus, dir);
    let info = again.connected();
    assert_eq!(info.console.expect("console").key, wanted, "no question the second time");
    assert!(!again.infos.iter().any(|i| i.link == Link::ChoiceNeeded));
    again.stop();
}

#[test]
fn commands_sent_during_a_gap_are_dropped_with_a_notice_not_applied_late() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.unplug();
    rig.link(Link::Searching);
    for strip in 0..3 {
        rig.send(Command::ToggleMute { strip });
    }
    rig.send(Command::SetLevel { strip: 0, level: 0.2 });
    rig.send(Command::StepBank(1));
    rig.send(Command::SaveShow { include_sensitive: false });
    let saved = rig.until("the refusal to save", |u| match u {
        Update::Saved(r) => Some(r.clone()),
        _ => None,
    });
    assert!(saved.is_err());
    device.replug();
    let info = rig.connected();
    assert_eq!(info.dropped_commands, 5);
    std::thread::sleep(Duration::from_millis(100));
    let applied = device.with_console(|c| c.received.len());
    assert_eq!(applied, Some(0), "nothing was replayed on the console");
    rig.stop();
}

#[test]
fn a_console_left_in_transfer_mode_is_taken_out_when_connecting() {
    let (bus, device) = plugged();
    device.with_console(|c| {
        let tree = c.tree.clone().expect("tree");
        c.change(opencaster_device::pads::transfer_mode_write(&tree, transfer::TRANSFER_ON).expect("write"));
    });
    let mut rig = Rig::start(bus);
    rig.connected();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mode = loop {
        let mode = device.with_console(|c| c.tree.as_ref().and_then(transfer::transfer_mode)).flatten();
        if mode == Some(transfer::TRANSFER_OFF) || Instant::now() > deadline {
            break mode;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(mode, Some(transfer::TRANSFER_OFF));
    rig.stop();
}

#[test]
fn a_marker_left_by_a_crashed_run_makes_the_next_connection_leave_transfer_mode() {
    let (bus, device) = plugged();
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::create_dir_all(dir.path().join("state")).expect("state dir");
    std::fs::write(dir.path().join("state/transfer-mode"), "1").expect("marker");
    let mut rig = Rig::start_in(bus, dir);
    rig.connected();
    let deadline = Instant::now() + Duration::from_secs(2);
    while rig.state_dir().join("transfer-mode").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!rig.state_dir().join("transfer-mode").exists());
    let asked = device.with_console(|c| c.received.len()).unwrap_or(0);
    assert!(asked >= 1, "the console was asked to leave transfer mode");
    rig.stop();
}

#[test]
fn entering_transfer_mode_leaves_a_marker_that_a_reconnection_clears() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    let marker = rig.state_dir().join("transfer-mode");
    rig.send(Command::Edit(Box::new(|tree| transfer::enter_read_writes(tree).unwrap_or_default())));
    let deadline = Instant::now() + Duration::from_secs(3);
    while !marker.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(marker.exists(), "the marker is written while the console is in transfer mode");
    device.unplug();
    rig.link(Link::Searching);
    device.replug();
    rig.connected();
    let deadline = Instant::now() + Duration::from_secs(3);
    while marker.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!marker.exists());
    let mode = device.with_console(|c| c.tree.as_ref().and_then(transfer::transfer_mode)).flatten();
    assert_eq!(mode, Some(transfer::TRANSFER_OFF));
    rig.stop();
}

#[test]
fn the_diagnostics_report_has_no_personal_data() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    device.unplug();
    rig.link(Link::Searching);
    device.replug();
    rig.connected();
    rig.send(Command::Diagnose);
    let report = rig.until("a report", |u| match u {
        Update::Diagnostics(text) => Some(text.clone()),
        _ => None,
    });
    assert!(report.contains("RØDECaster Pro II"));
    assert!(report.contains("multitrack"));
    assert!(report.contains("reconnects 1"));
    assert!(report.contains("unplugged"));
    assert!(!report.contains(SERIAL));
    for value in
        ["HOME", "USER", "LOGNAME"].iter().filter_map(|k| std::env::var(k).ok()).filter(|v| v.len() > 2)
    {
        assert!(!report.contains(&value), "personal value in the report");
    }
    rig.stop();
}

#[test]
fn the_report_is_available_without_a_console() {
    let mut rig = Rig::start(ScriptedBus::new());
    rig.link(Link::Searching);
    rig.send(Command::Diagnose);
    let report = rig.until("a report", |u| match u {
        Update::Diagnostics(text) => Some(text.clone()),
        _ => None,
    });
    assert!(report.contains("none connected"));
    rig.stop();
}

#[test]
fn an_unsupported_system_says_so_and_still_stops() {
    let platform = Platform {
        bus: Arc::new(NoBus),
        clock: Arc::new(ScriptedClock::new()),
        timings: timings(),
        storage: Arc::new(|_, _| Box::new(Udisks::new())),
        meters: false,
    };
    let dir = tempfile::tempdir().expect("temp dir");
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let worker =
        Worker::spawn_on(platform, dir.path().into(), dir.path().into(), dir.path().into(), move |u| {
            if let Ok(t) = tx.lock() {
                let _ = t.send(u);
            }
        });
    let first = rx.recv_timeout(LIMIT).expect("update");
    assert_eq!(first, Update::Link { link: Link::Unsupported, detail: String::new() });
    worker.stop();
}

#[test]
fn stopping_while_waiting_for_a_console_is_immediate() {
    let mut rig = Rig::start(ScriptedBus::new());
    rig.link(Link::Searching);
    rig.stop();
}
