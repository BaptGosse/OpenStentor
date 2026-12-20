//! Two consoles at the same time, through everything but the window: what is asked of one never
//! reaches the other.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use openstentor_app::connection::{ConnectionInfo, Platform, Timings};
use openstentor_app::consoles::{Bases, Registry};
use openstentor_app::fleet::{self, Fleet, Remote, SessionEvent, SessionId};
use openstentor_app::shows::{RestoreEvent, RestoreJob, ShowsEvent};
use openstentor_app::transfers::{AssignSound, BatchStatus, BatchUpdate, Stage};
use openstentor_app::worker::{Command, Link, Source, Update};
use openstentor_device::discovery::Bus;
use openstentor_device::pads::{self, PadType};
use openstentor_device::place::{Census, Place, Thing};
use openstentor_device::reconnect::{Backoff, Patience, SystemClock};
use openstentor_device::restore::execute::Pace;
use openstentor_device::restore::{Danger, Options};
use openstentor_device::safety::Protection;
use openstentor_device::transfer;
use openstentor_device::transport::scripted::{Device, ScriptedBus};
use openstentor_device::{SimulatedConsole, SimulatedDisks, SimulatedVolume};

const MULTITRACK: u16 = 0x0094;
const DUO: u16 = 0x0095;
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

/// Two real-looking consoles on one computer, each with a pad storage of its own.
struct Desk {
    bus: ScriptedBus,
    disks: SimulatedDisks,
    dir: tempfile::TempDir,
}

struct Rig {
    fleet: Option<Fleet>,
    events: Receiver<(SessionId, SessionEvent)>,
    desk: Desk,
}

impl Desk {
    fn new() -> Desk {
        Desk {
            bus: ScriptedBus::new(),
            disks: SimulatedDisks::default(),
            dir: tempfile::tempdir().expect("dir"),
        }
    }

    fn plug(&self, product: u16, serial: &str, port: &str) -> (Device, SimulatedVolume) {
        let console = if product == DUO { SimulatedConsole::duo() } else { SimulatedConsole::realistic() };
        let volume = SimulatedVolume::new(self.dir.path().join("disks").join(serial)).expect("volume");
        volume.seed_sounds(console.tree.as_ref().expect("tree")).expect("sounds");
        self.disks.add(Thing::at(Some(Place::new(port))), volume.clone());
        (self.bus.plug_with(product, serial, port, console.with_volume(volume.clone())), volume)
    }

    fn start(self) -> Rig {
        let disks = self.disks.clone();
        let platform = Platform {
            bus: Arc::new(self.bus.clone()),
            clock: Arc::new(SystemClock),
            timings: timings(),
            storage: Arc::new(move |owner, kind, _| Box::new(disks.storage(owner.clone(), kind))),
            census: Census::default(),
            meters: false,
        };
        let registry = Arc::new(Registry::open(Bases::below(self.dir.path())));
        let (tx, events) = mpsc::channel();
        let tx = Mutex::new(tx);
        let fleet = Fleet::start(platform, registry, move |id, event| {
            if let Ok(tx) = tx.lock() {
                let _ = tx.send((id, event));
            }
        });
        Rig { fleet: Some(fleet), events, desk: self }
    }
}

impl Rig {
    fn remotes(&self) -> Vec<Remote> {
        self.fleet.as_ref().map(Fleet::remotes).unwrap_or_default()
    }

    /// The session of the console plugged into `port`.
    fn at(&self, port: &str) -> Remote {
        let port = format!("usb {port}");
        self.remotes().into_iter().find(|r| r.seat().port() == port).expect("a session on that port")
    }

    fn until<R>(&self, what: &str, mut pick: impl FnMut(SessionId, &SessionEvent) -> Option<R>) -> R {
        let deadline = Instant::now() + LIMIT;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            if let Ok((id, event)) = self.events.recv_timeout(left)
                && let Some(found) = pick(id, &event)
            {
                return found;
            }
        }
        panic!("timed out waiting for: {what}");
    }

    fn link(&self, session: Option<SessionId>, link: Link) -> (SessionId, ConnectionInfo) {
        self.until(&format!("{link:?}"), |id, event| match event {
            SessionEvent::Update(Update::Connection(info))
                if info.link == link && session.is_none_or(|s| s == id) =>
            {
                Some((id, info.clone()))
            }
            _ => None,
        })
    }

    fn both_connected(&self) {
        let (first, _) = self.link(None, Link::Connected);
        let other = self.remotes().into_iter().map(|r| r.id()).find(|id| *id != first).expect("two");
        self.link(Some(other), Link::Connected);
    }

    fn batch(&self, session: SessionId) -> BatchStatus {
        self.until("the end of a copy", |id, event| match event {
            SessionEvent::Update(Update::Batch(BatchUpdate::Finished(report))) if id == session => {
                Some(report.status.clone())
            }
            _ => None,
        })
    }

    fn stop(mut self) {
        if let Some(fleet) = self.fleet.take() {
            fleet.stop();
        }
    }
}

