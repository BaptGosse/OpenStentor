//! The drawings of the advanced processors, as paths in a 1000 by 1000 box (y goes down).

use openstentor_device::processing::ChannelProcessing;
use openstentor_device::response::{CompressorCurve, EqResponse, GateCurve, hpf_magnitude_db, log_axis};
use openstentor_i18n as i18n;

/// Lowest and highest frequency of the frequency plots, in Hz.
pub const FREQUENCY_RANGE: (f64, f64) = (20.0, 20_000.0);
/// Level range of the transfer plots, in dB.
pub const TRANSFER_INPUT_DB: (f64, f64) = (-60.0, 0.0);
/// Output range of the transfer plots, in dB: room for the make-up gain.
pub const TRANSFER_OUTPUT_DB: (f64, f64) = (-60.0, 12.0);
/// Gain range of the EQ plot, in dB.
pub const EQ_DB: (f64, f64) = (-12.0, 12.0);
/// Gain range of the high-pass plot, in dB.
pub const HPF_DB: (f64, f64) = (-36.0, 6.0);

const POINTS: usize = 120;

/// A mark of a plot's grid: position from 0 to 1, text, and whether it is a main line.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub at: f32,
    pub text: String,
    pub strong: bool,
}

/// One drawing and what is needed to mark a live level on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plot {
    pub curve: String,
    pub area: String,
    pub reference: String,
    pub columns: Vec<Mark>,
    pub rows: Vec<Mark>,
    pub threshold: f32,
    pub ratio: f32,
    pub gain: f32,
    pub range: f32,
    pub y_from: f32,
    pub y_to: f32,
}

/// Position of `frequency_hz` on the log axis, from 0 to 1.
pub fn frequency_to_x(frequency_hz: f64) -> f64 {
    let (low, high) = FREQUENCY_RANGE;
    ((frequency_hz.clamp(low, high) / low).ln() / (high / low).ln()).clamp(0.0, 1.0)
}

/// The frequency at position `x` of the log axis.
pub fn x_to_frequency(x: f64) -> f64 {
    let (low, high) = FREQUENCY_RANGE;
    low * (high / low).powf(x.clamp(0.0, 1.0))
}

/// Position of `db` between `range`, from 0 (bottom) to 1.
pub fn db_to_y(db: f64, range: (f64, f64)) -> f64 {
    (db - range.0) / (range.1 - range.0)
}

/// The gain at position `y` between `range`.
pub fn y_to_db(y: f64, range: (f64, f64)) -> f64 {
    range.0 + y.clamp(0.0, 1.0) * (range.1 - range.0)
}

fn commands(points: &[(f64, f64)]) -> String {
    let mut out = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        let letter = if i == 0 { 'M' } else { 'L' };
        let y = y.clamp(-0.5, 1.5);
        out.push_str(&format!("{letter}{:.1} {:.1} ", x * 1000.0, (1.0 - y) * 1000.0));
    }
    out.trim_end().to_string()
}

fn area(points: &[(f64, f64)], baseline: f64) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return String::new() };
    let mut closed = vec![(first.0, baseline)];
    closed.extend_from_slice(points);
    closed.push((last.0, baseline));
    format!("{} Z", commands(&closed))
}

fn frequency_columns() -> Vec<Mark> {
    [
        (50.0, "50", false),
        (100.0, "100", true),
        (200.0, "200", false),
        (500.0, "500", false),
        (1000.0, "1k", true),
        (2000.0, "2k", false),
        (5000.0, "5k", false),
        (10_000.0, "10k", true),
    ]
    .into_iter()
    .map(|(f, text, strong)| Mark { at: frequency_to_x(f) as f32, text: text.into(), strong })
    .collect()
}

fn db_rows(values: &[f64], range: (f64, f64), strong_at: f64) -> Vec<Mark> {
    values
        .iter()
        .map(|db| Mark {
            at: db_to_y(*db, range) as f32,
            text: if *db > 0.0 { format!("+{}", i18n::decimal(*db, 0)) } else { i18n::decimal(*db, 0) },
            strong: (*db - strong_at).abs() < 1e-9,
        })
        .collect()
}

/// Response of the equaliser, with the high-pass filter as the thin reference.
pub fn eq_plot(state: &ChannelProcessing) -> Plot {
    let response = EqResponse::of(state);
    let eq: Vec<(f64, f64)> =
        response.curve(POINTS).into_iter().map(|(f, db)| (frequency_to_x(f), db_to_y(db, EQ_DB))).collect();
    let hpf = hpf_points(state, EQ_DB);
    Plot {
        area: area(&eq, db_to_y(0.0, EQ_DB)),
        curve: commands(&eq),
        reference: if state.hpf.on { commands(&hpf) } else { String::new() },
        columns: frequency_columns(),
        rows: db_rows(&[-12.0, -6.0, 0.0, 6.0, 12.0], EQ_DB, 0.0),
        y_from: EQ_DB.0 as f32,
        y_to: EQ_DB.1 as f32,
        ..Plot::default()
    }
}

fn hpf_points(state: &ChannelProcessing, range: (f64, f64)) -> Vec<(f64, f64)> {
    let cutoff = shown("hpfFrequency", state.hpf.frequency);
    let slope = shown("hpfSlope", state.hpf.slope);
    log_axis(POINTS)
        .into_iter()
        .map(|f| (frequency_to_x(f), db_to_y(hpf_magnitude_db(state.hpf.on, cutoff, slope, f), range)))
        .collect()
}

