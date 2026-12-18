//! Linux: the freedesktop conventions, PipeWire and ALSA.

use std::os::unix::net::UnixStream;

use openstentor_device::place::Owner;

use crate::meters::{Ballistics, CaptureKind, Meters, captures_of, fader_counts};
use crate::worker::{MeterFrame, meter_frame_for};

#[path = "linux_keys.rs"]
pub mod keys;
#[path = "alsa_midi.rs"]
pub mod midi;
#[path = "enigo_keys.rs"]
mod native_keys;
#[path = "hotkeys.rs"]
mod native_shortcuts;
#[path = "notify_dbus.rs"]
pub mod notify;
#[path = "portal_keys.rs"]
mod portal_keys;
#[path = "portal_shortcuts.rs"]
mod portal_shortcuts;
#[path = "route.rs"]
mod route;
#[path = "linux_shortcuts.rs"]
pub mod shortcuts;
#[path = "status_icon.rs"]
pub mod tray;

pub use super::freedesktop::*;
pub use super::unix::{create_private, random, report_failure};

/// Whether levels can be measured on this system.
pub const METERS: bool = true;

/// Whether the console's USB audio can be recorded to files on this computer.
pub const RECORDS: bool = true;

/// Starts measuring the audio levels of the console `owner` with PipeWire; each call of the returned
/// function gives the latest frame. `None` when its audio cannot be captured, or when nothing tells
/// which of several sound cards is its own.
pub fn meter_source(owner: &Owner) -> Option<Box<dyn FnMut() -> MeterFrame>> {
    let mut captures = captures_of(Some(owner)).ok()?.into_iter();
    let capture = captures.find(|c| c.kind == CaptureKind::Multitrack)?;
    let meters = Meters::start_with(&capture, Ballistics::default(), None).ok()?;
    let tracks = capture.tracks();
    let faders = fader_counts(capture.product_id);
    Some(Box::new(move || meter_frame_for(faders, &tracks, &meters.snapshot().levels)))
}

/// User at the other end of a socket.
pub fn peer_uid(stream: &UnixStream) -> Option<u32> {
    rustix::net::sockopt::socket_peercred(stream).ok().map(|peer| peer.uid.as_raw())
}
