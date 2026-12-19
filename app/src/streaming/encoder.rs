//! Encoding the main mix with `ffmpeg`, run as a child process.
//!
//! One `ffmpeg` runs per codec and bit rate, whatever the number of destinations that use it. It
//! reads stereo float samples on its standard input and writes the encoded stream on its standard
//! output; [`Encoder`] cuts that stream into packets and hands each one to every destination that
//! listens ([`Shared`]). Ogg is cut at page boundaries and its header pages are kept, so that a
//! destination that reconnects starts again with them. ffmpeg connecting by itself (`icecast://`)
//! would give neither a title call, nor several destinations from one encode, nor a say in the
//! reconnection, which is why the connection is ours.

use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use super::{Codec, output_rate};

/// What is shared between the encoders and the destinations: encoded packets.
pub type Packet = Arc<Vec<u8>>;

/// An encode: a codec at a bit rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    pub codec: Codec,
    pub bitrate: u32,
}

/// The audio encoders of the installed ffmpeg.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Encoders {
    names: Vec<String>,
}

impl Encoders {
    /// Reads the output of `ffmpeg -encoders`.
    pub fn parse(text: &str) -> Encoders {
        let names = text
            .lines()
            .skip_while(|l| !l.trim_start().starts_with("---"))
            .skip(1)
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let flags = words.next()?;
                (flags.len() == 6 && flags.starts_with('A')).then(|| words.next().map(str::to_string))?
            })
            .collect();
        Encoders { names }
    }

    /// The encoder to use for `codec`, if there is one. The experimental `opus` encoder of ffmpeg is
    /// not used.
    pub fn pick(&self, codec: Codec) -> Option<&'static str> {
        let wanted: &[&'static str] = match codec {
            Codec::Opus => &["libopus"],
            Codec::Mp3 => &["libmp3lame"],
            Codec::Aac => &["libfdk_aac", "aac"],
        };
        wanted.iter().copied().find(|n| self.names.iter().any(|x| x == n))
    }

    pub fn has(&self, codec: Codec) -> bool {
        self.pick(codec).is_some()
    }
}

/// Why ffmpeg could not be asked what it can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absent {
    /// There is no `ffmpeg` to run.
    Missing,
    /// It ran and failed.
    Broken,
}

/// Asks the installed ffmpeg for its audio encoders.
pub fn probe() -> Result<Encoders, Absent> {
    let program = crate::lan::ffmpeg::find().ok_or(Absent::Missing)?;
    let output = Command::new(program)
        .args(["-hide_banner", "-encoders"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| if e.kind() == io::ErrorKind::NotFound { Absent::Missing } else { Absent::Broken })?;
    if !output.status.success() {
        return Err(Absent::Broken);
    }
    Ok(Encoders::parse(&String::from_utf8_lossy(&output.stdout)))
}

/// The container ffmpeg writes for a codec.
fn format(codec: Codec) -> &'static str {
    match codec {
        Codec::Opus => "ogg",
        Codec::Mp3 => "mp3",
        Codec::Aac => "adts",
    }
}

/// The arguments of ffmpeg: stereo 32-bit float at `rate` in, the stream of `key` out.
pub fn arguments(key: Key, encoder: &str, rate: u32) -> Vec<String> {
    let mut args: Vec<String> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-f",
        "f32le",
        "-ar",
        &rate.to_string(),
        "-ac",
        "2",
        "-i",
        "pipe:0",
        "-vn",
        "-ar",
        &output_rate(key.codec).to_string(),
        "-ac",
        "2",
        "-c:a",
        encoder,
        "-b:a",
        &format!("{}k", key.bitrate),
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    match key.codec {
        Codec::Opus => {
            args.extend(["-application", "audio", "-vbr", "on", "-page_duration", "200000"].map(String::from))
        }
        Codec::Mp3 => args.extend(["-write_xing", "0", "-id3v2_version", "0"].map(String::from)),
        Codec::Aac => {}
    }
    args.extend(["-flush_packets", "1", "-f", format(key.codec), "pipe:1"].map(String::from));
    args
}

