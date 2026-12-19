//! The worker's connection loop against the scripted bus: every way a console can go away and
//! come back, checked through what the interface would be told.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use openstentor_app::connection::{ConnectionInfo, LentWhy, Platform, StorageLent, StorageMaker, Timings};
use openstentor_app::consoles::{Bases, Registry};
use openstentor_app::fleet::{Fleet, SessionEvent};
use openstentor_app::shows::{RestoreEvent, RestoreJob, ShowsEvent};
use openstentor_app::transfers::{BatchUpdate, CopyTree, copy_trees_from_sd_request};
use openstentor_app::worker::{Command, Link, Update};
use openstentor_device::discovery::NoBus;
use openstentor_device::place::Census;
use openstentor_device::reconnect::{Backoff, Patience, Reason};
use openstentor_device::remedy::Problem;
use openstentor_device::safety::Protection;
use openstentor_device::sdcard::{SdCard, Waits};
use openstentor_device::simulator::SimulatedReader;
use openstentor_device::transfer::{self, Storage};
use openstentor_device::transport::scripted::{Device, ScriptedBus, ScriptedClock};
use openstentor_device::{SimulatedConsole, SimulatedVolume};
use openstentor_protocol::{Change, Value};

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

/// The console's storage as this computer sees it: mounted or not, and possibly in use.
#[derive(Clone, Default)]
struct Volume {
    mounted: Arc<AtomicBool>,
    in_use: Arc<AtomicBool>,
}

impl Storage for Volume {
    fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<transfer::Volume, transfer::Error> {
        Err(transfer::Error::VolumeNotFound)
    }

    fn detach(&mut self) -> Result<(), transfer::Error> {
        Ok(())
    }

    fn release(&mut self) -> Result<(), transfer::Error> {
        if self.mounted.load(Ordering::SeqCst) && self.in_use.load(Ordering::SeqCst) {
            return Err(transfer::Error::Command("target is busy".into()));
        }
        self.mounted.store(false, Ordering::SeqCst);
        Ok(())
    }
}

struct Rig {
    worker: Option<Fleet>,
    updates: Receiver<Update>,
    clock: ScriptedClock,
    dir: tempfile::TempDir,
    infos: Vec<ConnectionInfo>,
}

impl Rig {
    fn start(bus: ScriptedBus) -> Rig {
        Rig::start_in(bus, tempfile::tempdir().expect("temp dir"))
    }

    fn start_in(bus: ScriptedBus, dir: tempfile::TempDir) -> Rig {
        Rig::start_with(bus, dir, Volume::default())
    }

    fn start_with(bus: ScriptedBus, dir: tempfile::TempDir, volume: Volume) -> Rig {
        Rig::start_on(bus, dir, Arc::new(move |_, _, _| Box::new(volume.clone())))
    }

    fn start_on(bus: ScriptedBus, dir: tempfile::TempDir, storage: StorageMaker) -> Rig {
        let clock = ScriptedClock::new();
        let platform = Platform {
            bus: Arc::new(bus.clone()),
            clock: Arc::new(clock.clone()),
            timings: timings(),
            storage,
            census: Census::default(),
            meters: false,
        };
        let (tx, updates) = mpsc::channel();
        let tx = Mutex::new(tx);
        let registry = Arc::new(Registry::open(Bases::below(dir.path())));
        let worker = Fleet::start(platform, registry, move |_, event| {
            if let SessionEvent::Update(u) = event
                && let Ok(t) = tx.lock()
            {
                let _ = t.send(u);
            }
        });
        Rig { worker: Some(worker), updates, clock, dir, infos: Vec::new() }
    }

    fn state_dir(&self) -> PathBuf {
        self.dir.path().join("state")
    }

