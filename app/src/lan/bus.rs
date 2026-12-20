//! One capture of the console's sound shared by every output that wants it.
//!
//! A [`Bus`] opens the capture when the first output subscribes and closes it when the last one
//! leaves, so nothing is read from the console while nothing is shared. Each output gets the same
//! stereo samples at 48 kHz.

use std::collections::HashMap;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use openstentor_i18n::tr;

use crate::capture::{self, AudioSource, Feed};
use crate::meters::{self, Capture, Source};

/// The rate of everything the outputs share.
pub const RATE: u32 = 48_000;
const QUEUE: usize = 64;
const WAIT: Duration = Duration::from_millis(100);

/// The channels of the console that are shared, in the order they are sent: a stereo mix, or any
/// list of what the capture exposes (a track of two channels counts for two). Software mixes can
/// be added later as other kinds of source.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChannelSet(pub Vec<Source>);

/// Channels from here up stand for the software mixes: `Unknown(SOFT_BASE + id)`.
pub const SOFT_BASE: u16 = 0xF000;

/// The highest id a software mix can have.
pub const MOST_MIX_ID: u16 = 0x0FFF;

/// The source that stands for the software mix `id`; an id out of range stops at the last one.
pub fn mix_source(id: u16) -> Source {
    Source::Unknown(SOFT_BASE + id.min(MOST_MIX_ID))
}

/// The software mix a source stands for.
pub fn mix_id(source: Source) -> Option<u16> {
    match source {
        Source::Unknown(n) if n >= SOFT_BASE => Some(n - SOFT_BASE),
        _ => None,
    }
}

/// The name a source has in the settings.
pub fn source_slug(source: Source) -> String {
    match source {
        Source::MainMix => "main".into(),
        Source::Fader(n) => format!("fader-{n}"),
        Source::VirtualFader(n) => format!("virtual-{n}"),
        Source::Combo(n) => format!("input-{n}"),
        Source::Bluetooth => "bluetooth".into(),
        Source::SmartPads => "pads".into(),
        Source::System => "system".into(),
        Source::Chat => "chat".into(),
        Source::Usb2 => "usb2".into(),
        Source::ChatSend => "chat-send".into(),
        Source::Secondary => "usb2-capture".into(),
        Source::Unknown(n) if n >= SOFT_BASE => format!("mix-{}", n - SOFT_BASE),
        Source::Unknown(n) => format!("channel-{n}"),
    }
}

pub fn source_from_slug(slug: &str) -> Option<Source> {
    let number = |prefix: &str| slug.strip_prefix(prefix).and_then(|n| n.parse::<u16>().ok());
    Some(match slug {
        "main" => Source::MainMix,
        "bluetooth" => Source::Bluetooth,
        "pads" => Source::SmartPads,
        "system" => Source::System,
        "chat" => Source::Chat,
        "usb2" => Source::Usb2,
        "chat-send" => Source::ChatSend,
        "usb2-capture" => Source::Secondary,
        _ => {
            if let Some(n) = number("fader-") {
                Source::Fader(u8::try_from(n).ok()?)
            } else if let Some(n) = number("virtual-") {
                Source::VirtualFader(u8::try_from(n).ok()?)
            } else if let Some(n) = number("input-") {
                Source::Combo(u8::try_from(n).ok()?)
            } else if let Some(n) = number("mix-") {
                mix_source(n.min(MOST_MIX_ID))
            } else {
                Source::Unknown(number("channel-").filter(|n| *n < SOFT_BASE)?)
            }
        }
    })
}

impl ChannelSet {
    pub fn main() -> ChannelSet {
        ChannelSet(vec![Source::MainMix])
    }

    /// `main,fader-1,fader-2`; what is not understood is left out, and nothing left is the main mix.
    pub fn from_slug(text: &str) -> ChannelSet {
        let list: Vec<Source> = text.split(',').filter_map(|s| source_from_slug(s.trim())).collect();
        if list.is_empty() { ChannelSet::main() } else { ChannelSet(list) }
    }

    pub fn slug(&self) -> String {
        self.0.iter().map(|s| source_slug(*s)).collect::<Vec<_>>().join(",")
    }
}