/// The ffmpeg command for an encode.
pub fn command(key: Key, encoder: &str, rate: u32) -> Command {
    let mut command = Command::new(crate::lan::ffmpeg::find().unwrap_or_else(|| "ffmpeg".into()));
    command.args(arguments(key, encoder, rate));
    command
}

/// Takes two channels out of interleaved 32-bit float frames and gives them as stereo.
#[derive(Clone, Debug)]
pub struct Mix {
    channels: usize,
    left: usize,
    right: usize,
    rest: Vec<u8>,
}

impl Mix {
    /// A mono track (`right` is `None`) is sent on both sides. A channel that does not exist is
    /// replaced by the first one.
    pub fn new(channels: usize, left: usize, right: Option<usize>) -> Mix {
        let channels = channels.max(1);
        let valid = |c: usize| if c < channels { c } else { 0 };
        Mix { channels, left: valid(left), right: valid(right.unwrap_or(left)), rest: Vec::new() }
    }

    /// The stereo frames of the whole frames in `bytes` (what is left waits for the next call).
    pub fn push(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.rest.extend_from_slice(bytes);
        let frame = self.channels * 4;
        let whole = self.rest.len() / frame * frame;
        let mut out = Vec::with_capacity(whole / self.channels * 2);
        for f in self.rest[..whole].chunks_exact(frame) {
            out.extend_from_slice(&f[self.left * 4..self.left * 4 + 4]);
            out.extend_from_slice(&f[self.right * 4..self.right * 4 + 4]);
        }
        self.rest.drain(..whole);
        out
    }
}

/// A piece of the encoded stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Sent first on every connection (the header pages of an Ogg stream).
    Header(Vec<u8>),
    Audio(Vec<u8>),
}

/// Cuts the stream of ffmpeg into pieces.
#[derive(Debug)]
pub enum Splitter {
    /// Everything is audio: MP3 and AAC streams can be joined anywhere.
    Raw,
    Ogg {
        buffer: Vec<u8>,
        headers_open: bool,
    },
}

const MAX_OGG_BUFFER: usize = 4 << 20;

impl Splitter {
    pub fn for_codec(codec: Codec) -> Splitter {
        match codec {
            Codec::Opus => Splitter::Ogg { buffer: Vec::new(), headers_open: true },
            Codec::Mp3 | Codec::Aac => Splitter::Raw,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) -> Vec<Piece> {
        match self {
            Splitter::Raw => vec![Piece::Audio(bytes.to_vec())],
            Splitter::Ogg { buffer, headers_open } => {
                buffer.extend_from_slice(bytes);
                let mut pieces = Vec::new();
                loop {
                    match ogg_page(buffer) {
                        Page::Skip(n) => {
                            buffer.drain(..n);
                        }
                        Page::Need => break,
                        Page::Whole { len, granule } => {
                            let page: Vec<u8> = buffer.drain(..len).collect();
                            if *headers_open && granule == 0 {
                                pieces.push(Piece::Header(page));
                            } else {
                                *headers_open = false;
                                pieces.push(Piece::Audio(page));
                            }
                        }
                    }
                }
                if buffer.len() > MAX_OGG_BUFFER {
                    buffer.clear();
                }
                pieces
            }
        }
    }
}

enum Page {
    /// Bytes that are not the start of a page.
    Skip(usize),
    Need,
    Whole {
        len: usize,
        granule: u64,
    },
}

fn ogg_page(buffer: &[u8]) -> Page {
    if buffer.is_empty() {
        return Page::Need;
    }
    if !buffer.starts_with(b"OggS") {
        let keep = buffer.windows(4).position(|w| w == b"OggS");
        return match keep {
            Some(i) => Page::Skip(i),
            None => Page::Skip(buffer.len().saturating_sub(3).max(1)),
        };
    }
    if buffer.len() < 27 {
        return Page::Need;
    }
    let segments = usize::from(buffer[26]);
    if buffer.len() < 27 + segments {
        return Page::Need;
    }
    let body: usize = buffer[27..27 + segments].iter().map(|b| usize::from(*b)).sum();
    let len = 27 + segments + body;
    if buffer.len() < len {
        return Page::Need;
    }
    let mut granule = [0u8; 8];
    granule.copy_from_slice(&buffer[6..14]);
    Page::Whole { len, granule: u64::from_le_bytes(granule) }
}

/// What the destinations of one encode read.
#[derive(Default)]
pub struct Shared {
    /// Sent before the audio on every connection.
    pub head: Mutex<Vec<u8>>,
    /// The encoder has produced audio.
    pub ready: AtomicBool,
    /// The encoder stopped producing.
    pub ended: AtomicBool,
    sinks: Mutex<Vec<SyncSender<Packet>>>,
}

/// Packets a destination can fall behind by, about 20 s of audio in the usual sizes.
const BACKLOG: usize = 256;

impl Shared {
    /// A new reader of the stream.
    pub fn subscribe(&self) -> Receiver<Packet> {
        let (tx, rx) = mpsc::sync_channel(BACKLOG);
        self.sinks.lock().unwrap_or_else(PoisonError::into_inner).push(tx);
        rx
    }

