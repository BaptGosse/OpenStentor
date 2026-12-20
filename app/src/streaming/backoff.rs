//! How long to wait before connecting again: 2 s, then twice as long each time, up to 30 s. A
//! connection that stayed up for a while starts the sequence over.

use std::time::Duration;

pub const FIRST: Duration = Duration::from_secs(2);
pub const LONGEST: Duration = Duration::from_secs(30);
/// A connection this old was a good one.
pub const STABLE: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Backoff {
    failures: u32,
}

impl Backoff {
    pub fn new() -> Backoff {
        Backoff::default()
    }

    /// The wait before the next try, after one more failure.
    pub fn next_wait(&mut self) -> Duration {
        let wait = FIRST.saturating_mul(1u32 << self.failures.min(5)).min(LONGEST);
        self.failures = self.failures.saturating_add(1);
        wait
    }

    /// The connection that just ended lasted `lived`: the wait before the next try.
    pub fn after(&mut self, lived: Duration) -> Duration {
        if lived >= STABLE {
            self.failures = 0;
        }
        self.next_wait()
    }

    pub fn reset(&mut self) {
        self.failures = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_doubles_up_to_the_longest() {
        let mut b = Backoff::new();
        let waits: Vec<u64> = (0..8).map(|_| b.next_wait().as_secs()).collect();
        assert_eq!(waits, [2, 4, 8, 16, 30, 30, 30, 30]);
    }

    #[test]
    fn a_long_connection_starts_over() {
        let mut b = Backoff::new();
        b.next_wait();
        b.next_wait();
        b.next_wait();
        assert_eq!(b.after(Duration::from_secs(3)), Duration::from_secs(16));
        assert_eq!(b.after(Duration::from_secs(120)), Duration::from_secs(2));
    }

    #[test]
    fn reset_starts_over() {
        let mut b = Backoff::new();
        b.next_wait();
        b.reset();
        assert_eq!(b.next_wait(), FIRST);
    }
}
