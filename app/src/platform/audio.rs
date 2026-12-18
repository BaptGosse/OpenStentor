//! Levels of the console's USB audio and previews on Windows (WASAPI) and macOS (Core Audio),
//! through `cpal`.
//!
//! The sound devices of the consoles are found by their name, since neither system gives the USB
//! product id with a sound device; which console each one belongs to is for its place to say. When the
//! multitrack device is offered, its channels follow the layout of `meters::tracks_for`; with the stereo
//! device alone only the main mix is measured.
//!
//! The same devices carry the sound the network outputs, radio streaming and software mixes share
//! ([`captures`], [`console_hub`]) and the sound of the intercom ([`open_player`]). Their streams
//! live on a thread of their own, since a stream cannot always move between threads.

use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, Sample, SampleFormat, SizedSample, Stream, SupportedStreamConfig};
use openstentor_computer::PlaybackChannel;
use openstentor_device::place::{Owner, Thing};
use openstentor_device::{audio, platform};
use openstentor_i18n::tr;

use crate::capture_hub::{Fanout, Hub, Opener};
use crate::lan::playback::{Player, fill_frames, output_for, queue_samples};
use crate::meters::{Ballistics, Capture, CaptureKind, Live, fader_counts, kind_from_name, tracks_for};
use crate::worker::{MeterFrame, meter_frame_for};

pub const METERS: bool = true;

const CONSOLE_RATE: u32 = 48_000;
/// Blocks of sound prepared ahead of the sound card.
const QUEUE: usize = 32;
const BLOCK: usize = 2048;
const DRAIN: Duration = Duration::from_millis(300);

fn failed(e: &dyn std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

/// The format of `device` with the most channels, at the rate of the console when possible.
fn widest(device: &Device) -> Option<SupportedStreamConfig> {
    let usual = device.default_input_config().ok();
    let wide = device
        .supported_input_configs()
        .ok()?
        .filter(|c| c.min_sample_rate() <= CONSOLE_RATE && c.max_sample_rate() >= CONSOLE_RATE)
        .max_by_key(|c| c.channels())
        .map(|c| c.with_sample_rate(CONSOLE_RATE));
    match (usual, wide) {
        (Some(u), Some(w)) if w.channels() > u.channels() => Some(w),
        (Some(u), _) => Some(u),
        (None, w) => w,
    }
}

/// The widest input of the console `owner`. `None` when nothing tells which of several is its own.
fn console_input(owner: &Owner) -> Option<(Device, SupportedStreamConfig)> {
    let found: Vec<Device> = cpal::default_host()
        .input_devices()
        .ok()?
        .filter(|d| {
            d.description().is_ok_and(|text| kind_from_name(text.name()) == Some(CaptureKind::Multitrack))
        })
        .collect();
    let thing = |d: &Device| match d.id() {
        Ok(id) => platform::sound_thing(id.id(), owner.console()),
        Err(_) => Thing::default(),
    };
    let things: Vec<Thing> = found.iter().map(thing).collect();
    let own = owner.own(&things).ok()?;
    found
        .into_iter()
        .enumerate()
        .filter(|(i, _)| own.contains(i))
        .filter_map(|(_, d)| widest(&d).map(|config| (d, config)))
        .max_by_key(|(_, config)| config.channels())
}

fn capture<T>(device: &Device, config: &SupportedStreamConfig, live: Arc<Mutex<Live>>) -> io::Result<Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let ended = live.clone();
    let mut samples = Vec::new();
    device
        .build_input_stream(
            config.config(),
            move |data: &[T], _: &_| {
                samples.clear();
                samples.extend(data.iter().map(|s| f32::from_sample(*s)));
                live.lock().unwrap_or_else(PoisonError::into_inner).feed(&samples);
            },
            move |_| ended.lock().unwrap_or_else(PoisonError::into_inner).end(),
            None,
        )
        .map_err(|e| failed(&e))
}

fn name_of(device: &Device) -> Option<String> {
    device.description().ok().map(|text| text.name().to_string())
}

