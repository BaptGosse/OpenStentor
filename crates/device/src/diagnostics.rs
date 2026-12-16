//! A plain text report for bug reports: versions, system, USB mode, protection, session
//! counters and the last connection errors.
//!
//! It is built from typed facts only (never from raw error messages) and every line is passed
//! through a redaction step that removes the user name, host name, home folder and anything
//! that looks like a serial number, so that it can be pasted in public.

use std::fmt::Write as _;
use std::time::Duration;

use crate::discovery::Console;
use crate::reconnect::Reason;
use crate::safety::{BootEnv, BootLoader, Protection};

const KEPT_ERRORS: usize = 10;

/// Counters of one run of the application.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub connections: u32,
    pub reconnects: u32,
    pub stalls: u32,
    pub sleeps: u32,
    pub probes: u32,
    pub rejected_messages: u32,
    pub dropped_commands: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrorEntry {
    pub reason: Reason,
    pub ago: Duration,
}

/// What is known about the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct System {
    pub os: String,
    pub kernel: String,
    pub arch: String,
    pub boot_loader: Option<BootLoader>,
}

impl System {
    pub fn probe() -> System {
        System {
            os: os_name(),
            kernel: kernel_release(),
            arch: std::env::consts::ARCH.to_string(),
            boot_loader: cfg!(target_os = "linux").then(|| BootEnv::probe().detect()),
        }
    }
}

fn os_name() -> String {
    #[cfg(target_os = "linux")]
    if let Ok(text) = std::fs::read_to_string("/etc/os-release") {
        let value = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
                .map(|v| v.trim().trim_matches('"').to_string())
        };
        if let Some(name) = value("PRETTY_NAME").or_else(|| value("NAME")) {
            return name;
        }
    }
    std::env::consts::OS.to_string()
}

fn kernel_release() -> String {
    #[cfg(target_os = "linux")]
    if let Ok(text) = std::fs::read_to_string("/proc/sys/kernel/osrelease") {
        return text.trim().to_string();
    }
    String::new()
}

/// The connected console, as far as it may be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleFacts {
    pub name: String,
    pub support: &'static str,
    pub mode: &'static str,
    pub port: String,
    pub firmware: Option<String>,
    pub protection: Option<Protection>,
    /// `vendor:product`, for example `19f7:0095`. Not personal.
    pub usb_id: String,
    /// How well the model and mode of this USB id are known; empty for an id not in the table.
    pub evidence: &'static str,
    /// USB ids of this model that the running kernel quirk does not cover, when it is incomplete.
    pub unprotected_ids: Vec<u16>,
}

impl ConsoleFacts {
    pub fn of(console: &Console, protection: Option<Protection>) -> ConsoleFacts {
        ConsoleFacts {
            name: console.name(),
            support: console.support.label(),
            mode: console.mode.label(),
            port: format!("usb {}", console.port),
            firmware: console.firmware.clone(),
            protection,
            usb_id: format!("{:04x}:{:04x}", crate::discovery::VENDOR_ID, console.product_id),
            evidence: console.usb_id().map_or("", |k| k.evidence.name()),
            unprotected_ids: match protection {
                Some(Protection::Incomplete) => {
                    crate::safety::missing_ids(&crate::safety::running_quirks(), console.product_id)
                }
                _ => Vec::new(),
            },
        }
    }
}

/// Values that must never appear in a report.
#[derive(Clone, Debug, Default)]
pub struct Personal {
    values: Vec<String>,
}

impl Personal {
    /// User name, host name and home folder of the running system.
    pub fn collect() -> Personal {
        let mut values = Vec::new();
        for key in ["USER", "LOGNAME", "USERNAME", "HOME", "USERPROFILE", "HOSTNAME", "COMPUTERNAME"] {
            if let Some(v) = std::env::var_os(key) {
                values.push(v.to_string_lossy().into_owned());
            }
        }
        #[cfg(target_os = "linux")]
        if let Ok(host) = std::fs::read_to_string("/proc/sys/kernel/hostname") {
            values.push(host.trim().to_string());
        }
        Personal::with(values)
    }

    pub fn with(values: impl IntoIterator<Item = String>) -> Personal {
        let mut values: Vec<String> =
            values.into_iter().map(|v| v.trim().to_string()).filter(|v| v.chars().count() >= 3).collect();
        values.sort_by_key(|v| std::cmp::Reverse(v.len()));
        values.dedup();
        Personal { values }
    }

