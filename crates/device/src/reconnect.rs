//! Why a connection ended, how long to wait before trying again, and how a silent console or a
//! sleeping computer is noticed.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Why a connection to a console ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The console disappeared from the USB bus.
    Unplugged,
    /// The console stopped answering a harmless request.
    NoAnswer,
    /// A streak of messages could not be decoded.
    DecodeErrors,
    /// The computer was suspended.
    Slept,
    /// The console came back in the other USB mode.
    ModeChanged,
    /// Any other transport error.
    Io,
}

impl Reason {
    /// Stable identifier, safe to log and to put in a report.
    pub fn code(self) -> &'static str {
        match self {
            Reason::Unplugged => "unplugged",
            Reason::NoAnswer => "no-answer",
            Reason::DecodeErrors => "decode-errors",
            Reason::Slept => "slept",
            Reason::ModeChanged => "mode-changed",
            Reason::Io => "io",
        }
    }

    /// One sentence for the user.
    pub fn text(self) -> &'static str {
        match self {
            Reason::Unplugged => "The console was unplugged or restarted.",
            Reason::NoAnswer => "The console stopped answering.",
            Reason::DecodeErrors => "The console sent messages that could not be understood.",
            Reason::Slept => "The computer went to sleep.",
            Reason::ModeChanged => "The console switched to another USB mode.",
            Reason::Io => "The connection to the console was interrupted.",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.text())
    }
}

/// A session that is still open but can no longer be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stall {
    NoAnswer,
    DecodeErrors,
    Slept,
}

impl From<Stall> for Reason {
    fn from(stall: Stall) -> Self {
        match stall {
            Stall::NoAnswer => Reason::NoAnswer,
            Stall::DecodeErrors => Reason::DecodeErrors,
            Stall::Slept => Reason::Slept,
        }
    }
}

impl fmt::Display for Stall {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(&Reason::from(*self), f)
    }
}

/// Delay before the next attempt: doubles after each failure up to a cap, and starts again from
/// zero when the console is plugged or the connection succeeds.
#[derive(Clone, Debug)]
pub struct Backoff {
    first: Duration,
    cap: Duration,
    attempts: u32,
}

impl Backoff {
    pub fn new(first: Duration, cap: Duration) -> Self {
        Backoff { first, cap, attempts: 0 }
    }

    /// Delay to wait before the next attempt, then counts the attempt.
    pub fn next_delay(&mut self) -> Duration {
        let factor = 1u32 << self.attempts.min(16);
        self.attempts = self.attempts.saturating_add(1);
        self.first.saturating_mul(factor).min(self.cap)
    }

    pub fn reset(&mut self) {
        self.attempts = 0;
    }

    /// Failed attempts since the last reset.
    pub fn attempts(&self) -> u32 {
        self.attempts
    }
}

impl Default for Backoff {
    fn default() -> Self {
        Backoff::new(Duration::from_millis(500), Duration::from_secs(8))
    }
}

/// Two clocks: the monotonic one, which stops while the computer sleeps on most systems, and the
/// one that keeps counting. Their difference is the time spent asleep.
pub trait Clock: Send + Sync {
    fn now(&self) -> Instant;

    /// Time since an arbitrary origin, counting the time spent asleep.
    fn boot(&self) -> Duration;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn boot(&self) -> Duration {
        boot_time()
    }
}

/// Time since boot including suspend on Linux (`/proc/uptime`), wall clock elsewhere.
pub fn boot_time() -> Duration {
    #[cfg(target_os = "linux")]
    if let Some(up) = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|t| t.split_whitespace().next().and_then(|s| s.parse::<f64>().ok()))
        .filter(|s| s.is_finite() && *s >= 0.0)
    {
        return Duration::from_secs_f64(up);
    }
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default()
}

/// The watchdog reads the clocks at most this often.
const CHECK_EVERY: Duration = Duration::from_millis(250);

