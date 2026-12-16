//! The freeze guard: a small program that keeps one console from freezing.
//!
//! `openstentor-guard /dev/hidrawN` opens the control interface of a console read-only and reads it
//! until the console is unplugged, throwing every report away. It never writes. The kernel polls
//! the console as long as one program has the interface open, and gives each program its own copy of
//! every report, so the guard takes nothing from the application (`drivers/hid/hidraw.c`,
//! `hidraw_open` and `hidraw_report_event`).
//!
//! The application must know that a guard is there for the very console it opens. While it reads, the
//! guard holds a lock on [`STATE_DIR`]`/hidrawN/console`, where it wrote which plug it listens to. The
//! system releases the lock when the guard ends, however it ends, and the name of a plug is never used
//! twice: [`Roots::is_guarded`] cannot take an old file for a guard.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use openstentor_protocol::usb::REPORT_SIZE;

use crate::discovery::{VENDOR_ID, is_console_descriptor};
use crate::transport::hidraw::hid_ids;

pub const PROGRAM: &str = "openstentor-guard";

/// Where a guard says which console it listens to.
pub const STATE_DIR: &str = "/run/openstentor-guard";

const STATE_FILE: &str = "console";
const UNIT: &str = "openstentor-guard@.service";
const UNIT_DIRS: [&str; 5] = [
    "/etc/systemd/system",
    "/run/systemd/system",
    "/usr/local/lib/systemd/system",
    "/usr/lib/systemd/system",
    "/lib/systemd/system",
];

/// What hidraw answers to a read once the device is unplugged (`EIO`).
const UNPLUGGED: i32 = 5;

/// Why a guard stopped without an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Unplugged,
    /// The device is not the control interface of a console. It was not opened.
    NotAConsole,
}

/// The folders the guard and the application look at; tests give others.
#[derive(Clone, Debug)]
pub struct Roots {
    sys: PathBuf,
    dev: PathBuf,
    state: PathBuf,
}

impl Default for Roots {
    fn default() -> Self {
        Roots::at("/sys", "/dev", STATE_DIR)
    }
}

impl Roots {
    pub fn at(sys: impl Into<PathBuf>, dev: impl Into<PathBuf>, state: impl Into<PathBuf>) -> Roots {
        Roots { sys: sys.into(), dev: dev.into(), state: state.into() }
    }

    /// The HID device behind a `hidrawN` node.
    fn device(&self, name: &str) -> io::Result<PathBuf> {
        fs::canonicalize(self.sys.join("class/hidraw").join(name).join("device"))
    }

    /// The name the kernel gave this plug, such as `0003:19F7:0094.000D`. Its last number goes up at
    /// each plug.
    fn plug(&self, name: &str) -> io::Result<String> {
        let device = self.device(name)?;
        let plug = device.file_name().ok_or(io::ErrorKind::NotFound)?;
        Ok(plug.to_string_lossy().into_owned())
    }

    fn is_console(&self, name: &str) -> io::Result<bool> {
        let device = self.device(name)?;
        let ids = hid_ids(&fs::read_to_string(device.join("uevent"))?);
        Ok(ids.is_some_and(|(vendor, _)| vendor == VENDOR_ID)
            && is_console_descriptor(&fs::read(device.join("report_descriptor"))?))
    }

    /// True while a guard listens to the console that is on `node` now.
    pub fn is_guarded(&self, node: &Path) -> bool {
        let Some(name) = node_name(node) else { return false };
        let Ok(mut state) = File::open(self.state.join(name).join(STATE_FILE)) else { return false };
        if !matches!(state.try_lock_shared(), Err(TryLockError::WouldBlock)) {
            return false;
        }
        let mut guarded = String::new();
        state.read_to_string(&mut guarded).is_ok() && self.plug(name).is_ok_and(|now| now == guarded)
    }

