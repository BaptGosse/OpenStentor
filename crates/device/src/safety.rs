//! Freeze protection.
//!
//! Once a session is open, the console waits for each of its updates to be read. If nothing reads
//! any more (for example when the last program closes the HID device), it blocks on its next
//! update: faders and mutes stop responding until it is restarted or unplugged. The kernel quirk
//! `HID_QUIRK_ALWAYS_POLL` keeps the device drained.
//!
//! This module checks the protection and works out, for the detected boot loader, the exact
//! command that enables it. It never runs that command.

use std::path::Path;

use crate::remedy::{Problem, Remedy, Step};

/// Kernel parameter that enables the quirk for every known USB id of the Pro II and the Duo, in
/// every USB mode (a mode change gives the console another id). Equal to
/// `kernel_parameter(&known_product_ids())`.
pub const KERNEL_PARAMETER: &str = "usbhid.quirks=0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,\
0x19f7:0x0037:0x00000400,0x19f7:0x004e:0x00000400,0x19f7:0x004f:0x00000400,0x19f7:0x0050:0x00000400,\
0x19f7:0x0072:0x00000400,0x19f7:0x0073:0x00000400,0x19f7:0x0078:0x00000400,0x19f7:0x0079:0x00000400,\
0x19f7:0x0092:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400";

/// `HID_QUIRK_ALWAYS_POLL`.
const ALWAYS_POLL: u32 = 0x400;
const VENDOR: u16 = 0x19f7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    /// The always-poll quirk is active: closing the device is always safe.
    KernelQuirk,
    /// The quirk covers the current USB id but not every id of this model: the console is safe
    /// now and will not be after a USB mode change.
    Incomplete,
    /// Another process keeps the device open, so it stays drained when we close it.
    SharedReader,
    /// The operating system keeps polling the console whether or not a program has it open.
    SystemDrains,
    /// Closing the device after opening a session may freeze the console.
    Unprotected,
}

impl Protection {
    pub fn is_safe(self) -> bool {
        !matches!(self, Protection::Unprotected)
    }

    /// Stable identifier for reports.
    pub fn code(self) -> &'static str {
        match self {
            Protection::KernelQuirk => "kernel-quirk",
            Protection::Incomplete => "incomplete",
            Protection::SharedReader => "shared-reader",
            Protection::SystemDrains => "system-drains",
            Protection::Unprotected => "missing",
        }
    }
}

/// `usbhid.quirks=` value for the given USB product ids of RØDE consoles.
pub fn quirks_value(product_ids: &[u16]) -> String {
    product_ids
        .iter()
        .map(|id| format!("0x{VENDOR:04x}:0x{id:04x}:0x{ALWAYS_POLL:08x}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Kernel parameter for the given product ids.
pub fn kernel_parameter(product_ids: &[u16]) -> String {
    format!("usbhid.quirks={}", quirks_value(product_ids))
}

/// True when the `usbhid` quirk list (`vendor:product:flags,…`) sets always-poll for the device.
pub fn quirk_listed(quirks: &str, product_id: u16) -> bool {
    let hex =
        |s: &str| u32::from_str_radix(s.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok();
    quirks.split(',').any(|entry| {
        let mut parts = entry.split(':');
        let (Some(v), Some(p), Some(f)) = (parts.next(), parts.next(), parts.next()) else { return false };
        hex(v) == Some(u32::from(VENDOR))
            && hex(p) == Some(u32::from(product_id))
            && hex(f).is_some_and(|f| f & ALWAYS_POLL != 0)
    })
}

/// USB ids of the model of `product_id`, in every USB mode, that the quirk list does not cover.
/// An id nobody knows has no sibling: it is its own model.
pub fn missing_ids(quirks: &str, product_id: u16) -> Vec<u16> {
    crate::discovery::protection_ids(product_id).into_iter().filter(|id| !quirk_listed(quirks, *id)).collect()
}

/// The `usbhid` quirk list the running kernel uses; empty when it cannot be read.
pub fn running_quirks() -> String {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/sys/module/usbhid/parameters/quirks").unwrap_or_default()
    }
    #[cfg(not(target_os = "linux"))]
    {
        String::new()
    }
}

/// Protection of the console behind `hid` on Linux, from its product id.
#[cfg(target_os = "linux")]
pub fn check_device(product_id: u16, hid: &Path) -> Protection {
    let quirks = running_quirks();
    if quirk_listed(&quirks, product_id) {
        if missing_ids(&quirks, product_id).is_empty() {
            Protection::KernelQuirk
        } else {
            Protection::Incomplete
        }
    } else if !holders(hid).is_empty() {
        Protection::SharedReader
    } else {
        Protection::Unprotected
    }
}

#[cfg(not(target_os = "linux"))]
pub fn check_device(_product_id: u16, _hid: &Path) -> Protection {
    Protection::SystemDrains
}

/// Protection of a Pro II in multitrack mode; see [`check_device`].
pub fn check(hid: &Path) -> Protection {
    check_device(0x0094, hid)
}

/// Names of the other processes that keep `hid` open.
#[cfg(target_os = "linux")]
pub fn holders(hid: &Path) -> Vec<String> {
    use std::fs;
    let me = std::process::id().to_string();
    let Ok(target) = fs::canonicalize(hid) else { return Vec::new() };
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
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(not(target_os = "linux"))]
pub fn holders(_hid: &Path) -> Vec<String> {
    Vec::new()
}

/// How the kernel command line is set on this system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootLoader {
    RpmOstree,
    SystemdBoot,
    /// GRUB managed with `grubby` (Fedora, RHEL).
    Grubby,
    Grub,
    Unknown,
}

impl BootLoader {
    pub fn name(self) -> &'static str {
        match self {
            BootLoader::RpmOstree => "rpm-ostree",
            BootLoader::SystemdBoot => "systemd-boot",
            BootLoader::Grubby => "grubby",
            BootLoader::Grub => "GRUB",
            BootLoader::Unknown => "unknown",
        }
    }
}

/// Facts about the system that decide how the kernel command line is changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootEnv {
    pub ostree: bool,
    /// Boot loader name announced through EFI variables.
    pub efi_loader: Option<String>,
    pub grubby: bool,
    pub kernelstub: bool,
    pub update_grub: bool,
    pub grub2_mkconfig: bool,
    pub grub_mkconfig: bool,
    pub grub_defaults: bool,
    pub kernel_cmdline_file: bool,
    /// Path of the generated GRUB configuration, when found.
    pub grub_cfg: Option<String>,
}

