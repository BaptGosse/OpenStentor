//! OSC bridge: the same commands over UDP, for mixing surfaces and show-control software.
//!
//! Addresses (all start with `/openstentor`):
//!
//! | Address | Arguments | Effect |
//! |---|---|---|
//! | `/channel/<n>/mute` | `i`/`T`/`F` | mute (1) or unmute (0) |
//! | `/channel/<n>/listen` | `i`/`T`/`F` | listen on or off (physical channels) |
//! | `/channel/<n>/level` | `f` 0 to 1 | level of a virtual fader |
//! | `/pad/<bank>/<pad>` | none, or non-zero | press a pad |
//! | `/bank` | `i` 1 to 8 | select a bank |
//! | `/bank/next`, `/bank/previous` | none, or non-zero | step through banks |
//! | `/recorder/start`, `pause`, `resume`, `stop`, `marker` | none, or non-zero | recorder |
//! | `/show/save` | none, or non-zero | save the show |
//! | `/sync` | none | send the whole state back |
//! | `/console/<name>/…` | as above | the same addresses, for one console |
//!
//! Without `/console/<name>` a message is for the console shown in the application, and feedback comes
//! from it. `<name>` is the name of the console in lower case with `-` between words, its number in
//! the switcher, or the beginning of its key. With several consoles, the recorder needs it, and each
//! of them also sends its feedback under its own name.
//!
//! `<n>` is a channel number or a name without slash. Feedback is sent under the same addresses
//! (`/channel/<n>/mute` as `i`, `/level` as `f`, `/pad/<bank>/<pad>/active`, `/bank`,
//! `/recorder/state` as `s`, `/recorder/elapsed` in milliseconds, `/connection`), and
//! `/openstentor/error` carries the reason of a refused command.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::dispatch::Api;
use super::exec::Access;
use super::hub::{Feed, Filter, Notice, Whose};
use super::read;
use super::roster::slug;
use super::types::{ChannelRef, Command, Event, StateInfo};

const MAX_PACKET: usize = 16 * 1024;
const MAX_MESSAGES: usize = 256;
const MAX_DEPTH: usize = 4;
const MAX_PEERS: usize = 8;
const PEER_LIFETIME: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Int(i32),
    Float(f32),
    Text(String),
    Bool(bool),
    Nil,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub address: String,
    pub args: Vec<Arg>,
}

impl Message {
    pub fn new(address: impl Into<String>, args: Vec<Arg>) -> Message {
        Message { address: address.into(), args }
    }
}

fn padded(len: usize) -> usize {
    (len + 4) & !3
}

fn read_string(data: &[u8], pos: &mut usize) -> Result<String, String> {
    let rest = data.get(*pos..).ok_or("truncated packet")?;
    let end = rest.iter().position(|b| *b == 0).ok_or("string without end")?;
    let text = std::str::from_utf8(&rest[..end]).map_err(|_| "string is not UTF-8")?.to_string();
    *pos += padded(end);
    if *pos > data.len() {
        return Err("truncated packet".into());
    }
    Ok(text)
}

fn take<'a>(data: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8], String> {
    let end = pos.checked_add(len).filter(|e| *e <= data.len()).ok_or("truncated packet")?;
    let slice = &data[*pos..end];
    *pos = end;
    Ok(slice)
}

