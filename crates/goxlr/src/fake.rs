//! A daemon that speaks the protocol from a fixture, for tests and demo mode. It applies the
//! commands to its status with the checks of the real one, and can play the part of a hand on the
//! GoXLR.

use std::collections::HashMap;
use std::io::{self, BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::command::Command;
use crate::patch::{self, PatchOp};
use crate::protocol::{DaemonRequest, DaemonResponse, PATH, PUSH_ID, Request, Response};
use crate::range;
use crate::types::*;
use crate::ws::{self, Message, Messages};

/// The status of one GoXLR, with effects and sampler.
pub const FULL_FIXTURE: &str = include_str!("../fixtures/full.json");
/// The status of one GoXLR Mini.
pub const MINI_FIXTURE: &str = include_str!("../fixtures/mini.json");

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

/// The mixers the fake daemon pretends to have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    /// A GoXLR, serial `S000000000001`.
    Full,
    /// A GoXLR Mini, serial `S000000000002`.
    Mini,
    Both,
}

impl Fixture {
    pub fn status(self) -> io::Result<Value> {
        let read = |text| serde_json::from_str::<Value>(text).map_err(io::Error::from);
        match self {
            Fixture::Full => read(FULL_FIXTURE),
            Fixture::Mini => read(MINI_FIXTURE),
            Fixture::Both => {
                let (mut both, mini) = (read(FULL_FIXTURE)?, read(MINI_FIXTURE)?);
                let added = mini.get("mixers").and_then(Value::as_object).cloned().unwrap_or_default();
                if let Some(mixers) = both.get_mut("mixers").and_then(Value::as_object_mut) {
                    mixers.extend(added);
                }
                Ok(both)
            }
        }
    }
}

type Stream = Arc<Mutex<TcpStream>>;

/// Volumes to give back on unmute, by serial number and channel.
type Muted = HashMap<(String, ChannelName), u8>;

struct State {
    document: Value,
    clients: Vec<Stream>,
    muted: Muted,
    mic_level: f64,
}

struct Shared {
    state: Mutex<State>,
    stopping: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

fn send(stream: &Stream, opcode: u8, payload: &[u8]) -> io::Result<()> {
    lock(stream).write_all(&ws::encode_frame(true, opcode, payload, None))
}

fn send_response(stream: &Stream, id: u64, data: DaemonResponse) -> io::Result<()> {
    send(stream, ws::TEXT, serde_json::to_string(&Response { id, data })?.as_bytes())
}

impl State {
    fn push(&mut self, ops: Vec<PatchOp>) {
        if !ops.is_empty() {
            self.clients.retain(|c| send_response(c, PUSH_ID, DaemonResponse::Patch(ops.clone())).is_ok());
        }
    }

    /// Changes the status and tells every client; a change that fails changes nothing.
    fn change(
        &mut self,
        work: impl FnOnce(&mut Value, &mut Muted) -> Result<(), String>,
    ) -> Result<(), String> {
        let (mut next, mut muted) = (self.document.clone(), self.muted.clone());
        work(&mut next, &mut muted)?;
        let ops = patch::diff(&self.document, &next);
        self.document = next;
        self.muted = muted;
        self.push(ops);
        Ok(())
    }

    fn answer(&mut self, request: DaemonRequest) -> DaemonResponse {
        let connected =
            |state: &State, serial: &str| state.document.get("mixers").and_then(|m| m.get(serial)).is_some();
        let missing = |serial: &str| DaemonResponse::Error(format!("Device {serial} is not connected"));
        match request {
            DaemonRequest::Ping => DaemonResponse::Ok,
            DaemonRequest::GetStatus => DaemonResponse::Status(self.document.clone()),
            DaemonRequest::GetMicLevel(serial) if connected(self, &serial) => {
                DaemonResponse::MicLevel(self.mic_level)
            }
            DaemonRequest::GetMicLevel(serial) => missing(&serial),
            DaemonRequest::Command(serial, _) if !connected(self, &serial) => missing(&serial),
            DaemonRequest::Command(serial, command) => {
                let done = self.change(|document, muted| Device { document, muted, serial }.run(command));
                done.map_or_else(DaemonResponse::Error, |()| DaemonResponse::Ok)
            }
        }
    }
}

/// A daemon listening on a free port of this computer until it is dropped.
pub struct FakeDaemon {
    address: SocketAddr,
    shared: Arc<Shared>,
    accept: Option<JoinHandle<()>>,
}

impl FakeDaemon {
    pub fn start(fixture: Fixture) -> io::Result<FakeDaemon> {
        FakeDaemon::start_with(fixture.status()?)
    }

