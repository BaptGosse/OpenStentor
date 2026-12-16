//! The one table of what a restore may write and which values it may take, from
//! `docs/protocol/values.md`. A property without a line here is never written; a value outside
//! its line is never sent, whatever a show says.
//!
//! Where the limits are not known the line holds what was observed on real consoles.

use openstentor_protocol::Value;

/// Type and values of one property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Switch,
    Int(i64, i64),
    OneOf(&'static [i64]),
    Real(f64, f64),
    /// Text of at most this many characters.
    Text(usize),
    /// `AARRGGBB`.
    Colour,
    Word(&'static [&'static str]),
}

type Line = (&'static [&'static str], &'static [&'static str], Rule);

const UNIT: Rule = Rule::Real(0.0, 1.0);
const LANGUAGES: &[&str] = &["en", "es", "fr", "it", "pt", "de", "ru", "ko", "zh", "ja"];

const TABLE: &[Line] = &[
    (&["CHANNEL"], &["channelInputSource"], Rule::Int(-1, 29)),
    (&["CHANNEL"], &["channelCurrentFxPreset"], Rule::Int(-1, 127)),
    (
        &["CHANNEL"],
        &[
            "channelTalkbackEnable",
            "channelOutputMute",
            "channelBypassProcessing",
            "channelAdvancedProcessing",
            "channelPanOn",
            "aphexOn",
            "eqOn",
            "eqLowOn",
            "eqMidOn",
            "eqHighOn",
            "hpfOn",
            "noiseGateOn",
            "deesserOn",
            "compressorOn",
        ],
        Rule::Switch,
    ),
    (
        &["CHANNEL"],
        &[
            "channelDepth",
            "channelSparkle",
            "channelPunch",
            "channelPan",
            "channelPanL",
            "channelPanR",
            "aphexBBTune",
            "aphexBBDrive",
            "aphexAETune",
            "aphexAEMix",
            "eqLowGain",
            "eqLowShelf",
            "eqLowQ",
            "eqMidGain",
            "eqMidBell",
            "eqMidQ",
            "eqHighGain",
            "eqHighBell",
            "eqHighQ",
            "hpfFrequency",
            "hpfSlope",
            "noiseGateThreshold",
            "noiseGateAttack",
            "noiseGateHold",
            "noiseGateRelease",
            "noiseGateRange",
            "noiseGateHysteresis",
            "deesserThreshold",
            "deesserRatio",
            "deesserAttack",
            "deesserRelease",
            "deesserGain",
            "deesserFrequency",
            "compressorThreshold",
            "compressorRatio",
            "compressorAttack",
            "compressorRelease",
            "compressorGain",
        ],
        UNIT,
    ),
    (&["INPUTSOURCE"], &["inputMicrophoneType"], Rule::Int(0, 10)),
    (&["INPUTSOURCE"], &["inputMicrophoneGain"], Rule::Int(0, 76)),
    (&["INPUTSOURCE"], &["inputDigitalGain"], Rule::Int(-12, 25)),
    (&["INPUTSOURCE"], &["inputInstrumentGain"], Rule::Int(0, 20)),
    (&["INPUTSOURCE"], &["inputPower"], Rule::Int(0, 1)),
    (&["INPUTSOURCE"], &["inputPhaseFlip"], Rule::Switch),
    (&["INPUTSOURCE"], &["inputColour"], Rule::Colour),
    (&["MIX", "RCSYNCMIX"], &["mixMute", "mixDisabled"], Rule::Switch),
    (&["MIXMINUSES", "RCSYNCMIXMINUES"], &["outputMixMinus"], Rule::Int(0, 2)),
    (&["FADER"], &["faderLevel"], Rule::Int(0, 127)),
    (&["STREAMERXMIXPRESET"], &["streamerXPresetName"], Rule::Text(64)),
    (&["STREAMERXMIXPRESET"], &["streamerXPresetCreated"], Rule::Switch),
    (&["STREAMERXSTREAMMIX"], &["streammixmixLevel"], UNIT),
    (&["AUDIO"], &["activeStreamerXMixPreset"], Rule::Int(0, 9)),
    (&["OUTPUT"], &["outputMonLevel", "outputBTLevel"], UNIT),
    (
        &["OUTPUT"],
        &[
            "outputMonFixed",
            "outputMonMute",
            "outputMonAutoMute",
            "outputBTMute",
            "outputBTAutoMute",
            "outputMultiBypass",
            "outputPrefader",
            "recordingProcessingBypass",
        ],
        Rule::Switch,
    ),
    (&["OUTPUT"], &["recordingMultitrackMode"], Rule::Int(0, 2)),
    (&["HEADPHONE"], &["headphoneType"], Rule::Int(0, 2)),
    (&["HEADPHONE"], &["headphoneColour"], Rule::Colour),
    (&["MASTERCHANNEL"], &["masterCompellorOn", "masterDelayOn"], Rule::Switch),
    (
        &["MASTERCHANNEL"],
        &[
            "masterCompellorThreshold",
            "masterCompellorAttack",
            "masterCompellorRelease",
            "masterCompellorGain",
        ],
        UNIT,
    ),
    (&["MASTERCHANNEL"], &["masterDelaySeconds"], Rule::Real(0.0, 2.0)),
    (&["DUCKER"], &["duckerDepth"], Rule::Real(-90.0, 0.0)),
    (
        &["EFFECTS_PARAMETERS"],
        &["reverbOn", "echoOn", "voiceDisguiseOn", "robotOn", "distortionOn", "pitchShiftOn"],
        Rule::Switch,
    ),
    (
        &["EFFECTS_PARAMETERS"],
        &[
            "reverbMix",
            "reverbLowCut",
            "reverbHighCut",
            "echoMix",
            "echoDecay",
            "echoDelay",
            "echoLowCut",
            "echoHighCut",
            "distortionIntensity",
        ],
        UNIT,
    ),
    (&["EFFECTS_PARAMETERS"], &["reverbModel"], Rule::Real(0.0, 0.801)),
    (&["EFFECTS_PARAMETERS"], &["robotMix"], Rule::Real(0.0, 0.667)),
    (&["EFFECTS_PARAMETERS"], &["pitchShiftSemitones"], Rule::Real(-12.0, 12.0)),
    (&["GUI"], &["lang"], Rule::Word(LANGUAGES)),
    (&["GUI"], &["screenDimAfterSeconds"], Rule::OneOf(&[0, 30, 60, 120, 300, 600, 900, 1800])),
    (
        &["GUI"],
        &["screenBrightness", "activeButtonsBrightness", "inactiveButtonsBrightness"],
        Rule::Int(8, 255),
    ),
    (&["GUI"], &["autoBrightness", "metering"], Rule::Int(0, 1)),
    (&["SYSTEM"], &["systemMidiControl", "systemRecButtonSetting"], Rule::Int(0, 1)),
    (&["SYSTEM"], &["systemHapticSetting"], Rule::Int(0, 2)),
    (&["SYSTEM"], &["systemDateTimezone"], Rule::Int(0, 136)),
    (
        &["SYSTEM"],
        &["systemDateTimeDaylightSavings", "systemDateTimeOnHome", "systemDateTime24h"],
        Rule::Switch,
    ),
    (&["PAD"], &["padColourIndex"], Rule::Int(-1, 11)),
    (&["PAD"], &["padName"], Rule::Text(64)),
    (&["PAD"], &["padPlayMode", "padTriggerSend"], Rule::Int(0, 2)),
    (&["PAD"], &["padMixerMode", "padSIPCallSlot"], Rule::Int(0, 4)),
    (
        &["PAD"],
        &["padEffectTriggerMode", "padMixerTriggerMode", "padTriggerMode", "padTriggerType"],
        Rule::Int(0, 1),
    ),
    (&["PAD"], &["padEffectInput"], Rule::OneOf(&[0, 1, 2, 3, 19, 20])),
    (&["PAD"], &["padRCVSyncPadType"], Rule::Int(0, 29)),
    (&["PAD"], &["padTriggerControl", "padTriggerOn", "padTriggerOff"], Rule::Int(0, 127)),
    (&["PAD"], &["padTriggerChannel"], Rule::Int(1, 16)),
    (&["PAD"], &["padGain"], Rule::Real(-24.0, 0.0)),
    (&["PAD"], &["padEnvStart", "padEnvFadeIn", "padEnvFadeOut", "padEnvStop"], UNIT),
    (&["PAD"], &["padMixerFadeInSeconds", "padMixerFadeOutSeconds"], Rule::Real(0.0, 5.0)),
    (
        &["PAD"],
        &[
            "padLoop",
            "padReplay",
            "padMixerCensorCustom",
            "padMixerFadeExcludeHost",
            "padMixerBackChannelMic2",
            "padMixerBackChannelMic3",
            "padMixerBackChannelMic4",
            "padMixerBackChannelUsb1Comms",
            "padMixerBackChannelUsb2Main",
            "padMixerBackChannelBluetooth",
            "padMixerBackChannelCallMe1",
            "padMixerBackChannelCallMe2",
            "padMixerBackChannelCallMe3",
            "padTriggerCustom",
        ],
        Rule::Switch,
    ),
];

