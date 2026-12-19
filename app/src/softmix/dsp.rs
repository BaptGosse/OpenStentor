//! The mixing maths, on interleaved 32-bit float frames. Nothing here touches the system.
//!
//! * Level: decibels, [`gain`](super::model::gain), nothing at the floor.
//! * Pan, a mono channel in a stereo mix: constant power, -3 dB on each side at the centre.
//! * Pan, a stereo channel: a balance, unity on both sides at the centre, the far side fading out.
//! * Mono mix: the channels are added; a stereo channel counts for half of each side, a mono one
//!   whole; the pan does not apply.
//! * Changes of gain: a straight line over at most [`RAMP`] frames, never a jump.
//! * Trim, high-pass, tone and compressor: [`super::effects`], before the fader.
//! * Effects of the mix: [`super::rack`], on the sum of the channels that go through them; the
//!   others are added after them.
//! * Master: a gain of the whole mix after its effects and before the limiter; delay: after it.
//! * Limiter: the sum never goes over [`LIMIT_DBFS`](super::model::LIMIT_DBFS); it reacts at once
//!   and lets go over about 40 ms.

use std::f32::consts::FRAC_PI_4;

use super::chain::{Chain, KINDS};
use super::effects::{Delay, LaneFx, delay_frames};
use super::model::{Fx, LIMIT_DBFS, Strip, gain};
use super::rack::Rack;

/// Frames a gain takes to go from nothing to one.
pub const RAMP: f32 = 240.0;
/// The part of the way back to no reduction made at each frame by the limiter.
const RELEASE: f32 = 0.0005;

/// The ceiling of the limiter as a factor.
pub fn ceiling() -> f32 {
    10f32.powf(LIMIT_DBFS / 20.0)
}

/// The gains of a channel to the left and to the right of the mix; for a mono mix both add to the
/// one output.
pub fn strip_gains(strip: &Strip, track_stereo: bool, mix_stereo: bool) -> (f32, f32) {
    if !strip.in_mix || strip.mute {
        return (0.0, 0.0);
    }
    let level = gain(strip.level_db) * 10f32.powf(strip.trim_db / 20.0);
    match (mix_stereo, track_stereo) {
        (false, false) => (level, 0.0),
        (false, true) => (level * 0.5, level * 0.5),
        (true, stereo_track) => {
            let angle = (strip.pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
            let (right, left) = angle.sin_cos();
            if stereo_track {
                (
                    level * (left * std::f32::consts::SQRT_2).min(1.0),
                    level * (right * std::f32::consts::SQRT_2).min(1.0),
                )
            } else {
                (level * left, level * right)
            }
        }
    }
}

/// Where a channel is in the frames that come in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    pub offset: usize,
    pub stereo: bool,
}

/// Walks `from` towards `to` by at most one step.
fn approach(from: f32, to: f32, step: f32) -> f32 {
    if (to - from).abs() <= step {
        to
    } else if to > from {
        from + step
    } else {
        from - step
    }
}

/// Mixes the frames of the channels into one stereo or mono mix.
pub struct Renderer {
    lanes: Vec<Lane>,
    width: usize,
    stereo: bool,
    limiter: bool,
    current: Vec<(f32, f32)>,
    reduction: f32,
    peaks: Vec<f32>,
    out_peak: f32,
    fx: Vec<LaneFx>,
    /// Where each channel goes: 0 through the effects of the mix, 1 around them; and where it is going.
    around: Vec<(f32, f32)>,
    rack: Rack,
    master: f32,
    master_target: f32,
    delay: Delay,
}

impl Renderer {
    /// `width` is the number of channels in each frame that comes in.
    pub fn new(lanes: Vec<Lane>, width: usize, stereo: bool, limiter: bool) -> Renderer {
        let count = lanes.len();
        Renderer {
            lanes,
            width: width.max(1),
            stereo,
            limiter,
            current: vec![(0.0, 0.0); count],
            reduction: 1.0,
            peaks: vec![0.0; count],
            out_peak: 0.0,
            fx: vec![LaneFx::default(); count],
            around: vec![(0.0, 0.0); count],
            rack: Rack::new(stereo),
            master: 1.0,
            master_target: 1.0,
            delay: Delay::default(),
        }
    }