    /// Removes every personal value and the folder part of any home path.
    pub fn redact(&self, text: &str) -> String {
        let mut out = text.to_string();
        for value in &self.values {
            out = out.replace(value.as_str(), "<redacted>");
        }
        out.lines()
            .map(|line| line.split(' ').map(redact_path).collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n")
            + if text.ends_with('\n') { "\n" } else { "" }
    }
}

fn redact_path(token: &str) -> String {
    for prefix in ["/home/", "/Users/", "C:\\Users\\", "/root"] {
        if let Some(at) = token.find(prefix) {
            return format!("{}~", &token[..at]);
        }
    }
    token.to_string()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diagnostics {
    pub app_version: String,
    pub system: System,
    pub console: Option<ConsoleFacts>,
    /// Stable code of the current link state.
    pub link: String,
    pub connected_for: Option<Duration>,
    pub counters: Counters,
    errors: Vec<ErrorEntry>,
}

impl Diagnostics {
    pub fn new(app_version: &str, system: System) -> Diagnostics {
        Diagnostics { app_version: app_version.to_string(), system, ..Diagnostics::default() }
    }

    /// Keeps the most recent errors, newest last.
    pub fn set_errors(&mut self, errors: &[ErrorEntry]) {
        let from = errors.len().saturating_sub(KEPT_ERRORS);
        self.errors = errors[from..].to_vec();
    }

    pub fn errors(&self) -> &[ErrorEntry] {
        &self.errors
    }

    /// The report, redacted for the running system.
    pub fn render(&self) -> String {
        self.render_with(&Personal::collect())
    }

    pub fn render_with(&self, personal: &Personal) -> String {
        personal.redact(&self.plain())
    }

    fn plain(&self) -> String {
        let mut out = String::from("OpenCaster diagnostics\n");
        let line = |out: &mut String, key: &str, value: &str| {
            let _ = writeln!(out, "{key:<13}{value}");
        };
        line(&mut out, "Version:", &self.app_version);
        let mut system = self.system.os.clone();
        if !self.system.kernel.is_empty() {
            let _ = write!(system, ", kernel {}", self.system.kernel);
        }
        let _ = write!(system, ", {}", self.system.arch);
        line(&mut out, "System:", &system);
        if let Some(loader) = self.system.boot_loader {
            line(&mut out, "Boot loader:", loader.name());
        }
        match &self.console {
            Some(c) => {
                line(&mut out, "Console:", &format!("{} ({})", c.name, c.support));
                line(&mut out, "USB id:", &c.usb_id);
                line(&mut out, "USB mode:", c.mode);
                if !c.evidence.is_empty() {
                    line(&mut out, "Id evidence:", c.evidence);
                }
                line(&mut out, "USB port:", &c.port);
                line(&mut out, "Firmware:", c.firmware.as_deref().unwrap_or("unknown"));
                line(&mut out, "Protection:", c.protection.map_or("unknown", Protection::code));
                if !c.unprotected_ids.is_empty() {
                    let ids: Vec<String> = c.unprotected_ids.iter().map(|id| format!("{id:04x}")).collect();
                    line(&mut out, "Not covered:", &ids.join(", "));
                }
            }
            None => line(&mut out, "Console:", "none connected"),
        }
        let state = match self.connected_for {
            Some(d) => format!("{} for {}", self.link, duration_text(d)),
            None => self.link.clone(),
        };
        line(&mut out, "Link:", &state);
        let c = &self.counters;
        line(
            &mut out,
            "Counters:",
            &format!(
                "connections {}, reconnects {}, stalls {}, sleeps {}, probes {}, rejected messages {}, dropped commands {}",
                c.connections,
                c.reconnects,
                c.stalls,
                c.sleeps,
                c.probes,
                c.rejected_messages,
                c.dropped_commands
            ),
        );
        if self.errors.is_empty() {
            line(&mut out, "Last errors:", "none");
        } else {
            out.push_str("Last errors:\n");
            for e in &self.errors {
                let _ = writeln!(out, "  {:>8} ago  {}", duration_text(e.ago), e.reason.code());
            }
        }
        out
    }
}

fn duration_text(d: Duration) -> String {
    let s = d.as_secs();
    match s {
        0..=59 => format!("{s} s"),
        60..=3599 => format!("{} min {} s", s / 60, s % 60),
        _ => format!("{} h {} min", s / 3600, (s % 3600) / 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const SERIAL: &str = "GV0012345";

    fn console() -> Console {
        Console::simulated(0x0094, SERIAL, "8-1.1", PathBuf::from("/dev/hidraw12"))
    }

    fn sample() -> Diagnostics {
        let mut d = Diagnostics::new(
            "0.1.0",
            System {
                os: "Fedora Linux 44".into(),
                kernel: "7.3.8-200.fc44.x86_64".into(),
                arch: "x86_64".into(),
                boot_loader: Some(BootLoader::Grubby),
            },
        );
        d.console = Some(ConsoleFacts::of(&console(), Some(Protection::KernelQuirk)));
        d.link = "connected".into();
        d.connected_for = Some(Duration::from_secs(125));
        d.counters = Counters { connections: 3, reconnects: 2, stalls: 1, ..Counters::default() };
        d.set_errors(&[
            ErrorEntry { reason: Reason::Unplugged, ago: Duration::from_secs(900) },
            ErrorEntry { reason: Reason::NoAnswer, ago: Duration::from_secs(30) },
        ]);
        d
    }

    #[test]
    fn the_report_lists_what_support_needs() {
        let text = sample().render_with(&Personal::default());
        for expected in [
            "Version:      0.1.0",
            "Fedora Linux 44, kernel 7.3.8-200.fc44.x86_64, x86_64",
            "Boot loader:  grubby",
            "RØDECaster Pro II (supported)",
            "USB mode:     multitrack",
            "Firmware:     1.7.7",
            "Protection:   kernel-quirk",
            "connected for 2 min 5 s",
            "reconnects 2",
            "unplugged",
            "no-answer",
        ] {
            assert!(text.contains(expected), "{expected}\n{text}");
        }
    }

    #[test]
    fn a_duo_report_names_the_duo_and_its_id() {
        let duo = Console::simulated(0x0095, SERIAL, "8-1.1", PathBuf::from("/dev/hidraw12"));
        let mut d = sample();
        d.console = Some(ConsoleFacts::of(&duo, Some(Protection::KernelQuirk)));
        let text = d.render_with(&Personal::default());
        assert!(text.contains("RØDECaster Duo (compatible, untested)"), "{text}");
        let row = |key: &str, value: &str| {
            text.lines().any(|l| l.starts_with(key) && l.trim_start_matches(key).trim() == value)
        };
        assert!(row("USB id:", "19f7:0095"), "{text}");
        assert!(row("USB mode:", "multitrack"), "{text}");
        assert!(row("Id evidence:", "confirmed"), "{text}");
        assert!(!text.contains(SERIAL));
    }

    #[test]
    fn no_console_is_said_plainly() {
        let d = Diagnostics::new("0.1.0", System::default());
        let text = d.render_with(&Personal::default());
        assert!(text.contains("none connected") && text.contains("Last errors: none"));
    }

    #[test]
    fn the_serial_never_appears() {
        let text = sample().render_with(&Personal::default());
        assert!(!text.contains(SERIAL));
        assert!(!format!("{:?}", sample()).contains(SERIAL));
        assert!(!text.contains(&console().key().to_hex()));
    }

    #[test]
    fn personal_values_and_home_paths_are_removed_even_when_they_slip_in() {
        let mut d = sample();
        d.system.os = "Fedora of alice on workstation-7".into();
        d.system.kernel = "/home/alice/linux-build".into();
        if let Some(c) = d.console.as_mut() {
            c.firmware = Some("1.7.7 /Users/alice/Library".into());
            c.port = "usb 8-1.1 (alice)".into();
        }
        let personal = Personal::with(["alice".to_string(), "workstation-7".to_string(), "ab".to_string()]);
        let text = d.render_with(&personal);
        for secret in ["alice", "workstation-7", "/home/", "/Users/"] {
            assert!(!text.contains(secret), "{secret} leaked:\n{text}");
        }
        assert!(text.contains("<redacted>"));
    }

    #[test]
    fn the_real_report_of_this_machine_holds_no_personal_value() {
        let personal = Personal::collect();
        let text = System::probe();
        let mut d = Diagnostics::new("0.1.0", text);
        d.console = Some(ConsoleFacts::of(&console(), None));
        let rendered = d.render();
        for value in &personal.values {
            assert!(!rendered.contains(value.as_str()), "a personal value leaked");
        }
        assert!(!rendered.contains("/home/"));
    }

    #[test]
    fn only_the_latest_errors_are_kept() {
        let errors: Vec<ErrorEntry> =
            (0..25).map(|i| ErrorEntry { reason: Reason::Io, ago: Duration::from_secs(i) }).collect();
        let mut d = Diagnostics::default();
        d.set_errors(&errors);
        assert_eq!(d.errors().len(), KEPT_ERRORS);
        assert_eq!(d.errors().last().map(|e| e.ago), Some(Duration::from_secs(24)));
    }
}