    /// Gives a piece to every destination; one that is too slow loses it, one that is gone is forgotten.
    pub fn publish(&self, piece: Piece) {
        match piece {
            Piece::Header(bytes) => self.head.lock().unwrap_or_else(PoisonError::into_inner).extend(bytes),
            Piece::Audio(bytes) => {
                let packet: Packet = Arc::new(bytes);
                self.sinks.lock().unwrap_or_else(PoisonError::into_inner).retain(|sink| {
                    !matches!(sink.try_send(packet.clone()), Err(mpsc::TrySendError::Disconnected(_)))
                });
                self.ready.store(true, Ordering::SeqCst);
            }
        }
    }
}

/// A running ffmpeg.
pub struct Encoder {
    child: Child,
    input: Option<SyncSender<Vec<u8>>>,
    threads: Vec<JoinHandle<()>>,
    pub shared: Arc<Shared>,
}

/// Blocks of audio waiting for ffmpeg.
const INPUT_BACKLOG: usize = 64;

impl Encoder {
    pub fn start(mut command: Command, codec: Codec) -> io::Result<Encoder> {
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let (Some(mut stdin), Some(mut stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("ffmpeg has no pipes"));
        };
        let shared = Arc::new(Shared::default());
        let (input, blocks) = mpsc::sync_channel::<Vec<u8>>(INPUT_BACKLOG);
        let writer = thread::spawn(move || {
            while let Ok(block) = blocks.recv() {
                if stdin.write_all(&block).is_err() {
                    break;
                }
            }
        });
        let reader = {
            let shared = shared.clone();
            thread::spawn(move || {
                let mut splitter = Splitter::for_codec(codec);
                let mut buffer = vec![0u8; 16 * 1024];
                while let Ok(n) = stdout.read(&mut buffer) {
                    if n == 0 {
                        break;
                    }
                    for piece in splitter.push(&buffer[..n]) {
                        shared.publish(piece);
                    }
                }
                shared.ended.store(true, Ordering::SeqCst);
            })
        };
        Ok(Encoder { child, input: Some(input), threads: vec![writer, reader], shared })
    }

