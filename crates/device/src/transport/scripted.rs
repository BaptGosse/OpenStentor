//! A bus of simulated consoles that tests drive like a hand on the cable: plug, unplug, restart,
//! freeze, switch USB mode, refuse access, put the computer to sleep.
//!
//! Every console is a [`SimulatedConsole`], so it speaks the real protocol.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use openstentor_protocol::Node;

use crate::discovery::{Bus, Console, Wake, WatchGuard, distinguish};
use crate::place::Place;
use crate::reconnect::Clock;
use crate::safety::Protection;
use crate::simulator::SimulatedConsole;
use crate::transport::{OpenError, Transport};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// One plug of a console: dies when it is unplugged, even if the console comes back.
struct Link {
    dead: AtomicBool,
    stalled: AtomicBool,
    console: Mutex<SimulatedConsole>,
}

struct Slot {
    console: Console,
    serial: String,
    link: Arc<Link>,
    present: bool,
    deny_access: bool,
    /// Its own, when it differs from the one of the bus.
    protection: Option<Protection>,
    busy: bool,
    opens: usize,
}

struct State {
    slots: Vec<Slot>,
    wakers: Vec<(usize, Wake)>,
    next_waker: usize,
    protection: Protection,
    holders: Vec<String>,
}

/// Simulated USB bus. Clones share the same consoles.
#[derive(Clone)]
pub struct ScriptedBus {
    state: Arc<Mutex<State>>,
}

impl Default for ScriptedBus {
    fn default() -> Self {
        ScriptedBus::new()
    }
}

fn describe(pid: u16, serial: &str, port: &str, id: usize) -> Console {
    Console::simulated(pid, serial, port, PathBuf::from(format!("/dev/scripted{id}")))
}

impl ScriptedBus {
    pub fn new() -> ScriptedBus {
        ScriptedBus {
            state: Arc::new(Mutex::new(State {
                slots: Vec::new(),
                wakers: Vec::new(),
                next_waker: 0,
                protection: Protection::KernelQuirk,
                holders: Vec::new(),
            })),
        }
    }

    fn wake_all(&self) {
        let wakers: Vec<Wake> = lock(&self.state).wakers.iter().map(|(_, w)| w.clone()).collect();
        for wake in wakers {
            wake();
        }
    }

    /// Plugs a console with the given USB product id (`0x0094` multitrack, `0x0037` standard).
    pub fn plug(&self, product_id: u16, serial: &str, port: &str) -> Device {
        self.plug_with(product_id, serial, port, SimulatedConsole::realistic())
    }

    /// Plugs a console that starts with the state of `console`.
    pub fn plug_with(&self, product_id: u16, serial: &str, port: &str, console: SimulatedConsole) -> Device {
        let id = {
            let mut state = lock(&self.state);
            let id = state.slots.len();
            state.slots.push(Slot {
                console: describe(product_id, serial, port, id),
                serial: serial.to_string(),
                link: new_link(console),
                present: true,
                deny_access: false,
                protection: None,
                busy: false,
                opens: 0,
            });
            id
        };
        self.wake_all();
        Device { bus: self.clone(), id }
    }

    /// Freeze protection reported for every console.
    pub fn set_protection(&self, protection: Protection) {
        lock(&self.state).protection = protection;
        self.wake_all();
    }

    /// Names of the programs reported as holding the consoles.
    pub fn set_holders(&self, names: &[&str]) {
        lock(&self.state).holders = names.iter().map(|n| n.to_string()).collect();
    }

    fn with_slot<R>(&self, id: usize, f: impl FnOnce(&mut Slot) -> R) -> Option<R> {
        lock(&self.state).slots.get_mut(id).map(f)
    }
}

fn new_link(console: SimulatedConsole) -> Arc<Link> {
    Arc::new(Link {
        dead: AtomicBool::new(false),
        stalled: AtomicBool::new(false),
        console: Mutex::new(console),
    })
}

