//! The console's MIDI port, used through the ALSA raw MIDI device file.
//!
//! The console is a class-compliant USB MIDI device, so the kernel exposes it as
//! `/dev/snd/midiC<card>D0`. Reading and writing that file needs no library, no ALSA headers and
//! no `unsafe`, which keeps the build light; the card is found in `/proc/asound/cards`. Hot
//! plugging is handled by looking for the device again when it disappears.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::dispatch::Api;
use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::types::Command;

/// Name the kernel gives the console's sound card.
pub const DEVICE_NAME: &str = "rodecaster pro ii";

/// `O_NONBLOCK` as the kernel defines it on this architecture.
#[cfg(any(target_arch = "mips", target_arch = "mips64"))]
const NONBLOCK: i32 = 0o200;
#[cfg(any(target_arch = "sparc", target_arch = "sparc64"))]
const NONBLOCK: i32 = 0x4000;
#[cfg(not(any(
    target_arch = "mips",
    target_arch = "mips64",
    target_arch = "sparc",
    target_arch = "sparc64"
)))]
const NONBLOCK: i32 = 0o4000;

const POLL: Duration = Duration::from_millis(10);
const SEARCH: Duration = Duration::from_secs(2);
/// Programs a binding may have running at once.
const MAX_PROGRAMS: usize = 8;

/// Card number of the console in the text of `/proc/asound/cards`.
pub fn parse_cards(text: &str) -> Option<u32> {
    let mut cards: Vec<(u32, String)> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let header = trimmed
            .split_whitespace()
            .next()
            .and_then(|n| n.parse::<u32>().ok())
            .filter(|_| trimmed.contains('['));
        match header {
            Some(n) => cards.push((n, trimmed.to_lowercase())),
            None => {
                if let Some(last) = cards.last_mut() {
                    last.1.push(' ');
                    last.1.push_str(&trimmed.to_lowercase());
                }
            }
        }
    }
    cards.into_iter().find(|(_, text)| text.contains(DEVICE_NAME)).map(|(n, _)| n)
}

/// The raw MIDI device of the console, when it is plugged in.
pub fn find_device() -> Option<PathBuf> {
    let card = parse_cards(&fs::read_to_string("/proc/asound/cards").ok()?)?;
    let path = PathBuf::from(format!("/dev/snd/midiC{card}D0"));
    path.exists().then_some(path)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    NoteOn,
    NoteOff,
    ControlChange,
    ProgramChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message {
    pub kind: Kind,
    /// 1 to 16.
    pub channel: u8,
    /// Note, controller or program number.
    pub number: u8,
    /// Velocity or controller value; 0 for program changes.
    pub value: u8,
}

/// Turns a stream of MIDI bytes into messages, with running status.
#[derive(Debug, Default)]
pub struct Parser {
    status: u8,
    data: [u8; 2],
    have: usize,
}

impl Parser {
    pub fn feed(&mut self, byte: u8) -> Option<Message> {
        match byte {
            0xF8..=0xFF => None,
            0xF0..=0xF7 => {
                self.status = if byte == 0xF0 { 0xF0 } else { 0 };
                self.have = 0;
                None
            }
            0x80..=0xEF => {
                self.status = byte;
                self.have = 0;
                None
            }
            _ => {
                if self.status < 0x80 || self.status >= 0xF0 {
                    return None;
                }
                self.data[self.have] = byte;
                self.have += 1;
                let needed = if matches!(self.status & 0xF0, 0xC0 | 0xD0) { 1 } else { 2 };
                if self.have < needed {
                    return None;
                }
                self.have = 0;
                let channel = (self.status & 0x0F) + 1;
                let [a, b] = self.data;
                match self.status & 0xF0 {
                    0x80 => Some(Message { kind: Kind::NoteOff, channel, number: a, value: b }),
                    0x90 if b == 0 => Some(Message { kind: Kind::NoteOff, channel, number: a, value: 0 }),
                    0x90 => Some(Message { kind: Kind::NoteOn, channel, number: a, value: b }),
                    0xB0 => Some(Message { kind: Kind::ControlChange, channel, number: a, value: b }),
                    0xC0 => Some(Message { kind: Kind::ProgramChange, channel, number: a, value: 0 }),
                    _ => None,
                }
            }
        }
    }
}

/// What makes a binding fire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trigger {
    pub kind: Kind,
    pub number: u8,
    /// MIDI channel 1 to 16; any channel when absent.
    #[serde(default)]
    pub channel: Option<u8>,
    /// Required velocity or value; any when absent.
    #[serde(default)]
    pub value: Option<u8>,
}