/// The sound devices of every console, the multitrack ones first and the widest of them first.
pub fn captures() -> io::Result<Vec<Capture>> {
    let devices = cpal::default_host().input_devices().map_err(|e| failed(&e))?;
    let mut found: Vec<Capture> = devices
        .filter_map(|device| {
            let name = name_of(&device)?;
            let kind = kind_from_name(&name)?;
            let config = widest(&device)?;
            Some(Capture {
                node_name: name.clone(),
                description: name,
                kind,
                product_id: None,
                channels: usize::from(config.channels()),
                positions: Vec::new(),
                rate: config.sample_rate(),
                native_format: None,
                sysfs: None,
            })
        })
        .collect();
    found.sort_by_key(|c| (c.kind != CaptureKind::Multitrack, std::cmp::Reverse(c.channels)));
    Ok(found)
}

/// A stream running on its own thread; dropping it stops the stream and waits for the thread.
struct Running {
    stop: Arc<AtomicBool>,
    join: Option<thread::JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Builds the stream on a new thread, starts it, and answers once it runs or has failed.
fn run_stream(build: impl FnOnce() -> Result<Stream, String> + Send + 'static) -> Result<Running, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let (ready, answer) = mpsc::channel();
    let join = thread::spawn(move || {
        let started = build().and_then(|stream| stream.play().map(|()| stream).map_err(|e| e.to_string()));
        let stream = match started {
            Ok(stream) => {
                let _ = ready.send(Ok(()));
                stream
            }
            Err(e) => {
                let _ = ready.send(Err(e));
                return;
            }
        };
        while !flag.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
        }
        drop(stream);
    });
    match answer.recv() {
        Ok(Ok(())) => Ok(Running { stop, join: Some(join) }),
        Ok(Err(e)) => {
            let _ = join.join();
            Err(tr!("The console's sound cannot be opened: {error}", error = e))
        }
        Err(_) => Err(tr!("The console's sound cannot be opened: {error}", error = "stopped")),
    }
}

fn listen<T>(device: &Device, config: &SupportedStreamConfig, fanout: Arc<Fanout>) -> Result<Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let ended = fanout.clone();
    let mut samples = Vec::new();
    device
        .build_input_stream(
            config.config(),
            move |data: &[T], _: &_| {
                samples.clear();
                samples.extend(data.iter().map(|s| f32::from_sample(*s)));
                fanout.push(&samples);
            },
            move |_| ended.end(),
            None,
        )
        .map_err(|e| e.to_string())
}

struct CpalOpener;

impl Opener for CpalOpener {
    fn open(&self, device: &str, fanout: Arc<Fanout>) -> Result<Box<dyn Send>, String> {
        let wanted = device.to_string();
        let running = run_stream(move || {
            let device = cpal::default_host()
                .input_devices()
                .map_err(|e| e.to_string())?
                .find(|d| name_of(d).as_deref() == Some(wanted.as_str()))
                .ok_or_else(|| tr!("The console's sound is not there"))?;
            let config = widest(&device).ok_or_else(|| tr!("The console's sound is not there"))?;
            match config.sample_format() {
                SampleFormat::F32 => listen::<f32>(&device, &config, fanout),
                SampleFormat::I16 => listen::<i16>(&device, &config, fanout),
                SampleFormat::I24 => listen::<cpal::I24>(&device, &config, fanout),
                SampleFormat::I32 => listen::<i32>(&device, &config, fanout),
                other => {
                    Err(tr!("the sound of the console uses {other}, which is not handled", other = other))
                }
            }
        })?;
        Ok(Box::new(running))
    }
}

/// The streams of the console's sound that are open, to read from with
/// [`Hub::read`](crate::capture_hub::Hub::read).
pub fn console_hub() -> &'static Arc<Hub> {
    static HUB: OnceLock<Arc<Hub>> = OnceLock::new();
    HUB.get_or_init(|| Hub::new(Arc::new(CpalOpener)))
}

/// The output of `device` that takes stereo at 48 kHz, with the fewest channels.
fn console_output(device: &Device) -> Result<SupportedStreamConfig, String> {
    let usual = device.default_output_config().map_err(|e| e.to_string())?;
    device
        .supported_output_configs()
        .ok()
        .and_then(|configs| {
            configs
                .filter(|c| {
                    c.channels() >= 2
                        && c.min_sample_rate() <= CONSOLE_RATE
                        && c.max_sample_rate() >= CONSOLE_RATE
                })
                .min_by_key(|c| c.channels())
                .map(|c| c.with_sample_rate(CONSOLE_RATE))
        })
        .ok_or_else(|| {
            tr!(
                "This output of the console runs at {rate} Hz and the intercom needs 48000 Hz",
                rate = usual.sample_rate()
            )
        })
}

