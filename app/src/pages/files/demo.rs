//! The demo console's recording of this computer, and the states of the page that a picture
//! cannot reach alone, chosen with the environment variable `OPENSTENTOR_RECORDINGS_STATE` (words
//! separated by commas) in demo mode: `tracks`, `cuts`, `export`, `exporting`, `ticked`,
//! `rename`, `trash`. The page opens on the computer's recordings with the first one open.

use std::fs;
use std::path::Path;
use std::time::Duration;

use openstentor_device::audio::Encoding;
use openstentor_device::recfiles::safe_name;
use openstentor_device::wavwriter::pcm_header;
use slint::ComponentHandle;

use super::{push_local, select_local, tab_changed, with_state};
use crate::copies::{self, Note, Origin};
use crate::local;
use crate::pages::recordings::cuts::{self, Sidecar};
use crate::pages::recordings::markers::with_markers;
use crate::{AppWindow, RecordingsPage};

/// What the invented recording is called.
pub const NAME: &str = "Episode 12, rough cut";
const RATE: u32 = 16_000;
const SECONDS: f64 = 120.0;

fn noise(state: &mut u32) -> f64 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    f64::from(*state >> 8) / 16_777_216.0 - 0.5
}

/// Two voices that take turns, in syllables with pauses, as 16-bit samples.
fn voice(pitch: f64, turn: usize, seed: u32) -> Vec<i16> {
    let frames = (SECONDS * f64::from(RATE)) as usize;
    let mut state = seed;
    let mut out = vec![0i16; frames];
    let mut at = 0usize;
    while at < frames {
        let t = at as f64 / f64::from(RATE);
        let speaker = ((t / 11.0) as usize + turn).is_multiple_of(2);
        let long = (0.12 + 0.14 * (noise(&mut state) + 0.5)) * f64::from(RATE);
        let length = (long as usize).max(1).min(frames - at);
        let pause = noise(&mut state) > 0.38;
        if speaker && !pause {
            let level = 0.25 + 0.6 * (noise(&mut state) + 0.5);
            for i in 0..length {
                let phase = i as f64 / length as f64;
                let envelope = (phase * std::f64::consts::PI).sin().powi(2) * level;
                let x = (at + i) as f64 / f64::from(RATE);
                let tone = (x * pitch * std::f64::consts::TAU).sin() * 0.7
                    + (x * pitch * 2.0 * std::f64::consts::TAU).sin() * 0.2
                    + noise(&mut state) * 0.2;
                out[at + i] = (tone * envelope * 20_000.0) as i16;
            }
        }
        at += length + (RATE as usize / 40);
    }
    out
}

fn wav(channels: &[&[i16]], mixed: bool) -> Vec<u8> {
    let frames = channels.iter().map(|c| c.len()).max().unwrap_or(0);
    let mut data = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let sum: i32 = channels.iter().map(|c| i32::from(c.get(i).copied().unwrap_or(0))).sum();
        let sample = if mixed { sum.clamp(-32_768, 32_767) } else { sum };
        data.extend_from_slice(&(sample as i16).to_le_bytes());
    }
    let mut out = pcm_header(Encoding::Pcm, 1, RATE, 16, data.len() as u64).to_vec();
    out.extend_from_slice(&data);
    out
}

fn cover() -> Vec<u8> {
    const SIZE: u32 = 240;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 3) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let bar = x / 12;
            let height = 20 + (bar * 37 % 71) * 2;
            let on = x % 12 < 8 && y.abs_diff(SIZE / 2) < height;
            pixels.extend_from_slice(if on { &[201, 184, 255] } else { &[59, 45, 107] });
        }
    }
    let mut out = Vec::new();
    if let Ok(mut writer) = {
        let mut encoder = png::Encoder::new(&mut out, SIZE, SIZE);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()
    } {
        let _ = writer.write_image_data(&pixels);
    }
    out
}

/// Makes the invented recording in `folder`: a mix and two microphones, markers in the mix, a cover.
pub fn seed(folder: &Path) {
    let dir = folder.join(safe_name(NAME));
    let (host, guest) = (voice(110.0, 0, 11), voice(190.0, 1, 29));
    let markers = [(8.0, "Introduction"), (31.5, ""), (58.0, "The interview"), (92.0, "Listener questions")];
    let files = [
        ("Stereo Mix.wav", with_markers(wav(&[&host, &guest], true), RATE, &markers)),
        ("Mic 1.wav", wav(&[&host], false)),
        ("Mic 2.wav", wav(&[&guest], false)),
    ];
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    for (name, bytes) in files {
        let _ = fs::write(dir.join(name), bytes);
    }
    let _ = fs::write(dir.join("cover.png"), cover());
    let _ = cuts::save(&dir, &Sidecar { cover: "cover.png".into(), ..Sidecar::default() });
    let _ = copies::write_note(
        &dir,
        &Note {
            origin: Origin::Computer,
            name: NAME.into(),
            created_ms: Some(local::now_ms() - 3_600_000),
            ..Note::default()
        },
    );
}

/// Brings the page to the states named in the variable, if it is set.
pub fn apply(ui: &AppWindow) {
    let Ok(words) = std::env::var("OPENSTENTOR_RECORDINGS_STATE") else { return };
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(400), move || {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<RecordingsPage>();
        page.set_tab(1);
        tab_changed(&ui, 1);
        select_local(&ui, 0);
        for word in words.split(',').map(str::trim) {
            match word {
                "tracks" => page.set_detail_tab(0),
                "cuts" => {
                    page.set_detail_tab(1);
                    with_state(&ui, |shared| {
                        let mut st = shared.borrow_mut();
                        let duration = st.wave_duration;
                        st.detail.cuts.remove(0.0, 4.0, duration);
                        st.detail.cuts.remove(70.0, 78.0, duration);
                        st.detail.start = Some(40.0);
                        st.detail.end = Some(52.5);
                        push_local(&ui, &st);
                    });
                }
                "export" => page.set_detail_tab(2),
                "exporting" => {
                    page.set_detail_tab(2);
                    with_state(&ui, |shared| {
                        let mut st = shared.borrow_mut();
                        st.export_busy = true;
                        st.detail.progress = 0.45;
                        st.detail.stage = openstentor_i18n::tr!(
                            "Exporting {n} of {count}: {name}",
                            n = 1,
                            count = 2,
                            name = "Episode 12, rough cut"
                        );
                        push_local(&ui, &st);
                    });
                }
                "ticked" => {
                    with_state(&ui, |shared| {
                        let mut st = shared.borrow_mut();
                        let all: Vec<_> = st.locals.iter().map(|l| l.dir.clone()).collect();
                        st.detail.ticked.extend(all);
                        push_local(&ui, &st);
                    });
                }
                "rename" => page.set_ask_rename(true),
                "trash" => page.set_ask_trash(true),
                _ => {}
            }
        }
    });
}
