//! FreeBSD: consoles found in the device tree, opened as `/dev/hidrawN`.
//!
//! What `hidraw(4)` does, read in `sys/dev/hid/hidraw.c` of FreeBSD, and where it differs from Linux:
//!
//! - A report is read and written as on Linux: one `read(2)` gives one report, its first byte the
//!   report number, and the first byte of a `write(2)` is the report number. The console numbers its
//!   reports, so nothing is stripped. The bytes written are the ones that [`Hidraw`] of Linux writes.
//! - The device can be opened once. A second `open(2)` gives `EBUSY`, so the reader that keeps the
//!   console talking is the one of the session, kept open for the life of the program.
//! - The interrupt pipe is read only while the device is open. Whether the console freezes when
//!   nothing reads it was only seen on Linux; here the reader stays until the console is unplugged
//!   or OpenStentor quits, as on Windows and macOS.
//! - A write larger than the output report of the interface gives `ENOBUFS`, and `ENODEV` when the
//!   interface has no interrupt output pipe: FreeBSD has no fallback to a control transfer. Both are
//!   refused before anything is sent to the console.
//! - No access to the report descriptor without an `ioctl`, which this crate does not do: the
//!   console is recognised by its USB id, and a USB device with several HID interfaces is refused.
//!
//! The device tree is read with `sysctl`: `dev.hidraw.N` for the node, then its parents up to the
//! USB interface, which says the ports, the serial number and the version.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use openstentor_i18n::tr;
use openstentor_protocol::usb::REPORT_SIZE;

use crate::discovery::{Bus, Candidate, Console, Interface, VENDOR_ID, Wake, WatchGuard, distinguish};
use crate::place::Place;
use crate::platform;
use crate::safety::Protection;
use crate::transport::{OpenError, Transport};

const SYSCTL: &str = "/sbin/sysctl";
const TREES: [&str; 3] = ["dev.hidraw", "dev.hidbus", "dev.usbhid"];
const PRESENCE_INTERVAL: Duration = Duration::from_secs(2);

const ENODEV: i32 = 19;
const EOPNOTSUPP: i32 = 45;
const ENOBUFS: i32 = 55;

/// Consoles of a FreeBSD system.
#[derive(Clone, Debug)]
pub struct FreeBsdBus {
    dev: PathBuf,
}

impl FreeBsdBus {
    pub fn system() -> FreeBsdBus {
        FreeBsdBus { dev: PathBuf::from("/dev") }
    }
}

/// The `name: value` lines that `sysctl` prints, by name.
pub(crate) fn parse_sysctl(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect()
}

/// The value of `key=` in a `pnpinfo` or `location` string. A value in quotes may hold spaces.
pub(crate) fn field<'a>(info: &'a str, key: &str) -> Option<&'a str> {
    let mut rest = info;
    loop {
        rest = rest.trim_start();
        let (name, after) = rest.split_once('=')?;
        let (value, next) = match after.strip_prefix('"') {
            Some(quoted) => {
                let end = quoted.find('"')?;
                (&quoted[..end], &quoted[end + 1..])
            }
            None => after.split_once(' ').unwrap_or((after, "")),
        };
        if name == key {
            return Some(value);
        }
        rest = next;
    }
}

fn hex(info: &str, key: &str) -> Option<u16> {
    u16::from_str_radix(field(info, key)?.strip_prefix("0x")?, 16).ok()
}

fn number(info: &str, key: &str) -> Option<u32> {
    field(info, key)?.parse().ok()
}

/// `hidbus3` gives `3`.
fn unit_of(name: &str, driver: &str) -> Option<u32> {
    name.strip_prefix(driver)?.parse().ok()
}

/// A HID node of a USB device, as the device tree describes it.
struct Node {
    unit: u32,
    product_id: u16,
    version: Option<u16>,
    name: String,
    serial: Option<String>,
    /// Bus, hub address and port: where the device is plugged in.
    port: String,
}