fn out_stream<T>(
    device: &Device,
    config: &SupportedStreamConfig,
    queue: Arc<Mutex<VecDeque<f32>>>,
    over: Arc<AtomicBool>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let ended = over.clone();
    let channels = usize::from(config.channels());
    let mut scratch: Vec<f32> = Vec::new();
    device
        .build_output_stream(
            config.config(),
            move |data: &mut [T], _: &_| {
                scratch.resize(data.len(), 0.0);
                fill_frames(
                    &mut queue.lock().unwrap_or_else(PoisonError::into_inner),
                    &mut scratch,
                    channels,
                );
                for (slot, value) in data.iter_mut().zip(&scratch) {
                    *slot = T::from_sample(*value);
                }
            },
            move |_| ended.store(true, Ordering::Relaxed),
            None,
        )
        .map_err(|e| e.to_string())
}

struct Speaker {
    queue: Arc<Mutex<VecDeque<f32>>>,
    over: Arc<AtomicBool>,
    _running: Running,
}

impl Player for Speaker {
    fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        if self.over.load(Ordering::Relaxed) {
            return Err(io::Error::other("closed"));
        }
        queue_samples(&mut self.queue.lock().unwrap_or_else(PoisonError::into_inner), samples);
        Ok(())
    }
}

/// Plays the intercom into `channel` of the console: the output device whose name carries the name
/// of the channel. When none does, the error lists the outputs of the console.
pub fn open_player(channel: PlaybackChannel) -> Result<Box<dyn Player>, String> {
    let names: Vec<String> = cpal::default_host()
        .output_devices()
        .map_err(|e| e.to_string())?
        .map(|d| name_of(&d).unwrap_or_default())
        .collect();
    let name = names
        .get(output_for(&names, channel)?)
        .cloned()
        .ok_or_else(|| tr!("The console's channel is not there"))?;
    let queue = Arc::new(Mutex::new(VecDeque::new()));
    let over = Arc::new(AtomicBool::new(false));
    let (shared, flag) = (queue.clone(), over.clone());
    let running = run_stream(move || {
        let device = cpal::default_host()
            .output_devices()
            .map_err(|e| e.to_string())?
            .find(|d| name_of(d).as_deref() == Some(name.as_str()))
            .ok_or_else(|| tr!("The console's channel is not there"))?;
        let config = console_output(&device)?;
        match config.sample_format() {
            SampleFormat::F32 => out_stream::<f32>(&device, &config, shared, flag),
            SampleFormat::I16 => out_stream::<i16>(&device, &config, shared, flag),
            SampleFormat::I24 => out_stream::<cpal::I24>(&device, &config, shared, flag),
            SampleFormat::I32 => out_stream::<i32>(&device, &config, shared, flag),
            other => Err(tr!("the sound output uses {other}, which is not handled", other = other)),
        }
    })?;
    Ok(Box::new(Speaker { queue, over, _running: running }))
}

/// Starts measuring the audio levels of the console `owner`; each call of the returned function gives
/// the latest frame. `None` when its audio is not there or the system refuses it, which on macOS is what
/// happens until the user allows the microphone.
pub fn meter_source(owner: &Owner) -> Option<Box<dyn FnMut() -> MeterFrame>> {
    let (device, config) = console_input(owner)?;
    let channels = usize::from(config.channels());
    let live = Arc::new(Mutex::new(Live::new(channels, config.sample_rate(), Ballistics::default())));
    let stream = match config.sample_format() {
        SampleFormat::F32 => capture::<f32>(&device, &config, live.clone()),
        SampleFormat::I16 => capture::<i16>(&device, &config, live.clone()),
        SampleFormat::I24 => capture::<cpal::I24>(&device, &config, live.clone()),
        SampleFormat::I32 => capture::<i32>(&device, &config, live.clone()),
        _ => return None,
    }
    .ok()?;
    stream.play().ok()?;
    let product_id = Some(owner.console().product_id);
    let tracks = tracks_for(CaptureKind::Multitrack, channels, product_id);
    let faders = fader_counts(product_id);
    Some(Box::new(move || {
        let _running = &stream;
        meter_frame_for(
            faders,
            &tracks,
            &live.lock().unwrap_or_else(PoisonError::into_inner).snapshot().levels,
        )
    }))
}