fn writes(device: &Device) -> usize {
    device.with_console(|c| c.received.len()).unwrap_or(0)
}

fn sound(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, openstentor_device::simulator::demo_sound(7)).expect("sound");
    path
}

fn files(volume: &SimulatedVolume) -> Vec<String> {
    let files = transfer::list_volume_files(volume.root()).expect("files");
    files.into_iter().map(|f| f.console_path).collect()
}

fn free_pad(device: &Device) -> i32 {
    let tree = device.with_console(|c| c.tree.clone()).flatten().expect("tree");
    (0..48).find(|i| pads::find_pad(&tree, *i).is_none()).expect("a free pad")
}

#[test]
fn each_console_has_its_session_and_its_writes() {
    let desk = Desk::new();
    let ((a, _), (b, _)) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(DUO, "B", "8-1.2"));
    let rig = desk.start();
    rig.both_connected();
    assert_eq!(rig.remotes().len(), 2);
    assert_eq!(fleet::labels(&rig.remotes()).len(), 2);
    rig.at("8-1.1").send(Command::ToggleMute { strip: 0 });
    rig.until("the mute", |_, _| (writes(&a) == 1).then_some(()));
    assert_eq!(writes(&b), 0);
    rig.stop();
}

#[test]
fn each_console_has_its_own_protection() {
    let desk = Desk::new();
    let ((a, _), (b, _)) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(DUO, "B", "8-1.2"));
    b.set_protection(Protection::Unprotected);
    let rig = desk.start();
    let (mut safe, mut refused) = (None, None);
    rig.until("the state of both", |id, event| {
        if let SessionEvent::Update(Update::Connection(info)) = event {
            match info.link {
                Link::Connected => safe = Some((id, info.protection)),
                Link::ProtectionNeeded => refused = Some((id, info.remedy.clone())),
                _ => {}
            }
        }
        (safe.is_some() && refused.is_some()).then_some(())
    });
    assert_eq!(safe, Some((rig.at("8-1.1").id(), Some(Protection::KernelQuirk))));
    let (refused, remedy) = refused.expect("refused");
    assert_eq!(refused, rig.at("8-1.2").id());
    let advice = remedy.expect("remedy").to_text();
    for id in ["0x19f7:0x0094:", "0x19f7:0x0095:"] {
        assert!(advice.contains(id), "one parameter protects both consoles: {advice}");
    }
    assert_eq!((a.opens(), b.opens()), (1, 0), "a console that could freeze is never opened");
    rig.stop();
}

#[test]
fn the_guard_of_one_console_does_not_protect_the_other() {
    let desk = Desk::new();
    let ((a, _), (b, _)) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(DUO, "B", "8-1.2"));
    a.set_protection(Protection::Guarded);
    b.set_protection(Protection::GuardStopped);
    let node = desk.bus.scan().into_iter().find(|c| c.port == "8-1.2").expect("the Duo").node;
    let rig = desk.start();
    let (mut guarded, mut refused) = (false, None);
    rig.until("the state of both", |_, event| {
        if let SessionEvent::Update(Update::Connection(info)) = event {
            match info.link {
                Link::Connected => guarded = info.protection == Some(Protection::Guarded),
                Link::ProtectionNeeded => refused = Some((info.protection, info.remedy.clone())),
                _ => {}
            }
        }
        (guarded && refused.is_some()).then_some(())
    });
    let (protection, remedy) = refused.expect("refused");
    assert_eq!(protection, Some(Protection::GuardStopped));
    let unit = format!("openstentor-guard@{}.service", node.file_name().expect("name").to_string_lossy());
    let command = remedy.expect("remedy").commands()[0].to_string();
    assert!(command.ends_with(&unit), "the guard to start is the one of its own console: {command}");
    assert_eq!((a.opens(), b.opens()), (1, 0));
    rig.stop();
}

