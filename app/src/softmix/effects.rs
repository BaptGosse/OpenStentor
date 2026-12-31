//! The effects of one channel: a high-pass filter, a three-band tone control and a compressor. Cheap
//! enough to run on every channel of a mix, and never on a channel whose effects are off.

use std::f32::consts::PI;

use super::model::Fx;
use crate::lan::bus::RATE;

const HPF_HZ: f32 = 80.0;
const LOW_HZ: f32 = 120.0;
const MID_HZ: f32 = 1_000.0;
const HIGH_HZ: f32 = 8_000.0;
const THRESHOLD_DB: f32 = -18.0;
const RATIO: f32 = 3.0;
const ATTACK_MS: f32 = 10.0;
const RELEASE_MS: f32 = 120.0;

/// One second-order filter section.
#[derive(Clone, Copy, Debug)]
pub(super) struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn from(b: [f32; 3], a: [f32; 3]) -> Biquad {
        Biquad {
            b0: b[0] / a[0],
            b1: b[1] / a[0],
            b2: b[2] / a[0],
            a1: a[1] / a[0],
            a2: a[2] / a[0],
            z1: 0.0,
            z2: 0.0,
        }
    }

    pub(super) fn high_pass(hz: f32) -> Biquad {
        Biquad::high_pass_q(hz, std::f32::consts::FRAC_1_SQRT_2)
    }

    /// A high-pass filter with a resonance of its own, to put several in a row.
    pub(super) fn high_pass_q(hz: f32, q: f32) -> Biquad {
        let w = 2.0 * PI * hz / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        Biquad::from(
            [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    pub(super) fn low_pass(hz: f32) -> Biquad {
        let w = 2.0 * PI * hz / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * std::f32::consts::FRAC_1_SQRT_2);
        Biquad::from(
            [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    pub(super) fn peaking(hz: f32, db: f32) -> Biquad {
        let a = 10f32.powf(db / 40.0);
        let w = 2.0 * PI * hz / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / 2.0;
        Biquad::from(
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        )
    }

    pub(super) fn shelf(hz: f32, db: f32, high: bool) -> Biquad {
        let a = 10f32.powf(db / 40.0);
        let w = 2.0 * PI * hz / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / 2.0 * std::f32::consts::SQRT_2;
        let root = 2.0 * a.sqrt() * alpha;
        if high {
            Biquad::from(
                [
                    a * ((a + 1.0) + (a - 1.0) * cos + root),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                    a * ((a + 1.0) + (a - 1.0) * cos - root),
                ],
                [
                    (a + 1.0) - (a - 1.0) * cos + root,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos),
                    (a + 1.0) - (a - 1.0) * cos - root,
                ],
            )
        } else {
            Biquad::from(
                [
                    a * ((a + 1.0) - (a - 1.0) * cos + root),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                    a * ((a + 1.0) - (a - 1.0) * cos - root),
                ],
                [
                    (a + 1.0) + (a - 1.0) * cos + root,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                    (a + 1.0) + (a - 1.0) * cos - root,
                ],
            )
        }
    }

    /// Takes the coefficients of `other` and keeps what the filter remembers.
    pub(super) fn retune(&mut self, other: &Biquad) {
        *self = Biquad { z1: self.z1, z2: self.z2, ..*other };
    }

    pub(super) fn reset(&mut self) {
        (self.z1, self.z2) = (0.0, 0.0);
    }

    pub(super) fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// The filters of one side of a channel.
#[derive(Clone, Debug)]
struct Chain {
    sections: Vec<Biquad>,
}

impl Chain {
    fn of(fx: &Fx) -> Chain {
        let mut sections = Vec::new();
        if fx.hpf {
            sections.push(Biquad::high_pass(HPF_HZ));
        }
        if fx.low_db != 0.0 {
            sections.push(Biquad::shelf(LOW_HZ, fx.low_db, false));
        }
        if fx.mid_db != 0.0 {
            sections.push(Biquad::peaking(MID_HZ, fx.mid_db));
        }
        if fx.high_db != 0.0 {
            sections.push(Biquad::shelf(HIGH_HZ, fx.high_db, true));
        }
        Chain { sections }
    }

    fn run(&mut self, mut x: f32) -> f32 {
        for section in &mut self.sections {
            x = section.run(x);
        }
        x
    }
}

/// The effects of one channel, with the state they keep from one block to the next.
#[derive(Clone, Debug)]
pub struct LaneFx {
    fx: Fx,
    left: Chain,
    right: Chain,
    envelope: f32,
}

impl Default for LaneFx {
    fn default() -> LaneFx {
        LaneFx::new(Fx::default())
    }
}

impl LaneFx {
    pub fn new(fx: Fx) -> LaneFx {
        LaneFx { fx, left: Chain::of(&fx), right: Chain::of(&fx), envelope: 0.0 }
    }

    /// Takes new settings; nothing is rebuilt when they are the same.
    pub fn set(&mut self, fx: Fx) {
        if fx == self.fx {
            return;
        }
        let envelope = self.envelope;
        *self = LaneFx::new(fx);
        self.envelope = envelope;
    }

    /// Runs one frame through the effects; `right` is ignored for a mono channel.
    pub fn run(&mut self, left: f32, right: f32) -> (f32, f32) {
        if self.fx.is_flat() {
            return (left, right);
        }
        let (mut l, mut r) = (self.left.run(left), self.right.run(right));
        if self.fx.comp {
            let seen = l.abs().max(r.abs());
            let coefficient = |ms: f32| (-1.0 / (ms * 0.001 * RATE as f32)).exp();
            let k = if seen > self.envelope { coefficient(ATTACK_MS) } else { coefficient(RELEASE_MS) };
            self.envelope = seen + (self.envelope - seen) * k;
            let over = 20.0 * self.envelope.max(1e-6).log10() - THRESHOLD_DB;
            if over > 0.0 {
                let factor = 10f32.powf(-over * (1.0 - 1.0 / RATIO) / 20.0);
                l *= factor;
                r *= factor;
            }
        }
        (l, r)
    }
}

/// Holds the sound back by a whole number of frames.
#[derive(Clone, Debug, Default)]
pub struct Delay {
    line: Vec<f32>,
    at: usize,
    width: usize,
}

impl Delay {
    /// `frames` of delay for frames of `width` samples.
    pub fn new(frames: usize, width: usize) -> Delay {
        Delay { line: vec![0.0; frames * width.max(1)], at: 0, width: width.max(1) }
    }

    pub fn frames(&self) -> usize {
        self.line.len() / self.width.max(1)
    }

    /// Passes one frame through: what goes out is what came in `frames` ago.
    pub fn run(&mut self, frame: &mut [f32]) {
        if self.line.is_empty() {
            return;
        }
        for sample in frame {
            std::mem::swap(sample, &mut self.line[self.at]);
            self.at = (self.at + 1) % self.line.len();
        }
    }
}

/// The frames that a delay in milliseconds makes.
pub fn delay_frames(ms: u16) -> usize {
    (u64::from(ms) * u64::from(RATE) / 1000) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(hz: f32, frames: usize) -> Vec<f32> {
        (0..frames).map(|n| (2.0 * PI * hz * n as f32 / RATE as f32).sin() * 0.5).collect()
    }

    fn level(fx: Fx, hz: f32) -> f32 {
        let mut lane = LaneFx::new(fx);
        let out: Vec<f32> = sine(hz, 24_000).into_iter().map(|x| lane.run(x, x).0).collect();
        out[12_000..].iter().fold(0.0f32, |m, x| m.max(x.abs()))
    }

    #[test]
    fn flat_effects_change_nothing() {
        let mut lane = LaneFx::new(Fx::default());
        assert_eq!(lane.run(0.3, -0.2), (0.3, -0.2));
    }

    #[test]
    fn the_high_pass_cuts_the_rumble_and_keeps_the_voice() {
        let on = Fx { hpf: true, ..Fx::default() };
        assert!(level(on, 20.0) < 0.1);
        assert!((level(on, 1_000.0) - 0.5).abs() < 0.02);
    }

    #[test]
    fn each_tone_band_moves_its_own_part_of_the_spectrum() {
        let boost = |fx: Fx, hz: f32| level(fx, hz) / 0.5;
        assert!(boost(Fx { low_db: 9.0, ..Fx::default() }, 50.0) > 2.0);
        assert!((boost(Fx { low_db: 9.0, ..Fx::default() }, 5_000.0) - 1.0).abs() < 0.1);
        assert!(boost(Fx { mid_db: -9.0, ..Fx::default() }, 1_000.0) < 0.45);
        assert!(boost(Fx { high_db: 9.0, ..Fx::default() }, 14_000.0) > 2.0);
    }

    #[test]
    fn the_compressor_brings_a_loud_sound_down_and_leaves_a_quiet_one() {
        let on = Fx { comp: true, ..Fx::default() };
        assert!(level(on, 1_000.0) < 0.5 * 0.9);
        let mut lane = LaneFx::new(on);
        let quiet: Vec<f32> =
            sine(1_000.0, 24_000).into_iter().map(|x| lane.run(x * 0.1, x * 0.1).0).collect();
        let peak = quiet[12_000..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!((peak - 0.05).abs() < 0.002);
    }

    #[test]
    fn a_delay_holds_the_sound_back_by_the_frames_asked() {
        assert_eq!(delay_frames(0), 0);
        assert_eq!(delay_frames(100), 4_800);
        let mut delay = Delay::new(3, 2);
        let mut seen = Vec::new();
        for n in 1..=5 {
            let mut frame = [n as f32, -(n as f32)];
            delay.run(&mut frame);
            seen.push(frame);
        }
        assert_eq!(seen[0], [0.0, 0.0]);
        assert_eq!(seen[2], [0.0, 0.0]);
        assert_eq!(seen[3], [1.0, -1.0]);
        assert_eq!(delay.frames(), 3);
    }
}
