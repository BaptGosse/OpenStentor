//! What a software mix is: its channels and how each one is mixed.

use super::chain::Chain;
use crate::meters::Source;

/// The level that means "off", shown as minus infinity.
pub const FLOOR_DB: f32 = -90.0;
/// The most a channel can be raised.
pub const CEILING_DB: f32 = 10.0;
/// What the limiter keeps the mix under, in dBFS.
pub const LIMIT_DBFS: f32 = -1.0;
/// Longest name of a mix, in characters.
pub const LONGEST_NAME: usize = 40;
/// Most mixes one console keeps.
pub const MOST_MIXES: usize = 16;

/// Longest delay of a mix, in milliseconds.
pub const LONGEST_DELAY_MS: u16 = 500;
/// How far a tone control goes either way, in dB.
pub const TONE_RANGE_DB: f32 = 12.0;
/// The most a channel can be trimmed either way, in dB.
pub const TRIM_RANGE_DB: f32 = 24.0;

/// What is done to the sound of one channel before the fader.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fx {
    /// Cuts the rumble under 80 Hz.
    pub hpf: bool,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
    /// Evens the level out.
    pub comp: bool,
}

impl Fx {
    pub fn clamped(mut self) -> Fx {
        let tone = |v: f32| if v.is_finite() { v.clamp(-TONE_RANGE_DB, TONE_RANGE_DB) } else { 0.0 };
        (self.low_db, self.mid_db, self.high_db) = (tone(self.low_db), tone(self.mid_db), tone(self.high_db));
        self
    }

    /// True when nothing is done.
    pub fn is_flat(&self) -> bool {
        *self == Fx::default()
    }
}

/// One console channel in a mix.
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub source: Source,
    pub in_mix: bool,
    pub mute: bool,
    /// From [`FLOOR_DB`] (off) to [`CEILING_DB`].
    pub level_db: f32,
    /// From -1 (left) to 1 (right).
    pub pan: f32,
    /// A gain before the effects, in dB.
    pub trim_db: f32,
    pub fx: Fx,
    /// Goes around the effects of the mix and is added after them, such as pads next to cleaned voices.
    pub around: bool,
}

impl Strip {
    /// A channel at 0 dB, centred, in the mix unless it is the console's own main mix.
    pub fn new(source: Source) -> Strip {
        Strip {
            source,
            in_mix: source != Source::MainMix,
            mute: false,
            level_db: 0.0,
            pan: 0.0,
            trim_db: 0.0,
            fx: Fx::default(),
            around: false,
        }
    }

    /// Brings every value back into its range.
    pub fn clamped(mut self) -> Strip {
        self.level_db =
            if self.level_db.is_finite() { self.level_db.clamp(FLOOR_DB, CEILING_DB) } else { 0.0 };
        self.pan = if self.pan.is_finite() { self.pan.clamp(-1.0, 1.0) } else { 0.0 };
        self.trim_db =
            if self.trim_db.is_finite() { self.trim_db.clamp(-TRIM_RANGE_DB, TRIM_RANGE_DB) } else { 0.0 };
        self.fx = self.fx.clamped();
        self
    }
}

/// A mix made by OpenStentor.
#[derive(Clone, Debug, PartialEq)]
pub struct Mix {
    /// Kept for as long as the mix exists; the outputs name the mix by it.
    pub id: u16,
    pub name: String,
    pub stereo: bool,
    /// Keeps the sum under [`LIMIT_DBFS`].
    pub limiter: bool,
    /// Offered to other software as a source of its own.
    pub offer: bool,
    /// The fader of the whole mix, from [`FLOOR_DB`] to [`CEILING_DB`].
    pub master_db: f32,
    /// Holds the whole mix back, in milliseconds, to line it up with a picture.
    pub delay_ms: u16,
    /// The effects on the sum of the channels, before the fader of the mix.
    pub chain: Chain,
    pub strips: Vec<Strip>,
}

