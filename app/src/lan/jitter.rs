//! A small buffer that evens out the arrival of packets before they are played.

use std::collections::VecDeque;

/// Packets this far from the one expected are taken for a stream that restarted.
const RESTART: i32 = 32;

/// Interleaved samples waiting to be played. Sound starts once `target` frames are there; a gap in
/// the counters is filled with silence; the oldest sound goes when more than `max` frames wait.
pub struct Jitter {
    queue: VecDeque<f32>,
    channels: usize,
    target: usize,
    max: usize,
    expected: Option<u32>,
    playing: bool,
    pub lost: u64,
    pub late: u64,
    pub trimmed: u64,
    pub underruns: u64,
}

impl Jitter {
    /// `target` and `max` are in frames (samples per channel).
    pub fn new(channels: usize, target: usize, max: usize) -> Jitter {
        Jitter {
            queue: VecDeque::new(),
            channels: channels.max(1),
            target,
            max: max.max(target),
            expected: None,
            playing: false,
            lost: 0,
            late: 0,
            trimmed: 0,
            underruns: 0,
        }
    }

    pub fn frames(&self) -> usize {
        self.queue.len() / self.channels
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    fn restart(&mut self, counter: u32) {
        self.queue.clear();
        self.playing = false;
        self.expected = Some(counter);
    }

    /// Takes the samples of the packet numbered `counter`. Returns whether they were kept.
    pub fn push(&mut self, counter: u32, samples: &[f32]) -> bool {
        let expected = *self.expected.get_or_insert(counter);
        let gap = counter.wrapping_sub(expected) as i32;
        if gap < 0 {
            if gap > -RESTART {
                self.late += 1;
                return false;
            }
            self.restart(counter);
        } else if gap > RESTART {
            self.restart(counter);
        } else if gap > 0 {
            self.lost += gap as u64;
            self.queue.extend(std::iter::repeat_n(0.0, samples.len() * gap as usize));
        }
        self.queue.extend(samples.iter().copied());
        self.expected = Some(counter.wrapping_add(1));
        if self.frames() > self.max {
            let drop = self.frames() - self.target;
            self.trimmed += drop as u64;
            self.queue.drain(..drop * self.channels);
        }
        true
    }

    /// Fills `out` (whole frames) with sound, or with silence while waiting or running dry.
    /// Returns whether any sound was played.
    pub fn pull(&mut self, out: &mut [f32]) -> bool {
        if !self.playing {
            if self.frames() >= self.target {
                self.playing = true;
            } else {
                out.fill(0.0);
                return false;
            }
        }
        if self.queue.len() < out.len() {
            let have = self.queue.len();
            for (slot, s) in out.iter_mut().zip(self.queue.drain(..)) {
                *slot = s;
            }
            out[have..].fill(0.0);
            self.underruns += 1;
            self.playing = false;
            return have > 0;
        }
        let wanted = out.len();
        for (slot, s) in out.iter_mut().zip(self.queue.drain(..wanted)) {
            *slot = s;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(value: f32) -> Vec<f32> {
        vec![value; 8]
    }

    #[test]
    fn nothing_plays_before_the_target_is_reached() {
        let mut jitter = Jitter::new(2, 8, 64);
        jitter.push(0, &packet(0.5));
        let mut out = [1.0; 4];
        assert!(!jitter.pull(&mut out));
        assert_eq!(out, [0.0; 4]);
        jitter.push(1, &packet(0.5));
        assert!(jitter.pull(&mut out));
        assert_eq!(out, [0.5; 4]);
    }

    #[test]
    fn a_missing_packet_becomes_silence() {
        let mut jitter = Jitter::new(2, 4, 64);
        jitter.push(0, &packet(0.5));
        jitter.push(2, &packet(0.5));
        assert_eq!(jitter.lost, 1);
        assert_eq!(jitter.frames(), 12);
        let mut out = [9.0; 24];
        assert!(jitter.pull(&mut out));
        assert_eq!(&out[8..16], &[0.0; 8]);
        assert_eq!(&out[16..], &[0.5; 8]);
    }

    #[test]
    fn a_late_or_repeated_packet_is_dropped() {
        let mut jitter = Jitter::new(2, 4, 64);
        assert!(jitter.push(5, &packet(0.5)));
        assert!(jitter.push(6, &packet(0.5)));
        assert!(!jitter.push(5, &packet(0.5)));
        assert!(!jitter.push(6, &packet(0.5)));
        assert_eq!(jitter.late, 2);
        assert_eq!(jitter.frames(), 8);
    }

    #[test]
    fn a_stream_that_restarts_is_followed() {
        let mut jitter = Jitter::new(2, 4, 64);
        jitter.push(5000, &packet(0.5));
        assert!(jitter.push(3, &packet(0.25)));
        assert_eq!(jitter.frames(), 4);
        assert!(jitter.push(4, &packet(0.25)));
        assert!(jitter.push(500, &packet(0.1)));
        assert_eq!(jitter.frames(), 4);
    }

    #[test]
    fn counters_wrap() {
        let mut jitter = Jitter::new(2, 4, 64);
        assert!(jitter.push(u32::MAX, &packet(0.5)));
        assert!(jitter.push(0, &packet(0.5)));
        assert_eq!((jitter.lost, jitter.late), (0, 0));
    }

    #[test]
    fn running_dry_waits_for_the_target_again() {
        let mut jitter = Jitter::new(2, 4, 64);
        jitter.push(0, &packet(0.5));
        let mut out = [0.0; 12];
        assert!(jitter.pull(&mut out));
        assert_eq!(&out[8..], &[0.0; 4]);
        assert_eq!(jitter.underruns, 1);
        assert!(!jitter.is_playing());
        let mut next = [1.0; 2];
        assert!(!jitter.pull(&mut next));
    }

    #[test]
    fn too_much_waiting_sound_is_trimmed_to_the_target() {
        let mut jitter = Jitter::new(2, 8, 16);
        for i in 0..6 {
            jitter.push(i, &packet(0.5));
        }
        assert!(jitter.frames() <= 16);
        assert!(jitter.trimmed > 0);
        assert!(jitter.frames() >= 8);
    }
}
