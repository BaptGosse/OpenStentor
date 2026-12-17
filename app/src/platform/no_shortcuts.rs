//! A system with no portal for global shortcuts: this program does not register any there yet.

use std::sync::Arc;

use openstentor_i18n::tr;

use crate::platform::{Shortcut, ShortcutEvent, unavailable};

pub fn offered() -> bool {
    false
}

pub struct Session;

pub fn open(
    _wanted: Vec<Shortcut>,
    _on_event: Arc<dyn Fn(ShortcutEvent) + Send + Sync>,
) -> Result<Session, String> {
    Err(unavailable(&tr!("A global shortcut")).to_string())
}

impl Session {
    pub fn bind(&self) -> Result<Vec<(String, String)>, String> {
        Err(unavailable(&tr!("A global shortcut")).to_string())
    }

    pub fn close(&self) {}
}
