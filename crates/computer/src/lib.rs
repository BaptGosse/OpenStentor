//! Computer audio integration for the RØDECaster Pro II.
//!
//! The console and the computer behave as one mixer: this crate shows which application plays on
//! which console channel, moves it, remembers the choice and builds ready-made microphone sources.
//! It has no user interface and no binding to libpipewire: it follows `pw-dump --monitor` and acts
//! through `pw-metadata` and `wpctl`.
//!
//! - [`tools`]: locating and running the PipeWire command line tools.
//! - [`graph`]: the live graph, fed by [`monitor`].
//! - [`console`]: USB mode, card profile and the names of the console's channels, including the
//!   line to fader mapping the level meters can share.
//! - [`apps`]: applications, streams and other devices ([`apps::Overview`]).
//! - [`actions`]: moving streams, volume, mute, card profile.
//! - [`rules`]: remembered routing, applied when a stream appears.
//! - [`presets`]: suggested routing splits.
//! - [`combined`]: combined microphone sources as PipeWire configuration fragments.
//! - [`guest`]: links to a VDO.Ninja room and the routing of a call app to the chat channel.
//! - [`flow`]: feedback loop detection and recognition of hand-made equivalents.
//! - [`system`]: what the operating system allows; everything else here is for PipeWire.
//! - [`diagnosis`]: what is wrong between the computer and the console.
//! - [`demo`]: recorded samples of a computer, for demo modes.

pub mod actions;
pub mod apps;
pub mod combined;
pub mod console;
pub mod demo;
pub mod diagnosis;
pub mod error;
pub mod flow;
pub mod fold;
pub mod graph;
pub mod guest;
pub mod monitor;
pub mod presets;
pub mod rules;
pub mod sounds;
pub mod system;
pub mod tools;

pub use actions::Controller;
pub use apps::{Application, Overview, Stream};
pub use console::{CaptureChannel, ChannelMap, Console, PlaybackChannel, UsbMode};
pub use error::{Error, FileError};
pub use graph::Graph;
pub use monitor::{Monitor, MonitorEvent};
pub use tools::{Tool, ToolReport, Tools};
