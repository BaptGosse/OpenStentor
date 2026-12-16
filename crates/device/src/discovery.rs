//! Finding consoles, recognising their model and USB mode, choosing one when several are
//! connected, and noticing when one appears or goes away.
//!
//! A console is recognised by its HID interface (vendor page `0xFF00`, reports 1 to 4), never by
//! its USB id alone. Ids of known models give a name and a mode; any other RØDE device whose
//! interface matches is offered as "compatible, untested".
//!
//! The serial number is read once to derive an opaque [`ConsoleKey`] and is never kept.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::codes::Certainty;
use crate::safety::Protection;
use crate::transport::{OpenError, Transport};

pub const VENDOR_ID: u16 = 0x19f7;
/// Vendor-defined usage page of the console's control interface.
pub const VENDOR_PAGE: u16 = 0xFF00;
/// Report ids the control interface must declare.
pub const REPORT_IDS: [u8; 4] = [1, 2, 3, 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    ProII,
    Duo,
    /// A RØDE device whose interface matches, with a product id that is not in the table.
    Other,
}

impl Model {
    pub fn name(self) -> &'static str {
        match self {
            Model::ProII => "RØDECaster Pro II",
            Model::Duo => "RØDECaster Duo",
            Model::Other => "RØDE console",
        }
    }

    /// The model as the console's state tree names it (`SYSTEM.boardType`).
    pub fn board(self) -> Option<crate::layout::Model> {
        match self {
            Model::ProII => Some(crate::layout::Model::ProII),
            Model::Duo => Some(crate::layout::Model::Duo),
            Model::Other => None,
        }
    }
}

/// What the product id says about the USB audio of the console, seen from the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbMode {
    /// Multitrack both ways, following the faders (Pro II `0x0094`, Duo `0x0095`).
    Multitrack,
    /// Stereo only (Pro II `0x0037`, Duo `0x0050`).
    Standard,
    /// Multitrack from the console to the computer only (`0x0092`, `0x0093`).
    MultitrackToComputer,
    /// Multitrack from the computer to the console only (`0x0078`, `0x0079`).
    MultitrackFromComputer,
    /// Multitrack anchored on the inputs, both ways (firmware before 1.7.3: `0x0072`, `0x0073`).
    LegacyMultitrack,
    /// Legacy multitrack from the console only (`0x0030`, `0x004f`).
    LegacyToComputer,
    /// The second USB port, a plain stereo card (`0x0026`, `0x004e`).
    SecondPort,
    Unknown,
}

impl UsbMode {
    pub fn label(self) -> &'static str {
        match self {
            UsbMode::Multitrack => "multitrack",
            UsbMode::Standard => "standard",
            UsbMode::MultitrackToComputer => "multitrack, console to computer only",
            UsbMode::MultitrackFromComputer => "multitrack, computer to console only",
            UsbMode::LegacyMultitrack => "legacy multitrack",
            UsbMode::LegacyToComputer => "legacy multitrack, console to computer only",
            UsbMode::SecondPort => "second USB port",
            UsbMode::Unknown => "unknown mode",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Supported,
    /// The HID interface matches but the model or mode was never tried with OpenCaster.
    CompatibleUntested,
}

impl Support {
    pub fn label(self) -> &'static str {
        match self {
            Support::Supported => "supported",
            Support::CompatibleUntested => "compatible, untested",
        }
    }
}

/// One USB product id of a RØDE console: what it is, and how well that is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsbId {
    pub product_id: u16,
    pub model: Model,
    pub mode: UsbMode,
    pub support: Support,
    /// How the model and the mode of this id are known (`docs/protocol/values.md`, section 10).
    pub evidence: Certainty,
}

const fn id(product_id: u16, model: Model, mode: UsbMode, support: Support, evidence: Certainty) -> UsbId {
    UsbId { product_id, model, mode, support, evidence }
}

