//! The page "Mixes on this computer" as a list of lines, and the checks of what the person changes.
//!
//! The page draws any line from its kind, as it does for the network outputs. Simple mode has
//! what the general public knows: in or out, and a level. Advanced adds the mute, the pan, the
//! exact level in dB, mono or stereo, the limiter and the offer to other software.

use openstentor_i18n::tr;

use super::model::{
    CEILING_DB, FLOOR_DB, LIMIT_DBFS, LONGEST_DELAY_MS, MOST_MIXES, Mix, Strip, TONE_RANGE_DB, TRIM_RANGE_DB,
};
use super::registry::{Live, Registry};
use crate::lan::rows::Change;
use crate::meters::{self, CaptureKind, Source};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Heading,
    Switch,
    Choice,
    Text,
    Number,
    Action,
    Note,
    /// A slider: `min`, `max` and `value` count in 1/`current` of the unit; `text` is the reading.
    Slider,
    /// A level meter: `value` from 0 to 1000.
    Meter,
}

impl Kind {
    /// The number the page uses for the kind.
    pub fn code(self) -> i32 {
        match self {
            Kind::Heading => 0,
            Kind::Switch => 1,
            Kind::Choice => 2,
            Kind::Text => 3,
            Kind::Number => 4,
            Kind::Action => 6,
            Kind::Note => 8,
            Kind::Slider => 9,
            Kind::Meter => 10,
        }
    }
}

/// One line of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub key: String,
    pub kind: Kind,
    pub label: String,
    pub tip: String,
    pub checked: bool,
    pub text: String,
    pub choices: Vec<String>,
    pub current: i32,
    pub min: i32,
    pub max: i32,
    pub value: i32,
}

impl Line {
    fn new(key: impl Into<String>, kind: Kind, label: String) -> Line {
        Line {
            key: key.into(),
            kind,
            label,
            tip: String::new(),
            checked: false,
            text: String::new(),
            choices: Vec::new(),
            current: -1,
            min: 0,
            max: 0,
            value: 0,
        }
    }

    fn tip(mut self, tip: String) -> Line {
        self.tip = tip;
        self
    }
}

/// How much of a 60 dB meter a peak fills, from 0 to 1000.
pub fn meter_value(peak: f32) -> i32 {
    if peak <= 0.0 {
        return 0;
    }
    (((20.0 * peak.log10() + 60.0) / 60.0).clamp(0.0, 1.0) * 1000.0).round() as i32
}

/// A level as the page reads it.
pub fn level_text(db: f32) -> String {
    if db <= FLOOR_DB { tr!("Off") } else { tr!("{db} dB", db = format!("{db:+.1}")) }
}

/// What the lines of the channels of one mix depend on.
struct Shown<'a> {
    mix: &'a Mix,
    live: &'a Live,
    advanced: bool,
    listen: bool,
}

fn strip_lines(out: &mut Vec<Line>, i: usize, strip: &Strip, name: String, shown: &Shown) {
    let Shown { mix, live, advanced, listen } = *shown;
    out.push(Line::new(format!("mix.s{i}.heading"), Kind::Heading, name));
    let mut on = Line::new(format!("mix.s{i}.in"), Kind::Switch, tr!("In the mix"));
    on.checked = strip.in_mix;
    out.push(on);
    if !strip.in_mix {
        return;
    }
    let mut level = Line::new(format!("mix.s{i}.level"), Kind::Slider, tr!("Level"));
    (level.min, level.max, level.current) = (FLOOR_DB as i32 * 10, CEILING_DB as i32 * 10, 10);
    level.value = (strip.level_db * 10.0).round() as i32;
    level.text = level_text(strip.level_db);
    out.push(level);
    if listen {
        let mut meter = Line::new(format!("mix.s{i}.meter"), Kind::Meter, tr!("Level of this channel"));
        meter.value = meter_value(live.meters.strip(strip.source));
        out.push(meter);
    }
    if !advanced {
        return;
    }
    let mut mute = Line::new(format!("mix.s{i}.mute"), Kind::Switch, tr!("Mute"));
    mute.checked = strip.mute;
    out.push(mute);
    if mix.stereo {
        let mut pan = Line::new(format!("mix.s{i}.pan"), Kind::Slider, tr!("Pan"));
        (pan.min, pan.max, pan.current, pan.value) = (-100, 100, 100, (strip.pan * 100.0).round() as i32);
        pan.text = match pan.value {
            0 => tr!("Centre"),
            v if v < 0 => tr!("{n} % left", n = -v),
            v => tr!("{n} % right", n = v),
        };
        out.push(pan);
    }
    let mut exact = Line::new(format!("mix.s{i}.db"), Kind::Text, tr!("Exact level (dB)"));
    exact.text = if strip.level_db <= FLOOR_DB { "-inf".into() } else { format!("{:.1}", strip.level_db) };
    out.push(exact);
}

