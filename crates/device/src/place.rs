//! Where things are plugged in, and which console a disk or a sound card belongs to.
//!
//! Two consoles show the same disks: same vendor, same model, same label, same folders. Only the
//! place tells them apart. On a Pro II (firmware 1.7.7, USB id `0x0094`) the control interface, the
//! sound card, the MIDI port and the disk of the pad storage are interfaces of one USB device. The
//! SD card shows through a card reader of its own, whose place was never observed.
//!
//! Linux gives the whole path of a device in `sysfs`. Windows gives everything that belongs to one
//! physical device the same *container*, and macOS numbers each place of the USB bus: there, only
//! [`Proof::SameDevice`] can be established.
//!
//! A [`Place`] is never guessed: what the system does not tell stays unknown, and an unknown disk
//! is refused as soon as two consoles are connected.

use openstentor_i18n::tr;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use crate::discovery::{Bus, Console, ConsoleKey};

/// Containers of Windows that say nothing: none, and the computer itself.
const SHARED_CONTAINERS: [&str; 2] =
    ["00000000-0000-0000-0000-000000000000", "00000000-0000-0000-ffff-ffffffffffff"];

/// Where a USB device is plugged in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    device: String,
    connector: String,
    hub: Option<Hub>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Hub {
    connector: String,
    /// Connectors of everything plugged into it.
    used: Vec<String>,
}

impl Place {
    /// A device on a port of its own.
    pub fn new(device: impl Into<String>) -> Place {
        let device = device.into();
        Place { connector: device.clone(), device, hub: None }
    }

    /// The physical connector, which the USB 2 and USB 3 halves of one port share.
    pub fn with_connector(mut self, connector: impl Into<String>) -> Place {
        self.connector = connector.into();
        self
    }

    /// The hub the device hangs on and the connectors used on it.
    pub fn with_hub(mut self, hub: impl Into<String>, used: &[&str]) -> Place {
        let used = used.iter().map(|c| (*c).to_string()).collect();
        self.hub = Some(Hub { connector: hub.into(), used });
        self
    }

    /// The physical device that Windows calls `container`. `None` for what is not a device of its
    /// own: an empty identifier, or the one every built-in part of the computer shares.
    pub fn in_container(container: &str) -> Option<Place> {
        let id = container.trim().trim_matches(['{', '}']).to_ascii_lowercase();
        let groups: Vec<usize> = id.split('-').map(str::len).collect();
        let valid = groups == [8, 4, 4, 4, 12] && id.chars().all(|c| c == '-' || c.is_ascii_hexdigit());
        (valid && !SHARED_CONTAINERS.contains(&id.as_str())).then(|| Place::new(id))
    }

    /// The place that macOS numbers `location`: the bus in the first byte, then one port for each
    /// hexadecimal digit. Named like on Linux, `20-1.1` for `0x14110000`.
    pub fn at_location(location: u32) -> Option<Place> {
        let ports: Vec<String> = (0..6)
            .rev()
            .map(|i| (location >> (4 * i)) & 0xf)
            .take_while(|p| *p != 0)
            .map(|p| p.to_string())
            .collect();
        (!ports.is_empty()).then(|| Place::new(format!("{}-{}", location >> 24, ports.join("."))))
    }

    /// Name the system gives the USB device, such as `8-1.1`.
    pub fn device(&self) -> &str {
        &self.device
    }

    /// The USB device that holds `path`, a file or link below `sysfs` such as `class/block/sda1`.
    pub fn in_sysfs(sysfs: &Path, path: impl AsRef<Path>) -> Option<Place> {
        let real = fs::canonicalize(sysfs.join(path)).ok()?;
        let device = real.ancestors().find(|p| is_usb_device(p))?;
        Some(Place {
            device: file_name(device)?,
            connector: connector_of(device)?,
            hub: device.parent().filter(|p| is_usb_device(p)).and_then(hub_at),
        })
    }

    /// The block device called `name`, such as `sda1`.
    pub fn of_block(sysfs: &Path, name: &str) -> Option<Place> {
        if name.is_empty() || name.contains('/') {
            return None;
        }
        Place::in_sysfs(sysfs, Path::new("class/block").join(name))
    }
}

fn file_name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_string_lossy().into_owned())
}

fn is_usb_device(path: &Path) -> bool {
    path.join("idVendor").is_file()
}

/// The port a USB device hangs on. Both halves of a USB 3 port get the name of the first one; a
/// kernel that does not describe ports leaves the name of the device.
fn connector_of(device: &Path) -> Option<String> {
    let name = file_name(device)?;
    let Ok(port) = fs::canonicalize(device.join("port")) else { return Some(name) };
    let own = file_name(&port)?;
    let peer = fs::canonicalize(port.join("peer")).ok().and_then(|p| file_name(&p));
    Some(peer.filter(|p| *p < own).unwrap_or(own))
}