/// Every USB id of the Pro II and the Duo, sorted by id. Only the two Pro II ids that were used
/// with a real console are `Supported`: the others are known from `alsa-ucm-conf` and from
/// the sources of `docs/protocol/values.md`, never tried here.
///
/// `0x0030` is `LegacyToComputer` in `alsa-ucm-conf`, while the protocol notes list it as the
/// firmware update mode: either way it comes after the normal modes in [`protection_ids`].
/// `0x0073` and `0x004f` are the Duo's counterparts of `0x0072` and `0x0030` by analogy only.
pub const USB_IDS: &[UsbId] = &[
    id(0x0026, Model::ProII, UsbMode::SecondPort, Support::CompatibleUntested, Certainty::Confirmed),
    id(0x0030, Model::ProII, UsbMode::LegacyToComputer, Support::CompatibleUntested, Certainty::Likely),
    id(0x0037, Model::ProII, UsbMode::Standard, Support::Supported, Certainty::Confirmed),
    id(0x004e, Model::Duo, UsbMode::SecondPort, Support::CompatibleUntested, Certainty::Confirmed),
    id(0x004f, Model::Duo, UsbMode::LegacyToComputer, Support::CompatibleUntested, Certainty::Likely),
    id(0x0050, Model::Duo, UsbMode::Standard, Support::CompatibleUntested, Certainty::Confirmed),
    id(0x0072, Model::ProII, UsbMode::LegacyMultitrack, Support::CompatibleUntested, Certainty::Confirmed),
    id(0x0073, Model::Duo, UsbMode::LegacyMultitrack, Support::CompatibleUntested, Certainty::Likely),
    id(
        0x0078,
        Model::ProII,
        UsbMode::MultitrackFromComputer,
        Support::CompatibleUntested,
        Certainty::Confirmed,
    ),
    id(
        0x0079,
        Model::Duo,
        UsbMode::MultitrackFromComputer,
        Support::CompatibleUntested,
        Certainty::Confirmed,
    ),
    id(
        0x0092,
        Model::ProII,
        UsbMode::MultitrackToComputer,
        Support::CompatibleUntested,
        Certainty::Confirmed,
    ),
    id(0x0093, Model::Duo, UsbMode::MultitrackToComputer, Support::CompatibleUntested, Certainty::Confirmed),
    id(0x0094, Model::ProII, UsbMode::Multitrack, Support::Supported, Certainty::Confirmed),
    id(0x0095, Model::Duo, UsbMode::Multitrack, Support::CompatibleUntested, Certainty::Confirmed),
];

/// The table entry of a product id.
pub fn usb_id(product_id: u16) -> Option<&'static UsbId> {
    USB_IDS.iter().find(|k| k.product_id == product_id)
}

/// Every product id of the established models, sorted. Far more than the kernel parameter can
/// hold: see [`protection_ids`].
pub fn known_product_ids() -> Vec<u16> {
    USB_IDS.iter().map(|k| k.product_id).collect()
}

/// The USB modes of current firmware, the most common first.
const NORMAL_MODES: [UsbMode; 4] =
    [UsbMode::Standard, UsbMode::MultitrackToComputer, UsbMode::MultitrackFromComputer, UsbMode::Multitrack];

/// The product ids the freeze protection should cover for the console that shows `product_id`,
/// the most useful first, because the kernel parameter only holds
/// [`PLACES`](crate::quirks::PLACES) entries: the connected id, then the normal modes of the same
/// model, which a mode change gives it. The second port, which takes no command, and the mode of a
/// firmware update come after them. An id that is not in the table is only itself.
pub fn protection_ids(product_id: u16) -> Vec<u16> {
    let Some(known) = usb_id(product_id) else { return vec![product_id] };
    let normal = NORMAL_MODES.iter().filter_map(|mode| {
        USB_IDS.iter().find(|k| k.model == known.model && k.mode == *mode).map(|k| k.product_id)
    });
    let mut ids: Vec<u16> = normal.filter(|id| *id != product_id).collect();
    let last = matches!(known.mode, UsbMode::SecondPort | UsbMode::LegacyToComputer);
    ids.insert(if last { ids.len() } else { 0 }, product_id);
    ids
}

/// [`protection_ids`] for several connected consoles: every connected id, then one mode of each in
/// turn.
pub fn protection_order(connected: &[u16]) -> Vec<u16> {
    let lists: Vec<Vec<u16>> = connected.iter().map(|id| protection_ids(*id)).collect();
    let longest = lists.iter().map(Vec::len).max().unwrap_or_default();
    let mut order: Vec<u16> = Vec::new();
    for id in (0..longest).flat_map(|i| lists.iter().filter_map(move |l| l.get(i))) {
        if !order.contains(id) {
            order.push(*id);
        }
    }
    order
}

