//! The shapes the interface draws for the processing blocks: the frequency response of the EQ and
//! the high-pass filter, and the static transfer curves of the compressor, the noise gate and the
//! de-esser.
//!
//! The console does not document its filters or its knees. These are the textbook shapes
//! (RBJ biquads, a hard-knee compressor) driven by the real parameters, so they show what the
//! settings do and where, not the exact curve of the console: [`SHAPE_CERTAINTY`] says so.

use std::f64::consts::PI;

use crate::codes::Certainty;
use crate::processing::{ChannelProcessing, param};

/// How exactly the drawn curves follow the console.
pub const SHAPE_CERTAINTY: Certainty = Certainty::Likely;

/// Sample rate of the console, used for the filters.
pub const SAMPLE_RATE: f64 = 48_000.0;

/// Lowest and highest frequency of an audio plot.
pub const AUDIO_RANGE_HZ: (f64, f64) = (20.0, 20_000.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BandShape {
    LowShelf,
    Bell,
}

/// One EQ band in shown units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub shape: BandShape,
    pub on: bool,
    pub frequency_hz: f64,
    pub gain_db: f64,
    pub q: f64,
}

impl Band {
    fn coefficients(&self) -> [f64; 5] {
        let a = 10f64.powf(self.gain_db / 40.0);
        let w0 = 2.0 * PI * self.frequency_hz / SAMPLE_RATE;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * self.q.max(0.01));
        let (b0, b1, b2, a0, a1, a2) = match self.shape {
            BandShape::Bell => {
                (1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a)
            }
            BandShape::LowShelf => {
                let beta = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cos + beta),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                    a * ((a + 1.0) - (a - 1.0) * cos - beta),
                    (a + 1.0) + (a - 1.0) * cos + beta,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                    (a + 1.0) + (a - 1.0) * cos - beta,
                )
            }
        };
        [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0]
    }

    /// Gain of this band alone at `frequency_hz`, in dB. 0 when the band is off.
    pub fn magnitude_db(&self, frequency_hz: f64) -> f64 {
        if !self.on || self.gain_db == 0.0 {
            return 0.0;
        }
        let [b0, b1, b2, a1, a2] = self.coefficients();
        let w = 2.0 * PI * frequency_hz.clamp(1.0, SAMPLE_RATE / 2.0 - 1.0) / SAMPLE_RATE;
        let (re_n, im_n) = (b0 + b1 * w.cos() + b2 * (2.0 * w).cos(), -(b1 * w.sin() + b2 * (2.0 * w).sin()));
        let (re_d, im_d) =
            (1.0 + a1 * w.cos() + a2 * (2.0 * w).cos(), -(a1 * w.sin() + a2 * (2.0 * w).sin()));
        10.0 * ((re_n * re_n + im_n * im_n) / (re_d * re_d + im_d * im_d)).log10()
    }
}

/// The three bands of the channel EQ, low shelf, mid bell and high bell, in shown units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqResponse {
    pub on: bool,
    pub bands: [Band; 3],
}

fn shown(name: &str, raw: f64) -> f64 {
    param(name).map_or(raw, |p| p.to_display(raw))
}

impl EqResponse {
    pub fn of(channel: &ChannelProcessing) -> EqResponse {
        let band = |shape, on, frequency: (&str, f64), gain: (&str, f64), q: (&str, f64)| Band {
            shape,
            on,
            frequency_hz: shown(frequency.0, frequency.1),
            gain_db: shown(gain.0, gain.1),
            q: shown(q.0, q.1),
        };
        let eq = &channel.eq;
        EqResponse {
            on: eq.on,
            bands: [
                band(
                    BandShape::LowShelf,
                    eq.low.on,
                    ("eqLowShelf", eq.low.frequency),
                    ("eqLowGain", eq.low.gain),
                    ("eqLowQ", eq.low.q),
                ),
                band(
                    BandShape::Bell,
                    eq.mid.on,
                    ("eqMidBell", eq.mid.frequency),
                    ("eqMidGain", eq.mid.gain),
                    ("eqMidQ", eq.mid.q),
                ),
                band(
                    BandShape::Bell,
                    eq.high.on,
                    ("eqHighBell", eq.high.frequency),
                    ("eqHighGain", eq.high.gain),
                    ("eqHighQ", eq.high.q),
                ),
            ],
        }
    }

    /// Gain of the whole EQ at `frequency_hz`, in dB. 0 when the EQ is off.
    pub fn magnitude_db(&self, frequency_hz: f64) -> f64 {
        if !self.on {
            return 0.0;
        }
        self.bands.iter().map(|b| b.magnitude_db(frequency_hz)).sum()
    }

