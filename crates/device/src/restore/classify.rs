//! Which properties a restore may write.
//!
//! Every property is in exactly one class. Only the allow list is ever written; the deny list
//! says why a property is left alone; guarded properties are written only when the user opts in
//! to the matching danger and the change raises it; whatever is in no list is reported and never
//! written, so a property added by a newer firmware cannot be written by accident.

use opencaster_protocol::Value;

use super::{Category, Stage};
use crate::processing::{self, Scope};
use crate::snapshot::is_sensitive;

/// Gain increase, in dB, above which a restore asks for confirmation.
pub const GAIN_RAISE_LIMIT_DB: f64 = 6.0;

/// Why a property is never written by a restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Denied {
    /// Changes by itself while the console runs (meters, playback, selections).
    LiveState,
    /// A one-shot command to the console, not a setting.
    Request,
    /// Credentials, account data and anything that identifies a person or a network.
    Credential,
    /// Position of a fader, knob or button; the hardware decides.
    HardwarePosition,
    /// The level a physical channel actually plays; writing it cuts the sound on a real console.
    PhysicalLevel,
    /// Identity of the console, of the show or of the node itself.
    Identity,
    /// Network, services and account links.
    Network,
    /// Audio engine and ports of this hardware.
    Hardware,
    /// Changed by the structure stage only.
    Structure,
    /// Recordings and storage volumes.
    Storage,
    /// The console computes it from another setting; writing it directly is wrong.
    Derived,
}

impl Denied {
    pub fn reason(self) -> &'static str {
        match self {
            Denied::LiveState => "live state of the console",
            Denied::Request => "a command to the console, not a setting",
            Denied::Credential => "credentials and identifying data are never restored",
            Denied::HardwarePosition => "set by the physical control",
            Denied::PhysicalLevel => "a physical level, written by the console itself",
            Denied::Identity => "identifies the console or the show",
            Denied::Network => "network and account settings are not part of a show restore",
            Denied::Hardware => "describes this hardware",
            Denied::Structure => "changed by the structure stage",
            Denied::Storage => "recordings and storage are not part of a show",
            Denied::Derived => "the console derives it from another setting",
        }
    }
}

/// A kind of change that can hurt equipment or ears; each one is off by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Danger {
    /// 48 V phantom power turned on.
    Phantom,
    /// A gain raised by more than [`GAIN_RAISE_LIMIT_DB`].
    GainRaise,
    /// A monitor or headphone level raised, or headphones set to high sensitivity.
    MonitorLevel,
    /// The monitor output set to a fixed level, which unmutes the speakers.
    Speakers,
}

impl Danger {
    pub const ALL: [Danger; 4] = [Danger::Phantom, Danger::GainRaise, Danger::MonitorLevel, Danger::Speakers];