/// Turns frames of a file into frames of the sound card: rate by linear interpolation, channels
/// by copying a mono sound to both sides and leaving the others silent.
struct Adapter {
    step: f64,
    position: f64,
    last: [f32; 2],
    channels: usize,
}

impl Adapter {
    fn new(from: u32, to: u32, channels: usize) -> Adapter {
        Adapter { step: f64::from(from) / f64::from(to.max(1)), position: 0.0, last: [0.0; 2], channels }
    }

    fn push(&mut self, frame: &[f32], out: &mut Vec<f32>) {
        let left = frame.first().copied().unwrap_or(0.0);
        let next = [left, frame.get(1).copied().unwrap_or(left)];
        while self.position < 1.0 {
            let t = self.position as f32;
            for c in 0..self.channels {
                let value = match (c, self.channels) {
                    (0, 1) => (next[0] + next[1]) / 2.0,
                    (0 | 1, _) => self.last[c] + (next[c] - self.last[c]) * t,
                    _ => 0.0,
                };
                out.push(value);
            }
            self.position += self.step;
        }
        self.position -= 1.0;
        self.last = next;
    }
}

fn speaker<T>(
    device: &Device,
    config: &SupportedStreamConfig,
    queue: mpsc::Receiver<Vec<f32>>,
    over: Arc<AtomicBool>,
) -> io::Result<Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let ended = over.clone();
    let mut block = Vec::new().into_iter();
    device
        .build_output_stream(
            config.config(),
            move |data: &mut [T], _: &_| {
                for slot in data {
                    if block.len() == 0 {
                        match queue.try_recv() {
                            Ok(next) => block = next.into_iter(),
                            Err(TryRecvError::Empty) => {}
                            Err(TryRecvError::Disconnected) => over.store(true, Ordering::Relaxed),
                        }
                    }
                    *slot = block.next().map_or(T::EQUILIBRIUM, T::from_sample);
                }
            },
            move |_| ended.store(true, Ordering::Relaxed),
            None,
        )
        .map_err(|e| failed(&e))
}

/// Plays a WAV file on the usual output, from a position, and returns when it ends.
pub fn play(file: &Path, seconds: f64) -> io::Result<()> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, tr!("this computer has no sound output")))?;
    let config = device.default_output_config().map_err(|e| failed(&e))?;
    let info = audio::info(file)?;
    let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(QUEUE);
    let over = Arc::new(AtomicBool::new(false));
    let stream = match config.sample_format() {
        SampleFormat::F32 => speaker::<f32>(&device, &config, rx, over.clone()),
        SampleFormat::I16 => speaker::<i16>(&device, &config, rx, over.clone()),
        SampleFormat::I24 => speaker::<cpal::I24>(&device, &config, rx, over.clone()),
        SampleFormat::I32 => speaker::<i32>(&device, &config, rx, over.clone()),
        other => {
            return Err(io::Error::other(tr!(
                "the sound output uses {other}, which is not handled",
                other = other
            )));
        }
    }?;
    stream.play().map_err(|e| failed(&e))?;
    let mut adapter = Adapter::new(info.sample_rate, config.sample_rate(), usize::from(config.channels()));
    let mut block = Vec::with_capacity(BLOCK * 2);
    let first = (seconds.max(0.0) * f64::from(info.sample_rate)) as u64;
    audio::read_frames(file, first, |frame| {
        adapter.push(frame, &mut block);
        if block.len() >= BLOCK {
            let _ = tx.send(std::mem::take(&mut block));
        }
    })?;
    let _ = tx.send(block);
    drop(tx);
    while !over.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(10));
    }
    thread::sleep(DRAIN);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_fit_the_sound_card() {
        let mut same = Adapter::new(48_000, 48_000, 2);
        let mut out = Vec::new();
        (0..4).for_each(|i| same.push(&[i as f32, -(i as f32)], &mut out));
        assert_eq!(out.len(), 8);
        let mut mono = Adapter::new(48_000, 96_000, 4);
        out.clear();
        (0..10).for_each(|_| mono.push(&[0.5], &mut out));
        assert_eq!(out.len(), 10 * 2 * 4);
        assert_eq!(out[out.len() - 4..], [0.5, 0.5, 0.0, 0.0]);
    }
}