fn nodes_in(tree: &BTreeMap<String, String>) -> Vec<Node> {
    let get = |name: String| tree.get(&name).map(String::as_str);
    tree.keys()
        .filter_map(|key| key.strip_prefix("dev.hidraw")?.strip_prefix('.')?.strip_suffix(".%pnpinfo"))
        .filter_map(|unit| {
            let unit: u32 = unit.parse().ok()?;
            let info = get(format!("dev.hidraw.{unit}.%pnpinfo"))?;
            if hex(info, "vendor")? != VENDOR_ID {
                return None;
            }
            let hidbus = unit_of(get(format!("dev.hidraw.{unit}.%parent"))?, "hidbus")?;
            let usbhid = unit_of(get(format!("dev.hidbus.{hidbus}.%parent"))?, "usbhid")?;
            let usb = get(format!("dev.usbhid.{usbhid}.%pnpinfo"))?;
            let place = get(format!("dev.usbhid.{usbhid}.%location"))?;
            let port =
                format!("{}-{}.{}", number(place, "bus")?, number(place, "hubaddr")?, number(place, "port")?);
            Some(Node {
                unit,
                product_id: hex(info, "product")?,
                version: hex(usb, "release").or_else(|| hex(info, "version")),
                name: get(format!("dev.usbhid.{usbhid}.%desc")).unwrap_or_default().to_string(),
                serial: field(usb, "sernum").filter(|s| !s.is_empty()).map(str::to_string),
                port,
            })
        })
        .collect()
}

/// Every RØDE console in `tree`, sorted by port. A USB device that shows several HID interfaces is
/// left out: without the report descriptor nothing says which one is the control interface, and
/// the console must not be written to on a guess.
pub(crate) fn consoles_in(tree: &BTreeMap<String, String>, dev: &Path) -> Vec<Console> {
    let nodes = nodes_in(tree);
    let mut found: Vec<Console> = nodes
        .iter()
        .filter(|n| nodes.iter().filter(|other| other.port == n.port).count() == 1)
        .filter_map(|n| {
            let node = dev.join(format!("hidraw{}", n.unit));
            let name = n.name.split(',').next().unwrap_or_default();
            Console::from_candidate(&Candidate {
                product_id: n.product_id,
                product: name,
                port: &n.port,
                bcd_device: n.version,
                serial: n.serial.as_deref(),
                node: &node,
                interface: Interface::Unreadable,
            })
            .map(|c| c.with_place(Some(Place::new(n.port.clone()))))
        })
        .collect();
    found.sort_by(|a, b| (&a.port, &a.node).cmp(&(&b.port, &b.node)));
    found.dedup_by(|b, a| a.port == b.port);
    distinguish(&mut found);
    found
}

fn read_tree() -> BTreeMap<String, String> {
    let output = Command::new(SYSCTL).args(TREES).stdin(Stdio::null()).stderr(Stdio::null()).output();
    match output {
        Ok(out) => parse_sysctl(&String::from_utf8_lossy(&out.stdout)),
        Err(_) => BTreeMap::new(),
    }
}

/// What the HID nodes of `/dev` look like: their names, modes and groups. The device tree is only
/// read again when this changes, which a rule that gives the group access also does.
fn nodes_seen(dev: &Path) -> Vec<(String, u32, u32)> {
    use std::os::unix::fs::MetadataExt;
    let Ok(entries) = fs::read_dir(dev) else { return Vec::new() };
    let mut seen: Vec<(String, u32, u32)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let meta = e.metadata().ok()?;
            name.starts_with("hidraw").then_some((name, meta.mode(), meta.gid()))
        })
        .collect();
    seen.sort();
    seen
}

impl Bus for FreeBsdBus {
    fn scan(&self) -> Vec<Console> {
        consoles_in(&read_tree(), &self.dev)
    }

    fn open(&self, console: &Console) -> Result<Box<dyn Transport>, OpenError> {
        Hidraw::open(&console.node).map(|h| Box::new(h) as Box<dyn Transport>).map_err(OpenError::classify)
    }

    fn watch(&self, wake: Wake) -> WatchGuard {
        let dev = self.dev.clone();
        let (stop, stopped) = mpsc::channel::<()>();
        let thread = thread::spawn(move || {
            let mut seen = nodes_seen(&dev);
            while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(PRESENCE_INTERVAL) {
                let now = nodes_seen(&dev);
                if now != seen {
                    seen = now;
                    wake();
                }
            }
        });
        WatchGuard::new(Watch { stop: Some(stop), thread: Some(thread) })
    }

    fn protection(&self, console: &Console) -> Protection {
        platform::protection(console.product_id, &console.node)
    }
}

