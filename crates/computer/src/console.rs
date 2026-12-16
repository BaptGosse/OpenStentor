//! The console as PipeWire sees it: USB mode, card profile and named channels.
//!
//! In dynamic multitrack mode (USB id 19f7:0094) the ALSA UCM profile exposes six stereo playback
//! channels and ten stereo capture channels. Nodes are named after UCM lines, for example
//! `alsa_output.usb-R__DE_RODECaster_Pro_II_<serial>-00.HiFi__Line14__sink`; the table of lines
//! below was read from a console running firmware 1.7.7 and checked against the PCM channel
//! positions (`api.alsa.split.position`) each node reports.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::graph::{Device, Graph, Node, NodeId, NodeState, Profile};

/// USB vendor id of RØDE.
pub const VENDOR_ID: u16 = 0x19f7;
/// USB id of the second sound card of the console (USB 2), which has no channels to route.
pub const SECONDARY_PRODUCT_ID: u16 = 0x0026;

/// How the console presents its USB 1 port, from its product id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbMode {
    /// Firmware 1.7.3 and later, multitrack following the faders: 6 playback and 10 capture stereo channels.
    DynamicMultitrack,
    /// Multitrack anchored on the inputs: 16 capture channels, stereo playback.
    LegacyMultitrack,
    /// Stereo main mix only: nothing can be routed per channel.
    Basic,
    Unknown(u16),
}

impl UsbMode {
    pub fn from_product_id(id: u16) -> UsbMode {
        match id {
            0x0094 | 0x0092 => UsbMode::DynamicMultitrack,
            0x0072 | 0x0030 => UsbMode::LegacyMultitrack,
            0x0037 | 0x0078 => UsbMode::Basic,
            other => UsbMode::Unknown(other),
        }
    }

    /// Whether each application can be sent to its own console channel.
    pub fn supports_channel_routing(self) -> bool {
        self == UsbMode::DynamicMultitrack
    }

    pub fn name(self) -> &'static str {
        match self {
            UsbMode::DynamicMultitrack => "dynamic multitrack",
            UsbMode::LegacyMultitrack => "multitrack on inputs",
            UsbMode::Basic => "basic stereo",
            UsbMode::Unknown(_) => "unknown",
        }
    }
}

/// A stereo channel the computer plays into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlaybackChannel {
    System,
    Chat,
    Game,
    Music,
    VirtualA,
    VirtualB,
}

impl PlaybackChannel {
    pub const ALL: [PlaybackChannel; 6] = [
        PlaybackChannel::System,
        PlaybackChannel::Chat,
        PlaybackChannel::Game,
        PlaybackChannel::Music,
        PlaybackChannel::VirtualA,
        PlaybackChannel::VirtualB,
    ];

    /// Name shown to the user, matching the console's.
    pub fn display_name(self) -> &'static str {
        match self {
            PlaybackChannel::System => "System",
            PlaybackChannel::Chat => "Chat",
            PlaybackChannel::Game => "Game",
            PlaybackChannel::Music => "Music",
            PlaybackChannel::VirtualA => "Virtual A",
            PlaybackChannel::VirtualB => "Virtual B",
        }
    }

    /// Stable identifier used in saved rules.
    pub fn slug(self) -> &'static str {
        match self {
            PlaybackChannel::System => "system",
            PlaybackChannel::Chat => "chat",
            PlaybackChannel::Game => "game",
            PlaybackChannel::Music => "music",
            PlaybackChannel::VirtualA => "virtual-a",
            PlaybackChannel::VirtualB => "virtual-b",
        }
    }

    pub fn from_slug(slug: &str) -> Option<PlaybackChannel> {
        PlaybackChannel::ALL.into_iter().find(|c| c.slug() == slug)
    }

    /// Name of the UCM device in the node name, such as `Line14`.
    pub fn ucm_name(self) -> &'static str {
        match self {
            PlaybackChannel::System => "Speaker",
            PlaybackChannel::Chat => "Line14",
            PlaybackChannel::Game => "Line13",
            PlaybackChannel::Music => "Line11",
            PlaybackChannel::VirtualA => "Line9",
            PlaybackChannel::VirtualB => "Line7",
        }
    }

    pub fn from_ucm_name(name: &str) -> Option<PlaybackChannel> {
        PlaybackChannel::ALL.into_iter().find(|c| c.ucm_name() == name)
    }

    /// First PCM channel (0-based) on the multitrack USB 1 playback device, when it is on it.
    ///
    /// Chat is on the other PCM device (`hw:II,0`) and has none.
    pub fn first_pcm_channel(self) -> Option<u8> {
        match self {
            PlaybackChannel::System => Some(0),
            PlaybackChannel::Game => Some(2),
            PlaybackChannel::Music => Some(4),
            PlaybackChannel::VirtualA => Some(6),
            PlaybackChannel::VirtualB => Some(8),
            PlaybackChannel::Chat => None,
        }
    }
}

