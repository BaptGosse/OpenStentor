//! The effects on the output of a mix: which ones, in which order and with which settings. The sound
//! itself is made in [`super::rack`].

/// Kinds of effect a chain has; each one is there exactly once, on or off.
pub const KINDS: usize = 8;
/// The most settings one effect has.
pub const MOST_PARAMS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    LowCut,
    Noise,
    Gate,
    DeEsser,
    Equaliser,
    Compressor,
    Gain,
    Limiter,
}

/// How a setting is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Percent,
    Decibels,
    Hertz,
    Milliseconds,
    /// The ratio of a compressor, `3:1`.
    Ratio,
    /// Decibels for each octave.
    Slope,
}

/// One setting of an effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Param {
    /// Its name in the file and for other programs.
    pub key: &'static str,
    pub unit: Unit,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default: f32,
    /// Shown in Simple mode.
    pub simple: bool,
}

const fn param(key: &'static str, unit: Unit, range: (f32, f32, f32), default: f32, simple: bool) -> Param {
    Param { key, unit, min: range.0, max: range.1, step: range.2, default, simple }
}

const LOW_CUT: [Param; 2] = [
    param("frequency", Unit::Hertz, (40.0, 300.0, 5.0), 80.0, true),
    param("slope", Unit::Slope, (12.0, 24.0, 12.0), 12.0, false),
];
const NOISE: [Param; 2] = [
    param("strength", Unit::Percent, (0.0, 100.0, 1.0), 90.0, true),
    param("voice_only", Unit::Percent, (0.0, 95.0, 5.0), 0.0, false),
];
const GATE: [Param; 5] = [
    param("threshold", Unit::Decibels, (-80.0, -20.0, 1.0), -50.0, true),
    param("range", Unit::Decibels, (3.0, 60.0, 1.0), 20.0, false),
    param("attack", Unit::Milliseconds, (1.0, 50.0, 1.0), 3.0, false),
    param("hold", Unit::Milliseconds, (0.0, 1000.0, 10.0), 200.0, false),
    param("release", Unit::Milliseconds, (20.0, 1000.0, 10.0), 200.0, false),
];
const DE_ESSER: [Param; 3] = [
    param("reduction", Unit::Decibels, (1.0, 15.0, 1.0), 6.0, true),
    param("frequency", Unit::Hertz, (3000.0, 10000.0, 100.0), 5500.0, false),
    param("threshold", Unit::Decibels, (-60.0, 0.0, 1.0), -32.0, false),
];
const EQUALISER: [Param; 6] = [
    param("low", Unit::Decibels, (-12.0, 12.0, 0.5), 0.0, true),
    param("middle", Unit::Decibels, (-12.0, 12.0, 0.5), 0.0, true),
    param("high", Unit::Decibels, (-12.0, 12.0, 0.5), 0.0, true),
    param("low_frequency", Unit::Hertz, (40.0, 400.0, 10.0), 120.0, false),
    param("middle_frequency", Unit::Hertz, (200.0, 6000.0, 50.0), 1000.0, false),
    param("high_frequency", Unit::Hertz, (2000.0, 16000.0, 100.0), 8000.0, false),
];
const COMPRESSOR: [Param; 5] = [
    param("threshold", Unit::Decibels, (-60.0, 0.0, 1.0), -20.0, true),
    param("ratio", Unit::Ratio, (1.0, 20.0, 0.5), 3.0, true),
    param("makeup", Unit::Decibels, (0.0, 24.0, 0.5), 3.0, true),
    param("attack", Unit::Milliseconds, (1.0, 100.0, 1.0), 10.0, false),
    param("release", Unit::Milliseconds, (20.0, 1000.0, 10.0), 150.0, false),
];
const GAIN: [Param; 1] = [param("gain", Unit::Decibels, (-24.0, 24.0, 0.5), 0.0, true)];
const LIMITER: [Param; 2] = [
    param("ceiling", Unit::Decibels, (-20.0, 0.0, 0.5), -3.0, true),
    param("release", Unit::Milliseconds, (10.0, 500.0, 10.0), 60.0, false),
];

impl EffectKind {
    /// Every kind, in the order a new chain has them.
    pub const ALL: [EffectKind; KINDS] = [
        EffectKind::LowCut,
        EffectKind::Noise,
        EffectKind::Gate,
        EffectKind::DeEsser,
        EffectKind::Equaliser,
        EffectKind::Compressor,
        EffectKind::Gain,
        EffectKind::Limiter,
    ];