impl Trigger {
    pub fn matches(&self, message: &Message) -> bool {
        self.kind == message.kind
            && self.number == message.number
            && self.channel.is_none_or(|c| c == message.channel)
            && self.value.is_none_or(|v| v == message.value)
    }
}

/// What a binding does. It only ever comes from the user's own preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// Runs a command of the automation interface.
    Api { command: Command },
    /// Starts a program with arguments, without a shell.
    Shell {
        program: String,
        #[serde(default)]
        args: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    #[serde(default)]
    pub name: String,
    pub trigger: Trigger,
    pub action: Action,
}

fn open_input(path: &PathBuf) -> io::Result<File> {
    OpenOptions::new().read(true).custom_flags(NONBLOCK).open(path)
}

/// Calls `on_message` for each message the console sends until `stop` is set. Returns when the
/// device disappears or cannot be read.
pub fn read_messages(
    path: &PathBuf,
    stop: &AtomicBool,
    mut on_message: impl FnMut(Message),
) -> io::Result<()> {
    let mut file = open_input(path)?;
    let mut parser = Parser::default();
    let mut buffer = [0u8; 256];
    while !stop.load(Ordering::Relaxed) {
        match file.read(&mut buffer) {
            Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the MIDI port closed")),
            Ok(n) => buffer[..n].iter().filter_map(|b| parser.feed(*b)).for_each(&mut on_message),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(POLL),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Sends notes to the console.
#[derive(Default)]
pub struct MidiOut;

impl MidiOut {
    fn write(bytes: [u8; 3]) -> Result<(), ApiError> {
        let path = find_device().ok_or_else(|| {
            ApiError::new(ErrorCode::NotConnected, "the console's MIDI port was not found; is it plugged in?")
        })?;
        let mut file = OpenOptions::new()
            .write(true)
            .open(&path)
            .map_err(|e| ApiError::new(ErrorCode::Failed, format!("cannot open the MIDI port: {e}")))?;
        file.write_all(&bytes)
            .map_err(|e| ApiError::new(ErrorCode::Failed, format!("cannot write to the MIDI port: {e}")))
    }

    /// Plays a note and waits for its release; for programs that exit right after.
    pub fn play_note(&self, channel: u8, note: u8, velocity: u8, duration_ms: u32) -> Result<(), ApiError> {
        let status = channel.saturating_sub(1) & 0x0F;
        Self::write([0x90 | status, note, velocity])?;
        thread::sleep(Duration::from_millis(u64::from(duration_ms)));
        Self::write([0x80 | status, note, 0])
    }

    /// Plays a note for `duration_ms`, then releases it from a background thread.
    pub fn send_note(&self, channel: u8, note: u8, velocity: u8, duration_ms: u32) -> Result<(), ApiError> {
        let status = channel.saturating_sub(1) & 0x0F;
        Self::write([0x90 | status, note, velocity])?;
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(u64::from(duration_ms)));
            let _ = Self::write([0x80 | status, note, 0]);
        });
        Ok(())
    }
}

