use openstentor_i18n::tr;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use openstentor_device::guard::Refusal;
use openstentor_device::reconnect::{Patience, Watchdog};
use openstentor_device::recordings::{RecorderClock, stamp_elapsed};
use openstentor_device::restore::execute::resync;
use openstentor_device::{
    Capabilities, Capability, Event, ExportOptions, Health, Session, SessionError, Show, Transport, controls,
};
use openstentor_protocol::{Change, Node};

use crate::channel_names::Names;
use crate::held::{Held, Next};
use crate::pages::{Gesture, GuardedEdit};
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
    names: Names,
    capabilities: Capabilities,
    /// What [`Backend::set_level`] unlinked on the physical strips.
    detached: controls::Detached,
    /// When the whole state was asked again and did not come.
    asked: Option<Instant>,
    /// The edit that waits for an answer of the console, and those that come after it.
    held: Option<Held>,
    later: VecDeque<Later>,
    /// Counts the recording time, which the console never pushes.
    clock: Mutex<RecorderClock>,
}

/// An edit that takes its turn: its writes are made from the state that the one before it left.
enum Later {
    Edit(GuardedEdit),
    Level { strip: usize, level: f32 },
    HandBack { strip: usize },
}

impl Later {
    fn gesture(&self) -> Option<Gesture> {
        match self {
            Later::Edit(edit) => edit.gesture,
            Later::Level { strip, .. } => Some(Gesture::Strip(*strip)),
            Later::HandBack { .. } => None,
        }
    }
}

/// How long the whole state may take to come when it is asked again.
const STATE_TIMEOUT: Duration = Duration::from_secs(2);
/// Time before it is asked once more after that.
const ASK_AGAIN: Duration = Duration::from_secs(10);

impl<T: Transport> Backend<T> {
    pub fn connect(transport: T, firmware: Option<String>, timeout: Duration) -> Result<Self, SessionError> {
        let mut session = Session::new(transport);
        session.start()?;
        session.wait_full_sync(timeout)?;
        let device = session.name().unwrap_or("RØDECaster").to_string();
        Ok(Backend {
            session,
            device,
            firmware,
            diagnose: None,
            names: Names::memory(),
            capabilities: Capabilities::from_env(),
            detached: controls::Detached::default(),
            asked: None,
            held: None,
            later: VecDeque::new(),
            clock: Mutex::default(),
        })
    }

    pub fn session_mut(&mut self) -> &mut Session<T> {
        &mut self.session
    }

    /// Behaviour that is off until it has been checked on a console: what `OPENSTENTOR_CAPABILITIES`
    /// and the preferences switch on.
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

    /// The names the person gave to the channels, which the state shows instead of their sources.
    pub fn set_names(&mut self, names: Names) {
        self.names = names;
    }

    pub fn names(&self) -> &Names {
        &self.names
    }

    /// Sets what [`Backend::diagnose`] answers with.
    pub fn set_diagnose(&mut self, diagnose: Diagnose) {
        self.diagnose = Some(diagnose);
    }

    /// The diagnostics report, when the connection loop provides one.
    pub fn diagnose(&self) -> Option<String> {
        self.diagnose.as_ref().map(|d| d(self.session.health()))
    }

    /// Applies pending changes and goes on with the edit that waited for them; returns true when the
    /// state changed. The error [`Refusal::StillLinked`] says that an edit was given up.
    pub fn pump(&mut self, wait: Duration) -> Result<bool, SessionError> {
        let events = self.session.drain(wait)?;
        let heard = events.iter().any(|e| !matches!(e, Event::Name(_)));
        if self.held.is_none() && self.later.is_empty() {
            return Ok(heard);
        }
        if let Some(held) = &mut self.held {
            held.hear(&events);
        }
        self.go_on()?;
        Ok(true)
    }

    /// Drops the edit being sent, with the other steps of its gesture. What else waits is kept: it is
    /// made from the state the console is in, and a source turned off is never lost.
    fn give_up(&mut self) {
        if let Some(gesture) = self.held.take().and_then(|held| held.gesture()) {
            self.later.retain(|later| later.gesture() != Some(gesture));
        }
    }

