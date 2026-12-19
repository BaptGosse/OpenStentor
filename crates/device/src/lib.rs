//! Connection to RØDECaster Pro II consoles: transports, live session, freeze-safety checks,
//! a protocol-accurate simulator and show snapshots.
//!
//! Not affiliated with or endorsed by RØDE.

#![forbid(unsafe_code)]

pub mod advice;
pub mod arrange;
pub mod audio;
pub mod audio_cache;
pub mod cardcare;
pub mod channel_names;
pub mod channel_state;
pub mod codes;
pub mod controls;
pub mod diagnostics;
pub mod discovery;
#[cfg(target_os = "linux")]
pub mod freeze_guard;
pub mod guard;
pub mod inputs;
pub mod layout;
pub mod level;
pub mod mix_profiles;
pub mod mixes;
pub mod pads;
pub mod place;
pub mod platform;
pub mod processing;
pub mod quirks;
pub mod recfiles;
pub mod reconnect;
pub mod recordings;
pub mod remedy;
pub mod response;
pub mod restore;
pub mod safety;
pub mod sdcard;
pub mod session;
pub mod settings;
pub mod signal;
pub mod simulator;
pub mod snapshot;
pub mod transfer;
pub mod transport;
pub mod wavwriter;
pub mod wireless;

pub use codes::{Certainty, Coded};
pub use guard::{Capabilities, Capability, Plan, Risk};
pub use layout::{Layout, Model};
pub use session::{Event, Health, Session, SessionError};
pub use simulator::{DemoScene, SimulatedConsole, SimulatedDisks, SimulatedVolume};
pub use snapshot::{ExportOptions, Show, is_sensitive};
pub use transport::Transport;