    /// Its name in the file and for other programs.
    pub fn slug(self) -> &'static str {
        match self {
            EffectKind::LowCut => "low-cut",
            EffectKind::Noise => "noise-reduction",
            EffectKind::Gate => "gate",
            EffectKind::DeEsser => "de-esser",
            EffectKind::Equaliser => "equaliser",
            EffectKind::Compressor => "compressor",
            EffectKind::Gain => "gain",
            EffectKind::Limiter => "limiter",
        }
    }

    pub fn from_slug(slug: &str) -> Option<EffectKind> {
        EffectKind::ALL.into_iter().find(|k| k.slug() == slug)
    }

    /// Place in [`EffectKind::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn params(self) -> &'static [Param] {
        match self {
            EffectKind::LowCut => &LOW_CUT,
            EffectKind::Noise => &NOISE,
            EffectKind::Gate => &GATE,
            EffectKind::DeEsser => &DE_ESSER,
            EffectKind::Equaliser => &EQUALISER,
            EffectKind::Compressor => &COMPRESSOR,
            EffectKind::Gain => &GAIN,
            EffectKind::Limiter => &LIMITER,
        }
    }
}

/// One effect of a chain. `values` are in the order of [`EffectKind::params`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub kind: EffectKind,
    pub on: bool,
    pub values: [f32; MOST_PARAMS],
}

impl Effect {
    /// The effect off, with its usual settings.
    pub fn new(kind: EffectKind) -> Effect {
        let mut values = [0.0; MOST_PARAMS];
        for (value, param) in values.iter_mut().zip(kind.params()) {
            *value = param.default;
        }
        Effect { kind, on: false, values }
    }

    /// Changes the setting `key`, brought into its range. False when the effect has no such setting.
    pub fn set(&mut self, key: &str, value: f32) -> bool {
        let Some(at) = self.kind.params().iter().position(|p| p.key == key) else { return false };
        self.values[at] = value;
        *self = self.clamped();
        true
    }

    pub fn get(&self, key: &str) -> Option<f32> {
        self.kind.params().iter().position(|p| p.key == key).map(|at| self.values[at])
    }

    fn clamped(mut self) -> Effect {
        let params = self.kind.params();
        for (at, value) in self.values.iter_mut().enumerate() {
            *value = match params.get(at) {
                Some(p) if value.is_finite() => value.clamp(p.min, p.max),
                Some(p) => p.default,
                None => 0.0,
            };
        }
        self
    }
}

/// The effects of a mix in the order the sound goes through them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chain {
    effects: [Effect; KINDS],
}

impl Default for Chain {
    fn default() -> Chain {
        Chain { effects: EffectKind::ALL.map(Effect::new) }
    }
}

impl Chain {
    /// A chain from a list that may lack kinds or name one twice: the first of each counts, and a
    /// missing one goes, off, after the kind it usually follows.
    pub fn from_list(list: &[Effect]) -> Chain {
        let mut found: Vec<Effect> = Vec::with_capacity(KINDS);
        for effect in list {
            if found.iter().all(|e| e.kind != effect.kind) {
                found.push(effect.clamped());
            }
        }
        for (at, kind) in EffectKind::ALL.into_iter().enumerate() {
            if found.iter().all(|e| e.kind != kind) {
                let after = EffectKind::ALL[..at]
                    .iter()
                    .rev()
                    .find_map(|before| found.iter().position(|e| e.kind == *before));
                found.insert(after.map_or(0, |p| p + 1), Effect::new(kind));
            }
        }
        let mut chain = Chain::default();
        for (slot, effect) in chain.effects.iter_mut().zip(found) {
            *slot = effect;
        }
        chain
    }

    pub fn effects(&self) -> &[Effect; KINDS] {
        &self.effects
    }

    pub fn effect(&self, kind: EffectKind) -> &Effect {
        self.effects.iter().find(|e| e.kind == kind).unwrap_or(&self.effects[0])
    }

    pub fn effect_mut(&mut self, kind: EffectKind) -> &mut Effect {
        let at = self.position(kind);
        &mut self.effects[at]
    }

    /// Where the effect is in the chain, from 0.
    pub fn position(&self, kind: EffectKind) -> usize {
        self.effects.iter().position(|e| e.kind == kind).unwrap_or(0)
    }

    /// Moves the effect to `place` (from 0); the others keep their order.
    pub fn move_to(&mut self, kind: EffectKind, place: usize) {
        let (from, to) = (self.position(kind), place.min(KINDS - 1));
        if from < to {
            self.effects[from..=to].rotate_left(1);
        } else {
            self.effects[to..=from].rotate_right(1);
        }
    }

