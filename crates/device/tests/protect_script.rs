//! The helper script `packaging/linux/openstentor-protect`, run on an invented system: its paths
//! point to a temporary folder and the programs it calls are stand-ins.

#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

const SCRIPT: &str = include_str!("../../../packaging/linux/openstentor-protect");
const MOUSE: &str = "0x1234:0x5678:0x00000010";
const PRO_II: &str =
    "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400";
const FIVE: &str = "0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,0x19f7:0x0037:0x00000400,\
0x19f7:0x0072:0x00000400,0x19f7:0x0078:0x00000400";

struct Computer {
    dir: tempfile::TempDir,
}

impl Computer {
    /// A computer with a Pro II in multitrack mode, a RØDE microphone, and this running list.
    fn new(running: &str) -> Computer {
        let computer = Computer { dir: tempfile::tempdir().expect("dir") };
        computer.write("sys/quirks", running);
        computer.write("grub/grub.cfg", "");
        computer.plug("8-1", "0094");
        computer.plug("8-2", "0003");
        computer.program("id", "echo 0");
        computer.program("update-grub", "echo regenerated");
        computer
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.path(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, text).expect("file");
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).expect("file")
    }

    fn plug(&self, port: &str, product: &str) {
        self.write(&format!("usb/{port}/idVendor"), "19f7\n");
        self.write(&format!("usb/{port}/idProduct"), &format!("{product}\n"));
    }

    fn program(&self, name: &str, body: &str) {
        self.write(&format!("bin/{name}"), &format!("#!/bin/sh\n{body}\n"));
        fs::set_permissions(self.path(&format!("bin/{name}")), fs::Permissions::from_mode(0o755))
            .expect("mode");
    }

    fn run(&self, args: &[&str]) -> Output {
        let at = |name: &str| self.path(name).to_string_lossy().into_owned();
        let script: String = SCRIPT
            .lines()
            .map(|line| match line.split_once('=') {
                Some(("GRUB_DEFAULTS", _)) => format!("GRUB_DEFAULTS={}\n", at("grub-defaults")),
                Some(("KERNEL_CMDLINE", _)) => format!("KERNEL_CMDLINE={}\n", at("cmdline")),
                Some(("RUNNING_LIST", _)) => format!("RUNNING_LIST={}\n", at("sys/quirks")),
                Some(("USB_DEVICES", _)) => format!("USB_DEVICES={}\n", at("usb")),
                _ => format!("{line}\n").replace("/boot/grub/", &format!("{}/", at("grub"))),
            })
            .collect();
        self.write("script", &script);
        let path = format!("{}:/usr/bin:/bin", at("bin"));
        Command::new("sh").arg(self.path("script")).args(args).env("PATH", path).output().expect("sh")
    }
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn entries(line: &str) -> usize {
    line.split("usbhid.quirks=")
        .skip(1)
        .map(|v| v.split([' ', '"']).next().unwrap_or("").split(',').count())
        .sum()
}