    /// Starts from a status of your own.
    pub fn start_with(status: Value) -> io::Result<FakeDaemon> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                document: status,
                clients: Vec::new(),
                muted: HashMap::new(),
                mic_level: -42.0,
            }),
            stopping: AtomicBool::new(false),
        });
        let accept = {
            let shared = shared.clone();
            thread::Builder::new().name("goxlr-fake".into()).spawn(move || {
                for stream in listener.incoming() {
                    if shared.stopping.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let shared = shared.clone();
                    thread::spawn(move || serve(stream, &shared));
                }
            })?
        };
        Ok(FakeDaemon { address, shared, accept: Some(accept) })
    }

    /// The address to give to [`crate::Client::connect`].
    pub fn address(&self) -> String {
        self.address.to_string()
    }

    pub fn status(&self) -> Value {
        lock(&self.shared.state).document.clone()
    }

    pub fn set_mic_level(&self, level: f64) {
        lock(&self.shared.state).mic_level = level;
    }

    /// Moves a fader by hand: the channel it holds takes this volume.
    pub fn move_fader(&self, serial: &str, fader: FaderName, volume: u8) -> Result<(), String> {
        self.hand(serial, |device| {
            let channel = device.fader_channel(fader)?;
            device.set_volume(channel, volume)
        })
    }

    /// Presses and releases the mute button under a fader.
    pub fn press_mute(&self, serial: &str, fader: FaderName) -> Result<(), String> {
        let button = match fader {
            FaderName::A => Button::Fader1Mute,
            FaderName::B => Button::Fader2Mute,
            FaderName::C => Button::Fader3Mute,
            FaderName::D => Button::Fader4Mute,
            FaderName::Unknown => return Err("no such fader".into()),
        };
        self.hand(serial, |device| device.hold(button, true))?;
        self.hand(serial, |device| {
            let state: MuteState = device.read(&format!("/fader_status/{}/mute_state", fader.as_str()))?;
            let function: MuteFunction =
                device.read(&format!("/fader_status/{}/mute_type", fader.as_str()))?;
            let next = match state {
                MuteState::Unmuted if function == MuteFunction::All => MuteState::MutedToAll,
                MuteState::Unmuted => MuteState::MutedToX,
                _ => MuteState::Unmuted,
            };
            device.mute(fader, next)
        })?;
        self.hand(serial, |device| device.hold(button, false))
    }

    /// Presses a pad of the sampler in the active bank: it starts, or stops when it plays.
    pub fn press_sampler(&self, serial: &str, pad: SampleButtons) -> Result<(), String> {
        let button = match pad {
            SampleButtons::TopLeft => Button::SamplerTopLeft,
            SampleButtons::TopRight => Button::SamplerTopRight,
            SampleButtons::BottomLeft => Button::SamplerBottomLeft,
            SampleButtons::BottomRight => Button::SamplerBottomRight,
            SampleButtons::Unknown => return Err("no such button".into()),
        };
        self.hand(serial, |device| device.hold(button, true))?;
        let played = self.hand(serial, |device| {
            let bank: SampleBank = device.read("/sampler/active_bank")?;
            let playing: bool =
                device.read(&format!("/sampler/banks/{}/{}/is_playing", bank.as_str(), pad.as_str()))?;
            device.play(bank, pad, !playing)
        });
        self.hand(serial, |device| device.hold(button, false))?;
        played
    }

    /// Sends a patch as it is, without touching the status, to test how a client recovers.
    #[doc(hidden)]
    pub fn push_raw(&self, ops: Vec<PatchOp>) {
        lock(&self.shared.state).push(ops);
    }

    /// Drops every connection, as a daemon that stops does.
    pub fn disconnect(&self) {
        for client in lock(&self.shared.state).clients.drain(..) {
            let _ = lock(&client).shutdown(Shutdown::Both);
        }
    }

    fn hand(
        &self,
        serial: &str,
        work: impl FnOnce(&mut Device<'_>) -> Result<(), String>,
    ) -> Result<(), String> {
        let serial = serial.to_string();
        lock(&self.shared.state).change(|document, muted| work(&mut Device { document, muted, serial }))
    }
}