impl fmt::Display for PlaybackChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

impl Serialize for PlaybackChannel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.slug())
    }
}

impl<'de> Deserialize<'de> for PlaybackChannel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let slug = String::deserialize(d)?;
        PlaybackChannel::from_slug(&slug)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown channel {slug}")))
    }
}

/// A stereo capture channel of the multitrack USB return.
///
/// Capture channels follow the faders, not the sources: what each carries depends on what the
/// console assigns to that fader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaptureChannel {
    /// Main mix.
    Main,
    /// Physical fader, 1 to 6.
    Fader(u8),
    /// Virtual fader, 1 to 3.
    VirtualFader(u8),
    /// USB 1 chat send, on the second PCM device.
    ChatSend,
}

/// UCM line of each physical fader, in order, then of each virtual fader.
const FADER_LINES: [u8; 6] = [12, 10, 8, 6, 5, 4];
const VIRTUAL_LINES: [u8; 3] = [3, 2, 1];
const MAIN_LINE: u8 = 15;

impl CaptureChannel {
    /// Every channel of the 20-channel layout, in PCM order.
    pub fn dynamic_layout() -> Vec<CaptureChannel> {
        let mut all = vec![CaptureChannel::Main];
        all.extend((1..=6).map(CaptureChannel::Fader));
        all.extend((1..=3).map(CaptureChannel::VirtualFader));
        all
    }

    pub fn display_name(self) -> String {
        match self {
            CaptureChannel::Main => "Main mix".to_owned(),
            CaptureChannel::Fader(n) => format!("Fader {n}"),
            CaptureChannel::VirtualFader(n) => format!("Virtual Fader {n}"),
            CaptureChannel::ChatSend => "Chat send".to_owned(),
        }
    }

    pub fn slug(self) -> String {
        match self {
            CaptureChannel::Main => "main".to_owned(),
            CaptureChannel::Fader(n) => format!("fader-{n}"),
            CaptureChannel::VirtualFader(n) => format!("virtual-fader-{n}"),
            CaptureChannel::ChatSend => "chat-send".to_owned(),
        }
    }

    pub fn from_slug(slug: &str) -> Option<CaptureChannel> {
        if slug == "main" {
            return Some(CaptureChannel::Main);
        }
        if slug == "chat-send" {
            return Some(CaptureChannel::ChatSend);
        }
        if let Some(n) = slug.strip_prefix("virtual-fader-") {
            return n.parse().ok().filter(|n| (1..=3).contains(n)).map(CaptureChannel::VirtualFader);
        }
        slug.strip_prefix("fader-")?.parse().ok().filter(|n| (1..=6).contains(n)).map(CaptureChannel::Fader)
    }

    /// UCM device name in the node name: `Line12`, `Mic`.
    pub fn ucm_name(self) -> String {
        match self.ucm_line() {
            Some(line) => format!("Line{line}"),
            None => "Mic".to_owned(),
        }
    }

    /// Number of the UCM `Line` of the capture node.
    pub fn ucm_line(self) -> Option<u8> {
        match self {
            CaptureChannel::Main => Some(MAIN_LINE),
            CaptureChannel::Fader(n) => FADER_LINES.get(usize::from(n).checked_sub(1)?).copied(),
            CaptureChannel::VirtualFader(n) => VIRTUAL_LINES.get(usize::from(n).checked_sub(1)?).copied(),
            CaptureChannel::ChatSend => None,
        }
    }

    pub fn from_ucm_name(name: &str) -> Option<CaptureChannel> {
        if name == "Mic" {
            return Some(CaptureChannel::ChatSend);
        }
        let line: u8 = name.strip_prefix("Line")?.parse().ok()?;
        CaptureChannel::from_ucm_line(line)
    }

    pub fn from_ucm_line(line: u8) -> Option<CaptureChannel> {
        if line == MAIN_LINE {
            return Some(CaptureChannel::Main);
        }
        if let Some(i) = FADER_LINES.iter().position(|&l| l == line) {
            return Some(CaptureChannel::Fader(i as u8 + 1));
        }
        VIRTUAL_LINES.iter().position(|&l| l == line).map(|i| CaptureChannel::VirtualFader(i as u8 + 1))
    }

    /// First PCM channel (0-based) in the 20-channel capture; main is 0, each fader takes two.
    pub fn first_pcm_channel(self) -> Option<u8> {
        match self {
            CaptureChannel::Main => Some(0),
            CaptureChannel::Fader(n) if (1..=6).contains(&n) => Some(2 * n),
            CaptureChannel::VirtualFader(n) if (1..=3).contains(&n) => Some(12 + 2 * n),
            _ => None,
        }
    }

