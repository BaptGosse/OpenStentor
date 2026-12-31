//! Linux: hidraw, sysfs, procfs, udisks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use crate::discovery::Bus;
use crate::freeze_guard::{self, Roots};
use crate::place::Owner;
use crate::quirks;
use crate::safety::{self, BootEnv, Protection};
use crate::sdcard::SdCard;
use crate::transfer::{Storage, Udisks, VolumeKind};

pub use super::unix::{free_space, volume_mark};

pub const BUSY_CODES: &[i32] = &[16];

/// No such file, I/O error, no such device or address, no such device, protocol error, shut down.
pub const GONE_CODES: &[i32] = &[2, 5, 6, 19, 71, 108];

/// Whether the console stops when nothing reads it, and a boot parameter prevents it.
pub const HAS_BOOT_PROTECTION: bool = true;

/// Whether a udev rule gives the user access to the console.
pub const HAS_ACCESS_RULE: bool = true;

pub fn bus() -> Arc<dyn Bus> {
    Arc::new(crate::transport::hidraw::LinuxBus::system())
}

/// What the kernel holds, whatever the boot configuration says.
pub fn running_quirks() -> String {
    fs::read_to_string("/sys/module/usbhid/parameters/quirks").unwrap_or_default()
}

pub fn protection(product_id: u16, node: &Path) -> Protection {
    let quirks = running_quirks();
    let listed = safety::quirk_listed(&quirks, product_id);
    if listed && safety::missing_ids(&quirks, product_id).is_empty() {
        Protection::KernelQuirk
    } else if Roots::default().is_guarded(node) {
        Protection::Guarded
    } else if listed {
        Protection::Incomplete
    } else if freeze_guard::is_installed() {
        Protection::GuardStopped
    } else if !holders(node).is_empty() {
        Protection::SharedReader
    } else {
        Protection::Unprotected
    }
}

/// Names of the other processes that keep `node` open. The freeze guard, which is meant to, is left
/// out; `/proc` cuts names to 15 characters.
pub fn holders(node: &Path) -> Vec<String> {
    let me = std::process::id().to_string();
    let Ok(target) = fs::canonicalize(node) else { return Vec::new() };
    let Ok(procs) = fs::read_dir("/proc") else { return Vec::new() };
    let mut names: Vec<String> = procs
        .flatten()
        .filter(|p| {
            let name = p.file_name().to_string_lossy().into_owned();
            name != me && name.bytes().all(|b| b.is_ascii_digit())
        })
        .filter(|p| {
            fs::read_dir(p.path().join("fd"))
                .is_ok_and(|fds| fds.flatten().any(|fd| fs::read_link(fd.path()).is_ok_and(|l| l == target)))
        })
        .filter_map(|p| fs::read_to_string(p.path().join("comm")).ok())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.starts_with("openstentor-guar"))
        .collect();
    names.sort();
    names.dedup();
    names
}

pub fn boot_env() -> BootEnv {
    let tool = |name: &str| {
        ["/usr/sbin", "/usr/bin", "/sbin", "/bin"].iter().any(|d| Path::new(d).join(name).exists())
    };
    BootEnv {
        ostree: Path::new("/run/ostree-booted").exists(),
        efi_loader: loader_info(),
        grubby: tool("grubby"),
        kernelstub: tool("kernelstub"),
        update_grub: tool("update-grub"),
        grub2_mkconfig: tool("grub2-mkconfig"),
        grub_mkconfig: tool("grub-mkconfig"),
        grub_defaults: Path::new("/etc/default/grub").exists(),
        kernel_cmdline_file: Path::new("/etc/kernel/cmdline").exists(),
        grub_cfg: ["/boot/grub2/grub.cfg", "/boot/grub/grub.cfg", "/boot/efi/EFI/fedora/grub.cfg"]
            .iter()
            .find(|p| Path::new(p).exists())
            .map(|p| p.to_string()),
        lines: quirks::boot_lines(),
    }
}

/// `LoaderInfo` EFI variable: four attribute bytes then UTF-16 text.
fn loader_info() -> Option<String> {
    let bytes = fs::read("/sys/firmware/efi/efivars/LoaderInfo-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f").ok()?;
    let units: Vec<u16> = bytes.get(4..)?.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    Some(String::from_utf16_lossy(&units).trim_end_matches('\0').to_string())
}

pub fn storage(owner: &Owner, kind: VolumeKind, read_only: bool) -> Box<dyn Storage> {
    match kind {
        VolumeKind::PadStorage => Box::new(Udisks::new(owner.clone(), read_only)),
        VolumeKind::SdCard => Box::new(SdCard::new(owner.clone())),
    }
}

pub fn program_file(name: &str) -> PathBuf {
    PathBuf::from(name)
}

pub fn program_dirs() -> Vec<PathBuf> {
    Vec::new()
}

pub fn quiet(_command: &mut Command) {}

/// How to install a helper program on this system.
pub fn install_hint(tool: &str) -> Option<&'static str> {
    match tool {
        "ffmpeg" | "ffprobe" => Some(
            "Fedora: sudo dnf install ffmpeg-free, Debian and Ubuntu: sudo apt install ffmpeg, Arch: sudo \
             pacman -S ffmpeg, Alpine: sudo apk add ffmpeg",
        ),
        _ => None,
    }
}

/// Time since the computer started, the time asleep included.
pub fn uptime() -> Option<Duration> {
    let text = fs::read_to_string("/proc/uptime").ok()?;
    let seconds = text.split_whitespace().next()?.parse::<f64>().ok()?;
    (seconds.is_finite() && seconds >= 0.0).then(|| Duration::from_secs_f64(seconds))
}

pub fn os_name() -> String {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let value = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
            .map(|v| v.trim().trim_matches('"').to_string())
    };
    value("PRETTY_NAME").or_else(|| value("NAME")).unwrap_or_else(|| "Linux".into())
}

pub fn kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease").map(|t| t.trim().to_string()).unwrap_or_default()
}

pub fn host_name() -> Option<String> {
    fs::read_to_string("/proc/sys/kernel/hostname").ok().map(|t| t.trim().to_string())
}