struct Watch {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

type Report = io::Result<Vec<u8>>;

/// The one open of a node: a reader that outlives the sessions, and where it sends what it reads.
struct Reader {
    file: File,
    sink: Mutex<Option<mpsc::Sender<Report>>>,
    alive: AtomicBool,
}

static READERS: Mutex<Option<HashMap<PathBuf, Arc<Reader>>>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn read_until_gone(mut file: File, reader: &Reader) {
    let mut buffer = [0u8; REPORT_SIZE];
    loop {
        let report = match file.read(&mut buffer) {
            Ok(0) => Err(io::Error::new(io::ErrorKind::BrokenPipe, "console disconnected")),
            Ok(n) => Ok(buffer[..n].to_vec()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => Err(e),
        };
        let ended = report.is_err();
        if ended {
            reader.alive.store(false, Ordering::SeqCst);
        }
        let mut target = lock(&reader.sink);
        if target.as_ref().is_some_and(|tx| tx.send(report).is_err()) {
            *target = None;
        }
        if ended {
            return;
        }
    }
}

/// A session's side of an open console; the reader goes on without it.
pub struct Hidraw {
    reader: Arc<Reader>,
    rx: mpsc::Receiver<Report>,
}

impl Hidraw {
    pub fn open(path: &Path) -> io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let mut readers = lock(&READERS);
        let readers = readers.get_or_insert_default();
        if let Some(reader) = readers.get(path).filter(|r| r.alive.load(Ordering::SeqCst)) {
            *lock(&reader.sink) = Some(tx);
            return Ok(Hidraw { reader: reader.clone(), rx });
        }
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let listener = file.try_clone()?;
        let reader = Arc::new(Reader { file, sink: Mutex::new(Some(tx)), alive: AtomicBool::new(true) });
        readers.insert(path.to_path_buf(), reader.clone());
        let running = reader.clone();
        thread::spawn(move || read_until_gone(listener, &running));
        Ok(Hidraw { reader, rx })
    }
}

/// What `hidraw(4)` says when it refuses a write before sending anything.
fn refusal(e: io::Error) -> io::Error {
    match e.raw_os_error() {
        Some(ENODEV | ENOBUFS | EOPNOTSUPP) => io::Error::new(
            io::ErrorKind::Unsupported,
            tr!(
                "FreeBSD refused to write to the console ({error}): the interface has no output pipe for a report of this size, or the console was just unplugged",
                error = e
            ),
        ),
        _ => e,
    }
}

impl Transport for Hidraw {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        (&self.reader.file).write_all(report).map_err(refusal)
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

    const HIDRAW: &str = "page=0x0000 usage=0x0000 bus=0x03 vendor=0x19f7 product=0x0094 version=0x0177";
    const USB: &str = "vendor=0x19f7 product=0x0094 devclass=0x00 devsubclass=0x00 devproto=0x00 sernum=\"GV 0001\" release=0x0177 mode=host intclass=0x03 intsubclass=0x00 intprotocol=0x00";

    fn tree(lines: &[(&str, &str)]) -> BTreeMap<String, String> {
        parse_sysctl(&lines.iter().map(|(k, v)| format!("{k}: {v}\n")).collect::<String>())
    }

    fn plugged(unit: u32, usbhid: u32, port: u32, product: &str, serial: &str) -> Vec<(String, String)> {
        let hid = HIDRAW.replace("0x0094", product);
        let usb = USB.replace("0x0094", product).replace("GV 0001", serial);
        vec![
            (format!("dev.hidraw.{unit}.%pnpinfo"), hid),
            (format!("dev.hidraw.{unit}.%parent"), format!("hidbus{unit}")),
            (format!("dev.hidbus.{unit}.%parent"), format!("usbhid{usbhid}")),
            (format!("dev.usbhid.{usbhid}.%pnpinfo"), usb),
            (
                format!("dev.usbhid.{usbhid}.%location"),
                format!("bus=0 hubaddr=1 port={port} devaddr=3 interface=9 ugen=ugen0.3"),
            ),
            (format!("dev.usbhid.{usbhid}.%desc"), "RODE RODECaster Pro II, class 0/0".to_string()),
        ]
    }

    fn of(devices: &[Vec<(String, String)>]) -> BTreeMap<String, String> {
        let lines: Vec<(&str, &str)> =
            devices.iter().flatten().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        tree(&lines)
    }

