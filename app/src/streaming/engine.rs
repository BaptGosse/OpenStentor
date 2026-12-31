//! Starting and stopping the whole stream.
//!
//! [`Streamer::start`] returns at once: a supervisor thread looks for ffmpeg and for the console's
//! capture, starts one encoder per codec and bit rate and one thread per destination, then moves
//! the audio from `pw-record` to the encoders until it is stopped or the console goes away.
//! [`Streamer::view`] is what the interface reads; it only takes short locks.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_i18n::tr;

use super::encoder::{self, Absent, Encoder, Key, Mix};
use super::session::{self, Link, Params, Title};
use super::{Destination, Failure, Missing, Secret};
use crate::capture::{self, AudioSource, Feed};
use crate::meters::{self, Source};

/// Where the audio comes from.
pub enum Input {
    /// The main mix of the console.
    Console,
    /// A mix made on this computer from the console's channels, by its number.
    Mix(u16),
    /// Another source of float samples with two channels (the demo console, tests).
    Custom(Box<dyn AudioSource>),
}

/// Why the whole stream is not running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NoFfmpeg,
    FfmpegBroken,
    NoConsole,
    NoMix,
    SourceLost,
    EncoderStopped,
    NothingToStart,
}

impl Problem {
    pub fn words(self) -> String {
        match self {
            Problem::NoFfmpeg => {
                tr!("ffmpeg is not installed. Install the ffmpeg package of your distribution.")
            }
            Problem::FfmpegBroken => tr!("ffmpeg did not answer."),
            Problem::NoConsole => tr!("No console is sending audio to this computer."),
            Problem::NoMix => {
                tr!("The mix chosen for the radio does not exist any more: choose another one.")
            }
            Problem::SourceLost => tr!("The audio of the console stopped."),
            Problem::EncoderStopped => tr!("The encoder (ffmpeg) stopped."),
            Problem::NothingToStart => tr!("No destination is ready to start."),
        }
    }
}

/// What the whole stream is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Starting,
    On,
    /// Over, and why when it was not the person's doing.
    Ended(Option<Problem>),
}

struct Entry {
    id: String,
    label: String,
    bitrate: u32,
    missing: Option<Missing>,
    link: Arc<Mutex<Link>>,
    /// Stops this destination alone.
    stop: Arc<AtomicBool>,
}

struct Inner {
    phase: Mutex<Phase>,
    entries: Mutex<Vec<Entry>>,
    title: Arc<Title>,
    stop: Arc<AtomicBool>,
    sent: Arc<AtomicU64>,
}

/// One destination, as the interface shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestinationView {
    pub id: String,
    pub label: String,
    /// The state as a word that never changes: `incomplete` or what [`Link::code`] says.
    pub code: &'static str,
    pub words: String,
    pub live: bool,
    pub trouble: bool,
}

/// The whole stream, as the interface shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub words: String,
    /// Starting or on: a stop makes sense.
    pub running: bool,
    pub destinations: Vec<DestinationView>,
}

/// A running stream.
pub struct Streamer {
    inner: Arc<Inner>,
    join: Option<JoinHandle<()>>,
}

impl Streamer {
    /// Starts streaming to `destinations`. Nothing blocks.
    pub fn start(destinations: Vec<(Destination, Secret)>, input: Input) -> Streamer {
        let entries = destinations
            .iter()
            .map(|(d, s)| Entry {
                id: d.id.clone(),
                label: d.label(),
                bitrate: d.bitrate,
                missing: d.missing(s),
                link: Arc::new(Mutex::new(Link::Idle)),
                stop: Arc::new(AtomicBool::new(false)),
            })
            .collect();
        let inner = Arc::new(Inner {
            phase: Mutex::new(Phase::Starting),
            entries: Mutex::new(entries),
            title: Arc::new(Title::default()),
            stop: Arc::new(AtomicBool::new(false)),
            sent: Arc::new(AtomicU64::new(0)),
        });
        let shared = inner.clone();
        let join = thread::spawn(move || {
            let problem = supervise(&shared, destinations, input);
            *shared.phase.lock().unwrap_or_else(PoisonError::into_inner) = Phase::Ended(problem);
        });
        Streamer { inner, join: Some(join) }
    }

