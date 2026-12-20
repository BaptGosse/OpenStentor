//! macOS: IOKit through `hidapi`, `diskutil` and `system_profiler` for the console's storage.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use super::volumes::{self, Found, UsbDisk, VolumeStorage, VolumeSystem};
use crate::discovery::{Bus, Console};
use crate::place::{Owner, Place, Thing};
use crate::safety::{BootEnv, Protection};
use crate::transfer::{Error, Storage, VolumeKind};

pub use super::unix::{free_space, volume_mark};

pub const BUSY_CODES: &[i32] = &[16];

/// No such file, I/O error, no such device or address, no such device, shut down, protocol error.
pub const GONE_CODES: &[i32] = &[2, 5, 6, 19, 58, 100];
pub const HAS_BOOT_PROTECTION: bool = false;
pub const HAS_ACCESS_RULE: bool = false;

pub fn bus() -> Arc<dyn Bus> {
    Arc::new(crate::transport::hid::HidapiBus)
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

/// The console's volume reached through `diskutil`, whose property lists `plutil` turns to JSON.
struct Diskutil;

const DISKUTIL: &str = "/usr/sbin/diskutil";
const PLUTIL: &str = "/usr/bin/plutil";
const SYSTEM_PROFILER: &str = "/usr/sbin/system_profiler";

fn failed(tool: &str, detail: &dyn std::fmt::Display) -> Error {
    Error::Command(format!("{tool} failed: {detail}"))
}

fn diskutil(args: &[&str]) -> Result<String, Error> {
    let output = Command::new(DISKUTIL)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| failed("diskutil", &e))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(failed("diskutil", &detail.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn diskutil_json(args: &[&str]) -> Result<serde_json::Value, Error> {
    let mut child = Command::new(DISKUTIL)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| failed("diskutil", &e))?;
    let plist = child.stdout.take().ok_or_else(|| failed("diskutil", &"no output"))?;
    let output = Command::new(PLUTIL)
        .args(["-convert", "json", "-o", "-", "-"])
        .stdin(Stdio::from(plist))
        .output()
        .map_err(|e| failed("plutil", &e))?;
    let _ = child.wait();
    serde_json::from_slice(&output.stdout).map_err(|e| failed("diskutil", &e))
}

/// Which USB device holds each disk; empty when the system does not say.
fn usb_disks() -> Vec<UsbDisk> {
    let output =
        Command::new(SYSTEM_PROFILER).args(["SPUSBDataType", "-json"]).stdin(Stdio::null()).output().ok();
    let json = output.and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or_default();
    volumes::from_system_profiler(&json)
}

impl VolumeSystem for Diskutil {
    const TRIED_WITH_SEVERAL: bool = false;

    fn find(&self) -> Result<Vec<Found>, Error> {
        let list = diskutil_json(&["list", "-plist", "external"])?;
        let mut found = Vec::new();
        let mut unread = Vec::new();
        for (disk, filesystems) in volumes::from_diskutil_list(&list) {
            let Ok(facts) = diskutil_json(&["info", "-plist", &disk]) else {
                unread.push(disk);
                continue;
            };
            for device in filesystems {
                match diskutil_json(&["info", "-plist", &device]) {
                    Ok(volume) => {
                        found.extend(volumes::from_diskutil_info(&facts, &volume).map(|f| (disk.clone(), f)))
                    }
                    Err(_) => unread.push(disk.clone()),
                }
            }
        }
        if !unread.is_empty() {
            let now = volumes::from_diskutil_list(&diskutil_json(&["list", "-plist", "external"])?);
            if let Some((disk, _)) = now.into_iter().find(|(disk, _)| unread.contains(disk)) {
                return Err(failed("diskutil", &format!("nothing is known about {disk}")));
            }
        }
        let known = if found.is_empty() { Vec::new() } else { usb_disks() };
        let held = |(disk, volume): (String, Found)| match known.iter().find(|k| k.disk == disk) {
            Some(k) => Found { usb: k.usb, place: k.place.clone(), ..volume },
            None => volume,
        };
        Ok(found.into_iter().map(held).collect())
    }

    fn mount(&self, device: &str, read_only: bool) -> Result<(), Error> {
        let args: &[&str] = if read_only { &["mount", "readOnly", device] } else { &["mount", device] };
        diskutil(args).map(|_| ())
    }

    fn release(&self, volume: &Found) -> Result<(), Error> {
        diskutil(&["unmount", &volume.device]).map(|_| ())
    }

    fn eject(&self, volume: &Found) -> Result<(), Error> {
        let disk = crate::cardcare::whole_disk(&volume.device)
            .ok_or_else(|| failed("diskutil", &format!("cannot tell which disk holds {}", volume.device)))?;
        diskutil(&["eject", &disk]).map(|_| ()).map_err(|e| {
            let holder = match &e {
                Error::Command(why) => crate::cardcare::diskutil_dissent(why),
                _ => None,
            };
            match holder {
                Some(program) => Error::Refused(crate::cardcare::busy_text(&[program])),
                None => e,
            }
        })
    }
}

pub fn storage(owner: &Owner, kind: VolumeKind, read_only: bool) -> Box<dyn Storage> {
    Box::new(VolumeStorage::new(Diskutil, owner.clone(), kind, read_only))
}

/// Where the open device is on the USB bus.
pub fn console_place(device: &hidapi::HidDevice) -> Option<Place> {
    device.get_location_id().ok().and_then(Place::at_location)
}

/// The port to show for a console: its place on the bus.
pub fn port_name(place: Option<&Place>) -> Option<&str> {
    place.map(Place::device)
}

/// The sound device whose Core Audio identifier is `uid`, as `console` may claim it. The identifier of
/// a USB sound card holds its serial number or its location, between colons:
/// `AppleUSBAudioEngine:RODE:RODECaster Pro II:14110000:1`.
pub fn sound_thing(uid: &str, console: &Console) -> Thing {
    let parts = || uid.split(':').map(str::trim).filter(|p| !p.is_empty());
    let place = if parts().any(|p| console.has_serial(p)) {
        console.place.clone()
    } else {
        parts()
            .filter(|p| p.len() >= 7)
            .filter_map(|p| u32::from_str_radix(p, 16).ok())
            .find_map(Place::at_location)
    };
    Thing::at(place)
}

pub fn program_file(name: &str) -> PathBuf {
    PathBuf::from(name)
}

/// Applications opened from the Finder only see the system's own folders in `PATH`.
pub fn program_dirs() -> Vec<PathBuf> {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    beside
        .into_iter()
        .chain(["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin", "/usr/bin"].map(PathBuf::from))
        .collect()
}

pub fn quiet(_command: &mut Command) {}

pub fn install_hint(tool: &str) -> Option<&'static str> {
    match tool {
        "ffmpeg" | "ffprobe" => Some("with Homebrew: brew install ffmpeg"),
        _ => None,
    }
}

pub fn uptime() -> Option<Duration> {
    None
}

fn tool_line(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).stdin(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (output.status.success() && !text.is_empty()).then_some(text)
}

pub fn os_name() -> String {
    match tool_line("/usr/bin/sw_vers", &["-productVersion"]) {
        Some(version) => format!("macOS {version}"),
        None => "macOS".into(),
    }
}

pub fn kernel_release() -> String {
    tool_line("/usr/bin/uname", &["-r"]).unwrap_or_default()
}

pub fn host_name() -> Option<String> {
    tool_line("/bin/hostname", &[])
}
