//! The sound of a recording as bars, in one closed path.

use std::fmt::Write;

use openstentor_device::audio::Waveform;

/// Bars in the picture of a recording.
pub const BARS: usize = 110;
/// Width of the box of the path, in units: one step of 6 per bar. The box is 200 high.
pub const WIDTH: f32 = 660.0;

const STEP: f64 = 6.0;
const BAR: f64 = 3.7;
/// Half the height of the shortest bar, so that silence still shows as a dot.
const LEAST: f64 = 3.0;

/// The bars of `w`, each as high as the loudest sample it covers; empty without samples.
pub fn path(w: &Waveform) -> String {
    let n = w.columns.len();
    if n == 0 {
        return String::new();
    }
    let mut out = String::with_capacity(BARS * 64);
    let r = BAR / 2.0;
    for bar in 0..BARS {
        let from = (bar * n / BARS).min(n - 1);
        let to = ((bar + 1) * n / BARS).clamp(from + 1, n);
        let peak = w.columns[from..to].iter().map(|(low, high)| high.max(-low)).fold(0.0f32, f32::max);
        let half = (f64::from(peak.clamp(0.0, 1.0)) * 100.0).max(LEAST);
        let left = bar as f64 * STEP + (STEP - BAR) / 2.0;
        let right = left + BAR;
        let (top, bottom) = (100.0 - half + r, 100.0 + half - r);
        let _ = write!(
            out,
            "M{left:.2} {top:.2} A{r:.2} {r:.2} 0 0 1 {right:.2} {top:.2} V{bottom:.2} A{r:.2} {r:.2} 0 0 1 {left:.2} {bottom:.2} Z "
        );
    }
    out.truncate(out.trim_end().len());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(columns: Vec<(f32, f32)>) -> Waveform {
        Waveform { sample_rate: 48_000, channels: 2, frames: 48_000, columns }
    }

    #[test]
    fn a_wave_is_drawn_as_one_bar_per_step() {
        assert_eq!(path(&wave(vec![])), "");
        let drawn = path(&wave(vec![(-0.5, 0.25); 1000]));
        assert_eq!(drawn.matches('M').count(), BARS);
        assert!(drawn.starts_with("M1.15 51.85 A1.85 1.85 0 0 1 4.85 51.85 V148.15 "), "{drawn}");
    }

    #[test]
    fn silence_and_short_files_still_show() {
        let silent = path(&wave(vec![(0.0, 0.0); 1000]));
        assert!(silent.starts_with("M1.15 98.85 "), "{silent}");
        assert_eq!(path(&wave(vec![(-1.0, 1.0)])).matches('M').count(), BARS);
    }
}
