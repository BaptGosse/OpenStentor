//! Reading a channel's level: the zone a voice should peak in, the gain that gets it there, and
//! the findings that explain why a channel sounds bad.
//!
//! The console sends no level over its control interface. The levels come from the audio the
//! console streams to the computer, measured at the output of the channel, so they include its
//! processing and its fader.

use openstentor_i18n::{self as i18n, tr};
use std::ops::RangeInclusive;

use openstentor_protocol::{Change, Node};

use crate::guard::{Plan, Risk};
use crate::inputs::{self, GainStage, MicrophoneFamily, MicrophoneType};
use crate::processing::{self, ParamValue};
use crate::response::{CompressorCurve, GateCurve};

/// Where the peaks of a speaking voice should land, in dB below full scale.
pub const TARGET_PEAK_DB: RangeInclusive<f64> = -18.0..=-9.0;

/// The peak the gain assistant aims for.
pub const TARGET_PEAK_CENTRE_DB: f64 = -12.0;

/// A peak above this is too hot for a voice that can still get louder.
pub const HOT_PEAK_DB: f64 = -3.0;

/// Below this the channel is taken as silent.
pub const SILENCE_DB: f64 = -55.0;

/// Largest gain change applied in one step.
pub const STEP_LIMIT_DB: i32 = 6;

/// Frames needed for a measurement to mean something: about two seconds of meter updates.
pub const MIN_FRAMES: usize = 60;

/// What was measured on a channel while someone spoke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    /// Typical peak: the level that 95 % of the readings stay under.
    pub peak_db: f64,
    /// Loudest reading.
    pub loudest_db: f64,
    /// Average level of the readings that are not silence.
    pub rms_db: f64,
    pub clipped: bool,
}

/// Collects the readings of a channel's meter.
#[derive(Clone, Debug, Default)]
pub struct Accumulator {
    peaks: Vec<f32>,
    energy: f64,
    active: usize,
    clipped: bool,
}

impl Accumulator {
    pub fn new() -> Accumulator {
        Accumulator::default()
    }

    pub fn push(&mut self, peak_db: f32, rms_db: f32, clip: bool) {
        self.peaks.push(peak_db);
        self.clipped |= clip;
        if f64::from(peak_db) > SILENCE_DB {
            self.energy += 10f64.powf(f64::from(rms_db) / 10.0);
            self.active += 1;
        }
    }

    pub fn frames(&self) -> usize {
        self.peaks.len()
    }