fn parse_message(data: &[u8]) -> Result<Message, String> {
    let mut pos = 0;
    let address = read_string(data, &mut pos)?;
    if !address.starts_with('/') {
        return Err("address must start with /".into());
    }
    if pos >= data.len() {
        return Ok(Message { address, args: Vec::new() });
    }
    let tags = read_string(data, &mut pos)?;
    let tags = tags.strip_prefix(',').ok_or("missing type tags")?;
    let mut args = Vec::new();
    for tag in tags.chars() {
        let arg = match tag {
            'i' => Arg::Int(i32::from_be_bytes(take(data, &mut pos, 4)?.try_into().map_err(|_| "bad int")?)),
            'f' => {
                Arg::Float(f32::from_be_bytes(take(data, &mut pos, 4)?.try_into().map_err(|_| "bad float")?))
            }
            'd' => Arg::Float(f64::from_be_bytes(
                take(data, &mut pos, 8)?.try_into().map_err(|_| "bad double")?,
            ) as f32),
            'h' => {
                let v = i64::from_be_bytes(take(data, &mut pos, 8)?.try_into().map_err(|_| "bad int64")?);
                Arg::Int(v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
            }
            's' | 'S' => Arg::Text(read_string(data, &mut pos)?),
            'T' => Arg::Bool(true),
            'F' => Arg::Bool(false),
            'N' | 'I' => Arg::Nil,
            other => return Err(format!("unsupported argument type '{other}'")),
        };
        args.push(arg);
        if args.len() > 32 {
            return Err("too many arguments".into());
        }
    }
    Ok(Message { address, args })
}

fn parse_into(data: &[u8], depth: usize, out: &mut Vec<Message>) -> Result<(), String> {
    if out.len() >= MAX_MESSAGES {
        return Err("too many messages".into());
    }
    if let Some(rest) = data.strip_prefix(b"#bundle\0") {
        if depth >= MAX_DEPTH {
            return Err("bundles nested too deeply".into());
        }
        let mut pos = 8;
        while pos < rest.len() {
            let size = i32::from_be_bytes(take(rest, &mut pos, 4)?.try_into().map_err(|_| "bad size")?);
            let size = usize::try_from(size).map_err(|_| "negative size")?;
            let element = take(rest, &mut pos, size)?;
            parse_into(element, depth + 1, out)?;
        }
        return Ok(());
    }
    out.push(parse_message(data)?);
    Ok(())
}

/// Messages of a packet, which is one message or a bundle of them.
pub fn parse_packet(data: &[u8]) -> Result<Vec<Message>, String> {
    let mut out = Vec::new();
    parse_into(data, 0, &mut out)?;
    Ok(out)
}

fn push_string(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(text.as_bytes());
    out.resize(out.len() + (padded(text.len()) - text.len()), 0);
}

pub fn encode(message: &Message) -> Vec<u8> {
    let mut out = Vec::new();
    push_string(&mut out, &message.address);
    let mut tags = String::from(",");
    for arg in &message.args {
        tags.push(match arg {
            Arg::Int(_) => 'i',
            Arg::Float(_) => 'f',
            Arg::Text(_) => 's',
            Arg::Bool(true) => 'T',
            Arg::Bool(false) => 'F',
            Arg::Nil => 'N',
        });
    }
    push_string(&mut out, &tags);
    for arg in &message.args {
        match arg {
            Arg::Int(i) => out.extend(i.to_be_bytes()),
            Arg::Float(f) => out.extend(f.to_be_bytes()),
            Arg::Text(s) => push_string(&mut out, s),
            Arg::Bool(_) | Arg::Nil => {}
        }
    }
    out
}

/// What an incoming message asks for.
#[derive(Debug, PartialEq)]
pub enum Request {
    Command(Command),
    Sync,
}

/// Splits `/openstentor/console/<name>/rest` into the name and `/openstentor/rest`.
pub fn split_console(message: Message) -> (Option<String>, Message) {
    let Some(rest) = message.address.strip_prefix("/openstentor/console/") else { return (None, message) };
    let (name, rest) = rest.split_once('/').unwrap_or((rest, ""));
    (Some(name.to_string()), Message::new(format!("/openstentor/{rest}"), message.args))
}

/// The feedback of one console among several.
fn named(console: &str, message: Message) -> Message {
    let rest = message.address.strip_prefix("/openstentor/").unwrap_or(&message.address);
    Message::new(format!("/openstentor/console/{}/{rest}", slug(console)), message.args)
}

fn truthy(args: &[Arg]) -> bool {
    match args.first() {
        None | Some(Arg::Nil) => true,
        Some(Arg::Int(i)) => *i != 0,
        Some(Arg::Float(f)) => *f > 0.0,
        Some(Arg::Bool(b)) => *b,
        Some(Arg::Text(t)) => !matches!(t.as_str(), "0" | "false" | "off" | ""),
    }
}

fn flag(args: &[Arg]) -> Result<bool, String> {
    match args.first() {
        Some(Arg::Nil) | None => Err("this address needs a value (1 or 0)".into()),
        Some(_) => Ok(truthy(args)),
    }
}

fn number(args: &[Arg]) -> Result<f32, String> {
    match args.first() {
        Some(Arg::Float(f)) => Ok(*f),
        Some(Arg::Int(i)) => Ok(*i as f32),
        _ => Err("this address needs a number".into()),
    }
}

/// Reads an incoming message. `Ok(None)` for a message that asks for nothing, such as the
/// release (0) of a touch button.
pub fn to_request(message: &Message) -> Result<Option<Request>, String> {
    let address = message.address.as_str();
    let parts: Vec<&str> = address.trim_start_matches('/').split('/').collect();
    let args = message.args.as_slice();
    let press = |command: Command| Ok(truthy(args).then_some(Request::Command(command)));
    let bad = || Err(format!("unknown address {address}"));
    let number_at = |t: &str| t.parse::<u8>().map_err(|_| format!("\"{t}\" is not a number"));
    match parts.as_slice() {
        ["openstentor", "sync"] => Ok(Some(Request::Sync)),
        ["openstentor", "channel", c, action] => {
            let channel = ChannelRef::from(*c);
            match *action {
                "mute" => Ok(Some(Request::Command(Command::ChannelMute { channel, muted: flag(args)? }))),
                "listen" => Ok(Some(Request::Command(Command::ChannelListen { channel, on: flag(args)? }))),
                "level" => {
                    Ok(Some(Request::Command(Command::ChannelLevel { channel, level: number(args)? })))
                }
                _ => bad(),
            }
        }
        ["openstentor", "pad", b, p] => press(Command::PadPress { bank: number_at(b)?, pad: number_at(p)? }),
        ["openstentor", "bank"] => {
            let bank = number(args)?;
            if bank.fract() != 0.0 || !(1.0..=255.0).contains(&bank) {
                return Err("bank must be a whole number from 1 to 8".into());
            }
            Ok(Some(Request::Command(Command::BankSelect { bank: bank as u8 })))
        }
        ["openstentor", "bank", "next"] => press(Command::BankStep { step: 1 }),
        ["openstentor", "bank", "previous"] => press(Command::BankStep { step: -1 }),
        ["openstentor", "recorder", "start"] => press(Command::RecorderStart),
        ["openstentor", "recorder", "pause"] => press(Command::RecorderPause),
        ["openstentor", "recorder", "resume"] => press(Command::RecorderResume),
        ["openstentor", "recorder", "stop"] => press(Command::RecorderStop),
        ["openstentor", "recorder", "marker"] => press(Command::RecorderMarker),
        ["openstentor", "show", "save"] => {
            press(Command::ShowSave { include_credentials: false, output: None })
        }
        _ => bad(),
    }
}

fn int(value: bool) -> Arg {
    Arg::Int(i32::from(value))
}

/// Feedback messages for an event.
pub fn feedback(event: &Event) -> Vec<Message> {
    let at = |path: String, args: Vec<Arg>| Message::new(format!("/openstentor/{path}"), args);
    match event {
        Event::Connection(c) => vec![at("connection".into(), vec![Arg::Text(c.state.clone())])],
        Event::Channel(c) => {
            let n = c.channel;
            vec![
                at(format!("channel/{n}/mute"), vec![int(c.muted)]),
                at(format!("channel/{n}/listen"), vec![int(c.listening)]),
                at(format!("channel/{n}/level"), vec![Arg::Float(c.level)]),
            ]
        }
        Event::Pad { bank, pad, active, .. } => {
            vec![at(format!("pad/{bank}/{pad}/active"), vec![int(*active)])]
        }
        Event::Bank { bank } => vec![at("bank".into(), vec![Arg::Int(i32::from(*bank))])],
        Event::Recorder(r) => vec![
            at("recorder/state".into(), vec![Arg::Text(r.state.clone())]),
            at("recorder/elapsed".into(), vec![Arg::Int(i32::try_from(r.elapsed_ms).unwrap_or(i32::MAX))]),
        ],
        Event::Meters(_)
        | Event::Obs(_)
        | Event::Streaming(_)
        | Event::Lan(_)
        | Event::Mixes(_)
        | Event::Composition(_) => Vec::new(),
    }
}

/// Every value of the state, as feedback messages.
pub fn state_messages(state: &StateInfo) -> Vec<Message> {
    let mut out = feedback(&Event::Connection(state.connection.clone()));
    for channel in &state.channels {
        out.extend(feedback(&Event::Channel(channel.clone())));
    }
    out.extend(feedback(&Event::Bank { bank: state.pads.bank }));
    for slot in &state.pads.slots {
        out.extend(feedback(&Event::Pad {
            bank: state.pads.bank,
            pad: slot.pad,
            name: slot.name.clone(),
            active: slot.active,
        }));
    }
    out.extend(feedback(&Event::Recorder(state.recorder.clone())));
    out
}

pub struct OscConfig {
    pub listen: SocketAddr,
    /// Where feedback goes; when absent, to every sender seen in the last minute.
    pub feedback: Option<SocketAddr>,
}

pub struct OscServer {
    stop: Arc<AtomicBool>,
    addr: SocketAddr,
    feed: Arc<Feed>,
    subscriptions: [u64; 2],
    threads: Vec<JoinHandle<()>>,
}

type Peers = Arc<Mutex<Vec<(SocketAddr, Instant)>>>;

fn remember(peers: &Peers, peer: SocketAddr) {
    let mut peers = peers.lock().unwrap_or_else(|e| e.into_inner());
    peers.retain(|(p, seen)| *p != peer && seen.elapsed() < PEER_LIFETIME);
    peers.push((peer, Instant::now()));
    if peers.len() > MAX_PEERS {
        peers.remove(0);
    }
}

fn targets(config: Option<SocketAddr>, peers: &Peers) -> Vec<SocketAddr> {
    match config {
        Some(addr) => vec![addr],
        None => peers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|(_, seen)| seen.elapsed() < PEER_LIFETIME)
            .map(|(p, _)| *p)
            .collect(),
    }
}

