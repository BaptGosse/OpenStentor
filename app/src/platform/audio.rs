//! Levels of the console's USB audio and previews on Windows (WASAPI) and macOS (Core Audio),
//! through `cpal`.
//!
//! The sound devices of the consoles are found by their name, since neither system gives the USB
//! product id with a sound device; which console each one belongs to is for its place to say. When the
//! multitrack device is offered, its channels follow the layout of `meters::tracks_for`; with the stereo
//! device alone only the main mix is measured.

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, Sample, SampleFormat, SizedSample, Stream, SupportedStreamConfig};
use openstentor_device::place::{Owner, Thing};
use openstentor_device::{audio, platform};
use openstentor_i18n::tr;

use crate::meters::{Ballistics, CaptureKind, Live, fader_counts, kind_from_name, tracks_for};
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