/// The lines of the page. `listen` adds the meters.
pub fn lines(registry: &Registry, advanced: bool, listen: bool) -> Vec<Line> {
    let mut out = vec![
        Line::new("mix.heading", Kind::Heading, tr!("Mixes on this computer")).tip(tr!(
            "Mixes that OpenStentor makes from the channels of the console, to choose exactly what an output sends, even leaving channels out. They are not the Mixes page of the console: nothing is written to the console."
        )),
    ];
    let list = registry.list();
    let Some(selected) = registry.selected().and_then(|id| registry.get(id)) else {
        out.push(Line::new("mix.none", Kind::Note, tr!("No mix yet.")));
        out.push(Line::new("mix.new", Kind::Action, tr!("Add a mix")));
        return out;
    };
    let mix = selected.mix();
    let mut pick = Line::new("mix.select", Kind::Choice, tr!("Mix"));
    pick.choices = list.iter().map(|(_, name)| name.clone()).collect();
    pick.current = list.iter().position(|(id, _)| *id == mix.id).map_or(0, |p| p as i32);
    out.push(pick);
    if list.len() < MOST_MIXES {
        out.push(Line::new("mix.new", Kind::Action, tr!("Add a mix")));
    }
    let mut name = Line::new("mix.name", Kind::Text, tr!("Name"));
    name.text = mix.name.clone();
    out.push(name);
    let mut levels = Line::new("mix.listen", Kind::Switch, tr!("Show levels"));
    levels.checked = listen;
    levels.tip = tr!("Reads the sound of the console on this computer while you adjust the mix.");
    out.push(levels);
    if listen {
        let mut meter = Line::new("mix.meter", Kind::Meter, tr!("Level of the mix"));
        meter.value = meter_value(selected.meters.out());
        out.push(meter);
    }
    if advanced {
        let mut shape = Line::new("mix.stereo", Kind::Choice, tr!("Output"));
        shape.choices = vec![tr!("Stereo"), tr!("Mono")];
        shape.current = i32::from(!mix.stereo);
        shape.tip = tr!("Changing between mono and stereo restarts the outputs that send this mix.");
        out.push(shape);
        let mut limiter =
            Line::new("mix.limiter", Kind::Switch, tr!("Limiter at {db} dBFS", db = LIMIT_DBFS));
        limiter.checked = mix.limiter;
        limiter.tip = tr!("Keeps the mix from clipping when many channels add up.");
        out.push(limiter);
        let mut offer = Line::new("mix.offer", Kind::Switch, tr!("Offer to other software"));
        offer.checked = mix.offer;
        offer.tip = tr!(
            "Other programs list it as a microphone named after the mix. The Computer page, Virtual channels, tells how it goes."
        );
        out.push(offer);
    }
    for (i, strip) in mix.strips.iter().enumerate() {
        let shown = Shown { mix: &mix, live: &selected, advanced, listen };
        strip_lines(&mut out, i, strip, registry.channel_name(strip.source), &shown);
    }
    out.push(Line::new("mix.delete", Kind::Action, tr!("Delete this mix")));
    out
}

