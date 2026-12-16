//! Human-readable names and values, shared by the restore preview and by comparisons.

use opencaster_protocol::Value;

const VALUE_WIDTH: usize = 32;

const DB_PROPERTIES: &[&str] =
    &["inputMicrophoneGain", "inputDigitalGain", "inputInstrumentGain", "padGain", "duckerDepth"];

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
        "screenBrightness" => "Screen brightness",
        "screenDimAfterSeconds" => "Screen dim delay",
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
/// "Compressor off → on" once the values are added.
pub fn switch_label(label: &str) -> String {
    match label.strip_suffix(" on") {
        Some(rest) if !rest.is_empty() => rest.to_string(),
        _ => label.to_string(),
    }
}

fn number(v: f64) -> String {
    let text = format!("{v:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-0" { "0".into() } else { text.into() }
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
            if property == "inputPower" {
                return match n as i64 {
                    1 => "on".into(),
                    0 => "off".into(),
                    _ => "not available".into(),
                };
            }
            if DB_PROPERTIES.contains(&property) { format!("{} dB", number(n)) } else { number(n) }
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
        assert_eq!(property_label("OUTPUT", "outputMultiMode"), "Multi mode");
    }

    #[test]
    fn values_carry_their_units() {
        assert_eq!(format_value("inputMicrophoneGain", &Value::Int(38)), "38 dB");
        assert_eq!(format_value("padGain", &Value::Double(-12.0)), "-12 dB");
        assert_eq!(format_value("inputPower", &Value::Int(1)), "on");
        assert_eq!(format_value("inputPower", &Value::Int(-1)), "not available");
        assert_eq!(format_value("eqOn", &Value::Bool(false)), "off");
        assert_eq!(format_value("inputColour", &Value::String("ffd43580".into())), "#d43580");
        assert_eq!(format_value("compressorRatio", &Value::Double(0.408248)), "0.408");
        assert_eq!(pad_label(2, "Robot"), "Pad 3 \"Robot\"");
    }
}