/// How a platform describes the HID interface of a candidate device.
#[derive(Clone, Copy, Debug)]
pub enum Interface<'a> {
    /// The raw report descriptor.
    Descriptor(&'a [u8]),
    /// Only the top-level usage page is available.
    UsagePage(u16),
    Unreadable,
}

/// Decides whether a RØDE device is a console and, if so, what it is.
pub fn recognise(product_id: u16, interface: Interface) -> Option<(Model, UsbMode, Support)> {
    let known = usb_id(product_id);
    let matches = match interface {
        Interface::Descriptor(bytes) => Some(is_console_descriptor(bytes)),
        Interface::UsagePage(page) => Some(page == VENDOR_PAGE),
        Interface::Unreadable => None,
    };
    match (known, matches) {
        (Some(k), Some(true) | None) => Some((k.model, k.mode, k.support)),
        (None, Some(true)) => Some((Model::Other, UsbMode::Unknown, Support::CompatibleUntested)),
        _ => None,
    }
}

/// True when a HID report descriptor declares the vendor usage page and reports 1 to 4.
pub fn is_console_descriptor(descriptor: &[u8]) -> bool {
    let mut vendor_page = false;
    let mut ids = Vec::new();
    let mut i = 0;
    while i < descriptor.len() {
        let prefix = descriptor[i];
        if prefix == 0xFE {
            let Some(&len) = descriptor.get(i + 1) else { break };
            i += 3 + usize::from(len);
            continue;
        }
        let size = match prefix & 3 {
            3 => 4,
            n => usize::from(n),
        };
        let Some(data) = descriptor.get(i + 1..i + 1 + size) else { break };
        let value = data.iter().rev().fold(0u32, |acc, b| (acc << 8) | u32::from(*b));
        let (kind, tag) = ((prefix >> 2) & 3, prefix >> 4);
        if kind == 1 {
            match tag {
                0 => vendor_page |= value == u32::from(VENDOR_PAGE),
                8 => ids.push(value),
                _ => {}
            }
        }
        i += 1 + size;
    }
    vendor_page && REPORT_IDS.iter().all(|id| ids.contains(&u32::from(*id)))
}

/// `bcdDevice` as a firmware version: `0x0177` is `1.7.7`.
pub fn firmware_from_bcd(bcd: u16) -> Option<String> {
    let digit = |shift: u32| u32::from((bcd >> shift) & 0xF);
    let (a, b, c, d) = (digit(12), digit(8), digit(4), digit(0));
    if [a, b, c, d].iter().any(|n| *n > 9) {
        return None;
    }
    Some(format!("{}.{c}.{d}", a * 10 + b))
}

/// Opaque identity of one physical console, stable across plugs, ports and USB modes. It is a
/// hash of the serial number; the serial itself is never stored.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsoleKey(u64);

impl ConsoleKey {
    fn derive(parts: &[&str]) -> ConsoleKey {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in "opencaster-console-v1"
            .bytes()
            .chain(parts.iter().flat_map(|p| p.bytes().chain(std::iter::once(0))))
        {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        ConsoleKey(hash)
    }

    pub fn to_hex(self) -> String {
        format!("{:016x}", self.0)
    }

    pub fn from_hex(text: &str) -> Option<ConsoleKey> {
        u64::from_str_radix(text.trim(), 16).ok().map(ConsoleKey)
    }
}

impl fmt::Debug for ConsoleKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("ConsoleKey(..)")
    }
}

/// What a platform tells about one candidate device.
#[derive(Clone, Copy, Debug)]
pub struct Candidate<'a> {
    pub product_id: u16,
    pub product: &'a str,
    /// USB topology, for example `8-1.1`.
    pub port: &'a str,
    pub bcd_device: Option<u16>,
    pub serial: Option<&'a str>,
    pub node: &'a Path,
    pub interface: Interface<'a>,
}

