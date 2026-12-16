use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use opencaster_device::reconnect::{Patience, Watchdog};
use opencaster_device::{
    Capabilities, Event, ExportOptions, Health, Session, SessionError, Show, Transport, controls,
};
use opencaster_protocol::{Change, Node};

use crate::shows;
use crate::view::{self, ConsoleState};

/// Renders the diagnostics report for the session it is called with.
pub type Diagnose = Arc<dyn Fn(Health) -> String + Send + Sync>;

/// A connected console with an up-to-date mirror of its state.
pub struct Backend<T: Transport> {
    session: Session<T>,
    device: String,
    firmware: Option<String>,
    diagnose: Option<Diagnose>,
    capabilities: Capabilities,
}

impl<T: Transport> Backend<T> {
    pub fn connect(transport: T, firmware: Option<String>, timeout: Duration) -> Result<Self, SessionError> {
        let mut session = Session::new(transport);
        session.start()?;
        session.wait_full_sync(timeout)?;
        let device = session.name().unwrap_or("RØDECaster").to_string();
        Ok(Backend { session, device, firmware, diagnose: None, capabilities: Capabilities::from_env() })
    }

    pub fn session_mut(&mut self) -> &mut Session<T> {
        &mut self.session
    }

    /// Behaviour that is off until it has been checked on a console, read from
    /// `OPENCASTER_CAPABILITIES` when connecting.
    pub fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    pub fn set_capabilities(&mut self, capabilities: Capabilities) {
        self.capabilities = capabilities;
    }

    /// Replaces the session watchdog (delays, clock).
    pub fn set_watchdog(&mut self, watchdog: Watchdog) {
        self.session.set_watchdog(watchdog);
    }

    pub fn set_patience(&mut self, patience: Patience) {
        self.session.set_patience(patience);
    }

    pub fn patience(&self) -> Patience {
        self.session.patience()
    }

    pub fn health(&self) -> Health {
        self.session.health()
    }

    /// Sets what [`Backend::diagnose`] answers with.
    pub fn set_diagnose(&mut self, diagnose: Diagnose) {
        self.diagnose = Some(diagnose);
    }

    /// The diagnostics report, when the connection loop provides one.
    pub fn diagnose(&self) -> Option<String> {
        self.diagnose.as_ref().map(|d| d(self.session.health()))
    }

    /// Applies pending changes; returns true when the console state changed.
    pub fn pump(&mut self, wait: Duration) -> Result<bool, SessionError> {
        let events = self.session.drain(wait)?;
        Ok(events.iter().any(|e| !matches!(e, Event::Name(_))))
    }

    /// Applies pending changes and returns them.
    pub fn events(&mut self, wait: Duration) -> Result<Vec<Event>, SessionError> {
        self.session.drain(wait)
    }