/// The capture that holds every source of `set` and the channels to take from it, in order. The
/// sources must all be on one capture.
pub fn locate(captures: &[Capture], set: &ChannelSet) -> Result<(Capture, Vec<usize>), String> {
    let first = set.0.first().copied().unwrap_or(Source::MainMix);
    let holds = |c: &Capture| c.tracks().iter().any(|t| t.source == first);
    let capture = (first == Source::MainMix)
        .then(|| capture::choose_main(captures).filter(|c| holds(c)))
        .flatten()
        .or_else(|| captures.iter().find(|c| holds(c)))
        .ok_or_else(|| tr!("The console's sound is not there"))?;
    let tracks = capture.tracks();
    let mut indices = Vec::new();
    for source in &set.0 {
        let track = tracks
            .iter()
            .find(|t| t.source == *source)
            .ok_or_else(|| tr!("These channels are not all on the same sound device of the console"))?;
        indices.push(track.left);
        indices.extend(track.right);
    }
    Ok((capture.clone(), indices))
}

/// `pw-record` as a command that writes the whole capture as 32-bit float at 48 kHz.
pub fn capture_command(capture: &Capture) -> Command {
    let mut command = Command::new("pw-record");
    command.args([
        "--raw",
        "--target",
        &capture.node_name,
        "--rate",
        &RATE.to_string(),
        "--channels",
        &capture.channels.to_string(),
        "--format",
        "f32",
        "--latency",
        "480",
    ]);
    if capture.positions.len() == capture.channels {
        command.args(["--channel-map", &capture.positions.join(",")]);
    }
    command.args([
        "-P",
        "{ application.name = \"OpenStentor\" node.name = \"openstentor-network\" \
         media.name = \"Sharing on the local network\" node.dont-fallback = true node.dont-move = true \
         node.dont-reconnect = true stream.dont-remix = true }",
        "-",
    ]);
    command
}

/// One step of a [`Tap`].
pub enum Step {
    /// Interleaved samples of every channel of the set.
    Audio(Vec<f32>),
    Idle,
    End,
}

/// A capture reduced to the channels that are wanted.
pub struct Tap {
    source: Box<dyn AudioSource>,
    channels: usize,
    take: Vec<usize>,
    carry: Vec<u8>,
}

impl Tap {
    /// `channels` is the width of the frames `source` writes as 32-bit float; `take` the channels
    /// kept, in the order they come out.
    pub fn new(source: Box<dyn AudioSource>, channels: usize, take: Vec<usize>) -> Tap {
        Tap { source, channels: channels.max(1), take, carry: Vec::new() }
    }

    /// Channels in each frame that comes out.
    pub fn width(&self) -> usize {
        self.take.len()
    }

    pub fn next(&mut self, wait: Duration) -> Step {
        match self.source.next(wait) {
            Feed::Idle => Step::Idle,
            Feed::End => Step::End,
            Feed::Data(bytes) => {
                self.carry.extend_from_slice(&bytes);
                let frame = self.channels * 4;
                let whole = self.carry.len() / frame * frame;
                let mut out = Vec::with_capacity(whole / frame * self.take.len());
                for chunk in self.carry[..whole].chunks_exact(frame) {
                    for channel in &self.take {
                        let at = (*channel).min(self.channels - 1) * 4;
                        out.push(f32::from_le_bytes([
                            chunk[at],
                            chunk[at + 1],
                            chunk[at + 2],
                            chunk[at + 3],
                        ]));
                    }
                }
                self.carry.drain(..whole);
                if out.is_empty() { Step::Idle } else { Step::Audio(out) }
            }
        }
    }
}

/// Where a bus gets its sound.
pub trait Provider: Send + Sync {
    fn open(&self, set: &ChannelSet) -> Result<Tap, String>;
}

/// The console: `pw-record` on Linux, the stream of the sound system on Windows and macOS.
pub struct ConsoleProvider;

impl Provider for ConsoleProvider {
    fn open(&self, set: &ChannelSet) -> Result<Tap, String> {
        if let Some(id) = set.0.iter().find_map(|s| mix_id(*s)) {
            return match set.0.as_slice() {
                [_] => crate::softmix::source::open(id),
                _ => Err(tr!("A mix of this computer cannot be sent together with other channels")),
            };
        }
        let captures = meters::find_captures().map_err(|_| capture::cannot_read())?;
        let (capture, take) = locate(&captures, set)?;
        let source = capture::open_shared(&capture, capture_command, true)?;
        Ok(Tap::new(source, capture.channels, take))
    }
}

/// Interleaved samples of the set, shared by every reader.
pub type Chunk = Arc<Vec<f32>>;

struct Run {
    stop: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

struct Inner {
    subs: Vec<(u64, SyncSender<Chunk>)>,
    next: u64,
    run: Option<Run>,
}

/// The shared capture of one thing.
pub struct Bus {
    set: ChannelSet,
    width: AtomicUsize,
    provider: Arc<dyn Provider>,
    inner: Mutex<Inner>,
}

/// A place at the bus: the chunks of sound arrive on `rx`. Leaving is dropping it.
pub struct Subscription {
    pub rx: Receiver<Chunk>,
    id: u64,
    bus: Arc<Bus>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.bus.leave(self.id);
    }
}

