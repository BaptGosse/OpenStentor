//! The systems where OpenStentor puts no icon in the notification area yet.

use crate::background::TrayActions;

pub struct Handle;

impl Handle {
    pub fn stop(self) {}
}

pub fn spawn(_actions: TrayActions) -> Result<Handle, String> {
    Err("the notification area is only supported on Linux".into())
}
