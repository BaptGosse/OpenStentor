//! Human-readable names and values, shared by the restore preview and by comparisons.

use openstentor_i18n::{current, decimal, t, tr, tr_noop};
use openstentor_protocol::Value;

use crate::codes::Coded;
use crate::inputs::MicrophoneType;
use crate::mixes::{HeadphoneType, OutputMode, RecordingMultitrack};
use crate::pads::PlayMode;
use crate::settings::{Haptics, Language, MeterMode};
use crate::{level, processing};

const VALUE_WIDTH: usize = 32;

const DB_PROPERTIES: &[&str] =
    &["inputMicrophoneGain", "inputDigitalGain", "inputInstrumentGain", "padGain", "duckerDepth"];

/// Starting value of a setting that is right but that the restore makes the console overwrite.
pub(super) fn reset() -> String {
    tr!("reset by the console")
}

const PAD_COLOURS: [&str; 12] = [
    tr_noop!("Red"),
    tr_noop!("Orange"),
    tr_noop!("Amber"),
    tr_noop!("Yellow"),
    tr_noop!("Lime"),
    tr_noop!("Green"),
    tr_noop!("Turquoise"),
    tr_noop!("Sky blue"),
    tr_noop!("Blue"),
    tr_noop!("Violet"),
    tr_noop!("Purple"),
    tr_noop!("Pink"),
];

/// Names that keep their capital in the middle of a sentence.
const PROPER: &[&str] = &["Bluetooth", "Aural Exciter", "Big Bottom", "Compellor", "Aphex", "Streamer X"];