/// A hub that is not one of the computer's own, with both of its halves.
fn hub_at(hub: &Path) -> Option<Hub> {
    if file_name(hub)?.starts_with("usb") {
        return None;
    }
    let other_half = fs::canonicalize(hub.join("port").join("peer").join("device")).ok();
    let mut used: Vec<String> = [Some(hub.to_path_buf()), other_half]
        .into_iter()
        .flatten()
        .filter_map(|half| fs::read_dir(half).ok())
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.file_name().is_some_and(|n| n != "port") && is_usb_device(path))
        .filter_map(|path| connector_of(&path))
        .collect();
    used.sort();
    used.dedup();
    Some(Hub { connector: connector_of(hub)?, used })
}

/// Something found on this computer that may belong to a console.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Thing {
    pub place: Option<Place>,
    /// It was not there when the console was asked for it.
    pub appeared: bool,
}

impl Thing {
    /// Something whose arrival nobody watched.
    pub fn at(place: Option<Place>) -> Thing {
        Thing { place, appeared: false }
    }
}

/// How it is known that something belongs to a console, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Proof {
    /// It is an interface of the console's own USB device.
    SameDevice,
    /// It is on the same connector, through its USB 2 or USB 3 half.
    SamePort,
    /// It is on a hub that holds only the console and itself.
    SameHub,
    /// It appeared after the only console connected was asked for it.
    Appeared,
    /// Nothing ties it to the console, and no other console was seen since the start.
    OnlyConsole,
}

impl Proof {
    /// Whether the place itself proves it.
    pub fn by_place(self) -> bool {
        matches!(self, Proof::SameDevice | Proof::SamePort | Proof::SameHub)
    }
}

/// Why something cannot be given to a console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// It belongs to another console.
    OtherConsole,
    /// Several consoles are connected and nothing tells whose it is.
    Unknown,
    /// Another console was connected before: what was already there may come from it.
    Former,
    /// The console is no longer connected: nothing here is its own.
    Gone,
    /// Several consoles are connected, and telling their disks apart was never tried on this system.
    Untried,
}

impl Doubt {
    pub fn text(self) -> String {
        match self {
            Doubt::OtherConsole => tr!("it belongs to another console"),
            Doubt::Unknown => tr!("several consoles are connected and nothing tells which one it belongs to"),
            Doubt::Former => tr!("another console was connected before and it may come from that one"),
            Doubt::Gone => tr!("the console is no longer connected"),
            Doubt::Untried => {
                tr!(
                    "several consoles are connected, and telling their disks apart was never tried on this system"
                )
            }
        }
    }
}

impl fmt::Display for Doubt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}

/// How `thing` is tied to `console`. A hub proves it only when no other of `consoles` is on it.
fn attachment(console: &Place, thing: &Place, consoles: &[&Place]) -> Option<Proof> {
    if console.device == thing.device {
        return Some(Proof::SameDevice);
    }
    if console.connector == thing.connector {
        return Some(Proof::SamePort);
    }
    let (ours, theirs) = (console.hub.as_ref()?, thing.hub.as_ref()?);
    let alone = ours.used.iter().all(|c| *c == console.connector || *c == thing.connector);
    let shared = consoles.iter().any(|o| o.device != console.device && ours.used.contains(&o.connector));
    (ours.connector == theirs.connector && alone && !shared).then_some(Proof::SameHub)
}

/// Whether `thing` belongs to the console at `owner`. `others` are the places of every other
/// console connected at the same moment, and `met_another` says that one was connected at some
/// point since the application started.
pub fn prove(
    owner: Option<&Place>,
    thing: &Thing,
    others: &[Option<Place>],
    met_another: bool,
) -> Result<Proof, Doubt> {
    let consoles: Vec<&Place> = owner.into_iter().chain(others.iter().flatten()).collect();
    let on = |console: Option<&Place>| {
        console.zip(thing.place.as_ref()).and_then(|(c, t)| attachment(c, t, &consoles))
    };
    let elsewhere = others.iter().any(|o| on(o.as_ref()).is_some());
    match on(owner) {
        Some(_) if elsewhere => Err(Doubt::Unknown),
        Some(proof) => Ok(proof),
        None if elsewhere => Err(Doubt::OtherConsole),
        None if !others.is_empty() => Err(Doubt::Unknown),
        None if thing.appeared => Ok(Proof::Appeared),
        None if met_another => Err(Doubt::Former),
        None => Ok(Proof::OnlyConsole),
    }
}