#[test]
fn consoles_of_the_same_model_get_different_names() {
    let desk = Desk::new();
    let _both = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(MULTITRACK, "B", "8-1.2"));
    let rig = desk.start();
    rig.both_connected();
    let labels = fleet::labels(&rig.remotes());
    assert_ne!(labels[0], labels[1]);
    assert!(labels.iter().all(|l| l.contains("usb 8-1.")));
    let (first, second) = (&rig.remotes()[0], &rig.remotes()[1]);
    let key = first.seat().key().expect("key");
    first.seat().registry().rename(key, "Studio").expect("rename");
    assert_eq!(fleet::labels(&rig.remotes())[0], "Studio");
    assert_ne!(first.seat().home().cache, second.seat().home().cache);
    assert_ne!(first.seat().home().vault, second.seat().home().vault);
    assert_eq!(first.seat().home().shows, second.seat().home().shows);
    rig.stop();
}

#[test]
fn a_sound_goes_to_the_console_it_was_sent_to_while_both_look_alike() {
    let desk = Desk::new();
    let ((a, disk_a), (_b, disk_b)) =
        (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(MULTITRACK, "B", "8-1.2"));
    let before = (files(&disk_a).len(), files(&disk_b));
    let rig = desk.start();
    rig.both_connected();
    let remote = rig.at("8-1.1");
    let source = sound(rig.desk.dir.path(), "jingle.wav");
    let request = AssignSound { pad_index: free_pad(&a), source, typed_name: String::new() };
    remote.send(Command::AssignSound(request));
    assert_eq!(rig.batch(remote.id()), BatchStatus::Done);
    assert_eq!(files(&disk_a).len(), before.0 + 1);
    assert_eq!(files(&disk_b), before.1, "nothing on the other one");
    rig.stop();
}

#[test]
fn unplugging_one_during_a_copy_to_the_other_changes_nothing_for_it() {
    let desk = Desk::new();
    let ((a, disk_a), (b, _)) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(DUO, "B", "8-1.2"));
    let before = files(&disk_a).len();
    let rig = desk.start();
    rig.both_connected();
    let (to_a, other) = (rig.at("8-1.1"), rig.at("8-1.2").id());
    let source = sound(rig.desk.dir.path(), "jingle.wav");
    let request = AssignSound { pad_index: free_pad(&a), source, typed_name: String::new() };
    to_a.send(Command::AssignSound(request));
    rig.until("the copy", |id, event| match event {
        SessionEvent::Update(Update::Batch(BatchUpdate::Stage { stage: Stage::Copying, .. })) => {
            (id == to_a.id()).then_some(())
        }
        _ => None,
    });
    b.unplug();
    assert_eq!(rig.batch(to_a.id()), BatchStatus::Done);
    assert_eq!(files(&disk_a).len(), before + 1);
    b.replug();
    rig.link(Some(other), Link::Connected);
    rig.stop();
}

#[test]
fn an_unplugged_console_never_gets_the_disk_of_the_other() {
    let desk = Desk::new();
    let ((a, _), (_b, disk_b)) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(MULTITRACK, "B", "8-1.2"));
    let before = files(&disk_b);
    let rig = desk.start();
    rig.both_connected();
    let to_a = rig.at("8-1.1");
    disk_b.set_exposed(true);
    a.unplug();
    rig.link(Some(to_a.id()), Link::Searching);
    let source = sound(rig.desk.dir.path(), "jingle.wav");
    to_a.send(Command::AssignSound(AssignSound { pad_index: 20, source, typed_name: String::new() }));
    let refused = rig.until("the refusal", |id, event| match event {
        SessionEvent::Update(Update::Transfer(t)) if id == to_a.id() => Some(t.stage),
        _ => None,
    });
    assert_eq!(refused, Stage::Failed);
    assert_eq!(files(&disk_b), before);
    rig.stop();
}

