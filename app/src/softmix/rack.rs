//! The sound of a [`Chain`]: every effect, one frame at a time, on one or two sides.
//!
//! * An effect that is switched on or off is faded in or out over [`FADE`] frames, never cut.
//! * A new order is taken while the chain is silent: it fades out, changes, and fades in.
//! * Memory is taken when the noise reduction is first switched on, never while sound is made.
//! * The noise reduction is RNNoise: frames of 480 samples, one of them to fill and one that the
//!   method itself holds back, so [`NOISE_DELAY_MS`] in all. What goes around the effects waits as
//!   long, so that the two stay in step.

use nnnoiseless::DenoiseState;

use super::chain::{Chain, Effect, EffectKind, KINDS};
use super::effects::Biquad;
use crate::lan::bus::RATE;

/// How long the noise reduction holds the sound back.
pub const NOISE_DELAY_MS: u32 = 20;
/// Frames an effect takes to come in or to go.
pub const FADE: f32 = 480.0;

const BLOCK: usize = DenoiseState::FRAME_SIZE;
const HELD: usize = 2 * BLOCK;
/// Frames the noise reduction listens before it is heard: its memory holds real sound by then.
const WARM: usize = 4 * BLOCK;
/// The noise reduction counts as 16-bit samples do.
const SCALE: f32 = 32768.0;
/// How long a voice is taken to go on after the last sound that was one.
const VOICE_HOLD: usize = RATE as usize / 4;
/// Under this a level is silence.
const SILENCE: f32 = 1e-6;
/// How much under its threshold the level must fall before the gate starts to close, in dB.
const HYSTERESIS_DB: f32 = 4.0;
const KNEE_DB: f32 = 6.0;
const DE_ESSER_RATIO: f32 = 4.0;

type Frame = (f32, f32);

fn approach(from: f32, to: f32, step: f32) -> f32 {
    if (to - from).abs() <= step { to } else { from + step.copysign(to - from) }
}

fn decibels(level: f32) -> f32 {
    20.0 * level.max(SILENCE).log10()
}

