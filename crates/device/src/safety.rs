//! Freeze protection.
//!
//! Once a session is open, the console waits for each of its updates to be read. If nothing reads
//! any more (for example when the last program closes the HID device), it blocks on its next
//! update: faders and mutes stop responding until it is restarted or unplugged. Something must
//! keep reading: the [freeze guard](crate::freeze_guard) that the packages install, or the kernel
//! itself with the quirk `HID_QUIRK_ALWAYS_POLL`.
//!
//! This module checks the protection and works out, for the detected boot loader, the exact
//! command that enables it. It never runs that command. What fits in the kernel parameter, and
//! what the kernel keeps of it, is worked out in [`crate::quirks`].

use std::path::Path;

use crate::discovery::{VENDOR_ID, protection_ids};
use crate::quirks::{self, ALWAYS_POLL, BootLine, PLACES, Plan};
use crate::remedy::{Problem, Remedy, Step};

/// Kernel parameter for the four normal USB modes of a Pro II, when no other device uses it. Once
/// a console is known, [`freeze_remedy`] gives the one for that console and this computer.
pub const KERNEL_PARAMETER: &str = "usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,\
0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    /// The always-poll quirk is active: closing the device is always safe.
    KernelQuirk,
    /// The freeze guard listens to this very console, in any USB mode: closing the device is safe.
    Guarded,
    /// The quirk covers the current USB id but not every normal mode of this model: the console is
    /// safe now and will not be after a change to one of the other modes.
    Incomplete,
    /// The freeze guard is installed and does not listen to this console, or not yet.
    GuardStopped,
    /// Another program keeps the device open. It may close before us: this is not a protection.
    SharedReader,
    /// The operating system keeps polling the console whether or not a program has it open.
    SystemDrains,
    /// Closing the device after opening a session may freeze the console.
    Unprotected,
}

impl Protection {
    pub fn is_safe(self) -> bool {
        match self {
            Protection::KernelQuirk
            | Protection::Guarded
            | Protection::Incomplete
            | Protection::SystemDrains => true,
            Protection::GuardStopped | Protection::SharedReader | Protection::Unprotected => false,
        }
    }

    /// Stable identifier for reports.
    pub fn code(self) -> &'static str {
        match self {
            Protection::KernelQuirk => "kernel-quirk",
            Protection::Guarded => "guarded",
            Protection::GuardStopped => "guard-stopped",
            Protection::Incomplete => "incomplete",
            Protection::SharedReader => "shared-reader",
            Protection::SystemDrains => "system-drains",
            Protection::Unprotected => "missing",
        }
    }
}

/// True when the quirk list of the running kernel sets always-poll for the device.
pub fn quirk_listed(list: &str, product_id: u16) -> bool {
    quirks::flags(list, product_id).is_some_and(|f| f & ALWAYS_POLL != 0)
}

/// USB ids of the model of `product_id` that the protection should cover and that the quirk list
/// of the running kernel does not.
pub fn missing_ids(list: &str, product_id: u16) -> Vec<u16> {
    let wanted = protection_ids(product_id).into_iter().take(PLACES);
    wanted.filter(|id| !quirk_listed(list, *id)).collect()
}