#[test]
fn a_restore_asked_of_one_never_writes_to_the_other() {
    let desk = Desk::new();
    let ((a, _), (b, _)) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(MULTITRACK, "B", "8-1.2"));
    let rig = desk.start();
    rig.both_connected();
    let (to_a, to_b) = (rig.at("8-1.1"), rig.at("8-1.2"));
    to_a.send(Command::SaveShow { include_sensitive: false });
    let show = rig.until("the show", |_, event| match event {
        SessionEvent::Update(Update::Saved(Ok(path))) => Some(path.clone()),
        _ => None,
    });
    to_a.send(Command::ToggleMute { strip: 1 });
    rig.until("the mute", |_, _| (writes(&a) == 1).then_some(()));
    let mut job = RestoreJob::new(show);
    job.options = Options::allowing(Danger::Louder);
    job.pace = Pace::INSTANT;
    to_a.send(Command::Restore(Box::new(job)));
    let outcome = rig.until("the end of the restore", |id, event| match event {
        SessionEvent::Update(Update::Shows(ShowsEvent::Restore(RestoreEvent::Finished(o)))) => {
            assert_eq!(id, to_a.id());
            Some(o.clone())
        }
        _ => None,
    });
    assert!(outcome.can_undo);
    assert!(writes(&a) > 1);
    assert_eq!(writes(&b), 0);
    to_b.send(Command::UndoRestore(Box::default()));
    let nothing = rig.until("the refusal to undo", |id, event| match event {
        SessionEvent::Update(Update::Shows(ShowsEvent::Restore(RestoreEvent::Finished(o)))) => {
            (id == to_b.id()).then(|| o.clone())
        }
        _ => None,
    });
    assert_eq!(nothing.problem.as_deref(), Some("There is no restore to undo."));
    assert_eq!(writes(&b), 0);
    rig.stop();
}

#[test]
fn a_console_back_on_another_port_or_in_another_usb_mode_keeps_its_session() {
    let desk = Desk::new();
    let ((a, _), _b) = (desk.plug(MULTITRACK, "A", "8-1.1"), desk.plug(DUO, "B", "8-1.2"));
    let rig = desk.start();
    rig.both_connected();
    let session = rig.at("8-1.1").id();
    a.unplug();
    rig.link(Some(session), Link::Searching);
    a.replug_at("3-2");
    let (_, info) = rig.link(Some(session), Link::Connected);
    assert_eq!(info.console.map(|c| c.port).as_deref(), Some("usb 3-2"));
    a.switch_mode(0x0037);
    let (_, info) = rig.link(Some(session), Link::Connected);
    assert_eq!(info.console.map(|c| c.mode), Some("standard"));
    assert_eq!(rig.remotes().len(), 2, "no new session");
    rig.stop();
}

#[test]
fn the_first_console_takes_the_vacant_seat_and_the_second_gets_its_own() {
    let rig = Desk::new().start();
    let (vacant, _) = rig.link(None, Link::Searching);
    assert!(rig.remotes()[0].seat().key().is_none());
    let _a = rig.desk.plug(MULTITRACK, "A", "8-1.1");
    assert_eq!(rig.link(None, Link::Connected).0, vacant);
    let _b = rig.desk.plug(DUO, "B", "8-1.2");
    let (second, _) = rig.link(None, Link::Connected);
    assert_ne!(second, vacant);
    rig.stop();
}

#[test]
fn two_simulated_consoles_live_side_by_side() {
    let dir = tempfile::tempdir().expect("dir");
    let registry = Arc::new(Registry::open(Bases::below(dir.path())));
    let (tx, events) = mpsc::channel();
    let tx = Mutex::new(tx);
    let fleet = Fleet::demo(&[Source::Demo, Source::DemoDuo], registry, move |id, event| {
        if let Ok(tx) = tx.lock() {
            let _ = tx.send((id, event));
        }
    });
    let remotes = fleet.remotes();
    assert_eq!(fleet::labels(&remotes), ["RØDECaster Pro II", "RØDECaster Duo"]);
    let mut strips = std::collections::HashMap::new();
    let deadline = Instant::now() + LIMIT;
    while strips.len() < 2 && Instant::now() < deadline {
        if let Ok((id, SessionEvent::Update(Update::State(state)))) = events.recv_timeout(LIMIT) {
            strips.insert(id, state.strips.iter().filter(|s| !s.is_virtual).count());
        }
    }
    assert_eq!(strips.get(&remotes[0].id()), Some(&6));
    assert_eq!(strips.get(&remotes[1].id()), Some(&4));
    let tree = SimulatedConsole::realistic().tree.expect("tree");
    let pad = pads::pads(&tree).into_iter().find(|p| p.kind == PadType::Sound).expect("sound");
    remotes[0].send(Command::FetchSound { pad_index: pad.index });
    let copied = |id: SessionId| {
        let deadline = Instant::now() + LIMIT;
        while Instant::now() < deadline {
            if let Ok((from, SessionEvent::Update(Update::Batch(BatchUpdate::Finished(report))))) =
                events.recv_timeout(LIMIT)
            {
                return (from == id, report.status);
            }
        }
        panic!("no copy");
    };
    assert_eq!(copied(remotes[0].id()), (true, BatchStatus::Done));
    fleet.stop();
}
