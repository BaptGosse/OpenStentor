//! What the mixing desk of the Broadcast page shows and the few things it does on its own: the
//! strips of the chosen mix, a copy of a mix, a mix made for an output.

use openstentor_i18n::tr;

use super::chips::{self, OutputUse};
use super::model::{FLOOR_DB, LONGEST_NAME, MOST_MIXES, Mix};
use super::registry::Registry;
use super::rows::{level_text, meter_value};
use crate::meters::Source;

/// The colour (0xRRGGBB) a channel is drawn in on the desk, by what the channel is.
pub fn colour_of(source: Source) -> u32 {
    const FADERS: [u32; 8] = [0x8b7cf6, 0x5b8def, 0xc36bd8, 0x4fa3c7, 0xe0709a, 0x6f86e8, 0xa07be0, 0x56a8b0];
    match source {
        Source::MainMix => 0xe0709a,
        Source::Fader(n) | Source::VirtualFader(n) | Source::Combo(n) => {
            FADERS[usize::from(n.max(1) - 1) % FADERS.len()]
        }
        Source::Bluetooth | Source::Usb2 | Source::Secondary => 0x4fa3c7,
        Source::SmartPads => 0xa07be0,
        Source::System | Source::Chat | Source::ChatSend => 0x6f86e8,
        Source::Unknown(n) => FADERS[usize::from(n as u8) % FADERS.len()],
    }
}

/// The text of the key of a channel that has no key in the bar above the pages: the first letter of
/// its name, such as "M" for the main mix.
pub fn initial(name: &str) -> String {
    name.trim().chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}

/// `base` made different from every name in `taken`: "NDI", then "NDI 2", "NDI 3"…
pub fn unique_name(taken: &[String], base: &str) -> String {
    let base = super::model::clean_name(base);
    let base = if base.is_empty() { tr!("Mix") } else { base };
    let fits = |text: String| text.chars().take(LONGEST_NAME).collect::<String>();
    if !taken.contains(&base) {
        return base;
    }
    (2..)
        .map(|n| {
            let tail = format!(" {n}");
            let room = LONGEST_NAME.saturating_sub(tail.chars().count());
            format!("{}{tail}", fits(base.chars().take(room).collect()))
        })
        .find(|candidate| !taken.contains(candidate))
        .unwrap_or_else(|| base.clone())
}

pub(super) fn names(registry: &Registry) -> Vec<String> {
    registry.list().into_iter().map(|(_, name)| name).collect()
}

/// The name of a copy of a mix: "Radio mix copy", "Radio mix copy 2"…
pub fn copy_name(taken: &[String], original: &str) -> String {
    let base = tr!("{name} copy", name = original);
    let room = LONGEST_NAME.saturating_sub(tr!("{name} copy", name = "").chars().count());
    let base = if base.chars().count() > LONGEST_NAME {
        tr!("{name} copy", name = original.chars().take(room).collect::<String>())
    } else {
        base
    };
    unique_name(taken, &base)
}

/// Makes a copy of a mix, with every setting, and selects it.
pub fn duplicate(registry: &Registry, id: u16) -> Result<u16, String> {
    let original = registry.get(id).ok_or_else(|| tr!("Add a mix first"))?.mix();
    let sources: Vec<Source> = original.strips.iter().map(|s| s.source).collect();
    let name = copy_name(&names(registry), &original.name);
    let new = registry.create(&name, &sources)?;
    registry.edit(new, |m| {
        m.stereo = original.stereo;
        m.limiter = original.limiter;
        m.master_db = original.master_db;
        m.delay_ms = original.delay_ms;
        m.chain = original.chain;
        m.strips = original.strips.clone();
    })?;
    Ok(new)
}

/// Makes a mix for an output, called after it and starting as the console's own main mix does:
/// every channel at 0 dB, centred. It is selected.
pub fn make_for(registry: &Registry, sources: &[Source], output: &str) -> Result<u16, String> {
    registry.create(&unique_name(&names(registry), output), sources)
}

/// One strip of the desk, as the page draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub index: usize,
    pub name: String,
    pub colour: u32,
    pub in_mix: bool,
    pub mute: bool,
    /// Tenths of a dB.
    pub level: i32,
    pub level_text: String,
    /// Hundredths, from -100 to 100.
    pub pan: i32,
    pub trim: i32,
    pub hpf: bool,
    pub low: i32,
    pub mid: i32,
    pub high: i32,
    pub comp: bool,
    /// 0 to 1000.
    pub meter: i32,
}

/// Everything the desk shows for the chosen mix.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub names: Vec<String>,
    pub current: i32,
    pub name: String,
    pub can_add: bool,
    pub stereo: bool,
    pub limiter: bool,
    pub offer: bool,
    pub master: i32,
    pub master_text: String,
    pub delay: i32,
    pub meter: i32,
    pub columns: Vec<Column>,
    pub chips: Vec<String>,
}