    /// Sends what can be sent of the edits, in order.
    fn go_on(&mut self) -> Result<(), SessionError> {
        loop {
            let Some(tree) = self.session.tree() else { return Ok(()) };
            if let Some(held) = &mut self.held {
                match held.next(tree) {
                    Next::Wait => return Ok(()),
                    Next::Done => self.held = None,
                    Next::GiveUp => {
                        self.give_up();
                        return Err(Refusal::StillLinked.into());
                    }
                    Next::Send(change) => {
                        let _permits = held.permits();
                        if let Err(e) = self.session.send_change(change) {
                            self.give_up();
                            return Err(e);
                        }
                    }
                }
                continue;
            }
            let Some(next) = self.later.pop_front() else { return Ok(()) };
            let gesture = next.gesture();
            let (changes, dangers) = match next {
                Later::Edit(edit) => (edit.make)(tree),
                Later::Level { strip, level } => {
                    let writes = detached_level(tree, strip, level, &self.capabilities, &mut self.detached);
                    (writes, Vec::new())
                }
                Later::HandBack { strip } => (self.detached.hand_back(tree, strip), Vec::new()),
            };
            self.held = Some(Held::new(changes, dangers).step_of(gesture));
        }
    }

    /// Listens to the console until `done` holds on its state; false when `limit` is over first.
    pub fn wait_until(
        &mut self,
        limit: Duration,
        done: impl Fn(&Node) -> bool,
    ) -> Result<bool, SessionError> {
        let deadline = Instant::now() + limit;
        loop {
            if self.session.tree().is_some_and(&done) {
                return Ok(true);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(false);
            }
            self.pump(left.min(Duration::from_millis(20)))?;
        }
    }

    /// Applies pending changes and returns them.
    pub fn events(&mut self, wait: Duration) -> Result<Vec<Event>, SessionError> {
        self.session.drain(wait)
    }

