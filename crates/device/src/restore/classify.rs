//! Which properties a restore may write, and which changes can hurt.
//!
//! Every property is in exactly one class. Only what has a line in [`super::ranges`] is ever
//! written; the deny list says why a property is left alone; whatever is in no list is reported
//! and never written, so a property added by a newer firmware cannot be written by accident.
//! [`risks`] names the dangers of a change, judged on the values at the moment it is sent.

use openstentor_i18n::{tr, tr_noop};
use openstentor_protocol::{Node, Value};

use super::{Category, Stage, ranges};
use crate::guard::{self, Capability};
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
    pub fn reason(self) -> String {
        match self {
            Denied::LiveState => tr!("live state of the console"),
            Denied::Request => tr!("a command to the console, not a setting"),
            Denied::Credential => tr!("credentials and identifying data are never restored"),
            Denied::HardwarePosition => tr!("set by the physical control"),
            Denied::PhysicalLevel => tr!("a physical level, written by the console itself"),
            Denied::Identity => tr!("identifies the console or the show"),
            Denied::Network => tr!("network and account settings are not part of a show restore"),
            Denied::Hardware => tr!("describes this hardware"),
            Denied::Structure => tr!("changed by the structure stage"),
            Denied::Storage => tr!("recordings and storage are not part of a show"),
            Denied::Derived => tr!("the console derives it from another setting"),
        }
    }
}

/// A kind of change that can hurt equipment or ears, or that was never tried; each one is off by
/// default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Danger {
    /// 48 V phantom power turned on.
    Phantom,
    /// A gain raised by more than [`GAIN_RAISE_LIMIT_DB`], by the show or by the console when the
    /// microphone type changes.
    GainRaise,
    /// A monitor, headphone or Bluetooth output made louder.
    MonitorLevel,
    /// The monitor output unmuted, set to a fixed level or no longer muted by live microphones.
    Speakers,
    /// A channel or a source unmuted, a virtual fader raised, or another source put on a channel that
    /// is not muted.
    Louder,
    /// Levels of custom mixes, written with a sequence that was not tried on a real console.
    CustomLevels,
}

impl Danger {
    pub const ALL: [Danger; 6] = [
        Danger::Phantom,
        Danger::GainRaise,
        Danger::MonitorLevel,
        Danger::Speakers,
        Danger::Louder,
        Danger::CustomLevels,
    ];

    pub fn label(self) -> String {
        match self {
            Danger::Phantom => tr!("48 V phantom power"),
            Danger::GainRaise => tr!("Gains raised by more than 6 dB"),
            Danger::MonitorLevel => tr!("Headphones and outputs made louder"),
            Danger::Speakers => tr!("Speakers opened"),
            Danger::Louder => tr!("Channels unmuted or turned up"),
            Danger::CustomLevels => tr!("Levels of custom mixes (experimental)"),
        }
    }

    pub fn reason(self) -> String {
        match self {
            Danger::Phantom => {
                tr!("48 V can damage ribbon and some dynamic microphones plugged into the input")
            }
            Danger::GainRaise => {
                tr!("a large gain increase can cause feedback, clipping or a sudden loud sound")
            }
            Danger::MonitorLevel => tr!("a higher level can be loud in the headphones or on the output"),
            Danger::Speakers => tr!("the speakers can play at once, with a risk of feedback"),
            Danger::Louder => tr!("something that is silent or low now can be heard at once, also live"),
            Danger::CustomLevels => {
                tr!("writing these levels was never tried on a real console and may cut the sound")
            }
        }
    }
}

/// Gain the console sets by itself when a microphone type is chosen, and the path it feeds.
/// Types without a line leave every gain alone.
const TYPE_GAIN: &[(i64, &str, f64)] = &[
    (1, "inputInstrumentGain", 20.0),
    (2, "inputMicrophoneGain", 45.0),
    (3, "inputMicrophoneGain", 25.0),
    (4, "inputMicrophoneGain", 50.0),
    (5, "inputMicrophoneGain", 27.0),
    (6, "inputMicrophoneGain", 50.0),
    (7, "inputMicrophoneGain", 30.0),
    (8, "inputMicrophoneGain", 31.0),
    (9, "inputMicrophoneGain", 51.0),
    (10, "inputMicrophoneGain", 55.0),
];
const LINE_IN: i64 = 0;