/// How long the watchdog waits before it doubts the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patience {
    /// Silence after which a harmless request is sent.
    pub idle_before_probe: Duration,
    /// Time allowed for the answer to that request.
    pub probe_deadline: Duration,
    /// Consecutive undecodable messages that make the session untrustworthy.
    pub decode_streak: usize,
    /// Difference between the two clocks that counts as a sleep.
    pub sleep_gap: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Patience {
            idle_before_probe: Duration::from_secs(4),
            probe_deadline: Duration::from_secs(4),
            decode_streak: 6,
            sleep_gap: Duration::from_secs(3),
        }
    }
}

impl Patience {
    /// Same limits, `factor` times longer, for moments when the console is busy with something
    /// else (storage transfer).
    pub fn relaxed(self, factor: u32) -> Self {
        Patience {
            idle_before_probe: self.idle_before_probe.saturating_mul(factor),
            probe_deadline: self.probe_deadline.saturating_mul(factor),
            ..self
        }
    }
}

/// What the watchdog wants done now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watch {
    Quiet,
    /// Send a harmless request and keep listening.
    Probe,
    Stall(Stall),
}

/// Notices a stalled console, a streak of decode errors and a sleeping computer.
pub struct Watchdog {
    patience: Patience,
    clock: Arc<dyn Clock>,
    last_heard: Instant,
    probe_sent: Option<Instant>,
    streak: usize,
    tick: (Instant, Duration),
    probes: u32,
    slept: bool,
}

impl Watchdog {
    pub fn new(patience: Patience, clock: Arc<dyn Clock>) -> Self {
        let now = clock.now();
        let boot = clock.boot();
        Watchdog {
            patience,
            clock,
            last_heard: now,
            probe_sent: None,
            streak: 0,
            tick: (now, boot),
            probes: 0,
            slept: false,
        }
    }

    pub fn patience(&self) -> Patience {
        self.patience
    }

    pub fn set_patience(&mut self, patience: Patience) {
        self.patience = patience;
    }

    /// A report arrived: the console is alive.
    pub fn heard(&mut self) {
        self.last_heard = self.clock.now();
        self.probe_sent = None;
    }

    /// A complete message was decoded (`true`) or refused (`false`).
    pub fn decoded(&mut self, ok: bool) {
        self.streak = if ok { 0 } else { self.streak + 1 };
    }

    pub fn streak(&self) -> usize {
        self.streak
    }

    /// Harmless requests sent because the console was silent.
    pub fn probes(&self) -> u32 {
        self.probes
    }

    /// True once a sleep of the computer was noticed.
    pub fn slept(&self) -> bool {
        self.slept
    }

