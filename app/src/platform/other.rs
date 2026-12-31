//! The BSDs and other Unix systems: the freedesktop conventions, without the console's audio and
//! MIDI.

use std::os::unix::net::UnixStream;

use openstentor_device::place::Owner;

use crate::worker::MeterFrame;

#[path = "portal_keys.rs"]
pub mod keys;
#[path = "notify_dbus.rs"]
pub mod notify;
#[path = "portal_shortcuts.rs"]
pub mod portal_shortcuts;
#[path = "no_icon.rs"]
pub mod tray;

pub use portal_shortcuts as shortcuts;

pub use super::freedesktop::*;
pub use super::unix::{create_private, random, report_failure};

pub const METERS: bool = false;
pub const RECORDS: bool = false;

pub fn meter_source(_owner: &Owner) -> Option<Box<dyn FnMut() -> MeterFrame>> {
    None
}

pub fn peer_uid(stream: &UnixStream) -> Option<u32> {
    nix::unistd::getpeereid(stream).ok().map(|(uid, _)| uid.as_raw())
}

/// The console's MIDI port, which these systems give no common access to.
pub mod midi {
    use std::io;
    use std::path::Path;
    use std::sync::atomic::AtomicBool;

    use crate::api::midi::Port;
    use crate::platform::unavailable;

    pub fn ports() -> Vec<Port> {
        Vec::new()
    }

    pub fn read(_path: &Path, _stop: &AtomicBool, _on_bytes: &mut dyn FnMut(&[u8])) -> io::Result<()> {
        Err(unavailable("MIDI"))
    }

    pub fn write(_path: &Path, _bytes: &[u8]) -> io::Result<()> {
        Err(unavailable("MIDI"))
    }
}