    fn send(&self, command: Command) {
        if let Some(w) = &self.worker {
            assert!(w.remotes()[0].send(command));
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

    /// What the interface is asked about the storage of the console.
    fn lent(&mut self) -> Option<StorageLent> {
        self.until("a question about the storage", |u| match u {
            Update::StorageLent(lent) => Some(lent.clone()),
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
    Change::PropertyChanged { path: vec![0, 4], name: "faderLevel".into(), value: Value::Int(level) }
}

fn fader_level(update: &Update) -> Option<Value> {
    let Update::State(state) = update else { return None };
    state.tree.as_ref()?.at(&[0, 4])?.prop("faderLevel").cloned()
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
    if cfg!(target_os = "linux") {
        assert!(remedy.commands().iter().any(|c| c.contains("udevadm")));
        assert!(remedy.commands().iter().any(|c| c.contains("/etc/udev/rules.d/")));
    } else {
        assert!(remedy.commands().is_empty(), "no rule to install on this system");
    }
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
    assert!(remedy.to_text().contains("0x19f7:0x0094:0x00000400"));
    assert!(remedy.temporary.is_empty(), "nothing applies the parameter before a restart");
    assert_eq!(_device.opens(), 0, "an unprotected console is never opened");
    bus.set_protection(Protection::KernelQuirk);
    rig.connected();
    rig.stop();
}

#[test]
fn a_guard_that_is_not_listening_is_started_and_the_console_connects_by_itself() {
    let (bus, device) = plugged();
    bus.set_protection(Protection::GuardStopped);
    let mut rig = Rig::start(bus.clone());
    let info = rig.link(Link::ProtectionNeeded);
    assert_eq!(info.protection, Some(Protection::GuardStopped));
    let remedy = info.remedy.expect("remedy");
    assert!(remedy.commands()[0].starts_with("sudo systemctl start openstentor-guard@"));
    assert_eq!(device.opens(), 0, "never opened before the guard listens");
    bus.set_protection(Protection::Guarded);
    assert_eq!(rig.connected().protection, Some(Protection::Guarded));
    rig.stop();
}

#[test]
fn another_program_that_listens_is_not_a_protection() {
    let (bus, device) = plugged();
    bus.set_protection(Protection::SharedReader);
    let mut rig = Rig::start(bus.clone());
    rig.link(Link::ProtectionNeeded);
    assert_eq!(device.opens(), 0);
    rig.stop();
}

#[test]
fn the_console_is_not_let_go_while_its_guard_starts_again() {
    let (bus, _device) = plugged();
    bus.set_protection(Protection::Guarded);
    let mut rig = Rig::start(bus.clone());
    rig.connected();
    bus.set_protection(Protection::GuardStopped);
    let started = Instant::now();
    rig.stop();
    assert!(started.elapsed() >= timings().recheck, "it waited for the guard, and not for ever");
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

fn lend(device: &Device) {
    device.with_console(|c| {
        let tree = c.tree.clone().expect("tree");
        c.change(openstentor_device::pads::transfer_mode_write(&tree, transfer::TRANSFER_ON).expect("write"));
    });
}

fn mode(device: &Device) -> Option<i32> {
    device.with_console(|c| c.tree.as_ref().and_then(transfer::transfer_mode)).flatten()
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A folder with the marker a run of OpenStentor leaves when it stops during a transfer.
fn marked_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::create_dir_all(dir.path().join("state")).expect("state dir");
    std::fs::write(dir.path().join("state/transfer-mode"), "1").expect("marker");
    dir
}

#[test]
fn i8_a_transfer_mode_openstentor_did_not_start_is_left_alone_until_the_user_agrees() {
    let (bus, device) = plugged();
    lend(&device);
    let mut rig = Rig::start(bus);
    rig.connected();
    let question = rig.lent().expect("a question");
    assert_eq!(question.why, LentWhy::NotOurs);
    assert!(question.question().contains("pad sounds"));
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(mode(&device), Some(transfer::TRANSFER_ON));
    assert_eq!(device.with_console(|c| c.received.len()), Some(0), "nothing was written");

    rig.send(Command::TakeStorageBack { even_if_mounted: false });
    assert_eq!(rig.lent(), None);
    assert_eq!(mode(&device), Some(transfer::TRANSFER_OFF));
    rig.stop();
}

#[test]
fn i8_a_transfer_started_elsewhere_while_connected_is_not_taken_for_ours() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus.clone());
    rig.connected();
    lend(&device);
    assert_eq!(rig.lent().map(|l| l.why), Some(LentWhy::NotOurs));
    assert!(!rig.state_dir().join("transfer-mode").exists(), "the marker is only for our transfers");
    device.unplug();
    rig.link(Link::Searching);
    device.replug();
    rig.connected();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(mode(&device), Some(transfer::TRANSFER_ON), "also after a reconnection");
    rig.stop();
}

#[test]
fn i8_a_transfer_left_by_a_crash_is_unmounted_before_the_console_takes_its_storage_back() {
    let (bus, device) = plugged();
    lend(&device);
    let volume = Volume::default();
    volume.mounted.store(true, Ordering::SeqCst);
    let mut rig = Rig::start_with(bus, marked_dir(), volume.clone());
    rig.connected();
    assert!(!volume.mounted.load(Ordering::SeqCst));
    assert_eq!(mode(&device), Some(transfer::TRANSFER_OFF));
    assert!(!rig.state_dir().join("transfer-mode").exists());
    rig.stop();
}

#[test]
fn i8_storage_still_in_use_on_this_computer_is_not_taken_back() {
    let (bus, device) = plugged();
    lend(&device);
    let volume = Volume::default();
    volume.mounted.store(true, Ordering::SeqCst);
    volume.in_use.store(true, Ordering::SeqCst);
    let mut rig = Rig::start_with(bus, marked_dir(), volume.clone());
    rig.connected();
    assert!(matches!(rig.lent().map(|l| l.why), Some(LentWhy::StillMounted(_))));
    assert_eq!(mode(&device), Some(transfer::TRANSFER_ON));
    assert!(rig.state_dir().join("transfer-mode").exists(), "it is still ours to give back");
    volume.in_use.store(false, Ordering::SeqCst);
    rig.send(Command::TakeStorageBack { even_if_mounted: false });
    assert_eq!(rig.lent(), None);
    assert_eq!(mode(&device), Some(transfer::TRANSFER_OFF));
    rig.stop();
}

/// A console with a card, found in this transfer mode, on a computer whose desktop mounts the card
/// by itself after `looks` looks at the disks.
fn with_card(
    folder: &tempfile::TempDir,
    mode: i32,
    looks: usize,
) -> (ScriptedBus, Device, SimulatedVolume, SimulatedReader) {
    let card = SimulatedVolume::card(folder.path()).expect("card");
    let console = SimulatedConsole::realistic().with_card(card.clone()).lending(mode);
    let bus = ScriptedBus::new();
    let device = bus.plug_with(MULTITRACK, SERIAL, "1-1", console);
    let reader = SimulatedReader::new(card.clone()).automount_after(looks);
    (bus, device, card, reader)
}

fn card_storage(reader: &SimulatedReader) -> StorageMaker {
    let reader = reader.clone();
    Arc::new(move |owner, _, _| Box::new(SdCard::on(reader.clone(), Waits::NONE, owner.clone())))
}

#[test]
fn bl1_a_card_mounted_when_the_application_was_killed_is_unmounted_before_it_is_given_back() {
    let folder = tempfile::tempdir().expect("temp dir");
    let (bus, device, card, reader) = with_card(&folder, transfer::TRANSFER_SD, 0);
    let mut rig = Rig::start_on(bus, marked_dir(), card_storage(&reader));
    rig.connected();
    assert_eq!(mode(&device), Some(transfer::TRANSFER_OFF));
    assert_eq!((card.ejected_while_mounted(), reader.unmounts()), (0, 1));
    assert!(!rig.state_dir().join("transfer-mode").exists());
    rig.stop();
}

#[test]
fn bl1_a_card_in_use_is_not_withdrawn_and_the_user_is_asked() {
    let folder = tempfile::tempdir().expect("temp dir");
    let (bus, device, card, reader) = with_card(&folder, transfer::TRANSFER_SD, 0);
    reader.set_busy(true);
    let mut rig = Rig::start_on(bus, marked_dir(), card_storage(&reader));
    rig.connected();
    let question = rig.lent().expect("a question");
    assert!(matches!(&question.why, LentWhy::StillMounted(why) if why.contains("busy")));
    assert!(question.question().contains("SD card"));
    assert_eq!(mode(&device), Some(transfer::TRANSFER_SD));
    assert!(card.is_mounted() && rig.state_dir().join("transfer-mode").exists());
    reader.set_busy(false);
    rig.send(Command::TakeStorageBack { even_if_mounted: false });
    assert_eq!(rig.lent(), None);
    assert_eq!(mode(&device), Some(transfer::TRANSFER_OFF));
    assert_eq!(card.ejected_while_mounted(), 0);
    rig.stop();
}

#[test]
fn bl1_a_copy_cancelled_while_the_desktop_mounts_the_card_never_withdraws_it_mounted() {
    for looks in 0..4 {
        let folder = tempfile::tempdir().expect("temp dir");
        let (bus, device, card, reader) = with_card(&folder, transfer::TRANSFER_OFF, looks);
        let mut rig = Rig::start_on(bus, tempfile::tempdir().expect("temp dir"), card_storage(&reader));
        rig.connected();
        let out = rig.dir.path().join("out");
        let trees = vec![CopyTree { source: "RODECaster/none".into(), destination: out, resume: true }];
        rig.send(Command::Batch(copy_trees_from_sd_request(1, trees)));
        rig.send(Command::CancelTransfer);
        rig.until("the end of the copy", |u| {
            matches!(u, Update::Batch(BatchUpdate::Finished(report)) if report.id == 1).then_some(())
        });
        assert_eq!(mode(&device), Some(transfer::TRANSFER_OFF), "looks {looks}");
        assert_eq!(card.ejected_while_mounted(), 0, "looks {looks}");
        assert!(!card.is_mounted(), "looks {looks}");
        rig.stop();
    }
}

#[test]
fn a_marker_without_transfer_mode_is_cleared_without_writing_anything() {
    let (bus, device) = plugged();
    let mut rig = Rig::start_in(bus, marked_dir());
    rig.connected();
    let marker = rig.state_dir().join("transfer-mode");
    wait_for("the marker to go away", || !marker.exists());
    assert_eq!(device.with_console(|c| c.received.len()), Some(0));
    rig.stop();
}

/// A show that differs from the realistic console by a switch and by the screen.
fn saved_show(rig: &Rig) -> PathBuf {
    let mut tree = openstentor_device::SimulatedConsole::realistic().tree.expect("tree");
    let channel = tree.children_named("CHANNEL").next().map(|(i, _)| i).expect("channel");
    tree.children[channel].set("eqOn", Value::Bool(false));
    let (gui, _) = tree.find("GUI").expect("gui");
    tree.at_mut(&gui).expect("gui").set("screenBrightness", Value::Int(90));
    let path = rig.dir.path().join("show.json");
    let show =
        openstentor_device::Show::from_tree(&tree, "Sim", None, openstentor_device::ExportOptions::default());
    show.save(&path).expect("save");
    path
}

fn finished(update: &Update) -> Option<openstentor_app::shows::RestoreOutcome> {
    match update {
        Update::Shows(ShowsEvent::Restore(RestoreEvent::Finished(outcome))) => Some((**outcome).clone()),
        _ => None,
    }
}

fn paused(update: &Update) -> Option<()> {
    use openstentor_device::restore::execute::Progress;
    matches!(update, Update::Shows(ShowsEvent::Restore(RestoreEvent::Progress(Progress::Paused))))
        .then_some(())
}

#[test]
fn i7_a_sleep_during_a_restore_makes_the_application_connect_again() {
    let (bus, _device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    let mut job = RestoreJob::new(saved_show(&rig));
    job.pace = openstentor_device::restore::execute::Pace::INSTANT;
    job.controls.pause();
    let controls = job.controls.clone();
    rig.send(Command::Restore(Box::new(job)));
    rig.until("the pause", paused);
    rig.clock.suspend(Duration::from_secs(3600));
    let outcome = rig.until("the end of the restore", finished);
    assert!(outcome.problem.is_some() && !outcome.checked, "{outcome:?}");
    let info = rig.link(Link::Resyncing);
    assert_eq!(info.reason, Some(Reason::Slept));
    rig.connected();
    controls.cancel();
    rig.stop();
}

#[test]
fn bl2_a_write_the_guard_refuses_does_not_end_the_connection() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    rig.send(Command::Edit(Box::new(|tree| {
        let (path, _) = tree.find("OUTPUT").expect("output");
        vec![Change::PropertyChanged { path, name: "outputMonFixed".into(), value: Value::Bool(true) }]
    })));
    rig.send(Command::ToggleMute { strip: 2 });
    wait_for("the mute", || device.with_console(|c| c.received.len()) == Some(1));
    assert_eq!(device.opens(), 1, "the console was not connected again");
    rig.stop();
}

#[test]
fn i11_quitting_during_a_paused_restore_is_immediate_and_leaves_an_undo() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    let job = RestoreJob::new(saved_show(&rig));
    let controls = job.controls.clone();
    rig.send(Command::Restore(Box::new(job)));
    rig.until("the first write", |u| {
        use openstentor_device::restore::execute::Progress;
        let written =
            matches!(u, Update::Shows(ShowsEvent::Restore(RestoreEvent::Progress(Progress::Written { .. }))));
        written.then(|| controls.pause())
    });
    rig.until("the pause", paused);
    let shows = rig.dir.path().join("shows");
    let Rig { worker, dir, .. } = rig;
    let started = Instant::now();
    worker.expect("worker").stop();
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(device.with_console(|c| c.received.len()) >= Some(1));
    let log =
        openstentor_app::backups::read_log(&openstentor_app::backups::Vault::below(&shows)).expect("an undo");
    assert!(!log.complete && !log.touched.is_empty());
    drop(dir);
}

#[test]
fn i11_a_mute_is_sent_during_a_restore_and_other_changes_are_refused() {
    let (bus, device) = plugged();
    let mut rig = Rig::start(bus);
    rig.connected();
    let mut job = RestoreJob::new(saved_show(&rig));
    job.pace = openstentor_device::restore::execute::Pace::INSTANT;
    job.controls.pause();
    let controls = job.controls.clone();
    rig.send(Command::Restore(Box::new(job)));
    rig.until("the pause", paused);
    rig.send(Command::ToggleMute { strip: 2 });
    rig.send(Command::StepBank(1));
    wait_for("the mute", || device.with_console(|c| c.received.len()) == Some(1));
    controls.resume();
    let outcome = rig.until("the end of the restore", finished);
    assert!(outcome.verified, "{outcome:?}");
    let ignored = rig.until("the refused change", |u| match u {
        Update::Shows(ShowsEvent::Ignored(n)) => Some(*n),
        _ => None,
    });
    assert_eq!(ignored, 1);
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
        storage: Arc::new(|_, _, _| Box::new(Volume::default())),
        census: Census::default(),
        meters: false,
    };
    let dir = tempfile::tempdir().expect("temp dir");
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let registry = Arc::new(Registry::open(Bases::below(dir.path())));
    let worker = Fleet::start(platform, registry, move |_, event| {
        if let (SessionEvent::Update(u), Ok(t)) = (event, tx.lock()) {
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