    /// `None` until [`MIN_FRAMES`] readings arrived.
    pub fn finish(&self) -> Option<Measure> {
        if self.peaks.len() < MIN_FRAMES {
            return None;
        }
        let mut sorted = self.peaks.clone();
        sorted.sort_by(f32::total_cmp);
        let at = ((sorted.len() as f64 * 0.95).ceil() as usize).clamp(1, sorted.len()) - 1;
        let rms_db = if self.active == 0 {
            f64::from(sorted[0])
        } else {
            10.0 * (self.energy / self.active as f64).log10()
        };
        Some(Measure {
            peak_db: f64::from(sorted[at]),
            loudest_db: f64::from(sorted[sorted.len() - 1]),
            rms_db,
            clipped: self.clipped,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing was heard.
    Silent,
    /// The peaks are in the target zone.
    Good,
    Raise,
    Lower,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Suggestion {
    pub verdict: Verdict,
    pub from_db: i32,
    pub to_db: i32,
}

impl Suggestion {
    pub fn delta_db(&self) -> i32 {
        self.to_db - self.from_db
    }
}

/// The gain that puts the typical peak at [`TARGET_PEAK_CENTRE_DB`], within `range`. A peak
/// already inside [`TARGET_PEAK_DB`] changes nothing, unless the channel clipped.
pub fn suggest(measure: &Measure, current_db: i32, range: &RangeInclusive<i32>) -> Suggestion {
    let keep = |verdict| Suggestion { verdict, from_db: current_db, to_db: current_db };
    if measure.loudest_db <= SILENCE_DB {
        return keep(Verdict::Silent);
    }
    let in_zone = TARGET_PEAK_DB.contains(&measure.peak_db) && !measure.clipped;
    if in_zone {
        return keep(Verdict::Good);
    }
    let delta = (TARGET_PEAK_CENTRE_DB - measure.peak_db).round() as i32;
    let to_db = current_db.saturating_add(delta).clamp(*range.start(), *range.end());
    let verdict = match to_db.cmp(&current_db) {
        std::cmp::Ordering::Greater => Verdict::Raise,
        std::cmp::Ordering::Less => Verdict::Lower,
        std::cmp::Ordering::Equal => Verdict::Good,
    };
    Suggestion { verdict, from_db: current_db, to_db }
}

/// The next gain on the way from `current` to `target`, never more than `max_step` away.
pub fn next_step(current: i32, target: i32, max_step: i32) -> Option<i32> {
    if current == target {
        return None;
    }
    let step = max_step.max(1);
    Some(if target > current { (current + step).min(target) } else { (current - step).max(target) })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Something stops the sound or damages it.
    Problem,
    /// Probably not what the person wants.
    Warning,
    /// Worth knowing.
    Hint,
}

/// What a finding offers to do about itself.
#[derive(Clone, Debug, PartialEq)]
pub enum Fix {
    /// Writes, with the risks to announce first.
    Apply { label: String, plan: Plan },
    /// Starts the gain assistant.
    MeasureGain,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub severity: Severity,
    pub text: String,
    pub fix: Option<Fix>,
}

/// What is known about the sound of a channel besides its settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Observation {
    /// The meter hit full scale a moment ago.
    pub clipped: bool,
    /// The last [`Measure`] of the channel, when someone measured it.
    pub measure: Option<Measure>,
    /// Position of the channel's fader in dB.
    pub fader_db: Option<f64>,
}

fn processing_change(
    tree: &Node,
    channel: usize,
    name: &str,
    value: impl Into<ParamValue>,
) -> Option<Change> {
    let param = processing::param(name)?;
    let path = processing::scope_path(tree, param.scope(), channel)?;
    Some(processing::set(&path, param, value))
}

/// Everything that can explain a channel that sounds bad, most serious first.
pub fn diagnose(tree: &Node, channel: usize, observation: &Observation) -> Vec<Finding> {
    let mut found = Vec::new();
    let Some(id) = inputs::channel_source(tree, channel) else { return found };
    let Some(input) = inputs::input(tree, id) else { return found };
    let node = inputs::channel_path(tree, channel).and_then(|p| tree.at(&p));
    let stage = input.gain_stage();

    if let Some(fader) = observation.fader_db.filter(|db| *db < -40.0) {
        found.push(Finding {
            severity: Severity::Problem,
            text: tr!(
                "The fader is at {level} dB: this channel is almost inaudible.",
                level = i18n::decimal(fader, 0)
            ),
            fix: None,
        });
    }

    if let Some(kind) = input.microphone_type.filter(|_| input.phantom_available()) {
        if kind.needs_phantom() && !input.phantom_on() {
            found.push(Finding {
                severity: Severity::Problem,
                text: tr!("{model} stays silent without 48 V.", model = kind.model_shown()),
                fix: inputs::phantom_power_plan(tree, id, true)
                    .map(|plan| Fix::Apply { label: tr!("Turn on 48 V"), plan }),
            });
        } else if kind.refuses_phantom() && input.phantom_on() {
            found.push(Finding {
                severity: Severity::Warning,
                text: tr!(
                    "{model} does not need 48 V, and some microphones are damaged by it.",
                    model = kind.model_shown()
                ),
                fix: inputs::phantom_power_plan(tree, id, false)
                    .map(|plan| Fix::Apply { label: tr!("Turn off 48 V"), plan }),
            });
        }
    }

    if observation.clipped
        && let (Some(stage), Some(current)) = (stage, input.gain())
    {
        let to = (current - 6).max(i64::from(*stage.range().start()));
        found.push(Finding {
            severity: Severity::Problem,
            text: tr!("The level reached full scale, which distorts the sound."),
            fix: i32::try_from(to)
                .ok()
                .and_then(|db| inputs::gain_plan(tree, id, db))
                .map(|plan| Fix::Apply { label: tr!("Lower the gain by 6 dB"), plan }),
        });
    }

    if let (Some(measure), Some(_)) = (observation.measure, stage) {
        if measure.loudest_db <= SILENCE_DB {
            found.push(Finding {
                severity: Severity::Problem,
                text: tr!("Nothing was heard on this channel while it was measured."),
                fix: Some(Fix::MeasureGain),
            });
        } else if measure.peak_db < *TARGET_PEAK_DB.start() - 8.0 {
            found.push(Finding {
                severity: Severity::Warning,
                text: tr!(
                    "The voice peaks at {level} dB, which is quiet and noisy once amplified.",
                    level = i18n::decimal(measure.peak_db, 0)
                ),
                fix: Some(Fix::MeasureGain),
            });
        }
    }

    if let Some(node) = node
        && node.prop("channelBypassProcessing").and_then(openstentor_protocol::Value::as_bool) == Some(true)
    {
        found.push(Finding {
            severity: Severity::Hint,
            text: tr!("Voice processing is off: you hear the raw microphone."),
            fix: processing_change(tree, channel, "channelBypassProcessing", false).map(|change| {
                Fix::Apply {
                    label: tr!("Turn it on"),
                    plan: Plan { changes: vec![change], risks: Vec::new() },
                }
            }),
        });
    }

    if let Some(node) = node {
        let state = processing::read_channel(node);
        if !state.bypass {
            let gate = GateCurve::of(&state);
            if state.gate.on && gate.threshold_db > -25.0 {
                found.push(Finding {
                    severity: Severity::Warning,
                    text: tr!(
                        "The noise gate opens only above {level} dB: quiet words can be cut.",
                        level = i18n::decimal(gate.threshold_db, 0)
                    ),
                    fix: None,
                });
            }
            let compressor = CompressorCurve::of(&state);
            if state.compressor.on && compressor.threshold_db <= -30.0 && compressor.ratio >= 3.0 {
                found.push(Finding {
                    severity: Severity::Hint,
                    text: tr!(
                        "The compressor starts at {level} dB with a ratio of {ratio}:1: the voice may sound squashed.",
                        level = i18n::decimal(compressor.threshold_db, 0),
                        ratio = i18n::decimal(compressor.ratio, 1)
                    ),
                    fix: None,
                });
            }
        }
    }

    if let Some(GainStage::Microphone) = stage
        && input.microphone_gain.is_some_and(|g| g >= 65)
        && input.microphone_type.map(MicrophoneType::family) != Some(MicrophoneFamily::Wireless)
    {
        found.push(Finding {
            severity: Severity::Hint,
            text: tr!("The gain is very high: the background noise rises with it."),
            fix: None,
        });
    }

    found.sort_by_key(|f| f.severity);
    found
}

/// The risks of a finding's fix, for the confirmation.
pub fn fix_risks(fix: &Fix) -> &[Risk] {
    match fix {
        Fix::Apply { plan, .. } => &plan.risks,
        Fix::MeasureGain => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;
    use openstentor_protocol::Value;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn fed(peak: f32, frames: usize) -> Accumulator {
        let mut a = Accumulator::new();
        for i in 0..frames {
            let p = if i % 10 == 0 { peak } else { peak - 12.0 };
            a.push(p, p - 8.0, false);
        }
        a
    }

    #[test]
    fn a_measure_needs_enough_readings() {
        assert!(fed(-20.0, MIN_FRAMES - 1).finish().is_none());
        let m = fed(-20.0, 150).finish().expect("measure");
        assert!((m.loudest_db - -20.0).abs() < 1e-6);
        assert!(m.rms_db < m.peak_db);
    }

    #[test]
    fn silence_is_reported_as_silence() {
        let m = fed(-80.0, 100).finish().expect("measure");
        assert_eq!(suggest(&m, 40, &(0..=76)).verdict, Verdict::Silent);
    }

    #[test]
    fn a_quiet_voice_raises_the_gain_to_the_centre_of_the_zone() {
        let m = fed(-26.0, 100).finish().expect("measure");
        let s = suggest(&m, 40, &(0..=76));
        assert_eq!(s.verdict, Verdict::Raise);
        assert_eq!(s.to_db, 40 + 14);
    }

    #[test]
    fn a_voice_in_the_zone_changes_nothing_and_a_hot_one_is_lowered() {
        let good = fed(-13.0, 100).finish().expect("measure");
        assert_eq!(suggest(&good, 40, &(0..=76)).verdict, Verdict::Good);
        let hot = fed(-2.0, 100).finish().expect("measure");
        let s = suggest(&hot, 40, &(0..=76));
        assert_eq!((s.verdict, s.to_db), (Verdict::Lower, 30));
    }

    #[test]
    fn the_suggestion_stays_in_range() {
        let m = fed(-40.0, 100).finish().expect("measure");
        assert_eq!(suggest(&m, 60, &(0..=76)).to_db, 76);
        let hot = fed(-1.0, 100).finish().expect("measure");
        assert_eq!(suggest(&hot, 3, &(0..=76)).to_db, 0);
    }

    #[test]
    fn steps_never_exceed_the_limit() {
        assert_eq!(next_step(30, 50, 6), Some(36));
        assert_eq!(next_step(48, 50, 6), Some(50));
        assert_eq!(next_step(50, 30, 6), Some(44));
        assert_eq!(next_step(50, 50, 6), None);
        let mut at = 10;
        let mut steps = 0;
        while let Some(n) = next_step(at, 70, STEP_LIMIT_DB) {
            assert!(n - at <= STEP_LIMIT_DB);
            at = n;
            steps += 1;
        }
        assert_eq!((at, steps), (70, 10));
    }

    #[test]
    fn a_condenser_without_48_volts_is_a_problem_with_a_fix_that_announces_the_risk() {
        let mut tree = tree();
        let path = inputs::input_path(&tree, 0).expect("input");
        let node = tree.at_mut(&path).expect("node");
        node.set("inputMicrophoneType", Value::Int(3));
        node.set("inputPower", Value::Int(0));
        let findings = diagnose(&tree, 0, &Observation::default());
        let first = findings.first().expect("a finding");
        assert_eq!(first.severity, Severity::Problem);
        let fix = first.fix.as_ref().expect("fix");
        assert_eq!(fix_risks(fix), [Risk::PhantomPowerOn { input: 0 }]);
    }

    #[test]
    fn a_dynamic_microphone_on_48_volts_is_a_warning() {
        let mut tree = tree();
        let path = inputs::input_path(&tree, 0).expect("input");
        let node = tree.at_mut(&path).expect("node");
        node.set("inputMicrophoneType", Value::Int(10));
        node.set("inputPower", Value::Int(1));
        let findings = diagnose(&tree, 0, &Observation::default());
        assert!(findings.iter().any(|f| f.severity == Severity::Warning && f.text.contains("SM7B")));
    }

    #[test]
    fn clipping_offers_to_lower_the_gain() {
        let tree = tree();
        let findings = diagnose(&tree, 0, &Observation { clipped: true, ..Observation::default() });
        let fix = findings.iter().find_map(|f| f.fix.clone()).expect("fix");
        let Fix::Apply { plan, .. } = fix else { panic!("expected writes") };
        assert_eq!(plan.changes.len(), 1);
    }

    #[test]
    fn a_channel_without_a_source_has_no_findings() {
        let mut tree = tree();
        let path = inputs::channel_path(&tree, 0).expect("channel");
        tree.at_mut(&path).expect("node").set("channelInputSource", Value::Int(-1));
        assert!(diagnose(&tree, 0, &Observation::default()).is_empty());
    }

    #[test]
    fn a_fader_all_the_way_down_is_named() {
        let tree = tree();
        let findings = diagnose(&tree, 0, &Observation { fader_db: Some(-80.0), ..Observation::default() });
        assert!(findings.iter().any(|f| f.text.contains("fader")));
    }
}