/// One connected console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Console {
    pub model: Model,
    pub mode: UsbMode,
    pub support: Support,
    pub product_id: u16,
    /// Product name from the USB descriptor, sanitised.
    pub product: String,
    /// USB topology, for example `8-1.1`.
    pub port: String,
    pub firmware: Option<String>,
    /// Platform handle used to open the console (`/dev/hidrawN` on Linux).
    pub node: PathBuf,
    key: ConsoleKey,
}

impl Console {
    /// Builds a console from a candidate, or `None` when its interface does not match.
    pub fn from_candidate(c: &Candidate) -> Option<Console> {
        let (model, mode, support) = recognise(c.product_id, c.interface)?;
        let key = match c.serial.filter(|s| !s.is_empty()) {
            Some(serial) => ConsoleKey::derive(&["serial", serial]),
            None => ConsoleKey::derive(&["port", model.name(), c.port]),
        };
        Some(Console {
            model,
            mode,
            support,
            product_id: c.product_id,
            product: sanitise(c.product),
            port: c.port.to_string(),
            firmware: c.bcd_device.and_then(firmware_from_bcd),
            node: c.node.to_path_buf(),
            key,
        })
    }

    /// A console that exists only in a simulation, with the same identity rules as a real one.
    pub fn simulated(product_id: u16, serial: &str, port: &str, node: PathBuf) -> Console {
        let candidate = Candidate {
            product_id,
            product: match usb_id(product_id) {
                Some(k) if k.model == Model::Duo => "RODECaster Duo",
                _ => "RODECaster Pro II",
            },
            port,
            bcd_device: Some(0x0177),
            serial: Some(serial),
            node: &node,
            interface: Interface::UsagePage(VENDOR_PAGE),
        };
        Console::from_candidate(&candidate).unwrap_or_else(|| Console {
            model: Model::Other,
            mode: UsbMode::Unknown,
            support: Support::CompatibleUntested,
            product_id,
            product: String::new(),
            port: port.to_string(),
            firmware: None,
            node,
            key: ConsoleKey::derive(&["serial", serial]),
        })
    }

    pub fn key(&self) -> ConsoleKey {
        self.key
    }

    /// The table entry of this console's product id, when it is known.
    pub fn usb_id(&self) -> Option<&'static UsbId> {
        usb_id(self.product_id)
    }

    /// The USB ids the freeze protection should cover for this console, the most useful first.
    pub fn protection_ids(&self) -> Vec<u16> {
        protection_ids(self.product_id)
    }

    /// Name to show: the model, or the USB product name of an untested one.
    pub fn name(&self) -> String {
        match self.model {
            Model::Other if !self.product.is_empty() => self.product.clone(),
            model => model.name().to_string(),
        }
    }

    /// For example `RØDECaster Pro II, multitrack mode, usb 8-1.1`.
    pub fn label(&self) -> String {
        let mode = match self.mode {
            UsbMode::Unknown => String::new(),
            mode => format!(", {} mode", mode.label()),
        };
        let support = match self.support {
            Support::Supported => "",
            Support::CompatibleUntested => ", compatible, untested",
        };
        format!("{}{mode}{support}, usb {}", self.name(), self.port)
    }
}

fn sanitise(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(48).collect::<String>().trim().to_string()
}

/// What the worker does with the consoles it found.
#[derive(Debug, PartialEq, Eq)]
pub enum Choice<'a> {
    Nobody,
    Use(&'a Console),
    /// Several consoles and none is remembered: the user must pick one.
    Ask(Vec<&'a Console>),
}

/// A single console is used. With several, the remembered one is used when present, otherwise
/// the user is asked: writing to the wrong console would be worse than waiting.
pub fn choose(found: &[Console], remembered: Option<ConsoleKey>) -> Choice<'_> {
    match found {
        [] => Choice::Nobody,
        [one] => Choice::Use(one),
        many => match remembered.and_then(|k| many.iter().find(|c| c.key == k)) {
            Some(c) => Choice::Use(c),
            None => Choice::Ask(many.iter().collect()),
        },
    }
}

/// A change in the set of connected consoles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Presence {
    Appeared(Console),
    Disappeared(Console),
    ModeChanged { from: Console, to: Console },
}