/// Every console met since the application started. Clones share the same memory.
#[derive(Clone, Debug, Default)]
pub struct Census {
    met: Arc<Mutex<HashMap<ConsoleKey, u16>>>,
}

impl Census {
    /// Remembers the consoles of a scan; true when a console other than `key` was ever met.
    fn met_another(&self, found: &[Console], key: ConsoleKey) -> bool {
        self.note(found);
        self.met.lock().unwrap_or_else(PoisonError::into_inner).keys().any(|k| *k != key)
    }

    /// Remembers the consoles of a scan.
    pub fn note(&self, found: &[Console]) {
        let seen = found.iter().map(|c| (c.key(), c.product_id));
        self.met.lock().unwrap_or_else(PoisonError::into_inner).extend(seen);
    }

    /// The last USB id of each of them, sorted and without repeats.
    pub fn product_ids(&self) -> Vec<u16> {
        let met = self.met.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ids: Vec<u16> = met.values().copied().collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

/// A console as the owner of disks and sound cards. Storage can only be made from one.
#[derive(Clone)]
pub struct Owner {
    bus: Arc<dyn Bus>,
    census: Census,
    console: Console,
}

impl fmt::Debug for Owner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Owner").field("console", &self.console).finish_non_exhaustive()
    }
}

impl Owner {
    /// `census` is shared by every owner of the application.
    pub fn new(bus: Arc<dyn Bus>, census: Census, console: Console) -> Owner {
        Owner { bus, census, console }
    }

    pub fn console(&self) -> &Console {
        &self.console
    }

    /// True when another console was connected at some point since the application started.
    pub fn met_another(&self) -> bool {
        self.census.met_another(&self.bus.scan(), self.console.key())
    }

    /// True while another console is connected as well.
    pub fn is_accompanied(&self) -> bool {
        self.bus.scan().iter().any(|c| c.key() != self.console.key())
    }

    /// Looks at the consoles connected now and says which of `things` belong to this one.
    pub fn claims(&self, things: &[Thing]) -> Vec<Result<Proof, Doubt>> {
        let key = self.console.key();
        let found = self.bus.scan();
        let met_another = self.census.met_another(&found, key);
        let Some(me) = found.iter().find(|c| c.key() == key) else {
            return things.iter().map(|_| Err(Doubt::Gone)).collect();
        };
        let others: Vec<Option<Place>> =
            found.iter().filter(|c| c.key() != key).map(|c| c.place.clone()).collect();
        things.iter().map(|thing| prove(me.place.as_ref(), thing, &others, met_another)).collect()
    }

    pub fn claim(&self, thing: &Thing) -> Result<Proof, Doubt> {
        self.claims(std::slice::from_ref(thing)).pop().unwrap_or(Err(Doubt::Unknown))
    }