    /// `points` frequencies spaced evenly on a logarithmic axis over [`AUDIO_RANGE_HZ`], with the
    /// gain at each.
    pub fn curve(&self, points: usize) -> Vec<(f64, f64)> {
        log_axis(points).into_iter().map(|f| (f, self.magnitude_db(f))).collect()
    }
}

/// `points` frequencies from 20 Hz to 20 kHz, evenly spaced in octaves.
pub fn log_axis(points: usize) -> Vec<f64> {
    let (low, high) = AUDIO_RANGE_HZ;
    match points {
        0 => Vec::new(),
        1 => vec![low],
        n => (0..n).map(|i| low * (high / low).powf(i as f64 / (n - 1) as f64)).collect(),
    }
}

/// Gain of the high-pass filter at `frequency_hz`, in dB: a Butterworth response of order
/// `slope_db_per_octave / 6`. 0 when the filter is off.
pub fn hpf_magnitude_db(on: bool, cutoff_hz: f64, slope_db_per_octave: f64, frequency_hz: f64) -> f64 {
    if !on || frequency_hz <= 0.0 || cutoff_hz <= 0.0 {
        return 0.0;
    }
    let order = (slope_db_per_octave / 6.0).max(1.0);
    -10.0 * (1.0 + (cutoff_hz / frequency_hz).powf(2.0 * order)).log10()
}

/// Static curve of a compressor or a de-esser: level in, level out, in dB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompressorCurve {
    pub threshold_db: f64,
    pub ratio: f64,
    /// Make-up gain added after the reduction.
    pub gain_db: f64,
}

impl CompressorCurve {
    pub fn of(channel: &ChannelProcessing) -> CompressorCurve {
        let c = &channel.compressor;
        CompressorCurve {
            threshold_db: shown("compressorThreshold", c.threshold),
            ratio: shown("compressorRatio", c.ratio),
            gain_db: shown("compressorGain", c.gain),
        }
    }

    pub fn de_esser(channel: &ChannelProcessing) -> CompressorCurve {
        let d = &channel.deesser;
        CompressorCurve {
            threshold_db: shown("deesserThreshold", d.threshold),
            ratio: shown("deesserRatio", d.ratio),
            gain_db: shown("deesserGain", d.gain),
        }
    }

    /// Output level for an input level, hard knee.
    pub fn transfer_db(&self, input_db: f64) -> f64 {
        let reduced = if input_db <= self.threshold_db {
            input_db
        } else {
            self.threshold_db + (input_db - self.threshold_db) / self.ratio.max(1.0)
        };
        reduced + self.gain_db
    }

    /// Gain reduction at an input level, in dB (zero or negative), without the make-up gain.
    pub fn reduction_db(&self, input_db: f64) -> f64 {
        self.transfer_db(input_db) - self.gain_db - input_db
    }

    /// `(input, output)` pairs from `from_db` to `to_db`.
    pub fn curve(&self, from_db: f64, to_db: f64, points: usize) -> Vec<(f64, f64)> {
        linear_axis(from_db, to_db, points).into_iter().map(|x| (x, self.transfer_db(x))).collect()
    }
}

/// Static curve of the noise gate: below the threshold the signal is lowered by the range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateCurve {
    pub threshold_db: f64,
    /// Attenuation below the threshold, zero or negative.
    pub range_db: f64,
    pub hysteresis: f64,
}

impl GateCurve {
    pub fn of(channel: &ChannelProcessing) -> GateCurve {
        let g = &channel.gate;
        GateCurve {
            threshold_db: shown("noiseGateThreshold", g.threshold),
            range_db: shown("noiseGateRange", g.range),
            hysteresis: shown("noiseGateHysteresis", g.hysteresis),
        }
    }

    pub fn transfer_db(&self, input_db: f64) -> f64 {
        if input_db < self.threshold_db { input_db + self.range_db.min(0.0) } else { input_db }
    }

    pub fn curve(&self, from_db: f64, to_db: f64, points: usize) -> Vec<(f64, f64)> {
        linear_axis(from_db, to_db, points).into_iter().map(|x| (x, self.transfer_db(x))).collect()
    }
}

/// `points` values from `from` to `to`, evenly spaced.
pub fn linear_axis(from: f64, to: f64, points: usize) -> Vec<f64> {
    match points {
        0 => Vec::new(),
        1 => vec![from],
        n => (0..n).map(|i| from + (to - from) * i as f64 / (n - 1) as f64).collect(),
    }
}

#[cfg(test)]
mod tests {
    use openstentor_protocol::{Node, Value};

    use super::*;
    use crate::processing::{read_channel, set_named};