impl OscServer {
    pub fn start(config: OscConfig, api: Arc<Api>) -> io::Result<OscServer> {
        let socket = UdpSocket::bind(config.listen)?;
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        let addr = socket.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let peers: Peers = Arc::default();
        let (tx, rx) = sync_channel::<(Arc<Notice>, Whose)>(256);
        let feed = api.roster().feed().clone();
        let subscriptions = [Whose::Shown, Whose::All].map(|whose| {
            let tx = tx.clone();
            let sink = move |notice: &Arc<Notice>| {
                !matches!(
                    tx.try_send((notice.clone(), whose)),
                    Err(std::sync::mpsc::TrySendError::Disconnected(_))
                )
            };
            feed.subscribe(Filter { whose, ..Filter::all() }, Box::new(sink))
        });
        drop(tx);

        let sender = socket.try_clone()?;
        let (flag, known) = (stop.clone(), peers.clone());
        let roster = api.roster().clone();
        let feedback_thread = thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match rx.recv_timeout(Duration::from_millis(500)) {
                    Ok((notice, whose)) => {
                        let to = targets(config.feedback, &known);
                        let one_of_many = whose == Whose::All;
                        if to.is_empty() || (one_of_many && roster.entries().len() < 2) {
                            continue;
                        }
                        for message in feedback(&notice.event) {
                            let message = if one_of_many { named(&notice.console, message) } else { message };
                            let bytes = encode(&message);
                            for target in &to {
                                let _ = sender.send_to(&bytes, target);
                            }
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        let (flag, known) = (stop.clone(), peers);
        let fixed = config.feedback.is_some();
        let receive_thread = thread::spawn(move || {
            let mut buffer = vec![0u8; MAX_PACKET];
            while !flag.load(Ordering::Relaxed) {
                let Ok((n, from)) = socket.recv_from(&mut buffer) else { continue };
                let Ok(messages) = parse_packet(&buffer[..n]) else { continue };
                if !fixed {
                    remember(&known, from);
                }
                for message in messages {
                    let (console, message) = split_console(message);
                    let reply = match to_request(&message) {
                        Ok(Some(Request::Command(command))) => {
                            let done = api.execute_on(console.as_deref(), command, None, Access::Network);
                            done.err().map(|e| e.message)
                        }
                        Ok(Some(Request::Sync)) => {
                            match api.roster().target(&Command::State, console.as_deref()) {
                                Ok(entry) => {
                                    let snap = entry.hub.snapshot();
                                    let state = read::state(snap.link, &snap.detail, &snap.state);
                                    for m in state_messages(&state) {
                                        let m = match &console {
                                            Some(name) => named(name, m),
                                            None => m,
                                        };
                                        let _ = socket.send_to(&encode(&m), from);
                                    }
                                    None
                                }
                                Err(e) => Some(e.message),
                            }
                        }
                        Ok(None) => None,
                        Err(why) => Some(why),
                    };
                    if let Some(why) = reply {
                        let error = Message::new("/openstentor/error", vec![Arg::Text(why)]);
                        let _ = socket.send_to(&encode(&error), from);
                    }
                }
            }
        });
        Ok(OscServer { stop, addr, feed, subscriptions, threads: vec![feedback_thread, receive_thread] })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn stop(self) {
        self.stop.store(true, Ordering::Relaxed);
        self.subscriptions.iter().for_each(|id| self.feed.unsubscribe(*id));
        for t in self.threads {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(address: &str, args: Vec<Arg>) -> Message {
        Message::new(address, args)
    }

    #[test]
    fn messages_round_trip() {
        let m = msg(
            "/openstentor/channel/3/level",
            vec![Arg::Float(0.5), Arg::Int(-2), Arg::Text("ab".into()), Arg::Bool(true), Arg::Nil],
        );
        let bytes = encode(&m);
        assert_eq!(bytes.len() % 4, 0);
        assert_eq!(
            parse_packet(&bytes),
            Ok(vec![Message {
                args: vec![Arg::Float(0.5), Arg::Int(-2), Arg::Text("ab".into()), Arg::Bool(true), Arg::Nil],
                ..m
            }])
        );
    }

    #[test]
    fn bundles_are_flattened() {
        let a = encode(&msg("/a", vec![Arg::Int(1)]));
        let b = encode(&msg("/b", vec![]));
        let mut bundle = b"#bundle\0".to_vec();
        bundle.extend([0u8; 8]);
        for part in [&a, &b] {
            bundle.extend((part.len() as i32).to_be_bytes());
            bundle.extend(part.iter());
        }
        let got = parse_packet(&bundle).expect("bundle");
        assert_eq!(got.iter().map(|m| m.address.as_str()).collect::<Vec<_>>(), ["/a", "/b"]);
    }

    #[test]
    fn malformed_packets_are_errors_not_panics() {
        assert!(parse_packet(b"").is_err());
        assert!(parse_packet(b"nonsense").is_err());
        assert!(parse_packet(b"/a\0\0,i\0\0\0\0").is_err());
        assert!(parse_packet(b"/a\0\0,x\0\0").is_err());
        let mut bundle = b"#bundle\0".to_vec();
        bundle.extend([0u8; 8]);
        bundle.extend(1000i32.to_be_bytes());
        assert!(parse_packet(&bundle).is_err());
        let mut nested = b"#bundle\0".to_vec();
        nested.extend([0u8; 8]);
        for _ in 0..10 {
            let mut outer = b"#bundle\0".to_vec();
            outer.extend([0u8; 8]);
            outer.extend((nested.len() as i32).to_be_bytes());
            outer.extend(&nested);
            nested = outer;
        }
        assert!(parse_packet(&nested).is_err());
    }

    #[test]
    fn addresses_become_commands() {
        let req = |a: &str, args: Vec<Arg>| to_request(&msg(a, args));
        assert_eq!(
            req("/openstentor/channel/3/mute", vec![Arg::Int(1)]),
            Ok(Some(Request::Command(Command::ChannelMute { channel: ChannelRef::Number(3), muted: true })))
        );
        assert_eq!(
            req("/openstentor/channel/V1/level", vec![Arg::Float(0.25)]),
            Ok(Some(Request::Command(Command::ChannelLevel {
                channel: ChannelRef::Name("V1".into()),
                level: 0.25
            })))
        );
        assert_eq!(
            req("/openstentor/pad/2/5", vec![]),
            Ok(Some(Request::Command(Command::PadPress { bank: 2, pad: 5 })))
        );
        assert_eq!(req("/openstentor/pad/2/5", vec![Arg::Int(0)]), Ok(None));
        assert_eq!(req("/openstentor/sync", vec![]), Ok(Some(Request::Sync)));
        assert!(req("/openstentor/channel/3/mute", vec![]).is_err());
        assert!(req("/openstentor/unknown", vec![]).is_err());
        assert!(req("/other/thing", vec![]).is_err());
        assert!(req("/openstentor/pad/x/1", vec![]).is_err());
        assert!(req("/openstentor/bank", vec![Arg::Float(2.5)]).is_err());
    }

    #[test]
    fn events_give_feedback() {
        let got = feedback(&Event::Bank { bank: 3 });
        assert_eq!(got, vec![msg("/openstentor/bank", vec![Arg::Int(3)])]);
        let got = feedback(&Event::Pad { bank: 1, pad: 2, name: String::new(), active: true });
        assert_eq!(got[0].address, "/openstentor/pad/1/2/active");
    }

    #[test]
    fn an_address_can_name_its_console() {
        let (console, message) = split_console(msg("/openstentor/console/studio-b/channel/3/mute", vec![]));
        assert_eq!(
            (console.as_deref(), message.address.as_str()),
            (Some("studio-b"), "/openstentor/channel/3/mute")
        );
        let (console, message) = split_console(msg("/openstentor/sync", vec![]));
        assert_eq!((console, message.address.as_str()), (None, "/openstentor/sync"));
        let (console, message) = split_console(msg("/openstentor/console/x", vec![]));
        assert_eq!(console.as_deref(), Some("x"));
        assert!(to_request(&message).is_err());
        let back = named("Studio B", msg("/openstentor/bank", vec![Arg::Int(2)]));
        assert_eq!(back.address, "/openstentor/console/studio-b/bank");
    }
}