    /// Sets a strip's level (0 to 1) on the console. A virtual strip moves its fader. A physical
    /// strip is detached from its fader on the first call (its cells are unlinked) and keeps
    /// the level it is given until it is handed back, and only when
    /// [`Capability::PhysicalLevel`](openstentor_device::Capability::PhysicalLevel) is on.
    pub fn set_level(&mut self, strip: usize, level: f32) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let Some(target) = controls::strips(tree).into_iter().nth(strip) else { return Ok(()) };
        if target.is_virtual {
            for change in controls::level_writes(tree, &target, level) {
                self.apply(change)?;
            }
            return Ok(());
        }
        match self.later.back_mut() {
            Some(Later::Level { strip: same, level: wanted }) if *same == strip => *wanted = level,
            _ => self.later.push_back(Later::Level { strip, level }),
        }
        self.go_on()
    }

    /// Gives a physical strip back to its fader: only the outputs that [`Backend::set_level`]
    /// unlinked. Own levels of custom mixes, heard or not, are left as they are.
    pub fn hand_back(&mut self, strip: usize) -> Result<(), SessionError> {
        self.later.push_back(Later::HandBack { strip });
        self.go_on()
    }

    pub fn toggle_mute(&mut self, strip: usize) -> Result<(), SessionError> {
        let Some(tree) = self.session.tree() else { return Ok(()) };
        let Some(target) = controls::strips(tree).into_iter().nth(strip) else { return Ok(()) };
        let muted = target
            .channel
            .as_ref()
            .and_then(|c| tree.at(c))
            .and_then(|c| c.prop("channelOutputMute"))
            .and_then(openstentor_protocol::Value::as_bool)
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
                let bank = openstentor_device::pads::selected_bank(tree).unwrap_or(0);
                controls::Button::Pad(bank * openstentor_device::pads::Grid::of(tree).per_bank() + slot)
            }
            other => other,
        };
        for change in controls::press_writes(tree, button) {
            self.apply(change)?;
        }
        Ok(())
    }

    /// Makes sure that the state known here is the one of the console, before something that counts
    /// on the place of a node. After a lost message the answer is [`Refusal::OutOfStep`], and writes
    /// to the pads are refused until the next connection. With [`Capability::StateRequest`] the
    /// whole state is asked again first.
    pub fn be_sure(&mut self) -> Result<(), SessionError> {
        if !self.session.in_doubt() {
            return Ok(());
        }
        let asked = self.asked.is_some_and(|t| t.elapsed() < ASK_AGAIN);
        if asked || !self.capabilities.has(Capability::StateRequest) {
            return Err(Refusal::OutOfStep.into());
        }
        self.asked = Some(Instant::now());
        match resync(&mut self.session, STATE_TIMEOUT) {
            Ok(()) => {
                self.asked = None;
                Ok(())
            }
            Err(SessionError::Timeout) => Err(Refusal::OutOfStep.into()),
            Err(e) => Err(e),
        }
    }

    /// Asks the console for its whole state and takes it in place of what is known here, which after a
    /// write is only what was asked of it. False when the state did not come in time. Asking twice on one
    /// connection was tried on a RØDECaster Pro II (check `E09-30`).
    pub fn read_again(&mut self) -> Result<bool, SessionError> {
        match resync(&mut self.session, STATE_TIMEOUT) {
            Ok(()) => {
                self.asked = None;
                if let Some(held) = &mut self.held {
                    held.hear(&[Event::FullSync]);
                }
                Ok(true)
            }
            Err(SessionError::Timeout) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// [`Backend::be_sure`] for an edit whose writes are not known yet: the ones that count on it are
    /// refused one by one.
    fn prepare(&mut self) -> Result<(), SessionError> {
        match self.be_sure() {
            Err(e) if e.is_loss() => Err(e),
            _ => Ok(()),
        }
    }

    /// Computes writes from the current state and sends them in order.
    pub fn edit(&mut self, edit: crate::pages::EditFn) -> Result<(), SessionError> {
        self.prepare()?;
        let Some(tree) = self.session.tree() else { return Ok(()) };
        for change in edit(tree) {
            self.session.send_change(change)?;
        }
        Ok(())
    }

    /// Like [`Backend::edit`], for writes that need the consent of the guard: the permits are held
    /// while the writes are sent, on this thread. An edit that gives a source its own level on an
    /// output waits until the console has taken it off its fader, and the next ones after it:
    /// [`Backend::pump`] goes on with them. When the console does not answer, only that edit and the
    /// other steps of its gesture are given up. A step of a drag takes the place of the one that waits
    /// just before it.
    pub fn edit_guarded(&mut self, edit: GuardedEdit) -> Result<(), SessionError> {
        self.prepare()?;
        if matches!(self.later.back(), Some(Later::Edit(last)) if edit.replaces(last)) {
            self.later.pop_back();
        }
        self.later.push_back(Later::Edit(edit));
        self.go_on()
    }

    /// Shows the next (`step` > 0) or previous pad bank on the console.
    pub fn step_bank(&mut self, step: i32) -> Result<(), SessionError> {
        use openstentor_device::pads;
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
        value: openstentor_protocol::Value,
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
            strips: tree.map(|t| self.strips(t)).unwrap_or_default(),
            bank: tree.map(|t| view::pads(t).0).unwrap_or(0),
            pads: tree.map(|t| view::pads(t).1).unwrap_or_default(),
            tree: tree.map(|t| {
                let mut tree = t.clone();
                let elapsed = self.clock().observe_tree(&tree, Instant::now());
                stamp_elapsed(&mut tree, elapsed);
                Arc::new(tree)
            }),
            capabilities: self.capabilities,
        }
    }

    fn clock(&self) -> std::sync::MutexGuard<'_, RecorderClock> {
        self.clock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The whole second the recording has reached while the clock counts, `None` otherwise: when it
    /// changes, the screen and the API have a new time to show.
    pub fn recording_second(&self) -> Option<i64> {
        let tree = self.session.tree()?;
        let mut clock = self.clock();
        let ms = clock.observe_tree(tree, Instant::now());
        clock.is_counting().then_some(ms / 1000)
    }

    fn strips(&self, tree: &Node) -> Vec<view::StripState> {
        let mut strips = view::strips_named(tree, &self.names.get());
        for (index, strip) in strips.iter_mut().enumerate() {
            strip.can_hand_back = self.detached.holds(tree, index);
            strip.detached |= strip.can_hand_back;
        }
        strips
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
        let mut show =
            self.snapshot(include_sensitive).ok_or_else(|| tr!("the console state is not available yet"))?;
        shows::save(&mut show, dir).map_err(|e| e.to_string())
    }

    /// Compares the show saved at `path` with the console.
    pub fn compare(&self, path: &Path) -> Result<shows::Comparison, String> {
        let tree = self.session.tree().ok_or_else(|| tr!("the console state is not available yet"))?;
        shows::compare(path, tree, self.firmware.as_deref(), self.capabilities)
    }

    /// What changed on the console since the show at `path` was saved.
    pub fn changes_since(&self, path: &Path) -> Result<shows::Comparison, String> {
        let tree = self.session.tree().ok_or_else(|| tr!("the console state is not available yet"))?;
        shows::changes_since(path, tree, &self.device, self.firmware.as_deref())
    }

    /// Restores a show on the console: see [`openstentor_device::restore::execute::run`]. What is
    /// switched off under test is left out, whatever the request says.
    pub fn restore(
        &mut self,
        request: &openstentor_device::restore::execute::Request,
        controls: &openstentor_device::restore::execute::Controls,
        host: &mut dyn openstentor_device::restore::execute::Host,
        progress: &mut dyn FnMut(openstentor_device::restore::execute::Progress),
    ) -> openstentor_device::restore::execute::Report {
        self.held = None;
        self.later.clear();
        let mut request = request.clone();
        request.options.capabilities = self.capabilities;
        openstentor_device::restore::execute::run(&mut self.session, &request, controls, host, progress)
    }

    /// Saves an automatic backup of the console as the preferences ask.
    pub fn auto_backup(
        &self,
        vault: &crate::backups::Vault,
        settings: crate::backups::Settings,
        trash: &dyn shows::Trash,
    ) -> crate::backups::AutoResult {
        match self.session.tree() {
            Some(tree) => crate::backups::auto_backup(
                vault,
                tree,
                &self.device,
                self.firmware.as_deref(),
                settings,
                trash,
            ),
            None => crate::backups::AutoResult::Failed(tr!("the console state is not available yet")),
        }
    }

    pub fn transport_mut(&mut self) -> &mut T {
        self.session.transport_mut()
    }
}