impl BootEnv {
    #[cfg(target_os = "linux")]
    pub fn probe() -> BootEnv {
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
        }
    }

    #[cfg(not(target_os = "linux"))]
    pub fn probe() -> BootEnv {
        BootEnv::default()
    }

    pub fn detect(&self) -> BootLoader {
        if self.ostree {
            BootLoader::RpmOstree
        } else if self.efi_loader.as_deref().is_some_and(|l| l.contains("systemd-boot")) {
            BootLoader::SystemdBoot
        } else if self.grubby {
            BootLoader::Grubby
        } else if self.grub_defaults || self.update_grub || self.grub2_mkconfig || self.grub_mkconfig {
            BootLoader::Grub
        } else {
            BootLoader::Unknown
        }
    }
}

/// `LoaderInfo` EFI variable: four attribute bytes then UTF-16 text.
#[cfg(target_os = "linux")]
fn loader_info() -> Option<String> {
    let bytes =
        std::fs::read("/sys/firmware/efi/efivars/LoaderInfo-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f").ok()?;
    let units: Vec<u16> = bytes.get(4..)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    Some(String::from_utf16_lossy(&units).trim_end_matches('\0').to_string())
}

/// The exact steps that enable freeze protection on this system. Nothing is run.
pub fn freeze_remedy(env: &BootEnv, product_ids: &[u16]) -> Remedy {
    let parameter = kernel_parameter(product_ids);
    let reboot = Step::text("Restart the computer, then plug the console in again if it does not reconnect.");
    let steps = match env.detect() {
        BootLoader::RpmOstree => vec![
            Step::run(
                "Add the kernel parameter to the next deployment.",
                format!("sudo rpm-ostree kargs --append-if-missing='{parameter}'"),
            ),
            reboot,
        ],
        BootLoader::Grubby => vec![
            Step::run(
                "Add the kernel parameter to every installed kernel.",
                format!("sudo grubby --update-kernel=ALL --args='{parameter}'"),
            ),
            reboot,
        ],
        BootLoader::SystemdBoot if env.kernelstub => vec![
            Step::run(
                "Add the kernel parameter with kernelstub.",
                format!("sudo kernelstub --add-options '{parameter}'"),
            ),
            reboot,
        ],
        BootLoader::SystemdBoot if env.kernel_cmdline_file => vec![
            Step::run(
                "Append the kernel parameter to the command line used when kernels are installed.",
                format!("sudo sed -i '1s|$| {parameter}|' /etc/kernel/cmdline"),
            ),
            Step::text(
                "Reinstall the kernel entries so that they pick it up (for example `sudo reinstall-kernels` \
                 or `sudo kernel-install add-all`, depending on your distribution).",
            ),
            reboot,
        ],
        BootLoader::SystemdBoot => vec![
            Step::text(format!(
                "Append `{parameter}` to the `options` line of your boot entry in /boot/loader/entries/ \
                 (or /efi/loader/entries/)."
            )),
            reboot,
        ],
        BootLoader::Grub => {
            let regenerate = if env.update_grub {
                "sudo update-grub".to_string()
            } else if env.grub2_mkconfig {
                format!(
                    "sudo grub2-mkconfig -o {}",
                    env.grub_cfg.as_deref().unwrap_or("/boot/grub2/grub.cfg")
                )
            } else {
                format!("sudo grub-mkconfig -o {}", env.grub_cfg.as_deref().unwrap_or("/boot/grub/grub.cfg"))
            };
            vec![
                Step::run(
                    "Add the kernel parameter to GRUB_CMDLINE_LINUX_DEFAULT in /etc/default/grub.",
                    format!(
                        "sudo sed -i 's|^GRUB_CMDLINE_LINUX_DEFAULT=\"|&{parameter} |' /etc/default/grub"
                    ),
                ),
                Step::run("Regenerate the GRUB configuration.", regenerate),
                reboot,
            ]
        }
        BootLoader::Unknown => vec![
            Step::text(format!(
                "Add `{parameter}` to the kernel command line, the way your boot loader does it."
            )),
            reboot,
        ],
    };
    Remedy {
        problem: Problem::Unprotected,
        title: "Protect the console from freezing".into(),
        steps,
        temporary: vec![Step::run(
            "Enable the protection now, then unplug and plug the console back in.",
            format!("echo '{}' | sudo tee /sys/module/usbhid/parameters/quirks", quirks_value(product_ids)),
        )],
    }
}