    /// Sends stereo float samples; they are dropped when ffmpeg is too slow.
    pub fn feed(&self, stereo: &[u8]) {
        if let Some(input) = &self.input {
            let _ = input.try_send(stereo.to_vec());
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = " Encoders:\n V..... = Video\n A..... = Audio\n ------\n \
 A....D aac                  AAC (Advanced Audio Coding)\n \
 A....D libmp3lame           libmp3lame MP3 (MPEG audio layer 3) (codec mp3)\n \
 A....D libopus              libopus Opus (codec opus)\n \
 V....D libx264              libx264 H.264\n \
 A..X.D opus                 Opus\n";

    #[test]
    fn the_encoders_of_the_listing() {
        let e = Encoders::parse(LISTING);
        assert_eq!(e.pick(Codec::Opus), Some("libopus"));
        assert_eq!(e.pick(Codec::Mp3), Some("libmp3lame"));
        assert_eq!(e.pick(Codec::Aac), Some("aac"));
    }

    #[test]
    fn a_missing_encoder_is_not_offered() {
        let e = Encoders::parse(" ------\n A....D aac AAC\n A..X.D opus Opus\n");
        assert!(!e.has(Codec::Opus));
        assert!(!e.has(Codec::Mp3));
        assert!(e.has(Codec::Aac));
        assert!(!Encoders::parse("").has(Codec::Aac));
    }

    #[test]
    fn the_fdk_encoder_is_preferred_for_aac() {
        let e = Encoders::parse(" ------\n A....D aac AAC\n A....D libfdk_aac Fraunhofer\n");
        assert_eq!(e.pick(Codec::Aac), Some("libfdk_aac"));
    }

    fn has(args: &[String], pair: [&str; 2]) -> bool {
        args.windows(2).any(|w| w[0] == pair[0] && w[1] == pair[1])
    }

    #[test]
    fn the_radio_runs_the_same_ffmpeg_as_the_sharing() {
        let found = crate::lan::ffmpeg::find().unwrap_or_else(|| "ffmpeg".into());
        let command = command(Key { codec: Codec::Mp3, bitrate: 128 }, "libmp3lame", 48_000);
        assert_eq!(command.get_program(), found.as_os_str());
    }

    #[test]
    fn the_command_of_an_opus_encode() {
        let args = arguments(Key { codec: Codec::Opus, bitrate: 96 }, "libopus", 48_000);
        assert!(has(&args, ["-f", "f32le"]));
        assert!(has(&args, ["-i", "pipe:0"]));
        assert!(has(&args, ["-c:a", "libopus"]));
        assert!(has(&args, ["-b:a", "96k"]));
        assert!(has(&args, ["-f", "ogg"]));
        assert_eq!(args.last().map(String::as_str), Some("pipe:1"));
    }

    #[test]
    fn the_command_of_an_mp3_and_an_aac_encode() {
        let mp3 = arguments(Key { codec: Codec::Mp3, bitrate: 128 }, "libmp3lame", 44_100);
        assert!(has(&mp3, ["-f", "mp3"]));
        assert!(has(&mp3, ["-write_xing", "0"]));
        assert!(has(&mp3, ["-ar", "44100"]));
        let aac = arguments(Key { codec: Codec::Aac, bitrate: 64 }, "aac", 48_000);
        assert!(has(&aac, ["-f", "adts"]));
        assert!(has(&aac, ["-ar", "48000"]));
        assert!(has(&aac, ["-b:a", "64k"]));
    }

    fn frames(channels: usize, count: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        for f in 0..count {
            for c in 0..channels {
                bytes.extend_from_slice(&((f * 10 + c) as f32).to_le_bytes());
            }
        }
        bytes
    }

    fn floats(bytes: &[u8]) -> Vec<f32> {
        bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
    }

    #[test]
    fn the_main_mix_is_taken_out_of_a_multitrack_capture() {
        let mut mix = Mix::new(4, 0, Some(1));
        assert_eq!(floats(&mix.push(&frames(4, 2))), [0.0, 1.0, 10.0, 11.0]);
        let mut other = Mix::new(4, 2, Some(3));
        assert_eq!(floats(&other.push(&frames(4, 1))), [2.0, 3.0]);
    }

    #[test]
    fn a_frame_cut_in_two_waits_for_its_end() {
        let bytes = frames(2, 3);
        let mut mix = Mix::new(2, 0, Some(1));
        let first = mix.push(&bytes[..10]);
        assert_eq!(floats(&first), [0.0, 1.0]);
        let second = mix.push(&bytes[10..]);
        assert_eq!(floats(&second), [10.0, 11.0, 20.0, 21.0]);
    }

    #[test]
    fn a_mono_track_is_sent_on_both_sides_and_a_wrong_channel_falls_back() {
        let mut mono = Mix::new(3, 2, None);
        assert_eq!(floats(&mono.push(&frames(3, 1))), [2.0, 2.0]);
        let mut wrong = Mix::new(2, 5, Some(9));
        assert_eq!(floats(&wrong.push(&frames(2, 1))), [0.0, 0.0]);
    }

    fn page(granule: u64, body: usize, tag: u8) -> Vec<u8> {
        let mut p = b"OggS".to_vec();
        p.extend([0, 0]);
        p.extend(granule.to_le_bytes());
        p.extend([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let full = body / 255;
        let mut table = vec![255u8; full];
        table.push((body % 255) as u8);
        p.push(table.len() as u8);
        p.extend(table);
        p.extend(std::iter::repeat_n(tag, body));
        p
    }

    #[test]
    fn ogg_headers_are_kept_apart_from_audio() {
        let (a, b, c, d) = (page(0, 19, 1), page(0, 60, 2), page(960, 300, 3), page(1920, 10, 4));
        let mut s = Splitter::for_codec(Codec::Opus);
        let all: Vec<u8> = [a.clone(), b.clone(), c.clone(), d.clone()].concat();
        let pieces = s.push(&all);
        assert_eq!(pieces, [Piece::Header(a), Piece::Header(b), Piece::Audio(c), Piece::Audio(d)]);
    }

    #[test]
    fn a_page_in_pieces_is_whole_when_it_ends() {
        let p = page(960, 600, 7);
        let mut s = Splitter::for_codec(Codec::Opus);
        let mut got = Vec::new();
        for chunk in p.chunks(100) {
            got.extend(s.push(chunk));
        }
        assert_eq!(got, [Piece::Audio(p)]);
    }

    #[test]
    fn noise_before_a_page_is_dropped() {
        let p = page(480, 5, 9);
        let mut s = Splitter::for_codec(Codec::Opus);
        let mut bytes = b"junk".to_vec();
        bytes.extend(&p);
        assert_eq!(s.push(&bytes), [Piece::Audio(p)]);
    }

    #[test]
    fn a_later_page_without_a_position_is_audio() {
        let (head, audio, late) = (page(0, 5, 1), page(960, 5, 2), page(0, 5, 3));
        let mut s = Splitter::for_codec(Codec::Opus);
        let pieces = s.push(&[head.clone(), audio.clone(), late.clone()].concat());
        assert_eq!(pieces, [Piece::Header(head), Piece::Audio(audio), Piece::Audio(late)]);
    }

    #[test]
    fn mp3_is_passed_as_it_comes() {
        let mut s = Splitter::for_codec(Codec::Mp3);
        assert_eq!(s.push(b"abc"), [Piece::Audio(b"abc".to_vec())]);
    }

    #[test]
    fn packets_reach_every_listener_and_the_head_is_kept() {
        let shared = Shared::default();
        let a = shared.subscribe();
        let b = shared.subscribe();
        shared.publish(Piece::Header(vec![1, 2]));
        assert!(!shared.ready.load(Ordering::SeqCst));
        shared.publish(Piece::Audio(vec![3]));
        assert!(shared.ready.load(Ordering::SeqCst));
        drop(b);
        shared.publish(Piece::Audio(vec![4]));
        assert_eq!(*a.recv().expect("one"), [3]);
        assert_eq!(*a.recv().expect("two"), [4]);
        assert_eq!(*shared.head.lock().expect("lock"), [1, 2]);
    }

    #[test]
    fn a_slow_listener_loses_packets_without_blocking() {
        let shared = Shared::default();
        let slow = shared.subscribe();
        for i in 0..(BACKLOG + 50) {
            shared.publish(Piece::Audio(vec![(i % 256) as u8]));
        }
        assert_eq!(slow.try_iter().count(), BACKLOG);
    }
}
