//! The `openstentor-guard` program and the files that start it. No device is opened here.

#![cfg(target_os = "linux")]

use std::process::{Command, Output};

use openstentor_device::freeze_guard::{PROGRAM, STATE_DIR};

const UNIT: &str = include_str!("../../../packaging/linux/openstentor-guard@.service.in");
const RULE: &str = include_str!("../../../packaging/linux/71-openstentor-guard.rules");

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_openstentor-guard"))
        .args(args)
        .env_remove("NOTIFY_SOCKET")
        .output()
        .expect("the guard runs")
}

#[test]
fn it_wants_one_node_and_refuses_anything_else() {
    assert_eq!(run(&[]).status.code(), Some(2));
    assert_eq!(run(&["/dev/hidraw1", "/dev/hidraw2"]).status.code(), Some(2));
    for path in ["/dev/null", "/dev/sda", "/dev/hidraw", "/etc/passwd"] {
        let out = run(&[path]);
        assert_eq!(out.status.code(), Some(1), "{path}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("/dev/hidrawN"), "{path}");
    }
    assert_eq!(run(&["/dev/hidraw99999"]).status.code(), Some(1), "nothing is plugged there");
}

fn setting(key: &str) -> Vec<&str> {
    UNIT.lines().filter_map(|l| l.strip_prefix(key)?.strip_prefix('=')).collect()
}

#[test]
fn the_unit_runs_the_guard_on_its_own_node_and_lets_it_open_nothing_else() {
    assert_eq!(setting("ExecStart"), [format!("@LIBEXEC@/{PROGRAM} /dev/%i")]);
    assert_eq!(setting("RuntimeDirectory"), [format!("{}/%i", STATE_DIR.trim_start_matches("/run/"))]);
    assert_eq!(setting("DevicePolicy"), ["closed"]);
    assert_eq!(setting("DeviceAllow"), ["/dev/%i r"]);
    assert_eq!(setting("CapabilityBoundingSet"), [""]);
    assert_eq!(setting("RestrictAddressFamilies"), ["AF_UNIX"]);
    assert_eq!(setting("BindsTo"), ["dev-%i.device"]);
    assert_eq!(setting("Restart"), ["on-failure"]);
    assert!(!UNIT.contains("[Install]"), "only a console starts it");
}

#[test]
fn the_rule_starts_one_unit_per_node_without_a_list_of_products() {
    assert!(RULE.contains("ENV{SYSTEMD_WANTS}+=\"openstentor-guard@%k.service\""));
    assert!(RULE.contains("TAG+=\"systemd\""));
    assert!(RULE.contains("ATTRS{bInterfaceNumber}==\"09\""));
    assert!(!RULE.contains("idProduct"));
}
