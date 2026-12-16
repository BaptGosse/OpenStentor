//! Linux: consoles found through sysfs, opened as `/dev/hidrawN`, with presence changes
//! reported by inotify on `/dev`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use inotify::{Inotify, WatchDescriptor, WatchMask, Watches};
use openstentor_protocol::usb::{self, REPORT_SIZE};

use crate::discovery::{
    Bus, Candidate, Console, Interface, VENDOR_ID, Wake, WatchGuard, distinguish, poll_watch,
};
use crate::place::Place;
use crate::safety::{self, Protection};
use crate::transport::{OpenError, Transport};

const HID_ID_PREFIX: &str = "HID_ID=0003:";

/// Consoles of a Linux system, read from `sys` (`/sys`) and opened under `dev` (`/dev`).
#[derive(Clone, Debug)]
pub struct LinuxBus {
    sys: PathBuf,
    dev: PathBuf,
}

impl LinuxBus {
    pub fn system() -> LinuxBus {
        LinuxBus::at("/sys", "/dev")
    }

    /// A bus rooted elsewhere, to test against a fake tree.
    pub fn at(sys: impl Into<PathBuf>, dev: impl Into<PathBuf>) -> LinuxBus {
        LinuxBus { sys: sys.into(), dev: dev.into() }
    }
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

/// `HID_ID=0003:000019F7:00000094` gives `(0x19f7, 0x0094)`.
pub(crate) fn hid_ids(uevent: &str) -> Option<(u16, u16)> {
    let line = uevent.lines().find_map(|l| l.strip_prefix(HID_ID_PREFIX))?;
    let (vendor, product) = line.split_once(':')?;
    Some((u16::from_str_radix(vendor.trim(), 16).ok()?, u16::from_str_radix(product.trim(), 16).ok()?))
}

/// Every RØDE console below `sys`, sorted by USB port.
pub fn scan_in(sys: &Path, dev: &Path) -> Vec<Console> {
    let Ok(entries) = fs::read_dir(sys.join("class/hidraw")) else { return Vec::new() };
    let mut found: Vec<Console> = entries
        .flatten()
        .filter_map(|entry| {
            let hid = fs::canonicalize(entry.path().join("device")).ok()?;
            let (vendor, product_id) = hid_ids(&fs::read_to_string(hid.join("uevent")).ok()?)?;
            if vendor != VENDOR_ID {
                return None;
            }
            let usb = hid.ancestors().skip(1).find(|p| p.join("idVendor").exists())?;
            let port = usb.file_name()?.to_string_lossy().into_owned();
            let descriptor = fs::read(hid.join("report_descriptor")).ok();
            let node = dev.join(entry.file_name());
            let product = read_trimmed(&usb.join("product")).unwrap_or_default();
            let serial = read_trimmed(&usb.join("serial"));
            let bcd = read_trimmed(&usb.join("bcdDevice")).and_then(|t| u16::from_str_radix(&t, 16).ok());
            Console::from_candidate(&Candidate {
                product_id,
                product: &product,
                port: &port,
                bcd_device: bcd,
                serial: serial.as_deref(),
                node: &node,
                interface: descriptor.as_deref().map_or(Interface::Unreadable, Interface::Descriptor),
            })
            .map(|c| c.with_place(Place::in_sysfs(sys, entry.path().join("device"))))
        })
        .collect();
    found.sort_by(|a, b| (&a.port, &a.node).cmp(&(&b.port, &b.node)));
    found.dedup_by(|b, a| a.port == b.port);
    distinguish(&mut found);
    found
}

impl Bus for LinuxBus {
    fn scan(&self) -> Vec<Console> {
        scan_in(&self.sys, &self.dev)
    }

    fn open(&self, console: &Console) -> Result<Box<dyn Transport>, OpenError> {
        Hidraw::open(&console.node).map(|h| Box::new(h) as Box<dyn Transport>).map_err(OpenError::classify)
    }

    fn watch(&self, wake: Wake) -> WatchGuard {
        match InotifyWatch::start(&self.dev, wake.clone()) {
            Ok(guard) => WatchGuard::new(guard),
            Err(_) => {
                let bus = self.clone();
                poll_watch(Duration::from_secs(2), move || bus.scan(), wake)
            }
        }
    }

    fn protection(&self, console: &Console) -> Protection {
        safety::check_device(console.product_id, &console.node)
    }

