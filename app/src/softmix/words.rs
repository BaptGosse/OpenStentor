//! What the effects and the virtual channels are called, and how their settings are read.

use openstentor_i18n::tr;

use super::chain::{Chain, EffectKind, Param, Unit};
use super::model::Mix;
use super::registry::Registry;

/// The name of an effect, as on its key.
pub fn effect(kind: EffectKind) -> String {
    match kind {
        EffectKind::LowCut => tr!("Low cut"),
        EffectKind::Noise => tr!("Noise reduction"),
        EffectKind::Gate => tr!("Noise gate"),
        EffectKind::DeEsser => tr!("De-esser"),
        EffectKind::Equaliser => tr!("Equaliser"),
        EffectKind::Compressor => tr!("Compressor"),
        EffectKind::Gain => tr!("Gain"),
        EffectKind::Limiter => tr!("Limiter"),
    }
}

/// What an effect does, in a line.
pub fn explanation(kind: EffectKind) -> String {
    match kind {
        EffectKind::LowCut => {
            tr!("Takes away the rumble: traffic, a desk that is bumped, the breath of a fan.")
        }
        EffectKind::Noise => tr!(
            "Takes away what is not a voice: a fan, a hum, the street. It would take music for noise too, so send music and pads around the effects."
        ),
        EffectKind::Gate => tr!("Closes the sound while nobody speaks, and opens it at the first word."),
        EffectKind::DeEsser => tr!("Softens the “s” and the “sh” that whistle."),
        EffectKind::Equaliser => tr!("Makes a voice fuller, clearer or brighter."),
        EffectKind::Compressor => {
            tr!("Brings quiet and loud words closer, so that everything is understood.")
        }
        EffectKind::Gain => tr!("Makes the whole louder or quieter."),
        EffectKind::Limiter => tr!("Never lets the sound go over a level, even when somebody shouts."),
    }
}

/// The name of a setting of an effect.
pub fn setting(kind: EffectKind, key: &str) -> String {
    match (kind, key) {
        (EffectKind::LowCut, "frequency") => tr!("Cuts under"),
        (EffectKind::LowCut, _) => tr!("Steepness"),
        (EffectKind::Noise, "strength") => tr!("Strength"),
        (EffectKind::Noise, _) => tr!("Mute what is not a voice"),
        (EffectKind::Gate, "threshold") => tr!("Closes under"),
        (EffectKind::Gate, "range") => tr!("Goes down by"),
        (EffectKind::Gate, "attack") => tr!("Opens in"),
        (EffectKind::Gate, "hold") => tr!("Stays open for"),
        (EffectKind::Gate, _) => tr!("Closes in"),
        (EffectKind::DeEsser, "reduction") => tr!("Softens by up to"),
        (EffectKind::DeEsser, "frequency") => tr!("Works above"),
        (EffectKind::DeEsser, _) => tr!("Starts at"),
        (EffectKind::Equaliser, "low") => tr!("Low"),
        (EffectKind::Equaliser, "middle") => tr!("Middle"),
        (EffectKind::Equaliser, "high") => tr!("Equaliser" => "High"),
        (EffectKind::Equaliser, "low_frequency") => tr!("Low: under"),
        (EffectKind::Equaliser, "middle_frequency") => tr!("Middle: around"),
        (EffectKind::Equaliser, _) => tr!("High: above"),
        (EffectKind::Compressor, "threshold") => tr!("Starts at"),
        (EffectKind::Compressor, "ratio") => tr!("Ratio"),
        (EffectKind::Compressor, "makeup") => tr!("Make-up gain"),
        (EffectKind::Compressor, "attack") => tr!("Reacts in"),
        (EffectKind::Limiter, "ceiling") => tr!("Never over"),
        (EffectKind::Compressor | EffectKind::Limiter, _) => tr!("Lets go in"),
        (EffectKind::Gain, _) => tr!("Gain"),
    }
}

fn plain(value: f32) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
}