    /// Listens to the console on `node` until it is unplugged. `ready` runs once it is protected.
    /// Nothing else than a `hidrawN` device of a console can be opened.
    pub fn guard(&self, node: &Path, ready: impl FnOnce()) -> io::Result<Ended> {
        let name = node_name(node)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path must be /dev/hidrawN"))?;
        let plug = self.plug(name)?;
        if !self.is_console(name)? {
            return Ok(Ended::NotAConsole);
        }
        let console = File::open(self.dev.join(name))?;
        if self.plug(name)? != plug {
            return Err(io::Error::other("another device took this place while it was opened"));
        }
        let _state = self.announce(name, &plug)?;
        ready();
        drain(console)
    }

    /// Writes which plug is guarded and returns the file, locked as long as it is kept.
    fn announce(&self, name: &str, plug: &str) -> io::Result<File> {
        let dir = self.state.join(name);
        fs::create_dir_all(&dir)?;
        let mut state =
            OpenOptions::new().write(true).create(true).truncate(false).open(dir.join(STATE_FILE))?;
        state.lock()?;
        state.set_len(0)?;
        state.write_all(plug.as_bytes())?;
        Ok(state)
    }
}

/// `hidrawN` from a node path, and nothing else.
fn node_name(node: &Path) -> Option<&str> {
    let name = node.file_name()?.to_str()?;
    let number = name.strip_prefix("hidraw")?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some(name)
}

fn drain(mut console: impl Read) -> io::Result<Ended> {
    let mut report = [0u8; REPORT_SIZE];
    loop {
        match console.read(&mut report) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) if e.raw_os_error() == Some(UNPLUGGED) => return Ok(Ended::Unplugged),
            Err(e) => return Err(e),
        }
    }
}