/// Differences between two scans, matching consoles by identity.
pub fn diff(old: &[Console], new: &[Console]) -> Vec<Presence> {
    let mut out = Vec::new();
    for o in old {
        match new.iter().find(|n| n.key == o.key) {
            None => out.push(Presence::Disappeared(o.clone())),
            Some(n) if n.product_id != o.product_id => {
                out.push(Presence::ModeChanged { from: o.clone(), to: n.clone() })
            }
            Some(_) => {}
        }
    }
    out.extend(new.iter().filter(|n| old.iter().all(|o| o.key != n.key)).cloned().map(Presence::Appeared));
    out
}

/// The console chosen last time, kept in the state folder so that it is preferred next time.
#[derive(Clone, Debug)]
pub struct Memory {
    file: PathBuf,
}

impl Memory {
    pub fn new(state_dir: &Path) -> Memory {
        Memory { file: state_dir.join("last-console") }
    }

    pub fn load(&self) -> Option<ConsoleKey> {
        ConsoleKey::from_hex(&std::fs::read_to_string(&self.file).ok()?)
    }

    pub fn save(&self, key: ConsoleKey) -> io::Result<()> {
        if let Some(dir) = self.file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&self.file, key.to_hex())
    }
}

/// Keeps a presence watcher alive; dropping it stops the watcher.
pub struct WatchGuard {
    _inner: Box<dyn Send>,
}

impl WatchGuard {
    pub fn new(inner: impl Send + 'static) -> WatchGuard {
        WatchGuard { _inner: Box::new(inner) }
    }
}

/// Callback run, from another thread, when the set of consoles may have changed.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// Where consoles come from: the operating system, or a simulation.
pub trait Bus: Send + Sync {
    /// False on systems that have no implementation.
    fn supported(&self) -> bool {
        true
    }

    /// Every console currently connected, sorted by port.
    fn scan(&self) -> Vec<Console>;

    fn open(&self, console: &Console) -> Result<Box<dyn Transport>, OpenError>;

    /// Runs `wake` whenever a console may have appeared, disappeared or changed permissions,
    /// without polling when the platform can say so.
    fn watch(&self, wake: Wake) -> WatchGuard;

    /// Freeze protection for this console.
    fn protection(&self, console: &Console) -> Protection;

    /// Names of other programs that keep the console open, when the platform can tell.
    fn holders(&self, _console: &Console) -> Vec<String> {
        Vec::new()
    }
}

/// Watcher for platforms without hotplug notifications: rescans every `interval` and wakes only
/// when the set of consoles changed.
pub fn poll_watch(
    interval: Duration,
    scan: impl Fn() -> Vec<Console> + Send + 'static,
    wake: Wake,
) -> WatchGuard {
    let (stop, stopped) = mpsc::channel::<()>();
    let thread = thread::spawn(move || {
        let signature = |list: &[Console]| -> Vec<(ConsoleKey, u16, PathBuf)> {
            list.iter().map(|c| (c.key, c.product_id, c.node.clone())).collect()
        };
        let mut last = signature(&scan());
        while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(interval) {
            let now = signature(&scan());
            if now != last {
                last = now;
                wake();
            }
        }
    });
    WatchGuard::new(PollThread { stop: Some(stop), thread: Some(thread) })
}

struct PollThread {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for PollThread {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The bus of the running system.
pub fn system_bus() -> Arc<dyn Bus> {
    #[cfg(target_os = "linux")]
    {
        Arc::new(crate::transport::hidraw::LinuxBus::system())
    }
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        Arc::new(crate::transport::hid::HidapiBus)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        Arc::new(NoBus)
    }
}

/// Bus of a system without an implementation.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoBus;

impl Bus for NoBus {
    fn supported(&self) -> bool {
        false
    }

    fn scan(&self) -> Vec<Console> {
        Vec::new()
    }

    fn open(&self, _: &Console) -> Result<Box<dyn Transport>, OpenError> {
        Err(OpenError::Gone)
    }

    fn watch(&self, _: Wake) -> WatchGuard {
        WatchGuard::new(())
    }