/// Property and value the console writes when `microphone_type` is chosen.
pub fn gain_of_type(microphone_type: i64) -> Option<(&'static str, f64)> {
    TYPE_GAIN.iter().find(|(t, _, _)| *t == microphone_type).map(|(_, p, g)| (*p, *g))
}

/// True when choosing a microphone type also switches phantom power: every console that is not
/// known to be a Pro II.
pub fn type_sets_phantom(tree: &Node) -> bool {
    let board = tree.find("SYSTEM").and_then(|(_, s)| s.prop("boardType")).and_then(Value::as_i64);
    board != Some(0)
}

/// The dangers of a new microphone type, which the console follows with a gain of its own. The
/// preamp gain that counts as "before" is the one in use: none on a line input.
fn type_risks(tree: &Node, input: &Node, before: i64, after: i64) -> Vec<Danger> {
    let number = |name: &str| input.prop(name).and_then(Value::as_f64).unwrap_or(0.0);
    let mut out = Vec::new();
    if type_sets_phantom(tree) && number("inputPower") < 1.0 {
        out.push(Danger::Phantom);
    }
    if let Some((_, gain)) = gain_of_type(after) {
        let now = match gain_of_type(before) {
            Some((property, _)) => number(property),
            None if before == LINE_IN => 0.0,
            None => number("inputMicrophoneGain"),
        };
        if gain - now > GAIN_RAISE_LIMIT_DB {
            out.push(Danger::GainRaise);
        }
    }
    out
}