    fn channel_with(settings: &[(&str, f64)]) -> ChannelProcessing {
        let mut node = Node::new("CHANNEL");
        for (name, stored) in settings {
            if let Some(openstentor_protocol::Change::PropertyChanged { value, .. }) =
                set_named(&[0], name, *stored)
            {
                node.set(name, value);
            }
        }
        node.set("eqOn", Value::Bool(true));
        read_channel(&node)
    }

    #[test]
    fn a_flat_eq_is_flat() {
        let eq = EqResponse::of(&channel_with(&[]));
        for f in log_axis(20) {
            assert!(eq.magnitude_db(f).abs() < 1e-9);
        }
    }

    #[test]
    fn a_bell_peaks_at_its_gain_on_its_frequency() {
        let channel = channel_with(&[("eqMidGain", 0.75)]);
        let eq = EqResponse::of(&channel);
        let gain = param("eqMidGain").expect("param").to_display(0.75);
        let mid = eq.bands[1].frequency_hz;
        assert!((eq.bands[1].magnitude_db(mid) - gain).abs() < 0.05);
        assert!(eq.magnitude_db(mid / 8.0).abs() < gain.abs() / 2.0);
        assert!(eq.magnitude_db(20_000.0).abs() < gain.abs() / 2.0);
    }

    #[test]
    fn a_low_shelf_lifts_the_bottom_and_leaves_the_top() {
        let eq = EqResponse::of(&channel_with(&[("eqLowGain", 1.0)]));
        assert!(eq.magnitude_db(20.0) > 9.0 && eq.magnitude_db(20.0) < 12.0);
        assert!(eq.magnitude_db(10_000.0).abs() < 0.5);
    }

    #[test]
    fn switches_turn_the_response_off() {
        let mut channel = channel_with(&[("eqMidGain", 1.0)]);
        channel.eq.mid.on = false;
        assert_eq!(EqResponse::of(&channel).magnitude_db(400.0), 0.0);
        channel.eq.mid.on = true;
        channel.eq.on = false;
        assert_eq!(EqResponse::of(&channel).magnitude_db(400.0), 0.0);
    }

    #[test]
    fn the_curve_covers_the_audio_range() {
        let curve = EqResponse::of(&channel_with(&[])).curve(64);
        assert_eq!(curve.len(), 64);
        assert!((curve[0].0 - 20.0).abs() < 1e-9 && (curve[63].0 - 20_000.0).abs() < 1e-6);
        assert!(log_axis(0).is_empty());
    }

    #[test]
    fn the_high_pass_is_3_db_down_at_its_cutoff_and_steeper_with_a_higher_slope() {
        assert!((hpf_magnitude_db(true, 70.0, 12.0, 70.0) + 3.0103).abs() < 0.01);
        assert!(hpf_magnitude_db(true, 70.0, 24.0, 35.0) < hpf_magnitude_db(true, 70.0, 12.0, 35.0));
        assert!(hpf_magnitude_db(true, 70.0, 12.0, 5000.0).abs() < 0.001);
        assert_eq!(hpf_magnitude_db(false, 70.0, 12.0, 35.0), 0.0);
    }

    #[test]
    fn the_compressor_bends_above_its_threshold() {
        let curve = CompressorCurve { threshold_db: -20.0, ratio: 2.0, gain_db: 3.0 };
        assert_eq!(curve.transfer_db(-30.0), -27.0);
        assert_eq!(curve.transfer_db(-20.0), -17.0);
        assert_eq!(curve.transfer_db(0.0), -7.0);
        assert_eq!(curve.reduction_db(0.0), -10.0);
        assert_eq!(curve.reduction_db(-40.0), 0.0);
        assert_eq!(curve.curve(-60.0, 0.0, 7).len(), 7);
        let factory = CompressorCurve::of(&channel_with(&[]));
        assert!((factory.threshold_db + 19.8).abs() < 1e-6 && (factory.ratio - 2.0).abs() < 1e-6);
        let de_esser = CompressorCurve::de_esser(&channel_with(&[]));
        assert!((de_esser.ratio - 3.0).abs() < 1e-6);
    }

    #[test]
    fn the_gate_lowers_the_signal_below_its_threshold() {
        let gate = GateCurve { threshold_db: -45.0, range_db: -16.0, hysteresis: 0.2 };
        assert_eq!(gate.transfer_db(-60.0), -76.0);
        assert_eq!(gate.transfer_db(-30.0), -30.0);
        let factory = GateCurve::of(&channel_with(&[]));
        assert!((factory.threshold_db + 45.0).abs() < 1e-6 && (factory.range_db + 16.0).abs() < 1e-6);
        assert_eq!(linear_axis(0.0, 1.0, 3), vec![0.0, 0.5, 1.0]);
    }
}