    #[test]
    fn sysctl_lines_are_read_by_name() {
        let parsed = parse_sysctl("dev.hidraw.0.%desc: Raw HID Device\nnoise\ndev.x.%y: a: b\n");
        assert_eq!(parsed["dev.hidraw.0.%desc"], "Raw HID Device");
        assert_eq!(parsed["dev.x.%y"], "a: b");
        assert_eq!(parsed.len(), 2);
    }

    #[test]
    fn fields_are_found_with_quotes_and_spaces() {
        assert_eq!(field(USB, "vendor"), Some("0x19f7"));
        assert_eq!(field(USB, "sernum"), Some("GV 0001"));
        assert_eq!(field(USB, "release"), Some("0x0177"));
        assert_eq!(field(USB, "nothing"), None);
        assert_eq!(hex(HIDRAW, "product"), Some(0x0094));
        assert_eq!(number("bus=0 hubaddr=1 port=12 devaddr=3", "port"), Some(12));
        assert_eq!(unit_of("hidbus12", "hidbus"), Some(12));
        assert_eq!(unit_of("usbhid1", "hidbus"), None);
    }

    #[test]
    fn a_console_is_read_from_the_device_tree() {
        let found = consoles_in(&of(&[plugged(2, 1, 4, "0x0094", "GV0000001")]), Path::new("/dev"));
        assert_eq!(found.len(), 1);
        let c = &found[0];
        assert_eq!(c.port, "0-1.4");
        assert_eq!(c.node, Path::new("/dev/hidraw2"));
        assert_eq!(c.product_id, 0x0094);
        assert_eq!(c.firmware.as_deref(), Some("1.7.7"));
        assert_eq!(c.place.as_ref().map(Place::device), Some("0-1.4"));
        assert!(!format!("{c:?}").contains("GV0000001"));
    }

    #[test]
    fn only_a_known_console_is_listed() {
        let mut keyboard = plugged(0, 0, 1, "0x0094", "K");
        keyboard[0].1 = keyboard[0].1.replace("0x19f7", "0x046d");
        let strange = plugged(1, 1, 2, "0x0abc", "S");
        assert!(consoles_in(&of(&[keyboard, strange]), Path::new("/dev")).is_empty());
    }

    #[test]
    fn two_consoles_have_their_own_identity_and_a_stable_order() {
        let found = consoles_in(
            &of(&[plugged(5, 3, 2, "0x0037", "B"), plugged(4, 2, 1, "0x0094", "A")]),
            Path::new("/dev"),
        );
        assert_eq!(found.iter().map(|c| c.port.as_str()).collect::<Vec<_>>(), ["0-1.1", "0-1.2"]);
        assert_ne!(found[0].key(), found[1].key());
    }

    #[test]
    fn a_device_with_two_hid_interfaces_is_never_guessed() {
        let mut second = plugged(3, 1, 4, "0x0094", "GV0000001");
        second.retain(|(k, _)| k.starts_with("dev.hidraw") || k.starts_with("dev.hidbus"));
        let tree = of(&[plugged(2, 1, 4, "0x0094", "GV0000001"), second]);
        assert!(consoles_in(&tree, Path::new("/dev")).is_empty());
    }

    #[test]
    fn a_node_without_its_parents_is_ignored() {
        let mut lone = plugged(2, 1, 4, "0x0094", "S");
        lone.retain(|(k, _)| k.starts_with("dev.hidraw"));
        assert!(consoles_in(&of(&[lone]), Path::new("/dev")).is_empty());
        assert!(consoles_in(&BTreeMap::new(), Path::new("/dev")).is_empty());
    }

    #[test]
    fn writes_the_system_refuses_are_said_so() {
        for code in [ENODEV, ENOBUFS, EOPNOTSUPP] {
            let e = refusal(io::Error::from_raw_os_error(code));
            assert_eq!(e.kind(), io::ErrorKind::Unsupported);
            assert!(!crate::transport::is_disconnect(&e));
        }
        assert_eq!(refusal(io::Error::from_raw_os_error(5)).raw_os_error(), Some(5));
    }

    #[test]
    fn a_missing_node_is_not_an_error_for_the_watcher() {
        assert!(nodes_seen(Path::new("/nonexistent-openstentor")).is_empty());
    }
}