    fn protection(&self, _: &Console) -> Protection {
        Protection::Unprotected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Descriptor of the Pro II control interface, as read from a real console.
    const PRO_II: [u8; 46] = [
        0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x75, 0x08, 0x15, 0x00, 0x25, 0xff, 0x09, 0x02, 0x85, 0x01,
        0x95, 0x3f, 0x91, 0x02, 0x09, 0x03, 0x85, 0x02, 0x95, 0x3f, 0x81, 0x02, 0x09, 0x04, 0x85, 0x03, 0x95,
        0xff, 0x91, 0x02, 0x09, 0x05, 0x85, 0x04, 0x95, 0xff, 0x81, 0x02, 0xc0,
    ];

    fn candidate<'a>(pid: u16, serial: Option<&'a str>, port: &'a str, node: &'a Path) -> Candidate<'a> {
        Candidate {
            product_id: pid,
            product: "RODECaster Pro II",
            port,
            bcd_device: Some(0x0177),
            serial,
            node,
            interface: Interface::Descriptor(&PRO_II),
        }
    }

    fn console(pid: u16, serial: &str, port: &str) -> Console {
        Console::from_candidate(&candidate(pid, Some(serial), port, Path::new("/dev/hidraw0")))
            .expect("console")
    }

    #[test]
    fn the_pro_ii_descriptor_matches_and_others_do_not() {
        assert!(is_console_descriptor(&PRO_II));
        let keyboard = [0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x85, 0x01, 0xc0];
        assert!(!is_console_descriptor(&keyboard));
        let missing_report = [0x06, 0x00, 0xff, 0x85, 0x01, 0x85, 0x02, 0x85, 0x03];
        assert!(!is_console_descriptor(&missing_report));
        let wrong_page = [0x06, 0x01, 0xff, 0x85, 0x01, 0x85, 0x02, 0x85, 0x03, 0x85, 0x04];
        assert!(!is_console_descriptor(&wrong_page));
        assert!(!is_console_descriptor(&[]));
        assert!(!is_console_descriptor(&[0x06, 0x00]), "truncated items are ignored");
    }

    #[test]
    fn known_ids_give_model_and_mode() {
        let a = console(0x0094, "S1", "8-1.1");
        assert_eq!((a.model, a.mode, a.support), (Model::ProII, UsbMode::Multitrack, Support::Supported));
        let b = console(0x0037, "S1", "8-1.1");
        assert_eq!((b.model, b.mode), (Model::ProII, UsbMode::Standard));
        assert_eq!(a.key(), b.key(), "the same console in its other mode keeps its identity");
        assert_eq!(a.firmware.as_deref(), Some("1.7.7"));
    }

    #[test]
    fn every_duo_id_gives_the_duo_and_its_mode() {
        let expected = [
            (0x0050, UsbMode::Standard),
            (0x0095, UsbMode::Multitrack),
            (0x0093, UsbMode::MultitrackToComputer),
            (0x0079, UsbMode::MultitrackFromComputer),
            (0x0073, UsbMode::LegacyMultitrack),
            (0x004f, UsbMode::LegacyToComputer),
            (0x004e, UsbMode::SecondPort),
        ];
        for (pid, mode) in expected {
            let c = console(pid, "D", "1-1");
            assert_eq!((c.model, c.mode), (Model::Duo, mode), "id {pid:04x}");
            assert_eq!(c.support, Support::CompatibleUntested, "no Duo was ever tried");
            assert_eq!(c.name(), "RØDECaster Duo");
            assert_eq!(c.model.board(), Some(crate::layout::Model::Duo));
        }
        assert!(console(0x0095, "D", "1-1").label().contains("RØDECaster Duo, multitrack mode"));
    }

    #[test]
    fn every_pro_ii_id_gives_the_pro_ii_and_only_two_are_tried() {
        let supported: Vec<u16> =
            USB_IDS.iter().filter(|k| k.support == Support::Supported).map(|k| k.product_id).collect();
        assert_eq!(supported, vec![0x0037, 0x0094]);
        for pid in [0x0026, 0x0030, 0x0072, 0x0078, 0x0092] {
            let c = console(pid, "P", "1-1");
            assert_eq!(c.model, Model::ProII, "id {pid:04x}");
            assert_eq!(c.support, Support::CompatibleUntested);
        }
        assert_eq!(console(0x0092, "P", "1-1").mode, UsbMode::MultitrackToComputer);
        assert_eq!(console(0x0078, "P", "1-1").mode, UsbMode::MultitrackFromComputer);
    }