    fn holders(&self, console: &Console) -> Vec<String> {
        safety::holders(&console.node)
    }
}

struct InotifyWatch {
    stop: Arc<AtomicBool>,
    watches: Watches,
    descriptor: WatchDescriptor,
    thread: Option<JoinHandle<()>>,
}

impl InotifyWatch {
    fn start(dev: &Path, wake: Wake) -> io::Result<InotifyWatch> {
        let mut inotify = Inotify::init()?;
        let mut watches = inotify.watches();
        let descriptor = watches.add(
            dev,
            WatchMask::CREATE
                | WatchMask::DELETE
                | WatchMask::ATTRIB
                | WatchMask::MOVED_TO
                | WatchMask::MOVED_FROM,
        )?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            while !stopped.load(Ordering::SeqCst) {
                let Ok(events) = inotify.read_events_blocking(&mut buffer) else { break };
                let relevant = events
                    .filter(|e| e.name.is_some_and(|n| n.to_string_lossy().starts_with("hidraw")))
                    .count()
                    > 0;
                if relevant && !stopped.load(Ordering::SeqCst) {
                    wake();
                }
            }
        });
        Ok(InotifyWatch { stop, watches, descriptor, thread: Some(thread) })
    }
}

impl Drop for InotifyWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if self.watches.remove(self.descriptor.clone()).is_ok()
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
    }
}

/// An open `/dev/hidrawN`: reports are read by a helper thread so that reads can time out.
pub struct Hidraw {
    file: File,
    rx: mpsc::Receiver<io::Result<Vec<u8>>>,
    closing: Arc<AtomicBool>,
}

impl Hidraw {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let mut reader = file.try_clone()?;
        let (tx, rx) = mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        let ending = closing.clone();
        thread::spawn(move || {
            let mut buf = [0u8; REPORT_SIZE];
            while !ending.load(Ordering::SeqCst) {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if tx.send(Ok(buf[..n].to_vec())).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        break;
                    }
                }
            }
        });
        Ok(Hidraw { file, rx, closing })
    }
}

impl Drop for Hidraw {
    /// The reader thread holds a duplicate of the descriptor and only notices the end when a
    /// report arrives: ask for one so that it lets go of the device.
    fn drop(&mut self) {
        self.closing.store(true, Ordering::SeqCst);
        let _ = (&self.file).write_all(&usb::name_request());
    }
}

