//! The console's MIDI port: messages, the user's bindings and notes sent to the console.
//!
//! Reaching the port is the business of `platform::midi`. Hot plugging is handled by looking for
//! the port again when it disappears.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_device::place::{Owner, Place, Thing};
use serde::{Deserialize, Serialize};

use super::dispatch::Api;
use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::obs::{self, Do, Toggle};
use super::roster::Entry;
use super::sounds::{self, Play, SoundMode};
use super::types::Command;
use crate::chord::Chord;
use crate::desktop;
use crate::fleet::SessionId;
use crate::platform::{self, midi as port};

/// What the names the kernel gives to the sound cards of the Pro II and the Duo have in common.
pub const DEVICE_NAME: &str = "rodecaster";

const SEARCH: Duration = Duration::from_secs(2);
/// Programs a binding may have running at once.
const MAX_PROGRAMS: usize = 8;
/// Time during which a message can be what the console answers to a pad or a note OpenStentor sent.
const ECHO: Duration = Duration::from_millis(400);

/// True for the name a system gives a console's MIDI port.
pub fn is_console_port(name: &str) -> bool {
    name.to_lowercase().replace('ø', "o").contains(DEVICE_NAME)
}

/// The MIDI port of a console: a device file on Linux, the name of the port elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub path: PathBuf,
    /// Where its console is plugged in, when the system tells.
    pub place: Option<Place>,
}

/// Whether any console has a MIDI port on this computer.
pub fn any_device() -> bool {
    !port::ports().is_empty()
}

