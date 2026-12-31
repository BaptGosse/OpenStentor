//! The ready-made virtual channels: a new mix with the channels, the effects and the place in the
//! chain a person would otherwise set one by one.

use openstentor_i18n::tr;

use super::chain::EffectKind;
use super::desk::{names, unique_name};
use super::model::Mix;
use super::registry::{Registry, Role};
use crate::meters::Source;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Every microphone, with the rumble and the noise taken away.
    Microphones,
    /// The same, with the sound pads added as they are.
    MicrophonesAndPads,
    /// Every channel, without any effect.
    Everything,
    /// No channel and no effect.
    Empty,
}

impl Start {
    pub const ALL: [Start; 4] =
        [Start::Microphones, Start::MicrophonesAndPads, Start::Everything, Start::Empty];

    /// Its name for other programs.
    pub fn slug(self) -> &'static str {
        match self {
            Start::Microphones => "microphones",
            Start::MicrophonesAndPads => "microphones-and-pads",
            Start::Everything => "everything",
            Start::Empty => "empty",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Start> {
        Start::ALL.into_iter().find(|s| s.slug() == slug)
    }

    /// What it is called on its key, and the name of what it makes.
    pub fn name(self) -> String {
        match self {
            Start::Microphones => tr!("My microphones, cleaned"),
            Start::MicrophonesAndPads => tr!("Microphones and pads"),
            Start::Everything => tr!("Everything"),
            Start::Empty => tr!("Empty"),
        }
    }

    /// What it makes, in a line.
    pub fn explanation(self) -> String {
        match self {
            Start::Microphones => {
                tr!("Only voices, without the rumble and the background noise. For Discord or a call.")
            }
            Start::MicrophonesAndPads => {
                tr!("The same voices, with your sound pads added as they are. For a call with your sounds.")
            }
            Start::Everything => {
                tr!("Every channel of the console, without any effect. For a recorder or a stream.")
            }
            Start::Empty => tr!("Nothing yet: you choose the channels and the effects."),
        }
    }

    fn takes(self, role: Role, source: Source) -> bool {
        match self {
            Start::Microphones => role == Role::Microphone,
            Start::MicrophonesAndPads => matches!(role, Role::Microphone | Role::Pads),
            Start::Everything => source != Source::MainMix,
            Start::Empty => false,
        }
    }

    fn cleans(self) -> bool {
        matches!(self, Start::Microphones | Start::MicrophonesAndPads)
    }
}

/// Makes of a fresh `mix` what `start` says. `only` replaces the channels it would take.
fn arrange(mix: &mut Mix, start: Start, only: Option<&[Source]>, role_of: &dyn Fn(Source) -> Role) {
    for strip in &mut mix.strips {
        let role = role_of(strip.source);
        strip.in_mix = match only {
            Some(list) => list.contains(&strip.source),
            None => start.takes(role, strip.source),
        };
        strip.around = goes_around(role);
    }
    mix.stereo = start != Start::Microphones;
    if start.cleans() {
        mix.chain.effect_mut(EffectKind::LowCut).on = true;
        mix.chain.effect_mut(EffectKind::Noise).on = true;
    }
}

/// Whether a channel is usually added after the effects: they are made for voices, and noise
/// reduction would take a jingle for noise.
pub fn goes_around(role: Role) -> bool {
    role != Role::Microphone
}

/// Makes a virtual channel of `sources` and selects it. An empty `name` gives it the name of the
/// start; a name that is taken gets a number.
pub fn create(
    registry: &Registry,
    sources: &[Source],
    start: Start,
    name: &str,
    only: Option<&[Source]>,
) -> Result<u16, String> {
    let wanted = match (name.trim().is_empty(), start) {
        (false, _) => name.to_owned(),
        (true, Start::Empty) => tr!("My channel"),
        (true, _) => start.name(),
    };
    let roles: Vec<(Source, Role)> = sources.iter().map(|s| (*s, registry.fact(*s).role)).collect();
    let role_of =
        |source: Source| roles.iter().find(|(s, _)| *s == source).map_or(Role::Other, |(_, role)| *role);
    let id = registry.create(&unique_name(&names(registry), &wanted), sources)?;
    registry.edit(id, |m| arrange(m, start, only, &role_of))?;
    Ok(id)
}

/// The channels a new virtual channel can take: those of the sound device of the console when it is
/// there, else those the console told about, else those of a Pro II.
pub fn sources(registry: &Registry) -> Vec<Source> {
    let known = registry.known_channels();
    match super::rows::multitrack_sources() {
        Some(found) => found,
        None if known.is_empty() => super::rows::console_sources(),
        None => std::iter::once(Source::MainMix).chain(known).collect(),
    }
}

/// The virtual channel that already cleans `source` and nothing else, if there is one.
pub fn cleaning(registry: &Registry, source: Source) -> Option<u16> {
    registry
        .snapshot()
        .into_iter()
        .find(|m| m.heard() == [source] && m.chain.effect(EffectKind::Noise).on)
        .map(|m| m.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::softmix::registry::Fact;

    const SOURCES: [Source; 5] =
        [Source::MainMix, Source::Fader(1), Source::Fader(2), Source::Fader(3), Source::VirtualFader(1)];

    fn registry() -> Registry {
        let registry = Registry::new();
        let fact = |label: &str, role| Fact { label: label.into(), colour: None, role };
        registry.set_facts(vec![
            (Source::Fader(1), fact("1", Role::Microphone)),
            (Source::Fader(2), fact("2", Role::Microphone)),
            (Source::Fader(3), fact("3", Role::Other)),
            (Source::VirtualFader(1), fact("V1", Role::Pads)),
        ]);
        registry
    }

    fn made(start: Start) -> Mix {
        let registry = registry();
        let id = create(&registry, &SOURCES, start, "", None).expect("made");
        registry.get(id).expect("live").mix()
    }

    #[test]
    fn my_microphones_cleaned_takes_the_microphones_and_switches_the_cleaning_on() {
        let mix = made(Start::Microphones);
        assert_eq!(mix.name, "My microphones, cleaned");
        assert_eq!(mix.heard(), [Source::Fader(1), Source::Fader(2)]);
        let on: Vec<EffectKind> = mix.chain.active().map(|e| e.kind).collect();
        assert_eq!(on, [EffectKind::LowCut, EffectKind::Noise]);
        assert!(!mix.stereo && !mix.offer);
    }

    #[test]
    fn the_pads_are_added_after_the_cleaning() {
        let mix = made(Start::MicrophonesAndPads);
        assert_eq!(mix.heard(), [Source::Fader(1), Source::Fader(2), Source::VirtualFader(1)]);
        let around: Vec<Source> =
            mix.strips.iter().filter(|s| s.in_mix && s.around).map(|s| s.source).collect();
        assert_eq!(around, [Source::VirtualFader(1)]);
        assert!(mix.stereo);
    }

    #[test]
    fn everything_has_every_channel_but_the_main_mix_and_empty_has_none() {
        let mix = made(Start::Everything);
        assert_eq!(mix.heard(), SOURCES[1..]);
        assert!(mix.chain.is_off());
        let mix = made(Start::Empty);
        assert!(mix.heard().is_empty() && mix.chain.is_off());
        assert_eq!(mix.name, "My channel");
    }

    #[test]
    fn one_microphone_can_be_chosen_and_is_found_again() {
        let registry = registry();
        assert_eq!(cleaning(&registry, Source::Fader(2)), None);
        let only = [Source::Fader(2)];
        let id =
            create(&registry, &SOURCES, Start::Microphones, "Alice, cleaned", Some(&only)).expect("made");
        assert_eq!(registry.get(id).expect("live").mix().heard(), only);
        assert_eq!(cleaning(&registry, Source::Fader(2)), Some(id));
        assert_eq!(cleaning(&registry, Source::Fader(1)), None);
        let twin = create(&registry, &SOURCES, Start::Microphones, "Alice, cleaned", None).expect("made");
        assert_eq!(registry.get(twin).expect("live").mix().name, "Alice, cleaned 2");
    }

    #[test]
    fn the_starts_have_names_of_their_own() {
        for start in Start::ALL {
            assert_eq!(Start::from_slug(start.slug()), Some(start));
            assert!(!start.name().is_empty() && !start.explanation().is_empty());
        }
        assert_eq!(Start::from_slug("other"), None);
    }
}
