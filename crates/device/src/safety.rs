//! Freeze protection.
//!
//! Once a session is open, the console waits for each of its updates to be read. If nothing reads
//! any more (for example when the last program closes the HID device), it blocks on its next
//! update: faders and mutes stop responding until it is restarted or unplugged. The kernel quirk
//! `HID_QUIRK_ALWAYS_POLL` keeps the device drained.

use std::path::Path;

/// Kernel parameter that enables the quirk for the multitrack (0x0094) and stereo (0x0037) modes.
pub const KERNEL_PARAMETER: &str = "usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    /// The always-poll quirk is active: closing the device is always safe.
    KernelQuirk,
    /// Another process keeps the device open, so it stays drained when we close it.
    SharedReader,
    /// Closing the device after opening a session may freeze the console.
    Unprotected,
}

impl Protection {
    pub fn is_safe(self) -> bool {
        !matches!(self, Protection::Unprotected)
    }
}

#[cfg(target_os = "linux")]
pub fn check(hid: &Path) -> Protection {
    if quirk_active() {
        Protection::KernelQuirk
    } else if other_reader(hid) {
        Protection::SharedReader
    } else {
        Protection::Unprotected
    }
}

#[cfg(not(target_os = "linux"))]
pub fn check(_hid: &Path) -> Protection {
    Protection::Unprotected
}

#[cfg(target_os = "linux")]
fn quirk_active() -> bool {
    std::fs::read_to_string("/sys/module/usbhid/parameters/quirks")
        .is_ok_and(|q| q.to_ascii_lowercase().contains("0x19f7:0x0094"))
}

#[cfg(target_os = "linux")]
fn other_reader(hid: &Path) -> bool {
    use std::fs;
    let me = std::process::id().to_string();
    let Ok(target) = fs::canonicalize(hid) else { return false };
    let Ok(procs) = fs::read_dir("/proc") else { return false };
    procs.flatten().filter(|p| p.file_name().to_string_lossy() != me).any(|p| {
        fs::read_dir(p.path().join("fd"))
            .is_ok_and(|fds| fds.flatten().any(|fd| fs::read_link(fd.path()).is_ok_and(|l| l == target)))
    })
}
