//! The MIDI ports of the consoles on Windows (WinMM) and macOS (Core MIDI), through `midir`.
//!
//! Neither says where a port is plugged in: with two consoles, no port can be given to one of them.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use midir::{Ignore, MidiInput, MidiOutput};

use crate::api::midi::{Port, is_console_port};

const CLIENT: &str = "OpenStentor";
const WAIT: Duration = Duration::from_millis(100);
const PRESENCE: Duration = Duration::from_secs(2);
/// Time the system gets to hand a message over before the port closes.
const SENT: Duration = Duration::from_millis(20);

fn failed(e: &dyn std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

fn gone() -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, "the MIDI port closed")
}

/// The port of every console, by name.
pub fn ports() -> Vec<Port> {
    let Ok(input) = MidiInput::new(CLIENT) else { return Vec::new() };
    let names = input.ports().into_iter().filter_map(|p| input.port_name(&p).ok());
    names.filter(|n| is_console_port(n)).map(|n| Port { path: PathBuf::from(n), place: None }).collect()
}

/// Gives the bytes the console sends to `on_bytes` until `stop` is set or the port disappears.
pub fn read(path: &Path, stop: &AtomicBool, on_bytes: &mut dyn FnMut(&[u8])) -> io::Result<()> {
    let mut input = MidiInput::new(CLIENT).map_err(|e| failed(&e))?;
    input.ignore(Ignore::All);
    let port = input
        .ports()
        .into_iter()
        .find(|p| input.port_name(p).is_ok_and(|n| Path::new(&n) == path))
        .ok_or_else(gone)?;
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let _connection = input
        .connect(
            &port,
            "bindings",
            move |_, bytes, _| {
                let _ = tx.send(bytes.to_vec());
            },
            (),
        )
        .map_err(|e| failed(&e))?;
    let mut checked = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        match rx.recv_timeout(WAIT) {
            Ok(bytes) => on_bytes(&bytes),
            Err(RecvTimeoutError::Disconnected) => return Err(gone()),
            Err(RecvTimeoutError::Timeout) => {
                if checked.elapsed() >= PRESENCE {
                    checked = Instant::now();
                    if ports().iter().all(|p| p.path != path) {
                        return Err(gone());
                    }
                }
            }
        }
    }
    Ok(())
}

/// Sends one message to the console whose port is called `path`, or to the only one there is when the
/// system gives its two directions different names.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let output = MidiOutput::new(CLIENT).map_err(|e| failed(&e))?;
    let mut found: Vec<_> = output
        .ports()
        .into_iter()
        .filter_map(|p| output.port_name(&p).ok().filter(|n| is_console_port(n)).map(|n| (n, p)))
        .collect();
    if found.len() > 1 {
        found.retain(|(name, _)| Path::new(name) == path);
    }
    let (Some((_, port)), None) = (found.pop(), found.pop()) else { return Err(gone()) };
    let mut connection = output.connect(&port, "notes").map_err(|e| failed(&e))?;
    connection.send(bytes).map_err(|e| failed(&e))?;
    thread::sleep(SENT);
    Ok(())
}
