//! What the user can do about a connection problem, as data the interface displays as it is:
//! a title and an ordered list of steps, some with the exact command to run.
//!
//! OpenStentor never runs these commands itself.

use crate::platform;
use openstentor_i18n::tr;

/// The rule that gives the logged-in user access to the console's control interface.
pub const UDEV_RULE: &str = include_str!("../../../packaging/linux/70-openstentor.rules");

/// What went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The system refuses to let this user open the console.
    NoAccess,
    /// Another program holds the console.
    Busy,
    /// No console is connected.
    Gone,
    /// The console would freeze when OpenStentor closes it.
    Unprotected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub text: String,
    /// Exact command to run, when there is one.
    pub command: Option<String>,
}

impl Step {
    pub fn text(text: impl Into<String>) -> Step {
        Step { text: text.into(), command: None }
    }

    pub fn run(text: impl Into<String>, command: impl Into<String>) -> Step {
        Step { text: text.into(), command: Some(command.into()) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remedy {
    pub problem: Problem,
    pub title: String,
    pub steps: Vec<Step>,
    /// Steps that work until the next restart, without changing the system for good.
    pub temporary: Vec<Step>,
}

impl Remedy {
    /// Every command of the remedy, in order.
    pub fn commands(&self) -> Vec<&str> {
        self.steps.iter().filter_map(|s| s.command.as_deref()).collect()
    }

    /// The remedy as plain text, for a terminal or a clipboard.
    pub fn to_text(&self) -> String {
        let mut out = format!("{}\n", self.title);
        for (i, step) in self.steps.iter().enumerate() {
            out.push_str(&format!("{}. {}\n", i + 1, step.text));
            if let Some(command) = &step.command {
                out.push_str(&format!("     {command}\n"));
            }
        }
        if !self.temporary.is_empty() {
            out.push_str(&tr!("Until the next restart only:\n"));
            for step in &self.temporary {
                out.push_str(&format!("- {}\n", step.text));
                if let Some(command) = &step.command {
                    out.push_str(&format!("     {command}\n"));
                }
            }
        }
        out
    }
}

/// The udev rule lines, without comments.
pub fn udev_rule_lines() -> Vec<&'static str> {
    UDEV_RULE.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}

/// No access: on Linux the udev rule is missing or not applied yet.
pub fn no_access() -> Remedy {
    Remedy {
        problem: Problem::NoAccess,
        title: tr!("OpenStentor is not allowed to open the console"),
        steps: if platform::HAS_DEVD_RULE {
            devd_steps()
        } else if platform::HAS_ACCESS_RULE {
            rule_steps()
        } else {
            account_steps()
        },
        temporary: Vec::new(),
    }
}

/// FreeBSD: the driver is a module, and the node is only open to root until a `devd` rule of the
/// package gives it to the group of the console.
fn devd_steps() -> Vec<Step> {
    vec![
        Step::run(
            tr!("Load the driver that gives programs raw access to USB HID devices, now and at every start."),
            "sudo kldload hidraw; sudo sysrc -f /boot/loader.conf hidraw_load=YES",
        ),
        Step::run(
            tr!("Join the group that may open the console, then log in again."),
            "sudo pw groupmod openstentor -m \"$USER\"",
        ),
        Step::run(
            tr!("Give that group the console: now, each time it is plugged in and at every start."),
            "sudo sysrc openstentor_hidraw_enable=YES; sudo service devd restart; sudo service openstentor_hidraw start",
        ),
        Step::text(tr!("OpenStentor connects by itself as soon as the rule is active.")),
    ]
}

fn rule_steps() -> Vec<Step> {
    let rule = udev_rule_lines().join("\\n");
    vec![
        Step::run(
            tr!("Install the rule that gives your user access to the console."),
            format!("printf '{rule}\\n' | sudo tee /etc/udev/rules.d/70-openstentor.rules"),
        ),
        Step::run(
            tr!("Apply it without restarting."),
            "sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb",
        ),
        Step::text(tr!("OpenStentor connects by itself as soon as the rule is active.")),
    ]
}

/// For the systems where every user may open a USB device that is not a keyboard or a mouse.
fn account_steps() -> Vec<Step> {
    vec![
        Step::text(tr!(
            "Close the programs that use the console, for example the official RØDE application."
        )),
        Step::text(tr!("Unplug the console and plug it in again: OpenStentor connects by itself.")),
        Step::text(tr!(
            "If it is refused again, a security program or the administrator of the computer may forbid it."
        )),
    ]
}

/// Busy: another program has the console. `holders` are the names of the programs, if known.
pub fn busy(holders: &[String]) -> Remedy {
    let close = match holders {
        [] => tr!("Close the program that uses it, for example the official RØDE application."),
        names => tr!("Close {who}, for example the official RØDE application.", who = names.join(", ")),
    };
    Remedy {
        problem: Problem::Busy,
        title: tr!("Another program is using the console"),
        steps: vec![
            Step::text(close),
            Step::text(tr!("OpenStentor connects by itself once the console is free.")),
        ],
        temporary: Vec::new(),
    }
}

/// Gone: nothing is connected.
pub fn gone() -> Remedy {
    Remedy {
        problem: Problem::Gone,
        title: tr!("No console found"),
        steps: vec![
            Step::text(tr!("Check that the console is powered on and that its USB cable is plugged in.")),
            Step::text(tr!(
                "Try another USB port, or plug the cable straight into the computer instead of a hub."
            )),
            Step::text(tr!("A console restart takes about eight seconds: OpenStentor reconnects by itself.")),
        ],
        temporary: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_command_matches_the_packaged_rule() {
        let rule = udev_rule_lines();
        assert!(!rule.is_empty());
        assert!(rule.iter().all(|l| l.contains("19f7")));
        let command = rule_steps()[0].command.clone().expect("a command");
        for line in rule {
            assert!(command.contains(line), "{line}");
        }
        assert!(command.contains("/etc/udev/rules.d/"));
    }

    #[test]
    fn the_steps_of_freebsd_load_the_driver_and_give_the_group_the_node() {
        let steps = devd_steps();
        let commands: Vec<&str> = steps.iter().filter_map(|s| s.command.as_deref()).collect();
        assert!(commands[0].contains("kldload hidraw"));
        assert!(commands[1].contains("openstentor"));
        for part in ["openstentor_hidraw_enable=YES", "service devd restart", "openstentor_hidraw start"] {
            assert!(commands[2].contains(part), "{part}");
        }
        assert!(commands.iter().all(|c| !c.contains('!')));
    }

    #[test]
    fn every_remedy_has_steps_and_text() {
        assert!(account_steps().iter().all(|s| s.command.is_none()));
        for r in [no_access(), busy(&[]), busy(&["rode-app".into()]), gone()] {
            assert!(!r.title.is_empty() && !r.steps.is_empty());
            assert!(r.to_text().starts_with(&r.title));
        }
        assert!(busy(&["rode-app".into()]).steps[0].text.contains("rode-app"));
    }
}
