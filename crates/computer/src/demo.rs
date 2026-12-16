//! Recorded and synthetic `pw-dump` samples, for demo modes and tests of applications built on
//! this crate. Everything identifying was replaced when the samples were made.

/// A console in dynamic multitrack mode with applications, a hand-made combined source and the
/// built-in sound card of the computer.
pub const DYNAMIC: &str = include_str!("../tests/fixtures/dynamic.json");

/// The same computer with the console in basic stereo mode, where nothing can be routed.
pub const BASIC: &str = include_str!("../tests/fixtures/basic.json");