fn factor(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// The part of a distance that is left after one frame when it takes `ms` to go most of the way.
fn pole(ms: f32) -> f32 {
    (-1.0 / (ms.max(0.05) * 0.001 * RATE as f32)).exp()
}

fn loudest((l, r): Frame) -> f32 {
    l.abs().max(r.abs())
}

/// The same filter on both sides.
#[derive(Clone, Copy)]
struct Pair(Biquad, Biquad);

impl Pair {
    fn new(filter: Biquad) -> Pair {
        Pair(filter, filter)
    }

    /// Takes other coefficients and keeps what the filter remembers of the sound.
    fn retune(&mut self, filter: Biquad) {
        self.0.retune(&filter);
        self.1.retune(&filter);
    }

    fn run(&mut self, (l, r): Frame) -> Frame {
        (self.0.run(l), self.1.run(r))
    }

    fn reset(&mut self) {
        self.0.reset();
        self.1.reset();
    }
}

struct LowCut {
    first: Pair,
    second: Pair,
    steep: bool,
}

impl LowCut {
    fn filters([hz, slope, ..]: [f32; 6]) -> (Biquad, Biquad, bool) {
        let steep = slope > 18.0;
        let (a, b) = if steep { (0.541_196_1, 1.306_563) } else { (std::f32::consts::FRAC_1_SQRT_2, 1.0) };
        (Biquad::high_pass_q(hz, a), Biquad::high_pass_q(hz, b), steep)
    }

    fn new(values: [f32; 6]) -> LowCut {
        let (a, b, steep) = LowCut::filters(values);
        LowCut { first: Pair::new(a), second: Pair::new(b), steep }
    }

    fn set(&mut self, values: [f32; 6]) {
        let (a, b, steep) = LowCut::filters(values);
        self.first.retune(a);
        self.second.retune(b);
        self.steep = steep;
    }

    fn run(&mut self, frame: Frame) -> Frame {
        let once = self.first.run(frame);
        let twice = self.second.run(once);
        if self.steep { twice } else { once }
    }
}

struct Equaliser {
    low: Pair,
    middle: Pair,
    high: Pair,
}

impl Equaliser {
    fn filters([low, middle, high, low_hz, middle_hz, high_hz]: [f32; 6]) -> [Biquad; 3] {
        [
            Biquad::shelf(low_hz, low, false),
            Biquad::peaking(middle_hz, middle),
            Biquad::shelf(high_hz, high, true),
        ]
    }

    fn new(values: [f32; 6]) -> Equaliser {
        let [low, middle, high] = Equaliser::filters(values).map(Pair::new);
        Equaliser { low, middle, high }
    }

    fn set(&mut self, values: [f32; 6]) {
        let [low, middle, high] = Equaliser::filters(values);
        self.low.retune(low);
        self.middle.retune(middle);
        self.high.retune(high);
    }

    fn run(&mut self, frame: Frame) -> Frame {
        self.high.run(self.middle.run(self.low.run(frame)))
    }
}

struct Gate {
    open_at: f32,
    close_at: f32,
    floor: f32,
    attack: f32,
    release: f32,
    hold: usize,
    level: f32,
    gain: f32,
    left_open: usize,
}

impl Gate {
    fn new(values: [f32; 6]) -> Gate {
        let mut gate = Gate {
            open_at: 0.0,
            close_at: 0.0,
            floor: 0.0,
            attack: 0.0,
            release: 0.0,
            hold: 0,
            level: 0.0,
            gain: 1.0,
            left_open: 0,
        };
        gate.set(values);
        gate
    }

    fn set(&mut self, [threshold, range, attack, hold, release, _]: [f32; 6]) {
        self.open_at = factor(threshold);
        self.close_at = factor(threshold - HYSTERESIS_DB);
        self.floor = factor(-range);
        self.attack = pole(attack);
        self.release = pole(release);
        self.hold = (hold * 0.001 * RATE as f32) as usize;
    }

    fn run(&mut self, frame: Frame) -> (Frame, f32) {
        self.level = loudest(frame).max(self.level * 0.998);
        if self.level >= self.open_at || (self.left_open > 0 && self.level >= self.close_at) {
            self.left_open = self.hold.max(1);
        } else {
            self.left_open = self.left_open.saturating_sub(1);
        }
        let want = if self.left_open > 0 { 1.0 } else { self.floor };
        let k = if want > self.gain { self.attack } else { self.release };
        self.gain = want + (self.gain - want) * k;
        ((frame.0 * self.gain, frame.1 * self.gain), self.gain)
    }
}

/// Splits the sound in two at a frequency, so that only what is above it is turned down. The two parts
/// put back together are as loud as the sound was, at every frequency.
struct DeEsser {
    above: [Pair; 2],
    below: [Pair; 2],
    threshold: f32,
    range: f32,
    attack: f32,
    release: f32,
    reduction: f32,
}

impl DeEsser {
    fn new(values: [f32; 6]) -> DeEsser {
        let mut de_esser = DeEsser {
            above: [Pair::new(Biquad::high_pass(values[1])); 2],
            below: [Pair::new(Biquad::low_pass(values[1])); 2],
            threshold: 0.0,
            range: 0.0,
            attack: pole(1.0),
            release: pole(50.0),
            reduction: 0.0,
        };
        de_esser.set(values);
        de_esser
    }

    fn set(&mut self, [range, hz, threshold, ..]: [f32; 6]) {
        for (above, below) in self.above.iter_mut().zip(&mut self.below) {
            above.retune(Biquad::high_pass(hz));
            below.retune(Biquad::low_pass(hz));
        }
        (self.range, self.threshold) = (range, threshold);
    }

    fn reset(&mut self) {
        for pair in self.above.iter_mut().chain(&mut self.below) {
            pair.reset();
        }
        self.reduction = 0.0;
    }

    fn run(&mut self, frame: Frame) -> (Frame, f32) {
        let above = self.above.iter_mut().fold(frame, |f, pair| pair.run(f));
        let below = self.below.iter_mut().fold(frame, |f, pair| pair.run(f));
        let over = decibels(loudest(above)) - self.threshold;
        let want = (over * (1.0 - 1.0 / DE_ESSER_RATIO)).clamp(0.0, self.range);
        let k = if want > self.reduction { self.attack } else { self.release };
        self.reduction = want + (self.reduction - want) * k;
        let gain = factor(-self.reduction);
        ((below.0 + above.0 * gain, below.1 + above.1 * gain), gain)
    }
}

struct Compressor {
    threshold: f32,
    slope: f32,
    makeup: f32,
    makeup_now: f32,
    attack: f32,
    release: f32,
    level: f32,
    reduction: f32,
}

impl Compressor {
    fn new(values: [f32; 6]) -> Compressor {
        let mut comp = Compressor {
            threshold: 0.0,
            slope: 0.0,
            makeup: 1.0,
            makeup_now: 1.0,
            attack: 0.0,
            release: 0.0,
            level: 0.0,
            reduction: 0.0,
        };
        comp.set(values);
        comp.makeup_now = comp.makeup;
        comp
    }

    fn set(&mut self, [threshold, ratio, makeup, attack, release, _]: [f32; 6]) {
        self.threshold = threshold;
        self.slope = 1.0 - 1.0 / ratio.max(1.0);
        self.makeup = factor(makeup);
        (self.attack, self.release) = (pole(attack), pole(release));
    }

    fn run(&mut self, frame: Frame) -> (Frame, f32) {
        self.level = loudest(frame).max(self.level * 0.9995);
        let over = decibels(self.level) - self.threshold;
        let bent = if over <= -KNEE_DB / 2.0 {
            0.0
        } else if over >= KNEE_DB / 2.0 {
            over
        } else {
            (over + KNEE_DB / 2.0).powi(2) / (2.0 * KNEE_DB)
        };
        let want = bent * self.slope;
        let k = if want > self.reduction { self.attack } else { self.release };
        self.reduction = want + (self.reduction - want) * k;
        self.makeup_now = approach(self.makeup_now, self.makeup, 0.002);
        let down = factor(-self.reduction);
        let gain = down * self.makeup_now;
        ((frame.0 * gain, frame.1 * gain), down)
    }
}

struct Gain {
    want: f32,
    now: f32,
}

impl Gain {
    fn run(&mut self, frame: Frame) -> Frame {
        self.now = approach(self.now, self.want, 0.002);
        (frame.0 * self.now, frame.1 * self.now)
    }
}

struct Limiter {
    ceiling: f32,
    release: f32,
    gain: f32,
}

impl Limiter {
    fn set(&mut self, [ceiling, release, ..]: [f32; 6]) {
        self.ceiling = factor(ceiling);
        self.release = pole(release);
    }

    fn run(&mut self, frame: Frame) -> (Frame, f32) {
        let over = loudest(frame);
        let needed = if over > self.ceiling { self.ceiling / over } else { 1.0 };
        self.gain = if needed < self.gain { needed } else { 1.0 + (self.gain - 1.0) * self.release };
        self.gain = self.gain.min(needed);
        ((frame.0 * self.gain, frame.1 * self.gain), self.gain)
    }
}

/// One side of the noise reduction.
struct Side {
    state: Box<DenoiseState<'static>>,
    input: [f32; BLOCK],
    output: [f32; BLOCK],
    /// The sound as it came, as late as the cleaned one.
    untouched: [f32; HELD],
}

impl Side {
    fn new() -> Side {
        let mut side = Side {
            state: DenoiseState::new(),
            input: [0.0; BLOCK],
            output: [0.0; BLOCK],
            untouched: [0.0; HELD],
        };
        side.input[0] = 1.0;
        side.state.process_frame(&mut side.output, &side.input);
        side.reset();
        side
    }

    fn reset(&mut self) {
        self.input.fill(0.0);
        self.output.fill(0.0);
        self.untouched.fill(0.0);
    }

    /// Gives a sample in and takes the cleaned one and the untouched one of [`HELD`] frames ago.
    fn step(&mut self, at: usize, held_at: usize, x: f32) -> (f32, f32) {
        self.input[at] = x * SCALE;
        let before = std::mem::replace(&mut self.untouched[held_at], x);
        (self.output[at] / SCALE, before)
    }
}

struct Noise {
    left: Side,
    right: Option<Side>,
    at: usize,
    held_at: usize,
    warm: usize,
    strength: f32,
    strength_now: f32,
    voice_from: f32,
    voice_left: usize,
    voice_gain: f32,
    /// What is left of the sound, over the last block.
    kept: f32,
    energy: (f32, f32),
}

impl Noise {
    fn new(stereo: bool) -> Box<Noise> {
        Box::new(Noise {
            left: Side::new(),
            right: stereo.then(Side::new),
            at: 0,
            held_at: 0,
            warm: WARM,
            strength: 1.0,
            strength_now: 1.0,
            voice_from: 0.0,
            voice_left: 0,
            voice_gain: 1.0,
            kept: 1.0,
            energy: (0.0, 0.0),
        })
    }

    fn set(&mut self, [strength, voice_only, ..]: [f32; 6]) {
        self.strength = strength / 100.0;
        self.voice_from = voice_only / 100.0;
    }

    fn reset(&mut self) {
        self.left.reset();
        if let Some(right) = &mut self.right {
            right.reset();
        }
        (self.at, self.held_at, self.warm) = (0, 0, WARM);
        self.strength_now = self.strength;
        (self.voice_left, self.voice_gain, self.kept) = (0, 1.0, 1.0);
        self.energy = (0.0, 0.0);
    }

    fn run(&mut self, (l, r): Frame) -> (Frame, f32) {
        self.strength_now = approach(self.strength_now, self.strength, 1.0 / FADE);
        let mix = |(clean, before): Frame| before + (clean - before) * self.strength_now;
        let (first, first_before) = self.left.step(self.at, self.held_at, l);
        let (second, second_before) =
            self.right.as_mut().map_or((0.0, 0.0), |side| side.step(self.at, self.held_at, r));
        let mut out = (mix((first, first_before)), mix((second, second_before)));
        let open = self.voice_from <= 0.0 || self.voice_left > 0;
        self.voice_gain = approach(self.voice_gain, if open { 1.0 } else { 0.0 }, 1.0 / FADE);
        out = (out.0 * self.voice_gain, out.1 * self.voice_gain);
        self.energy.0 += first_before * first_before + second_before * second_before;
        self.energy.1 += out.0 * out.0 + out.1 * out.1;
        self.voice_left = self.voice_left.saturating_sub(1);
        self.warm = self.warm.saturating_sub(1);
        self.held_at = (self.held_at + 1) % HELD;
        self.at += 1;
        if self.at == BLOCK {
            self.at = 0;
            let mut voice = self.left.state.process_frame(&mut self.left.output, &self.left.input);
            if let Some(side) = &mut self.right {
                voice = voice.max(side.state.process_frame(&mut side.output, &side.input));
            }
            if voice >= self.voice_from {
                self.voice_left = VOICE_HOLD;
            }
            let (before, after) = std::mem::take(&mut self.energy);
            self.kept = if before > 1e-9 { (after / before).sqrt().min(1.0) } else { 1.0 };
        }
        (out, self.kept)
    }
}

/// The effects of a chain with what they remember of the sound.
pub struct Rack {
    stereo: bool,
    chain: Chain,
    order: [EffectKind; KINDS],
    /// How much each effect is heard, by [`EffectKind::index`].
    heard: [f32; KINDS],
    /// 1 except while the order changes.
    open: f32,
    low_cut: LowCut,
    noise: Option<Box<Noise>>,
    gate: Gate,
    de_esser: DeEsser,
    equaliser: Equaliser,
    compressor: Compressor,
    gain: Gain,
    limiter: Limiter,
    around: [Frame; HELD],
    around_at: usize,
    /// The most each effect took away since it was last read, as a factor.
    work: [f32; KINDS],
}

fn values(chain: &Chain, kind: EffectKind) -> [f32; 6] {
    chain.effect(kind).values
}

fn kinds(chain: &Chain) -> [EffectKind; KINDS] {
    chain.effects().map(|e| e.kind)
}

impl Rack {
    pub fn new(stereo: bool) -> Rack {
        let chain = Chain::default();
        let mut limiter = Limiter { ceiling: 1.0, release: 0.0, gain: 1.0 };
        limiter.set(values(&chain, EffectKind::Limiter));
        Rack {
            stereo,
            order: kinds(&chain),
            heard: [0.0; KINDS],
            open: 1.0,
            low_cut: LowCut::new(values(&chain, EffectKind::LowCut)),
            noise: None,
            gate: Gate::new(values(&chain, EffectKind::Gate)),
            de_esser: DeEsser::new(values(&chain, EffectKind::DeEsser)),
            equaliser: Equaliser::new(values(&chain, EffectKind::Equaliser)),
            compressor: Compressor::new(values(&chain, EffectKind::Compressor)),
            gain: Gain { want: 1.0, now: 1.0 },
            limiter,
            around: [(0.0, 0.0); HELD],
            around_at: 0,
            work: [1.0; KINDS],
            chain,
        }
    }

    /// Takes the effects of `chain`. The first time the noise reduction is switched on, its memory
    /// is made here, before any sound goes through it.
    pub fn set(&mut self, chain: &Chain) {
        if *chain == self.chain {
            return;
        }
        for effect in chain.effects() {
            self.prepare(effect);
        }
        self.chain = *chain;
        if self.is_idle() {
            self.order = kinds(chain);
        }
    }

    fn prepare(&mut self, effect: &Effect) {
        let wakes = effect.on && self.heard[effect.kind.index()] == 0.0 && !self.chain.effect(effect.kind).on;
        let values = effect.values;
        match effect.kind {
            EffectKind::LowCut => {
                self.low_cut.set(values);
                if wakes {
                    self.low_cut.first.reset();
                    self.low_cut.second.reset();
                }
            }
            EffectKind::Noise => {
                if effect.on && self.noise.is_none() {
                    self.noise = Some(Noise::new(self.stereo));
                }
                if let Some(noise) = &mut self.noise {
                    noise.set(values);
                    if wakes {
                        noise.reset();
                    }
                }
            }
            EffectKind::Gate => {
                self.gate.set(values);
                if wakes {
                    (self.gate.level, self.gate.gain, self.gate.left_open) = (0.0, 1.0, self.gate.hold);
                }
            }
            EffectKind::DeEsser => {
                self.de_esser.set(values);
                if wakes {
                    self.de_esser.reset();
                }
            }
            EffectKind::Equaliser => {
                self.equaliser.set(values);
                if wakes {
                    self.equaliser.low.reset();
                    self.equaliser.middle.reset();
                    self.equaliser.high.reset();
                }
            }
            EffectKind::Compressor => {
                self.compressor.set(values);
                if wakes {
                    (self.compressor.level, self.compressor.reduction) = (0.0, 0.0);
                    self.compressor.makeup_now = self.compressor.makeup;
                }
            }
            EffectKind::Gain => {
                self.gain.want = factor(values[0]);
                if wakes {
                    self.gain.now = self.gain.want;
                }
            }
            EffectKind::Limiter => {
                self.limiter.set(values);
                if wakes {
                    self.limiter.gain = 1.0;
                }
            }
        }
    }

    /// True when the sound goes through untouched.
    pub fn is_idle(&self) -> bool {
        self.chain.is_off() && self.heard == [0.0; KINDS]
    }

    /// Passes one frame: `main` goes through the effects, `around` only waits as long as they do.
    /// On a mono mix the second side is not looked at.
    pub fn run(&mut self, main: Frame, around: Frame) -> Frame {
        if self.is_idle() {
            return (main.0 + around.0, main.1 + around.1);
        }
        let mut now = main;
        for kind in self.order {
            now = self.stage(kind, now);
        }
        self.follow_order();
        let straight = self.wait(around);
        (now.0 * self.open + straight.0, now.1 * self.open + straight.1)
    }

    fn stage(&mut self, kind: EffectKind, dry: Frame) -> Frame {
        let i = kind.index();
        let on = self.chain.effect(kind).on;
        if !on && self.heard[i] == 0.0 {
            return dry;
        }
        let (wet, kept) = match kind {
            EffectKind::LowCut => (self.low_cut.run(dry), 1.0),
            EffectKind::Noise => match &mut self.noise {
                Some(noise) => noise.run(dry),
                None => return dry,
            },
            EffectKind::Gate => self.gate.run(dry),
            EffectKind::DeEsser => self.de_esser.run(dry),
            EffectKind::Equaliser => (self.equaliser.run(dry), 1.0),
            EffectKind::Compressor => self.compressor.run(dry),
            EffectKind::Gain => (self.gain.run(dry), 1.0),
            EffectKind::Limiter => self.limiter.run(dry),
        };
        let warming = kind == EffectKind::Noise && self.noise.as_ref().is_some_and(|n| n.warm > 0);
        let want = if on && !warming { 1.0 } else { 0.0 };
        self.heard[i] = approach(self.heard[i], want, 1.0 / FADE);
        self.work[i] = self.work[i].min(kept);
        let w = self.heard[i];
        (dry.0 + (wet.0 - dry.0) * w, dry.1 + (wet.1 - dry.1) * w)
    }

    /// Fades out, takes the order that is wanted, and fades in again.
    fn follow_order(&mut self) {
        let wanted = kinds(&self.chain);
        if self.order == wanted {
            self.open = approach(self.open, 1.0, 1.0 / FADE);
            return;
        }
        self.open = approach(self.open, 0.0, 1.0 / FADE);
        if self.open == 0.0 {
            self.order = wanted;
        }
    }

    /// Holds back what goes around the effects as long as the noise reduction does.
    fn wait(&mut self, frame: Frame) -> Frame {
        let late = std::mem::replace(&mut self.around[self.around_at], frame);
        self.around_at = (self.around_at + 1) % HELD;
        let w = self.heard[EffectKind::Noise.index()];
        (frame.0 + (late.0 - frame.0) * w, frame.1 + (late.1 - frame.1) * w)
    }

    /// How much each effect took away at most since the last call, in dB, by [`EffectKind::index`].
    pub fn take_work(&mut self) -> [f32; KINDS] {
        std::mem::replace(&mut self.work, [1.0; KINDS]).map(|kept| -decibels(kept).min(0.0))
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    const SECOND: usize = RATE as usize;

    fn chain(on: &[EffectKind]) -> Chain {
        let mut chain = Chain::default();
        for kind in on {
            chain.effect_mut(*kind).on = true;
        }
        chain
    }

    fn rack(chain: &Chain) -> Rack {
        let mut rack = Rack::new(false);
        rack.set(chain);
        rack
    }

    fn pass(rack: &mut Rack, sound: &[f32]) -> Vec<f32> {
        sound.iter().map(|x| rack.run((*x, 0.0), (0.0, 0.0)).0).collect()
    }

    fn sine(hz: f32, level: f32, frames: usize) -> Vec<f32> {
        (0..frames).map(|n| (2.0 * PI * hz * n as f32 / RATE as f32).sin() * level).collect()
    }

    fn hiss(level: f32, frames: usize) -> Vec<f32> {
        let mut seed = 0x2545_f491_u32;
        (0..frames)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * level
            })
            .collect()
    }

    /// Something a voice would do: pulses at a pitch that moves, through the resonances of two vowels,
    /// four syllables a second.
    fn voice(frames: usize) -> Vec<f32> {
        let resonance = |hz: f32, width: f32| {
            let r = (-PI * width / RATE as f32).exp();
            (2.0 * r * (2.0 * PI * hz / RATE as f32).cos(), -r * r)
        };
        let vowels = [
            [(730.0, 90.0), (1090.0, 110.0), (2440.0, 170.0)],
            [(300.0, 60.0), (870.0, 90.0), (2240.0, 170.0)],
        ];
        let mut memory = [[(0.0f32, 0.0f32); 3]; 2];
        let mut turn = 0.0f32;
        let out: Vec<f32> = (0..frames)
            .map(|n| {
                let t = n as f32 / RATE as f32;
                turn += (125.0 + 18.0 * (2.0 * PI * 0.7 * t).sin()) / RATE as f32;
                let pulse = if turn >= 1.0 {
                    turn -= 1.0;
                    1.0
                } else {
                    0.0
                };
                let syllable = (2.0 * PI * 4.0 * t).sin().max(0.0).sqrt();
                let blend = 0.5 + 0.5 * (2.0 * PI * 1.1 * t).sin();
                let mut heard = 0.0;
                for (v, vowel) in vowels.iter().enumerate() {
                    let share = if v == 0 { blend } else { 1.0 - blend };
                    for (f, (hz, width)) in vowel.iter().enumerate() {
                        let (a, b) = resonance(*hz, *width);
                        let (one, two) = memory[v][f];
                        let y = pulse + a * one + b * two;
                        memory[v][f] = (y, one);
                        heard += y * share / (f + 1) as f32;
                    }
                }
                heard * syllable
            })
            .collect();
        let top = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        out.into_iter().map(|x| x / top * 0.5).collect()
    }

    fn power(sound: &[f32]) -> f32 {
        10.0 * (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).max(1e-12).log10()
    }

    fn top(sound: &[f32]) -> f32 {
        sound.iter().fold(0.0f32, |m, x| m.max(x.abs()))
    }

    fn steepest(sound: &[f32]) -> f32 {
        sound.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()))
    }

    #[test]
    fn without_an_effect_the_sound_is_left_exactly_as_it_is() {
        let mut rack = rack(&Chain::default());
        assert!(rack.is_idle());
        assert_eq!(rack.run((0.3, -0.2), (0.0, 0.0)), (0.3, -0.2));
        assert_eq!(rack.run((0.25, 0.5), (0.25, 0.125)), (0.5, 0.625));
    }

    #[test]
    fn the_noise_reduction_takes_the_noise_away_and_keeps_the_voice() {
        let mut quiet = rack(&chain(&[EffectKind::Noise]));
        let noise = hiss(0.02, 4 * SECOND);
        let cleaned = pass(&mut quiet, &noise);
        let gone = power(&noise[2 * SECOND..]) - power(&cleaned[2 * SECOND..]);
        assert!(gone > 12.0, "the noise fell by {gone} dB only");

        let mut speaking = rack(&chain(&[EffectKind::Noise]));
        let spoken = voice(4 * SECOND);
        let heard = pass(&mut speaking, &spoken);
        let lost = power(&spoken[SECOND..3 * SECOND]) - power(&heard[SECOND + HELD..3 * SECOND + HELD]);
        assert!(lost.abs() < 3.0, "the voice changed by {lost} dB");
    }

    #[test]
    fn a_weaker_noise_reduction_leaves_more_of_the_noise() {
        let left = |strength: f32| {
            let mut c = chain(&[EffectKind::Noise]);
            c.effect_mut(EffectKind::Noise).set("strength", strength);
            let out = pass(&mut rack(&c), &hiss(0.02, 2 * SECOND));
            power(&out[SECOND..])
        };
        assert!(left(100.0) < left(80.0) - 2.0 && left(80.0) < left(40.0) - 4.0);
        let asked = power(&hiss(0.02, SECOND));
        assert!((left(0.0) - asked).abs() < 0.5, "at 0 % nothing is taken away");
    }

    #[test]
    fn the_noise_reduction_holds_the_sound_back_by_the_delay_the_page_tells() {
        assert_eq!(NOISE_DELAY_MS as usize * RATE as usize / 1000, HELD);
        let mut c = chain(&[EffectKind::Noise]);
        c.effect_mut(EffectKind::Noise).set("strength", 100.0);
        let spoken = voice(2 * SECOND);
        let heard = pass(&mut rack(&c), &spoken);
        let alike = |lag: usize| -> f32 { (SECOND / 2..SECOND).map(|n| spoken[n] * heard[n + lag]).sum() };
        let best = (HELD - 200..HELD + 200).max_by(|a, b| alike(*a).total_cmp(&alike(*b)));
        let off = best.map_or(usize::MAX, |b| b.abs_diff(HELD));
        assert!(off <= 8, "{off} frames away");
    }

    #[test]
    fn what_goes_around_the_effects_stays_in_step_with_what_goes_through() {
        let mut c = chain(&[EffectKind::Noise]);
        c.effect_mut(EffectKind::Noise).set("strength", 0.0);
        let mut rack = rack(&c);
        let sound = sine(300.0, 0.2, SECOND);
        let out: Vec<f32> = sound.iter().map(|x| rack.run((*x, 0.0), (-*x, 0.0)).0).collect();
        assert!(top(&out[SECOND / 2..]) < 1e-4, "the two cancel out");
    }

    #[test]
    fn the_order_of_the_effects_counts() {
        let mut c = chain(&[EffectKind::Gain, EffectKind::Limiter]);
        c.effect_mut(EffectKind::Gain).set("gain", 12.0);
        c.effect_mut(EffectKind::Limiter).set("ceiling", -6.0);
        let sound = sine(440.0, 0.5, SECOND);
        let after = pass(&mut rack(&c), &sound);
        assert!(top(&after[SECOND / 2..]) <= factor(-6.0) + 1e-3);
        c.move_to(EffectKind::Limiter, 0);
        let before = pass(&mut rack(&c), &sound);
        assert!(top(&before[SECOND / 2..]) > 1.5, "the gain comes after the limiter");
    }

    #[test]
    fn switching_moving_and_setting_an_effect_never_clicks() {
        let sound = sine(220.0, 0.4, SECOND);
        let usual = steepest(&sound);
        for kind in EffectKind::ALL {
            let mut c = Chain::default();
            let mut rack = rack(&c);
            let mut out = pass(&mut rack, &sound[..SECOND / 4]);
            c.effect_mut(kind).on = true;
            rack.set(&c);
            out.extend(pass(&mut rack, &sound[SECOND / 4..SECOND / 2]));
            c.move_to(kind, if kind == EffectKind::LowCut { KINDS - 1 } else { 0 });
            rack.set(&c);
            out.extend(pass(&mut rack, &sound[SECOND / 2..3 * SECOND / 4]));
            c.effect_mut(kind).on = false;
            rack.set(&c);
            out.extend(pass(&mut rack, &sound[3 * SECOND / 4..]));
            assert!(steepest(&out) < usual * 2.0, "{kind:?}: {} against {usual}", steepest(&out));
            assert!(rack.is_idle(), "{kind:?} is out at the end");
        }
    }

    #[test]
    fn the_low_cut_takes_the_rumble_and_a_steeper_one_takes_more() {
        let level = |slope: f32, hz: f32| {
            let mut c = chain(&[EffectKind::LowCut]);
            c.effect_mut(EffectKind::LowCut).set("slope", slope);
            top(&pass(&mut rack(&c), &sine(hz, 0.5, SECOND))[SECOND / 2..]) / 0.5
        };
        assert!(level(12.0, 30.0) < 0.2 && level(24.0, 30.0) < level(12.0, 30.0) / 3.0);
        assert!((level(12.0, 1000.0) - 1.0).abs() < 0.03 && (level(24.0, 1000.0) - 1.0).abs() < 0.03);
    }

    #[test]
    fn the_gate_closes_on_what_is_quiet_and_stays_out_of_the_way_of_a_voice() {
        let c = chain(&[EffectKind::Gate]);
        let quiet = pass(&mut rack(&c), &sine(300.0, 0.001, 2 * SECOND));
        assert!((top(&quiet[3 * SECOND / 2..]) / 0.001 - 0.1).abs() < 0.02, "20 dB down");
        let loud = pass(&mut rack(&c), &sine(300.0, 0.2, SECOND));
        assert!((top(&loud[SECOND / 2..]) - 0.2).abs() < 0.005);
    }

    #[test]
    fn the_de_esser_softens_the_hiss_of_an_s_and_nothing_else() {
        let c = chain(&[EffectKind::DeEsser]);
        let level = |hz: f32| top(&pass(&mut rack(&c), &sine(hz, 0.3, SECOND))[SECOND / 2..]) / 0.3;
        assert!(level(9000.0) < 0.65, "{}", level(9000.0));
        assert!((level(300.0) - 1.0).abs() < 0.03);
    }

    #[test]
    fn the_equaliser_moves_one_part_of_the_spectrum() {
        let mut c = chain(&[EffectKind::Equaliser]);
        c.effect_mut(EffectKind::Equaliser).set("low", 9.0);
        let level = |hz: f32| top(&pass(&mut rack(&c), &sine(hz, 0.2, SECOND))[SECOND / 2..]) / 0.2;
        assert!(level(50.0) > 2.2);
        assert!((level(5000.0) - 1.0).abs() < 0.05);
    }

    #[test]
    fn the_compressor_brings_loud_and_quiet_closer() {
        let mut c = chain(&[EffectKind::Compressor]);
        c.effect_mut(EffectKind::Compressor).set("makeup", 0.0);
        let level = |x: f32| decibels(top(&pass(&mut rack(&c), &sine(500.0, x, SECOND))[SECOND / 2..]));
        assert!((level(0.02) - decibels(0.02)).abs() < 0.3, "under the threshold nothing changes");
        let taken = decibels(0.5) - level(0.5);
        assert!((taken - (decibels(0.5) + 20.0) * 2.0 / 3.0).abs() < 1.0, "{taken} dB taken");
    }

    #[test]
    fn what_each_effect_does_now_is_told_in_decibels() {
        let mut c = chain(&[EffectKind::Limiter]);
        c.effect_mut(EffectKind::Limiter).set("ceiling", -12.0);
        let mut rack = rack(&c);
        pass(&mut rack, &sine(440.0, 0.5, SECOND));
        let work = rack.take_work();
        assert!((work[EffectKind::Limiter.index()] - 6.0).abs() < 0.2);
        assert_eq!(work[EffectKind::Gate.index()], 0.0);
        assert_eq!(rack.take_work()[EffectKind::Limiter.index()], 0.0);
    }

    #[test]
    fn both_sides_of_a_stereo_sound_go_through() {
        let mut c = chain(&[EffectKind::Noise, EffectKind::Gain]);
        c.effect_mut(EffectKind::Noise).set("strength", 0.0);
        c.effect_mut(EffectKind::Gain).set("gain", 6.0);
        let mut rack = Rack::new(true);
        rack.set(&c);
        let mut last = (0.0f32, 0.0f32);
        for n in 0..SECOND {
            let x = (2.0 * PI * 200.0 * n as f32 / RATE as f32).sin();
            let out = rack.run((x * 0.1, x * 0.2), (0.0, 0.0));
            if n > SECOND / 2 {
                last = (last.0.max(out.0.abs()), last.1.max(out.1.abs()));
            }
        }
        assert!((last.0 - 0.2).abs() < 0.01 && (last.1 - 0.4).abs() < 0.02, "{last:?}");
    }

    #[test]
    fn every_effect_at_once_costs_a_small_part_of_real_time() {
        let mut rack = Rack::new(true);
        rack.set(&chain(&EffectKind::ALL));
        let sound = voice(SECOND);
        let started = std::time::Instant::now();
        for x in &sound {
            rack.run((*x, *x), (0.0, 0.0));
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "one second of sound");
    }
}