/// True when systemd can start a guard here: the unit is there and is not masked. It says nothing
/// about a console: see [`Roots::is_guarded`].
pub fn is_installed() -> bool {
    let unit = UNIT_DIRS.iter().map(|d| Path::new(d).join(UNIT)).find(|p| p.symlink_metadata().is_ok());
    Path::new("/run/systemd/system").is_dir()
        && unit.and_then(|p| fs::canonicalize(p).ok()).is_some_and(|p| p != Path::new("/dev/null"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::os::unix::fs::symlink;

    const CONSOLE: [u8; 46] = [
        0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x75, 0x08, 0x15, 0x00, 0x25, 0xff, 0x09, 0x02, 0x85, 0x01,
        0x95, 0x3f, 0x91, 0x02, 0x09, 0x03, 0x85, 0x02, 0x95, 0x3f, 0x81, 0x02, 0x09, 0x04, 0x85, 0x03, 0x95,
        0xff, 0x91, 0x02, 0x09, 0x05, 0x85, 0x04, 0x95, 0xff, 0x81, 0x02, 0xc0,
    ];

    struct Computer {
        dir: tempfile::TempDir,
    }

    impl Computer {
        fn new() -> Computer {
            Computer { dir: tempfile::tempdir().expect("dir") }
        }

        fn roots(&self) -> Roots {
            Roots::at(self.dir.path().join("sys"), self.dir.path(), self.dir.path().join("run"))
        }

        /// Plugs a device and returns its node, a file that holds two reports.
        fn plug(&self, name: &str, plug: &str, descriptor: &[u8]) -> PathBuf {
            let hid = self.dir.path().join("sys/devices").join(plug);
            fs::create_dir_all(&hid).expect("device");
            let ids = plug[5..].split_once('.').expect("number").0;
            fs::write(hid.join("uevent"), format!("HID_ID=0003:0000{}\n", ids.replace(':', ":0000")))
                .expect("uevent");
            fs::write(hid.join("report_descriptor"), descriptor).expect("descriptor");
            let class = self.dir.path().join("sys/class/hidraw").join(name);
            fs::create_dir_all(&class).expect("class");
            let link = class.join("device");
            if link.is_symlink() {
                fs::remove_file(&link).expect("old link");
            }
            symlink(&hid, &link).expect("link");
            let node = self.dir.path().join(name);
            fs::write(&node, [0u8; 2 * REPORT_SIZE]).expect("node");
            node
        }
    }

    fn not_ready() {
        panic!("this device must not be guarded");
    }

    /// Gives reports, then an error.
    struct Device {
        reports: usize,
        end: i32,
    }

    impl Read for Device {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.reports == 0 {
                return Err(io::Error::from_raw_os_error(self.end));
            }
            self.reports -= 1;
            buffer.fill(4);
            Ok(buffer.len())
        }
    }

    #[test]
    fn it_reads_until_the_console_is_unplugged() {
        assert_eq!(drain(Device { reports: 1000, end: UNPLUGGED }).expect("end"), Ended::Unplugged);
        assert!(drain(Device { reports: 3, end: 19 }).is_err(), "any other error starts it again");
        assert!(drain(io::empty()).is_err());
    }

    #[test]
    fn a_console_is_guarded_only_while_the_guard_runs() {
        let computer = Computer::new();
        let roots = computer.roots();
        let node = computer.plug("hidraw12", "0003:19F7:0094.000D", &CONSOLE);
        assert!(!roots.is_guarded(&node));
        let seen = Cell::new(false);
        let ended = roots.guard(&node, || seen.set(roots.is_guarded(&node)));
        assert!(seen.get(), "guarded as soon as the guard is ready");
        assert!(ended.is_err(), "a file ends, a console does not");
        assert!(!roots.is_guarded(&node), "the file that is left proves nothing");
    }

    #[test]
    fn the_guard_of_another_plug_or_another_console_does_not_count() {
        let computer = Computer::new();
        let roots = computer.roots();
        let node = computer.plug("hidraw12", "0003:19F7:0094.000D", &CONSOLE);
        let other = computer.plug("hidraw5", "0003:19F7:0095.000E", &CONSOLE);
        let _state = roots.announce("hidraw12", "0003:19F7:0094.000D").expect("state");
        assert!(roots.is_guarded(&node));
        assert!(!roots.is_guarded(&other));
        computer.plug("hidraw12", "0003:19F7:0037.000F", &CONSOLE);
        assert!(!roots.is_guarded(&node), "the same node after a USB mode change");
    }

    #[test]
    fn two_consoles_have_a_guard_each() {
        let computer = Computer::new();
        let roots = computer.roots();
        let nodes = [
            computer.plug("hidraw12", "0003:19F7:0094.000D", &CONSOLE),
            computer.plug("hidraw5", "0003:19F7:0095.000E", &CONSOLE),
        ];
        let first = roots.announce("hidraw12", "0003:19F7:0094.000D").expect("state");
        let _second = roots.announce("hidraw5", "0003:19F7:0095.000E").expect("state");
        assert!(nodes.iter().all(|n| roots.is_guarded(n)));
        drop(first);
        assert!(!roots.is_guarded(&nodes[0]) && roots.is_guarded(&nodes[1]));
    }

    #[test]
    fn another_device_is_never_opened() {
        let computer = Computer::new();
        let roots = computer.roots();
        let microphone = computer.plug("hidraw1", "0003:19F7:0003.0001", &[0x05, 0x01, 0x09, 0x06]);
        fs::remove_file(&microphone).expect("node");
        assert_eq!(roots.guard(&microphone, not_ready).expect("end"), Ended::NotAConsole);
        let keyboard = computer.plug("hidraw2", "0003:046D:C08B.0002", &CONSOLE);
        fs::remove_file(&keyboard).expect("node");
        assert_eq!(roots.guard(&keyboard, not_ready).expect("end"), Ended::NotAConsole);
        assert!(roots.guard(Path::new("/dev/sda"), not_ready).is_err());
        assert!(roots.guard(Path::new("/dev/hidraw"), not_ready).is_err());
        assert!(roots.guard(Path::new("/dev/hidraw9"), not_ready).is_err(), "nothing is plugged there");
    }
}