/// What a change leaves to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Only the sound changed: the lists stay as they are.
    Sound,
    /// A mix was made, deleted, renamed or offered: what lists the mixes is made again.
    Lists,
}

/// The channels of the console's multitrack sound device, when it is there.
pub fn multitrack_sources() -> Option<Vec<Source>> {
    let capture = crate::channel_sources::pick(meters::find_captures().ok()?, |_| true)?;
    Some(capture.tracks().into_iter().map(|t| t.source).collect())
}

/// The channels a new mix is made of: those of the console's multitrack, or of a Pro II when none is
/// there.
pub fn console_sources() -> Vec<Source> {
    multitrack_sources().unwrap_or_else(|| {
        meters::tracks_for(CaptureKind::Multitrack, 20, None).into_iter().map(|t| t.source).collect()
    })
}

/// A level typed in dB: `-6.5`, `-6,5`, `+3`, or `off`.
pub fn parse_db(text: &str) -> Result<f32, String> {
    let t = text.trim().replace(',', ".").replace('\u{2212}', "-");
    let lower = t.to_lowercase();
    if matches!(lower.as_str(), "off" | "-inf" | "-∞" | "inf" | "") {
        return Ok(FLOOR_DB);
    }
    let words = || {
        tr!(
            "Type a level in dB from {low} to +{high}, or off",
            low = FLOOR_DB as i32,
            high = CEILING_DB as i32
        )
    };
    let value: f32 = lower.trim_start_matches('+').parse().map_err(|_| words())?;
    if !value.is_finite() || !(FLOOR_DB..=CEILING_DB).contains(&value) {
        return Err(words());
    }
    Ok(value)
}

fn strip_index(key: &str) -> Option<(usize, &str)> {
    let rest = key.strip_prefix("mix.s")?;
    let (n, field) = rest.split_once('.')?;
    Some((n.parse().ok()?, field))
}

