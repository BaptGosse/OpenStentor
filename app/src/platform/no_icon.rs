//! The systems where OpenStentor puts no icon in the notification area yet.

use std::sync::{Arc, Mutex};

use crate::background::{TrayActions, TrayState};

pub struct Handle;

impl Handle {
    pub fn stop(self) {}

    pub fn refresh(&self) {}
}

pub fn spawn(_actions: TrayActions, _state: Arc<Mutex<TrayState>>) -> Result<Handle, String> {
    Err("the notification area is only supported on Linux".into())
}

/// What to tell the person when the system has no place for the icon, if it is a known one.
pub fn missing_host_hint() -> Option<String> {
    None
}
