//! Protocol layer for RØDECaster Pro II consoles.
//!
//! The console exposes its whole state as a JUCE `ValueTree` and keeps it in sync with
//! `ValueTreeSynchroniser` messages carried over a vendor-defined USB HID interface:
//!
//! - [`value`]: JUCE `var` values and compressed integers;
//! - [`tree`]: `ValueTree` nodes;
//! - [`sync`]: full syncs and incremental changes (property set, child added…);
//! - [`usb`]: framing of messages into 256-byte HID reports.
//!
//! This crate performs no I/O. It is not affiliated with or endorsed by RØDE.

#![forbid(unsafe_code)]

pub mod sync;
pub mod tree;
pub mod usb;
pub mod value;

pub use sync::{Change, apply, decode, encode};
pub use tree::Node;
pub use value::{DecodeError, Value};