    pub fn label(self) -> &'static str {
        match self {
            Danger::Phantom => "48 V phantom power",
            Danger::GainRaise => "Gains raised by more than 6 dB",
            Danger::MonitorLevel => "Monitor and headphone levels raised",
            Danger::Speakers => "Monitor output set to a fixed level",
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Danger::Phantom => "48 V can damage ribbon and some dynamic microphones plugged into the input",
            Danger::GainRaise => "a large gain increase can cause feedback, clipping or a sudden loud sound",
            Danger::MonitorLevel => "a higher monitor level can be loud in the headphones or speakers",
            Danger::Speakers => "writing it clears the monitor mute and can open the speakers",
        }
    }

    /// Whether going from `before` to `after` is the risky direction.
    pub fn raises(self, property: &str, before: &Value, after: &Value) -> bool {
        let (Some(b), Some(a)) = (before.as_f64(), after.as_f64()) else { return false };
        match self {
            Danger::Phantom => a >= 1.0 && b < 1.0,
            Danger::GainRaise => a - b > GAIN_RAISE_LIMIT_DB,
            Danger::MonitorLevel if property == "headphoneType" => a == 1.0 && b != 1.0,
            Danger::MonitorLevel => a > b,
            Danger::Speakers => (a - b).abs() > f64::EPSILON,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Restorable.
    Write,
    /// Restorable, but dangerous when the change goes in the risky direction.
    Guarded(Danger),
    Deny(Denied),
    /// Compared and reported, never written; the text says what to do by hand.
    Report(&'static str),
    /// Not in any list.
    Unclassified,
}

/// What a restore does with a whole kind of node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeRule {
    /// Properties are classified one by one.
    Restore,
    Ignore(Denied),
    /// Not in any list; reported once.
    Unknown,
}

pub fn node_rule(name: &str) -> NodeRule {
    match name {
        "CHANNEL" | "INPUTSOURCE" | "EFFECTS_PARAMETERS" | "MASTERCHANNEL" | "DUCKER" | "FXPRESETS"
        | "FXPRESET" | "MIX" | "RCSYNCMIX" | "MIXMINUSES" | "RCSYNCMIXMINUES" | "STREAMERXMIXPRESET"
        | "STREAMERXSTREAMMIX" | "OUTPUT" | "HEADPHONE" | "AUDIO" | "SOUNDPADS" | "PAD" | "PADEFFECTS"
        | "GUI" | "THEME" | "SYSTEM" => NodeRule::Restore,
        "PHYSICALINTERFACE" => NodeRule::Ignore(Denied::HardwarePosition),
        "RECBUTTON" | "RECORDER" | "PLAYER" | "EMERGENCYMUTE" | "ENCODER" | "APP" | "PADRECORDER" => {
            NodeRule::Ignore(Denied::LiveState)
        }
        "NETWORK" | "SIPCALLSLOTS" | "SIPCALLING" | "SIPADVANCED" | "SIPPHONEBOOKARRAY" | "RADIO"
        | "RADIORX" => NodeRule::Ignore(Denied::Network),
        "OAUTH" => NodeRule::Ignore(Denied::Credential),
        "SHOWS" | "CURRENTSHOW" | "SHOWCONTROL" | "TEST" | "BUILD" => NodeRule::Ignore(Denied::Identity),
        "RECORDINGS" => NodeRule::Ignore(Denied::Storage),
        _ => NodeRule::Unknown,
    }
}

/// Category and stage of the properties of a restorable node.
pub fn placement(node: &str) -> (Category, Stage) {
    match node {
        "INPUTSOURCE" => (Category::Channels, Stage::Inputs),
        "CHANNEL" => (Category::Channels, Stage::Processing),
        "EFFECTS_PARAMETERS" | "MASTERCHANNEL" | "DUCKER" | "FXPRESETS" | "FXPRESET" => {
            (Category::Processing, Stage::Processing)
        }
        "MIX" | "RCSYNCMIX" | "MIXMINUSES" | "RCSYNCMIXMINUES" | "STREAMERXMIXPRESET"
        | "STREAMERXSTREAMMIX" | "OUTPUT" | "HEADPHONE" | "AUDIO" => (Category::Mixes, Stage::Mixes),
        "SOUNDPADS" | "PAD" | "PADEFFECTS" => (Category::Pads, Stage::Pads),
        "GUI" | "THEME" => (Category::Screen, Stage::Settings),
        _ => (Category::Other, Stage::Settings),
    }
}

const CHANNEL_SETTINGS: &[&str] = &["channelInputSource", "channelTalkbackEnable", "channelOutputMute"];

const EFFECT_SETTINGS: &[&str] = &[
    "reverbOn",
    "echoOn",
    "voiceDisguiseOn",
    "robotLevel",
    "robotMix",
    "robotOn",
    "distortionIntensity",
    "distortionOn",
    "pitchShiftSemitones",
    "pitchShiftOn",
    "echoDecay",
    "echoMix",
    "echoDelay",
    "echoHighCut",
    "echoLowCut",
    "reverbModel",
    "reverbHighCut",
    "reverbLowCut",
    "reverbMix",
];

const PAD_SETTINGS: &[&str] = &[
    "padColourIndex",
    "padLoop",
    "padReplay",
    "padName",
    "padPlayMode",
    "padEnvStart",
    "padEnvFadeIn",
    "padEnvFadeOut",
    "padEnvStop",
    "padMixerMode",
    "padMixerTriggerMode",
    "padMixerCensorCustom",
    "padMixerFadeInSeconds",
    "padMixerFadeOutSeconds",
    "padMixerFadeExcludeHost",
    "padRCVSyncPadType",
    "padEffectInput",
    "padEffectTriggerMode",
    "padSIPPhoneBookEntry",
    "padSIPCallSlot",
    "padSIPQdLock",
    "padTriggerMode",
    "padTriggerSend",
    "padTriggerType",
    "padTriggerCustom",
    "padTriggerControl",
    "padTriggerChannel",
    "padTriggerOn",
    "padTriggerOff",
];

const GUI_SETTINGS: &[&str] = &[
    "lang",
    "screenDimAfterSeconds",
    "screenBrightness",
    "inactiveButtonsBrightness",
    "activeButtonsBrightness",
    "autoBrightness",
    "metering",
    "eqParamModeLow",
    "eqParamModeMid",
    "eqParamModeHigh",
];

const SYSTEM_SETTINGS: &[&str] = &[
    "systemMidiControl",
    "systemDateTimezone",
    "systemDateTimeDaylightSavings",
    "systemDateTimeOnHome",
    "systemDateTime24h",
    "systemHapticSetting",
    "systemRecButtonSetting",
];

const SYSTEM_DENIED: &[(&str, Denied)] = &[
    ("systemFirmwareVersion", Denied::Identity),
    ("systemName", Denied::Identity),
    ("boardType", Denied::Identity),
    ("systemChannelSelected", Denied::LiveState),
    ("systemMixSelected", Denied::LiveState),
    ("engineMode", Denied::LiveState),
    ("lastRecordingID", Denied::LiveState),
    ("transferModeType", Denied::Storage),
    ("remountPadStorage", Denied::Storage),
    ("usb1Connected", Denied::LiveState),
    ("usbHostOnUsb2", Denied::Hardware),
    ("usbHostUnspportedFirmware", Denied::Hardware),
    ("badPadDetected", Denied::LiveState),
    ("shareAnom", Denied::LiveState),
    ("shareResource", Denied::LiveState),
    ("rcSyncState", Denied::LiveState),
    ("rcSyncDeviceModel", Denied::LiveState),
    ("rcSyncCaptureMode", Denied::LiveState),
];

/// Properties no restore may ever write, whatever a show says. The engine checks every write
/// against this list again just before sending it.
const FORBIDDEN: &[&str] = &[
    "mixLevelWithAnchor",
    "inputType",
    "storageVolumeErase",
    "showControlNewFromDefault",
    "showControlNewFromDefaultMuted",
    "showControlImport",
    "showControlDelete",
    "showControlExportImport",
    "showControlExport",
    "updateResetAfterFWURequested",
    "updateResetDeviceRequested",
    "updateRebootRequested",
    "updateInitiateRequested",
    "powerOffRequest",
    "transferModeType",
    "remountPadStorage",
];

/// True for a property that must never be written by a restore.
pub fn is_forbidden(property: &str) -> bool {
    FORBIDDEN.contains(&property) || is_sensitive(property)
}

fn is_channel_setting(property: &str) -> bool {
    CHANNEL_SETTINGS.contains(&property)
        || processing::param(property).is_some_and(|p| p.scope() == Scope::Channel)
}

/// Classifies one property of a node of kind `node`.
pub fn classify(node: &str, property: &str) -> Verdict {
    if is_sensitive(property) {
        return Verdict::Deny(Denied::Credential);
    }
    let lower = property.to_ascii_lowercase();
    if lower.ends_with("request") || lower.ends_with("requested") {
        return Verdict::Deny(Denied::Request);
    }
    if property != "metering" && ["meter", "pressed", "progress", "update"].iter().any(|w| lower.contains(w))
    {
        return Verdict::Deny(Denied::LiveState);
    }
    let write = |listed: bool| if listed { Verdict::Write } else { Verdict::Unclassified };
    match (node, property) {
        (_, "mixLevelWithAnchor") => Verdict::Deny(Denied::PhysicalLevel),
        ("CHANNEL", "channelWirelessMute" | "channelCueEnable") => Verdict::Deny(Denied::LiveState),
        ("CHANNEL", p) => write(is_channel_setting(p)),
        ("INPUTSOURCE", "inputId") => Verdict::Deny(Denied::Identity),
        ("INPUTSOURCE", "inputSipCallSlot" | "inputRcvAudioSourceType") => Verdict::Deny(Denied::LiveState),
        ("INPUTSOURCE", "inputType") => Verdict::Deny(Denied::Derived),
        ("INPUTSOURCE", "inputPower") => Verdict::Guarded(Danger::Phantom),
        ("INPUTSOURCE", "inputMicrophoneGain" | "inputDigitalGain" | "inputInstrumentGain") => {
            Verdict::Guarded(Danger::GainRaise)
        }
        ("INPUTSOURCE", "inputColour" | "inputPhaseFlip" | "inputMicrophoneType") => Verdict::Write,
        ("MIX" | "RCSYNCMIX", "mixMute" | "mixDisabled") => Verdict::Write,
        ("MIX" | "RCSYNCMIX", "mixLink") => Verdict::Deny(Denied::Derived),
        ("MIXMINUSES" | "RCSYNCMIXMINUES", "outputMixMinus") => Verdict::Write,
        ("STREAMERXMIXPRESET", "streamerXPresetName" | "streamerXPresetCreated") => Verdict::Write,
        ("STREAMERXSTREAMMIX", "streammixmixLevel") => Verdict::Write,
        ("OUTPUT", "outputMonAutoMuteActive" | "outputBTAutoMuteActive") => Verdict::Deny(Denied::LiveState),
        ("OUTPUT", "outputMonLevel" | "outputBTLevel") => Verdict::Guarded(Danger::MonitorLevel),
        ("OUTPUT", "outputMonFixed") => Verdict::Guarded(Danger::Speakers),
        (
            "OUTPUT",
            "outputMonAutoMute"
            | "outputMonMute"
            | "outputBTAutoMute"
            | "outputBTMute"
            | "outputMultiMode"
            | "outputMultiBypass"
            | "outputPrefader"
            | "recordingCompressionQuality"
            | "recordingMultitrackMode"
            | "recordingProcessingBypass",
        ) => Verdict::Write,
        ("HEADPHONE", "headphoneType") => Verdict::Guarded(Danger::MonitorLevel),
        ("HEADPHONE", "headphoneColour") => Verdict::Write,
        ("HEADPHONE", p) if p.to_ascii_lowercase().contains("level") => {
            Verdict::Guarded(Danger::MonitorLevel)
        }
        ("MASTERCHANNEL", p) => write(processing::param(p).is_some_and(|x| x.scope() == Scope::Master)),
        ("DUCKER", "duckerDepth") => Verdict::Write,
        ("EFFECTS_PARAMETERS", "effectsIdx") | ("FXPRESET", "fxPresetIdx") => Verdict::Deny(Denied::Identity),
        ("EFFECTS_PARAMETERS", p) => write(EFFECT_SETTINGS.contains(&p)),
        ("FXPRESET", "fxPresetContents") => Verdict::Write,
        ("AUDIO", "activeStreamerXMixPreset") => Verdict::Write,
        ("AUDIO", _) => Verdict::Deny(Denied::Hardware),
        ("PAD", "padIdx" | "padIsInternal") => Verdict::Deny(Denied::Identity),
        ("PAD", "padType") => Verdict::Deny(Denied::Structure),
        ("PAD", "padActive" | "padSIPFlashState") => Verdict::Deny(Denied::LiveState),
        ("PAD", "padGain") => Verdict::Guarded(Danger::GainRaise),
        ("PAD", "padFilePath" | "padMixerCensorFilePath") => {
            Verdict::Report("the file it points to is not stored in the show")
        }
        ("PAD", p) => write(PAD_SETTINGS.contains(&p) || p.starts_with("padMixerBackChannel")),
        ("GUI", "selectedBank" | "broadcastMeters" | "padActiveEdit" | "screenTouched") => {
            Verdict::Deny(Denied::LiveState)
        }
        ("GUI", p) => write(GUI_SETTINGS.contains(&p)),
        ("THEME", "themeId") => Verdict::Write,
        ("SYSTEM", p) => {
            if SYSTEM_SETTINGS.contains(&p) {
                Verdict::Write
            } else if let Some((_, why)) = SYSTEM_DENIED.iter().find(|(name, _)| *name == p) {
                Verdict::Deny(*why)
            } else {
                Verdict::Unclassified
            }
        }
        _ => Verdict::Unclassified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_requests_and_live_state_are_never_restorable() {
        for (node, property) in [
            ("NETWORK", "wifiPSK"),
            ("SYSTEM", "systemSerialNumber"),
            ("SIPADVANCED", "sipPassword"),
            ("MIX", "mixLinkRequest"),
            ("MIX", "mixLevelWithAnchor"),
            ("CHANNEL", "channelCueEnable"),
            ("SYSTEM", "updateRebootRequested"),
            ("PAD", "padProgress"),
            ("GUI", "screenTouched"),
        ] {
            assert!(matches!(classify(node, property), Verdict::Deny(_)), "{node}.{property}");
        }
    }

    #[test]
    fn an_unknown_property_is_unclassified_so_it_is_reported_not_written() {
        assert_eq!(classify("CHANNEL", "channelFutureThing"), Verdict::Unclassified);
        assert_eq!(classify("PAD", "padHologram"), Verdict::Unclassified);
        assert_eq!(classify("SYSTEM", "systemBetaMode"), Verdict::Unclassified);
        assert_eq!(node_rule("HOLOGRAM"), NodeRule::Unknown);
    }

    #[test]
    fn dangerous_properties_are_guarded_by_direction() {
        assert_eq!(classify("INPUTSOURCE", "inputPower"), Verdict::Guarded(Danger::Phantom));
        assert!(Danger::Phantom.raises("inputPower", &Value::Int(0), &Value::Int(1)));
        assert!(!Danger::Phantom.raises("inputPower", &Value::Int(1), &Value::Int(0)));
        assert!(Danger::GainRaise.raises("inputMicrophoneGain", &Value::Int(30), &Value::Int(37)));
        assert!(!Danger::GainRaise.raises("inputMicrophoneGain", &Value::Int(30), &Value::Int(36)));
        assert!(!Danger::GainRaise.raises("inputMicrophoneGain", &Value::Int(50), &Value::Int(10)));
        assert!(Danger::MonitorLevel.raises("outputBTLevel", &Value::Double(0.2), &Value::Double(0.3)));
        assert!(!Danger::MonitorLevel.raises("outputBTLevel", &Value::Double(0.3), &Value::Double(0.2)));
    }
}