/// The text of a property, as the page where it is set calls it, to translate where it is shown.
fn label_of(property: &str) -> Option<&'static str> {
    Some(match property {
        "channelInputSource" => tr_noop!("Source"),
        "channelCurrentFxPreset" => tr_noop!("Effect preset"),
        "channelTalkbackEnable" => tr_noop!("Talkback"),
        "channelOutputMute" | "mixMute" => tr_noop!("Mute"),
        "channelBypassProcessing" => tr_noop!("Bypass processing"),
        "channelAdvancedProcessing" => tr_noop!("Advanced processing"),
        "channelPanOn" => tr_noop!("Pan"),
        "aphexOn" => tr_noop!("Aphex"),
        "eqOn" => tr_noop!("EQ"),
        "eqLowOn" => tr_noop!("EQ low band"),
        "eqMidOn" => tr_noop!("EQ mid band"),
        "eqHighOn" => tr_noop!("EQ high band"),
        "hpfOn" => tr_noop!("High-pass filter"),
        "noiseGateOn" => tr_noop!("Noise gate"),
        "deesserOn" => tr_noop!("De-esser"),
        "compressorOn" => tr_noop!("Compressor"),
        "channelDepth" => tr_noop!("Depth"),
        "channelSparkle" => tr_noop!("Sparkle"),
        "channelPunch" => tr_noop!("Punch"),
        "channelPan" => tr_noop!("Pan position"),
        "channelPanL" => tr_noop!("Left pan"),
        "channelPanR" => tr_noop!("Right pan"),
        "aphexBBTune" => tr_noop!("Big Bottom tune"),
        "aphexBBDrive" => tr_noop!("Big Bottom drive"),
        "aphexAETune" => tr_noop!("Aural Exciter tune"),
        "aphexAEMix" => tr_noop!("Aural Exciter mix"),
        "eqLowGain" => tr_noop!("EQ low gain"),
        "eqLowShelf" => tr_noop!("EQ low shelf"),
        "eqLowQ" => tr_noop!("EQ low Q"),
        "eqMidGain" => tr_noop!("EQ mid gain"),
        "eqMidBell" => tr_noop!("EQ mid bell"),
        "eqMidQ" => tr_noop!("EQ mid Q"),
        "eqHighGain" => tr_noop!("EQ high gain"),
        "eqHighBell" => tr_noop!("EQ high bell"),
        "eqHighQ" => tr_noop!("EQ high Q"),
        "hpfFrequency" => tr_noop!("High-pass filter frequency"),
        "hpfSlope" => tr_noop!("High-pass filter slope"),
        "noiseGateThreshold" => tr_noop!("Noise gate threshold"),
        "noiseGateAttack" => tr_noop!("Noise gate attack"),
        "noiseGateHold" => tr_noop!("Noise gate hold"),
        "noiseGateRelease" => tr_noop!("Noise gate release"),
        "noiseGateRange" => tr_noop!("Noise gate range"),
        "noiseGateHysteresis" => tr_noop!("Noise gate hysteresis"),
        "deesserThreshold" => tr_noop!("De-esser threshold"),
        "deesserRatio" => tr_noop!("De-esser ratio"),
        "deesserAttack" => tr_noop!("De-esser attack"),
        "deesserRelease" => tr_noop!("De-esser release"),
        "deesserGain" => tr_noop!("De-esser gain"),
        "deesserFrequency" => tr_noop!("De-esser frequency"),
        "compressorThreshold" => tr_noop!("Compressor threshold"),
        "compressorRatio" => tr_noop!("Compressor ratio"),
        "compressorAttack" => tr_noop!("Compressor attack"),
        "compressorRelease" => tr_noop!("Compressor release"),
        "compressorGain" => tr_noop!("Compressor gain"),
        "inputMicrophoneType" => tr_noop!("Microphone type"),
        "inputMicrophoneGain" => tr_noop!("Microphone gain"),
        "inputDigitalGain" => tr_noop!("Digital gain"),
        "inputInstrumentGain" => tr_noop!("Instrument gain"),
        "inputPower" => tr_noop!("Phantom power (48 V)"),
        "inputPhaseFlip" => tr_noop!("Phase flip"),
        "inputColour" | "headphoneColour" | "padColourIndex" => tr_noop!("Colour"),
        "mixDisabled" => tr_noop!("Disabled"),
        "outputMixMinus" => tr_noop!("Mix mode"),
        "faderLevel" | "streammixmixLevel" => tr_noop!("Level"),
        "streamerXPresetName" => tr_noop!("Preset name"),
        "streamerXPresetCreated" => tr_noop!("Preset created"),
        "activeStreamerXMixPreset" => tr_noop!("Active preset"),
        "outputMonLevel" => tr_noop!("Monitor level"),
        "outputBTLevel" => tr_noop!("Bluetooth level"),
        "outputMonFixed" => tr_noop!("Monitor fixed level"),
        "outputMonMute" => tr_noop!("Monitor mute"),
        "outputMonAutoMute" => tr_noop!("Monitor auto-mute"),
        "outputBTMute" => tr_noop!("Bluetooth mute"),
        "outputBTAutoMute" => tr_noop!("Bluetooth auto-mute"),
        "outputMultiBypass" => tr_noop!("Multitrack bypass"),
        "outputPrefader" => tr_noop!("Pre-fader"),
        "recordingProcessingBypass" => tr_noop!("Recording without processing"),
        "recordingMultitrackMode" => tr_noop!("Multitrack recording"),
        "headphoneType" => tr_noop!("Type"),
        "masterCompellorOn" => tr_noop!("Compellor"),
        "masterDelayOn" => tr_noop!("Output delay"),
        "masterCompellorThreshold" => tr_noop!("Compellor threshold"),
        "masterCompellorAttack" => tr_noop!("Compellor attack"),
        "masterCompellorRelease" => tr_noop!("Compellor release"),
        "masterCompellorGain" => tr_noop!("Compellor gain"),
        "masterDelaySeconds" => tr_noop!("Output delay time"),
        "duckerDepth" => tr_noop!("Ducker depth"),
        "reverbOn" => tr_noop!("Reverb"),
        "echoOn" => tr_noop!("Echo"),
        "voiceDisguiseOn" => tr_noop!("Voice disguise"),
        "robotOn" => tr_noop!("Robot"),
        "distortionOn" => tr_noop!("Distortion"),
        "pitchShiftOn" => tr_noop!("Pitch shift"),
        "reverbMix" => tr_noop!("Reverb mix"),
        "reverbLowCut" => tr_noop!("Reverb low cut"),
        "reverbHighCut" => tr_noop!("Reverb high cut"),
        "echoMix" => tr_noop!("Echo mix"),
        "echoDecay" => tr_noop!("Echo decay"),
        "echoDelay" => tr_noop!("Echo delay"),
        "echoLowCut" => tr_noop!("Echo low cut"),
        "echoHighCut" => tr_noop!("Echo high cut"),
        "distortionIntensity" => tr_noop!("Distortion intensity"),
        "reverbModel" => tr_noop!("Reverb model"),
        "robotMix" => tr_noop!("Robot type"),
        "pitchShiftSemitones" => tr_noop!("Pitch shift in semitones"),
        "lang" => tr_noop!("Language"),
        "screenDimAfterSeconds" => tr_noop!("Delay before dimming"),
        "screenBrightness" => tr_noop!("Brightness"),
        "activeButtonsBrightness" => tr_noop!("Brightness of lit buttons"),
        "inactiveButtonsBrightness" => tr_noop!("Brightness of unlit buttons"),
        "autoBrightness" => tr_noop!("Automatic brightness"),
        "metering" => tr_noop!("Meters"),
        "systemMidiControl" => tr_noop!("MIDI control"),
        "systemRecButtonSetting" => tr_noop!("Record button"),
        "systemHapticSetting" => tr_noop!("Vibration"),
        "systemDateTimezone" => tr_noop!("Time zone"),
        "systemDateTimeDaylightSavings" => tr_noop!("Daylight saving"),
        "systemDateTimeOnHome" => tr_noop!("Date and time on the home screen"),
        "systemDateTime24h" => tr_noop!("24-hour clock"),
        "padName" => tr_noop!("Name"),
        "padPlayMode" => tr_noop!("Play mode"),
        "padTriggerSend" => tr_noop!("Message sent"),
        "padMixerMode" => tr_noop!("Mixer action"),
        "padSIPCallSlot" => tr_noop!("Call slot"),
        "padEffectTriggerMode" => tr_noop!("Effect trigger"),
        "padMixerTriggerMode" => tr_noop!("Mixer trigger"),
        "padTriggerMode" => tr_noop!("Trigger mode"),
        "padTriggerType" => tr_noop!("Trigger type"),
        "padEffectInput" => tr_noop!("Effect input"),
        "padRCVSyncPadType" => tr_noop!("Sync pad type"),
        "padTriggerControl" => tr_noop!("Trigger control"),
        "padTriggerOn" => tr_noop!("Value when pressed"),
        "padTriggerOff" => tr_noop!("Value when released"),
        "padTriggerChannel" => tr_noop!("MIDI channel"),
        "padGain" => tr_noop!("Gain"),
        "padEnvStart" => tr_noop!("Sound start"),
        "padEnvFadeIn" => tr_noop!("Fade in"),
        "padEnvFadeOut" => tr_noop!("Fade out"),
        "padEnvStop" => tr_noop!("Sound end"),
        "padMixerFadeInSeconds" => tr_noop!("Mixer fade in"),
        "padMixerFadeOutSeconds" => tr_noop!("Mixer fade out"),
        "padLoop" => tr_noop!("Loop"),
        "padReplay" => tr_noop!("Replay"),
        "padMixerCensorCustom" => tr_noop!("Own sound"),
        "padMixerFadeExcludeHost" => tr_noop!("Leave the host alone"),
        "padMixerBackChannelMic2" => tr_noop!("Back channel to microphone 2"),
        "padMixerBackChannelMic3" => tr_noop!("Back channel to microphone 3"),
        "padMixerBackChannelMic4" => tr_noop!("Back channel to microphone 4"),
        "padMixerBackChannelUsb1Comms" => tr_noop!("Back channel to USB 1 chat"),
        "padMixerBackChannelUsb2Main" => tr_noop!("Back channel to USB 2 main"),
        "padMixerBackChannelBluetooth" => tr_noop!("Back channel to Bluetooth"),
        "padMixerBackChannelCallMe1" => tr_noop!("Back channel to caller 1"),
        "padMixerBackChannelCallMe2" => tr_noop!("Back channel to caller 2"),
        "padMixerBackChannelCallMe3" => tr_noop!("Back channel to caller 3"),
        "padTriggerCustom" => tr_noop!("Own message"),
        "outputMultiMode" => tr_noop!("USB multitrack mode"),
        "fxPresetContents" => tr_noop!("Effect preset contents"),
        "padFilePath" => tr_noop!("Sound file"),
        "padMixerCensorFilePath" => tr_noop!("Beep sound file"),
        _ => return None,
    })
}

