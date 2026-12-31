//! The values the daemon accepts. Outside them it answers with an error.

use std::ops::RangeInclusive;

use crate::types::{EqFrequencies, GenderStyle, MiniEqFrequencies, PitchStyle};

/// Gain of the microphone, in dB, for every type.
pub const MIC_GAIN: RangeInclusive<u16> = 0..=72;
/// Gain of an equaliser band, in dB.
pub const EQ_GAIN: RangeInclusive<i8> = -9..=9;
/// Threshold of the noise gate, in dB.
pub const GATE_THRESHOLD: RangeInclusive<i8> = -59..=0;
/// Attenuation of the noise gate, in percent.
pub const GATE_ATTENUATION: RangeInclusive<u8> = 0..=100;
/// Threshold of the compressor, in dB.
pub const COMPRESSOR_THRESHOLD: RangeInclusive<i8> = -40..=0;
/// Make-up gain of the compressor, in dB.
pub const COMPRESSOR_MAKEUP_GAIN: RangeInclusive<i8> = -6..=24;
pub const DEESSER: RangeInclusive<u8> = 0..=100;
/// Level of the bleep, in dB.
pub const BLEEP_LEVEL: RangeInclusive<i8> = -36..=0;
pub const REVERB_AMOUNT: RangeInclusive<u8> = 0..=100;
pub const ECHO_AMOUNT: RangeInclusive<u8> = 0..=100;
/// The level [`crate::Client::mic_level`] reports, in dB.
pub const MIC_LEVEL: RangeInclusive<f64> = -72.2..=0.0;

/// Pitch, which the style narrows when hard tune is on.
pub fn pitch_amount(style: PitchStyle, hard_tune: bool) -> RangeInclusive<i8> {
    match (hard_tune, style) {
        (false, _) => -24..=24,
        (true, PitchStyle::Wide) => -2..=2,
        (true, _) => -1..=1,
    }
}

pub fn gender_amount(style: GenderStyle) -> RangeInclusive<i8> {
    match style {
        GenderStyle::Narrow => -12..=12,
        GenderStyle::Medium => -25..=25,
        _ => -50..=50,
    }
}

/// The frequencies, in Hz, a band of the full equaliser takes, and their step. The daemon also
/// refuses a band that would pass one of its neighbours.
pub fn eq_frequency(band: EqFrequencies) -> (RangeInclusive<f32>, f32) {
    use EqFrequencies as F;
    match band {
        F::Equalizer31Hz | F::Equalizer63Hz | F::Equalizer125Hz | F::Equalizer250Hz => (30.0..=300.0, 0.5),
        F::Equalizer500Hz | F::Equalizer1KHz | F::Equalizer2KHz => (300.0..=2000.0, 100.0),
        _ => (2000.0..=18000.0, 100.0),
    }
}

/// The frequencies, in Hz, a band of the Mini equaliser takes. The daemon also refuses a band
/// that would pass one of its neighbours.
pub fn mini_eq_frequency(band: MiniEqFrequencies) -> RangeInclusive<f32> {
    use MiniEqFrequencies as F;
    match band {
        F::Equalizer90Hz => 30.0..=90.0,
        F::Equalizer250Hz => 100.0..=300.0,
        F::Equalizer500Hz => 310.0..=800.0,
        F::Equalizer1KHz => 800.0..=2500.0,
        F::Equalizer3KHz => 2600.0..=5000.0,
        _ => 5100.0..=18000.0,
    }
}
