//! The thread that holds the connection to GoXLR Utility: it connects, retries, follows the changes
//! and sends the commands, so that the interface never waits for the daemon.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use openstentor_goxlr::{Client, Command, Error, Event, Status};
use serde_json::Value;

/// How long a refused connection waits before it is tried again.
const RETRY: Duration = Duration::from_secs(3);
const CONNECT: Duration = Duration::from_secs(2);
const VENDOR: &str = "1220";
const PRODUCT_FULL: &str = "8fe0";
const PRODUCT_MINI: &str = "8fe4";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Full,
    Mini,
}

impl Model {
    pub fn name(self) -> &'static str {
        match self {
            Model::Full => "GoXLR",
            Model::Mini => "GoXLR Mini",
        }
    }
}

/// What the thread says to the interface.
#[derive(Clone, Debug)]
pub enum Report {
    /// Nothing is tried.
    Off,
    /// The daemon cannot be reached.
    Absent { why: Error, plugged: Option<Model> },
    /// The daemon answers: its status, and the lighting of each mixer by serial number.
    Connected { status: Arc<Status>, lighting: Value },
    /// The connection ended.
    Lost { why: String, plugged: Option<Model> },
    /// A command was not accepted.
    Refused(Error),
}

pub(crate) enum Message {
    Connect(Option<String>),
    Retry,
    Send(String, Command),
    Daemon(u64, Event),
    Stop,
}

/// The thread, stopped when dropped.
pub(crate) struct Link {
    messages: Sender<Message>,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    pub(crate) fn spawn(usb: Option<PathBuf>, report: impl Fn(Report) + Send + 'static) -> Link {
        let (messages, received) = mpsc::channel();
        let own = messages.clone();
        let thread = thread::Builder::new()
            .name("goxlr-link".into())
            .spawn(move || run(&received, &own, usb.as_deref(), &report))
            .map_err(|e| eprintln!("openstentor: the GoXLR cannot be followed: {e}"))
            .ok();
        Link { messages, thread }
    }