    /// Channel whose stereo pair starts at `first` in the 20-channel capture.
    pub fn from_pcm_channel(first: u8) -> Option<CaptureChannel> {
        CaptureChannel::dynamic_layout().into_iter().find(|c| c.first_pcm_channel() == Some(first))
    }

    /// Faders can carry any source; the main mix and the chat send cannot be picked as a microphone.
    pub fn is_fader(self) -> bool {
        matches!(self, CaptureChannel::Fader(_) | CaptureChannel::VirtualFader(_))
    }
}

impl fmt::Display for CaptureChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display_name())
    }
}

impl Serialize for CaptureChannel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.slug())
    }
}

impl<'de> Deserialize<'de> for CaptureChannel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let slug = String::deserialize(d)?;
        CaptureChannel::from_slug(&slug)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown channel {slug}")))
    }
}

/// Either kind of console channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelRef {
    Playback(PlaybackChannel),
    Capture(CaptureChannel),
}

impl ChannelRef {
    pub fn display_name(self) -> String {
        match self {
            ChannelRef::Playback(p) => p.display_name().to_owned(),
            ChannelRef::Capture(c) => c.display_name(),
        }
    }
}

/// A console node with its role.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleChannel {
    pub channel: ChannelRef,
    pub node_id: NodeId,
    pub node_name: String,
    pub state: NodeState,
    /// Linear gain of the node when known.
    pub volume: Option<f32>,
}

/// The console's sound card.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleCard {
    pub device_id: u32,
    pub product_id: u16,
    pub mode: UsbMode,
    pub active_profile: Option<Profile>,
    pub profiles: Vec<Profile>,
}

impl ConsoleCard {
    /// Profile that exposes the console's channels (`HiFi` in the UCM configuration).
    pub fn routing_profile(&self) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.name == "HiFi")
    }

    pub fn profile_is_routing(&self) -> bool {
        self.active_profile.as_ref().is_some_and(|p| p.name == "HiFi")
    }
}

/// What PipeWire shows of the console.
#[derive(Clone, Debug, PartialEq)]
pub struct Console {
    pub card: ConsoleCard,
    pub playback: Vec<ConsoleChannel>,
    pub capture: Vec<ConsoleChannel>,
}

impl Console {
    /// Finds the console card and its channels; `None` when PipeWire does not see the console.
    pub fn detect(graph: &Graph) -> Option<Console> {
        let device =
            graph.devices().filter_map(console_device).max_by_key(|(_, pid)| *pid != SECONDARY_PRODUCT_ID)?;
        let (device, product_id) = device;
        let card = ConsoleCard {
            device_id: device.id,
            product_id,
            mode: UsbMode::from_product_id(product_id),
            active_profile: device.active_profile.clone(),
            profiles: device.profiles.clone(),
        };
        let mut playback = Vec::new();
        let mut capture = Vec::new();
        for node in graph.nodes().filter(|n| n.device_id() == Some(device.id)) {
            let Some(channel) = channel_of(node) else { continue };
            let entry = ConsoleChannel {
                channel,
                node_id: node.id,
                node_name: node.name.clone(),
                state: node.state,
                volume: node.volume.map(|v| v.linear),
            };
            match channel {
                ChannelRef::Playback(_) => playback.push(entry),
                ChannelRef::Capture(_) => capture.push(entry),
            }
        }
        playback.sort_by_key(|c| c.channel_order());
        capture.sort_by_key(|c| c.channel_order());
        Some(Console { card, playback, capture })
    }

    pub fn playback_node(&self, channel: PlaybackChannel) -> Option<&ConsoleChannel> {
        self.playback.iter().find(|c| c.channel == ChannelRef::Playback(channel))
    }

    pub fn capture_node(&self, channel: CaptureChannel) -> Option<&ConsoleChannel> {
        self.capture.iter().find(|c| c.channel == ChannelRef::Capture(channel))
    }

    /// Role of a node id, when it is one of the console's channels.
    pub fn channel_of_node(&self, id: NodeId) -> Option<ChannelRef> {
        self.playback.iter().chain(&self.capture).find(|c| c.node_id == id).map(|c| c.channel)
    }

    /// Playback channels the mode should offer but PipeWire does not list.
    pub fn missing_playback(&self) -> Vec<PlaybackChannel> {
        if self.card.mode != UsbMode::DynamicMultitrack {
            return Vec::new();
        }
        PlaybackChannel::ALL.into_iter().filter(|c| self.playback_node(*c).is_none()).collect()
    }
}

impl ConsoleChannel {
    fn channel_order(&self) -> (u8, u8) {
        match self.channel {
            ChannelRef::Playback(p) => (0, p as u8),
            ChannelRef::Capture(CaptureChannel::Main) => (1, 0),
            ChannelRef::Capture(CaptureChannel::Fader(n)) => (1, n),
            ChannelRef::Capture(CaptureChannel::VirtualFader(n)) => (1, 10 + n),
            ChannelRef::Capture(CaptureChannel::ChatSend) => (1, 20),
        }
    }
}