/// The quirk list the running kernel uses, whatever the boot configuration says: at most four
/// entries, `(null)` for a free place. Empty when it cannot be read.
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
    use crate::freeze_guard::{self, Roots};
    let quirks = running_quirks();
    let listed = quirk_listed(&quirks, product_id);
    if listed && missing_ids(&quirks, product_id).is_empty() {
        Protection::KernelQuirk
    } else if Roots::default().is_guarded(hid) {
        Protection::Guarded
    } else if listed {
        Protection::Incomplete
    } else if freeze_guard::is_installed() {
        Protection::GuardStopped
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

/// Names of the other processes that keep `hid` open. The freeze guard, which is meant to, is left
/// out; `/proc` cuts names to 15 characters.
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
        .filter(|n| !n.starts_with("opencaster-guar"))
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
    /// The kernel command lines this user can read.
    pub lines: Vec<BootLine>,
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
            lines: quirks::boot_lines(),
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

/// What to do when the console on `node` may not be opened. Nothing is run.
pub fn refusal_remedy(env: &BootEnv, protection: Protection, node: &Path, product_ids: &[u16]) -> Remedy {
    match (protection, node.file_name().and_then(|n| n.to_str())) {
        (Protection::GuardStopped, Some(name)) => start_remedy(&format!("opencaster-guard@{name}.service")),
        _ => freeze_remedy(env, product_ids),
    }
}

/// The steps that start the guard of one console.
fn start_remedy(unit: &str) -> Remedy {
    Remedy {
        problem: Problem::Unprotected,
        title: "Start the guard of the console".into(),
        steps: vec![
            Step::run(
                "The guard that keeps the console from freezing is installed, but it is not listening to this \
                 console. Start it.",
                format!("sudo systemctl start {unit}"),
            ),
            Step::text("Or unplug the console and plug it in again: the guard starts with it."),
            Step::text(format!(
                "OpenCaster connects by itself as soon as the guard listens. If it does not, `systemctl status \
                 {unit}` says why."
            )),
        ],
        temporary: Vec::new(),
    }
}

fn install_step() -> Step {
    Step::text(
        "Install OpenCaster from a package for your system: rpm, deb, Arch or NixOS. It brings a guard that \
         keeps listening to the console, at once and in every USB mode, without a restart. An AppImage or a \
         Flatpak cannot install it.",
    )
}

/// The steps that protect a console when nothing does: the guard of the packages, or the kernel
/// parameter for the wanted USB ids in order of need. The entries of other devices are kept, and the
/// whole parameter never exceeds what the kernel takes. Nothing is run.
pub fn freeze_remedy(env: &BootEnv, product_ids: &[u16]) -> Remedy {
    let plan = Plan::new(&env.lines, product_ids);
    let mut all = vec![install_step()];
    if plan.fits() {
        all.push(Step::text("If you cannot, a kernel parameter does the same after a restart, as follows."));
    }
    all.extend(steps(env, &plan));
    Remedy {
        problem: Problem::Unprotected,
        title: "Protect the console from freezing".into(),
        steps: all,
        temporary: Vec::new(),
    }
}

/// The steps for the kernel parameter alone.
fn steps(env: &BootEnv, plan: &Plan) -> Vec<Step> {
    if !plan.fits() {
        return vec![
            Step::text(format!(
                "The kernel takes {PLACES} usbhid.quirks entries in all, and other devices use them all: {}. \
                 There is no place for the console: use the guard.",
                plan.others.join(", ")
            )),
            Step::text(
                "Or remove an entry you no longer need from your boot configuration, restart the computer, \
                 then come back here.",
            ),
        ];
    }
    let mut steps = parameter_steps(env, &plan.parameter());
    if !plan.others.is_empty() && !plan.left_out.is_empty() {
        steps.push(Step::text(format!(
            "The kernel takes {PLACES} entries in all and your other devices keep theirs, so these USB modes \
             of the console are not covered: {}. After a change to one of them, OpenCaster waits for the \
             protection again. The guard has no such limit.",
            id_list(&plan.left_out)
        )));
    }
    steps
}

fn id_list(ids: &[u16]) -> String {
    ids.iter().map(|id| format!("{VENDOR_ID:04x}:{id:04x}")).collect::<Vec<_>>().join(", ")
}

/// The steps that leave `parameter` as the only `usbhid.quirks` of the kernel command line.
fn parameter_steps(env: &BootEnv, parameter: &str) -> Vec<Step> {
    let reboot = Step::text(
        "Restart the computer: the kernel reads this setting only while it starts. Then plug the console in \
         again if it does not reconnect.",
    );
    let mut old: Vec<String> = env.lines.iter().flat_map(BootLine::parameters).collect();
    old.retain(|p| p != parameter);
    old.sort();
    old.dedup();
    match env.detect() {
        BootLoader::RpmOstree => {
            let deleted: String = old.iter().map(|p| format!(" --delete-if-present='{p}'")).collect();
            vec![
                Step::run(
                    "Set the kernel parameter for the next deployment.",
                    format!("sudo rpm-ostree kargs{deleted} --append-if-missing='{parameter}'"),
                ),
                reboot,
            ]
        }
        BootLoader::Grubby => vec![
            Step::run(
                "Set the kernel parameter for every installed kernel.",
                format!("sudo grubby --update-kernel=ALL --args='{parameter}'"),
            ),
            reboot,
        ],
        BootLoader::SystemdBoot if env.kernelstub => old
            .iter()
            .map(|p| {
                Step::run(
                    "Remove the previous kernel parameter.",
                    format!("sudo kernelstub --delete-options '{p}'"),
                )
            })
            .chain([
                Step::run(
                    "Add the kernel parameter with kernelstub.",
                    format!("sudo kernelstub --add-options '{parameter}'"),
                ),
                reboot,
            ])
            .collect(),
        BootLoader::SystemdBoot if env.kernel_cmdline_file => vec![
            Step::run(
                "Set the kernel parameter in the command line used when kernels are installed.",
                format!("sudo sed -i 's| *usbhid[.]quirks=[^ ]*||g; 1s|$| {parameter}|' /etc/kernel/cmdline"),
            ),
            Step::text(
                "Reinstall the kernel entries so that they pick it up (for example `sudo reinstall-kernels` \
                 or `sudo kernel-install add-all`, depending on your distribution).",
            ),
            reboot,
        ],
        BootLoader::SystemdBoot => vec![
            Step::text(format!(
                "Add `{parameter}` to the `options` line of your boot entry in /boot/loader/entries/ (or \
                 /efi/loader/entries/), in place of any other usbhid.quirks."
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
                    "Set the kernel parameter in GRUB_CMDLINE_LINUX_DEFAULT, in /etc/default/grub.",
                    format!(
                        "sudo sed -i 's| *usbhid[.]quirks=[^ \"]*||g; s|^GRUB_CMDLINE_LINUX_DEFAULT=\"|&{parameter} |' /etc/default/grub"
                    ),
                ),
                Step::run("Regenerate the GRUB configuration.", regenerate),
                reboot,
            ]
        }
        BootLoader::Unknown => vec![
            Step::text(format!(
                "Add `{parameter}` to the kernel command line, the way your boot loader does it, in place of \
                 any other usbhid.quirks."
            )),
            reboot,
        ],
    }
}

/// The steps that complete an existing protection that covers only some USB ids of the model.
/// `missing` are the ids the running quirk list lacks. Nothing is run.
pub fn completion_remedy(env: &BootEnv, product_id: u16, missing: &[u16]) -> Remedy {
    let plan = Plan::new(&env.lines, &protection_ids(product_id));
    let gains = missing.iter().any(|id| plan.console.iter().any(|e| e.product == *id));
    let mut all = vec![Step::text(format!(
        "The kernel protects the current USB mode of the console, but not every other one: {}. After a \
         change to one of these modes, OpenCaster waits for the protection again.",
        id_list(missing)
    ))];
    if gains {
        all.extend(steps(env, &plan));
    } else {
        all.push(Step::text(format!(
            "The kernel takes {PLACES} usbhid.quirks entries in all and your other devices use the rest: \
             nothing more can be added."
        )));
        all.push(install_step());
    }
    Remedy {
        problem: Problem::Unprotected,
        title: "Complete the protection of the console against freezing".into(),
        steps: all,
        temporary: Vec::new(),
    }
}

/// Warns about a kernel command line that the kernel does not take whole: the protection works now,
/// and the next restart may lose it.
pub fn shorten_remedy(env: &BootEnv, product_id: u16) -> Option<Remedy> {
    let line = quirks::too_long(&env.lines)?;
    let lost = if line.mentions(product_id) && !line.protects(product_id) {
        "it ignores the rest, this console included"
    } else {
        "it ignores the rest"
    };
    let mut all = vec![Step::text(format!(
        "{} holds {} usbhid.quirks entries. The kernel takes {PLACES} in all: {lost}. On systems where the \
         driver of USB keyboards is a module, such as Debian and Ubuntu, it does not start at all with a \
         longer list. Shorten it before the next restart.",
        line.origin.path(),
        line.entries().len(),
    ))];
    all.extend(steps(env, &Plan::new(&env.lines, &protection_ids(product_id))));
    Some(Remedy {
        problem: Problem::Unprotected,
        title: "Shorten the kernel setting before the next restart".into(),
        steps: all,
        temporary: Vec::new(),
    })
}

/// What to tell about a console that may be opened now and not always later.
pub fn advice(env: &BootEnv, protection: Protection, product_id: u16) -> Option<Remedy> {
    if protection == Protection::SystemDrains {
        return None;
    }
    shorten_remedy(env, product_id).or_else(|| {
        (protection == Protection::Incomplete)
            .then(|| completion_remedy(env, product_id, &missing_ids(&running_quirks(), product_id)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::quirks::Origin;

    const IDS: [u16; 4] = [0x0094, 0x0037, 0x0092, 0x0078];
    const SEVEN: &str = "0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,0x19f7:0x0037:0x00000400,\
0x19f7:0x0072:0x00000400,0x19f7:0x0078:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0094:0x00000400";

    fn with_line(env: BootEnv, value: &str) -> BootEnv {
        let line = BootLine::new(Origin::Running, format!("quiet usbhid.quirks={value} rhgb"));
        BootEnv { lines: vec![line], ..env }
    }

    /// Entries of the longest `usbhid.quirks` written in the steps of a remedy.
    fn longest(remedy: &Remedy) -> usize {
        let words = remedy.steps.iter().flat_map(|s| s.command.iter().chain([&s.text]));
        words
            .flat_map(|t| t.split("usbhid.quirks=").skip(1))
            .map(|t| t.split([' ', '\'', '"', '`', '|']).next().unwrap_or_default().split(',').count())
            .max()
            .unwrap_or_default()
    }

    fn systems() -> Vec<BootEnv> {
        let sdboot = || BootEnv { efi_loader: Some("systemd-boot 256".into()), ..BootEnv::default() };
        vec![
            fedora(),
            BootEnv { ostree: true, ..BootEnv::default() },
            BootEnv { update_grub: true, grub_defaults: true, ..BootEnv::default() },
            BootEnv { kernelstub: true, ..sdboot() },
            BootEnv { kernel_cmdline_file: true, ..sdboot() },
            sdboot(),
            BootEnv::default(),
        ]
    }

    #[test]
    fn the_constant_is_the_parameter_of_a_pro_ii() {
        assert_eq!(Plan::new(&[], &IDS).parameter(), KERNEL_PARAMETER);
        assert_eq!(Plan::new(&[], &protection_ids(0x0094)).parameter(), KERNEL_PARAMETER);
        assert_eq!(Plan::new(&[], &[0x0abc]).parameter(), "usbhid.quirks=0x19f7:0x0abc:0x00000400");
    }

    #[test]
    fn quirk_lists_are_parsed() {
        let list = "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,(null),(null)";
        assert!(quirk_listed(list, 0x0094));
        assert!(quirk_listed(list, 0x0037));
        assert!(!quirk_listed(list, 0x0001));
        assert!(quirk_listed("0x19F7:0x0094:0x00000404", 0x0094), "other flags may be set too");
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
        assert_eq!(first(&fedora()), format!("sudo grubby --update-kernel=ALL --args='{KERNEL_PARAMETER}'"));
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
        assert!(remedy.steps.iter().any(|s| s.text.contains(KERNEL_PARAMETER)));
        assert_eq!(remedy.problem, Problem::Unprotected);
    }

    #[test]
    fn the_guard_comes_first_everywhere() {
        for env in systems() {
            let remedy = freeze_remedy(&env, &IDS);
            assert!(remedy.steps[0].text.contains("brings a guard"), "{:?}", env.detect());
            assert!(remedy.steps[0].command.is_none());
        }
    }

    #[test]
    fn a_guard_that_is_installed_is_started_without_touching_the_kernel() {
        let node = Path::new("/dev/hidraw12");
        let remedy = refusal_remedy(&fedora(), Protection::GuardStopped, node, &IDS);
        assert_eq!(remedy.commands(), ["sudo systemctl start opencaster-guard@hidraw12.service"]);
        assert_eq!(remedy.problem, Problem::Unprotected);
        assert!(!remedy.to_text().contains("quirks"));
        let other = refusal_remedy(&fedora(), Protection::Unprotected, node, &IDS);
        assert_eq!(other, freeze_remedy(&fedora(), &IDS));
        assert_eq!(refusal_remedy(&fedora(), Protection::SharedReader, node, &IDS), other);
    }

    #[test]
    fn no_remedy_ever_writes_more_than_four_entries() {
        let mouse = "0x1234:0x5678:0x00000010";
        for system in systems() {
            for value in [SEVEN.to_string(), mouse.to_string(), format!("{mouse},{SEVEN}")] {
                let env = with_line(system.clone(), &value);
                for id in [0x0094, 0x0037, 0x0026, 0x0050, 0x0095, 0x0abc] {
                    let remedy = freeze_remedy(&env, &protection_ids(id));
                    let asked: Vec<&Step> =
                        remedy.steps.iter().filter(|s| !s.text.starts_with("Remove")).collect();
                    let shown = Remedy { steps: asked.into_iter().cloned().collect(), ..remedy.clone() };
                    let deletes = env.detect() == BootLoader::RpmOstree;
                    assert!(deletes || longest(&shown) <= PLACES, "{:?} {id:04x}", env.detect());
                    let text = remedy.to_text();
                    assert!(!value.contains(mouse) || text.contains(mouse), "the mouse keeps its entry");
                }
            }
        }
    }

    #[test]
    fn the_old_parameter_is_replaced_and_never_added_to() {
        let grub = BootEnv { update_grub: true, grub_defaults: true, ..BootEnv::default() };
        let command = freeze_remedy(&with_line(grub, SEVEN), &IDS).commands()[0].to_string();
        assert!(command.contains("s| *usbhid[.]quirks=[^ \"]*||g; "), "{command}");
        let ostree = with_line(BootEnv { ostree: true, ..BootEnv::default() }, SEVEN);
        let command = freeze_remedy(&ostree, &IDS).commands()[0].to_string();
        assert!(command.contains(&format!("--delete-if-present='usbhid.quirks={SEVEN}'")));
        assert!(command.ends_with(&format!("--append-if-missing='{KERNEL_PARAMETER}'")));
    }

    #[test]
    fn the_parameter_never_pretends_to_work_before_the_restart() {
        for env in systems() {
            let remedy = freeze_remedy(&env, &IDS);
            assert!(remedy.temporary.is_empty());
            assert!(!remedy.to_text().contains("/sys/module/"), "that file is read-only");
            assert!(remedy.steps.iter().any(|s| s.text.starts_with("Restart the computer")));
        }
    }

    #[test]
    fn without_a_free_place_the_remedy_says_so() {
        let four = (1..=4).map(|n| format!("0x1234:0x000{n}:0x00000010")).collect::<Vec<_>>().join(",");
        let remedy = freeze_remedy(&with_line(fedora(), &four), &IDS);
        assert!(remedy.commands().is_empty());
        assert!(remedy.steps[1].text.contains("no place for the console"));
        assert!(remedy.steps[1].text.contains("0x1234:0x0003"));
    }

    #[test]
    fn modes_left_without_a_place_are_named() {
        let env = with_line(fedora(), "0x1234:0x5678:0x00000010");
        let remedy = freeze_remedy(&env, &IDS);
        assert!(remedy.steps.last().is_some_and(|s| s.text.contains("19f7:0078")));
        assert!(remedy.commands()[0].contains("0x19f7:0x0094:0x00000400"));
        assert!(remedy.commands()[0].ends_with("0x1234:0x5678:0x00000010'"));
    }

    #[test]
    fn a_quirk_for_one_id_is_incomplete_for_every_model() {
        let pro_ii_now = "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,(null),(null)\n";
        assert_eq!(missing_ids(pro_ii_now, 0x0094), [0x0092, 0x0078]);
        let duo_now = "0x19f7:0x0095:0x00000400,(null),(null),(null)\n";
        assert_eq!(missing_ids(duo_now, 0x0095), [0x0050, 0x0093, 0x0079]);
        assert!(missing_ids(KERNEL_PARAMETER.trim_start_matches("usbhid.quirks="), 0x0094).is_empty());
        assert_eq!(missing_ids("", 0x0abc), [0x0abc], "an unknown id only has itself");
    }

    #[test]
    fn the_completion_remedy_names_the_gap_and_the_exact_command() {
        let remedy = completion_remedy(&fedora(), 0x0095, &[0x0050, 0x0093]);
        assert!(remedy.steps[0].text.contains("19f7:0050, 19f7:0093"));
        let command = remedy.commands()[0];
        assert!(command.starts_with("sudo grubby --update-kernel=ALL"));
        assert!(command.contains("=0x19f7:0x0095:0x00000400"), "the connected id comes first");
        assert!(command.contains("0x19f7:0x0050:0x00000400"));
        assert!(!command.contains("0x19f7:0x0094"), "a Duo does not need the Pro II ids");
    }

    #[test]
    fn a_protection_that_cannot_be_completed_says_so() {
        let three = "0x1:0x1:0x4,0x1:0x2:0x4,0x1:0x3:0x4";
        let remedy = completion_remedy(&with_line(fedora(), three), 0x0094, &[0x0037, 0x0092, 0x0078]);
        assert!(remedy.commands().is_empty());
        assert!(remedy.steps[1].text.contains("nothing more can be added"));
        assert!(remedy.steps[2].text.contains("brings a guard"));
    }

    #[test]
    fn a_line_longer_than_the_kernel_takes_is_reported_before_the_restart() {
        let remedy = shorten_remedy(&with_line(fedora(), SEVEN), 0x0094).expect("a warning");
        assert!(remedy.steps[0].text.contains("/proc/cmdline holds 7"));
        assert!(remedy.steps[0].text.contains("this console included"));
        assert!(remedy.commands()[0].contains(KERNEL_PARAMETER));
        assert!(shorten_remedy(&fedora(), 0x0094).is_none());
        let four = KERNEL_PARAMETER.trim_start_matches("usbhid.quirks=");
        assert!(shorten_remedy(&with_line(fedora(), four), 0x0094).is_none());
        let env = with_line(fedora(), SEVEN);
        assert!(advice(&env, Protection::KernelQuirk, 0x0094).is_some(), "even while it works");
        assert!(advice(&env, Protection::SystemDrains, 0x0094).is_none());
        assert!(advice(&env, Protection::Guarded, 0x0094).is_some(), "the keyboard may depend on it");
        assert!(advice(&fedora(), Protection::KernelQuirk, 0x0094).is_none());
        assert!(advice(&fedora(), Protection::Guarded, 0x0094).is_none());
    }

    #[test]
    fn only_the_guard_the_kernel_or_the_system_makes_a_console_safe_to_open() {
        for safe in
            [Protection::KernelQuirk, Protection::Guarded, Protection::Incomplete, Protection::SystemDrains]
        {
            assert!(safe.is_safe(), "{safe:?}");
        }
        for unsafe_now in [Protection::GuardStopped, Protection::SharedReader, Protection::Unprotected] {
            assert!(!unsafe_now.is_safe(), "{unsafe_now:?}");
        }
    }
}