/// `text` with its first letter in lower case, to follow a colon or other words: not for an
/// acronym or a proper name, nor in a language that keeps the capital of its nouns.
pub fn lowered(text: &str) -> String {
    let mut chars = text.chars();
    let (Some(first), second) = (chars.next(), chars.next()) else { return text.to_string() };
    let keeps = current() == "de"
        || PROPER.iter().any(|p| text.starts_with(p))
        || second.is_none_or(|c| c.is_uppercase() || c.is_ascii_digit());
    if keeps { text.to_string() } else { first.to_lowercase().chain(text.chars().skip(1)).collect() }
}

/// Readable name of a property, in the words of the page that sets it: "Microphone gain",
/// "Compressor", "EQ high gain". A property that no page names keeps its name on the console.
pub fn property_label(_node: &str, property: &str) -> String {
    label_of(property).map_or_else(|| property.to_string(), t)
}

/// What a change belongs to, then the change: "Channel 2: Microphone gain".
pub fn titled(title: &str, what: &str) -> String {
    tr!("{title}: {what}", title = title, what = what)
}

/// Splits `42 dB` into the number and the unit with its space.
fn split_unit(text: &str) -> Option<(&str, &str)> {
    let (number, unit) = text.split_once(char::is_whitespace)?;
    number.replace(',', ".").parse::<f64>().ok()?;
    Some((number, unit))
}