/// Writes that set a physical strip apart from its fader at `level`: the cells that follow it are
/// unlinked and remembered, then every cell that is or becomes free gets the level.
fn detached_level(
    tree: &Node,
    strip: usize,
    level: f32,
    capabilities: &Capabilities,
    detached: &mut controls::Detached,
) -> Vec<Change> {
    let Some(target) = controls::strips(tree).into_iter().nth(strip) else { return Vec::new() };
    let Ok((detach, mut changes)) = controls::Detach::begin(tree, &target, capabilities) else {
        return Vec::new();
    };
    changes.extend(detach.write(tree, level));
    changes.extend(detached.level_writes(tree, strip, level));
    detached.remember(&target, detach.cells());
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::SimulatedConsole;
    use openstentor_device::inputs;
    use openstentor_device::mixes::{self, CellState, OutputMode};
    use openstentor_device::simulator::Quirks;
    use openstentor_protocol::{Change, Value};

    fn demo() -> Backend<SimulatedConsole> {
        Backend::connect(SimulatedConsole::sample(), Some("1.7.7".into()), Duration::from_secs(1))
            .expect("connect")
    }

    #[test]
    fn the_state_calls_a_channel_by_the_name_given_to_it() {
        let mut backend = demo();
        let tree = backend.tree().expect("tree").clone();
        let before = backend.state().strips[0].name.clone();
        let names = Names::memory();
        names.rename(&tree, 0, "Alice").expect("rename");
        backend.set_names(names);
        let strips = backend.state().strips;
        assert_eq!((strips[0].name.as_str(), strips[0].given), ("Alice", true));
        assert_ne!(before, "Alice");
        assert!(!strips[1].given);
    }

    #[test]
    fn state_reflects_live_changes() {
        let mut backend = demo();
        assert_eq!(backend.device(), "Simulated RØDECaster");
        assert!(!backend.pump(Duration::ZERO).expect("pump"));
        backend.transport_mut().change(Change::PropertyChanged {
            path: vec![0, 8],
            name: "faderLevel".into(),
            value: Value::Int(127),
        });
        assert!(backend.pump(Duration::from_millis(5)).expect("pump"));
        assert!((backend.state().strips[8].level - 1.0).abs() < f32::EPSILON);
    }

    /// A console that can stop answering when its state is asked again.
    struct Deaf {
        inner: SimulatedConsole,
        deaf: bool,
        asked: usize,
    }

    impl Transport for Deaf {
        fn write_report(&mut self, report: &[u8]) -> std::io::Result<()> {
            let open = openstentor_protocol::usb::to_reports(&openstentor_protocol::usb::SESSION_OPEN);
            if report == open.as_slice() {
                self.asked += 1;
                if self.deaf {
                    return Ok(());
                }
            }
            self.inner.write_report(report)
        }

        fn read_report(&mut self, timeout: Duration) -> std::io::Result<Option<Vec<u8>>> {
            self.inner.read_report(timeout)
        }
    }

    /// Loses the message that removes the first pad of the console; the next one shows it.
    fn lose_a_pad(backend: &mut Backend<Deaf>) {
        let console = &mut backend.transport_mut().inner;
        let tree = console.tree.as_mut().expect("tree");
        let (path, _) = tree.find("SOUNDPADS").expect("pads");
        tree.at_mut(&path).expect("pads").children.remove(0);
        console.change(Change::PropertyChanged {
            path: vec![9_999],
            name: "unheard".into(),
            value: Value::Int(1),
        });
        backend.pump(Duration::from_millis(5)).expect("pump");
    }

    fn rename(backend: &mut Backend<Deaf>, pad: i32, name: &'static str) -> Result<(), SessionError> {
        backend.edit(Box::new(move |tree| {
            let pad = openstentor_device::pads::find_pad(tree, pad).expect("pad");
            vec![openstentor_device::pads::rename_write(&pad, name)]
        }))
    }

    fn pad_names(backend: &mut Backend<Deaf>) -> Vec<(i32, String)> {
        let tree = backend.transport_mut().inner.tree.clone().expect("tree");
        openstentor_device::pads::pads(&tree).into_iter().map(|p| (p.index, p.name)).collect()
    }

    fn deaf(capabilities: Capabilities) -> Backend<Deaf> {
        let console = Deaf { inner: SimulatedConsole::realistic(), deaf: false, asked: 0 };
        let mut backend = Backend::connect(console, None, Duration::from_secs(1)).expect("connect");
        backend.set_capabilities(capabilities);
        backend
    }

    fn asking() -> Backend<Deaf> {
        deaf(Capabilities::none().with(Capability::StateRequest))
    }

    /// The simulated console carries out every write unless it is told to ignore some: without that, what
    /// is known here and what it has could not differ, and the comparison would say nothing.
    #[test]
    fn a_write_the_console_ignores_is_only_seen_in_the_state_it_gives_again() {
        let quirks = Quirks { ignored: ["channelInputSource".to_string()].into(), ..Quirks::default() };
        let console = SimulatedConsole::realistic().with_quirks(quirks);
        let mut backend = Backend::connect(console, None, Duration::from_secs(1)).expect("connect");
        let played = |b: &Backend<SimulatedConsole>| inputs::channel_source(b.tree().expect("tree"), 0);
        let before = played(&backend);
        assert!(before.is_some());
        backend
            .edit(Box::new(|tree| inputs::channel_source_write(tree, 0, None).into_iter().collect()))
            .expect("edit");
        assert_eq!(played(&backend), None, "what is known here is what was asked of it");
        assert!(backend.read_again().expect("answer"));
        assert_eq!(played(&backend), before);
    }

    #[test]
    fn a_console_that_does_not_give_its_state_again_is_not_taken_for_one_that_did() {
        let mut backend = deaf(Capabilities::none());
        backend.transport_mut().deaf = true;
        assert!(!backend.read_again().expect("no answer"));
        assert_eq!(backend.transport_mut().asked, 2, "when connecting, then once");
        backend.transport_mut().deaf = false;
        assert!(backend.read_again().expect("answer"));
    }

    #[test]
    fn im11_after_a_lost_message_pads_are_refused_and_nothing_new_is_sent() {
        let mut backend = deaf(Capabilities::none());
        lose_a_pad(&mut backend);
        let before = pad_names(&mut backend);
        let refused = rename(&mut backend, 9, "Wrong one").expect_err("refused");
        assert!(refused.to_string().contains("Unplug the console"), "{refused}");
        assert_eq!(pad_names(&mut backend), before);
        assert_eq!(backend.transport_mut().asked, 1, "only when connecting");
        backend.toggle_mute(0).expect("channels still answer");
        assert_eq!(backend.transport_mut().inner.received.len(), 1);
    }

    #[test]
    fn im11_after_a_lost_message_the_state_is_read_again_before_a_pad_is_edited() {
        let mut backend = asking();
        lose_a_pad(&mut backend);
        assert_eq!(backend.transport_mut().asked, 1, "nothing is asked until it matters");
        rename(&mut backend, 9, "Right one").expect("rename");
        assert_eq!(backend.transport_mut().asked, 2);
        let renamed: Vec<i32> =
            pad_names(&mut backend).into_iter().filter(|(_, n)| n == "Right one").map(|(i, _)| i).collect();
        assert_eq!(renamed, [9], "the neighbour keeps its name");
        rename(&mut backend, 10, "Next").expect("rename");
        assert_eq!(backend.transport_mut().asked, 2, "asked once");
    }

    #[test]
    fn im11_while_the_state_is_in_doubt_pads_are_left_alone_and_channels_still_answer() {
        let mut backend = asking();
        lose_a_pad(&mut backend);
        backend.transport_mut().deaf = true;
        let before = pad_names(&mut backend);
        for _ in 0..2 {
            let refused = rename(&mut backend, 9, "Wrong one").expect_err("refused");
            assert!(matches!(refused, SessionError::Refused(Refusal::OutOfStep)) && !refused.is_loss());
        }
        assert_eq!(pad_names(&mut backend), before);
        assert_eq!(backend.transport_mut().asked, 2, "the console is not asked again and again");
        let muted = backend.state().strips[0].muted;
        backend.toggle_mute(0).expect("mute");
        assert_eq!(backend.state().strips[0].muted, !muted);
    }

    const OUTPUT: usize = 4;

    /// Gives source 0 its own level on an output that plays the main mix.
    fn own_level(backend: &mut Backend<SimulatedConsole>, position: f32) -> Result<(), SessionError> {
        let gesture = Some(Gesture::Level { source: 0, output: OUTPUT });
        send(backend, gesture, move |tree| {
            crate::pages::mixes_strips::own_level_edit(tree, 0, OUTPUT, position)
        })
    }

    fn send(
        backend: &mut Backend<SimulatedConsole>,
        gesture: Option<Gesture>,
        build: impl FnOnce(&Node) -> Option<mixes::MixEdit> + Send + 'static,
    ) -> Result<(), SessionError> {
        let make: crate::pages::GuardedEditFn = Box::new(move |tree| {
            let edit = build(tree).unwrap_or_default();
            let dangers = edit.dangers();
            (edit.changes, dangers)
        });
        backend.edit_guarded(GuardedEdit { make, gesture })
    }

    fn lagging(ignored: &[&str]) -> Backend<SimulatedConsole> {
        let quirks = Quirks {
            lag: Duration::from_millis(40),
            ignored: ignored.iter().map(|s| (*s).to_string()).collect(),
            ..Quirks::real()
        };
        let mut console = SimulatedConsole::realistic().with_quirks(quirks);
        let tree = console.tree.as_mut().expect("tree");
        let mode = mixes::output_mode_write(tree, OUTPUT, OutputMode::MainMix).expect("mode");
        let Change::PropertyChanged { path, name, value } = mode else { panic!("a property") };
        tree.at_mut(&path).expect("output").set(&name, value);
        Backend::connect(console, None, Duration::from_secs(1)).expect("connect")
    }

    fn sent(backend: &mut Backend<SimulatedConsole>, name: &str) -> Vec<usize> {
        let is = |c: &Change| matches!(c, Change::PropertyChanged { name: n, .. } if n == name);
        let received = &backend.transport_mut().received;
        received.iter().enumerate().filter(|(_, c)| is(c)).map(|(i, _)| i).collect()
    }

    #[test]
    fn im7_the_level_waits_for_the_unlink_and_the_output_changes_mode_last() {
        let mut backend = lagging(&[]);
        own_level(&mut backend, 0.3).expect("edit");
        own_level(&mut backend, 0.2).expect("the drag goes on");
        assert_eq!(sent(&mut backend, "mixUnlinkRequest").len(), 1);
        assert!(sent(&mut backend, "mixLevelWithAnchor").is_empty(), "the cell still follows its fader");
        assert!(sent(&mut backend, "outputMixMinus").is_empty(), "the output plays what it played");
        backend
            .wait_until(Duration::from_secs(2), |t| mixes::output_mode(t, OUTPUT) == Some(OutputMode::Custom))
            .expect("pump");
        backend.wait_until(Duration::from_millis(100), |_| false).expect("pump");
        assert_eq!(sent(&mut backend, "mixUnlinkRequest").len(), 1, "asked once");
        let levels = sent(&mut backend, "mixLevelWithAnchor");
        let mode = sent(&mut backend, "outputMixMinus");
        assert_eq!((levels.len(), mode.len()), (2, 1));
        assert!(levels[0] < mode[0], "the level is there before the output plays its own mix");
        let console = backend.transport_mut().tree.clone().expect("tree");
        let cell = console.at(&mixes::mix_path(&console, 0, OUTPUT).expect("cell")).expect("cell").clone();
        assert_eq!(mixes::cell_state(&cell), CellState::Unlinked);
        let level = openstentor_device::level::Anchored::from_node(&cell).expect("level").level;
        assert!((level - 0.2).abs() < 1e-3, "the last position of the drag: {level}");
    }

    #[test]
    fn a_long_drag_sends_its_last_position_and_not_those_it_went_through() {
        let mut backend = lagging(&[]);
        for step in 0..20u8 {
            own_level(&mut backend, 0.9 - 0.03 * f32::from(step)).expect("the drag goes on");
        }
        backend
            .wait_until(Duration::from_secs(2), |t| mixes::output_mode(t, OUTPUT) == Some(OutputMode::Custom))
            .expect("pump");
        backend.wait_until(Duration::from_millis(100), |_| false).expect("pump");
        assert_eq!(sent(&mut backend, "mixLevelWithAnchor").len(), 2, "the first position, then the last");
        let console = backend.transport_mut().tree.clone().expect("tree");
        let cell = console.at(&mixes::mix_path(&console, 0, OUTPUT).expect("cell")).expect("cell").clone();
        let level = openstentor_device::level::Anchored::from_node(&cell).expect("level").level;
        assert!((level - 0.33).abs() < 1e-3, "{level}");
    }

    #[test]
    fn a_drag_never_passes_an_edit_that_was_asked_before_it() {
        let mut backend = lagging(&[]);
        own_level(&mut backend, 0.3).expect("edit");
        own_level(&mut backend, 0.2).expect("the drag goes on");
        send(&mut backend, None, |tree| mixes::source_power_edit(tree, 1, OUTPUT, false)).expect("queued");
        own_level(&mut backend, 0.1).expect("another drag");
        own_level(&mut backend, 0.15).expect("it goes on");
        let order: Vec<bool> = backend.later.iter().map(|later| later.gesture().is_some()).collect();
        assert_eq!(order, [true, false, true], "a level, the source turned off, then the newest level");
    }

    #[test]
    fn im7_a_console_that_does_not_unlink_gets_no_level_and_keeps_its_mode() {
        let mut backend = lagging(&["mixUnlinkRequest"]);
        own_level(&mut backend, 0.3).expect("edit");
        let refused = backend.wait_until(Duration::from_secs(3), |_| false).expect_err("given up");
        assert!(matches!(refused, SessionError::Refused(Refusal::StillLinked)), "{refused}");
        assert!(sent(&mut backend, "mixLevelWithAnchor").is_empty());
        assert!(sent(&mut backend, "outputMixMinus").is_empty());
        assert!(!backend.wait_until(Duration::from_millis(50), |_| false).expect("the next edits are free"));
    }

    #[test]
    fn im7_the_steps_of_a_gesture_that_was_given_up_are_not_sent_later() {
        let mut backend = lagging(&["mixUnlinkRequest"]);
        own_level(&mut backend, 0.3).expect("edit");
        own_level(&mut backend, 0.9).expect("the drag goes on");
        backend.hand_back(0).expect("queued");
        backend.wait_until(Duration::from_secs(3), |_| false).expect_err("given up");
        backend.wait_until(Duration::from_millis(50), |_| false).expect("nothing else is refused");
        assert!(backend.held.is_none() && backend.later.is_empty());
        assert_eq!(sent(&mut backend, "mixUnlinkRequest").len(), 1);
        assert!(sent(&mut backend, "mixLevelWithAnchor").is_empty());
    }

    #[test]
    fn im7_a_source_turned_off_behind_an_edit_that_was_given_up_is_still_turned_off() {
        let mut backend = lagging(&["mixUnlinkRequest"]);
        own_level(&mut backend, 0.3).expect("edit");
        own_level(&mut backend, 0.9).expect("the drag goes on");
        send(&mut backend, None, |tree| mixes::source_power_edit(tree, 1, OUTPUT, false)).expect("queued");
        assert!(sent(&mut backend, "mixDisabled").is_empty(), "it takes its turn");
        let refused = backend.wait_until(Duration::from_secs(3), |_| false).expect_err("given up");
        assert!(matches!(refused, SessionError::Refused(Refusal::StillLinked)), "{refused}");
        backend.wait_until(Duration::from_millis(100), |_| false).expect("nothing else is refused");
        let console = backend.transport_mut().tree.clone().expect("tree");
        assert_eq!(mixes::output_mode(&console, OUTPUT), Some(OutputMode::Custom));
        let memo = mixes::output_memo(&console, OUTPUT).expect("output");
        let off: Vec<i64> =
            memo.cells.iter().filter(|c| c.state == CellState::Disabled).map(|c| c.source).collect();
        assert!(off.contains(&1), "{off:?}");
        assert!(sent(&mut backend, "mixLevelWithAnchor").is_empty(), "the level was given up");
    }

    #[test]
    fn im7_a_mute_does_not_wait_behind_an_edit_that_waits() {
        let mut backend = lagging(&["mixUnlinkRequest"]);
        own_level(&mut backend, 0.3).expect("edit");
        assert!(backend.held.is_some());
        let mute = |tree: &Node| mixes::output_switch_write(tree, mixes::OutputSwitch::MonitorMute, true);
        backend.edit(Box::new(move |tree| mute(tree).into_iter().collect())).expect("mute");
        assert_eq!(sent(&mut backend, "outputMonMute").len(), 1);
        assert!(backend.held.is_some(), "the level still waits");
    }

    #[test]
    fn im7_the_level_of_a_strip_is_kept_behind_the_level_of_a_mix_that_was_given_up() {
        let mut backend = lagging(&[]);
        backend.set_capabilities(Capabilities::none().with(Capability::PhysicalLevel));
        let tree = backend.tree().expect("tree").clone();
        let source = |strip: usize| {
            let channel = controls::strips(&tree)[strip].channel.clone().expect("channel");
            tree.at(&channel).and_then(|c| c.prop("channelInputSource")).and_then(Value::as_i64)
        };
        let strip = (0..6).find(|s| source(*s).is_some_and(|id| id > 0)).expect("another strip");
        let stuck = mixes::mix_path(&tree, 0, OUTPUT).expect("cell");
        let level = Change::PropertyChanged {
            path: stuck,
            name: "mixLevelWithAnchor".into(),
            value: Value::String("0.3|0.5".into()),
        };
        let make: crate::pages::GuardedEditFn = Box::new(move |_| (vec![level], Vec::new()));
        let gesture = Some(Gesture::Level { source: 0, output: OUTPUT });
        backend.edit_guarded(GuardedEdit { make, gesture }).expect("it waits: nothing frees its cell");
        backend.set_level(strip, 0.4).expect("queued");
        assert!(sent(&mut backend, "mixUnlinkRequest").is_empty(), "it takes its turn");
        backend.wait_until(Duration::from_secs(3), |_| false).expect_err("given up");
        backend.wait_until(Duration::from_millis(500), |_| false).expect("the strip goes on");
        assert!(!sent(&mut backend, "mixUnlinkRequest").is_empty());
        assert!(!sent(&mut backend, "mixLevelWithAnchor").is_empty(), "the strip has its level");
        assert!(backend.held.is_none() && backend.later.is_empty());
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
