//! The mixes that are offered to other software as a microphone, each because the mix says so.
//!
//! With PipeWire it is a source of its own, like the channels of [`crate::channel_sources`]: one
//! `pw-cat` for each mix, which plays it as an `Audio/Source` named `RØDECaster: Radio mix`. The
//! processes are children of the application and stop with it.
//!
//! Windows and macOS let only a driver add a microphone, and OpenStentor installs none. There a mix is
//! played into a virtual cable the person installed ([`cables`]): what goes in on one side is a
//! microphone on the other.

use std::collections::HashMap;
use std::io::{self, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::model::Mix;
use super::registry::shared;
use crate::channel_sources::{MIX_PROGRAM, mix_arguments, mix_name, mix_node};
use crate::lan::bus::{Bus, ChannelSet, ConsoleProvider, mix_source};

/// What one offered mix is made of; when it changes the offer is made again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub id: u16,
    pub node: String,
    pub name: String,
    pub channels: usize,
}

/// The offers to make for the mixes that ask for one. `prefix` starts every name (`RØDECaster`),
/// `key` names the console in the nodes.
pub fn wanted(prefix: &str, key: &str) -> Vec<Wanted> {
    wanted_of(&shared().snapshot(), prefix, key)
}

/// [`wanted`] for the given mixes.
pub fn wanted_of(mixes: &[Mix], prefix: &str, key: &str) -> Vec<Wanted> {
    mixes
        .iter()
        .filter(|m| m.offer)
        .map(|m| Wanted {
            id: m.id,
            node: mix_node(key, m.id),
            name: mix_name(prefix, &m.name),
            channels: if m.stereo { 2 } else { 1 },
        })
        .collect()
}

/// How an offer goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Other software can choose it, and hears the mix.
    Running,
    /// It waits for the sound of the console.
    Waiting,
    /// The program that makes it is not installed.
    NoTool,
    /// No virtual cable is free for it.
    NoCable,
    Failed(String),
}

/// An offer as the page tells it: how it goes, and the name to choose in the other program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub state: State,
    pub name: String,
}

static TOLD: Mutex<Option<HashMap<u16, Offer>>> = Mutex::new(None);

fn tell(offers: HashMap<u16, Offer>) {
    *TOLD.lock().unwrap_or_else(|e| e.into_inner()) = Some(offers);
}

/// How the offer of the mix `id` goes; `None` when it is not offered, or not yet.
pub fn offer_of(id: u16) -> Option<Offer> {
    TOLD.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(&id).cloned()
}

/// Tells that everything in `wanted` runs, for the simulated computer.
pub fn pretend(wanted: &[Wanted]) {
    tell(wanted.iter().map(|w| (w.id, Offer { state: State::Running, name: w.name.clone() })).collect());
}

/// Tells that everything in `wanted` waits for the console, which is not there; what runs goes on.
pub fn wait(wanted: &[Wanted]) {
    tell(wanted.iter().map(|w| (w.id, Offer { state: State::Waiting, name: w.name.clone() })).collect());
}

/// Whether a mix asks to be offered.
pub fn any() -> bool {
    shared().snapshot().iter().any(|m| m.offer)
}

/// Where the sound of a mix is written.
trait Outlet: Send {
    fn write(&mut self, samples: &[f32]) -> io::Result<()>;
}

impl Outlet for ChildStdin {
    fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        let bytes: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.write_all(&bytes)
    }
}

/// Writes the mix `id` into `outlet` until it is dropped, and opens it again when it ends.
struct Feeder {
    stop: Arc<AtomicBool>,
    heard: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Feeder {
    fn start(id: u16, mut outlet: impl Outlet + 'static) -> Feeder {
        let (stop, heard) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (flag, sounding) = (stop.clone(), heard.clone());
        let bus = Bus::new(ChannelSet(vec![mix_source(id)]), Arc::new(ConsoleProvider));
        let thread = thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                sounding.store(false, Ordering::Relaxed);
                let Ok(subscription) = bus.subscribe() else {
                    thread::sleep(Duration::from_secs(1));
                    continue;
                };
                loop {
                    if flag.load(Ordering::Relaxed) {
                        return;
                    }
                    match subscription.rx.recv_timeout(Duration::from_millis(100)) {
                        Ok(chunk) => {
                            sounding.store(true, Ordering::Relaxed);
                            if outlet.write(&chunk).is_err() {
                                return;
                            }
                        }
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                }
            }
        });
        Feeder { stop, heard, thread: Some(thread) }
    }

    fn state(&self) -> State {
        if self.heard.load(Ordering::Relaxed) { State::Running } else { State::Waiting }
    }

    fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
}