/// The MIDI port of `owner`, when it is plugged in. Without an owner, the one of the only console
/// there is.
pub fn find_device(owner: Option<&Owner>) -> Option<PathBuf> {
    let mut ports = port::ports();
    let own = match owner {
        Some(owner) => {
            let things: Vec<Thing> = ports.iter().map(|p| Thing::at(p.place.clone())).collect();
            owner.own(&things).ok()?.first().copied()?
        }
        None if ports.len() == 1 => 0,
        None => return None,
    };
    Some(ports.swap_remove(own).path)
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

    /// Whether `message` is the release of the press this trigger waits for: the note off of a
    /// note, or any value but the one of the press. A trigger for any value only knows 0.
    pub fn releases(&self, message: &Message) -> bool {
        let same = self.number == message.number && self.channel.is_none_or(|c| c == message.channel);
        let back = self.value.map_or(message.value == 0, |pressed| message.value != pressed);
        match self.kind {
            Kind::NoteOn => same && (message.kind == Kind::NoteOff || (message.kind == Kind::NoteOn && back)),
            Kind::ControlChange => same && message.kind == Kind::ControlChange && back,
            Kind::NoteOff | Kind::ProgramChange => false,
        }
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
    /// Plays a sound on this computer.
    Sound(Play),
    /// Presses a keyboard shortcut on this computer, when the desktop allows it.
    Keys { keys: String },
    /// Stops every sound the bindings started.
    StopSounds,
    /// Switches the program scene of OBS.
    ObsScene { scene: String },
    /// Starts or stops the recording of OBS.
    ObsRecording,
    /// Starts or stops the stream of OBS.
    ObsStreaming,
    /// A pad of the scene switcher: the scene goes on air, or in preview in studio mode.
    ObsSwitch { scene: String },
    /// Takes the preview of the studio mode on air with the transition chosen.
    ObsTake,
    /// Shows or hides a source of a scene.
    ObsSource {
        scene: String,
        source: String,
        #[serde(default)]
        show: Toggle,
    },
    /// Mutes or unmutes an audio source of OBS.
    ObsMute {
        input: String,
        #[serde(default)]
        mute: Toggle,
    },
    /// Saves the replay buffer.
    ObsReplay,
    /// Saves a screenshot of the program in the pictures folder.
    ObsScreenshot,
    /// Starts or stops the virtual camera.
    ObsVirtualCam,
    /// Runs a composition, which is kept by its number.
    Composition { id: u32 },
}

impl Action {
    /// What this action asks of OBS, when it asks something.
    pub fn for_obs(&self) -> Option<Do> {
        Some(match self {
            Action::ObsScene { scene } => Do::Scene(scene.clone()),
            Action::ObsRecording => Do::ToggleRecording,
            Action::ObsStreaming => Do::ToggleStreaming,
            Action::ObsSwitch { scene } => Do::Switch(scene.clone()),
            Action::ObsTake => Do::Take,
            Action::ObsSource { scene, source, show } => {
                Do::Source { scene: scene.clone(), source: source.clone(), show: *show }
            }
            Action::ObsMute { input, mute } => Do::Mute { input: input.clone(), mute: *mute },
            Action::ObsReplay => Do::SaveReplay,
            Action::ObsScreenshot => Do::Screenshot,
            Action::ObsVirtualCam => Do::VirtualCam,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    #[serde(default)]
    pub name: String,
    /// The console it acts on, by name or key; the one that sent the message when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub console: Option<String>,
    /// The key of the console whose messages it answers; every console when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub trigger: Trigger,
    pub action: Action,
}

impl Binding {
    /// Whether it answers the console whose key is `from`.
    pub fn listens_to(&self, from: Option<&str>) -> bool {
        self.source.is_none() || self.source.as_deref() == from
    }
}

/// Keeps a binding that presses a pad or plays a note on the console from answering its own effect,
/// which would press it again without end.
#[derive(Debug, Default)]
struct Echoes {
    sent: HashMap<usize, Instant>,
}

impl Echoes {
    /// Whether the binding at `index` may run at `now`.
    fn allows(&mut self, index: usize, action: &Action, now: Instant) -> bool {
        if !matches!(action, Action::Api { command: Command::PadPress { .. } | Command::MidiNote { .. } }) {
            return true;
        }
        if self.sent.get(&index).is_some_and(|at| now.saturating_duration_since(*at) < ECHO) {
            return false;
        }
        self.sent.insert(index, now);
        true
    }
}

/// Calls `on_message` for each message the console sends until `stop` is set. Returns when the
/// device disappears or cannot be read.
pub fn read_messages(path: &Path, stop: &AtomicBool, mut on_message: impl FnMut(Message)) -> io::Result<()> {
    let mut parser = Parser::default();
    port::read(path, stop, &mut |bytes| {
        bytes.iter().filter_map(|b| parser.feed(*b)).for_each(&mut on_message);
    })
}

/// Sends notes to the console.
#[derive(Default)]
pub struct MidiOut;

impl MidiOut {
    fn write(owner: Option<&Owner>, bytes: [u8; 3]) -> Result<(), ApiError> {
        let path = find_device(owner).ok_or_else(|| {
            ApiError::new(ErrorCode::NotConnected, "the console's MIDI port was not found; is it plugged in?")
        })?;
        port::write(&path, &bytes)
            .map_err(|e| ApiError::new(ErrorCode::Failed, format!("cannot write to the MIDI port: {e}")))
    }

    /// Plays a note and waits for its release; for programs that exit right after.
    pub fn play_note(
        &self,
        owner: Option<&Owner>,
        channel: u8,
        note: u8,
        velocity: u8,
        duration_ms: u32,
    ) -> Result<(), ApiError> {
        let status = channel.saturating_sub(1) & 0x0F;
        Self::write(owner, [0x90 | status, note, velocity])?;
        thread::sleep(Duration::from_millis(u64::from(duration_ms)));
        Self::write(owner, [0x80 | status, note, 0])
    }

    /// Plays a note for `duration_ms`, then releases it from a background thread.
    pub fn send_note(
        &self,
        owner: Option<&Owner>,
        channel: u8,
        note: u8,
        velocity: u8,
        duration_ms: u32,
    ) -> Result<(), ApiError> {
        let status = channel.saturating_sub(1) & 0x0F;
        Self::write(owner, [0x90 | status, note, velocity])?;
        let owner = owner.cloned();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(u64::from(duration_ms)));
            let _ = Self::write(owner.as_ref(), [0x80 | status, note, 0]);
        });
        Ok(())
    }
}

/// Reads the MIDI port of every console and runs the user's bindings.
pub struct MidiService {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl MidiService {
    pub fn start(bindings: Vec<Binding>, api: Arc<Api>) -> MidiService {
        MidiService::start_after(None, bindings, api)
    }

    /// [`MidiService::start`], once `before` has let go of the ports. The caller does not wait.
    pub fn start_after(before: Option<MidiService>, bindings: Vec<Binding>, api: Arc<Api>) -> MidiService {
        let stop = Arc::new(AtomicBool::new(false));
        if let Some(before) = &before {
            before.stop.store(true, Ordering::Relaxed);
        }
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            if let Some(before) = before {
                before.stop();
            }
            let bindings = Arc::new(bindings);
            let running = Arc::new(AtomicUsize::new(0));
            let mut readers: HashMap<SessionId, JoinHandle<()>> = HashMap::new();
            while !flag.load(Ordering::Relaxed) {
                readers.retain(|_, reader| !reader.is_finished());
                for entry in api.roster().entries() {
                    let id = entry.remote.id();
                    if readers.contains_key(&id) {
                        continue;
                    }
                    let Some(path) = entry.remote.seat().owner().and_then(|o| find_device(Some(&o))) else {
                        continue;
                    };
                    let (flag, api) = (flag.clone(), api.clone());
                    let (bindings, running) = (bindings.clone(), running.clone());
                    let reader = thread::spawn(move || {
                        let mut echoes = Echoes::default();
                        let mut held: Vec<Play> = Vec::new();
                        let _ = read_messages(&path, &flag, |message| {
                            let own = entry.remote.seat().key().map(|k| k.to_hex());
                            for (i, binding) in bindings.iter().enumerate() {
                                if !binding.listens_to(own.as_deref()) {
                                    continue;
                                }
                                match &binding.action {
                                    Action::Sound(play)
                                        if play.mode == SoundMode::Hold
                                            && binding.trigger.releases(&message) =>
                                    {
                                        sounds::board().release(play);
                                        held.retain(|p| p != play);
                                    }
                                    action if binding.trigger.matches(&message) => {
                                        if !echoes.allows(i, action, Instant::now()) {
                                            continue;
                                        }
                                        if let Action::Sound(play) = action
                                            && play.mode == SoundMode::Hold
                                        {
                                            held.push(play.clone());
                                        }
                                        run_action(binding, &message, &entry, &api, &running);
                                    }
                                    _ => {}
                                }
                            }
                        });
                        for play in &held {
                            sounds::board().release(play);
                        }
                    });
                    readers.insert(id, reader);
                }
                for _ in 0..20 {
                    if flag.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(SEARCH / 20);
                }
            }
            for (_, reader) in readers {
                let _ = reader.join();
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

/// Runs a binding for a message of the console `from`, which it acts on unless it names another.
fn run_action(binding: &Binding, message: &Message, from: &Entry, api: &Api, running: &Arc<AtomicUsize>) {
    let own = from.remote.seat().key().map(|k| k.to_hex());
    let console = binding.console.clone().or(own);
    if let Some(what) = binding.action.for_obs() {
        obs::global().run(what, desktop::say);
        return;
    }
    if let Action::Composition { id } = &binding.action {
        crate::compositions::run::start_from_pad(*id);
        return;
    }
    match &binding.action {
        Action::Api { command } => {
            let _ = api.execute_on(console.as_deref(), command.clone(), None, Access::Local);
        }
        Action::Sound(play) => {
            let _ = sounds::board().press(play);
        }
        Action::StopSounds => {
            sounds::board().stop_all();
        }
        Action::Keys { keys } => {
            if let Ok(chord) = Chord::parse(keys) {
                thread::spawn(move || {
                    let _ = platform::keys::press(&chord.sequence());
                });
            }
        }
        Action::Shell { program, args } => {
            if running.load(Ordering::Relaxed) >= MAX_PROGRAMS {
                return;
            }
            let child = std::process::Command::new(program)
                .args(args)
                .env("OPENSTENTOR_MIDI_KIND", format!("{:?}", message.kind))
                .env("OPENSTENTOR_MIDI_CHANNEL", message.channel.to_string())
                .env("OPENSTENTOR_MIDI_NUMBER", message.number.to_string())
                .env("OPENSTENTOR_MIDI_VALUE", message.value.to_string())
                .env("OPENSTENTOR_CONSOLE", console.unwrap_or_default())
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
        _ => {}
    }
}

/// Does `action` now and says in words why it could not. For what runs one step after another:
/// OBS is asked and answers, a program is started and not waited for.
pub fn execute(action: &Action, console: Option<&str>, api: &Api) -> Result<(), String> {
    if let Some(what) = action.for_obs() {
        return obs::global().perform(&what).map_err(|failure| failure.text());
    }
    match action {
        Action::Api { command } => {
            api.execute_on(console, command.clone(), None, Access::Local).map(|_| ()).map_err(|e| e.message)
        }
        Action::Sound(play) => sounds::board().press(play),
        Action::StopSounds => {
            sounds::board().stop_all();
            Ok(())
        }
        Action::Keys { keys } => {
            let chord = Chord::parse(keys).map_err(|_| keys.clone())?;
            platform::keys::press(&chord.sequence())
        }
        Action::Shell { program, args } => std::process::Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|mut child| {
                thread::spawn(move || {
                    let _ = child.wait();
                });
            })
            .map_err(|e| e.to_string()),
        Action::Composition { .. } => {
            Err(openstentor_i18n::tr!("A composition cannot start another composition."))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_console_port_is_recognised_whatever_its_spelling() {
        assert!(is_console_port("RODECaster Pro II"));
        assert!(is_console_port("2- R\u{d8}DECaster Pro II MIDI 1"));
        assert!(!is_console_port("USB MIDI Interface"));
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
        assert!(bindings.iter().all(|b| b.console.is_none()), "bindings written before consoles had names");
        assert!(bindings.iter().all(|b| b.listens_to(Some("00ff")) && b.listens_to(None)));
        let again: Vec<Binding> =
            serde_json::from_str(&serde_json::to_string(&bindings).expect("write")).expect("read");
        assert_eq!(again, bindings);
    }

    #[test]
    fn a_release_is_the_end_of_the_press_a_trigger_waits_for() {
        let note = Trigger { kind: Kind::NoteOn, number: 36, channel: Some(10), value: None };
        let off = Message { kind: Kind::NoteOff, channel: 10, number: 36, value: 0 };
        assert!(note.releases(&off));
        assert!(!note.releases(&Message { channel: 9, ..off }));
        assert!(!note.releases(&Message { number: 37, ..off }));
        assert!(!note.releases(&Message { kind: Kind::NoteOn, value: 100, ..off }));

        let cc = Trigger { kind: Kind::ControlChange, number: 7, channel: Some(1), value: Some(127) };
        let back = Message { kind: Kind::ControlChange, channel: 1, number: 7, value: 0 };
        assert!(cc.releases(&back));
        assert!(!cc.releases(&Message { value: 127, ..back }));
        let any = Trigger { value: None, ..cc.clone() };
        assert!(any.releases(&back) && any.matches(&back), "a press of any value also matches the release");
        assert!(!any.releases(&Message { value: 64, ..back }));
        assert!(!Trigger { value: Some(0), ..cc.clone() }.releases(&back));
        assert!(cc.releases(&Message { value: 64, ..back }), "the pad has its own value when released");
        assert!(
            !cc.releases(&Message { channel: 2, ..back }) && !cc.releases(&Message { number: 8, ..back })
        );

        let loud = Trigger { value: Some(100), ..note };
        assert!(loud.releases(&Message { kind: Kind::NoteOn, value: 10, ..off }) && loud.releases(&off));
        assert!(!loud.releases(&Message { kind: Kind::NoteOn, value: 100, ..off }));
    }

    #[test]
    fn a_binding_made_for_one_console_does_not_answer_another() {
        let text = r#"{"source":"00000000000000ff","trigger":{"kind":"note_on","number":36},
                       "action":{"type":"stop_sounds"}}"#;
        let binding: Binding = serde_json::from_str(text).expect("parse");
        assert!(binding.listens_to(Some("00000000000000ff")));
        assert!(!binding.listens_to(Some("00000000000000fe")) && !binding.listens_to(None));
        assert!(serde_json::to_string(&binding).expect("write").contains("\"source\":\"00000000000000ff\""));
    }

    #[test]
    fn a_pad_pressed_by_a_binding_does_not_press_it_again() {
        let press = Action::Api { command: Command::PadPress { bank: 1, pad: 1 } };
        let marker = Action::Api { command: Command::RecorderMarker };
        let (mut echoes, start) = (Echoes::default(), Instant::now());
        assert!(echoes.allows(0, &press, start));
        assert!(!echoes.allows(0, &press, start + ECHO / 4), "what comes back is not a press");
        assert!(echoes.allows(1, &press, start + ECHO / 4), "another binding may run once");
        assert!(!echoes.allows(1, &press, start + ECHO / 2), "two that press each other stop too");
        assert!(echoes.allows(0, &press, start + ECHO), "the next press of the person counts");
        assert!(echoes.allows(2, &marker, start) && echoes.allows(2, &marker, start));
    }

    #[test]
    fn the_actions_of_a_computer_round_trip_through_json() {
        let text = r#"[
            {"trigger":{"kind":"note_on","number":40,"channel":1},
             "action":{"type":"sound","file":"/sounds/horn.wav","output":"game","volume":70,"mode":"hold"}},
            {"trigger":{"kind":"note_on","number":41,"channel":1},
             "action":{"type":"keys","keys":"Ctrl+Shift+M"}},
            {"trigger":{"kind":"note_on","number":42,"channel":1},
             "action":{"type":"stop_sounds"}},
            {"trigger":{"kind":"note_on","number":43},
             "action":{"type":"sound","file":"/sounds/a.wav"}},
            {"trigger":{"kind":"note_on","number":44},
             "action":{"type":"obs_scene","scene":"Interview"}},
            {"trigger":{"kind":"note_on","number":45},"action":{"type":"obs_recording"}},
            {"trigger":{"kind":"note_on","number":46},"action":{"type":"obs_streaming"}},
            {"trigger":{"kind":"note_on","number":47},"action":{"type":"obs_switch","scene":"Intro"}},
            {"trigger":{"kind":"note_on","number":48},"action":{"type":"obs_take"}},
            {"trigger":{"kind":"note_on","number":49},
             "action":{"type":"obs_source","scene":"Intro","source":"Webcam","show":"off"}},
            {"trigger":{"kind":"note_on","number":50},"action":{"type":"obs_source","scene":"Intro","source":"Logo"}},
            {"trigger":{"kind":"note_on","number":51},"action":{"type":"obs_mute","input":"Mic/Aux","mute":"on"}},
            {"trigger":{"kind":"note_on","number":52},"action":{"type":"obs_mute","input":"Mic/Aux"}},
            {"trigger":{"kind":"note_on","number":53},"action":{"type":"obs_replay"}},
            {"trigger":{"kind":"note_on","number":54},"action":{"type":"obs_screenshot"}},
            {"trigger":{"kind":"note_on","number":55},"action":{"type":"obs_virtual_cam"}}
        ]"#;
        let bindings: Vec<Binding> = serde_json::from_str(text).expect("parse");
        assert!(
            matches!(&bindings[0].action, Action::Sound(p) if p.mode == SoundMode::Hold && p.volume == 70)
        );
        assert!(matches!(&bindings[1].action, Action::Keys { keys } if keys == "Ctrl+Shift+M"));
        assert_eq!(bindings[2].action, Action::StopSounds);
        assert!(matches!(&bindings[3].action, Action::Sound(p) if p.volume == 100 && p.output.is_none()));
        assert_eq!(bindings[4].action, Action::ObsScene { scene: "Interview".into() });
        assert_eq!(bindings[5].action, Action::ObsRecording);
        assert_eq!(bindings[6].action, Action::ObsStreaming);
        assert_eq!(bindings[7].action, Action::ObsSwitch { scene: "Intro".into() });
        assert_eq!(bindings[8].action, Action::ObsTake);
        assert_eq!(
            bindings[9].action,
            Action::ObsSource { scene: "Intro".into(), source: "Webcam".into(), show: Toggle::Off }
        );
        assert!(matches!(&bindings[10].action, Action::ObsSource { show: Toggle::Flip, .. }));
        assert_eq!(bindings[11].action, Action::ObsMute { input: "Mic/Aux".into(), mute: Toggle::On });
        assert!(matches!(&bindings[12].action, Action::ObsMute { mute: Toggle::Flip, .. }));
        assert_eq!(bindings[13].action, Action::ObsReplay);
        assert_eq!(bindings[14].action, Action::ObsScreenshot);
        assert_eq!(bindings[15].action, Action::ObsVirtualCam);
        assert_eq!(bindings[8].action.for_obs(), Some(Do::Take));
        assert_eq!(bindings[7].action.for_obs(), Some(Do::Switch("Intro".into())));
        assert_eq!(Action::StopSounds.for_obs(), None);
        assert_eq!(bindings[7].action, Action::ObsSwitch { scene: "Intro".into() });
        assert_eq!(bindings[8].action, Action::ObsTake);
        assert_eq!(
            bindings[9].action,
            Action::ObsSource { scene: "Intro".into(), source: "Webcam".into(), show: Toggle::Off }
        );
        assert!(matches!(&bindings[10].action, Action::ObsSource { show: Toggle::Flip, .. }));
        assert_eq!(bindings[11].action, Action::ObsMute { input: "Mic/Aux".into(), mute: Toggle::On });
        assert!(matches!(&bindings[12].action, Action::ObsMute { mute: Toggle::Flip, .. }));
        assert_eq!(bindings[13].action, Action::ObsReplay);
        assert_eq!(bindings[14].action, Action::ObsScreenshot);
        assert_eq!(bindings[15].action, Action::ObsVirtualCam);
        assert_eq!(bindings[8].action.for_obs(), Some(Do::Take));
        assert_eq!(bindings[7].action.for_obs(), Some(Do::Switch("Intro".into())));
        assert_eq!(Action::StopSounds.for_obs(), None);
        let again: Vec<Binding> =
            serde_json::from_str(&serde_json::to_string(&bindings).expect("write")).expect("read");
        assert_eq!(again, bindings);
    }
}