    #[test]
    fn the_table_is_sorted_without_duplicates_and_each_model_has_every_mode() {
        let ids = known_product_ids();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(ids, sorted);
        for model in [Model::ProII, Model::Duo] {
            let modes: Vec<UsbMode> = USB_IDS.iter().filter(|k| k.model == model).map(|k| k.mode).collect();
            assert_eq!(modes.len(), 7, "{model:?}");
            for mode in [
                UsbMode::Multitrack,
                UsbMode::Standard,
                UsbMode::MultitrackToComputer,
                UsbMode::MultitrackFromComputer,
                UsbMode::LegacyMultitrack,
                UsbMode::LegacyToComputer,
                UsbMode::SecondPort,
            ] {
                assert!(modes.contains(&mode), "{model:?} lacks {mode:?}");
            }
        }
    }

    #[test]
    fn protection_starts_with_the_connected_id_then_the_normal_modes_of_the_model() {
        assert_eq!(protection_ids(0x0094), [0x0094, 0x0037, 0x0092, 0x0078]);
        assert_eq!(protection_ids(0x0092), [0x0092, 0x0037, 0x0078, 0x0094]);
        assert_eq!(protection_ids(0x0050), [0x0050, 0x0093, 0x0079, 0x0095]);
        assert_eq!(protection_ids(0x0095), [0x0095, 0x0050, 0x0093, 0x0079]);
        assert_eq!(protection_ids(0x0026), [0x0037, 0x0092, 0x0078, 0x0094, 0x0026], "second port last");
        assert_eq!(protection_ids(0x004f), [0x0050, 0x0093, 0x0079, 0x0095, 0x004f], "update mode last");
        assert_eq!(protection_ids(0x0abc), [0x0abc]);
        assert_eq!(console(0x0093, "D", "1-1").protection_ids(), protection_ids(0x0093));
    }

    #[test]
    fn several_consoles_put_their_connected_ids_first() {
        assert_eq!(protection_order(&[0x0094]), protection_ids(0x0094));
        assert_eq!(protection_order(&[0x0094, 0x0050])[..4], [0x0094, 0x0050, 0x0037, 0x0093]);
        assert_eq!(protection_order(&[0x0094, 0x0094]), protection_ids(0x0094));
        assert!(protection_order(&[]).is_empty());
    }

    #[test]
    fn a_simulated_duo_is_named_like_a_duo() {
        let c = Console::simulated(0x0095, "D", "1-1", PathBuf::from("/dev/x"));
        assert_eq!((c.model, c.product.as_str()), (Model::Duo, "RODECaster Duo"));
    }

    #[test]
    fn an_unknown_id_needs_the_descriptor_and_is_untested() {
        let node = Path::new("/dev/hidraw3");
        let other = Console::from_candidate(&candidate(0x0ABC, Some("X"), "1-2", node)).expect("other");
        assert_eq!((other.model, other.support), (Model::Other, Support::CompatibleUntested));
        assert!(other.label().contains("compatible, untested"));
        let mut c = candidate(0x0ABC, Some("X"), "1-2", node);
        c.interface = Interface::Unreadable;
        assert!(Console::from_candidate(&c).is_none(), "never by id alone");
        c.interface = Interface::Descriptor(&[0x05, 0x01]);
        assert!(Console::from_candidate(&c).is_none());
        c.interface = Interface::UsagePage(VENDOR_PAGE);
        assert!(Console::from_candidate(&c).is_some());
    }

    #[test]
    fn a_known_id_with_a_foreign_interface_is_refused() {
        let mut c = candidate(0x0094, Some("S"), "1-1", Path::new("/dev/hidraw1"));
        c.interface = Interface::Descriptor(&[0x05, 0x01, 0x09, 0x06]);
        assert!(Console::from_candidate(&c).is_none());
        c.interface = Interface::Unreadable;
        assert!(Console::from_candidate(&c).is_some(), "a known id whose descriptor cannot be read is kept");
    }