/// Applies a change of a line to the mixes, after checking it. The error is a plain message for the
/// line.
pub fn change(
    registry: &Registry,
    sources: &dyn Fn() -> Vec<Source>,
    key: &str,
    change: Change,
) -> Result<Outcome, String> {
    use Change::{Choice, Number, Press, Switch, Text};
    let current = registry.selected();
    let on = |f: &dyn Fn(&mut Mix)| -> Result<Outcome, String> {
        let id = current.ok_or_else(|| tr!("Add a mix first"))?;
        registry.edit(id, |m| f(m)).map(|()| Outcome::Sound)
    };
    let lists = |r: Result<Outcome, String>| r.map(|_| Outcome::Lists);
    match (key, change) {
        ("mix.new", Press) => registry.create("", &sources()).map(|_| Outcome::Lists),
        ("mix.delete", Press) => {
            let id = current.ok_or_else(|| tr!("Add a mix first"))?;
            registry.remove(id).map(|()| Outcome::Lists)
        }
        ("mix.select", Choice(i)) => {
            let (id, _) = registry.list().get(i).cloned().ok_or_else(|| tr!("Not a choice"))?;
            registry.select(id);
            Ok(Outcome::Lists)
        }
        ("mix.name", Text(t)) => {
            let id = current.ok_or_else(|| tr!("Add a mix first"))?;
            registry.edit(id, |m| m.name = t).map(|()| Outcome::Lists)
        }
        ("mix.stereo", Choice(i)) => lists(on(&|m: &mut Mix| m.stereo = i == 0)),
        ("mix.limiter", Switch(v)) => on(&|m: &mut Mix| m.limiter = v),
        ("mix.offer", Switch(v)) => lists(on(&|m: &mut Mix| m.offer = v)),
        ("mix.master", Number(n)) => {
            let db = (n as f32 / 10.0).clamp(FLOOR_DB, CEILING_DB);
            on(&|m: &mut Mix| m.master_db = db)
        }
        ("mix.delay", Number(n)) => {
            let ms = n.clamp(0, i64::from(LONGEST_DELAY_MS)) as u16;
            on(&|m: &mut Mix| m.delay_ms = ms)
        }
        ("mix.dup", Press) => {
            let id = current.ok_or_else(|| tr!("Add a mix first"))?;
            super::desk::duplicate(registry, id).map(|_| Outcome::Lists)
        }
        (key, change) => {
            let (i, field) = strip_index(key).ok_or_else(|| tr!("Not a choice"))?;
            let id = current.ok_or_else(|| tr!("Add a mix first"))?;
            let live = registry.get(id).ok_or_else(|| tr!("Add a mix first"))?;
            if i >= live.mix().strips.len() {
                return Err(tr!("Not a choice"));
            }
            let set: Box<dyn Fn(&mut Strip)> = match (field, change) {
                ("in", Switch(v)) => Box::new(move |s: &mut Strip| s.in_mix = v),
                ("mute", Switch(v)) => Box::new(move |s: &mut Strip| s.mute = v),
                ("level", Number(n)) => {
                    let db = (n as f32 / 10.0).clamp(FLOOR_DB, CEILING_DB);
                    Box::new(move |s: &mut Strip| s.level_db = db)
                }
                ("trim", Number(n)) => {
                    let db = (n as f32 / 10.0).clamp(-TRIM_RANGE_DB, TRIM_RANGE_DB);
                    Box::new(move |s: &mut Strip| s.trim_db = db)
                }
                ("hpf", Switch(v)) => Box::new(move |s: &mut Strip| s.fx.hpf = v),
                ("comp", Switch(v)) => Box::new(move |s: &mut Strip| s.fx.comp = v),
                ("low", Number(n)) => {
                    let db = (n as f32 / 10.0).clamp(-TONE_RANGE_DB, TONE_RANGE_DB);
                    Box::new(move |s: &mut Strip| s.fx.low_db = db)
                }
                ("mid", Number(n)) => {
                    let db = (n as f32 / 10.0).clamp(-TONE_RANGE_DB, TONE_RANGE_DB);
                    Box::new(move |s: &mut Strip| s.fx.mid_db = db)
                }
                ("high", Number(n)) => {
                    let db = (n as f32 / 10.0).clamp(-TONE_RANGE_DB, TONE_RANGE_DB);
                    Box::new(move |s: &mut Strip| s.fx.high_db = db)
                }
                ("pan", Number(n)) => {
                    let pan = (n as f32 / 100.0).clamp(-1.0, 1.0);
                    Box::new(move |s: &mut Strip| s.pan = pan)
                }
                ("db", Text(t)) => {
                    let db = parse_db(&t)?;
                    Box::new(move |s: &mut Strip| s.level_db = db)
                }
                _ => return Err(tr!("Not a choice")),
            };
            registry.edit(id, |m| set(&mut m.strips[i])).map(|()| Outcome::Sound)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: [Source; 3] = [Source::MainMix, Source::Fader(1), Source::Combo(2)];

    fn sources() -> Vec<Source> {
        SOURCES.to_vec()
    }

    fn keys(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|l| l.key.as_str()).collect()
    }

    fn registry() -> Registry {
        let registry = Registry::new();
        registry.create("Radio mix", &SOURCES).expect("made");
        registry
    }

    #[test]
    fn without_a_mix_the_page_offers_to_make_one_and_says_it_is_not_the_consoles_page() {
        let lines = lines(&Registry::new(), false, true);
        assert_eq!(keys(&lines), ["mix.heading", "mix.none", "mix.new"]);
        assert!(lines[0].tip.contains("not the Mixes page of the console"));
    }

    #[test]
    fn simple_mode_has_in_or_out_and_a_level_for_each_channel() {
        let registry = registry();
        let lines = lines(&registry, false, false);
        let keys = keys(&lines);
        assert!(keys.contains(&"mix.s1.in") && keys.contains(&"mix.s1.level"));
        assert!(!keys.iter().any(|k| k.ends_with(".pan") || k.ends_with(".mute") || k.ends_with(".db")));
        assert!(
            !keys.contains(&"mix.stereo") && !keys.contains(&"mix.limiter") && !keys.contains(&"mix.offer")
        );
        assert!(
            keys.contains(&"mix.s0.in") && !keys.contains(&"mix.s0.level"),
            "the console main mix starts out"
        );
    }

    #[test]
    fn advanced_mode_adds_the_pan_the_mute_the_exact_level_and_the_shape_of_the_mix() {
        let registry = registry();
        let keys: Vec<String> = lines(&registry, true, true).into_iter().map(|l| l.key).collect();
        for key in [
            "mix.stereo",
            "mix.limiter",
            "mix.offer",
            "mix.meter",
            "mix.s1.pan",
            "mix.s1.mute",
            "mix.s1.db",
            "mix.s1.meter",
        ] {
            assert!(keys.iter().any(|k| k == key), "{key}");
        }
        let id = registry.selected().expect("selected");
        registry.edit(id, |m| m.stereo = false).expect("edited");
        assert!(
            !lines(&registry, true, true).iter().any(|l| l.key.ends_with(".pan")),
            "a mono mix has no pan"
        );
    }

    #[test]
    fn a_level_is_in_tenths_of_a_decibel_from_off_to_plus_10() {
        let registry = registry();
        change(&registry, &sources, "mix.s1.level", Change::Number(-65)).expect("changed");
        let line =
            lines(&registry, false, false).into_iter().find(|l| l.key == "mix.s1.level").expect("line");
        assert_eq!((line.min, line.max, line.value, line.current), (-900, 100, -65, 10));
        assert!(line.text.contains("-6.5"));
        change(&registry, &sources, "mix.s1.level", Change::Number(5000)).expect("changed");
        let id = registry.selected().expect("selected");
        assert_eq!(registry.get(id).expect("live").mix().strips[1].level_db, CEILING_DB);
        change(&registry, &sources, "mix.s1.level", Change::Number(-900)).expect("changed");
        assert_eq!(level_text(FLOOR_DB), "Off");
    }

    #[test]
    fn an_exact_level_can_be_typed_in_several_ways_and_a_wrong_one_is_refused() {
        assert_eq!(parse_db("-6.5"), Ok(-6.5));
        assert_eq!(parse_db(" -6,5 "), Ok(-6.5));
        assert_eq!(parse_db("+3"), Ok(3.0));
        assert_eq!(parse_db("\u{2212}12"), Ok(-12.0));
        assert_eq!(parse_db("off"), Ok(FLOOR_DB));
        assert_eq!(parse_db("-inf"), Ok(FLOOR_DB));
        assert!(
            parse_db("11").is_err()
                && parse_db("-91").is_err()
                && parse_db("loud").is_err()
                && parse_db("NaN").is_err()
        );
        let registry = registry();
        assert!(change(&registry, &sources, "mix.s1.db", Change::Text("12".into())).is_err());
        change(&registry, &sources, "mix.s1.db", Change::Text("-3".into())).expect("changed");
        let id = registry.selected().expect("selected");
        assert_eq!(registry.get(id).expect("live").mix().strips[1].level_db, -3.0);
    }

    #[test]
    fn switches_pan_and_the_shape_of_the_mix_change_the_mix() {
        let registry = registry();
        let id = registry.selected().expect("selected");
        let mix = || registry.get(id).expect("live").mix();
        assert_eq!(change(&registry, &sources, "mix.s1.in", Change::Switch(false)), Ok(Outcome::Sound));
        assert!(!mix().strips[1].in_mix);
        change(&registry, &sources, "mix.s2.mute", Change::Switch(true)).expect("changed");
        assert!(mix().strips[2].mute);
        change(&registry, &sources, "mix.s2.pan", Change::Number(-40)).expect("changed");
        assert_eq!(mix().strips[2].pan, -0.4);
        assert_eq!(change(&registry, &sources, "mix.stereo", Change::Choice(1)), Ok(Outcome::Lists));
        assert!(!mix().stereo);
        change(&registry, &sources, "mix.limiter", Change::Switch(false)).expect("changed");
        assert!(!mix().limiter);
        assert_eq!(change(&registry, &sources, "mix.offer", Change::Switch(true)), Ok(Outcome::Lists));
        assert!(mix().offer);
    }

    #[test]
    fn the_effects_the_master_and_the_delay_change_the_mix() {
        let registry = registry();
        let id = registry.selected().expect("selected");
        let mix = || registry.get(id).expect("live").mix();
        change(&registry, &sources, "mix.s1.trim", Change::Number(45)).expect("changed");
        change(&registry, &sources, "mix.s1.hpf", Change::Switch(true)).expect("changed");
        change(&registry, &sources, "mix.s1.comp", Change::Switch(true)).expect("changed");
        change(&registry, &sources, "mix.s1.low", Change::Number(-30)).expect("changed");
        change(&registry, &sources, "mix.s1.mid", Change::Number(20)).expect("changed");
        change(&registry, &sources, "mix.s1.high", Change::Number(999)).expect("changed");
        let strip = mix().strips[1].clone();
        assert_eq!(strip.trim_db, 4.5);
        assert!(strip.fx.hpf && strip.fx.comp);
        assert_eq!((strip.fx.low_db, strip.fx.mid_db, strip.fx.high_db), (-3.0, 2.0, 12.0));
        change(&registry, &sources, "mix.master", Change::Number(-60)).expect("changed");
        change(&registry, &sources, "mix.delay", Change::Number(99_999)).expect("changed");
        assert_eq!((mix().master_db, mix().delay_ms), (-6.0, LONGEST_DELAY_MS));
    }

    #[test]
    fn mixes_are_added_chosen_renamed_and_deleted() {
        let registry = Registry::new();
        assert_eq!(change(&registry, &sources, "mix.new", Change::Press), Ok(Outcome::Lists));
        change(&registry, &sources, "mix.name", Change::Text("Intercom".into())).expect("renamed");
        change(&registry, &sources, "mix.new", Change::Press).expect("made");
        let names: Vec<String> = registry.list().into_iter().map(|(_, n)| n).collect();
        assert_eq!(names, ["Intercom", "Mix 2"]);
        change(&registry, &sources, "mix.select", Change::Choice(0)).expect("chosen");
        assert_eq!(lines(&registry, false, false)[1].current, 0);
        assert!(change(&registry, &sources, "mix.select", Change::Choice(9)).is_err());
        assert!(change(&registry, &sources, "mix.name", Change::Text("  ".into())).is_err());
        change(&registry, &sources, "mix.delete", Change::Press).expect("deleted");
        assert_eq!(registry.list().len(), 1);
    }

    #[test]
    fn a_change_without_a_mix_or_of_a_channel_that_is_not_there_is_refused() {
        let empty = Registry::new();
        assert!(change(&empty, &sources, "mix.s0.in", Change::Switch(true)).is_err());
        assert!(change(&empty, &sources, "mix.limiter", Change::Switch(true)).is_err());
        let registry = registry();
        assert!(change(&registry, &sources, "mix.s9.in", Change::Switch(true)).is_err());
        assert!(change(&registry, &sources, "mix.s1.nothing", Change::Switch(true)).is_err());
        assert!(change(&registry, &sources, "other", Change::Press).is_err());
    }

    #[test]
    fn the_meter_fills_over_60_db() {
        assert_eq!(meter_value(0.0), 0);
        assert_eq!(meter_value(1.0), 1000);
        assert_eq!(meter_value(2.0), 1000);
        assert_eq!(meter_value(0.001), 0);
        assert_eq!(meter_value(0.0316228), 500);
    }
}