/// The steps that complete an existing protection that covers only some USB ids of the model.
/// `missing` are the ids the running quirk list lacks. Nothing is run.
///
/// `opencaster-protect` merges with the entries already there; the other commands set the whole
/// parameter, which `grubby` replaces in place (assumed for every other loader: check the result).
pub fn completion_remedy(env: &BootEnv, product_id: u16, missing: &[u16]) -> Remedy {
    let ids = crate::discovery::protection_ids(product_id);
    let mut remedy = freeze_remedy(env, &ids);
    let list = missing.iter().map(|id| format!("{VENDOR:04x}:{id:04x}")).collect::<Vec<_>>().join(", ");
    remedy.title = "Complete the protection of the console against freezing".into();
    remedy.steps.insert(
        0,
        Step::text(format!(
            "The kernel protects the current USB mode only. After a USB mode change the console would \
             freeze again; ids not covered: {list}. Replace the whole usbhid.quirks parameter, or use the \
             next command, which keeps your other entries."
        )),
    );
    remedy.steps.insert(
        1,
        Step::run("Complete it with the helper shipped with OpenCaster.", "sudo opencaster-protect apply"),
    );
    remedy
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDS: [u16; 2] = [0x0094, 0x0037];

    #[test]
    fn the_parameter_matches_the_constant() {
        assert_eq!(kernel_parameter(&crate::discovery::known_product_ids()), KERNEL_PARAMETER);
        assert_eq!(kernel_parameter(&IDS), "usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400");
        assert_eq!(kernel_parameter(&[0x0abc]), "usbhid.quirks=0x19f7:0x0abc:0x00000400");
    }

    #[test]
    fn quirk_lists_are_parsed() {
        let list = "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,(null),(null)";
        assert!(quirk_listed(list, 0x0094));
        assert!(quirk_listed(list, 0x0037));
        assert!(!quirk_listed(list, 0x0001));
        assert!(quirk_listed("0X19F7:0X0094:0X00000404", 0x0094), "other flags may be set too");
        assert!(!quirk_listed("0x19f7:0x0094:0x00000004", 0x0094), "needs the always-poll flag");
        assert!(!quirk_listed("0x1234:0x0094:0x00000400", 0x0094), "wrong vendor");
        assert!(!quirk_listed("", 0x0094));
        assert!(!quirk_listed("garbage", 0x0094));
    }

    fn fedora() -> BootEnv {
        BootEnv { grubby: true, grub_defaults: true, grub2_mkconfig: true, ..BootEnv::default() }
    }

    #[test]
    fn boot_loaders_are_detected() {
        assert_eq!(
            BootEnv { ostree: true, grubby: true, ..BootEnv::default() }.detect(),
            BootLoader::RpmOstree
        );
        let sdboot =
            BootEnv { efi_loader: Some("systemd-boot 256".into()), grubby: true, ..BootEnv::default() };
        assert_eq!(sdboot.detect(), BootLoader::SystemdBoot);
        assert_eq!(fedora().detect(), BootLoader::Grubby);
        assert_eq!(BootEnv { update_grub: true, ..BootEnv::default() }.detect(), BootLoader::Grub);
        assert_eq!(BootEnv::default().detect(), BootLoader::Unknown);
    }

    #[test]
    fn each_boot_loader_gets_its_command() {
        let first = |env: &BootEnv| freeze_remedy(env, &IDS).commands()[0].to_string();
        assert_eq!(
            first(&fedora()),
            format!("sudo grubby --update-kernel=ALL --args='{}'", kernel_parameter(&IDS))
        );
        assert!(first(&BootEnv { ostree: true, ..BootEnv::default() }).starts_with("sudo rpm-ostree kargs"));
        let grub = BootEnv { update_grub: true, grub_defaults: true, ..BootEnv::default() };
        let remedy = freeze_remedy(&grub, &IDS);
        assert!(remedy.commands()[0].contains("/etc/default/grub"));
        assert_eq!(remedy.commands()[1], "sudo update-grub");
        let kernelstub =
            BootEnv { efi_loader: Some("systemd-boot".into()), kernelstub: true, ..BootEnv::default() };
        assert!(first(&kernelstub).starts_with("sudo kernelstub"));
        let cmdline = BootEnv {
            efi_loader: Some("systemd-boot".into()),
            kernel_cmdline_file: true,
            ..BootEnv::default()
        };
        assert!(first(&cmdline).contains("/etc/kernel/cmdline"));
    }

    #[test]
    fn unknown_systems_get_instructions_without_a_command() {
        let remedy = freeze_remedy(&BootEnv::default(), &IDS);
        assert!(remedy.commands().is_empty());
        assert!(remedy.steps[0].text.contains(&kernel_parameter(&IDS)));
        assert_eq!(remedy.problem, Problem::Unprotected);
    }

    #[test]
    fn a_temporary_command_is_always_offered() {
        for env in [fedora(), BootEnv::default()] {
            let remedy = freeze_remedy(&env, &IDS);
            let command = remedy.temporary[0].command.as_deref().unwrap_or_default();
            assert!(command.contains("/sys/module/usbhid/parameters/quirks"));
            assert!(command.contains("0x19f7:0x0094:0x00000400"));
        }
    }

    #[test]
    fn a_quirk_for_one_id_is_incomplete_for_every_model() {
        let pro_ii_now = "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400";
        assert_eq!(missing_ids(pro_ii_now, 0x0094), vec![0x0026, 0x0030, 0x0072, 0x0078, 0x0092]);
        let duo_now = "0x19f7:0x0095:0x00000400";
        assert_eq!(missing_ids(duo_now, 0x0095), vec![0x004e, 0x004f, 0x0050, 0x0073, 0x0079, 0x0093]);
        assert!(missing_ids(KERNEL_PARAMETER.trim_start_matches("usbhid.quirks="), 0x0093).is_empty());
        assert!(missing_ids(KERNEL_PARAMETER.trim_start_matches("usbhid.quirks="), 0x0094).is_empty());
        assert_eq!(missing_ids("", 0x0abc), vec![0x0abc], "an unknown id only has itself");
    }

    #[test]
    fn the_completion_remedy_names_the_gap_and_the_exact_command() {
        let remedy = completion_remedy(&fedora(), 0x0095, &[0x0050, 0x0093]);
        assert_eq!(remedy.commands()[0], "sudo opencaster-protect apply");
        assert!(remedy.steps[0].text.contains("19f7:0050, 19f7:0093"));
        assert!(remedy.commands()[1].starts_with("sudo grubby --update-kernel=ALL"));
        assert!(remedy.commands()[1].contains("0x19f7:0x0095:0x00000400"));
        assert!(remedy.commands()[1].contains("0x19f7:0x0050:0x00000400"));
        assert!(!remedy.commands()[1].contains("0x19f7:0x0094"), "a Duo does not need the Pro II ids");
    }

    #[test]
    fn protection_safety() {
        assert!(Protection::Incomplete.is_safe());
        assert!(Protection::KernelQuirk.is_safe() && Protection::SharedReader.is_safe());
        assert!(Protection::SystemDrains.is_safe());
        assert!(!Protection::Unprotected.is_safe());
    }
}
