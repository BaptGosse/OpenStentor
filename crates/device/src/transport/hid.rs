//! Windows and macOS: consoles found and opened through the `hidapi` crate.
//!
//! # Reader kept open
//!
//! On Linux the console freezes when nothing reads its updates any more. Whether Windows and
//! macOS keep reading a vendor-defined interface that no program has open is not documented and
//! was not observed. The first connection therefore starts a reader that stays until the console
//! is unplugged or OpenStentor quits: closing a session, reconnecting or a transfer never leaves
//! the console without a reader. Quitting does, exactly like quitting the official application.
//!
//! The reader and the writer use two handles, so that a write never waits for a read.
//!
//! # Several consoles
//!
//! Two consoles never share a key: the scan gives each interface a port of its own, and consoles
//! that give the same serial number are told apart by it.

use std::collections::{BTreeMap, HashMap};
use std::ffi::{CStr, CString};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use hidapi::{HidApi, HidDevice, HidError};
use openstentor_protocol::usb::REPORT_SIZE;

use crate::discovery::{
    Bus, Candidate, Console, Interface, VENDOR_ID, Wake, WatchGuard, distinguish, poll_watch, recognise,
};
use crate::place::Place;
use crate::platform;
use crate::safety::Protection;
use crate::transport::{OpenError, Transport};

const READ_SLICE_MS: i32 = 250;
const PRESENCE_INTERVAL: Duration = Duration::from_secs(1);

/// Consoles of the running system.
#[derive(Clone, Copy, Debug, Default)]
pub struct HidapiBus;

type Report = io::Result<Vec<u8>>;
/// Where a reader sends the reports; `None` while no session listens.
type Sink = Arc<Mutex<Option<mpsc::Sender<Report>>>>;

/// The library enumerates and opens devices from one thread at a time.
static API: Mutex<Option<HidApi>> = Mutex::new(None);
static READERS: Mutex<Option<HashMap<PathBuf, Sink>>> = Mutex::new(None);
static PLACES: Mutex<BTreeMap<PathBuf, Place>> = Mutex::new(BTreeMap::new());

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn with_api<T>(f: impl FnOnce(&mut HidApi) -> Result<T, HidError>) -> Result<T, HidError> {
    let mut slot = lock(&API);
    if slot.is_none() {
        *slot = Some(HidApi::new()?);
    }
    match slot.as_mut() {
        Some(api) => f(api),
        None => Err(HidError::InitializationError),
    }
}

/// Where the console of an interface is plugged in. A node names one plug, so it is asked once.
fn place_of(api: &HidApi, path: &CStr, node: &Path) -> Option<Place> {
    let mut places = lock(&PLACES);
    if let Some(place) = places.get(node) {
        return Some(place.clone());
    }
    let place = platform::console_place(&api.open_path(path).ok()?)?;
    places.insert(node.to_path_buf(), place.clone());
    Some(place)
}

/// What tells this plug from any other one in the name of an interface: `8&2a5b1c3&0&0000` in
/// `\\?\hid#vid_19f7&pid_0094&mi_09#8&2a5b1c3&0&0000#{4d1e55b2-…}`, and the whole name on macOS.
fn plug_name(node: &str) -> &str {
    node.split('#').nth(2).unwrap_or(node)
}

fn scan_all() -> Vec<Console> {
    let listed = with_api(|api| {
        api.reset_devices()?;
        api.add_devices(VENDOR_ID, 0)?;
        let api = &*api;
        let mut nodes: Vec<PathBuf> = Vec::new();
        let mut found: Vec<Console> = Vec::new();
        for device in api.device_list() {
            let name = device.path().to_string_lossy().into_owned();
            let node = PathBuf::from(&name);
            let interface = Interface::UsagePage(device.usage_page());
            if nodes.contains(&node) || recognise(device.product_id(), interface).is_none() {
                continue;
            }
            let place = place_of(api, device.path(), &node);
            let console = Console::from_candidate(&Candidate {
                product_id: device.product_id(),
                product: device.product_string().unwrap_or_default(),
                port: platform::port_name(place.as_ref()).unwrap_or(plug_name(&name)),
                bcd_device: Some(device.release_number()),
                serial: device.serial_number(),
                node: &node,
                interface,
            });
            found.extend(console.map(|c| c.with_place(place)));
            nodes.push(node);
        }
        lock(&PLACES).retain(|node, _| nodes.contains(node));
        found.sort_by(|a, b| (&a.port, &a.node).cmp(&(&b.port, &b.node)));
        distinguish(&mut found);
        Ok(found)
    });
    listed.unwrap_or_default()
}