/// What changes, in words: "Microphone gain from 38 to 42 dB", "EQ turned off".
pub fn change(label: &str, from: &str, to: &str) -> String {
    let colour = |v: &str| v.starts_with('#');
    let (on, off) = (on_word(), off_word());
    if from.is_empty() && to.is_empty() {
        label.to_string()
    } else if from == reset() {
        tr!("{label} set again to {after}", label = label, after = to)
    } else if from == off && to == on {
        tr!("{label} turned on", label = label)
    } else if from == on && to == off {
        tr!("{label} turned off", label = label)
    } else if from == to || colour(from) || colour(to) {
        tr!("{label} changed", label = label)
    } else {
        match (split_unit(from), split_unit(to)) {
            (Some((number, unit)), Some((_, other))) if unit == other => {
                tr!("{label} from {before} to {after}", label = label, before = number, after = to)
            }
            _ => tr!("{label} from {before} to {after}", label = label, before = from, after = to),
        }
    }
}

/// `what` about `title`, as one sentence: "Channel 2: microphone gain from 38 to 42 dB".
pub fn sentence(title: &str, what: &str) -> String {
    titled(title, &lowered(what))
}

fn number(v: f64) -> String {
    let text = decimal(v, 3);
    let trimmed = if text.contains(['.', ',']) {
        text.trim_end_matches('0').trim_end_matches(['.', ','])
    } else {
        text.as_str()
    };
    if trimmed.is_empty() || trimmed == "-0" { "0".into() } else { trimmed.into() }
}

fn percent(fraction: f64) -> String {
    tr!("{percent}%", percent = (fraction * 100.0).round())
}

fn on_word() -> String {
    lowered(&t(tr_noop!("On")))
}

fn off_word() -> String {
    lowered(&t(tr_noop!("Off")))
}

fn none_word() -> String {
    tr!("none")
}

