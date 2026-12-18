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

/// The program and its arguments that announce a `_http._tcp` service. `avahi` tells which program
/// is meant, since the two have different arguments.
pub fn arguments(avahi: bool, name: &str, port: u16, path: &str) -> Vec<String> {
    let txt = format!("path=/{path}");
    if avahi {
        vec![name.into(), "_http._tcp".into(), port.to_string(), txt]
    } else {
        vec!["-R".into(), name.into(), "_http._tcp".into(), ".".into(), port.to_string(), txt]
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
            ["Studio", "_http._tcp", "9174", "path=/listen"]
        );
        assert_eq!(
            arguments(false, "Studio", 9174, "listen"),
            ["-R", "Studio", "_http._tcp", ".", "9174", "path=/listen"]
        );
        assert_eq!(default_name("desk"), "OpenStentor on desk");
    }
}