fn shown(name: &str, raw: f64) -> f64 {
    openstentor_device::processing::param(name).map_or(raw, |p| p.to_display(raw))
}

pub fn hpf_plot(state: &ChannelProcessing) -> Plot {
    let points = hpf_points(state, HPF_DB);
    Plot {
        area: area(&points, 0.0),
        curve: commands(&points),
        columns: frequency_columns(),
        rows: db_rows(&[-24.0, -12.0, 0.0], HPF_DB, 0.0),
        y_from: HPF_DB.0 as f32,
        y_to: HPF_DB.1 as f32,
        ..Plot::default()
    }
}

fn transfer_columns() -> Vec<Mark> {
    [-48.0, -36.0, -24.0, -12.0, 0.0]
        .into_iter()
        .map(|db| Mark {
            at: db_to_y(db, TRANSFER_INPUT_DB) as f32,
            text: i18n::decimal(db, 0),
            strong: db == 0.0,
        })
        .collect()
}

fn transfer_plot(curve: Vec<(f64, f64)>, threshold: f64, ratio: f64, gain: f64, range: f64) -> Plot {
    let points: Vec<(f64, f64)> = curve
        .into_iter()
        .map(|(x, y)| (db_to_y(x, TRANSFER_INPUT_DB), db_to_y(y, TRANSFER_OUTPUT_DB)))
        .collect();
    let unity: Vec<(f64, f64)> = [TRANSFER_INPUT_DB.0, TRANSFER_INPUT_DB.1]
        .into_iter()
        .map(|db| (db_to_y(db, TRANSFER_INPUT_DB), db_to_y(db, TRANSFER_OUTPUT_DB)))
        .collect();
    Plot {
        area: area(&points, 0.0),
        curve: commands(&points),
        reference: commands(&unity),
        columns: transfer_columns(),
        rows: db_rows(&[-48.0, -36.0, -24.0, -12.0, 0.0], TRANSFER_OUTPUT_DB, 0.0),
        threshold: threshold as f32,
        ratio: ratio as f32,
        gain: gain as f32,
        range: range as f32,
        y_from: TRANSFER_OUTPUT_DB.0 as f32,
        y_to: TRANSFER_OUTPUT_DB.1 as f32,
    }
}

pub fn compressor_plot(state: &ChannelProcessing) -> Plot {
    let c = CompressorCurve::of(state);
    let (from, to) = TRANSFER_INPUT_DB;
    transfer_plot(c.curve(from, to, 60), c.threshold_db, c.ratio, c.gain_db, 0.0)
}

pub fn deesser_plot(state: &ChannelProcessing) -> Plot {
    let c = CompressorCurve::de_esser(state);
    let (from, to) = TRANSFER_INPUT_DB;
    transfer_plot(c.curve(from, to, 60), c.threshold_db, c.ratio, c.gain_db, 0.0)
}

pub fn gate_plot(state: &ChannelProcessing) -> Plot {
    let g = GateCurve::of(state);
    let (from, to) = TRANSFER_INPUT_DB;
    let mut curve = g.curve(from, to, 120);
    let step = (to - from) / 119.0;
    let edge = g.threshold_db.clamp(from, to);
    if let Some(at) = curve.iter().position(|(x, _)| *x >= edge) {
        curve.insert(at, (edge - step * 0.01, g.transfer_db(edge - step * 0.01)));
    }
    transfer_plot(curve, g.threshold_db, 1.0, 0.0, g.range_db)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstentor_device::processing::read_channel;
    use openstentor_device::simulator::SimulatedConsole;

    fn state() -> ChannelProcessing {
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        let node = tree.children_named("CHANNEL").next().expect("channel").1;
        read_channel(node)
    }

    #[test]
    fn the_frequency_axis_round_trips() {
        for f in [20.0, 100.0, 1000.0, 20_000.0] {
            assert!((x_to_frequency(frequency_to_x(f)) - f).abs() < 1e-6 * f.max(1.0));
        }
        assert!((frequency_to_x(1000.0) - 0.5663).abs() < 1e-3);
    }

    #[test]
    fn gain_axis_round_trips() {
        assert!((y_to_db(db_to_y(6.0, EQ_DB), EQ_DB) - 6.0).abs() < 1e-9);
        assert!((db_to_y(0.0, EQ_DB) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn every_plot_has_a_curve_and_a_grid() {
        let state = state();
        for plot in [
            eq_plot(&state),
            hpf_plot(&state),
            compressor_plot(&state),
            gate_plot(&state),
            deesser_plot(&state),
        ] {
            assert!(plot.curve.starts_with('M'));
            assert!(plot.area.ends_with('Z'));
            assert!(!plot.columns.is_empty() && !plot.rows.is_empty());
        }
    }

    #[test]
    fn transfer_plots_carry_the_numbers_of_the_live_marker() {
        let state = state();
        let c = compressor_plot(&state);
        assert!(c.threshold < 0.0 && c.ratio >= 1.5);
        assert_eq!((c.y_from, c.y_to), (-60.0, 12.0));
        let g = gate_plot(&state);
        assert!(g.range <= 0.0);
    }

    #[test]
    fn a_disabled_filter_leaves_no_reference_on_the_eq() {
        let mut state = state();
        assert!(!eq_plot(&state).reference.is_empty());
        state.hpf.on = false;
        assert!(eq_plot(&state).reference.is_empty());
    }
}
