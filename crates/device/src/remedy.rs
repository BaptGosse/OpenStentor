//! What the user can do about a connection problem, as data the interface displays as it is:
//! a title and an ordered list of steps, some with the exact command to run.
//!
//! OpenCaster never runs these commands itself.

/// The rule that gives the logged-in user access to the console's control interface.
pub const UDEV_RULE: &str = include_str!("../../../packaging/linux/70-opencaster.rules");

/// What went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The system refuses to let this user open the console.
    NoAccess,
    /// Another program holds the console.
    Busy,
    /// No console is connected.
    Gone,
    /// The console would freeze when OpenCaster closes it.
    Unprotected,
    /// Several consoles are connected and none is remembered.
    Several,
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
            out.push_str("Until the next restart only:\n");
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

/// No access: the udev rule is missing or not applied yet.
pub fn no_access() -> Remedy {
    let rule = udev_rule_lines().join("\\n");
    Remedy {
        problem: Problem::NoAccess,
        title: "OpenCaster is not allowed to open the console".into(),
        steps: vec![
            Step::run(
                "Install the rule that gives your user access to the console.",
                format!("printf '{rule}\\n' | sudo tee /etc/udev/rules.d/70-opencaster.rules"),
            ),
            Step::run(
                "Apply it without restarting.",
                "sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb",
            ),
            Step::text("OpenCaster connects by itself as soon as the rule is active."),
        ],
        temporary: Vec::new(),
    }
}

/// Busy: another program has the console. `holders` are the names of the programs, if known.
pub fn busy(holders: &[String]) -> Remedy {
    let who = match holders {
        [] => "the program that uses it".to_string(),
        names => names.join(", "),
    };
    Remedy {
        problem: Problem::Busy,
        title: "Another program is using the console".into(),
        steps: vec![
            Step::text(format!("Close {who}, for example the official RØDE application.")),
            Step::text("OpenCaster connects by itself once the console is free."),
        ],
        temporary: Vec::new(),
    }
}

/// Gone: nothing is connected.
pub fn gone() -> Remedy {
    Remedy {
        problem: Problem::Gone,
        title: "No console found".into(),
        steps: vec![
            Step::text("Check that the console is powered on and that its USB cable is plugged in."),
            Step::text(
                "Try another USB port, or plug the cable straight into the computer instead of a hub.",
            ),
            Step::text("A console restart takes about eight seconds: OpenCaster reconnects by itself."),
        ],
        temporary: Vec::new(),
    }
}

/// Several consoles are connected and none was chosen before.
pub fn several() -> Remedy {
    Remedy {
        problem: Problem::Several,
        title: "Several consoles are connected".into(),
        steps: vec![Step::text(
            "Choose the console OpenCaster should control; it will remember your choice.",
        )],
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
        let remedy = no_access();
        let command = remedy.commands()[0].to_string();
        for line in rule {
            assert!(command.contains(line), "{line}");
        }
        assert!(command.contains("/etc/udev/rules.d/"));
    }

    #[test]
    fn every_remedy_has_steps_and_text() {
        for r in [no_access(), busy(&[]), busy(&["rode-app".into()]), gone(), several()] {
            assert!(!r.title.is_empty() && !r.steps.is_empty());
            assert!(r.to_text().starts_with(&r.title));
        }
        assert!(busy(&["rode-app".into()]).steps[0].text.contains("rode-app"));
    }
}
