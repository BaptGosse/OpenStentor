//! A system where this program does not press keys for a pad: it has no permission to ask for.

use crate::platform::unavailable;

pub fn offered() -> bool {
    false
}

pub fn allowed() -> bool {
    false
}

pub fn allow() -> Result<(), String> {
    Err(unavailable("Pressing a key").to_string())
}

pub fn press(_sequence: &[i32]) -> Result<(), String> {
    Err(unavailable("Pressing a key").to_string())
}
