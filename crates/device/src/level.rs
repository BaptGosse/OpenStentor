//! Fader levels: the 0 to 1 position scale used by `mixLevelWithAnchor` and `faderLevel`, its
//! conversion to decibels, and how a level is written and read as text.
//!
//! The gain curve was measured on a Pro II with a tone (`docs/protocol/values.md`, section 4.1)
//! and is linear between the measured points. The console screen shows no number for a fader,
//! so the table cannot be checked by reading it. Below the first point the curve is extended
//! down to [`FLOOR_DB`] and position 0 is silence.

use openstentor_i18n::{self as i18n, tr};
use openstentor_protocol::{Node, Value};

/// Position drawn as 0 dB, inside the flat part of the curve, which carries no gain.
pub const UNITY_POSITION: f64 = 0.709;

/// Decibels at the top of the scale.
pub const MAX_DB: f64 = 6.0;

/// Where the extended bottom of the scale ends; position 0 is silence.
pub const FLOOR_DB: f64 = -90.0;

/// Number of steps of a fader (`faderMax` on a real console).
pub const FADER_STEPS: i64 = 127;

/// `(position, dB)` measured on a Pro II. Between 0.66 and 0.74 the gain is 0 dB.
pub const MEASURED: [(f64, f64); 25] = [
    (0.01, -59.0),
    (0.05, -54.0),
    (0.10, -48.0),
    (0.15, -36.0),
    (0.20, -24.0),
    (0.25, -21.0),
    (0.30, -18.0),
    (0.35, -15.0),
    (0.40, -12.0),
    (0.45, -9.0),
    (0.50, -6.0),
    (0.55, -4.5),
    (0.60, -3.0),
    (0.61, -2.5),
    (0.62, -2.0),
    (0.63, -1.5),
    (0.65, -0.5),
    (0.66, 0.0),
    (0.74, 0.0),
    (0.75, 0.25),
    (0.80, 1.5),
    (0.85, 2.25),
    (0.90, 3.0),
    (0.95, 4.5),
    (1.00, 6.0),
];

/// Decibels for a fader position. 0 and below is `-inf`, 1 and above is [`MAX_DB`].
pub fn position_to_db(position: f64) -> f64 {
    if position.is_nan() || position <= 0.0 {
        return f64::NEG_INFINITY;
    }
    if position >= 1.0 {
        return MAX_DB;
    }
    let (first, first_db) = MEASURED[0];
    if position < first {
        return first_db + (FLOOR_DB - first_db) * (1.0 - position / first);
    }
    for pair in MEASURED.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if position <= x1 {
            return y0 + (y1 - y0) * (position - x0) / (x1 - x0);
        }
    }
    MAX_DB
}

/// Fader position for a gain in decibels. `-inf` and anything at or below [`FLOOR_DB`] is 0,
/// anything above [`MAX_DB`] is 1. 0 dB gives [`UNITY_POSITION`] inside the flat part.
pub fn db_to_position(db: f64) -> f64 {
    if db.is_nan() || db <= FLOOR_DB {
        return 0.0;
    }
    if db >= MAX_DB {
        return 1.0;
    }
    if db == 0.0 {
        return UNITY_POSITION;
    }
    let (first, first_db) = MEASURED[0];
    if db < first_db {
        return first * (1.0 - (first_db - db) / (first_db - FLOOR_DB));
    }
    for pair in MEASURED.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if y1 > y0 && db >= y0 && db <= y1 {
            return x0 + (x1 - x0) * (db - y0) / (y1 - y0);
        }
    }
    1.0
}

/// Rounds a position to the nearest of the fader's `steps` positions.
pub fn snap(position: f64, steps: i64) -> f64 {
    let steps = steps.max(1) as f64;
    (position.clamp(0.0, 1.0) * steps).round() / steps
}

/// Decibels as shown to the user: one decimal and an explicit sign above zero.
/// `-inf` has no unit.
pub fn format_db_value(db: f64) -> String {
    if db.is_nan() || db == f64::NEG_INFINITY {
        return "-inf".into();
    }
    let rounded = (db.clamp(FLOOR_DB, MAX_DB) * 10.0).round() / 10.0;
    if rounded == 0.0 {
        i18n::decimal(0.0, 1)
    } else if rounded > 0.0 {
        format!("+{}", i18n::decimal(rounded, 1))
    } else {
        i18n::decimal(rounded, 1)
    }
}

/// [`format_db_value`] followed by the unit, except for silence.
pub fn format_db(db: f64) -> String {
    let value = format_db_value(db);
    if value == "-inf" { value } else { tr!("{value} dB", value = value) }
}