    /// True when nothing is done to the sound.
    pub fn is_off(&self) -> bool {
        self.effects.iter().all(|e| !e.on)
    }

    /// The effects that are on, in order.
    pub fn active(&self) -> impl Iterator<Item = &Effect> {
        self.effects.iter().filter(|e| e.on)
    }

    /// How long the effects hold the sound back, in milliseconds.
    pub fn delay_ms(&self) -> u32 {
        if self.effect(EffectKind::Noise).on { super::rack::NOISE_DELAY_MS } else { 0 }
    }

    /// Brings every setting back into its range.
    pub fn clamped(mut self) -> Chain {
        self.effects = self.effects.map(Effect::clamped);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(chain: &Chain) -> Vec<EffectKind> {
        chain.effects().iter().map(|e| e.kind).collect()
    }

    #[test]
    fn a_new_chain_has_every_effect_once_and_all_of_them_off() {
        let chain = Chain::default();
        assert_eq!(order(&chain), EffectKind::ALL);
        assert!(chain.is_off() && chain.active().next().is_none());
        assert_eq!(chain.delay_ms(), 0);
        for (i, kind) in EffectKind::ALL.into_iter().enumerate() {
            assert_eq!(kind.index(), i);
            assert_eq!(EffectKind::from_slug(kind.slug()), Some(kind));
            assert!(kind.params().len() <= MOST_PARAMS);
        }
    }

    #[test]
    fn simple_mode_has_one_to_three_settings_for_each_effect_and_defaults_are_in_range() {
        for kind in EffectKind::ALL {
            let simple = kind.params().iter().filter(|p| p.simple).count();
            assert!((1..=3).contains(&simple), "{kind:?} has {simple}");
            for p in kind.params() {
                assert!((p.min..=p.max).contains(&p.default), "{kind:?} {}", p.key);
                assert!(p.step > 0.0 && p.max > p.min);
            }
        }
    }

    #[test]
    fn an_effect_moves_and_the_others_keep_their_order() {
        let mut chain = Chain::default();
        chain.move_to(EffectKind::Compressor, 0);
        assert_eq!(chain.position(EffectKind::Compressor), 0);
        assert_eq!(order(&chain)[1..4], [EffectKind::LowCut, EffectKind::Noise, EffectKind::Gate]);
        chain.move_to(EffectKind::Compressor, 5);
        assert_eq!(order(&chain), EffectKind::ALL);
        chain.move_to(EffectKind::LowCut, 99);
        assert_eq!(chain.position(EffectKind::LowCut), KINDS - 1);
    }

    #[test]
    fn a_list_with_missing_or_repeated_effects_still_makes_a_whole_chain() {
        let gate = Effect { on: true, ..Effect::new(EffectKind::Gate) };
        let comp = Effect::new(EffectKind::Compressor);
        let chain = Chain::from_list(&[comp, gate, Effect::new(EffectKind::Gate)]);
        assert_eq!(order(&chain).len(), KINDS);
        for kind in EffectKind::ALL {
            assert_eq!(order(&chain).iter().filter(|k| **k == kind).count(), 1);
        }
        assert!(chain.position(EffectKind::Compressor) < chain.position(EffectKind::Gate));
        assert!(chain.effect(EffectKind::Gate).on);
        assert_eq!(Chain::from_list(&[]), Chain::default());
    }

    #[test]
    fn a_setting_out_of_range_comes_back_into_it_and_an_unknown_one_is_refused() {
        let mut effect = Effect::new(EffectKind::Noise);
        assert!(effect.set("strength", 400.0));
        assert_eq!(effect.get("strength"), Some(100.0));
        assert!(effect.set("strength", f32::NAN));
        assert_eq!(effect.get("strength"), Some(90.0));
        assert!(!effect.set("ratio", 2.0));
        assert_eq!(effect.get("ratio"), None);
    }

    #[test]
    fn only_the_noise_reduction_holds_the_sound_back() {
        let mut chain = Chain::default();
        for kind in EffectKind::ALL.into_iter().filter(|k| *k != EffectKind::Noise) {
            chain.effect_mut(kind).on = true;
        }
        assert_eq!(chain.delay_ms(), 0);
        chain.effect_mut(EffectKind::Noise).on = true;
        assert_eq!(chain.delay_ms(), 20);
    }
}