/// A name of one line, not too long.
pub fn clean_name(text: &str) -> String {
    let one: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    one.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(LONGEST_NAME)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The factor of a level in dB: 1 at 0 dB, nothing at or under [`FLOOR_DB`].
pub fn gain(db: f32) -> f32 {
    if db <= FLOOR_DB { 0.0 } else { 10f32.powf(db.min(CEILING_DB) / 20.0) }
}

/// The level in dB of a factor, [`FLOOR_DB`] for silence.
pub fn decibels(gain: f32) -> f32 {
    if gain <= 0.0 { FLOOR_DB } else { (20.0 * gain.log10()).max(FLOOR_DB) }
}

impl Mix {
    pub fn new(id: u16, name: &str, sources: &[Source]) -> Mix {
        Mix {
            id,
            name: clean_name(name),
            stereo: true,
            limiter: true,
            offer: false,
            master_db: 0.0,
            delay_ms: 0,
            chain: Chain::default(),
            strips: sources.iter().map(|s| Strip::new(*s)).collect(),
        }
    }

    /// The channels the mix reads: all of its strips, in or out, so that putting a channel in or
    /// out never changes what is captured and the outputs keep running.
    pub fn channel_set(&self) -> crate::lan::bus::ChannelSet {
        crate::lan::bus::ChannelSet(self.strips.iter().map(|s| s.source).collect())
    }

    /// The channels that make a sound: in the mix, not muted and not at the floor.
    pub fn heard(&self) -> Vec<Source> {
        self.strips
            .iter()
            .filter(|s| s.in_mix && !s.mute && s.level_db > FLOOR_DB)
            .map(|s| s.source)
            .collect()
    }

    /// Brings the master, the delay and the effects back into range.
    pub fn clamped(mut self) -> Mix {
        self.master_db =
            if self.master_db.is_finite() { self.master_db.clamp(FLOOR_DB, CEILING_DB) } else { 0.0 };
        self.delay_ms = self.delay_ms.min(LONGEST_DELAY_MS);
        self.chain = self.chain.clamped();
        self
    }

    pub fn strip_mut(&mut self, source: Source) -> Option<&mut Strip> {
        self.strips.iter_mut().find(|s| s.source == source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gain_law_is_decibels_with_an_off_position() {
        assert!((gain(0.0) - 1.0).abs() < 1e-6);
        assert!((gain(-6.0206) - 0.5).abs() < 1e-4);
        assert!((gain(6.0206) - 2.0).abs() < 1e-3);
        assert_eq!(gain(FLOOR_DB), 0.0);
        assert_eq!(gain(f32::NEG_INFINITY), 0.0);
        assert!((gain(40.0) - gain(CEILING_DB)).abs() < 1e-6);
        assert_eq!(decibels(0.0), FLOOR_DB);
        assert!((decibels(gain(-12.0)) + 12.0).abs() < 1e-3);
    }

    #[test]
    fn a_new_mix_has_every_channel_and_leaves_the_console_main_mix_out() {
        let mix = Mix::new(1, "  Radio\nmix ", &[Source::MainMix, Source::Fader(1), Source::Combo(2)]);
        assert_eq!(mix.name, "Radio mix");
        assert_eq!(mix.strips.len(), 3);
        assert!(!mix.strips[0].in_mix && mix.strips[1].in_mix && mix.strips[2].in_mix);
        assert!(mix.stereo && mix.limiter && !mix.offer);
    }

    #[test]
    fn the_channel_set_holds_every_strip_so_that_switching_one_off_restarts_nothing() {
        let mut mix = Mix::new(1, "A", &[Source::MainMix, Source::Fader(1), Source::Fader(2)]);
        let before = mix.channel_set();
        mix.strip_mut(Source::Fader(2)).expect("strip").in_mix = false;
        mix.strip_mut(Source::Fader(1)).expect("strip").mute = true;
        assert_eq!(mix.channel_set(), before);
        assert_eq!(before.0, [Source::MainMix, Source::Fader(1), Source::Fader(2)]);
        assert!(mix.heard().is_empty());
    }

    #[test]
    fn heard_channels_are_those_in_the_mix_that_make_a_sound() {
        let mut mix =
            Mix::new(1, "A", &[Source::Fader(1), Source::Fader(2), Source::Fader(3), Source::Fader(4)]);
        mix.strips[1].mute = true;
        mix.strips[2].in_mix = false;
        mix.strips[3].level_db = FLOOR_DB;
        assert_eq!(mix.heard(), [Source::Fader(1)]);
    }

    #[test]
    fn values_out_of_range_come_back_into_it() {
        let strip = Strip { level_db: 40.0, pan: -3.0, ..Strip::new(Source::Fader(1)) }.clamped();
        assert_eq!((strip.level_db, strip.pan), (CEILING_DB, -1.0));
        let strip =
            Strip { level_db: f32::NAN, pan: f32::INFINITY, ..Strip::new(Source::Fader(1)) }.clamped();
        assert_eq!((strip.level_db, strip.pan), (0.0, 0.0));
        let strip = Strip {
            trim_db: 99.0,
            fx: Fx { low_db: -40.0, high_db: f32::NAN, ..Fx::default() },
            ..Strip::new(Source::Fader(1))
        }
        .clamped();
        assert_eq!((strip.trim_db, strip.fx.low_db, strip.fx.high_db), (TRIM_RANGE_DB, -TONE_RANGE_DB, 0.0));
        let mix = Mix { master_db: 50.0, delay_ms: 9000, ..Mix::new(1, "A", &[]) }.clamped();
        assert_eq!((mix.master_db, mix.delay_ms), (CEILING_DB, LONGEST_DELAY_MS));
    }

    #[test]
    fn a_new_strip_has_flat_effects() {
        assert!(Strip::new(Source::Fader(1)).fx.is_flat());
        assert!(!Fx { comp: true, ..Fx::default() }.is_flat());
    }
}