/// Reads the console's MIDI port and runs the user's bindings.
pub struct MidiService {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl MidiService {
    pub fn start(bindings: Vec<Binding>, api: Arc<Api>) -> MidiService {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            let running = Arc::new(AtomicUsize::new(0));
            while !flag.load(Ordering::Relaxed) {
                if let Some(path) = find_device() {
                    let _ = read_messages(&path, &flag, |message| {
                        for binding in bindings.iter().filter(|b| b.trigger.matches(&message)) {
                            run_action(binding, &message, &api, &running);
                        }
                    });
                }
                for _ in 0..20 {
                    if flag.load(Ordering::Relaxed) {
                        return;
                    }
                    thread::sleep(SEARCH / 20);
                }
            }
        });
        MidiService { stop, thread: Some(thread) }
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn run_action(binding: &Binding, message: &Message, api: &Api, running: &Arc<AtomicUsize>) {
    match &binding.action {
        Action::Api { command } => {
            let _ = api.execute(command.clone(), None, Access::Local);
        }
        Action::Shell { program, args } => {
            if running.load(Ordering::Relaxed) >= MAX_PROGRAMS {
                return;
            }
            let child = std::process::Command::new(program)
                .args(args)
                .env("OPENCASTER_MIDI_KIND", format!("{:?}", message.kind))
                .env("OPENCASTER_MIDI_CHANNEL", message.channel.to_string())
                .env("OPENCASTER_MIDI_NUMBER", message.number.to_string())
                .env("OPENCASTER_MIDI_VALUE", message.value.to_string())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            if let Ok(mut child) = child {
                running.fetch_add(1, Ordering::Relaxed);
                let running = running.clone();
                thread::spawn(move || {
                    let _ = child.wait();
                    running.fetch_sub(1, Ordering::Relaxed);
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARDS: &str = " 0 [CODEC          ]: USB-Audio - USB AUDIO  CODEC\n                      BurrBrown from Texas Instruments USB AUDIO  CODEC at usb-0000:37:00.4-1.4, full\n 1 [NVidia         ]: HDA-Intel - HDA NVidia\n                      HDA NVidia at 0xdd080000 irq 48\n 4 [II             ]: USB-Audio - RODECaster Pro II\n                      R\u{d8}DE RODECaster Pro II at usb-0000:37:00.4-1.1, high speed\n";

    #[test]
    fn the_console_card_is_found() {
        assert_eq!(parse_cards(CARDS), Some(4));
        assert_eq!(parse_cards(" 0 [CODEC ]: USB-Audio - USB AUDIO  CODEC\n"), None);
        assert_eq!(parse_cards(""), None);
    }

    fn feed(parser: &mut Parser, bytes: &[u8]) -> Vec<Message> {
        bytes.iter().filter_map(|b| parser.feed(*b)).collect()
    }

    #[test]
    fn messages_are_decoded_with_running_status() {
        let mut p = Parser::default();
        let got = feed(&mut p, &[0x90, 60, 100, 61, 90, 0x80, 60, 0, 0x90, 62, 0]);
        assert_eq!(
            got,
            vec![
                Message { kind: Kind::NoteOn, channel: 1, number: 60, value: 100 },
                Message { kind: Kind::NoteOn, channel: 1, number: 61, value: 90 },
                Message { kind: Kind::NoteOff, channel: 1, number: 60, value: 0 },
                Message { kind: Kind::NoteOff, channel: 1, number: 62, value: 0 },
            ]
        );
        let got = feed(&mut p, &[0xBF, 7, 127, 0xC2, 5]);
        assert_eq!(got[0], Message { kind: Kind::ControlChange, channel: 16, number: 7, value: 127 });
        assert_eq!(got[1], Message { kind: Kind::ProgramChange, channel: 3, number: 5, value: 0 });
    }

    #[test]
    fn real_time_bytes_and_system_exclusive_are_skipped() {
        let mut p = Parser::default();
        let got = feed(&mut p, &[0x90, 60, 0xF8, 100, 0xF0, 1, 2, 3, 0xF7, 60, 100, 0x91, 10, 20]);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].number, 60);
        assert_eq!(got[1], Message { kind: Kind::NoteOn, channel: 2, number: 10, value: 20 });
        assert!(feed(&mut p, &[0xF0, 0x05, 0x06, 0xF7, 0x05]).is_empty());
    }

    #[test]
    fn triggers_match_what_they_name() {
        let on = Message { kind: Kind::NoteOn, channel: 10, number: 36, value: 127 };
        let t = |channel, value| Trigger { kind: Kind::NoteOn, number: 36, channel, value };
        assert!(t(None, None).matches(&on));
        assert!(t(Some(10), Some(127)).matches(&on));
        assert!(!t(Some(1), None).matches(&on));
        assert!(!t(None, Some(1)).matches(&on));
        assert!(!Trigger { kind: Kind::NoteOff, number: 36, channel: None, value: None }.matches(&on));
    }

    #[test]
    fn bindings_round_trip_through_json() {
        let text = r#"[
            {"name":"mute mic","trigger":{"kind":"note_on","number":36,"channel":10},
             "action":{"type":"api","command":{"method":"channel.mute","params":{"channel":1,"muted":true}}}},
            {"trigger":{"kind":"control_change","number":7},
             "action":{"type":"shell","program":"notify-send","args":["hello"]}}
        ]"#;
        let bindings: Vec<Binding> = serde_json::from_str(text).expect("parse");
        assert_eq!(bindings.len(), 2);
        assert!(matches!(&bindings[1].action, Action::Shell { program, .. } if program == "notify-send"));
        let again: Vec<Binding> =
            serde_json::from_str(&serde_json::to_string(&bindings).expect("write")).expect("read");
        assert_eq!(again, bindings);
    }
}