/// The desk for the selected mix of `registry`; `uses` are the outputs, for the chips.
pub fn desk(registry: &Registry, uses: &[OutputUse]) -> Desk {
    let list = registry.list();
    let Some(live) = registry.selected().and_then(|id| registry.get(id)) else {
        return Desk { can_add: true, ..Desk::default() };
    };
    let mix: Mix = live.mix();
    let columns = mix
        .strips
        .iter()
        .enumerate()
        .map(|(index, s)| Column {
            index,
            name: registry.channel_name(s.source),
            colour: colour_of(s.source),
            in_mix: s.in_mix,
            mute: s.mute,
            level: (s.level_db * 10.0).round() as i32,
            level_text: level_text(s.level_db),
            pan: (s.pan * 100.0).round() as i32,
            trim: (s.trim_db * 10.0).round() as i32,
            hpf: s.fx.hpf,
            low: (s.fx.low_db * 10.0).round() as i32,
            mid: (s.fx.mid_db * 10.0).round() as i32,
            high: (s.fx.high_db * 10.0).round() as i32,
            comp: s.fx.comp,
            meter: meter_value(live.meters.strip(s.source)),
        })
        .collect();
    Desk {
        current: list.iter().position(|(id, _)| *id == mix.id).map_or(0, |p| p as i32),
        names: list.into_iter().map(|(_, name)| name).collect(),
        name: mix.name.clone(),
        can_add: registry.list().len() < MOST_MIXES,
        stereo: mix.stereo,
        limiter: mix.limiter,
        offer: mix.offer,
        master: if mix.master_db <= FLOOR_DB {
            (FLOOR_DB * 10.0) as i32
        } else {
            (mix.master_db * 10.0).round() as i32
        },
        master_text: level_text(mix.master_db),
        delay: i32::from(mix.delay_ms),
        meter: meter_value(live.meters.out()),
        columns,
        chips: chips::chips(uses, mix.id),
    }
}

#[cfg(test)]
mod tests {
    use super::super::chain::EffectKind;
    use super::*;

    fn registry() -> Registry {
        let registry = Registry::new();
        registry.create("Radio", &[Source::Fader(1), Source::Fader(2)]).expect("made");
        registry
    }

    #[test]
    fn a_name_that_exists_gets_a_number() {
        let taken = vec!["NDI".to_string(), "NDI 2".to_string()];
        assert_eq!(unique_name(&taken, "NDI"), "NDI 3");
        assert_eq!(unique_name(&taken, "RTSP"), "RTSP");
        assert_eq!(unique_name(&[], "  "), "Mix");
        let long = "x".repeat(LONGEST_NAME);
        let name = unique_name(std::slice::from_ref(&long), &long);
        assert_eq!(name.chars().count(), LONGEST_NAME);
        assert!(name.ends_with(" 2"));
    }

    #[test]
    fn a_channel_without_a_key_shows_the_first_letter_of_its_name() {
        assert_eq!(initial("main mix"), "M");
        assert_eq!(initial(" écho"), "É");
        assert_eq!(initial(""), "");
    }

    #[test]
    fn a_copy_is_named_after_its_original_and_keeps_every_setting() {
        let registry = registry();
        let id = registry.selected().expect("selected");
        registry
            .edit(id, |m| {
                m.master_db = -4.0;
                m.delay_ms = 90;
                m.strips[0].level_db = -8.0;
                m.strips[1].fx.hpf = true;
                m.chain.effect_mut(EffectKind::Noise).on = true;
            })
            .expect("edited");
        let one = duplicate(&registry, id).expect("copy");
        let two = duplicate(&registry, id).expect("copy");
        let names: Vec<String> = registry.list().into_iter().map(|(_, n)| n).collect();
        assert_eq!(names, ["Radio", "Radio copy", "Radio copy 2"]);
        let copy = registry.get(one).expect("live").mix();
        assert_eq!((copy.master_db, copy.delay_ms, copy.strips[0].level_db), (-4.0, 90, -8.0));
        assert!(copy.strips[1].fx.hpf && copy.chain.effect(EffectKind::Noise).on);
        assert_ne!(one, two);
        assert_eq!(registry.selected(), Some(two));
    }

    #[test]
    fn a_mix_made_for_an_output_is_named_after_it_and_selected() {
        let registry = registry();
        let id = make_for(&registry, &[Source::Fader(1)], "NDI").expect("made");
        assert_eq!(registry.get(id).expect("live").mix().name, "NDI");
        assert_eq!(registry.selected(), Some(id));
        let again = make_for(&registry, &[Source::Fader(1)], "NDI").expect("made");
        assert_eq!(registry.get(again).expect("live").mix().name, "NDI 2");
    }

    #[test]
    fn the_desk_has_a_column_per_channel_and_the_chips_of_the_mix_shown() {
        let registry = registry();
        let id = registry.selected().expect("selected");
        let uses = [OutputUse { label: "NDI".into(), mix: id, on: true }];
        let shown = desk(&registry, &uses);
        assert_eq!(shown.columns.len(), 2);
        assert_eq!(shown.names, ["Radio"]);
        assert_eq!(shown.chips, ["NDI"]);
        assert_eq!(shown.columns[0].level, 0);
        assert_ne!(colour_of(Source::Fader(1)), colour_of(Source::Fader(2)));
        assert!(desk(&Registry::new(), &[]).columns.is_empty());
    }
}