impl Drop for Feeder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Offered {
    wanted: Wanted,
    child: Child,
    feeder: Option<Feeder>,
}

impl Drop for Offered {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        drop(self.feeder.take());
    }
}

fn start(wanted: Wanted) -> Result<Offered, State> {
    let mut child = Command::new(MIX_PROGRAM)
        .args(mix_arguments(&wanted.node, &wanted.name, wanted.channels))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => State::NoTool,
            _ => State::Failed(e.to_string()),
        })?;
    let Some(stdin) = child.stdin.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(State::Failed(MIX_PROGRAM.to_owned()));
    };
    let feeder = Feeder::start(wanted.id, stdin);
    Ok(Offered { wanted, child, feeder: Some(feeder) })
}

static OFFERED: Mutex<Vec<Offered>> = Mutex::new(Vec::new());

/// Makes what is offered match `wanted`: what is not asked for any more stops, what changed or
/// died starts again, what is right is left alone.
pub fn sync(wanted: &[Wanted]) {
    let mut offered = OFFERED.lock().unwrap_or_else(|e| e.into_inner());
    offered.retain_mut(|o| {
        wanted.contains(&o.wanted)
            && matches!(o.child.try_wait(), Ok(None))
            && !o.feeder.as_ref().is_some_and(Feeder::ended)
    });
    let mut told = HashMap::new();
    for w in wanted {
        let running = offered.iter().find(|o| o.wanted.id == w.id).and_then(|o| o.feeder.as_ref());
        let state = match running.map(Feeder::state) {
            Some(state) => state,
            None => match start(w.clone()) {
                Ok(o) => {
                    offered.push(o);
                    State::Waiting
                }
                Err(state) => state,
            },
        };
        told.insert(w.id, Offer { state, name: w.name.clone() });
    }
    tell(told);
}

/// Stops every offer.
pub fn stop_all() {
    OFFERED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    tell(HashMap::new());
}

/// How this system lets a mix be a microphone for other software.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// PipeWire makes one whenever it is asked.
    Source,
    /// Through a virtual cable that has to be installed.
    Cable,
}

/// The way of this system.
pub const WAY: Way =
    if cfg!(any(target_os = "macos", target_os = "windows")) { Way::Cable } else { Way::Source };

/// One virtual cable: the output to play into, and the microphone it becomes in the other program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cable {
    pub output: String,
    pub microphone: String,
}

/// The virtual cables among the sound outputs of the computer: VB-CABLE and its sisters, whose two
/// sides have different names, then BlackHole, Loopback and Soundflower, which have one.
pub fn cables(outputs: &[String]) -> Vec<Cable> {
    outputs
        .iter()
        .filter_map(|output| {
            let plain = output.to_lowercase();
            let microphone = if plain.starts_with("cable") && plain.contains("input") {
                output.replacen("Input", "Output", 1)
            } else if ["blackhole", "loopback audio", "soundflower", "vb-cable"]
                .iter()
                .any(|known| plain.starts_with(known))
            {
                output.clone()
            } else {
                return None;
            };
            Some(Cable { output: output.clone(), microphone })
        })
        .collect()
}

/// Which cable each offered mix goes into, in order: a cable carries one mix, so the last ones may
/// have none.
pub fn plug(mixes: &[Mix], cables: &[Cable]) -> Vec<(u16, Option<Cable>)> {
    mixes.iter().filter(|m| m.offer).enumerate().map(|(i, m)| (m.id, cables.get(i).cloned())).collect()
}

/// The virtual cables of this computer, as [`keep`] last saw them.
pub fn known_cables() -> Vec<Cable> {
    CABLES.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

static CABLES: Mutex<Vec<Cable>> = Mutex::new(Vec::new());

/// Starts playing the offered mixes into the virtual cables, and looks after them while the
/// application runs. Only where [`WAY`] is [`Way::Cable`].
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub fn keep() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        thread::spawn(|| {
            let mut plugged: Vec<(u16, bool, Cable, Feeder)> = Vec::new();
            loop {
                tend_cables(&mut plugged);
                thread::sleep(Duration::from_secs(2));
            }
        });
    });
}