impl Bus {
    pub fn new(set: ChannelSet, provider: Arc<dyn Provider>) -> Arc<Bus> {
        Arc::new(Bus {
            set,
            width: AtomicUsize::new(2),
            provider,
            inner: Mutex::new(Inner { subs: Vec::new(), next: 0, run: None }),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes a place, opening the capture when it is not open.
    pub fn subscribe(self: &Arc<Bus>) -> Result<Subscription, String> {
        let mut inner = self.lock();
        let alive = inner.run.as_ref().is_some_and(|r| !r.finished.load(Ordering::Relaxed));
        if !alive {
            inner.run = None;
            inner.subs.clear();
            let tap = self.provider.open(&self.set)?;
            self.width.store(tap.width(), Ordering::Relaxed);
            let stop = Arc::new(AtomicBool::new(false));
            let finished = Arc::new(AtomicBool::new(false));
            inner.run = Some(Run { stop: stop.clone(), finished: finished.clone() });
            let bus = self.clone();
            thread::spawn(move || {
                bus.pump(tap, &stop);
                finished.store(true, Ordering::Relaxed);
                bus.lock().subs.clear();
            });
        }
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let id = inner.next;
        inner.next += 1;
        inner.subs.push((id, tx));
        Ok(Subscription { rx, id, bus: self.clone() })
    }

    fn leave(&self, id: u64) {
        let mut inner = self.lock();
        inner.subs.retain(|(i, _)| *i != id);
        if inner.subs.is_empty() {
            inner.run = None;
        }
    }

    /// Channels in each frame the bus gives; known once it has been opened.
    pub fn width(&self) -> usize {
        self.width.load(Ordering::Relaxed)
    }

    /// Number of outputs reading.
    pub fn readers(&self) -> usize {
        self.lock().subs.len()
    }

    fn pump(&self, mut tap: Tap, stop: &AtomicBool) {
        while !stop.load(Ordering::Relaxed) {
            match tap.next(WAIT) {
                Step::Idle => {}
                Step::End => return,
                Step::Audio(samples) => {
                    let chunk = Arc::new(samples);
                    self.lock().subs.retain(|(_, tx)| {
                        !matches!(tx.try_send(chunk.clone()), Err(TrySendError::Disconnected(_)))
                    });
                }
            }
        }
    }
}

/// The buses of a program, one for each thing wanted.
pub struct Buses {
    provider: Arc<dyn Provider>,
    made: Mutex<HashMap<ChannelSet, Arc<Bus>>>,
}

impl Buses {
    pub fn new(provider: Arc<dyn Provider>) -> Buses {
        Buses { provider, made: Mutex::new(HashMap::new()) }
    }

    pub fn bus(&self, set: &ChannelSet) -> Arc<Bus> {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        made.entry(set.clone()).or_insert_with(|| Bus::new(set.clone(), self.provider.clone())).clone()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// Frames of two channels, `1.0` left and `-1.0` right, as often as asked.
    pub struct Steady;

    impl AudioSource for Steady {
        fn next(&mut self, wait: Duration) -> Feed {
            thread::sleep(wait.min(Duration::from_millis(5)));
            let mut bytes = Vec::new();
            for _ in 0..48 {
                bytes.extend_from_slice(&1.0f32.to_le_bytes());
                bytes.extend_from_slice(&(-1.0f32).to_le_bytes());
            }
            Feed::Data(bytes)
        }
    }

    pub struct Fake {
        pub opened: AtomicUsize,
    }

    impl Provider for Fake {
        fn open(&self, _set: &ChannelSet) -> Result<Tap, String> {
            self.opened.fetch_add(1, Ordering::Relaxed);
            Ok(Tap::new(Box::new(Steady), 2, vec![0, 1]))
        }
    }

    struct Once(Vec<Vec<u8>>);

    impl AudioSource for Once {
        fn next(&mut self, _wait: Duration) -> Feed {
            if self.0.is_empty() { Feed::Idle } else { Feed::Data(self.0.remove(0)) }
        }
    }

    #[test]
    fn a_tap_keeps_the_channels_that_are_wanted_and_whole_frames() {
        let frame =
            |a: f32, b: f32, c: f32| [a, b, c].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
        let mut bytes = frame(0.1, 0.2, 0.3);
        bytes.extend(frame(0.4, 0.5, 0.6));
        let (first, rest) = bytes.split_at(14);
        let mut tap = Tap::new(Box::new(Once(vec![first.to_vec(), rest.to_vec()])), 3, vec![2, 0]);
        assert_eq!(tap.width(), 2);
        let Step::Audio(a) = tap.next(Duration::ZERO) else { panic!("audio") };
        assert_eq!(a, [0.3, 0.1]);
        let Step::Audio(b) = tap.next(Duration::ZERO) else { panic!("audio") };
        assert_eq!(b, [0.6, 0.4]);
        assert!(matches!(tap.next(Duration::ZERO), Step::Idle));
    }

    #[test]
    fn a_tap_can_send_one_channel_or_many() {
        let bytes: Vec<u8> = [0.5f32, 0.7].iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut one = Tap::new(Box::new(Once(vec![bytes.clone()])), 2, vec![1]);
        let Step::Audio(a) = one.next(Duration::ZERO) else { panic!("audio") };
        assert_eq!(a, [0.7]);
        let mut many = Tap::new(Box::new(Once(vec![bytes])), 2, vec![0, 1, 1, 0]);
        let Step::Audio(b) = many.next(Duration::ZERO) else { panic!("audio") };
        assert_eq!(b, [0.5, 0.7, 0.7, 0.5]);
    }

    #[test]
    fn the_capture_opens_for_the_first_reader_and_closes_for_the_last() {
        let provider = Arc::new(Fake { opened: AtomicUsize::new(0) });
        let bus = Bus::new(ChannelSet::main(), provider.clone());
        let a = bus.subscribe().expect("first");
        let b = bus.subscribe().expect("second");
        assert_eq!(provider.opened.load(Ordering::Relaxed), 1);
        assert_eq!(bus.readers(), 2);
        assert_eq!(bus.width(), 2);
        let chunk = a.rx.recv_timeout(Duration::from_secs(2)).expect("sound");
        assert_eq!(&chunk[..2], &[1.0, -1.0]);
        assert!(b.rx.recv_timeout(Duration::from_secs(2)).is_ok());
        drop(a);
        assert_eq!(bus.readers(), 1);
        drop(b);
        assert_eq!(bus.readers(), 0);
        let again = bus.subscribe().expect("again");
        assert_eq!(provider.opened.load(Ordering::Relaxed), 2);
        drop(again);
    }

    #[test]
    fn the_demo_has_a_sound_of_its_own_and_starts_no_program() {
        let (capture, take) = locate(&[Capture::demo(false)], &ChannelSet::main()).expect("the main mix");
        let source = capture::open_shared(&capture, |_| panic!("a program would record"), true);
        let mut tap = Tap::new(source.expect("the sound"), capture.channels, take);
        let heard = (0..20).any(|_| match tap.next(Duration::from_millis(40)) {
            Step::Audio(samples) => samples.iter().any(|s| s.abs() > 0.1),
            _ => false,
        });
        assert!(heard, "the made-up sound is not silent");
    }

    #[test]
    fn a_set_of_channels_has_a_stable_name() {
        let set = ChannelSet(vec![
            Source::MainMix,
            Source::Fader(3),
            Source::Combo(1),
            Source::Unknown(7),
            Source::ChatSend,
        ]);
        assert_eq!(set.slug(), "main,fader-3,input-1,channel-7,chat-send");
        assert_eq!(ChannelSet::from_slug(&set.slug()), set);
        assert_eq!(ChannelSet::from_slug("nonsense,"), ChannelSet::main());
        assert_eq!(source_from_slug("fader-999"), None);
    }

    #[test]
    fn a_software_mix_is_a_source_with_a_name_of_its_own() {
        let set = ChannelSet::from_slug("mix-3");
        assert_eq!(set.0, [mix_source(3)]);
        assert_eq!(set.slug(), "mix-3");
        assert_eq!(mix_id(mix_source(3)), Some(3));
        assert_eq!(mix_id(Source::Fader(1)), None);
        assert_eq!(source_from_slug("channel-61441"), None);
    }

    #[test]
    fn a_mix_id_out_of_range_stops_at_the_last_one_and_never_wraps() {
        assert_eq!(mix_source(MOST_MIX_ID), Source::Unknown(0xFFFF));
        assert_eq!(mix_source(u16::MAX), mix_source(MOST_MIX_ID));
        assert_eq!(mix_id(mix_source(u16::MAX)), Some(MOST_MIX_ID));
        assert_eq!(source_from_slug("mix-65535"), Some(mix_source(MOST_MIX_ID)));
    }
}
