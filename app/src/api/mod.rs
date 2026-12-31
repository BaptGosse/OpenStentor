//! Automation interface: every control of the console as a typed command, served on a local
//! socket and, when the user turns them on, over WebSocket and OSC.
//!
//! [`types`] and [`exec`] know nothing about transports. [`dispatch`] adds JSON-RPC 2.0,
//! [`socket`], [`ws`], [`osc`], [`remote`] and [`dock`] carry it, and [`local`] lets the command line run the same
//! commands on a console it opens itself when the application is not running.

pub mod broadcast;
pub mod compositions;
pub mod dispatch;
pub mod dock;
pub mod error;
pub mod exec;
pub mod hub;
pub mod local;
pub mod midi;
pub mod obs;
pub mod obs_show;
pub mod osc;
pub mod read;
pub mod remote;
pub mod roster;
pub mod service;
pub mod socket;
pub mod sounds;
pub mod tiles;
pub mod token;
pub mod types;
pub mod video_pads;
mod web;
pub mod ws;

pub use dispatch::Api;
pub use error::{ApiError, ErrorCode};
pub use hub::Hub;
pub use roster::Roster;
pub use service::Service;
pub use types::{Command, Event, VERSION};
