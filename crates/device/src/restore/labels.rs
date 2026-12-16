//! Human-readable names and values, shared by the restore preview and by comparisons.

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
pub(super) const RESET: &str = "reset by the console";

const PAD_COLOURS: [&str; 12] = [
    "red",
    "orange",
    "amber",
    "yellow",
    "lime",
    "green",
    "turquoise",
    "sky blue",
    "blue",
    "violet",
    "purple",
    "pink",
];

/// Names that keep their capital in the middle of a sentence.
const PROPER: &[&str] = &["Bluetooth", "Aural Exciter", "Big Bottom"];

const WORDS: &[(&str, &str)] = &[
    ("eq", "EQ"),
    ("hpf", "HPF"),
    ("fx", "FX"),
    ("bt", "Bluetooth"),
    ("rc", "RC"),
    ("sip", "SIP"),
    ("midi", "MIDI"),
    ("usb", "USB"),
    ("gui", "screen"),
    ("rcv", "RCV"),
    ("db", "dB"),
];

fn override_label(property: &str) -> Option<&'static str> {
    Some(match property {
        "inputMicrophoneGain" => "Microphone gain",
        "inputDigitalGain" => "Digital gain",
        "inputInstrumentGain" => "Instrument gain",
        "inputPower" => "Phantom power (48 V)",
        "inputPhaseFlip" => "Phase flip",
        "inputColour" | "headphoneColour" | "padColourIndex" => "Colour",
        "inputMicrophoneType" => "Microphone type",
        "inputType" => "Input type",
        "channelOutputMute" | "mixMute" => "Mute",
        "channelInputSource" => "Source",
        "outputBTLevel" => "Bluetooth level",
        "outputMonLevel" => "Monitor level",
        "outputBTMute" => "Bluetooth mute",
        "outputMonMute" => "Monitor mute",
        "padGain" => "Gain",
        "padName" => "Name",
        "padLoop" => "Loop",
        "padReplay" => "Replay",
        "padPlayMode" => "Play mode",
        "screenBrightness" => "Brightness",
        "autoBrightness" => "Automatic brightness",
        "activeButtonsBrightness" => "Brightness of lit buttons",
        "inactiveButtonsBrightness" => "Brightness of unlit buttons",
        "screenDimAfterSeconds" => "Delay before dimming",
        "lang" => "Language",
        "metering" => "Meters",
        "systemHapticSetting" => "Vibration",
        "systemMidiControl" => "MIDI control",
        "outputMixMinus" => "Mix",
        "outputMultiMode" => "USB multitrack mode",
        "recordingMultitrackMode" => "Multitrack recording",
        "channelCurrentFxPreset" => "Effect preset",
        "aphexBBOn" => "Big Bottom on",
        "aphexBBTune" => "Big Bottom tune",
        "aphexBBDrive" => "Big Bottom drive",
        "aphexAEOn" => "Aural Exciter on",
        "aphexAETune" => "Aural Exciter tune",
        "aphexAEMix" => "Aural Exciter mix",
        "themeId" => "Theme",
        "duckerDepth" => "Ducker depth",
        _ => return None,
    })
}

fn strip_prefix<'a>(node: &str, property: &'a str) -> &'a str {
    let prefix = match node {
        "CHANNEL" => "channel",
        "INPUTSOURCE" => "input",
        "PAD" => "pad",
        "OUTPUT" => "output",
        "HEADPHONE" => "headphone",
        "MIX" | "RCSYNCMIX" => "mix",
        "SYSTEM" => "system",
        _ => return property,
    };
    match property.strip_prefix(prefix) {
        Some(rest) if rest.chars().next().is_some_and(char::is_uppercase) => rest,
        _ => property,
    }
}

fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut previous: Option<char> = None;
    for c in text.chars() {
        let boundary = previous.is_some_and(|p| {
            (p.is_lowercase() && c.is_uppercase())
                || (p.is_ascii_digit() != c.is_ascii_digit() && p.is_alphanumeric() && c.is_alphanumeric())
        });
        if boundary {
            out.push(std::mem::take(&mut current));
        }
        current.extend(c.to_lowercase());
        previous = Some(c);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Readable name of a property: "Microphone gain", "Compressor on", "EQ high gain".
pub fn property_label(node: &str, property: &str) -> String {
    if let Some(label) = override_label(property) {
        return label.to_string();
    }
    let parts: Vec<String> = words(strip_prefix(node, property))
        .into_iter()
        .map(|w| WORDS.iter().find(|(k, _)| *k == w).map_or(w, |(_, v)| (*v).to_string()))
        .collect();
    let text = parts.join(" ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if first.is_lowercase() => first.to_uppercase().chain(chars).collect(),
        _ => text,
    }
}

/// Drops a trailing "on" from the name of a switch, so that "Compressor on" reads
/// "Compressor turned on" once the values are added.
pub fn switch_label(label: &str) -> String {
    match label.strip_suffix(" on") {
        Some(rest) if !rest.is_empty() => rest.to_string(),
        _ => label.to_string(),
    }
}

/// Splits `42 dB` into the number and the unit with its space.
fn split_unit(text: &str) -> Option<(&str, &str)> {
    let (number, unit) = text.split_once(' ')?;
    number.parse::<f64>().ok()?;
    Some((number, unit))
}

/// What changes, in words: "Microphone gain from 38 to 42 dB", "EQ turned off".
pub fn change(label: &str, from: &str, to: &str) -> String {
    let colour = |v: &str| v.starts_with('#');
    match (from, to) {
        ("", "") => label.to_string(),
        (RESET, to) => format!("{label} set again to {to}"),
        ("off", "on") => format!("{label} turned on"),
        ("on", "off") => format!("{label} turned off"),
        (a, b) if colour(a) || colour(b) => format!("{label} changed"),
        (a, b) => match (split_unit(a), split_unit(b)) {
            (Some((number, unit)), Some((_, other))) if unit == other => {
                format!("{label} from {number} to {b}")
            }
            _ => format!("{label} from {a} to {b}"),
        },
    }
}

/// `what` about `title`, as one sentence: "Channel 2: microphone gain from 38 to 42 dB".
pub fn sentence(title: &str, what: &str) -> String {
    let mut chars = what.chars();
    let (first, second) = (chars.next(), chars.next());
    let name = PROPER.iter().any(|p| what.starts_with(p));
    let acronym = second.is_none_or(|c| c.is_uppercase() || c.is_ascii_digit());
    match first {
        Some(c) if !name && !acronym => {
            format!("{title}: {}{}", c.to_lowercase(), &what[c.len_utf8()..])
        }
        _ => format!("{title}: {what}"),
    }
}

fn number(v: f64) -> String {
    let text = format!("{v:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-0" { "0".into() } else { text.into() }
}

fn percent(fraction: f64) -> String {
    format!("{}%", (fraction * 100.0).round())
}

/// The words of a value whose meaning is established.
fn decoded(property: &str, n: f64) -> Option<String> {
    fn word<T: Coded>(code: i64, label: fn(T) -> &'static str) -> Option<String> {
        let value = T::from_code(code);
        (value.is_known() && value.certainty().is_established()).then(|| label(value).to_string())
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
            PlayMode::Toggle => Some("Toggle".into()),
            PlayMode::Hold => Some("Hold".into()),
            PlayMode::OneShot => Some("One shot".into()),
            PlayMode::Other(_) => None,
        },
        "padColourIndex" if code < 0 => Some("none".into()),
        "padColourIndex" => PAD_COLOURS.get(usize::try_from(code).ok()?).map(|c| (*c).to_string()),
        "channelCurrentFxPreset" if code < 0 => Some("none".into()),
        "channelCurrentFxPreset" => {
            let preset = processing::FxPreset::from_code(code);
            preset.certainty().is_established().then(|| preset.label().to_string())
        }
        "faderLevel" => {
            let position = level::fader_position(code, level::FADER_STEPS);
            Some(level::format_db(level::position_to_db(position)))
        }
        "outputMonLevel" | "outputBTLevel" => Some(percent(n)),
        "screenBrightness" | "activeButtonsBrightness" | "inactiveButtonsBrightness" => {
            Some(percent(n / 255.0))
        }
        "autoBrightness" => Some(if code != 0 { "on" } else { "off" }.into()),
        "systemMidiControl" => Some(if code != 0 { "on" } else { "off" }.into()),
        "screenDimAfterSeconds" => Some(match code {
            0 => "never".into(),
            s if s % 60 == 0 => format!("{} min", s / 60),
            s => format!("{s} s"),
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

/// A value as the user reads it: units where they are known, on and off for switches.
pub fn format_value(property: &str, value: &Value) -> String {
    match value {
        Value::Bool(b) => if *b { "on" } else { "off" }.into(),
        Value::Int(_) | Value::Int64(_) | Value::Double(_) => {
            let n = value.as_f64().unwrap_or_default();
            if property == "channelInputSource" {
                return if n < 0.0 { "none".into() } else { crate::inputs::source_label(n as i64).text };
            }
            if property == "inputPower" {
                return match n as i64 {
                    1 => "on".into(),
                    0 => "off".into(),
                    _ => "not available".into(),
                };
            }
            if let Some(words) = decoded(property, n) {
                return words;
            }
            if DB_PROPERTIES.contains(&property) { format!("{} dB", number(n)) } else { number(n) }
        }
        Value::String(s) if property == "lang" => {
            Language::from_code(s).map_or_else(|| s.clone(), |l| l.label().to_string())
        }
        Value::String(s) if property.to_ascii_lowercase().contains("colour") => {
            colour(s).unwrap_or_else(|| s.clone())
        }
        Value::String(s) if s.chars().count() > VALUE_WIDTH => {
            format!("\"{}…\"", s.chars().take(VALUE_WIDTH).collect::<String>())
        }
        Value::String(s) => format!("\"{s}\""),
        Value::Void | Value::Undefined => "none".into(),
        Value::Array(_) | Value::Binary(_) => "data".into(),
    }
}

/// "Pad 3" or `Pad 3 "Robot"`; `index` is the pad index (the first pad is 0).
pub fn pad_label(index: i32, name: &str) -> String {
    let number = i64::from(index) + 1;
    if name.is_empty() { format!("Pad {number}") } else { format!("Pad {number} \"{name}\"") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn properties_read_like_the_console_names_them() {
        assert_eq!(property_label("INPUTSOURCE", "inputMicrophoneGain"), "Microphone gain");
        assert_eq!(property_label("CHANNEL", "compressorOn"), "Compressor on");
        assert_eq!(property_label("CHANNEL", "eqHighGain"), "EQ high gain");
        assert_eq!(property_label("CHANNEL", "hpfFrequency"), "HPF frequency");
        assert_eq!(property_label("PAD", "padEnvFadeIn"), "Env fade in");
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
        assert_eq!(change("Instrument gain", RESET, "20 dB"), "Instrument gain set again to 20 dB");
        assert_eq!(change("Removed", "", ""), "Removed");
        assert_eq!(change("Name", "\"1 a\"", "\"2 a\""), "Name from \"1 a\" to \"2 a\"");
        assert_eq!(
            sentence("Channel 2", "Microphone gain from 38 to 42 dB"),
            "Channel 2: microphone gain from 38 to 42 dB"
        );
        assert_eq!(sentence("Channel 2", "EQ turned off"), "Channel 2: EQ turned off");
        assert_eq!(sentence("Outputs", "Bluetooth mute turned on"), "Outputs: Bluetooth mute turned on");
    }
}