fn classify(e: &HidError) -> OpenError {
    if let HidError::IoError { error } = e
        && let Some(code) = error.raw_os_error()
    {
        return OpenError::classify(io::Error::from_raw_os_error(code));
    }
    let text = e.to_string().to_lowercase();
    if text.contains("denied") || text.contains("not permitted") || text.contains("privilege") {
        OpenError::NoAccess
    } else if text.contains("busy")
        || text.contains("sharing")
        || text.contains("in use")
        || text.contains("exclusive")
    {
        OpenError::Busy
    } else if text.contains("not found") || text.contains("no such") || text.contains("cannot find") {
        OpenError::Gone
    } else {
        OpenError::Other(io::Error::other("the system could not open the console"))
    }
}

/// Sends what the reader of `console` receives to a new channel, starting that reader first
/// when the console has none.
fn listen(
    node: &PathBuf,
    open: impl FnOnce() -> Result<HidDevice, OpenError>,
) -> Result<mpsc::Receiver<Report>, OpenError> {
    let (tx, rx) = mpsc::channel();
    let mut readers = lock(&READERS);
    let readers = readers.get_or_insert_default();
    if let Some(sink) = readers.get(node) {
        *lock(sink) = Some(tx);
        return Ok(rx);
    }
    let device = open()?;
    let sink: Sink = Arc::new(Mutex::new(Some(tx)));
    readers.insert(node.clone(), sink.clone());
    let node = node.clone();
    thread::spawn(move || {
        read_until_gone(&device, &sink);
        if let Some(readers) = lock(&READERS).as_mut() {
            readers.remove(&node);
        }
        *lock(&sink) = None;
    });
    Ok(rx)
}

fn read_until_gone(device: &HidDevice, sink: &Sink) {
    let mut buffer = [0u8; REPORT_SIZE];
    loop {
        let report = match device.read_timeout(&mut buffer, READ_SLICE_MS) {
            Ok(0) => continue,
            Ok(n) => Ok(buffer[..n].to_vec()),
            Err(e) => Err(broken(&e)),
        };
        let ended = report.is_err();
        let mut target = lock(sink);
        if target.as_ref().is_some_and(|tx| tx.send(report).is_err()) {
            *target = None;
        }
        if ended {
            return;
        }
    }
}

impl Bus for HidapiBus {
    fn scan(&self) -> Vec<Console> {
        scan_all()
    }

    fn open(&self, console: &Console) -> Result<Box<dyn Transport>, OpenError> {
        let path = CString::new(console.node.to_string_lossy().as_bytes()).map_err(|_| OpenError::Gone)?;
        let open = || with_api(|api| api.open_path(&path)).map_err(|e| classify(&e));
        let writer = open()?;
        let rx = listen(&console.node, open)?;
        Ok(Box::new(Hid { writer, rx }))
    }

    fn watch(&self, wake: Wake) -> WatchGuard {
        poll_watch(PRESENCE_INTERVAL, scan_all, wake)
    }

    fn protection(&self, console: &Console) -> Protection {
        platform::protection(console.product_id, &console.node)
    }
}

/// A session's side of an open console; the reader goes on without it.
struct Hid {
    writer: HidDevice,
    rx: mpsc::Receiver<Report>,
}

fn broken(e: &HidError) -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, e.to_string())
}

impl Transport for Hid {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        self.writer.write(report).map(|_| ()).map_err(|e| broken(&e))
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        match self.rx.recv_timeout(timeout) {
            Ok(report) => report.map(Some),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "console disconnected"))
            }
        }
    }
}