/// Which dangers going from `before` to `after` on `node` of `tree` raises. Nothing for a change
/// in the safe direction.
pub fn risks(tree: &Node, node: &Node, property: &str, before: &Value, after: &Value) -> Vec<Danger> {
    let (Some(b), Some(a)) = (before.as_f64(), after.as_f64()) else { return Vec::new() };
    let when = |risky: bool, danger: Danger| if risky { vec![danger] } else { Vec::new() };
    let released = b >= 1.0 && a < 1.0;
    match (node.name.as_str(), property) {
        ("INPUTSOURCE", "inputPower") => when(a >= 1.0 && b < 1.0, Danger::Phantom),
        ("INPUTSOURCE", "inputMicrophoneGain" | "inputDigitalGain" | "inputInstrumentGain")
        | ("PAD", "padGain") => when(a - b > GAIN_RAISE_LIMIT_DB, Danger::GainRaise),
        ("INPUTSOURCE", "inputMicrophoneType") if a != b => type_risks(tree, node, b as i64, a as i64),
        ("OUTPUT", "outputMonLevel" | "outputBTLevel") => when(a > b, Danger::MonitorLevel),
        ("OUTPUT", "outputBTMute" | "outputBTAutoMute") => when(released, Danger::MonitorLevel),
        ("HEADPHONE", "headphoneType") => when(a == 1.0 && b != 1.0, Danger::MonitorLevel),
        ("OUTPUT", "outputMonFixed") => when(a != b, Danger::Speakers),
        ("OUTPUT", "outputMonMute" | "outputMonAutoMute") => when(released, Danger::Speakers),
        ("CHANNEL", "channelOutputMute") | ("MIX" | "RCSYNCMIX", "mixMute" | "mixDisabled") => {
            when(released, Danger::Louder)
        }
        ("CHANNEL", "channelInputSource") => {
            let muted = node.prop("channelOutputMute").and_then(Value::as_bool) == Some(true);
            when(a != b && a >= 0.0 && !muted, Danger::Louder)
        }
        ("FADER", "faderLevel") | ("STREAMERXSTREAMMIX", "streammixmixLevel") => when(a > b, Danger::Louder),
        _ => Vec::new(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Restorable, within its range and once its [`risks`] are accepted.
    Write,
    Deny(Denied),
    /// Compared and reported, never written; the text says what to do by hand. It is marked with
    /// [`tr_noop!`] and translated where it is shown.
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
    "outputMultiMode",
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

/// The consent the guard of the session wants for a property a restore may write, with the danger
/// the user has to agree to for it. `None` for a property the guard lets through.
pub fn guarded(property: &str) -> Option<(Danger, guard::Danger)> {
    (property == "outputMonFixed").then_some((Danger::Speakers, guard::Danger::LoudOutput))
}

/// The behaviour under test that has to be on for a property to be written: the pages that set it
/// are locked without it, and a restore leaves it alone too.
pub fn needs(property: &str) -> Option<Capability> {
    matches!(property, "systemDateTime24h" | "systemDateTimeOnHome").then_some(Capability::ClockDisplay)
}

/// True for a property that must never be written by a restore.
pub fn is_forbidden(property: &str) -> bool {
    FORBIDDEN.contains(&property) || is_sensitive(property)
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
    match (node, property) {
        (_, "mixLevelWithAnchor") => Verdict::Deny(Denied::PhysicalLevel),
        ("CHANNEL", "channelWirelessMute" | "channelCueEnable") => Verdict::Deny(Denied::LiveState),
        ("INPUTSOURCE", "inputId") => Verdict::Deny(Denied::Identity),
        ("INPUTSOURCE", "inputSipCallSlot" | "inputRcvAudioSourceType") => Verdict::Deny(Denied::LiveState),
        ("INPUTSOURCE", "inputType") => Verdict::Deny(Denied::Derived),
        ("MIX" | "RCSYNCMIX", "mixLink") => Verdict::Deny(Denied::Derived),
        ("OUTPUT", "outputMonAutoMuteActive" | "outputBTAutoMuteActive") => Verdict::Deny(Denied::LiveState),
        ("OUTPUT", "outputMultiMode") => Verdict::Report(tr_noop!(
            "change it on the console: it restarts its USB connection, which would stop the restore"
        )),
        ("EFFECTS_PARAMETERS", "effectsIdx") | ("FXPRESET", "fxPresetIdx") => Verdict::Deny(Denied::Identity),
        ("FXPRESET", "fxPresetContents") => Verdict::Report(tr_noop!(
            "the format of effect presets is not confirmed; save it again on the console"
        )),
        ("AUDIO", p) if ranges::rule("AUDIO", p).is_none() => Verdict::Deny(Denied::Hardware),
        ("PAD", "padIdx" | "padIsInternal") => Verdict::Deny(Denied::Identity),
        ("PAD", "padType") => Verdict::Deny(Denied::Structure),
        ("PAD", "padActive" | "padSIPFlashState") => Verdict::Deny(Denied::LiveState),
        ("PAD", "padFilePath" | "padMixerCensorFilePath") => {
            Verdict::Report(tr_noop!("the file it points to is not stored in the show"))
        }
        ("GUI", "selectedBank" | "broadcastMeters" | "padActiveEdit" | "screenTouched") => {
            Verdict::Deny(Denied::LiveState)
        }
        ("SYSTEM", p) if SYSTEM_DENIED.iter().any(|(name, _)| *name == p) => SYSTEM_DENIED
            .iter()
            .find(|(name, _)| *name == p)
            .map_or(Verdict::Unclassified, |(_, why)| Verdict::Deny(*why)),
        (n, p) if ranges::rule(n, p).is_some() => Verdict::Write,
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
        for (node, property) in [
            ("CHANNEL", "channelFutureThing"),
            ("CHANNEL", "hpfHigherOn"),
            ("PAD", "padHologram"),
            ("SYSTEM", "systemBetaMode"),
            ("THEME", "themeId"),
            ("EFFECTS_PARAMETERS", "robotLevel"),
        ] {
            assert_eq!(classify(node, property), Verdict::Unclassified, "{node}.{property}");
        }
        assert_eq!(node_rule("HOLOGRAM"), NodeRule::Unknown);
    }

    #[test]
    fn b3_the_multitrack_mode_is_reported_never_written() {
        assert!(matches!(classify("OUTPUT", "outputMultiMode"), Verdict::Report(_)));
        assert_eq!(ranges::rule("OUTPUT", "outputMultiMode"), None);
        assert!(is_forbidden("outputMultiMode"));
    }

    fn root(board: i32) -> Node {
        let mut tree = Node::new("Rodecaster");
        let mut system = Node::new("SYSTEM");
        system.set("boardType", Value::Int(board));
        tree.children.push(system);
        tree
    }

    fn input(gain: i32) -> Node {
        let mut node = Node::new("INPUTSOURCE");
        node.set("inputMicrophoneGain", Value::Int(gain));
        node.set("inputInstrumentGain", Value::Int(0));
        node.set("inputPower", Value::Int(0));
        node
    }

    #[test]
    fn dangers_depend_on_the_direction_of_the_change() {
        let (tree, node) = (root(0), input(30));
        let gain =
            |b: i32, a: i32| risks(&tree, &node, "inputMicrophoneGain", &Value::Int(b), &Value::Int(a));
        assert_eq!(gain(30, 37), vec![Danger::GainRaise]);
        assert!(gain(30, 36).is_empty() && gain(50, 10).is_empty());
        let power = |b: i32, a: i32| risks(&tree, &node, "inputPower", &Value::Int(b), &Value::Int(a));
        assert_eq!(power(0, 1), vec![Danger::Phantom]);
        assert!(power(1, 0).is_empty());
    }

    #[test]
    fn i5_everything_that_can_suddenly_be_heard_is_a_danger() {
        let tree = root(0);
        let of = |node: &str, property: &str, before: Value, after: Value| {
            risks(&tree, &Node::new(node), property, &before, &after)
        };
        let (on, off) = (Value::Bool(true), Value::Bool(false));
        for (node, property, danger) in [
            ("OUTPUT", "outputMonMute", Danger::Speakers),
            ("OUTPUT", "outputMonAutoMute", Danger::Speakers),
            ("OUTPUT", "outputBTMute", Danger::MonitorLevel),
            ("CHANNEL", "channelOutputMute", Danger::Louder),
            ("MIX", "mixMute", Danger::Louder),
            ("MIX", "mixDisabled", Danger::Louder),
        ] {
            assert_eq!(of(node, property, on.clone(), off.clone()), vec![danger], "{node}.{property}");
            assert!(of(node, property, off.clone(), on.clone()).is_empty(), "{node}.{property}");
        }
        let mut channel = Node::new("CHANNEL");
        let source = |channel: &Node, b: i32, a: i32| {
            risks(&tree, channel, "channelInputSource", &Value::Int(b), &Value::Int(a))
        };
        assert_eq!(source(&channel, -1, 0), vec![Danger::Louder], "a microphone goes live");
        assert!(source(&channel, 0, -1).is_empty() && source(&channel, 2, 2).is_empty());
        channel.set("channelOutputMute", Value::Bool(true));
        assert!(source(&channel, 3, 0).is_empty(), "nobody hears it");
        assert_eq!(of("FADER", "faderLevel", Value::Int(10), Value::Int(90)), vec![Danger::Louder]);
        assert!(of("FADER", "faderLevel", Value::Int(90), Value::Int(10)).is_empty());
        let level = |b: f64, a: f64| of("OUTPUT", "outputBTLevel", Value::Double(b), Value::Double(a));
        assert_eq!(level(0.2, 0.3), vec![Danger::MonitorLevel]);
        assert!(level(0.3, 0.2).is_empty());
    }

    #[test]
    fn b5_a_microphone_type_is_judged_on_the_gain_the_console_will_set() {
        let change = |tree: &Node, node: &Node, before: i32, after: i32| {
            risks(tree, node, "inputMicrophoneType", &Value::Int(before), &Value::Int(after))
        };
        let pro = root(0);
        assert_eq!(change(&pro, &input(20), 0, 10), vec![Danger::GainRaise], "line-in to SM7B");
        assert_eq!(change(&pro, &input(39), 3, 10), vec![Danger::GainRaise]);
        assert!(change(&pro, &input(50), 4, 3).is_empty(), "a lower gain");
        assert!(change(&pro, &input(50), 4, 0).is_empty(), "line-in leaves the gain alone");
        let duo = root(1);
        assert_eq!(change(&duo, &input(50), 4, 3), vec![Danger::Phantom]);
        let mut powered = input(50);
        powered.set("inputPower", Value::Int(1));
        assert!(change(&duo, &powered, 4, 3).is_empty());
    }
}