    /// The effects of each lane, in the order of the lanes.
    pub fn set_fx(&mut self, list: &[Fx]) {
        for (lane, fx) in self.fx.iter_mut().zip(list) {
            lane.set(*fx);
        }
    }

    /// Which lanes go around the effects of the mix, in the order of the lanes. The first time they go
    /// straight to their place, then they move there smoothly.
    pub fn set_around(&mut self, list: &[bool], at_once: bool) {
        for (lane, around) in self.around.iter_mut().zip(list) {
            lane.1 = f32::from(u8::from(*around));
            if at_once {
                lane.0 = lane.1;
            }
        }
    }

    /// The effects of the whole mix.
    pub fn set_chain(&mut self, chain: &Chain) {
        self.rack.set(chain);
    }

    /// How much each effect of the mix took away at most since the last call, in dB.
    pub fn take_work(&mut self) -> [f32; KINDS] {
        self.rack.take_work()
    }

    /// The fader of the whole mix, as a factor; it is followed smoothly.
    pub fn set_master(&mut self, factor: f32) {
        self.master_target = factor;
    }

    /// The delay of the whole mix, in milliseconds.
    pub fn set_delay(&mut self, ms: u16) {
        let frames = delay_frames(ms);
        if frames != self.delay.frames() {
            self.delay = Delay::new(frames, self.out_width());
        }
    }

    pub fn set_limiter(&mut self, on: bool) {
        self.limiter = on;
    }

    /// Channels in each frame that goes out.
    pub fn out_width(&self) -> usize {
        if self.stereo { 2 } else { 1 }
    }

    /// The gains the channels have now.
    pub fn gains(&self) -> &[(f32, f32)] {
        &self.current
    }

    /// The loudest sample of each channel and of the mix since the last call, as factors.
    pub fn take_peaks(&mut self) -> (Vec<f32>, f32) {
        let strips = std::mem::replace(&mut self.peaks, vec![0.0; self.lanes.len()]);
        (strips, std::mem::take(&mut self.out_peak))
    }