    pub fn check(&mut self) -> Watch {
        if self.streak >= self.patience.decode_streak {
            return Watch::Stall(Stall::DecodeErrors);
        }
        let now = self.clock.now();
        if now.saturating_duration_since(self.tick.0) < CHECK_EVERY {
            return Watch::Quiet;
        }
        let boot = self.clock.boot();
        let awake = now.saturating_duration_since(self.tick.0);
        let passed = boot.saturating_sub(self.tick.1);
        self.tick = (now, boot);
        if passed > awake + self.patience.sleep_gap {
            self.slept = true;
            return Watch::Stall(Stall::Slept);
        }
        match self.probe_sent {
            Some(sent) if now.saturating_duration_since(sent) >= self.patience.probe_deadline => {
                Watch::Stall(Stall::NoAnswer)
            }
            Some(_) => Watch::Quiet,
            None if now.saturating_duration_since(self.last_heard) >= self.patience.idle_before_probe => {
                self.probe_sent = Some(now);
                self.probes += 1;
                Watch::Probe
            }
            None => Watch::Quiet,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake {
        origin: Instant,
        offsets: Mutex<(Duration, Duration)>,
    }

    impl Fake {
        fn new() -> Arc<Fake> {
            Arc::new(Fake { origin: Instant::now(), offsets: Mutex::new((Duration::ZERO, Duration::ZERO)) })
        }

        fn awake(&self, d: Duration) {
            if let Ok(mut o) = self.offsets.lock() {
                o.0 += d;
                o.1 += d;
            }
        }

        fn sleep(&self, d: Duration) {
            if let Ok(mut o) = self.offsets.lock() {
                o.1 += d;
            }
        }
    }

    impl Clock for Fake {
        fn now(&self) -> Instant {
            self.origin + self.offsets.lock().map(|o| o.0).unwrap_or_default()
        }

        fn boot(&self) -> Duration {
            Duration::from_secs(1000) + self.offsets.lock().map(|o| o.1).unwrap_or_default()
        }
    }

    const S: Duration = Duration::from_secs(1);

    fn dog(clock: &Arc<Fake>) -> Watchdog {
        Watchdog::new(Patience::default(), clock.clone())
    }

    #[test]
    fn backoff_doubles_up_to_the_cap_and_resets() {
        let mut b = Backoff::new(Duration::from_millis(500), Duration::from_secs(4));
        let delays: Vec<_> = (0..5).map(|_| b.next_delay()).collect();
        assert_eq!(
            delays,
            [500, 1000, 2000, 4000, 4000].map(Duration::from_millis),
            "first retry after half a second, capped at four seconds"
        );
        assert_eq!(b.attempts(), 5);
        b.reset();
        assert_eq!(b.attempts(), 0);
        assert_eq!(b.next_delay(), Duration::from_millis(500));
    }

    #[test]
    fn a_silent_console_is_probed_then_declared_stalled() {
        let clock = Fake::new();
        let mut w = dog(&clock);
        assert_eq!(w.check(), Watch::Quiet);
        clock.awake(3 * S);
        assert_eq!(w.check(), Watch::Quiet);
        clock.awake(2 * S);
        assert_eq!(w.check(), Watch::Probe);
        assert_eq!(w.check(), Watch::Quiet, "one probe at a time");
        clock.awake(3 * S);
        assert_eq!(w.check(), Watch::Quiet);
        clock.awake(2 * S);
        assert_eq!(w.check(), Watch::Stall(Stall::NoAnswer));
        assert_eq!(w.probes(), 1);
    }

    #[test]
    fn an_answer_clears_the_probe() {
        let clock = Fake::new();
        let mut w = dog(&clock);
        clock.awake(5 * S);
        assert_eq!(w.check(), Watch::Probe);
        w.heard();
        clock.awake(3 * S);
        assert_eq!(w.check(), Watch::Quiet);
        clock.awake(10 * S);
        assert_eq!(w.check(), Watch::Probe);
    }

    #[test]
    fn a_decode_error_streak_stalls_and_a_good_message_resets_it() {
        let clock = Fake::new();
        let mut w = dog(&clock);
        for _ in 0..5 {
            w.decoded(false);
        }
        assert_eq!(w.check(), Watch::Quiet);
        w.decoded(true);
        for _ in 0..5 {
            w.decoded(false);
        }
        assert_eq!(w.check(), Watch::Quiet);
        w.decoded(false);
        assert_eq!(w.check(), Watch::Stall(Stall::DecodeErrors));
    }

    #[test]
    fn time_that_only_the_boot_clock_counted_is_a_sleep() {
        let clock = Fake::new();
        let mut w = dog(&clock);
        clock.awake(S);
        assert_eq!(w.check(), Watch::Quiet);
        clock.sleep(2 * S);
        assert_eq!(w.check(), Watch::Quiet, "a short drift is not a sleep");
        clock.sleep(60 * S);
        clock.awake(Duration::from_millis(300));
        assert_eq!(w.check(), Watch::Stall(Stall::Slept));
        assert!(w.slept());
    }

    #[test]
    fn relaxed_patience_waits_longer() {
        let p = Patience::default().relaxed(4);
        assert_eq!(p.idle_before_probe, Duration::from_secs(16));
        assert_eq!(p.decode_streak, Patience::default().decode_streak);
    }

    #[test]
    fn boot_time_never_goes_backwards() {
        let a = boot_time();
        let b = boot_time();
        assert!(b >= a);
    }

    #[test]
    fn reasons_have_codes_and_text() {
        for r in [
            Reason::Unplugged,
            Reason::NoAnswer,
            Reason::DecodeErrors,
            Reason::Slept,
            Reason::ModeChanged,
            Reason::Io,
        ] {
            assert!(!r.code().is_empty() && r.text().ends_with('.'));
        }
        assert_eq!(Reason::from(Stall::Slept), Reason::Slept);
    }
}