    /// Asks everything to stop; the supervisor ends within a second or so.
    pub fn request_stop(&self) {
        self.inner.stop.store(true, Ordering::SeqCst);
    }

    /// Stops one destination and leaves the others on air; the whole stream ends with the last one.
    /// False when this stream has no destination with this identity.
    pub fn stop_destination(&self, id: &str) -> bool {
        let entries = self.inner.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(entry) = entries.iter().find(|e| e.id == id) else { return false };
        entry.stop.store(true, Ordering::SeqCst);
        let over = |e: &Entry| {
            let link = *e.link.lock().unwrap_or_else(PoisonError::into_inner);
            e.stop.load(Ordering::SeqCst)
                || e.missing.is_some()
                || matches!(link, Link::Failed(_) | Link::Stopped)
        };
        let all_stopped = entries.iter().all(over);
        drop(entries);
        if all_stopped {
            self.request_stop();
        }
        true
    }

    /// The supervisor has ended.
    pub fn finished(&self) -> bool {
        self.join.as_ref().is_none_or(JoinHandle::is_finished)
    }

    pub fn phase(&self) -> Phase {
        *self.inner.phase.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sets the "now playing" text of every destination that can take it.
    pub fn set_title(&self, text: &str) {
        self.inner.title.set(text.trim());
    }

    /// Bytes sent to servers since the start.
    pub fn sent(&self) -> u64 {
        self.inner.sent.load(Ordering::Relaxed)
    }

    pub fn view(&self) -> View {
        let phase = self.phase();
        let now = Instant::now();
        let words = match phase {
            Phase::Starting => tr!("Starting…"),
            Phase::On => tr!("On air"),
            Phase::Ended(None) => tr!("Stopped"),
            Phase::Ended(Some(problem)) => problem.words(),
        };
        let entries = self.inner.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let destinations = entries
            .iter()
            .map(|e| {
                let link = *e.link.lock().unwrap_or_else(PoisonError::into_inner);
                DestinationView {
                    id: e.id.clone(),
                    label: e.label.clone(),
                    code: if e.missing.is_some() { "incomplete" } else { link.code() },
                    words: e.missing.map_or_else(|| session::words(link, now, e.bitrate), Missing::words),
                    live: link.is_live(),
                    trouble: e.missing.is_some() || link.is_failed(),
                }
            })
            .collect();
        View { words, running: matches!(phase, Phase::Starting | Phase::On), destinations }
    }

    /// Stops and waits for the end. For the exit of the application.
    pub fn stop_and_wait(&mut self) {
        self.request_stop();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for Streamer {
    fn drop(&mut self) {
        self.stop_and_wait();
    }
}

struct Console {
    source: Box<dyn AudioSource>,
    mix: Mix,
    rate: u32,
}

/// Whether the mix `id` does not exist for the console shown. The mixes are not known before a console
/// is there.
pub fn mix_is_gone(id: u16) -> bool {
    let registry = crate::softmix::shared();
    id != 0 && registry.folder().is_some() && registry.get(id).is_none()
}

fn open_input(input: Input) -> Result<Console, Problem> {
    match input {
        Input::Custom(source) => Ok(Console { source, mix: Mix::new(2, 0, Some(1)), rate: 48_000 }),
        Input::Mix(id) => {
            if mix_is_gone(id) {
                return Err(Problem::NoMix);
            }
            let source = crate::softmix::source::stereo_input(id).map_err(|_| Problem::NoConsole)?;
            Ok(Console { source, mix: Mix::new(2, 0, Some(1)), rate: 48_000 })
        }
        Input::Console => {
            let captures = meters::find_captures().map_err(|_| Problem::NoConsole)?;
            let found = capture::choose_main(&captures).ok_or(Problem::NoConsole)?;
            let main =
                found.tracks().into_iter().find(|t| t.source == Source::MainMix).ok_or(Problem::NoConsole)?;
            let source = capture::open_shared(found, capture::record_command, false)
                .map_err(|_| Problem::NoConsole)?;
            Ok(Console { source, mix: Mix::new(found.channels, main.left, main.right), rate: found.rate })
        }
    }
}

fn supervise(inner: &Arc<Inner>, destinations: Vec<(Destination, Secret)>, input: Input) -> Option<Problem> {
    let ready: Vec<usize> = destinations
        .iter()
        .enumerate()
        .filter(|(_, (d, s))| d.missing(s).is_none())
        .map(|(i, _)| i)
        .collect();
    if ready.is_empty() {
        return Some(Problem::NothingToStart);
    }
    let encoders = match encoder::probe() {
        Ok(e) => e,
        Err(Absent::Missing) => return Some(Problem::NoFfmpeg),
        Err(Absent::Broken) => return Some(Problem::FfmpegBroken),
    };
    let mut console = match open_input(input) {
        Ok(c) => c,
        Err(p) => return Some(p),
    };
    let mut running: BTreeMap<Key, Encoder> = BTreeMap::new();
    let mut workers = Vec::new();
    for position in ready {
        let (destination, secret) = &destinations[position];
        let link = inner.entries.lock().unwrap_or_else(PoisonError::into_inner)[position].link.clone();
        let key = Key { codec: destination.codec, bitrate: destination.bitrate };
        let Some(name) = encoders.pick(key.codec) else {
            *link.lock().unwrap_or_else(PoisonError::into_inner) = Link::Failed(Failure::CodecMissing);
            continue;
        };
        if let std::collections::btree_map::Entry::Vacant(slot) = running.entry(key) {
            match Encoder::start(encoder::command(key, name, console.rate), key.codec) {
                Ok(e) => {
                    slot.insert(e);
                }
                Err(_) => return Some(Problem::NoFfmpeg),
            }
        }
        let Some(encoder) = running.get(&key) else { continue };
        let shared = encoder.shared.clone();
        workers.push(session::spawn(Params {
            destination: destination.clone(),
            secret: secret.clone(),
            packets: shared.subscribe(),
            shared,
            link,
            stop: stop_of(inner, position),
            title: inner.title.clone(),
            sent: inner.sent.clone(),
        }));
    }
    if running.is_empty() {
        return Some(Problem::NothingToStart);
    }
    *inner.phase.lock().unwrap_or_else(PoisonError::into_inner) = Phase::On;
    let problem = pump(inner, &mut console, &running);
    inner.stop.store(true, Ordering::SeqCst);
    for entry in inner.entries.lock().unwrap_or_else(PoisonError::into_inner).iter() {
        entry.stop.store(true, Ordering::SeqCst);
    }
    drop(console);
    for worker in workers {
        let _ = worker.join();
    }
    drop(running);
    problem
}

fn stop_of(inner: &Inner, position: usize) -> Arc<AtomicBool> {
    let entries = inner.entries.lock().unwrap_or_else(PoisonError::into_inner);
    entries.get(position).map(|e| e.stop.clone()).unwrap_or_default()
}

fn pump(inner: &Inner, console: &mut Console, encoders: &BTreeMap<Key, Encoder>) -> Option<Problem> {
    loop {
        if inner.stop.load(Ordering::SeqCst) {
            return None;
        }
        match console.source.next(Duration::from_millis(100)) {
            Feed::Data(bytes) => {
                let stereo = console.mix.push(&bytes);
                if !stereo.is_empty() {
                    for encoder in encoders.values() {
                        encoder.feed(&stereo);
                    }
                }
            }
            Feed::Idle => {}
            Feed::End => return Some(Problem::SourceLost),
        }
        if encoders.values().any(|e| e.shared.ended.load(Ordering::SeqCst)) {
            return Some(Problem::EncoderStopped);
        }
    }
}