/// The words of a value whose meaning is established.
fn decoded(property: &str, n: f64) -> Option<String> {
    fn word<T: Coded>(code: i64, label: fn(T) -> &'static str) -> Option<String> {
        let value = T::from_code(code);
        (value.is_known() && value.certainty().is_established()).then(|| t(label(value)))
    }
    let code = n as i64;
    match property {
        "inputMicrophoneType" => word(code, MicrophoneType::label),
        "outputMixMinus" => word(code, OutputMode::label),
        "recordingMultitrackMode" => word(code, RecordingMultitrack::label),
        "headphoneType" => word(code, HeadphoneType::label),
        "systemHapticSetting" => word(code, Haptics::label),
        "metering" => word(code, MeterMode::label),
        "padPlayMode" => match PlayMode::from_raw(i32::try_from(code).ok()?) {
            PlayMode::Toggle => Some(t(tr_noop!("Toggle"))),
            PlayMode::Hold => Some(t(tr_noop!("Hold"))),
            PlayMode::OneShot => Some(t(tr_noop!("One shot"))),
            PlayMode::Other(_) => None,
        },
        "padColourIndex" if code < 0 => Some(none_word()),
        "padColourIndex" => PAD_COLOURS.get(usize::try_from(code).ok()?).map(|c| lowered(&t(c))),
        "channelCurrentFxPreset" if code < 0 => Some(none_word()),
        "channelCurrentFxPreset" => {
            let preset = processing::FxPreset::from_code(code);
            preset.certainty().is_established().then(|| t(preset.label()))
        }
        "faderLevel" => {
            let position = level::fader_position(code, level::FADER_STEPS);
            Some(level::format_db(level::position_to_db(position)))
        }
        "outputMonLevel" | "outputBTLevel" => Some(percent(n)),
        "screenBrightness" | "activeButtonsBrightness" | "inactiveButtonsBrightness" => {
            Some(percent(n / 255.0))
        }
        "autoBrightness" | "systemMidiControl" => Some(if code != 0 { on_word() } else { off_word() }),
        "screenDimAfterSeconds" => Some(match code {
            0 => lowered(&t(tr_noop!("Never"))),
            s if s % 60 == 0 => tr!("{minutes} min", minutes = s / 60),
            s => tr!("{seconds} s", seconds = s),
        }),
        _ => {
            let param = processing::param(property).filter(|p| p.certainty.is_established())?;
            Some(param.format(n))
        }
    }
}

fn colour(text: &str) -> Option<String> {
    let hex = text.trim_start_matches('#');
    (hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit())).then(|| format!("#{}", &hex[2..]))
}

/// A text between quotation marks, the way the language writes them.
fn quoted(text: &str) -> String {
    tr!("\"{text}\"", text = text)
}

/// A value as the user reads it: units where they are known, on and off for switches.
pub fn format_value(property: &str, value: &Value) -> String {
    match value {
        Value::Bool(b) => {
            if *b {
                on_word()
            } else {
                off_word()
            }
        }
        Value::Int(_) | Value::Int64(_) | Value::Double(_) => {
            let n = value.as_f64().unwrap_or_default();
            if property == "channelInputSource" {
                return if n < 0.0 { none_word() } else { crate::inputs::source_shown(n as i64) };
            }
            if property == "inputPower" {
                return match n as i64 {
                    1 => on_word(),
                    0 => off_word(),
                    _ => tr!("not available"),
                };
            }
            if let Some(words) = decoded(property, n) {
                return words;
            }
            if DB_PROPERTIES.contains(&property) { tr!("{value} dB", value = number(n)) } else { number(n) }
        }
        Value::String(s) if property == "lang" => {
            Language::from_code(s).map_or_else(|| s.clone(), |l| l.label().to_string())
        }
        Value::String(s) if property.to_ascii_lowercase().contains("colour") => {
            colour(s).unwrap_or_else(|| s.clone())
        }
        Value::String(s) if s.chars().count() > VALUE_WIDTH => {
            quoted(&format!("{}…", s.chars().take(VALUE_WIDTH).collect::<String>()))
        }
        Value::String(s) => quoted(s),
        Value::Void | Value::Undefined => none_word(),
        Value::Array(_) | Value::Binary(_) => lowered(&t(tr_noop!("Data"))),
    }
}