    #[test]
    fn identity_never_shows_the_serial() {
        let c = console(0x0094, "GV0123456", "8-1.1");
        let shown = format!("{c:?} {} {} {:?}", c.label(), c.name(), c.key());
        assert!(!shown.contains("GV0123456"));
        assert!(!c.key().to_hex().contains("GV0123456"));
    }

    #[test]
    fn without_a_serial_the_port_identifies_the_console() {
        let node = Path::new("/dev/hidraw0");
        let a = Console::from_candidate(&candidate(0x0094, None, "1-2", node)).expect("a");
        let b = Console::from_candidate(&candidate(0x0094, None, "1-3", node)).expect("b");
        assert_ne!(a.key(), b.key());
    }

    #[test]
    fn firmware_comes_from_bcd() {
        assert_eq!(firmware_from_bcd(0x0177).as_deref(), Some("1.7.7"));
        assert_eq!(firmware_from_bcd(0x1203).as_deref(), Some("12.0.3"));
        assert_eq!(firmware_from_bcd(0x01a7), None);
    }

    #[test]
    fn one_console_is_used_and_several_need_a_choice() {
        let a = console(0x0094, "A", "1-1");
        let b = console(0x0094, "B", "1-2");
        assert_eq!(choose(&[], None), Choice::Nobody);
        assert_eq!(choose(std::slice::from_ref(&a), Some(b.key())), Choice::Use(&a));
        let both = [a.clone(), b.clone()];
        assert_eq!(choose(&both, None), Choice::Ask(vec![&both[0], &both[1]]));
        assert_eq!(choose(&both, Some(b.key())), Choice::Use(&both[1]));
        let stranger = console(0x0094, "C", "1-3");
        assert!(matches!(choose(&both, Some(stranger.key())), Choice::Ask(_)));
    }

    #[test]
    fn presence_differences() {
        let a = console(0x0094, "A", "1-1");
        let a_other_mode = console(0x0037, "A", "1-1");
        let b = console(0x0094, "B", "1-2");
        assert_eq!(diff(&[], std::slice::from_ref(&a)), vec![Presence::Appeared(a.clone())]);
        assert_eq!(diff(std::slice::from_ref(&a), &[]), vec![Presence::Disappeared(a.clone())]);
        assert_eq!(
            diff(std::slice::from_ref(&a), std::slice::from_ref(&a_other_mode)),
            vec![Presence::ModeChanged { from: a.clone(), to: a_other_mode }]
        );
        assert!(diff(std::slice::from_ref(&a), std::slice::from_ref(&a)).is_empty());
        let moved = console(0x0094, "A", "1-4");
        assert!(
            diff(std::slice::from_ref(&a), std::slice::from_ref(&moved)).is_empty(),
            "another port is the same console"
        );
        assert_eq!(diff(std::slice::from_ref(&a), &[b.clone()]).len(), 2);
    }

    #[test]
    fn the_remembered_console_survives_a_restart() {
        let dir = tempfile::tempdir().expect("dir");
        let memory = Memory::new(&dir.path().join("state"));
        assert_eq!(memory.load(), None);
        let c = console(0x0094, "A", "1-1");
        memory.save(c.key()).expect("save");
        assert_eq!(memory.load(), Some(c.key()));
        std::fs::write(dir.path().join("state/last-console"), "not hex").expect("write");
        assert_eq!(memory.load(), None);
    }

    #[test]
    fn polling_watch_wakes_only_on_change() {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let present = Arc::new(Mutex::new(Vec::<Console>::new()));
        let woken = Arc::new(AtomicUsize::new(0));
        let p = present.clone();
        let w = woken.clone();
        let guard = poll_watch(
            Duration::from_millis(5),
            move || p.lock().map(|l| l.clone()).unwrap_or_default(),
            Arc::new(move || {
                w.fetch_add(1, Ordering::SeqCst);
            }),
        );
        thread::sleep(Duration::from_millis(40));
        assert_eq!(woken.load(Ordering::SeqCst), 0);
        if let Ok(mut list) = present.lock() {
            list.push(console(0x0094, "A", "1-1"));
        }
        thread::sleep(Duration::from_millis(60));
        assert_eq!(woken.load(Ordering::SeqCst), 1);
        drop(guard);
    }
}