impl Drop for FakeDaemon {
    fn drop(&mut self) {
        self.shared.stopping.store(true, Ordering::SeqCst);
        self.disconnect();
        let woken = TcpStream::connect(self.address).is_ok();
        if let Some(accept) = self.accept.take()
            && woken
        {
            let _ = accept.join();
        }
    }
}

fn serve(stream: TcpStream, shared: &Shared) {
    let _ = serve_connection(stream, shared);
}

fn serve_connection(stream: TcpStream, shared: &Shared) -> io::Result<()> {
    stream.set_write_timeout(Some(HANDSHAKE_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let head = ws::read_head(&mut reader, Instant::now() + HANDSHAKE_TIMEOUT)?;
    let mut raw = stream.try_clone()?;
    let target = head.split(' ').nth(1).unwrap_or_default();
    let key = ws::header(&head, "sec-websocket-key").filter(|_| target == PATH);
    let Some(key) = key else {
        return raw.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    };
    let accept = ws::accept_key(key);
    raw.write_all(
        format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n")
            .as_bytes(),
    )?;
    stream.set_read_timeout(None)?;
    let client: Stream = Arc::new(Mutex::new(stream));
    lock(&shared.state).clients.push(client.clone());
    let mut messages = Messages::default();
    loop {
        match messages.next(&mut reader, true)? {
            Message::Ping(payload) => send(&client, ws::PONG, &payload)?,
            Message::Close => return send(&client, ws::CLOSE, &1000u16.to_be_bytes()),
            Message::Text(text) => {
                // Answered under the lock, so that no patch overtakes a status.
                let mut state = lock(&shared.state);
                let (id, data) = match serde_json::from_str::<Request>(&text) {
                    Ok(request) => (request.id, state.answer(request.data)),
                    Err(e) => (0, DaemonResponse::Error(e.to_string())),
                };
                send_response(&client, id, data)?;
            }
        }
    }
}

fn within<T: PartialOrd + std::fmt::Display>(
    value: T,
    range: std::ops::RangeInclusive<T>,
    what: &str,
) -> Result<T, String> {
    if range.contains(&value) {
        Ok(value)
    } else {
        Err(format!("{what} should be between {} and {}", range.start(), range.end()))
    }
}

/// One mixer of the status being changed.
struct Device<'a> {
    document: &'a mut Value,
    muted: &'a mut Muted,
    serial: String,
}

impl Device<'_> {
    fn mixer(&mut self) -> Result<&mut Value, String> {
        let serial = &self.serial;
        self.document
            .get_mut("mixers")
            .and_then(|m| m.get_mut(serial))
            .ok_or_else(|| format!("Device {serial} is not connected"))
    }

    fn at(&mut self, path: &str) -> Result<&mut Value, String> {
        self.mixer()?.pointer_mut(path).ok_or_else(|| format!("Not available on this device: {path}"))
    }

    fn set(&mut self, path: &str, value: impl serde::Serialize) -> Result<(), String> {
        let value = serde_json::to_value(value).map_err(|e| e.to_string())?;
        *self.at(path)? = value;
        Ok(())
    }

    fn read<T: serde::de::DeserializeOwned>(&mut self, path: &str) -> Result<T, String> {
        serde_json::from_value(self.at(path)?.clone()).map_err(|e| e.to_string())
    }

    fn is_mini(&mut self) -> Result<bool, String> {
        Ok(self.read::<DeviceType>("/hardware/device_type")? == DeviceType::Mini)
    }

    /// Changes an effect; a Mini has none to show and accepts the command all the same.
    fn effect(&mut self, path: &str, value: impl serde::Serialize) -> Result<(), String> {
        if self.is_mini()? { Ok(()) } else { self.set(&format!("/effects{path}"), value) }
    }

    fn hold(&mut self, button: Button, down: bool) -> Result<(), String> {
        self.set(&format!("/button_down/{}", button.as_str()), down)
    }

    fn fader_channel(&mut self, fader: FaderName) -> Result<ChannelName, String> {
        self.read(&format!("/fader_status/{}/channel", fader.as_str()))
    }

    /// The submix of a channel, when submixes are on and the channel has one.
    fn submix(&mut self, channel: ChannelName) -> Result<Option<String>, String> {
        let path = format!("/levels/submix/inputs/{}", channel.as_str());
        Ok(self.mixer()?.pointer(&path).is_some().then_some(path))
    }

    fn set_volume(&mut self, channel: ChannelName, volume: u8) -> Result<(), String> {
        self.set(&format!("/levels/volumes/{}", channel.as_str()), volume)?;
        if let Some(submix) = self.submix(channel)?
            && self.read::<bool>(&format!("{submix}/linked"))?
        {
            let ratio: f64 = self.read(&format!("{submix}/ratio"))?;
            self.set(&format!("{submix}/volume"), (f64::from(volume) * ratio) as u8)?;
        }
        Ok(())
    }

    fn set_submix_volume(&mut self, channel: ChannelName, volume: u8) -> Result<(), String> {
        let Some(submix) = self.submix(channel)? else { return Ok(()) };
        if self.read::<bool>(&format!("{submix}/linked"))? {
            let ratio: f64 = self.read(&format!("{submix}/ratio"))?;
            self.set(&format!("/levels/volumes/{}", channel.as_str()), (f64::from(volume) / ratio) as u8)?;
        }
        self.set(&format!("{submix}/volume"), volume)
    }

    fn link_submix(&mut self, channel: ChannelName, linked: bool) -> Result<(), String> {
        let Some(submix) = self.submix(channel)? else { return Ok(()) };
        if linked {
            let main: u8 = self.read(&format!("/levels/volumes/{}", channel.as_str()))?;
            let other: u8 = self.read(&format!("{submix}/volume"))?;
            self.set(&format!("{submix}/ratio"), f64::from(other.max(1)) / f64::from(main.max(1)))?;
        }
        self.set(&format!("{submix}/linked"), linked)
    }

    fn enable_submixes(&mut self, enabled: bool) -> Result<(), String> {
        if !self.read::<bool>("/levels/submix_supported")? {
            return Ok(());
        }
        let on = !self.at("/levels/submix")?.is_null();
        if enabled == on {
            return Ok(());
        }
        if !enabled {
            self.set("/levels/output_monitor", OutputDevice::Headphones)?;
            return self.set("/levels/submix", Value::Null);
        }
        let mut inputs = serde_json::Map::new();
        for channel in ChannelName::ALL.iter().take(InputDevice::ALL.len()) {
            let volume: u8 = self.read(&format!("/levels/volumes/{}", channel.as_str()))?;
            let submix = json!({ "volume": volume, "linked": true, "ratio": 1.0 });
            inputs.insert(channel.as_str().to_string(), submix);
        }
        let outputs: serde_json::Map<String, Value> =
            OutputDevice::ALL.iter().map(|o| (o.as_str().to_string(), json!("A"))).collect();
        self.set("/levels/submix", json!({ "inputs": inputs, "outputs": outputs }))
    }

    fn mute(&mut self, fader: FaderName, next: MuteState) -> Result<(), String> {
        let base = format!("/fader_status/{}", fader.as_str());
        let state: MuteState = self.read(&format!("{base}/mute_state"))?;
        let function: MuteFunction = self.read(&format!("{base}/mute_type"))?;
        let channel = self.fader_channel(fader)?;
        let next = match next {
            MuteState::MutedToX if state == MuteState::MutedToAll => {
                return Err("Unable to Transition from MutedToAll to MutedToX".into());
            }
            MuteState::MutedToX if function == MuteFunction::All => MuteState::MutedToAll,
            other => other,
        };
        if next == state {
            return Ok(());
        }
        self.set(&format!("{base}/mute_state"), next)?;
        // A Mini leaves the volume where it is, and so do locked faders.
        if self.is_mini()? || self.read::<bool>("/settings/lock_faders")? {
            return Ok(());
        }
        let key = (self.serial.clone(), channel);
        if next == MuteState::MutedToAll {
            let volume = self.read(&format!("/levels/volumes/{}", channel.as_str()))?;
            self.muted.insert(key, volume);
            self.set_volume(channel, 0)?;
        } else if state == MuteState::MutedToAll
            && let Some(volume) = self.muted.remove(&key)
        {
            self.set_volume(channel, volume)?;
        }
        Ok(())
    }

    fn set_fader(&mut self, fader: FaderName, channel: ChannelName) -> Result<(), String> {
        let previous = self.fader_channel(fader)?;
        if previous == channel {
            return Ok(());
        }
        let mut other = None;
        for candidate in FaderName::ALL.iter().copied().filter(|f| *f != fader) {
            if self.fader_channel(candidate)? == channel {
                other = Some(candidate);
            }
        }
        let Some(other) = other else {
            self.mute(fader, MuteState::Unmuted)?;
            return self.set(&format!("/fader_status/{}/channel", fader.as_str()), channel);
        };
        // The channels trade places with their mute settings; the screens follow.
        let (a, b) =
            (format!("/fader_status/{}", fader.as_str()), format!("/fader_status/{}", other.as_str()));
        let (first, second) = (self.at(&a)?.clone(), self.at(&b)?.clone());
        *self.at(&a)? = second;
        *self.at(&b)? = first;
        Ok(())
    }

    fn set_cough(&mut self, state: MuteState) -> Result<(), String> {
        self.set("/cough_button/state", state)
    }

    fn pad(bank: SampleBank, button: SampleButtons) -> String {
        format!("/sampler/banks/{}/{}", bank.as_str(), button.as_str())
    }

    fn play(&mut self, bank: SampleBank, button: SampleButtons, playing: bool) -> Result<(), String> {
        let pad = Device::pad(bank, button);
        let empty = self.mixer()?.pointer(&format!("{pad}/samples/0")).is_none();
        if playing && empty {
            return Err("Unable to Find Track to play!".into());
        }
        if empty {
            return Ok(());
        }
        self.set(&format!("{pad}/is_playing"), playing)
    }

    fn files(&mut self, list: &str) -> Result<&mut Vec<Value>, String> {
        self.document
            .get_mut("files")
            .and_then(|f| f.get_mut(list))
            .and_then(Value::as_array_mut)
            .ok_or_else(|| format!("no list of {list}"))
    }

    fn load(&mut self, list: &str, field: &str, name: &str) -> Result<(), String> {
        if !self.files(list)?.iter().any(|f| f == name) {
            return Err(format!("Profile {name} does not exist"));
        }
        self.set(field, name)
    }

    fn save_as(&mut self, list: &str, field: &str, name: &str) -> Result<(), String> {
        if name.trim().is_empty() || name.contains(['/', '\\']) {
            return Err("Invalid profile name".into());
        }
        let files = self.files(list)?;
        if files.iter().any(|f| f == name) {
            return Err("File already exists.".into());
        }
        files.push(name.into());
        self.set(field, name)
    }

    fn eq_frequency(&mut self, band: EqFrequencies, value: f32) -> Result<(), String> {
        let (range, step) = range::eq_frequency(band);
        within(value, range, "Frequency")?;
        if value % step != 0.0 {
            return Err(format!("Frequency must be a multiple of {step}"));
        }
        let all = EqFrequencies::ALL;
        let at = all.iter().position(|b| *b == band).ok_or("no such band")?;
        let path = |b: &EqFrequencies| format!("/mic_status/equaliser/frequency/{}", b.as_str());
        if let Some(below) = at.checked_sub(1).and_then(|i| all.get(i))
            && value < self.read::<f32>(&path(below))?
        {
            return Err("Frequency should be above the one of the band below".into());
        }
        if let Some(above) = all.get(at + 1)
            && value > self.read::<f32>(&path(above))?
        {
            return Err("Frequency should be below the one of the band above".into());
        }
        self.set(&path(&band), value)
    }

    fn mini_eq_frequency(&mut self, band: MiniEqFrequencies, value: f32) -> Result<(), String> {
        use MiniEqFrequencies as F;
        within(value, range::mini_eq_frequency(band), "Frequency")?;
        let path = |b: F| format!("/mic_status/equaliser_mini/frequency/{}", b.as_str());
        // The neighbours the daemon compares with, including its two irregular ones.
        let (below, above) = match band {
            F::Equalizer90Hz => (None, Some(F::Equalizer1KHz)),
            F::Equalizer250Hz => (Some(F::Equalizer90Hz), Some(F::Equalizer500Hz)),
            F::Equalizer500Hz => (Some(F::Equalizer250Hz), Some(F::Equalizer1KHz)),
            F::Equalizer1KHz => (Some(F::Equalizer500Hz), Some(F::Equalizer3KHz)),
            F::Equalizer3KHz => (Some(F::Equalizer1KHz), Some(F::Equalizer8KHz)),
            _ => (Some(F::Equalizer250Hz), None),
        };
        if let Some(below) = below
            && value < self.read::<f32>(&path(below))?
        {
            return Err("Frequency should be above the one of the band below".into());
        }
        if let Some(above) = above
            && value > self.read::<f32>(&path(above))?
        {
            return Err("Frequency should be below the one of the band above".into());
        }
        self.set(&path(band), value)
    }

    fn run(mut self, command: Command) -> Result<(), String> {
        use Command as C;
        serde_json::to_value(&command).map_err(|e| e.to_string())?;
        match command {
            C::SetFader(fader, channel) => self.set_fader(fader, channel),
            C::SetFaderMuteFunction(fader, function) => {
                self.set(&format!("/fader_status/{}/mute_type", fader.as_str()), function)
            }
            C::SetVolume(channel, volume) => self.set_volume(channel, volume),
            C::SetMicrophoneType(kind) => self.set("/mic_status/mic_type", kind),
            C::SetMicrophoneGain(kind, gain) => {
                within(gain, range::MIC_GAIN, "Gain")?;
                self.set("/mic_status/mic_type", kind)?;
                self.set(&format!("/mic_status/mic_gains/{}", kind.as_str()), gain)
            }
            C::SetRouter(input, output, enabled) => {
                if input == InputDevice::Chat && output == OutputDevice::ChatMic {
                    return Err("Invalid Route: Chat -> Chat Mic".into());
                }
                self.set(&format!("/router/{}/{}", input.as_str(), output.as_str()), enabled)
            }
            C::SetCoughMuteFunction(function) => {
                self.set_cough(MuteState::Unmuted)?;
                self.set("/cough_button/mute_type", function)
            }
            C::SetCoughIsHold(hold) => {
                self.set_cough(MuteState::Unmuted)?;
                self.set("/cough_button/is_toggle", !hold)
            }
            C::SetSwearButtonVolume(level) => {
                self.set("/levels/bleep", within(level, range::BLEEP_LEVEL, "Bleep level")?)
            }
            C::SetEqMiniGain(band, gain) => {
                within(gain, range::EQ_GAIN, "EQ Gain")?;
                self.set(&format!("/mic_status/equaliser_mini/gain/{}", band.as_str()), gain)
            }
            C::SetEqMiniFreq(band, value) => self.mini_eq_frequency(band, value),
            C::SetEqGain(band, gain) => {
                within(gain, range::EQ_GAIN, "EQ Gain")?;
                self.set(&format!("/mic_status/equaliser/gain/{}", band.as_str()), gain)
            }
            C::SetEqFreq(band, value) => self.eq_frequency(band, value),
            C::SetGateThreshold(v) => self
                .set("/mic_status/noise_gate/threshold", within(v, range::GATE_THRESHOLD, "Gate Threshold")?),
            C::SetGateAttenuation(v) => self.set(
                "/mic_status/noise_gate/attenuation",
                within(v, range::GATE_ATTENUATION, "Gate Attenuation")?,
            ),
            C::SetGateAttack(v) => self.set("/mic_status/noise_gate/attack", v),
            C::SetGateRelease(v) => self.set("/mic_status/noise_gate/release", v),
            C::SetGateActive(v) => self.set("/mic_status/noise_gate/enabled", v),
            C::SetCompressorThreshold(v) => self.set(
                "/mic_status/compressor/threshold",
                within(v, range::COMPRESSOR_THRESHOLD, "Compressor Threshold")?,
            ),
            C::SetCompressorRatio(v) => self.set("/mic_status/compressor/ratio", v),
            C::SetCompressorAttack(v) => self.set("/mic_status/compressor/attack", v),
            C::SetCompressorReleaseTime(v) => self.set("/mic_status/compressor/release", v),
            C::SetCompressorMakeupGain(v) => self.set(
                "/mic_status/compressor/makeup_gain",
                within(v, range::COMPRESSOR_MAKEUP_GAIN, "Makeup Gain")?,
            ),
            C::SetDeeser(v) => self.set("/levels/deess", within(v, range::DEESSER, "De-Ess")?),
            C::SetReverbAmount(v) => {
                let v = within(v, range::REVERB_AMOUNT, "Reverb amount")?;
                self.effect("/current/reverb/amount", v)
            }
            C::SetEchoAmount(v) => {
                let v = within(v, range::ECHO_AMOUNT, "Echo amount")?;
                self.effect("/current/echo/amount", v)
            }
            C::SetPitchAmount(v) => {
                let (style, hard_tune) = if self.is_mini()? {
                    (PitchStyle::Narrow, false)
                } else {
                    (
                        self.read("/effects/current/pitch/style")?,
                        self.read("/effects/current/hard_tune/is_enabled")?,
                    )
                };
                let v = within(v, range::pitch_amount(style, hard_tune), "Pitch")?;
                self.effect("/current/pitch/amount", v)
            }
            C::SetGenderAmount(v) => {
                let style = if self.is_mini()? {
                    GenderStyle::Wide
                } else {
                    self.read("/effects/current/gender/style")?
                };
                let v = within(v, range::gender_amount(style), "Gender")?;
                self.effect("/current/gender/amount", v)
            }
            C::SetActiveEffectPreset(preset) => self.effect("/active_preset", preset),
            C::SetFXEnabled(on) => self.effect("/is_enabled", on),
            C::SetMegaphoneEnabled(on) => self.effect("/current/megaphone/is_enabled", on),
            C::SetRobotEnabled(on) => self.effect("/current/robot/is_enabled", on),
            C::SetHardTuneEnabled(on) => self.effect("/current/hard_tune/is_enabled", on),
            C::SetActiveSamplerBank(bank) => {
                if self.is_mini()? {
                    Ok(())
                } else {
                    self.set("/sampler/active_bank", bank)
                }
            }
            C::PlayNextSample(bank, button) => self.play(bank, button, true),
            C::StopSamplePlayback(bank, button) => self.play(bank, button, false),
            C::SetFaderMuteState(fader, state) => self.mute(fader, state),
            C::SetCoughMuteState(state) => {
                if !self.read::<bool>("/cough_button/is_toggle")? {
                    return Err("Cannot Set state when Mute button is in 'Hold' Mode".into());
                }
                self.set_cough(state)
            }
            C::SetSubMixEnabled(enabled) => self.enable_submixes(enabled),
            C::SetSubMixVolume(channel, volume) => self.set_submix_volume(channel, volume),
            C::SetSubMixLinked(channel, linked) => self.link_submix(channel, linked),
            C::SetSubMixOutputMix(output, mix) => {
                if self.at("/levels/submix")?.is_null() {
                    return Ok(());
                }
                self.set(&format!("/levels/submix/outputs/{}", output.as_str()), mix)
            }
            C::SetMonitorMix(output) => self.set("/levels/output_monitor", output),
            C::SetScribbleText(fader, text) => {
                if self.is_mini()? {
                    return Ok(());
                }
                self.set(&format!("/fader_status/{}/scribble/bottom_text", fader.as_str()), text)
            }
            C::LoadProfile(name, _) => self.load("profiles", "/profile_name", &name),
            C::LoadMicProfile(name, _) => self.load("mic_profiles", "/mic_profile_name", &name),
            C::SaveProfile() | C::SaveMicProfile() => Ok(()),
            C::SaveProfileAs(name) => self.save_as("profiles", "/profile_name", &name),
            C::SaveMicProfileAs(name) => self.save_as("mic_profiles", "/mic_profile_name", &name),
            C::SetLockFaders(v) => self.set("/settings/lock_faders", v),
            C::SetMuteHoldDuration(v) => self.set("/settings/mute_hold_duration", v),
            C::SetVCMuteAlsoMuteCM(v) => self.set("/settings/vc_mute_also_mute_cm", v),
            C::SetMonitorWithFx(v) => self.set("/settings/enable_monitor_with_fx", v),
        }
    }
}