/// "Pad 3" or `Pad 3 "Robot"`; `index` is the pad index (the first pad is 0).
pub fn pad_label(index: i32, name: &str) -> String {
    let number = i64::from(index) + 1;
    if name.is_empty() {
        tr!("Pad {number}", number = number)
    } else {
        tr!("Pad {number} \"{name}\"", number = number, name = name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn properties_read_like_the_console_names_them() {
        assert_eq!(property_label("INPUTSOURCE", "inputMicrophoneGain"), "Microphone gain");
        assert_eq!(property_label("CHANNEL", "compressorOn"), "Compressor");
        assert_eq!(property_label("CHANNEL", "eqHighGain"), "EQ high gain");
        assert_eq!(property_label("CHANNEL", "hpfFrequency"), "High-pass filter frequency");
        assert_eq!(property_label("PAD", "padEnvFadeIn"), "Fade in");
        assert_eq!(property_label("CHANNEL", "futureThing"), "futureThing");
        assert_eq!(property_label("MIX", "mixMute"), "Mute");
        assert_eq!(property_label("OUTPUT", "outputMultiMode"), "USB multitrack mode");
    }

    #[test]
    fn values_carry_their_units() {
        assert_eq!(format_value("inputMicrophoneGain", &Value::Int(38)), "38 dB");
        assert_eq!(format_value("padGain", &Value::Double(-12.0)), "-12 dB");
        assert_eq!(format_value("inputPower", &Value::Int(1)), "on");
        assert_eq!(format_value("inputPower", &Value::Int(-1)), "not available");
        assert_eq!(format_value("eqOn", &Value::Bool(false)), "off");
        assert_eq!(format_value("inputColour", &Value::String("ffd43580".into())), "#d43580");
        assert_eq!(format_value("inputMicrophoneType", &Value::Int(4)), "PodMic");
        assert_eq!(format_value("inputMicrophoneType", &Value::Int(99)), "99", "unknown codes stay numbers");
        assert_eq!(format_value("faderLevel", &Value::Int(0)), "-inf");
        assert_eq!(format_value("padColourIndex", &Value::Int(6)), "turquoise");
        assert_eq!(format_value("screenDimAfterSeconds", &Value::Int(300)), "5 min");
        assert_eq!(format_value("screenBrightness", &Value::Int(255)), "100%");
        assert_eq!(pad_label(2, "Robot"), "Pad 3 \"Robot\"");
    }

    #[test]
    fn changes_read_as_sentences() {
        assert_eq!(change("Microphone gain", "38 dB", "42 dB"), "Microphone gain from 38 to 42 dB");
        assert_eq!(change("Level", "-inf", "-6.0 dB"), "Level from -inf to -6.0 dB");
        assert_eq!(change("EQ", "on", "off"), "EQ turned off");
        assert_eq!(change("Colour", "#112233", "#445566"), "Colour changed");
        assert_eq!(
            change("EQ high gain", "+2.2 dB", "+2.2 dB"),
            "EQ high gain changed",
            "finer than what is shown"
        );
        assert_eq!(change("Instrument gain", &reset(), "20 dB"), "Instrument gain set again to 20 dB");
        assert_eq!(change("Removed", "", ""), "Removed");
        assert_eq!(change("Name", "\"1 a\"", "\"2 a\""), "Name from \"1 a\" to \"2 a\"");
        assert_eq!(
            sentence("Channel 2", "Microphone gain from 38 to 42 dB"),
            "Channel 2: microphone gain from 38 to 42 dB"
        );
        assert_eq!(sentence("Channel 2", "EQ turned off"), "Channel 2: EQ turned off");
        assert_eq!(sentence("Outputs", "Bluetooth mute turned on"), "Outputs: Bluetooth mute turned on");
        assert_eq!(sentence("Channel 2", "Aphex turned on"), "Channel 2: Aphex turned on");
    }
}