/// Reads a typed gain: `-6`, `-6 dB`, `-6dB`, `+1,5`, `-inf`. Anything else is `None`.
/// The result is not clamped.
pub fn parse_db(text: &str) -> Option<f64> {
    let text = text.trim().to_lowercase().replace('\u{2212}', "-").replace(',', ".");
    let text = text.strip_suffix("db").unwrap_or(&text).trim();
    if matches!(text, "-inf" | "-infinity" | "-\u{221e}") {
        return Some(f64::NEG_INFINITY);
    }
    let value: f64 = text.parse().ok()?;
    value.is_finite().then_some(value)
}

/// Fader position for a typed gain, snapped to the fader steps.
pub fn parse_position(text: &str) -> Option<f64> {
    parse_db(text).map(|db| snap(db_to_position(db), FADER_STEPS))
}

/// Position of a virtual fader (`faderLevel` over `faderMax`).
pub fn fader_position(level: i64, max: i64) -> f64 {
    if max <= 0 { 0.0 } else { (level as f64 / max as f64).clamp(0.0, 1.0) }
}

/// `faderLevel` for a position.
pub fn fader_value(position: f64, max: i64) -> i32 {
    let max = max.max(1);
    i32::try_from((position.clamp(0.0, 1.0) * max as f64).round() as i64).unwrap_or(i32::MAX)
}

/// The `mixLevelWithAnchor` text: `level|anchor`.
///
/// The anchor is the fader position. The level is what the output receives: the anchor plus a
/// constant offset. A level below zero is silence, not a stored magnitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchored {
    pub level: f32,
    pub anchor: f32,
}

impl Anchored {
    pub fn new(level: f32, anchor: f32) -> Self {
        Anchored { level, anchor }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let (level, anchor) = text.split_once('|')?;
        let (level, anchor): (f32, f32) = (level.trim().parse().ok()?, anchor.trim().parse().ok()?);
        (level.is_finite() && anchor.is_finite()).then_some(Anchored { level, anchor })
    }

    pub fn from_node(node: &Node) -> Option<Self> {
        Self::parse(node.prop("mixLevelWithAnchor")?.as_str()?)
    }

    /// The text to write, numbers formatted like the console.
    pub fn text(self) -> String {
        format!("{}|{}", format_number(self.level), format_number(self.anchor))
    }

    pub fn value(self) -> Value {
        Value::String(self.text())
    }

    /// Distance of the level from the fader.
    pub fn offset(self) -> f32 {
        self.level - self.anchor
    }

    /// The same offset on another fader position.
    pub fn moved_to(self, anchor: f32) -> Self {
        Anchored { level: anchor + self.offset(), anchor }
    }

    /// Level equal to the anchor: nothing set apart from the fader.
    pub fn follows_fader(self) -> bool {
        self.offset().abs() < 1e-6
    }

    /// Nothing is heard: the level is zero or below.
    pub fn silent(self) -> bool {
        self.level <= 0.0
    }

    /// Level in decibels, `-inf` for silence; capped at the top of the scale.
    pub fn db(self) -> f64 {
        position_to_db(f64::from(self.level).min(1.0))
    }

    /// Anchor in decibels.
    pub fn anchor_db(self) -> f64 {
        position_to_db(f64::from(self.anchor).min(1.0))
    }

    /// Level in `0..=1` for drawing, silence being 0.
    pub fn position(self) -> f32 {
        self.level.clamp(0.0, 1.0)
    }

    /// Writes `level` with the anchor kept, so the output lands exactly on `level`.
    pub fn with_level(self, level: f32) -> Self {
        Anchored { level, anchor: self.anchor }
    }
}

/// Parses `"level|anchor"` as a pair.
pub fn parse_mix(text: &str) -> Option<(f32, f32)> {
    Anchored::parse(text).map(|a| (a.level, a.anchor))
}

