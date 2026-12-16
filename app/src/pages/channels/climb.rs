//! How fast a gain may rise under a hand. A slider sends many small writes, each one harmless, that
//! add up to a jump; a gain always comes down at once.

use std::collections::HashMap;
use std::time::Instant;

/// Speed of a raise that goes on.
pub const DB_PER_SECOND: f64 = 12.0;
/// What a raise may take at once after a rest.
pub const AT_ONCE_DB: f64 = 6.0;

/// The raises made lately, by input.
#[derive(Debug, Default)]
pub struct Climb(HashMap<i64, (f64, Instant)>);

impl Climb {
    /// How much of a raise of `wanted` dB on `input` is allowed at `now`, in whole decibels.
    pub fn allow(&mut self, input: i64, wanted: i64, now: Instant) -> i64 {
        let (left, at) = self.0.get(&input).copied().unwrap_or((AT_ONCE_DB, now));
        let rested = now.saturating_duration_since(at).as_secs_f64() * DB_PER_SECOND;
        let left = (left + rested).min(AT_ONCE_DB);
        let allowed = (left.floor() as i64).min(wanted).max(0);
        self.0.insert(input, (left - allowed as f64, now));
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_raise_that_goes_on_is_limited_to_twelve_decibels_a_second() {
        let mut climb = Climb::default();
        let start = Instant::now();
        assert_eq!(climb.allow(0, 30, start), 6, "a short move is not held back");
        assert_eq!(climb.allow(0, 30, start), 0);
        assert_eq!(climb.allow(1, 3, start), 3, "another input has its own limit");
        let mut total = 0;
        for tick in 1..=100 {
            total += climb.allow(0, 30, start + Duration::from_millis(tick * 10));
        }
        assert!((11..=12).contains(&total), "{total} dB in one second");
        assert_eq!(
            climb.allow(0, 30, start + Duration::from_secs(10)),
            6,
            "full again after a rest, not more"
        );
    }
}
