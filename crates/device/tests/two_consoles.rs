//! Two consoles with the same disks: same model, same label, same folders. The storage asked for
//! one is never the other's.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use openstentor_device::place::{Census, Doubt, Owner, Place, Thing};
use openstentor_device::transfer::{Error, Storage, VolumeKind};
use openstentor_device::transport::scripted::{Device, ScriptedBus};
use openstentor_device::{SimulatedConsole, SimulatedDisks, SimulatedVolume};

const PRO_II: u16 = 0x0094;
const SOON: Duration = Duration::from_millis(60);

struct One {
    device: Device,
    volume: SimulatedVolume,
    port: &'static str,
}

/// Two consoles on two ports of one dock, each with its pad storage.
struct Desk {
    bus: ScriptedBus,
    disks: SimulatedDisks,
    census: Census,
    a: One,
    b: One,
    _dir: tempfile::TempDir,
}

impl Desk {
    /// `places` is false for a system that does not say where things are plugged in.
    fn new(places: bool) -> Desk {
        let dir = tempfile::tempdir().expect("dir");
        let (bus, disks) = (ScriptedBus::new(), SimulatedDisks::default());
        let one = |name: &str, port: &'static str| {
            let volume = SimulatedVolume::new(dir.path().join(name)).expect("volume");
            let console = SimulatedConsole::realistic().with_volume(volume.clone());
            let device = bus.plug_with(PRO_II, name, port, console);
            if !places {
                device.set_place(None);
            }
            disks.add(Thing::at(places.then(|| Place::new(port))), volume.clone());
            One { device, volume, port }
        };
        let (a, b) = (one("a", "8-1.1"), one("b", "8-1.2"));
        Desk { bus, disks, census: Census::default(), a, b, _dir: dir }
    }

    fn owner(&self, console: &One) -> Owner {
        let console = console.device.console().expect("console");
        Owner::new(Arc::new(self.bus.clone()), self.census.clone(), console)
    }

    fn storage(&self, console: &One) -> impl Storage + use<> {
        self.disks.storage(self.owner(console), VolumeKind::PadStorage)
    }
}

fn root(storage: &mut impl Storage) -> Result<PathBuf, Error> {
    storage.attach(SOON, &|| false)?.root().map(Path::to_path_buf)
}

#[test]
fn each_console_gets_its_own_disk_while_both_lend_theirs() {
    let desk = Desk::new(true);
    desk.a.volume.set_exposed(true);
    desk.b.volume.set_exposed(true);
    assert_eq!(root(&mut desk.storage(&desk.a)).as_deref(), Ok(desk.a.volume.root()));
    assert_eq!(root(&mut desk.storage(&desk.b)).as_deref(), Ok(desk.b.volume.root()));
}

#[test]
fn the_disk_of_the_other_console_is_refused_even_alone() {
    let desk = Desk::new(true);
    desk.b.volume.set_exposed(true);
    let refused = Error::NotOwned { volume: VolumeKind::PadStorage, doubt: Doubt::OtherConsole };
    assert_eq!(root(&mut desk.storage(&desk.a)), Err(refused.clone()));
    assert!(refused.to_string().contains("belongs to another console"), "{refused}");
    assert!(!desk.b.volume.is_mounted(), "it was not even mounted");
}

#[test]
fn a_disk_of_unknown_place_is_refused_with_two_consoles_and_used_with_one() {
    let desk = Desk::new(false);
    desk.a.volume.set_exposed(true);
    let doubt = |doubt| Err(Error::NotOwned { volume: VolumeKind::PadStorage, doubt });
    assert_eq!(root(&mut desk.storage(&desk.a)), doubt(Doubt::Unknown));
    desk.b.device.unplug();
    assert_eq!(root(&mut desk.storage(&desk.a)), doubt(Doubt::Former), "the other one was there before");
    let fresh =
        Owner::new(Arc::new(desk.bus.clone()), Census::default(), desk.a.device.console().expect("console"));
    let mut storage = desk.disks.storage(fresh, VolumeKind::PadStorage);
    assert_eq!(root(&mut storage).as_deref(), Ok(desk.a.volume.root()));
}

#[test]
fn unplugging_one_stops_its_copy_and_not_the_other() {
    let desk = Desk::new(true);
    desk.a.volume.set_exposed(true);
    desk.b.volume.set_exposed(true);
    let mut storages = (desk.storage(&desk.a), desk.storage(&desk.b));
    let a = storages.0.attach(SOON, &|| false).expect("a");
    let b = storages.1.attach(SOON, &|| false).expect("b");
    assert!(a.root().is_ok() && b.root().is_ok());
    desk.a.device.unplug();
    let gone = Error::NotOwned { volume: VolumeKind::PadStorage, doubt: Doubt::Gone };
    assert_eq!(a.root().err(), Some(gone.clone()), "checked again before the next file");
    assert!(b.root().is_ok());
    assert_eq!(root(&mut desk.storage(&desk.a)), Err(gone), "and the disk of b is not taken instead");
}

#[test]
fn storage_that_appears_late_is_waited_for() {
    let desk = Desk::new(true);
    desk.b.volume.set_exposed(true);
    let mut storage = desk.storage(&desk.a);
    let waiting = std::thread::spawn(move || {
        storage.attach(Duration::from_secs(5), &|| false).map(|v| v.root().map(Path::to_path_buf))
    });
    std::thread::sleep(Duration::from_millis(80));
    desk.a.volume.set_exposed(true);
    let root = waiting.join().expect("thread").expect("attach").expect("root");
    assert_eq!(root, desk.a.volume.root());
}

#[test]
fn a_console_back_on_another_port_is_the_same_and_its_disk_follows() {
    let desk = Desk::new(true);
    let before = desk.owner(&desk.a);
    let key = before.console().key();
    desk.a.device.unplug();
    desk.a.device.replug_at("3-2");
    assert_eq!(desk.a.device.console().map(|c| c.key()), Some(key));
    let old_place = [Thing::at(Some(Place::new(desk.a.port)))];
    let new_place = [Thing::at(Some(Place::new("3-2")))];
    assert_eq!(before.own(&old_place), Err(Doubt::Unknown), "nothing hangs there any more");
    assert_eq!(before.own(&new_place), Ok(vec![0]));
}

#[test]
fn a_change_of_usb_mode_keeps_the_identity() {
    let bus = ScriptedBus::new();
    let device = bus.plug(PRO_II, "a", "8-1.1");
    let key = device.console().expect("console").key();
    device.switch_mode(0x0037);
    let after = device.console().expect("console");
    assert_eq!((after.key(), after.product_id), (key, 0x0037));
}