/// Six decimals at most, trailing zeros removed, as the console writes its numbers.
pub fn format_number(v: f32) -> String {
    let text = format!("{v:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-" || text == "-0" { "0".into() } else { text.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn measured_points_are_exact() {
        for (position, db) in MEASURED {
            assert!(close(position_to_db(position), db), "{position}");
        }
        assert_eq!(position_to_db(0.0), f64::NEG_INFINITY);
        assert_eq!(position_to_db(-1.0), f64::NEG_INFINITY);
        assert_eq!(position_to_db(f64::NAN), f64::NEG_INFINITY);
        assert_eq!(position_to_db(7.0), 6.0);
    }

    #[test]
    fn interpolation_is_linear_between_points() {
        assert!(close(position_to_db(0.425), -10.5));
        assert!(close(position_to_db(0.70), 0.0));
        assert!(close(position_to_db(0.775), 0.875));
        assert!(position_to_db(0.005) < -59.0);
        assert!(position_to_db(0.0001) < position_to_db(0.005));
    }

    #[test]
    fn the_curve_never_goes_down_when_the_fader_goes_up() {
        let mut last = f64::NEG_INFINITY;
        for i in 0..=1000 {
            let db = position_to_db(f64::from(i) / 1000.0);
            assert!(db >= last, "{i}");
            last = db;
        }
    }

    #[test]
    fn decibels_map_back_to_positions() {
        for (position, db) in MEASURED {
            if (0.66..=0.74).contains(&position) {
                continue;
            }
            assert!(close(db_to_position(db), position), "{db}");
        }
        assert_eq!(db_to_position(0.0), UNITY_POSITION);
        assert_eq!(db_to_position(f64::NEG_INFINITY), 0.0);
        assert_eq!(db_to_position(-120.0), 0.0);
        assert_eq!(db_to_position(30.0), 1.0);
        assert_eq!(db_to_position(f64::NAN), 0.0);
        for i in 1..=200 {
            let position = f64::from(i) / 200.0;
            let db = position_to_db(position);
            if db != 0.0 {
                assert!(close(position_to_db(db_to_position(db)), db), "{position}");
            }
        }
    }

    #[test]
    fn typed_text_is_understood() {
        assert_eq!(parse_db("-6"), Some(-6.0));
        assert_eq!(parse_db("-6 dB"), Some(-6.0));
        assert_eq!(parse_db(" -6dB "), Some(-6.0));
        assert_eq!(parse_db("+1,5 DB"), Some(1.5));
        assert_eq!(parse_db("\u{2212}3"), Some(-3.0));
        assert_eq!(parse_db("-inf"), Some(f64::NEG_INFINITY));
        assert_eq!(parse_db("-INF dB"), Some(f64::NEG_INFINITY));
        assert_eq!(parse_db("inf"), None);
        assert_eq!(parse_db("nan"), None);
        assert_eq!(parse_db(""), None);
        assert_eq!(parse_db("loud"), None);
        assert_eq!(parse_position("-inf"), Some(0.0));
        assert_eq!(parse_position("0"), Some(snap(UNITY_POSITION, FADER_STEPS)));
        assert_eq!(parse_position("20"), Some(1.0));
    }

    #[test]
    fn formatting_matches_the_console_style() {
        assert_eq!(format_db(-6.0), "-6.0 dB");
        assert_eq!(format_db(1.5), "+1.5 dB");
        assert_eq!(format_db(0.0), "0.0 dB");
        assert_eq!(format_db(-0.04), "0.0 dB");
        assert_eq!(format_db(f64::NEG_INFINITY), "-inf");
        assert_eq!(format_db_value(f64::NEG_INFINITY), "-inf");
        assert_eq!(format_db_value(-59.04), "-59.0");
        assert_eq!(format_db_value(100.0), "+6.0");
    }

    #[test]
    fn fader_values_round_trip() {
        assert!(close(fader_position(40, 127), 40.0 / 127.0));
        assert_eq!(fader_value(40.0 / 127.0, 127), 40);
        assert_eq!(fader_value(2.0, 127), 127);
        assert_eq!(fader_position(5, 0), 0.0);
        assert!(close(snap(0.5, 127), 64.0 / 127.0));
    }

    #[test]
    fn a_cell_level_is_the_anchor_plus_an_offset() {
        let cell = Anchored::parse("-0.960633|0.464567").expect("cell");
        assert!(cell.silent());
        assert_eq!(cell.db(), f64::NEG_INFINITY);
        assert!((cell.offset() + 1.4252).abs() < 1e-5);
        let moved = cell.moved_to(0.5);
        assert!((moved.level - (0.5 - 1.4252)).abs() < 1e-5);
        assert!(Anchored::new(0.3, 0.3).follows_fader());
        assert_eq!(Anchored::new(0.25, 0.5).text(), "0.25|0.5");
        assert_eq!(Anchored::new(0.25, 0.5).with_level(0.75).text(), "0.75|0.5");
        assert_eq!(Anchored::parse("-1|0").map(Anchored::silent), Some(true));
        assert_eq!(Anchored::parse("nope"), None);
        assert_eq!(Anchored::parse("1|inf"), None);
        assert_eq!(format_number(0.472_441), "0.472441");
        assert_eq!(format_number(-0.0), "0");
        assert_eq!(parse_mix("-0.992126|0.433071"), Some((-0.992_126, 0.433_071)));
    }
}