    /// Indexes of the `things` that belong to this console: those their place proves or, when there
    /// are none, those that can only be its own. `Err` when some are there and none is its own.
    pub fn own(&self, things: &[Thing]) -> Result<Vec<usize>, Doubt> {
        let claims = self.claims(things);
        let with = |wanted: fn(Proof) -> bool| -> Vec<usize> {
            claims.iter().enumerate().filter(|(_, c)| c.is_ok_and(wanted)).map(|(i, _)| i).collect()
        };
        let proven = with(Proof::by_place);
        let own = if proven.is_empty() { with(|_| true) } else { proven };
        if !own.is_empty() {
            return Ok(own);
        }
        let doubts: Vec<Doubt> = claims.into_iter().filter_map(Result::err).collect();
        match doubts.iter().find(|d| **d != Doubt::OtherConsole).or(doubts.first()) {
            Some(doubt) => Err(*doubt),
            None => Ok(own),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::scripted::ScriptedBus;

    fn at(place: &Place) -> Thing {
        Thing::at(Some(place.clone()))
    }

    #[test]
    fn the_device_the_port_and_the_hub_prove_it() {
        let console = Place::new("8-1.1").with_connector("8-1-port1");
        assert_eq!(prove(Some(&console), &at(&console), &[], true), Ok(Proof::SameDevice));
        let reader = Place::new("9-1.1").with_connector("8-1-port1");
        assert_eq!(prove(Some(&console), &at(&reader), &[], true), Ok(Proof::SamePort));
        let used = ["hub-1", "hub-2"];
        let console = Place::new("3-1.1").with_connector("hub-1").with_hub("3-0-port1", &used);
        let reader = Place::new("3-1.2").with_connector("hub-2").with_hub("3-0-port1", &used);
        assert_eq!(prove(Some(&console), &at(&reader), &[], true), Ok(Proof::SameHub));
    }

    #[test]
    fn a_hub_with_anything_else_on_it_proves_nothing() {
        let used = ["hub-1", "hub-2", "hub-4"];
        let console = Place::new("3-1.1").with_connector("hub-1").with_hub("3-0-port1", &used);
        let reader = Place::new("3-1.2").with_connector("hub-2").with_hub("3-0-port1", &used);
        let other = Some(Place::new("5-1"));
        assert_eq!(prove(Some(&console), &at(&reader), &[], false), Ok(Proof::OnlyConsole));
        assert_eq!(prove(Some(&console), &at(&reader), &[other], true), Err(Doubt::Unknown));
    }

    #[test]
    fn with_two_consoles_the_disk_of_the_other_is_never_given() {
        let (a, b) = (Place::new("8-1.1"), Place::new("8-1.2"));
        let others = [Some(b.clone())];
        assert_eq!(prove(Some(&a), &at(&a), &others, true), Ok(Proof::SameDevice));
        assert_eq!(prove(Some(&a), &at(&b), &others, true), Err(Doubt::OtherConsole));
        assert_eq!(prove(Some(&a), &Thing::default(), &others, true), Err(Doubt::Unknown));
        assert_eq!(prove(None, &at(&a), &others, true), Err(Doubt::Unknown));
        let late = Thing { place: None, appeared: true };
        assert_eq!(prove(None, &late, &[None], true), Err(Doubt::Unknown), "the moment is not enough");
    }

    #[test]
    fn a_single_console_keeps_what_it_had_until_another_is_met() {
        assert_eq!(prove(None, &Thing::default(), &[], false), Ok(Proof::OnlyConsole));
        let (console, reader) = (Place::new("8-1.1"), Place::new("3-2"));
        assert_eq!(prove(Some(&console), &at(&reader), &[], false), Ok(Proof::OnlyConsole));
        assert_eq!(prove(Some(&console), &at(&reader), &[], true), Err(Doubt::Former));
        let late = Thing { appeared: true, ..at(&reader) };
        assert_eq!(prove(Some(&console), &late, &[], true), Ok(Proof::Appeared));
    }

    #[test]
    fn an_unplugged_console_owns_nothing_and_leaves_nothing() {
        let bus = ScriptedBus::new();
        let a = bus.plug(0x0094, "A", "8-1.1");
        let b = bus.plug(0x0094, "B", "8-1.2");
        let census = Census::default();
        let owner = |d: &crate::transport::scripted::Device| {
            Owner::new(Arc::new(bus.clone()), census.clone(), d.console().expect("console"))
        };
        let disks = [at(&Place::new("8-1.1")), at(&Place::new("8-1.2"))];
        assert_eq!(owner(&a).own(&disks), Ok(vec![0]));
        assert_eq!(owner(&a).own(&disks[1..]), Err(Doubt::OtherConsole));
        assert_eq!(owner(&a).own(&[]), Ok(vec![]));
        a.unplug();
        assert_eq!(owner(&a).own(&disks), Err(Doubt::Gone));
        assert_eq!(owner(&b).own(&disks[..1]), Err(Doubt::Former), "a late disk of the one that left");
        assert_eq!(owner(&b).own(&disks), Ok(vec![1]));
    }

    #[test]
    fn a_container_of_windows_is_a_place_unless_everything_shares_it() {
        let console = Place::in_container("{5C33F1B8-9F2E-5C5B-A1D0-2F6B5C0D1E2F}").expect("container");
        assert_eq!(Place::in_container("5c33f1b8-9f2e-5c5b-a1d0-2f6b5c0d1e2f"), Some(console.clone()));
        assert_eq!(prove(Some(&console), &at(&console), &[], true), Ok(Proof::SameDevice));
        for nothing in
            ["", "{00000000-0000-0000-ffff-ffffffffffff}", "00000000-0000-0000-0000-000000000000", "5c33f1b8"]
        {
            assert_eq!(Place::in_container(nothing), None, "{nothing}");
        }
    }

    #[test]
    fn a_location_of_macos_is_a_place() {
        let port = |location| Place::at_location(location).map(|p| p.device().to_string());
        assert_eq!(port(0x1411_0000).as_deref(), Some("20-1.1"));
        assert_eq!(port(0x0020_0000).as_deref(), Some("0-2"));
        assert_eq!(port(0x14a0_0000).as_deref(), Some("20-10"));
        assert_eq!(port(0x1400_0000), None, "a bus is not a port");
        assert_eq!(port(0), None);
    }

    #[cfg(unix)]
    mod sysfs {
        use super::*;
        use std::os::unix::fs::symlink;
        use std::path::PathBuf;

        /// A hub on port 1 of the computer with both halves, as a USB 3 dock shows itself.
        struct Tree {
            dir: tempfile::TempDir,
        }

        fn hub_port(bus: u8, port: u8) -> String {
            format!("usb{bus}/{bus}-1/{bus}-1:1.0/{bus}-1-port{port}")
        }

        fn root_port(bus: u8) -> String {
            format!("usb{bus}/{bus}-0:1.0/usb{bus}-port1")
        }

        impl Tree {
            fn new() -> Tree {
                let tree = Tree { dir: tempfile::tempdir().expect("dir") };
                for bus in [8, 9] {
                    for port in 1..=2 {
                        fs::create_dir_all(tree.path(&hub_port(bus, port))).expect("port");
                    }
                    fs::create_dir_all(tree.path(&root_port(bus))).expect("port");
                    tree.usb(&format!("usb{bus}"), None);
                    tree.usb(&format!("usb{bus}/{bus}-1"), Some(&root_port(bus)));
                }
                for (bus, peer) in [(8, 9), (9, 8)] {
                    for port in 1..=2 {
                        tree.link(&hub_port(peer, port), &format!("{}/peer", hub_port(bus, port)));
                    }
                    tree.link(&root_port(peer), &format!("{}/peer", root_port(bus)));
                    tree.link(&format!("usb{bus}/{bus}-1"), &format!("{}/device", root_port(bus)));
                }
                tree
            }

            fn path(&self, inside: &str) -> PathBuf {
                self.dir.path().join("devices").join(inside)
            }

            fn link(&self, target: &str, at: &str) {
                symlink(self.path(target), self.path(at)).expect("link");
            }

            fn usb(&self, inside: &str, port: Option<&str>) {
                fs::create_dir_all(self.path(inside)).expect("device");
                fs::write(self.path(inside).join("idVendor"), "19f7\n").expect("vendor");
                if let Some(port) = port {
                    self.link(port, &format!("{inside}/port"));
                }
            }

            /// A USB device on `port` of one half of the hub, with a disk called `name`.
            fn disk(&self, bus: u8, port: u8, name: &str) {
                let device = format!("usb{bus}/{bus}-1/{bus}-1.{port}");
                self.usb(&device, Some(&hub_port(bus, port)));
                let block = self.path(&device).join("if/host0/block").join(name);
                fs::create_dir_all(&block).expect("block");
                let class = self.dir.path().join("class/block");
                fs::create_dir_all(&class).expect("class");
                symlink(&block, class.join(name)).expect("link");
            }

            fn place(&self, name: &str) -> Place {
                Place::of_block(self.dir.path(), name).expect("place")
            }
        }

        #[test]
        fn a_reader_on_the_usb_3_half_is_on_the_port_of_its_console() {
            let tree = Tree::new();
            for port in 1..=2 {
                tree.disk(8, port, &format!("pads{port}"));
                tree.disk(9, port, &format!("card{port}"));
            }
            let (a, b) = (tree.place("pads1"), tree.place("pads2"));
            assert_eq!((a.device(), b.device()), ("8-1.1", "8-1.2"));
            let others = [Some(b)];
            assert_eq!(prove(Some(&a), &at(&tree.place("card1")), &others, true), Ok(Proof::SamePort));
            assert_eq!(prove(Some(&a), &at(&tree.place("card2")), &others, true), Err(Doubt::OtherConsole));
        }

        #[test]
        fn a_hub_inside_the_console_is_seen_through_both_halves() {
            let tree = Tree::new();
            tree.disk(8, 1, "pads");
            tree.disk(9, 2, "card");
            let elsewhere = [Some(Place::new("3-1"))];
            let proof = prove(Some(&tree.place("pads")), &at(&tree.place("card")), &elsewhere, true);
            assert_eq!(proof, Ok(Proof::SameHub));
        }

        #[test]
        fn what_is_not_usb_has_no_place() {
            let tree = Tree::new();
            let disk = tree.path("pci/nvme0/block/nvme0n1");
            fs::create_dir_all(&disk).expect("disk");
            fs::create_dir_all(tree.dir.path().join("class/block")).expect("class");
            symlink(&disk, tree.dir.path().join("class/block/nvme0n1")).expect("link");
            assert_eq!(Place::of_block(tree.dir.path(), "nvme0n1"), None);
            assert_eq!(Place::of_block(tree.dir.path(), "missing"), None);
            assert_eq!(Place::of_block(tree.dir.path(), "../block/nvme0n1"), None);
        }
    }
}