    /// Mixes `input` (whole frames) with the gains `targets` (one pair for each lane) and appends
    /// the frames of the mix to `out`.
    pub fn render(&mut self, input: &[f32], targets: &[(f32, f32)], out: &mut Vec<f32>) {
        let step = 1.0 / RAMP;
        let ceiling = ceiling();
        let frames = input.len() / self.width;
        out.reserve(frames * self.out_width());
        for frame in input.chunks_exact(self.width) {
            let (mut left, mut right) = (0.0f32, 0.0f32);
            let mut aside = (0.0f32, 0.0f32);
            let idle = self.rack.is_idle();
            for (i, lane) in self.lanes.iter().enumerate() {
                let want = targets.get(i).copied().unwrap_or((0.0, 0.0));
                let now = &mut self.current[i];
                if *now == (0.0, 0.0) && want == (0.0, 0.0) {
                    continue;
                }
                *now = (approach(now.0, want.0, step), approach(now.1, want.1, step));
                let first = frame.get(lane.offset).copied().unwrap_or(0.0);
                let second =
                    if lane.stereo { frame.get(lane.offset + 1).copied().unwrap_or(0.0) } else { first };
                let (first, second) = self.fx[i].run(first, second);
                let (a, b) = if lane.stereo {
                    (first * now.0, second * now.1)
                } else if self.stereo {
                    (first * now.0, first * now.1)
                } else {
                    (first * now.0, 0.0)
                };
                let heard = a.abs().max(b.abs());
                if heard > self.peaks[i] {
                    self.peaks[i] = heard;
                }
                let place = &mut self.around[i];
                place.0 = approach(place.0, place.1, step);
                if idle || place.0 == 0.0 {
                    left += a;
                    right += b;
                } else {
                    left += a * (1.0 - place.0);
                    right += b * (1.0 - place.0);
                    aside = (aside.0 + a * place.0, aside.1 + b * place.0);
                }
            }
            if !self.stereo {
                left += right;
                right = 0.0;
                aside = (aside.0 + aside.1, 0.0);
            }
            if !idle {
                (left, right) = self.rack.run((left, right), aside);
            }
            self.master = approach(self.master, self.master_target, step);
            left *= self.master;
            right *= self.master;
            if self.limiter {
                let over = left.abs().max(right.abs());
                let needed = if over > ceiling { ceiling / over } else { 1.0 };
                self.reduction = if needed < self.reduction {
                    needed
                } else {
                    self.reduction + (1.0 - self.reduction) * RELEASE
                };
                left *= self.reduction;
                right *= self.reduction;
            }
            let heard = left.abs().max(right.abs());
            if heard > self.out_peak {
                self.out_peak = heard;
            }
            let mut sides = [left, right];
            let width = self.out_width();
            self.delay.run(&mut sides[..width]);
            out.extend_from_slice(&sides[..width]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::chain::EffectKind;
    use super::*;
    use crate::meters::Source;

    fn strip(level_db: f32, pan: f32) -> Strip {
        Strip { level_db, pan, ..Strip::new(Source::Fader(1)) }
    }

    fn settled(r: &mut Renderer, input: &[f32], targets: &[(f32, f32)]) -> Vec<f32> {
        let mut out = Vec::new();
        for _ in 0..4 {
            out.clear();
            r.render(input, targets, &mut out);
        }
        out
    }

    #[test]
    fn a_mono_channel_panned_to_the_centre_loses_3_db_on_each_side() {
        let (l, r) = strip_gains(&strip(0.0, 0.0), false, true);
        assert!((l - 0.70710677).abs() < 1e-5 && (r - 0.70710677).abs() < 1e-5);
        let (l, r) = strip_gains(&strip(0.0, -1.0), false, true);
        assert!((l - 1.0).abs() < 1e-5 && r.abs() < 1e-5);
        let (l, r) = strip_gains(&strip(0.0, 1.0), false, true);
        assert!(l.abs() < 1e-5 && (r - 1.0).abs() < 1e-5);
        for pan in [-0.7, -0.2, 0.3, 0.9] {
            let (l, r) = strip_gains(&strip(0.0, pan), false, true);
            assert!((l * l + r * r - 1.0).abs() < 1e-5, "constant power at {pan}");
        }
    }

    #[test]
    fn a_stereo_channel_is_a_balance_with_unity_at_the_centre() {
        let (l, r) = strip_gains(&strip(0.0, 0.0), true, true);
        assert!((l - 1.0).abs() < 1e-5 && (r - 1.0).abs() < 1e-5);
        let (l, r) = strip_gains(&strip(0.0, 1.0), true, true);
        assert!((l - 0.0).abs() < 1e-5 && (r - 1.0).abs() < 1e-5);
        let (l, r) = strip_gains(&strip(-6.0206, -1.0), true, true);
        assert!((l - 0.5).abs() < 1e-3 && r.abs() < 1e-5);
    }

    #[test]
    fn a_mono_mix_adds_the_channels_and_ignores_the_pan() {
        assert_eq!(strip_gains(&strip(0.0, 1.0), false, false), (1.0, 0.0));
        assert_eq!(strip_gains(&strip(0.0, -1.0), true, false), (0.5, 0.5));
    }

    #[test]
    fn a_muted_or_excluded_channel_makes_no_sound() {
        let mut s = strip(0.0, 0.0);
        s.mute = true;
        assert_eq!(strip_gains(&s, true, true), (0.0, 0.0));
        s.mute = false;
        s.in_mix = false;
        assert_eq!(strip_gains(&s, false, false), (0.0, 0.0));
        assert_eq!(strip_gains(&strip(-90.0, 0.0), true, true), (0.0, 0.0));
    }

    #[test]
    fn channels_are_added_and_the_excluded_one_stays_out() {
        let lanes = vec![
            Lane { offset: 0, stereo: true },
            Lane { offset: 2, stereo: false },
            Lane { offset: 3, stereo: false },
        ];
        let mut r = Renderer::new(lanes, 4, true, false);
        let input: Vec<f32> = [0.1, 0.2, 0.4, 0.8].repeat(1000);
        let on = strip_gains(&strip(0.0, 0.0), true, true);
        let mono = strip_gains(&strip(0.0, -1.0), false, true);
        let out = settled(&mut r, &input, &[on, mono, (0.0, 0.0)]);
        let n = out.len();
        assert!((out[n - 2] - (0.1 + 0.4)).abs() < 1e-5);
        assert!((out[n - 1] - 0.2).abs() < 1e-5);
    }

    #[test]
    fn the_trim_adds_to_the_fader_and_the_master_scales_the_mix() {
        let trimmed = Strip { trim_db: 6.0206, ..strip(0.0, 0.0) };
        let (l, _) = strip_gains(&trimmed, true, true);
        assert!((l - 2.0).abs() < 1e-3);
        let lanes = vec![Lane { offset: 0, stereo: false }];
        let mut r = Renderer::new(lanes, 1, false, false);
        r.set_master(0.5);
        let out = settled(&mut r, &[0.4; 1000], &[(1.0, 0.0)]);
        assert!((out[out.len() - 1] - 0.2).abs() < 1e-5);
    }

    #[test]
    fn the_effects_of_the_mix_leave_alone_the_channels_that_go_around_them() {
        let lanes = vec![Lane { offset: 0, stereo: false }, Lane { offset: 1, stereo: false }];
        let mut r = Renderer::new(lanes, 2, false, false);
        let mut chain = Chain::default();
        chain.effect_mut(EffectKind::Gain).on = true;
        chain.effect_mut(EffectKind::Gain).set("gain", 6.0206);
        r.set_around(&[false, true], true);
        r.set_chain(&chain);
        let input: Vec<f32> = [0.1, 0.3].repeat(2000);
        let both = [(1.0, 0.0), (1.0, 0.0)];
        let out = settled(&mut r, &input, &both);
        assert!((out[out.len() - 1] - (0.2 + 0.3)).abs() < 1e-3, "{}", out[out.len() - 1]);
        r.set_around(&[false, false], false);
        let out = settled(&mut r, &input, &both);
        assert!((out[out.len() - 1] - 0.8).abs() < 1e-3, "{}", out[out.len() - 1]);
    }

    #[test]
    fn a_channel_that_goes_around_changes_nothing_while_no_effect_is_on() {
        let lanes = vec![Lane { offset: 0, stereo: true }, Lane { offset: 2, stereo: true }];
        let input: Vec<f32> = [0.1, 0.2, 0.3, -0.1].repeat(500);
        let both = [(0.7, 0.7), (0.5, 0.5)];
        let mut plain = Renderer::new(lanes.clone(), 4, true, true);
        let mut aside = Renderer::new(lanes, 4, true, true);
        aside.set_around(&[false, true], false);
        assert_eq!(settled(&mut plain, &input, &both), settled(&mut aside, &input, &both));
    }

    #[test]
    fn the_mix_delay_holds_the_whole_mix_back() {
        let lanes = vec![Lane { offset: 0, stereo: false }];
        let mut r = Renderer::new(lanes, 1, false, false);
        r.set_delay(1);
        let mut out = Vec::new();
        r.render(&[1.0; 100], &[(1.0, 0.0)], &mut out);
        assert_eq!(out[0], 0.0);
        assert!(out[99] > 0.0);
    }

    #[test]
    fn a_mono_mix_has_one_channel_in_each_frame() {
        let lanes = vec![Lane { offset: 0, stereo: true }];
        let mut r = Renderer::new(lanes, 2, false, false);
        assert_eq!(r.out_width(), 1);
        let input: Vec<f32> = [0.5, 0.25].repeat(1000);
        let out = settled(&mut r, &input, &[strip_gains(&strip(0.0, 0.0), true, false)]);
        assert_eq!(out.len(), 1000);
        assert!((out[999] - 0.375).abs() < 1e-5);
    }

    #[test]
    fn a_change_of_gain_goes_by_steps_and_ends_on_the_target() {
        let lanes = vec![Lane { offset: 0, stereo: false }];
        let mut r = Renderer::new(lanes, 1, true, false);
        let input = vec![1.0f32; 1000];
        let mut out = Vec::new();
        r.render(&input, &[(1.0, 1.0)], &mut out);
        let lefts: Vec<f32> = out.iter().step_by(2).copied().collect();
        assert!(lefts[0] > 0.0 && lefts[0] <= 1.0 / RAMP + 1e-6);
        for pair in lefts.windows(2) {
            assert!(pair[1] - pair[0] <= 1.0 / RAMP + 1e-6, "no jump");
        }
        assert!((lefts[999] - 1.0).abs() < 1e-6);
        out.clear();
        r.render(&input, &[(0.0, 0.0)], &mut out);
        let lefts: Vec<f32> = out.iter().step_by(2).copied().collect();
        assert!(lefts[0] < 1.0 && lefts[0] >= 1.0 - 1.0 / RAMP - 1e-6);
        assert_eq!(lefts[999], 0.0);
    }

    #[test]
    fn the_limiter_keeps_the_sum_under_minus_1_dbfs() {
        let lanes = vec![Lane { offset: 0, stereo: true }];
        let mut r = Renderer::new(lanes, 2, true, true);
        let input: Vec<f32> = [3.0, -3.0, 0.2, 0.1].repeat(500);
        let mut out = Vec::new();
        r.render(&input, &[(1.0, 1.0)], &mut out);
        assert!(out.iter().all(|v| v.abs() <= ceiling() + 1e-6));
        assert!((ceiling() - 0.8913).abs() < 1e-3);
        let mut quiet = Renderer::new(vec![Lane { offset: 0, stereo: true }], 2, true, true);
        let soft = settled(&mut quiet, &[0.1, 0.1].repeat(500), &[(1.0, 1.0)]);
        assert!((soft[0] - 0.1).abs() < 1e-6, "under the ceiling nothing changes");
    }

    #[test]
    fn without_the_limiter_the_sum_is_left_as_it_is() {
        let lanes = vec![Lane { offset: 0, stereo: false }];
        let mut r = Renderer::new(lanes, 1, true, false);
        let out = settled(&mut r, &[2.0f32; 1000], &[(1.0, 1.0)]);
        assert!((out[0] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn the_peaks_are_read_and_reset() {
        let lanes = vec![Lane { offset: 0, stereo: false }, Lane { offset: 1, stereo: false }];
        let mut r = Renderer::new(lanes, 2, true, false);
        settled(&mut r, &[0.5f32, 0.9].repeat(1000), &[(1.0, 1.0), (0.0, 0.0)]);
        let (strips, out) = r.take_peaks();
        assert!(strips[0] > 0.49 && strips[1] == 0.0 && out > 0.49);
        let (strips, out) = r.take_peaks();
        assert_eq!((strips, out), (vec![0.0, 0.0], 0.0));
    }

    #[test]
    fn several_mixes_at_48_khz_cost_little() {
        let lanes: Vec<Lane> = (0..9).map(|i| Lane { offset: 2 * i, stereo: true }).collect();
        let targets = vec![(0.7, 0.7); 9];
        let input = vec![0.05f32; 18 * 4800];
        let mut mixes: Vec<Renderer> = (0..4).map(|_| Renderer::new(lanes.clone(), 18, true, true)).collect();
        let started = std::time::Instant::now();
        let mut out = Vec::new();
        for _ in 0..10 {
            for mix in &mut mixes {
                out.clear();
                mix.render(&input, &targets, &mut out);
            }
        }
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "one second of sound, four mixes, nine channels"
        );
    }
}