/// The line of a property; `None` when a restore never writes it.
pub fn rule(node: &str, property: &str) -> Option<Rule> {
    TABLE.iter().find(|(nodes, names, _)| nodes.contains(&node) && names.contains(&property)).map(|l| l.2)
}

/// Whether `value` has the type and lies in the range of its property; the error says why not.
pub fn check(node: &str, property: &str, value: &Value) -> Result<(), &'static str> {
    const TYPE: &str = "the value does not have the type the console uses";
    const RANGE: &str = "the value is outside the range the console accepts";
    let within = |ok: bool| if ok { Ok(()) } else { Err(RANGE) };
    match (rule(node, property).ok_or("the effect of this setting is not known")?, value) {
        (Rule::Switch, Value::Bool(_)) => Ok(()),
        (Rule::Int(low, high), Value::Int(_) | Value::Int64(_)) => {
            within(value.as_i64().is_some_and(|v| (low..=high).contains(&v)))
        }
        (Rule::OneOf(list), Value::Int(_) | Value::Int64(_)) => {
            within(value.as_i64().is_some_and(|v| list.contains(&v)))
        }
        (Rule::Real(low, high), Value::Double(v)) => {
            within(v.is_finite() && *v >= low - 1e-9 && *v <= high + 1e-9)
        }
        (Rule::Text(most), Value::String(s)) => {
            within(s.chars().count() <= most && !s.chars().any(char::is_control))
        }
        (Rule::Colour, Value::String(s)) => within(s.len() == 8 && s.chars().all(|c| c.is_ascii_hexdigit())),
        (Rule::Word(list), Value::String(s)) => within(list.contains(&s.as_str())),
        _ => Err(TYPE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;
    use openstentor_protocol::Node;

    #[test]
    fn each_property_has_one_line() {
        for (i, (nodes, names, _)) in TABLE.iter().enumerate() {
            for (other_nodes, other_names, _) in &TABLE[i + 1..] {
                let shared = nodes.iter().any(|n| other_nodes.contains(n))
                    && names.iter().any(|n| other_names.contains(n));
                assert!(!shared, "{names:?} and {other_names:?}");
            }
        }
    }

    #[test]
    fn bl2_the_guard_holds_back_nothing_the_user_is_not_asked_about() {
        use crate::{guard, pads};
        use openstentor_protocol::Change;
        let write =
            |name: &str, value: Value| Change::PropertyChanged { path: vec![0], name: name.into(), value };
        for name in TABLE.iter().flat_map(|(_, names, _)| names.iter()) {
            let held = guard::check(None, &write(name, Value::Int(0))).is_err();
            let consent = super::super::classify::guarded(name);
            assert_eq!(held, consent.is_some(), "{name}");
            if let Some((_, danger)) = consent {
                let _permit = guard::Permit::grant(danger);
                assert_eq!(guard::check(None, &write(name, Value::Int(0))), Ok(()), "{name}");
            }
        }
        let new = pads::new_pad_properties(3).into_iter().chain(pads::new_effects_properties(3));
        for (name, value) in new {
            assert_eq!(guard::check(None, &write(name, value)), Ok(()), "{name}");
        }
        for request in ["mixLinkRequest", "mixUnlinkRequest"] {
            assert_eq!(guard::check(None, &write(request, Value::Bool(true))), Ok(()), "{request}");
        }
    }

    #[test]
    fn i6_hostile_values_are_refused_whatever_the_property() {
        for (node, property, value) in [
            ("FADER", "faderLevel", Value::String("100".into())),
            ("FADER", "faderLevel", Value::Int(100_000)),
            ("GUI", "screenBrightness", Value::Int(0)),
            ("MIXMINUSES", "outputMixMinus", Value::Int(7)),
            ("CHANNEL", "channelInputSource", Value::Int(400)),
            ("CHANNEL", "eqLowGain", Value::Double(f64::NAN)),
            ("CHANNEL", "eqLowGain", Value::Double(1.5)),
            ("INPUTSOURCE", "inputMicrophoneGain", Value::Double(30.0)),
            ("INPUTSOURCE", "inputColour", Value::String("red".into())),
            ("PAD", "padName", Value::String("x".repeat(65))),
            ("OUTPUT", "outputMultiMode", Value::Int(1)),
        ] {
            assert!(check(node, property, &value).is_err(), "{node}.{property} {value:?}");
        }
        assert!(check("FADER", "faderLevel", &Value::Int(127)).is_ok());
    }

    #[test]
    fn every_value_of_a_real_console_fits_its_line() {
        fn walk(node: &Node, seen: &mut usize) {
            for (k, v) in &node.props {
                let not_applicable = matches!(
                    (k.as_str(), v.as_i64()),
                    ("inputPower", Some(-1)) | ("inputMicrophoneType", Some(11))
                );
                if rule(&node.name, k).is_some() && !not_applicable {
                    *seen += 1;
                    assert_eq!(check(&node.name, k, v), Ok(()), "{}.{k} = {v:?}", node.name);
                }
            }
            node.children.iter().for_each(|c| walk(c, seen));
        }
        let mut seen = 0;
        walk(&SimulatedConsole::realistic().tree.expect("tree"), &mut seen);
        assert!(seen > 2000, "{seen}");
    }
}
