//! Support for the TC-Helicon GoXLR and GoXLR Mini through the GoXLR Utility daemon.
//!
//! The daemon owns the USB device. This crate talks to it over its WebSocket and never opens the
//! device itself.
//!
//! - [`client`]: the connection, which keeps the status up to date and sends commands.
//! - [`model`]: a typed, read-only view of the status.
//! - [`command`]: the commands, in the shape the daemon reads.
//! - [`types`]: the names the daemon uses for channels, buttons, styles and so on.
//! - [`range`]: the values the daemon accepts.
//! - [`patch`]: JSON Patch (RFC 6902), which carries the changes.
//! - [`fake`]: a daemon for tests and demo mode.

#![forbid(unsafe_code)]

pub mod client;
pub mod command;
pub mod fake;
pub mod model;
pub mod patch;
pub mod protocol;
pub mod range;
pub mod types;
mod ws;

pub use client::{Client, DEFAULT_ADDRESS, Error, Event};
pub use command::Command;
pub use fake::{FakeDaemon, Fixture};
pub use model::{Mixer, Status};
pub use patch::{PatchError, PatchOp};
pub use protocol::{DaemonRequest, DaemonResponse, Request, Response};
