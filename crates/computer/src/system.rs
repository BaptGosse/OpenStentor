//! What the running system lets a program do with the sound of other programs.
//!
//! Only PipeWire, on Linux, has an interface to move another program's sound and to build
//! combined sources. Windows and macOS keep that choice to themselves; there the interface says
//! so and opens the settings where the user makes it.

#[cfg_attr(target_os = "linux", path = "system/linux.rs")]
#[cfg_attr(target_os = "macos", path = "system/macos.rs")]
#[cfg_attr(target_os = "windows", path = "system/windows.rs")]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", target_os = "windows")),
    path = "system/other.rs"
)]
mod current;

pub use current::{ROUTING, is_executable};

/// What OpenStentor can do with the sound of the computer here, in words for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Routing {
    /// Whether OpenStentor itself can send an application to a channel of the console.
    pub by_openstentor: bool,
    pub title: &'static str,
    pub explanation: &'static str,
    /// What the user can do instead, in order.
    pub steps: &'static [&'static str],
    /// Address of the settings page of the system, to open with the usual program for links.
    pub settings: Option<&'static str>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_that_cannot_route_says_what_to_do_instead() {
        let routing = std::hint::black_box(ROUTING);
        assert!(!routing.title.is_empty());
        assert!(routing.by_openstentor || !routing.explanation.is_empty());
        assert!(routing.settings.is_none_or(|url| url.contains(':')));
    }
}