impl Bus for ScriptedBus {
    fn scan(&self) -> Vec<Console> {
        let mut found: Vec<Console> =
            lock(&self.state).slots.iter().filter(|s| s.present).map(|s| s.console.clone()).collect();
        found.sort_by(|a, b| a.port.cmp(&b.port));
        distinguish(&mut found);
        found
    }

    fn open(&self, console: &Console) -> Result<Box<dyn Transport>, OpenError> {
        let mut state = lock(&self.state);
        let slot = state
            .slots
            .iter_mut()
            .find(|s| s.present && s.console.node == console.node)
            .ok_or(OpenError::Gone)?;
        if slot.deny_access {
            return Err(OpenError::NoAccess);
        }
        if slot.busy {
            return Err(OpenError::Busy);
        }
        slot.opens += 1;
        Ok(Box::new(ScriptedTransport { link: slot.link.clone() }))
    }

    fn watch(&self, wake: Wake) -> WatchGuard {
        let id = {
            let mut state = lock(&self.state);
            state.next_waker += 1;
            let id = state.next_waker;
            state.wakers.push((id, wake));
            id
        };
        WatchGuard::new(Unwatch { state: self.state.clone(), id })
    }

    fn protection(&self, console: &Console) -> Protection {
        let state = lock(&self.state);
        let slot = state.slots.iter().find(|s| s.present && s.console.node == console.node);
        slot.and_then(|s| s.protection).unwrap_or(state.protection)
    }

    fn holders(&self, _: &Console) -> Vec<String> {
        lock(&self.state).holders.clone()
    }
}

struct Unwatch {
    state: Arc<Mutex<State>>,
    id: usize,
}

impl Drop for Unwatch {
    fn drop(&mut self) {
        lock(&self.state).wakers.retain(|(id, _)| *id != self.id);
    }
}

/// Handle on one simulated console: the hand on its cable and buttons.
#[derive(Clone)]
pub struct Device {
    bus: ScriptedBus,
    id: usize,
}

impl Device {
    /// Protection of this console only.
    pub fn set_protection(&self, protection: Protection) {
        self.bus.with_slot(self.id, |s| s.protection = Some(protection));
    }

    fn link(&self) -> Option<Arc<Link>> {
        self.bus.with_slot(self.id, |s| s.link.clone())
    }

    /// Pulls the cable: every open transport fails at once.
    pub fn unplug(&self) {
        let changed = self.bus.with_slot(self.id, |s| {
            s.link.dead.store(true, Ordering::SeqCst);
            std::mem::replace(&mut s.present, false)
        });
        if changed == Some(true) {
            self.bus.wake_all();
        }
    }

    /// Plugs the console back in on another port.
    pub fn replug_at(&self, port: &str) {
        let id = self.id;
        self.bus.with_slot(id, |s| s.console = describe(s.console.product_id, &s.serial, port, id));
        self.reappear(None);
    }

    /// Where the system says the console is plugged in; `None` for a system that does not say.
    pub fn set_place(&self, place: Option<Place>) {
        self.bus.with_slot(self.id, |s| s.console.place = place);
    }

    /// Plugs the console back in with its state reloaded, as after a restart.
    pub fn replug(&self) {
        self.reappear(None);
    }

    fn reappear(&self, product_id: Option<u16>) {
        let id = self.id;
        self.bus.with_slot(id, |s| {
            let (name, tree): (String, Option<Node>) = {
                let console = lock(&s.link.console);
                (console.name.clone(), console.tree.clone())
            };
            s.link.dead.store(true, Ordering::SeqCst);
            let fresh = match tree {
                Some(tree) => SimulatedConsole::new(name, tree),
                None => SimulatedConsole::realistic(),
            };
            s.link = new_link(fresh);
            if let Some(pid) = product_id {
                s.console = describe(pid, &s.serial, &s.console.port.clone(), id);
            }
            s.present = true;
        });
        self.bus.wake_all();
    }