/// Nothing to look after: PipeWire makes the microphones, see [`sync`].
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn keep() {}

/// A virtual cable as the mix is written into it: what is mono goes on both sides.
#[cfg(any(target_os = "macos", target_os = "windows"))]
struct Plugged {
    player: Box<dyn crate::lan::playback::Player>,
    stereo: bool,
    both: Vec<f32>,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl Outlet for Plugged {
    fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        if self.stereo {
            return self.player.write(samples);
        }
        self.both.clear();
        self.both.extend(samples.iter().flat_map(|v| [*v, *v]));
        self.player.write(&self.both)
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn tend_cables(plugged: &mut Vec<(u16, bool, Cable, Feeder)>) {
    let found = cables(&crate::platform::output_names());
    *CABLES.lock().unwrap_or_else(|e| e.into_inner()) = found.clone();
    let mixes = shared().snapshot();
    let wanted = plug(&mixes, &found);
    let stereo_of = |id: u16| mixes.iter().any(|m| m.id == id && m.stereo);
    plugged.retain(|(id, stereo, cable, feeder)| {
        !feeder.ended() && *stereo == stereo_of(*id) && wanted.contains(&(*id, Some(cable.clone())))
    });
    let mut told = HashMap::new();
    for (id, cable) in wanted {
        let Some(cable) = cable else {
            told.insert(id, Offer { state: State::NoCable, name: String::new() });
            continue;
        };
        let state = match plugged.iter().find(|(i, ..)| *i == id) {
            Some((.., feeder)) => feeder.state(),
            None => match crate::platform::play_on(&cable.output) {
                Ok(player) => {
                    let stereo = stereo_of(id);
                    let outlet = Plugged { player, stereo, both: Vec::new() };
                    plugged.push((id, stereo, cable.clone(), Feeder::start(id, outlet)));
                    State::Waiting
                }
                Err(why) => State::Failed(why),
            },
        };
        told.insert(id, Offer { state, name: cable.microphone });
    }
    tell(told);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meters::Source;

    #[test]
    fn only_the_mixes_that_ask_for_it_are_offered_with_a_name_of_their_own() {
        let registry = super::super::registry::Registry::new();
        let a = registry.create("Radio mix", &[Source::Fader(1)]).expect("made");
        let b = registry.create("Intercom", &[Source::Fader(1)]).expect("made");
        registry
            .edit(b, |m| {
                m.offer = true;
                m.stereo = false;
            })
            .expect("edited");
        let list = wanted_of(&registry.snapshot(), "RØDECaster", "pro-ii");
        assert_eq!(
            list,
            [Wanted {
                id: b,
                node: format!("openstentor.pro-ii.mix-{b}"),
                name: "RØDECaster: Intercom".into(),
                channels: 1
            }]
        );
        assert_ne!(a, b);
    }

    fn outputs(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_virtual_cable_is_known_by_the_name_of_its_output() {
        let found = cables(&outputs(&[
            "Speakers (Realtek)",
            "CABLE Input (VB-Audio Virtual Cable)",
            "CABLE-A Input (VB-Audio Cable A)",
            "BlackHole 2ch",
            "System (RØDECaster Pro II)",
        ]));
        let names: Vec<(&str, &str)> =
            found.iter().map(|c| (c.output.as_str(), c.microphone.as_str())).collect();
        assert_eq!(
            names,
            [
                ("CABLE Input (VB-Audio Virtual Cable)", "CABLE Output (VB-Audio Virtual Cable)"),
                ("CABLE-A Input (VB-Audio Cable A)", "CABLE-A Output (VB-Audio Cable A)"),
                ("BlackHole 2ch", "BlackHole 2ch"),
            ]
        );
        assert!(cables(&outputs(&["Speakers", "HDMI"])).is_empty());
    }

    #[test]
    fn a_cable_carries_one_mix_and_the_next_mix_has_none() {
        let registry = super::super::registry::Registry::new();
        let ids: Vec<u16> = (0..3).map(|_| registry.create("", &[Source::Fader(1)]).expect("made")).collect();
        for id in [ids[0], ids[2]] {
            registry.edit(id, |m| m.offer = true).expect("edited");
        }
        let one = Cable { output: "BlackHole 2ch".into(), microphone: "BlackHole 2ch".into() };
        let plugged = plug(&registry.snapshot(), std::slice::from_ref(&one));
        assert_eq!(plugged, [(ids[0], Some(one)), (ids[2], None)]);
    }
}
