//! Announcing the stream on the local network (DNS-SD, also called Bonjour or Avahi), so that
//! players and phones list it by name. A helper program does it and ends with the feature.

use std::process::{Child, Command, Stdio};

use openstentor_device::transfer::find_program;
use openstentor_i18n::tr;

/// The announcement, which stops when dropped.
pub struct Announcement(Child);

impl Drop for Announcement {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The longest name of a service, in bytes.
pub const NAME_BYTES: usize = 63;

/// A name fit to hand to the announcing program: no control characters, no dash at the start (it
/// would be read as an option), at most [`NAME_BYTES`] bytes; `OpenStentor` when nothing is left.
pub fn service_name(name: &str) -> String {
    let kept: String = name.chars().filter(|c| !c.is_control()).collect();
    let mut kept = kept.trim_start_matches(|c: char| c == '-' || c.is_whitespace()).to_string();
    while kept.len() > NAME_BYTES {
        kept.pop();
    }
    let kept = kept.trim_end().to_string();
    if kept.is_empty() { "OpenStentor".into() } else { kept }
}

/// The program and its arguments that announce a `_http._tcp` service. `avahi` tells which program
/// is meant, since the two have different arguments. Avahi is given `--` before what is not an
/// option.
pub fn arguments(avahi: bool, name: &str, port: u16, path: &str) -> Vec<String> {
    let txt = format!("path=/{path}");
    let name = service_name(name);
    if avahi {
        vec!["--".into(), name, "_http._tcp".into(), port.to_string(), txt]
    } else {
        vec!["-R".into(), name, "_http._tcp".into(), ".".into(), port.to_string(), txt]
    }
}

/// The name the announcement carries when none is chosen.
pub fn default_name(host: &str) -> String {
    format!("OpenStentor on {host}")
}

pub fn publish(name: &str, port: u16, path: &str) -> Result<Announcement, String> {
    let (program, avahi) = if let Some(p) = find_program("avahi-publish-service") {
        (p, true)
    } else if let Some(p) = find_program("dns-sd") {
        (p, false)
    } else {
        return Err(tr!(
            "Not announced on the network: Avahi (avahi-publish-service) or dns-sd was not found"
        ));
    };
    Command::new(program)
        .args(arguments(avahi, name, port, path))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(Announcement)
        .map_err(|_| tr!("Not announced on the network: the announcing program did not start"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_program_gets_its_own_arguments() {
        assert_eq!(
            arguments(true, "Studio", 9174, "listen"),
            ["--", "Studio", "_http._tcp", "9174", "path=/listen"]
        );
        assert_eq!(
            arguments(false, "Studio", 9174, "listen"),
            ["-R", "Studio", "_http._tcp", ".", "9174", "path=/listen"]
        );
        assert_eq!(default_name("desk"), "OpenStentor on desk");
    }

    #[test]
    fn a_name_cannot_pass_for_an_option_nor_be_too_long() {
        assert_eq!(service_name("-oops"), "oops");
        assert_eq!(service_name("--version"), "version");
        assert_eq!(service_name(" - -x"), "x");
        assert_eq!(service_name("Studio\n1"), "Studio1");
        assert_eq!(service_name("---"), "OpenStentor");
        assert_eq!(service_name(""), "OpenStentor");
        assert_eq!(service_name(&"a".repeat(100)).len(), NAME_BYTES);
        let wide = service_name(&"é".repeat(64));
        assert!(wide.len() <= NAME_BYTES && wide.chars().all(|c| c == 'é'));
        for avahi in [true, false] {
            let args = arguments(avahi, "-evil", 9174, "listen");
            assert!(!args.iter().any(|a| a == "-evil"));
            let at = args.iter().position(|a| a == "evil").expect("name");
            assert!(args[..at].iter().all(|a| a == "--" || a == "-R"));
        }
    }
}