    /// Unplugs now and plugs back after `down`, like a console restart.
    pub fn restart(&self, down: Duration) {
        self.unplug();
        let device = self.clone();
        thread::spawn(move || {
            thread::sleep(down);
            device.replug();
        });
    }

    /// The console re-enumerates with another USB product id, as when its USB mode is changed.
    pub fn switch_mode(&self, product_id: u16) {
        self.bus.with_slot(self.id, |s| s.link.dead.store(true, Ordering::SeqCst));
        self.bus.with_slot(self.id, |s| s.present = false);
        self.bus.wake_all();
        self.reappear(Some(product_id));
    }

    /// While stalled, the console accepts writes and never answers: the freeze seen when the
    /// host stops reading.
    pub fn stall(&self, stalled: bool) {
        if let Some(link) = self.link() {
            link.stalled.store(stalled, Ordering::SeqCst);
        }
    }

    /// Queues `count` messages that cannot be decoded.
    pub fn garbage(&self, count: usize) {
        self.with_console(|c| {
            for _ in 0..count {
                c.send_raw(&[0x09, 0x00]);
            }
        });
    }

    /// The system refuses to open the console (udev rule missing).
    pub fn deny_access(&self, deny: bool) {
        self.bus.with_slot(self.id, |s| s.deny_access = deny);
        self.bus.wake_all();
    }

    /// Another program holds the console.
    pub fn busy(&self, busy: bool) {
        self.bus.with_slot(self.id, |s| s.busy = busy);
        self.bus.wake_all();
    }

    pub fn is_present(&self) -> bool {
        self.bus.with_slot(self.id, |s| s.present).unwrap_or(false)
    }

    /// Times the console was opened since it was plugged the first time.
    pub fn opens(&self) -> usize {
        self.bus.with_slot(self.id, |s| s.opens).unwrap_or(0)
    }

    /// Runs `f` on the simulated console currently behind the cable.
    pub fn with_console<R>(&self, f: impl FnOnce(&mut SimulatedConsole) -> R) -> Option<R> {
        let link = self.link()?;
        let mut console = lock(&link.console);
        Some(f(&mut console))
    }

    /// Description of the console as the bus reports it.
    pub fn console(&self) -> Option<Console> {
        self.bus.with_slot(self.id, |s| s.console.clone())
    }
}

struct ScriptedTransport {
    link: Arc<Link>,
}

fn gone() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "console unplugged")
}

impl Transport for ScriptedTransport {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        if self.link.dead.load(Ordering::SeqCst) {
            return Err(gone());
        }
        if self.link.stalled.load(Ordering::SeqCst) {
            return Ok(());
        }
        lock(&self.link.console).write_report(report)
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let deadline = Instant::now() + timeout;
        loop {
            if self.link.dead.load(Ordering::SeqCst) {
                return Err(gone());
            }
            if !self.link.stalled.load(Ordering::SeqCst)
                && let Some(report) = lock(&self.link.console).read_report(Duration::ZERO)?
            {
                return Ok(Some(report));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            thread::sleep(left.min(Duration::from_millis(1)));
        }
    }
}

/// A clock that tests can make jump: [`ScriptedClock::suspend`] advances the boot reading while
/// the monotonic one carries on, like a computer that sleeps.
#[derive(Clone)]
pub struct ScriptedClock {
    origin: Instant,
    asleep: Arc<Mutex<Duration>>,
}

impl Default for ScriptedClock {
    fn default() -> Self {
        ScriptedClock::new()
    }
}

impl ScriptedClock {
    pub fn new() -> ScriptedClock {
        ScriptedClock { origin: Instant::now(), asleep: Arc::new(Mutex::new(Duration::ZERO)) }
    }

    /// The computer sleeps for `d`.
    pub fn suspend(&self, d: Duration) {
        *lock(&self.asleep) += d;
    }
}

impl Clock for ScriptedClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn boot(&self) -> Duration {
        Instant::now().saturating_duration_since(self.origin) + *lock(&self.asleep)
    }
}
