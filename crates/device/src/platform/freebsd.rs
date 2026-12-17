//! FreeBSD: `hidraw(4)` through the device tree, and the pad storage of the console when the system
//! or the user has mounted it.
//!
//! The freeze protection of the Linux kernel does not exist here. The console is read from the first
//! connection until it is unplugged or OpenStentor quits, the way it is on Windows and macOS.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use openstentor_i18n::{tr, tr_noop};

use super::volumes::{self, Found, VolumeStorage, VolumeSystem};
use crate::discovery::Bus;
use crate::place::Owner;
use crate::safety::{BootEnv, Protection};
use crate::transfer::{Error, Storage, Volume, VolumeKind};

pub use super::unix::{free_space, volume_mark};

/// Device busy.
pub const BUSY_CODES: &[i32] = &[16];

/// No such file, input/output error, no such device or address, operation not supported by device.
pub const GONE_CODES: &[i32] = &[2, 5, 6, 19];
pub const HAS_BOOT_PROTECTION: bool = false;
pub const HAS_ACCESS_RULE: bool = false;

pub fn bus() -> Arc<dyn Bus> {
    Arc::new(crate::transport::bsd::FreeBsdBus::system())
}

pub fn running_quirks() -> String {
    String::new()
}

pub fn protection(_product_id: u16, _node: &Path) -> Protection {
    Protection::HeldOpen
}

pub fn holders(_node: &Path) -> Vec<String> {
    Vec::new()
}

pub fn boot_env() -> BootEnv {
    BootEnv::default()
}

const GEOM: &str = "/sbin/geom";
const MOUNT: &str = "/sbin/mount";
const UMOUNT: &str = "/sbin/umount";

fn run(program: &str, args: &[&str]) -> Result<String, Error> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Error::Command(tr!("cannot run {program}: {error}", program = program, error = e)))?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(Error::Command(tr!("{program} failed: {error}", program = program, error = why.trim())));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The console's pad storage among the mounted filesystems. OpenStentor never mounts a disk and
/// never formats one: the user or the desktop mounts it, and OpenStentor only unmounts what it was
/// given, so that the console can take it back.
struct Mounted;

impl VolumeSystem for Mounted {
    const TRIED_WITH_SEVERAL: bool = false;

    fn find(&self) -> Result<Vec<Found>, Error> {
        let disks = volumes::from_geom_disks(&run(GEOM, &["disk", "list"])?);
        Ok(volumes::from_mount_list(&run(MOUNT, &["-p"])?, &disks))
    }

    fn mount(&self, device: &str, _read_only: bool) -> Result<(), Error> {
        Err(Error::Command(tr!("{device} is not mounted: mount it, then try again", device = device)))
    }

    fn release(&self, volume: &Found) -> Result<(), Error> {
        let Some(mount) = volume.mount.as_deref() else { return Ok(()) };
        let path = mount.to_string_lossy();
        run(UMOUNT, &[path.as_ref()]).map(|_| ())
    }
}

/// The pad storage, with the advice that FreeBSD needs when it did not appear mounted.
struct ByHand(VolumeStorage<Mounted>);

impl Storage for ByHand {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, Error> {
        self.0.attach(timeout, cancelled).map_err(|e| match e {
            Error::VolumeNotFound => Error::Command(tr!(
                "the console's storage is not mounted. OpenStentor does not mount disks: mount it, for example with mount -t msdosfs /dev/da0s1 /mnt as root, or let your desktop do it, then try again"
            )),
            other => other,
        })
    }

    fn detach(&mut self) -> Result<(), Error> {
        self.0.detach()
    }

    fn release(&mut self) -> Result<(), Error> {
        self.0.release()
    }
}

/// The SD card is an exFAT volume, which FreeBSD only reads through a program of its ports and
/// which says nothing of its label: it is not offered.
struct NoCard;

const NO_CARD: &str = tr_noop!("reaching the console's SD card is not available on this system");

impl Storage for NoCard {
    fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<Volume, Error> {
        Err(Error::Unsupported(NO_CARD))
    }

    fn detach(&mut self) -> Result<(), Error> {
        Ok(())
    }

    fn release(&mut self) -> Result<(), Error> {
        Err(Error::Unsupported(NO_CARD))
    }
}

pub fn storage(owner: &Owner, kind: VolumeKind, read_only: bool) -> Box<dyn Storage> {
    match kind {
        VolumeKind::PadStorage => {
            Box::new(ByHand(VolumeStorage::new(Mounted, owner.clone(), kind, read_only)))
        }
        VolumeKind::SdCard => Box::new(NoCard),
    }
}

pub fn program_file(name: &str) -> PathBuf {
    PathBuf::from(name)
}

pub fn program_dirs() -> Vec<PathBuf> {
    vec!["/usr/local/bin".into()]
}

pub fn quiet(_command: &mut Command) {}

pub fn install_hint(tool: &str) -> Option<&'static str> {
    match tool {
        "ffmpeg" | "ffprobe" => Some("with pkg: pkg install ffmpeg"),
        _ => None,
    }
}

pub fn uptime() -> Option<Duration> {
    None
}

fn tool_line(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (output.status.success() && !text.is_empty()).then_some(text)
}

pub fn os_name() -> String {
    match tool_line("/usr/bin/uname", &["-sr"]) {
        Some(name) => name,
        None => "FreeBSD".into(),
    }
}

pub fn kernel_release() -> String {
    tool_line("/usr/bin/uname", &["-r"]).unwrap_or_default()
}

pub fn host_name() -> Option<String> {
    tool_line("/bin/hostname", &[])
}