/// A setting as the page shows it: `90 %`, `-20 dB`, `5.5 kHz`.
pub fn reading(param: &Param, value: f32) -> String {
    match param.unit {
        Unit::Percent if param.key == "voice_only" && value <= 0.0 => tr!("Off"),
        Unit::Percent => tr!("{n} %", n = value.round()),
        Unit::Decibels => {
            let sign = if param.min < 0.0 && param.max > 0.0 && value > 0.0 { "+" } else { "" };
            tr!("{db} dB", db = format!("{sign}{}", plain(value)))
        }
        Unit::Hertz if value >= 1000.0 => tr!("{n} kHz", n = plain(value / 1000.0)),
        Unit::Hertz => tr!("{n} Hz", n = value.round()),
        Unit::Milliseconds => tr!("{n} ms", n = value.round()),
        Unit::Ratio => format!("{}:1", plain(value)),
        Unit::Slope => tr!("{n} dB per octave", n = value.round()),
    }
}

/// The effects that are on, in the order the sound goes through them; empty when none is.
pub fn effects(chain: &Chain) -> String {
    chain.active().map(|e| effect(e.kind)).collect::<Vec<_>>().join(", ")
}

/// A virtual channel in a line: `Input 1, Input 2: Low cut, Noise reduction`.
pub fn sentence(mix: &Mix, registry: &Registry) -> String {
    let inputs: Vec<String> = mix.heard().into_iter().map(|s| registry.channel_name(s)).collect();
    if inputs.is_empty() {
        return tr!("No channel goes in yet");
    }
    let (inputs, effects) = (inputs.join(", "), effects(&mix.chain));
    if effects.is_empty() {
        tr!("{inputs}, without any effect", inputs = inputs)
    } else {
        tr!("{inputs}: {effects}", inputs = inputs, effects = effects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meters::Source;

    #[test]
    fn every_effect_and_every_setting_has_words_of_its_own() {
        for kind in EffectKind::ALL {
            assert!(!effect(kind).is_empty() && explanation(kind).ends_with('.'));
            let names: Vec<String> = kind.params().iter().map(|p| setting(kind, p.key)).collect();
            for (i, name) in names.iter().enumerate() {
                assert!(!names[..i].contains(name), "{kind:?}: {name} twice");
            }
        }
    }

    #[test]
    fn a_setting_is_read_with_its_unit() {
        let read = |kind: EffectKind, key: &str, value: f32| {
            reading(kind.params().iter().find(|p| p.key == key).expect("setting"), value)
        };
        assert_eq!(read(EffectKind::Noise, "strength", 90.0), "90 %");
        assert_eq!(read(EffectKind::Noise, "voice_only", 0.0), "Off");
        assert_eq!(read(EffectKind::Gain, "gain", 3.5), "+3.5 dB");
        assert_eq!(read(EffectKind::Gate, "threshold", -50.0), "-50 dB");
        assert_eq!(read(EffectKind::Gate, "range", 20.0), "20 dB");
        assert_eq!(read(EffectKind::DeEsser, "frequency", 5500.0), "5.5 kHz");
        assert_eq!(read(EffectKind::LowCut, "frequency", 80.0), "80 Hz");
        assert_eq!(read(EffectKind::Compressor, "ratio", 3.0), "3:1");
    }

    #[test]
    fn a_virtual_channel_reads_as_a_sentence() {
        let registry = Registry::new();
        let id = registry.create("A", &[Source::Combo(1), Source::Combo(2)]).expect("made");
        let says = || sentence(&registry.get(id).expect("live").mix(), &registry);
        let first = registry.channel_name(Source::Combo(1));
        assert!(says().starts_with(&first) && says().contains("without any effect"));
        registry
            .edit(id, |m| {
                m.chain.effect_mut(EffectKind::Noise).on = true;
                m.chain.effect_mut(EffectKind::LowCut).on = true;
                m.strips[1].in_mix = false;
            })
            .expect("edited");
        assert_eq!(says(), format!("{first}: Low cut, Noise reduction"));
        registry.edit(id, |m| m.strips[0].in_mix = false).expect("edited");
        assert_eq!(says(), "No channel goes in yet");
    }
}
