//! Mixes made by OpenStentor itself from the console's multitrack channels.
//!
//! A [`Mix`] has a level, a mute, a pan and an "in the mix" switch for each channel of the console,
//! and is computed in Rust ([`dsp`]) from the capture that the network outputs already share
//! ([`crate::lan::bus`]). A mix is a source like any other: the network outputs, radio streaming
//! and other software (through PipeWire, see [`offer`]) all take it by its name, and a change
//! reaches them while they run. Mixes are kept per console ([`store`]) and never written to it.
//!
//! The page "Virtual channels" shows the same mixes as what goes in, what happens to it ([`chain`],
//! [`rack`]) and where it comes out.

pub mod chain;
pub mod chips;
pub mod desk;
pub mod dsp;
pub mod effects;
pub mod listen;
pub mod model;
pub mod monitor;
pub mod offer;
pub mod presets;
pub mod rack;
pub mod registry;
pub mod rows;
pub mod source;
pub mod starts;
pub mod store;
pub mod words;

pub use model::{Mix, Strip};
pub use registry::{Registry, shared};