    pub(crate) fn tell(&self, message: Message) {
        let _ = self.messages.send(message);
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.tell(Message::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The GoXLR plugged in this computer, told by its USB numbers without opening it. `devices` is the
/// folder of the USB devices of Linux.
pub fn plugged(devices: &Path) -> Option<Model> {
    let read = |file: PathBuf| fs::read_to_string(file).unwrap_or_default().trim().to_ascii_lowercase();
    fs::read_dir(devices).ok()?.flatten().find_map(|device| {
        let dir = device.path();
        if read(dir.join("idVendor")) != VENDOR {
            return None;
        }
        match read(dir.join("idProduct")).as_str() {
            PRODUCT_FULL => Some(Model::Full),
            PRODUCT_MINI => Some(Model::Mini),
            _ => None,
        }
    })
}

fn connected(client: &Client, status: Arc<Status>) -> Report {
    let raw = client.raw_status();
    let lighting = raw
        .get("mixers")
        .and_then(Value::as_object)
        .map(|mixers| {
            mixers
                .iter()
                .filter_map(|(serial, mixer)| Some((serial.clone(), mixer.get("lighting")?.clone())))
                .collect::<serde_json::Map<_, _>>()
        })
        .unwrap_or_default();
    Report::Connected { status, lighting: Value::Object(lighting) }
}

/// Which setting a command writes, when only its last value matters.
fn target(command: &Command) -> Option<(std::mem::Discriminant<Command>, u8)> {
    use Command as C;
    let which = match command {
        C::SetVolume(channel, _) | C::SetSubMixVolume(channel, _) => *channel as u8,
        C::SetEqGain(band, _) => *band as u8,
        C::SetEqMiniGain(band, _) => *band as u8,
        C::SetMicrophoneGain(kind, _) => *kind as u8,
        C::SetSwearButtonVolume(_)
        | C::SetGateThreshold(_)
        | C::SetGateAttenuation(_)
        | C::SetCompressorThreshold(_)
        | C::SetCompressorMakeupGain(_)
        | C::SetDeeser(_)
        | C::SetReverbAmount(_)
        | C::SetEchoAmount(_)
        | C::SetPitchAmount(_)
        | C::SetGenderAmount(_) => 0,
        _ => return None,
    };
    Some((std::mem::discriminant(command), which))
}

/// Whether a command that waits writes the same setting of the same mixer again.
fn replaced(serial: &str, command: &Command, waiting: &VecDeque<Message>) -> bool {
    let Some(mine) = target(command) else { return false };
    waiting.iter().any(|message| {
        matches!(message, Message::Send(other, next) if other == serial && target(next) == Some(mine))
    })
}

fn run(received: &Receiver<Message>, own: &Sender<Message>, usb: Option<&Path>, report: &dyn Fn(Report)) {
    let mut address: Option<String> = None;
    let mut client: Option<Client> = None;
    let mut generation = 0u64;
    let mut was_connected = false;
    let mut waiting = VecDeque::new();
    loop {
        let message = match waiting.pop_front() {
            Some(message) => Some(message),
            None if client.is_none() && address.is_some() => match received.recv_timeout(RETRY) {
                Ok(message) => Some(message),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            },
            None => match received.recv() {
                Ok(message) => Some(message),
                Err(_) => break,
            },
        };
        let connect = match message {
            Some(Message::Stop) => break,
            Some(Message::Connect(to)) => {
                client = None;
                was_connected = false;
                generation += 1;
                address = to;
                if address.is_none() {
                    report(Report::Off);
                }
                true
            }
            Some(Message::Retry) | None => true,
            Some(Message::Daemon(from, event)) if from == generation => {
                match event {
                    Event::Changed(status) => {
                        if let Some(client) = &client {
                            report(connected(client, status));
                        }
                    }
                    Event::Lost(why) => {
                        client = None;
                        report(Report::Lost { why, plugged: usb.and_then(plugged) });
                    }
                }
                false
            }
            Some(Message::Daemon(..)) => false,
            Some(Message::Send(serial, command)) => {
                waiting.extend(received.try_iter());
                if !replaced(&serial, &command, &waiting)
                    && let Some(client) = &client
                    && let Err(e) = client.send(&serial, command)
                {
                    report(Report::Refused(e));
                }
                false
            }
        };
        if !connect || client.is_some() {
            continue;
        }
        let Some(to) = &address else { continue };
        match Client::connect(to, CONNECT) {
            Ok((new, events)) => {
                generation += 1;
                was_connected = true;
                let (forward, from) = (own.clone(), generation);
                let forwarding = thread::Builder::new().name("goxlr-events".into()).spawn(move || {
                    for event in events {
                        if forward.send(Message::Daemon(from, event)).is_err() {
                            break;
                        }
                    }
                });
                if let Err(e) = forwarding {
                    eprintln!("openstentor: the changes of the GoXLR cannot be followed: {e}");
                }
                report(connected(&new, new.status()));
                client = Some(new);
            }
            Err(why) => {
                let plugged = usb.and_then(plugged);
                report(match was_connected {
                    true => Report::Lost { why: why.to_string(), plugged },
                    false => Report::Absent { why, plugged },
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use openstentor_goxlr::types::ChannelName;

    use super::*;

    #[test]
    fn the_usb_numbers_tell_the_model() {
        let dir = tempfile::tempdir().expect("dir");
        assert_eq!(plugged(dir.path()), None);
        let device = dir.path().join("1-2");
        fs::create_dir(&device).expect("device");
        fs::write(device.join("idVendor"), "1220\n").expect("vendor");
        fs::write(device.join("idProduct"), "8fe4\n").expect("product");
        assert_eq!(plugged(dir.path()), Some(Model::Mini));
        fs::write(device.join("idProduct"), "8fe0\n").expect("product");
        assert_eq!(plugged(dir.path()), Some(Model::Full));
        fs::write(device.join("idVendor"), "19f7\n").expect("vendor");
        assert_eq!(plugged(dir.path()), None);
    }

    #[test]
    fn only_the_last_value_of_a_setting_is_sent() {
        let music = |v| Command::SetVolume(ChannelName::Music, v);
        let waiting = VecDeque::from([Message::Send("a".into(), music(9))]);
        assert!(replaced("a", &music(3), &waiting));
        assert!(!replaced("b", &music(3), &waiting));
        assert!(!replaced("a", &Command::SetVolume(ChannelName::Mic, 3), &waiting));
        assert!(!replaced("a", &Command::SetFXEnabled(true), &waiting));
    }
}