    /// Sets a strip's level (0 to 1) on the console. A virtual strip moves its fader. A physical
    /// strip is detached from its fader on the first call (its cells are unlinked) and keeps
    /// the level it is given until it is handed back, and only when
    /// [`Capability::PhysicalLevel`](opencaster_device::Capability::PhysicalLevel) is on.
    pub fn set_level(&mut self, strip: usize, level: f32) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let Some(target) = controls::strips(tree).into_iter().nth(strip) else { return Ok(()) };
        if target.is_virtual {
            for change in controls::level_writes(tree, &target, level) {
                self.apply(change)?;
            }
            return Ok(());
        }
        let Ok((detach, mut changes)) = controls::Detach::begin(tree, &target, &self.capabilities) else {
            return Ok(());
        };
        changes.extend(detach.write(tree, level));
        changes.extend(controls::detached_level_writes(tree, &target, level));
        for change in changes {
            self.apply(change)?;
        }
        drop(detach);
        Ok(())
    }

    pub fn toggle_mute(&mut self, strip: usize) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let Some(target) = controls::strips(tree).into_iter().nth(strip) else { return Ok(()) };
        let muted = target
            .channel
            .as_ref()
            .and_then(|c| tree.at(c))
            .and_then(|c| c.prop("channelOutputMute"))
            .and_then(opencaster_protocol::Value::as_bool)
            .unwrap_or(false);
        match controls::mute_write(&target, !muted) {
            Some(change) => self.apply(change),
            None => Ok(()),
        }
    }

    /// Presses a front-panel button (pad of the selected bank, or listen of a physical strip).
    pub fn press(&mut self, button: controls::Button) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let button = match button {
            controls::Button::Pad(slot) => {
                let bank = opencaster_device::pads::selected_bank(tree).unwrap_or(0);
                controls::Button::Pad(bank * opencaster_device::pads::Grid::of(tree).per_bank() + slot)
            }
            other => other,
        };
        for change in controls::press_writes(tree, button) {
            self.apply(change)?;
        }
        Ok(())
    }

    /// Computes writes from the current state and sends them in order.
    pub fn edit(&mut self, edit: crate::pages::EditFn) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        for change in edit(tree) {
            self.session.send_change(change)?;
        }
        Ok(())
    }

    /// Like [`Backend::edit`], for writes that need the consent of the guard: the permits are held
    /// while the writes are sent, on this thread.
    pub fn edit_guarded(&mut self, edit: crate::pages::GuardedEditFn) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let (changes, dangers) = edit(tree);
        let _permits: Vec<opencaster_device::guard::Permit> =
            dangers.into_iter().map(opencaster_device::guard::Permit::grant).collect();
        for change in changes {
            self.session.send_change(change)?;
        }
        Ok(())
    }

    /// Shows the next (`step` > 0) or previous pad bank on the console.
    pub fn step_bank(&mut self, step: i32) -> Result<(), SessionError> {
        use opencaster_device::pads;
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let current = pads::selected_bank(tree).unwrap_or(0) as i32;
        let next = (current + step).rem_euclid(pads::BANKS as i32) as usize;
        match pads::selected_bank_write(tree, next) {
            Some(change) => self.apply(change),
            None => Ok(()),
        }
    }

    fn apply(&mut self, change: Change) -> Result<(), SessionError> {
        match change {
            Change::PropertyChanged { path, name, value } => self.session.set_property(path, &name, value),
            _ => Ok(()),
        }
    }

    /// Sends one property change and applies it to the local mirror.
    pub fn set(
        &mut self,
        path: Vec<usize>,
        name: &str,
        value: opencaster_protocol::Value,
    ) -> Result<(), SessionError> {
        self.session.set_property(path, name, value)
    }

    pub fn tree(&self) -> Option<&Node> {
        self.session.tree()
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    pub fn firmware(&self) -> Option<&str> {
        self.firmware.as_deref()
    }

    pub fn state(&self) -> ConsoleState {
        let tree = self.session.tree();
        ConsoleState {
            device: self.device.clone(),
            firmware: self.firmware.clone(),
            show: tree.map(view::show_name).unwrap_or_default(),
            strips: tree.map(view::strips).unwrap_or_default(),
            bank: tree.map(|t| view::pads(t).0).unwrap_or(0),
            pads: tree.map(|t| view::pads(t).1).unwrap_or_default(),
            tree: tree.map(|t| std::sync::Arc::new(t.clone())),
        }
    }

    pub fn snapshot(&self, include_sensitive: bool) -> Option<Show> {
        let tree = self.session.tree()?;
        Some(Show::from_tree(
            tree,
            &self.device,
            self.firmware.as_deref(),
            ExportOptions { include_sensitive },
        ))
    }

    /// Saves the current show into `dir` and returns the new file.
    pub fn export(&self, dir: &Path, include_sensitive: bool) -> Result<PathBuf, String> {
        let mut show = self.snapshot(include_sensitive).ok_or("the console state is not available yet")?;
        shows::save(&mut show, dir).map_err(|e| e.to_string())
    }

    /// Compares the show saved at `path` with the console.
    pub fn compare(&self, path: &Path) -> Result<shows::Comparison, String> {
        let tree = self.session.tree().ok_or("the console state is not available yet")?;
        shows::compare(path, tree, self.firmware.as_deref())
    }

    /// What changed on the console since the show at `path` was saved.
    pub fn changes_since(&self, path: &Path) -> Result<shows::Comparison, String> {
        let tree = self.session.tree().ok_or("the console state is not available yet")?;
        shows::changes_since(path, tree, &self.device, self.firmware.as_deref())
    }

    /// Restores a show on the console: see [`opencaster_device::restore::execute::run`].
    pub fn restore(
        &mut self,
        request: &opencaster_device::restore::execute::Request,
        controls: &opencaster_device::restore::execute::Controls,
        host: &mut dyn opencaster_device::restore::execute::Host,
        progress: &mut dyn FnMut(opencaster_device::restore::execute::Progress),
    ) -> opencaster_device::restore::execute::Report {
        opencaster_device::restore::execute::run(&mut self.session, request, controls, host, progress)
    }

    /// Saves an automatic backup of the console as the preferences ask.
    pub fn auto_backup(
        &self,
        shows_dir: &Path,
        settings: crate::backups::Settings,
        trash: &dyn shows::Trash,
    ) -> crate::backups::AutoResult {
        match self.session.tree() {
            Some(tree) => crate::backups::auto_backup(
                shows_dir,
                tree,
                &self.device,
                self.firmware.as_deref(),
                settings,
                trash,
            ),
            None => crate::backups::AutoResult::Failed("the console state is not available yet".into()),
        }
    }

    pub fn transport_mut(&mut self) -> &mut T {
        self.session.transport_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencaster_device::SimulatedConsole;
    use opencaster_protocol::{Change, Value};

    fn demo() -> Backend<SimulatedConsole> {
        Backend::connect(SimulatedConsole::sample(), Some("1.7.7".into()), Duration::from_secs(1))
            .expect("connect")
    }

    #[test]
    fn state_reflects_live_changes() {
        let mut backend = demo();
        assert_eq!(backend.device(), "Simulated RØDECaster");
        assert!(!backend.pump(Duration::ZERO).expect("pump"));
        backend.transport_mut().change(Change::PropertyChanged {
            path: vec![0, 0],
            name: "faderLevel".into(),
            value: Value::Int(127),
        });
        assert!(backend.pump(Duration::from_millis(5)).expect("pump"));
        assert!((backend.state().strips[0].level - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn export_writes_a_redacted_show() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = demo().export(dir.path(), false).expect("export");
        let show = Show::load(&path).expect("load");
        assert_eq!(show.name, "Studio");
        assert_eq!(show.firmware.as_deref(), Some("1.7.7"));
        assert!(show.exported_at.is_some());
        assert!(!show.redacted.is_empty());
    }
}