#[test]
fn the_two_lines_of_grub_are_counted_together_and_become_one_parameter() {
    let computer = Computer::new("(null),(null),(null),(null)\n");
    let before = format!(
        "GRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX=\"ro usbhid.quirks={MOUSE}\"\n\
         GRUB_CMDLINE_LINUX_DEFAULT=\"quiet usbhid.quirks={FIVE} splash\"\n"
    );
    computer.write("grub-defaults", &before);
    let status = text(&computer.run(&["--method", "grub"]));
    assert!(status.contains("WARNING:  6 entries are configured and the kernel takes 4"), "{status}");
    assert_eq!(computer.read("grub-defaults"), before, "showing the plan changes nothing");

    let out = computer.run(&["apply", "--method", "grub", "--yes"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("regenerated"));
    let after = computer.read("grub-defaults");
    assert_eq!(entries(&after), 4, "{after}");
    assert!(after.contains("=0x19f7:0x0094:0x00000400,"), "the connected id comes first");
    assert!(after.contains(MOUSE) && after.contains("\"quiet splash\""));
    assert_eq!(computer.read("grub-defaults.openstentor.bak"), before);

    let again = text(&computer.run(&["apply", "--method", "grub", "--yes"]));
    assert!(again.contains("Nothing to do"), "{again}");

    computer.run(&["undo", "--method", "grub", "--yes"]);
    let undone = computer.read("grub-defaults");
    assert!(undone.contains(&format!("\"ro usbhid.quirks={MOUSE}\"")), "{undone}");
    assert_eq!(entries(&undone), 1);
}

#[test]
fn the_state_shown_is_the_list_of_the_running_kernel() {
    let computer = Computer::new("0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,(null),(null)\n");
    computer.write("cmdline", &format!("quiet usbhid.quirks={PRO_II}\n"));
    let status = text(&computer.run(&["--method", "systemd-boot"]));
    assert!(status.contains("INCOMPLETE: covers the USB ids 0094 0037, not 0092 0078"), "{status}");
    assert!(status.contains("Nothing to do"), "the next start is ready: {status}");
    computer.write("sys/quirks", PRO_II);
    let status = text(&computer.run(&["--method", "systemd-boot"]));
    assert!(status.contains("active for every normal USB mode"), "{status}");
}

#[test]
fn without_a_free_place_nothing_is_changed() {
    let computer = Computer::new("(null),(null),(null),(null)\n");
    let full = "quiet usbhid.quirks=0x1:0x1:0x4,0x1:0x2:0x4,0x1:0x3:0x4,0x1:0x4:0x4\n";
    computer.write("cmdline", full);
    let out = computer.run(&["apply", "--method", "systemd-boot", "--yes"]);
    assert!(!out.status.success());
    assert!(text(&out).contains("no place for the console"), "{}", text(&out));
    assert_eq!(computer.read("cmdline"), full);
    assert!(!computer.path("cmdline.openstentor.bak").exists());
}

#[test]
fn grubby_gets_one_parameter_of_four_entries() {
    let computer = Computer::new("(null),(null),(null),(null)\n");
    computer.program(
        "grubby",
        &format!(
            "case \"$1\" in --info=DEFAULT) echo 'args=\"ro usbhid.quirks={FIVE}\"' ;; *) echo \"grubby $*\" ;; esac"
        ),
    );
    let out = text(&computer.run(&["apply", "--method", "grubby", "--yes"]));
    assert!(out.contains(&format!("grubby --update-kernel=ALL --args=usbhid.quirks={PRO_II}\n")), "{out}");
}

#[test]
fn a_list_that_is_too_long_is_shortened_even_without_a_console_or_a_place_for_it() {
    let computer = Computer::new("(null),(null),(null),(null)\n");
    let mice: Vec<String> = (1..=6).map(|n| format!("0x1234:0x000{n}:0x00000010")).collect();
    computer.write("cmdline", &format!("quiet usbhid.quirks={}\n", mice.join(",")));
    let four = format!("quiet usbhid.quirks={}\n", mice[..4].join(","));
    computer.write("usb/8-1/idVendor", "0000\n");
    let shown = text(&computer.run(&["--method", "systemd-boot"]));
    assert!(shown.contains("WARNING:  6 entries") && shown.contains("with or without the freeze guard"));
    computer.write("usb/8-1/idVendor", "19f7\n");
    let out = computer.run(&["apply", "--method", "systemd-boot", "--yes"]);
    assert!(out.status.success() && text(&out).contains("no new place for the console"), "{}", text(&out));
    assert_eq!(computer.read("cmdline"), four);
}

#[test]
fn a_pro_ii_and_a_duo_share_the_four_places() {
    const BOTH: &str =
        "0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400";
    let computer = Computer::new("(null),(null),(null),(null)\n");
    computer.write("cmdline", &format!("quiet usbhid.quirks={PRO_II}\n"));
    computer.plug("8-3", "0095");
    let out = text(&computer.run(&["apply", "--method", "systemd-boot", "--yes"]));
    assert_eq!(computer.read("cmdline"), format!("quiet usbhid.quirks={BOTH}\n"));
    assert!(out.contains("share the 4 places: the USB ids 0092 0093 0078 0079 are left out"), "{out}");
    computer.write("usb/8-3/idVendor", "0000\n");
    let out = text(&computer.run(&["apply", "--method", "systemd-boot", "--yes"]));
    assert!(out.contains("Nothing to do"), "the Duo that was unplugged keeps its places: {out}");
    assert_eq!(computer.read("cmdline"), format!("quiet usbhid.quirks={BOTH}\n"));
}

#[test]
fn a_console_must_be_there_or_be_named_and_a_microphone_is_not_one() {
    let computer = Computer::new("(null),(null),(null),(null)\n");
    computer.write("usb/8-1/idVendor", "0000\n");
    computer.write("cmdline", "quiet\n");
    let out = computer.run(&["apply", "--method", "systemd-boot", "--yes"]);
    assert!(!out.status.success());
    assert!(text(&out).contains("--console pro-ii"), "{}", text(&out));
    computer.run(&["apply", "--method", "systemd-boot", "--yes", "--console", "duo"]);
    assert!(computer.read("cmdline").contains("usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:"));
    computer.plug("8-3", "0abc");
    computer.write("usb/8-3:1.9/bInterfaceClass", "03\n");
    computer.write("cmdline", "quiet\n");
    computer.run(&["apply", "--method", "systemd-boot", "--yes"]);
    assert_eq!(computer.read("cmdline"), "quiet usbhid.quirks=0x19f7:0x0abc:0x00000400\n");
}
