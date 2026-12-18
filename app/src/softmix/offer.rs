//! The mixes that are offered to other software as a source of their own, like the channels of
//! [`crate::channel_sources`]: one `pw-cat` for each, which plays the mix as an `Audio/Source`
//! named `RØDECaster: Radio mix`. Nothing is offered unless the mix says so and the offer of the
//! channels is on; the processes are children of the application and stop with it.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::model::Mix;
use super::registry::shared;
use crate::channel_sources::{MIX_PROGRAM, mix_arguments, mix_name, mix_node};
use crate::lan::bus::{Bus, ChannelSet, PipeWireProvider, mix_source};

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

struct Offered {
    wanted: Wanted,
    stop: Arc<AtomicBool>,
    child: Child,
    feeder: Option<JoinHandle<()>>,
}

impl Drop for Offered {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(feeder) = self.feeder.take() {
            let _ = feeder.join();
        }
    }
}

fn start(wanted: Wanted) -> Option<Offered> {
    let mut child = Command::new(MIX_PROGRAM)
        .args(mix_arguments(&wanted.node, &wanted.name, wanted.channels))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    };
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let bus = Bus::new(ChannelSet(vec![mix_source(wanted.id)]), Arc::new(PipeWireProvider));
    let feeder = thread::spawn(move || {
        while !flag.load(Ordering::Relaxed) {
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
                        let bytes: Vec<u8> = chunk.iter().flat_map(|v| v.to_le_bytes()).collect();
                        if stdin.write_all(&bytes).is_err() {
                            return;
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        }
    });
    Some(Offered { wanted, stop, child, feeder: Some(feeder) })
}

static OFFERED: Mutex<Vec<Offered>> = Mutex::new(Vec::new());

/// Makes what is offered match `wanted`: what is not asked for any more stops, what changed or
/// died starts again, what is right is left alone. Returns the ids that could not be started.
pub fn sync(wanted: &[Wanted]) -> Vec<u16> {
    let mut offered = OFFERED.lock().unwrap_or_else(|e| e.into_inner());
    offered.retain_mut(|o| wanted.contains(&o.wanted) && matches!(o.child.try_wait(), Ok(None)));
    let mut failed = Vec::new();
    let have: Vec<u16> = offered.iter().map(|o| o.wanted.id).collect();
    for w in wanted {
        if have.contains(&w.id) {
            continue;
        }
        match start(w.clone()) {
            Some(o) => offered.push(o),
            None => failed.push(w.id),
        }
    }
    failed
}

/// Stops every offer.
pub fn stop_all() {
    OFFERED.lock().unwrap_or_else(|e| e.into_inner()).clear();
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
}