fn console_device(device: &Device) -> Option<(&Device, u16)> {
    let vendor = device.props.str("device.vendor.id").and_then(parse_hex)?;
    if vendor != VENDOR_ID {
        return None;
    }
    let product = device.props.str("device.product.id").and_then(parse_hex)?;
    Some((device, product))
}

fn parse_hex(text: &str) -> Option<u16> {
    u16::from_str_radix(text.trim().trim_start_matches("0x"), 16).ok()
}

/// Reads `HiFi__<ucm>__<sink|source>` out of a node name.
fn ucm_parts(name: &str) -> Option<(&str, &str)> {
    let rest = name.split_once(".HiFi__")?.1;
    let (ucm, kind) = rest.split_once("__")?;
    Some((ucm, kind))
}

fn channel_of(node: &Node) -> Option<ChannelRef> {
    let (ucm, kind) = ucm_parts(&node.name)?;
    match (kind, node.media_class.as_str()) {
        ("sink", "Audio/Sink") => PlaybackChannel::from_ucm_name(ucm).map(ChannelRef::Playback),
        ("source", "Audio/Source") => CaptureChannel::from_ucm_name(ucm).map(ChannelRef::Capture),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_follow_the_product_id() {
        assert_eq!(UsbMode::from_product_id(0x0094), UsbMode::DynamicMultitrack);
        assert_eq!(UsbMode::from_product_id(0x0072), UsbMode::LegacyMultitrack);
        assert_eq!(UsbMode::from_product_id(0x0037), UsbMode::Basic);
        assert_eq!(UsbMode::from_product_id(0x1234), UsbMode::Unknown(0x1234));
        assert!(UsbMode::DynamicMultitrack.supports_channel_routing());
        assert!(!UsbMode::Basic.supports_channel_routing());
    }

    #[test]
    fn playback_lines_round_trip() {
        for c in PlaybackChannel::ALL {
            assert_eq!(PlaybackChannel::from_ucm_name(c.ucm_name()), Some(c));
            assert_eq!(PlaybackChannel::from_slug(c.slug()), Some(c));
        }
        assert_eq!(PlaybackChannel::from_ucm_name("Line5"), None);
    }

    #[test]
    fn capture_lines_map_to_faders_and_pcm_positions() {
        let expected = [
            (15, CaptureChannel::Main, 0),
            (12, CaptureChannel::Fader(1), 2),
            (10, CaptureChannel::Fader(2), 4),
            (8, CaptureChannel::Fader(3), 6),
            (6, CaptureChannel::Fader(4), 8),
            (5, CaptureChannel::Fader(5), 10),
            (4, CaptureChannel::Fader(6), 12),
            (3, CaptureChannel::VirtualFader(1), 14),
            (2, CaptureChannel::VirtualFader(2), 16),
            (1, CaptureChannel::VirtualFader(3), 18),
        ];
        for (line, channel, pcm) in expected {
            assert_eq!(CaptureChannel::from_ucm_line(line), Some(channel));
            assert_eq!(channel.ucm_line(), Some(line));
            assert_eq!(channel.first_pcm_channel(), Some(pcm));
            assert_eq!(CaptureChannel::from_pcm_channel(pcm), Some(channel));
            assert_eq!(CaptureChannel::from_slug(&channel.slug()), Some(channel));
        }
        assert_eq!(CaptureChannel::from_ucm_name("Mic"), Some(CaptureChannel::ChatSend));
        assert_eq!(CaptureChannel::from_ucm_line(7), None);
        assert_eq!(CaptureChannel::from_slug("fader-7"), None);
        assert_eq!(CaptureChannel::dynamic_layout().len(), 10);
    }

    #[test]
    fn channels_serialize_as_slugs() {
        assert_eq!(serde_json::to_string(&PlaybackChannel::VirtualA).unwrap(), "\"virtual-a\"");
        assert_eq!(serde_json::to_string(&CaptureChannel::Fader(3)).unwrap(), "\"fader-3\"");
        let c: CaptureChannel = serde_json::from_str("\"virtual-fader-2\"").unwrap();
        assert_eq!(c, CaptureChannel::VirtualFader(2));
        assert!(serde_json::from_str::<PlaybackChannel>("\"nope\"").is_err());
    }

    #[test]
    fn ucm_parts_of_a_node_name() {
        let name = "alsa_output.usb-R__DE_RODECaster_Pro_II_X-00.HiFi__Line14__sink";
        assert_eq!(ucm_parts(name), Some(("Line14", "sink")));
        assert_eq!(ucm_parts("alsa_output.hw_II_1"), None);
    }
}