impl Transport for Hidraw {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        (&self.file).write_all(report)
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        match self.rx.recv_timeout(timeout) {
            Ok(r) => r.map(Some),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "console disconnected"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    const DESCRIPTOR: [u8; 46] = [
        0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x75, 0x08, 0x15, 0x00, 0x25, 0xff, 0x09, 0x02, 0x85, 0x01,
        0x95, 0x3f, 0x91, 0x02, 0x09, 0x03, 0x85, 0x02, 0x95, 0x3f, 0x81, 0x02, 0x09, 0x04, 0x85, 0x03, 0x95,
        0xff, 0x91, 0x02, 0x09, 0x05, 0x85, 0x04, 0x95, 0xff, 0x81, 0x02, 0xc0,
    ];

    /// Lays out the part of sysfs that describes one HID interface of one USB device.
    fn add_device(
        root: &Path,
        node: &str,
        port: &str,
        vendor: &str,
        product: &str,
        serial: Option<&str>,
        descriptor: &[u8],
    ) {
        let usb = root.join("devices/pci0/usb8").join(port);
        let interface = usb.join(format!("{port}:1.9"));
        let hid = interface.join(format!("0003:{vendor}:{product}.0001"));
        fs::create_dir_all(&hid).expect("hid dir");
        fs::write(usb.join("idVendor"), format!("{}\n", vendor.trim_start_matches('0').to_lowercase()))
            .expect("v");
        fs::write(usb.join("idProduct"), format!("{product}\n")).expect("p");
        fs::write(usb.join("bcdDevice"), "0177\n").expect("bcd");
        fs::write(usb.join("product"), "RODECaster Pro II\n").expect("product");
        if let Some(serial) = serial {
            fs::write(usb.join("serial"), format!("{serial}\n")).expect("serial");
        }
        fs::write(hid.join("uevent"), format!("DRIVER=hid-generic\nHID_ID=0003:{vendor}:{product}\n"))
            .expect("uevent");
        fs::write(hid.join("report_descriptor"), descriptor).expect("descriptor");
        let class = root.join("class/hidraw");
        fs::create_dir_all(&class).expect("class");
        let entry = class.join(node);
        fs::create_dir_all(&entry).expect("entry");
        symlink(&hid, entry.join("device")).expect("link");
    }

    fn rode(root: &Path, node: &str, port: &str, product: &str, serial: Option<&str>) {
        add_device(root, node, port, "000019F7", product, serial, &DESCRIPTOR);
    }

    #[test]
    fn consoles_are_read_from_sysfs() {
        let dir = tempfile::tempdir().expect("dir");
        rode(dir.path(), "hidraw12", "8-1.1", "00000094", Some("GV0000001"));
        add_device(dir.path(), "hidraw3", "8-1.3", "0000046D", "0000C08B", None, &[0x05, 0x01]);
        let found = scan_in(dir.path(), Path::new("/dev"));
        assert_eq!(found.len(), 1, "only RØDE devices are listed");
        let c = &found[0];
        assert_eq!(c.port, "8-1.1");
        assert_eq!(c.node, Path::new("/dev/hidraw12"));
        assert_eq!(c.product_id, 0x0094);
        assert_eq!(c.firmware.as_deref(), Some("1.7.7"));
        assert!(!format!("{c:?}").contains("GV0000001"));
    }

    #[test]
    fn two_consoles_have_different_identities_and_a_stable_order() {
        let dir = tempfile::tempdir().expect("dir");
        rode(dir.path(), "hidraw5", "8-2", "00000037", Some("B"));
        rode(dir.path(), "hidraw4", "8-1", "00000094", Some("A"));
        let found = scan_in(dir.path(), Path::new("/dev"));
        assert_eq!(found.iter().map(|c| c.port.as_str()).collect::<Vec<_>>(), ["8-1", "8-2"]);
        assert_ne!(found[0].key(), found[1].key());
        let places: Vec<&str> = found.iter().filter_map(|c| c.place.as_ref()).map(Place::device).collect();
        assert_eq!(places, ["8-1", "8-2"], "each console knows where it is plugged in");
    }

    #[test]
    fn consoles_that_give_the_same_serial_number_are_told_apart() {
        let dir = tempfile::tempdir().expect("dir");
        rode(dir.path(), "hidraw5", "8-2", "00000094", Some("SAME"));
        let alone = scan_in(dir.path(), Path::new("/dev"));
        rode(dir.path(), "hidraw4", "8-1", "00000094", Some("SAME"));
        let found = scan_in(dir.path(), Path::new("/dev"));
        assert_ne!(found[0].key(), found[1].key());
        assert!(found.iter().all(|c| c.key() != alone[0].key()));
    }

    #[test]
    fn a_rode_device_with_another_interface_is_ignored_and_an_unknown_model_is_untested() {
        let dir = tempfile::tempdir().expect("dir");
        add_device(
            dir.path(),
            "hidraw1",
            "1-1",
            "000019F7",
            "00000094",
            Some("S"),
            &[0x05, 0x01, 0x09, 0x06],
        );
        rode(dir.path(), "hidraw2", "1-2", "00000abc", Some("T"));
        let found = scan_in(dir.path(), Path::new("/dev"));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].support, crate::discovery::Support::CompatibleUntested);
    }

    #[test]
    fn an_empty_or_missing_sysfs_is_not_an_error() {
        let dir = tempfile::tempdir().expect("dir");
        assert!(scan_in(dir.path(), Path::new("/dev")).is_empty());
        assert!(scan_in(&dir.path().join("nothing"), Path::new("/dev")).is_empty());
    }

    #[test]
    fn hid_ids_are_parsed() {
        assert_eq!(hid_ids("A=b\nHID_ID=0003:000019F7:00000094\n"), Some((0x19f7, 0x0094)));
        assert_eq!(hid_ids("HID_ID=0018:0000048D:00008051\n"), None);
        assert_eq!(hid_ids("nothing"), None);
    }

    #[test]
    fn the_watcher_wakes_when_a_node_appears_and_stops_when_dropped() {
        use std::sync::atomic::AtomicUsize;
        let dir = tempfile::tempdir().expect("dir");
        let bus = LinuxBus::at(dir.path().join("sys"), dir.path());
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        let guard = bus.watch(Arc::new(move || {
            w.fetch_add(1, Ordering::SeqCst);
        }));
        fs::write(dir.path().join("sda"), "").expect("other file");
        fs::write(dir.path().join("hidraw7"), "").expect("node");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while woken.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(woken.load(Ordering::SeqCst) >= 1);
        drop(guard);
    }
}
