//! The console as PipeWire sees it: USB mode, card profile and named channels.
//!
//! In dynamic multitrack mode (USB id 19f7:0094 on a Pro II, 19f7:0095 on a Duo) the ALSA UCM
//! profile exposes six stereo playback channels and ten stereo capture channels. The Pro II's
//! capture channels are the main mix, six faders and three virtual faders; the Duo's are the main
//! mix, four faders and five virtual faders. Both are 20 PCM channels, so only the USB id tells
//! them apart (see [`ChannelMap`]). Nodes are named after UCM lines, for example
//! `alsa_output.usb-R__DE_RODECaster_Pro_II_<serial>-00.HiFi__Line14__sink`; the table of lines
//! below was read from a console running firmware 1.7.7 and checked against the PCM channel
//! positions (`api.alsa.split.position`) each node reports.

use std::fmt;

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::graph::{Device, Graph, Node, NodeId, NodeState, Profile};

/// USB vendor id of RØDE.
pub const VENDOR_ID: u16 = 0x19f7;
/// USB id of the second sound card of a Pro II (USB 2), which has no channels to route.
pub const SECONDARY_PRODUCT_ID: u16 = 0x0026;
/// USB id of the second sound card of a Duo.
pub const DUO_SECONDARY_PRODUCT_ID: u16 = 0x004e;

/// Whether `product_id` is the second sound card of a console (USB 2).
pub fn is_secondary_product(product_id: u16) -> bool {
    product_id == SECONDARY_PRODUCT_ID || product_id == DUO_SECONDARY_PRODUCT_ID
}

/// Whether `product_id` is one of the Duo's (every USB mode).
pub fn is_duo_product(product_id: u16) -> bool {
    matches!(product_id, 0x004e | 0x004f | 0x0050 | 0x0073 | 0x0079 | 0x0093 | 0x0095)
}

/// How many console channels a model has, and the numbering of its UCM lines.
///
/// The `Line<N>` of a node is its rank when the UCM devices of the card, playback and capture
/// together, are sorted by decreasing priority and then by name. For the Pro II this reproduces
/// the table read on a real console (firmware 1.7.7). The Duo's profile in `alsa-ucm-conf` has
/// the same devices with four faders and five virtual faders; its numbers below come from the same
/// rule and were never read on a real Duo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelMap {
    pub faders: u8,
    pub virtual_faders: u8,
    fader_lines: &'static [u8],
    virtual_lines: &'static [u8],
}

impl ChannelMap {
    pub const PRO_II: ChannelMap = ChannelMap {
        faders: 6,
        virtual_faders: 3,
        fader_lines: &[12, 10, 8, 6, 5, 4],
        virtual_lines: &[3, 2, 1],
    };
    pub const DUO: ChannelMap = ChannelMap {
        faders: 4,
        virtual_faders: 5,
        fader_lines: &[12, 10, 8, 6],
        virtual_lines: &[5, 4, 3, 2, 1],
    };

    /// The map of the console behind `product_id`; the Pro II's for an id nobody knows.
    pub fn for_product(product_id: u16) -> ChannelMap {
        if is_duo_product(product_id) { ChannelMap::DUO } else { ChannelMap::PRO_II }
    }

    /// PCM channels of the dynamic multitrack capture: the main mix and every fader, in stereo.
    pub fn pcm_channels(self) -> u8 {
        2 * (1 + self.faders + self.virtual_faders)
    }

    /// Whether the console has this capture channel.
    pub fn has(self, channel: CaptureChannel) -> bool {
        match channel {
            CaptureChannel::Main | CaptureChannel::ChatSend => true,
            CaptureChannel::Fader(n) => (1..=self.faders).contains(&n),
            CaptureChannel::VirtualFader(n) => (1..=self.virtual_faders).contains(&n),
        }
    }
}

/// How the console presents its USB 1 port, from its product id.
///
/// "Capture" is what the computer records from the console and "playback" what it plays into it.
/// The modes come from `alsa-ucm-conf`, which gives each product id its own set of channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbMode {
    /// Firmware 1.7.3 and later, multitrack following the faders both ways: 6 playback and 10
    /// capture stereo channels (Pro II `0094`, Duo `0095`).
    DynamicMultitrack,
    /// Multitrack capture following the faders, stereo playback only (`0092`, `0093`).
    CaptureMultitrack,
    /// Multitrack playback channels, stereo capture of the main mix only (`0078`, `0079`).
    PlaybackMultitrack,
    /// Multitrack anchored on the inputs, both ways: 16 capture channels (Pro II `0072`).
    LegacyMultitrack,
    /// Multitrack capture anchored on the inputs, stereo playback only (Pro II `0030`).
    LegacyCaptureMultitrack,
    /// Stereo main mix only: nothing can be routed per channel (`0037`, `0050`).
    Basic,
    Unknown(u16),
}

impl UsbMode {
    pub fn from_product_id(id: u16) -> UsbMode {
        match id {
            0x0094 | 0x0095 => UsbMode::DynamicMultitrack,
            0x0092 | 0x0093 => UsbMode::CaptureMultitrack,
            0x0078 | 0x0079 => UsbMode::PlaybackMultitrack,
            0x0072 | 0x0073 => UsbMode::LegacyMultitrack,
            0x0030 | 0x004f => UsbMode::LegacyCaptureMultitrack,
            0x0037 | 0x0050 => UsbMode::Basic,
            other => UsbMode::Unknown(other),
        }
    }

    /// Whether each application can be sent to its own console channel.
    pub fn supports_channel_routing(self) -> bool {
        self == UsbMode::DynamicMultitrack
    }

    /// Whether the computer can play into several console channels.
    pub fn has_playback_channels(self) -> bool {
        matches!(self, UsbMode::DynamicMultitrack | UsbMode::PlaybackMultitrack)
    }

    /// Whether the computer can record the faders one by one.
    pub fn has_capture_channels(self) -> bool {
        matches!(
            self,
            UsbMode::DynamicMultitrack
                | UsbMode::CaptureMultitrack
                | UsbMode::LegacyMultitrack
                | UsbMode::LegacyCaptureMultitrack
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            UsbMode::DynamicMultitrack => "dynamic multitrack",
            UsbMode::CaptureMultitrack => "dynamic multitrack to the computer only",
            UsbMode::PlaybackMultitrack => "dynamic multitrack from the computer only",
            UsbMode::LegacyMultitrack => "multitrack on inputs",
            UsbMode::LegacyCaptureMultitrack => "multitrack on inputs to the computer only",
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
    /// Physical fader: 1 to 6 on a Pro II, 1 to 4 on a Duo.
    Fader(u8),
    /// Virtual fader, 1 to 3 on a Pro II and 1 to 5 on a Duo.
    VirtualFader(u8),
    /// USB 1 chat send, on the second PCM device.
    ChatSend,
}

const MAIN_LINE: u8 = 15;

impl CaptureChannel {
    /// Every channel of the Pro II's 20-channel layout, in PCM order.
    pub fn dynamic_layout() -> Vec<CaptureChannel> {
        CaptureChannel::dynamic_layout_of(ChannelMap::PRO_II)
    }

    /// Every channel of the 20-channel layout of `map`, in PCM order.
    pub fn dynamic_layout_of(map: ChannelMap) -> Vec<CaptureChannel> {
        let mut all = vec![CaptureChannel::Main];
        all.extend((1..=map.faders).map(CaptureChannel::Fader));
        all.extend((1..=map.virtual_faders).map(CaptureChannel::VirtualFader));
        all
    }

    pub fn display_name(self) -> String {
        match self {
            CaptureChannel::Main => tr!("Main mix"),
            CaptureChannel::Fader(n) => tr!("Fader {fader}", fader = n),
            CaptureChannel::VirtualFader(n) => tr!("Virtual fader {fader}", fader = n),
            CaptureChannel::ChatSend => tr!("Chat send"),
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
            return n.parse().ok().filter(|n| (1..=5).contains(n)).map(CaptureChannel::VirtualFader);
        }
        slug.strip_prefix("fader-")?.parse().ok().filter(|n| (1..=6).contains(n)).map(CaptureChannel::Fader)
    }

    /// UCM device name in the node name of a Pro II: `Line12`, `Mic`.
    pub fn ucm_name(self) -> String {
        self.ucm_name_in(ChannelMap::PRO_II)
    }

    /// UCM device name in the node name of the console of `map`.
    pub fn ucm_name_in(self, map: ChannelMap) -> String {
        match self.ucm_line_in(map) {
            Some(line) => format!("Line{line}"),
            None => "Mic".to_owned(),
        }
    }

    /// Number of the UCM `Line` of the capture node on a Pro II.
    pub fn ucm_line(self) -> Option<u8> {
        self.ucm_line_in(ChannelMap::PRO_II)
    }

    /// Number of the UCM `Line` of the capture node on the console of `map`.
    pub fn ucm_line_in(self, map: ChannelMap) -> Option<u8> {
        match self {
            CaptureChannel::Main => Some(MAIN_LINE),
            CaptureChannel::Fader(n) => map.fader_lines.get(usize::from(n).checked_sub(1)?).copied(),
            CaptureChannel::VirtualFader(n) => map.virtual_lines.get(usize::from(n).checked_sub(1)?).copied(),
            CaptureChannel::ChatSend => None,
        }
    }

    pub fn from_ucm_name(name: &str) -> Option<CaptureChannel> {
        CaptureChannel::from_ucm_name_in(ChannelMap::PRO_II, name)
    }

    pub fn from_ucm_name_in(map: ChannelMap, name: &str) -> Option<CaptureChannel> {
        if name == "Mic" {
            return Some(CaptureChannel::ChatSend);
        }
        let line: u8 = name.strip_prefix("Line")?.parse().ok()?;
        CaptureChannel::from_ucm_line_in(map, line)
    }

    pub fn from_ucm_line(line: u8) -> Option<CaptureChannel> {
        CaptureChannel::from_ucm_line_in(ChannelMap::PRO_II, line)
    }

    pub fn from_ucm_line_in(map: ChannelMap, line: u8) -> Option<CaptureChannel> {
        if line == MAIN_LINE {
            return Some(CaptureChannel::Main);
        }
        if let Some(i) = map.fader_lines.iter().position(|&l| l == line) {
            return Some(CaptureChannel::Fader(i as u8 + 1));
        }
        map.virtual_lines.iter().position(|&l| l == line).map(|i| CaptureChannel::VirtualFader(i as u8 + 1))
    }

    /// First PCM channel (0-based) in the 20-channel capture of a Pro II; main is 0, each fader
    /// takes two.
    pub fn first_pcm_channel(self) -> Option<u8> {
        self.first_pcm_channel_in(ChannelMap::PRO_II)
    }

    /// First PCM channel in the 20-channel capture of the console of `map`: the main mix, then the
    /// faders, then the virtual faders, two channels each.
    pub fn first_pcm_channel_in(self, map: ChannelMap) -> Option<u8> {
        match self {
            CaptureChannel::Main => Some(0),
            CaptureChannel::Fader(n) if (1..=map.faders).contains(&n) => Some(2 * n),
            CaptureChannel::VirtualFader(n) if (1..=map.virtual_faders).contains(&n) => {
                Some(2 * (1 + map.faders) + 2 * (n - 1))
            }
            _ => None,
        }
    }

    /// Channel whose stereo pair starts at `first` in the Pro II's 20-channel capture.
    pub fn from_pcm_channel(first: u8) -> Option<CaptureChannel> {
        CaptureChannel::from_pcm_channel_in(ChannelMap::PRO_II, first)
    }

    pub fn from_pcm_channel_in(map: ChannelMap, first: u8) -> Option<CaptureChannel> {
        CaptureChannel::dynamic_layout_of(map)
            .into_iter()
            .find(|c| c.first_pcm_channel_in(map) == Some(first))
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
    /// Finds the console card and its channels; `None` when PipeWire does not see the console. The
    /// card is the one plugged in where [`Graph::set_console`] says or, when it says nothing, the
    /// only one there is: with two, nothing tells which is meant.
    pub fn detect(graph: &Graph) -> Option<Console> {
        let wanted = |device: &Device| {
            let place = device.props.str("device.sysfs.path").and_then(usb_device);
            graph.console().is_none_or(|console| place == Some(console))
        };
        let found: Vec<(&Device, u16)> =
            graph.devices().filter(|d| wanted(d)).filter_map(console_device).collect();
        if found.iter().filter(|(_, pid)| !is_secondary_product(*pid)).count() > 1 {
            return None;
        }
        let device = found.into_iter().max_by_key(|(_, pid)| !is_secondary_product(*pid))?;
        let (device, product_id) = device;
        let card = ConsoleCard {
            device_id: device.id,
            product_id,
            mode: UsbMode::from_product_id(product_id),
            active_profile: device.active_profile.clone(),
            profiles: device.profiles.clone(),
        };
        let map = ChannelMap::for_product(product_id);
        let mut playback = Vec::new();
        let mut capture = Vec::new();
        for node in graph.nodes().filter(|n| n.device_id() == Some(device.id)) {
            let Some(channel) = channel_of(node, map) else { continue };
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
        if !self.card.mode.has_playback_channels() {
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

/// The USB device in the sysfs path of one of its interfaces:
/// `…/usb8/8-1/8-1.1/8-1.1:1.0/sound/card4` gives `8-1.1`.
pub fn usb_device(sysfs: &str) -> Option<&str> {
    let parts: Vec<&str> = sysfs.split('/').collect();
    let found = parts.windows(2).rev().find(|pair| {
        !pair[0].is_empty() && pair[1].strip_prefix(pair[0]).is_some_and(|rest| rest.starts_with(':'))
    })?;
    Some(found[0])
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

fn channel_of(node: &Node, map: ChannelMap) -> Option<ChannelRef> {
    let (ucm, kind) = ucm_parts(&node.name)?;
    match (kind, node.media_class.as_str()) {
        ("sink", "Audio/Sink") => PlaybackChannel::from_ucm_name(ucm).map(ChannelRef::Playback),
        ("source", "Audio/Source") => CaptureChannel::from_ucm_name_in(map, ucm).map(ChannelRef::Capture),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usb_device_is_read_in_the_path_of_its_interface() {
        let card = "/devices/pci0000:00/0000:00:08.3/0000:37:00.4/usb8/8-1/8-1.1/8-1.1:1.0/sound/card4";
        assert_eq!(usb_device(card), Some("8-1.1"));
        assert_eq!(usb_device("/devices/pci0000:00/0000:00:08.1/0000:36:00.6/sound/card3"), None);
    }

    #[test]
    fn the_card_is_the_one_of_the_console_that_was_chosen() {
        let mut graph = Graph::from_dump(include_str!("../tests/fixtures/dynamic.json")).unwrap();
        assert!(Console::detect(&graph).is_some());
        graph.set_console(Some("8-1.1".into()));
        assert!(Console::detect(&graph).is_some());
        for other in ["8-1.2", "8-1", ""] {
            graph.set_console(Some(other.into()));
            assert_eq!(Console::detect(&graph), None, "{other}");
        }
    }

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
    fn every_pro_ii_and_duo_id_has_the_mode_alsa_ucm_conf_gives_it() {
        let expected = [
            (0x0094, 0x0095, UsbMode::DynamicMultitrack),
            (0x0092, 0x0093, UsbMode::CaptureMultitrack),
            (0x0078, 0x0079, UsbMode::PlaybackMultitrack),
            (0x0072, 0x0073, UsbMode::LegacyMultitrack),
            (0x0030, 0x004f, UsbMode::LegacyCaptureMultitrack),
            (0x0037, 0x0050, UsbMode::Basic),
        ];
        for (pro, duo, mode) in expected {
            assert_eq!(UsbMode::from_product_id(pro), mode, "Pro II {pro:04x}");
            assert_eq!(UsbMode::from_product_id(duo), mode, "Duo {duo:04x}");
            assert!(!is_duo_product(pro) && is_duo_product(duo));
        }
        assert!(
            is_secondary_product(0x0026) && is_secondary_product(0x004e) && !is_secondary_product(0x0094)
        );
        assert!(is_duo_product(0x004e));
    }

    #[test]
    fn half_multitrack_modes_have_only_the_channels_they_carry() {
        assert!(
            UsbMode::DynamicMultitrack.has_playback_channels()
                && UsbMode::DynamicMultitrack.has_capture_channels()
        );
        assert!(
            !UsbMode::CaptureMultitrack.has_playback_channels()
                && UsbMode::CaptureMultitrack.has_capture_channels()
        );
        assert!(
            UsbMode::PlaybackMultitrack.has_playback_channels()
                && !UsbMode::PlaybackMultitrack.has_capture_channels()
        );
        assert!(!UsbMode::Basic.has_playback_channels() && !UsbMode::Basic.has_capture_channels());
        assert!(!UsbMode::CaptureMultitrack.supports_channel_routing());
    }

    #[test]
    fn a_duo_has_four_faders_and_five_virtual_ones_in_twenty_channels() {
        let map = ChannelMap::for_product(0x0095);
        assert_eq!(map, ChannelMap::DUO);
        assert_eq!(ChannelMap::for_product(0x0094), ChannelMap::PRO_II);
        assert_eq!((ChannelMap::DUO.pcm_channels(), ChannelMap::PRO_II.pcm_channels()), (20, 20));
        let expected = [
            (15, CaptureChannel::Main, 0),
            (12, CaptureChannel::Fader(1), 2),
            (10, CaptureChannel::Fader(2), 4),
            (8, CaptureChannel::Fader(3), 6),
            (6, CaptureChannel::Fader(4), 8),
            (5, CaptureChannel::VirtualFader(1), 10),
            (4, CaptureChannel::VirtualFader(2), 12),
            (3, CaptureChannel::VirtualFader(3), 14),
            (2, CaptureChannel::VirtualFader(4), 16),
            (1, CaptureChannel::VirtualFader(5), 18),
        ];
        for (line, channel, pcm) in expected {
            assert_eq!(CaptureChannel::from_ucm_line_in(map, line), Some(channel));
            assert_eq!(channel.ucm_line_in(map), Some(line));
            assert_eq!(channel.first_pcm_channel_in(map), Some(pcm));
            assert_eq!(CaptureChannel::from_pcm_channel_in(map, pcm), Some(channel));
            assert!(map.has(channel));
        }
        assert_eq!(CaptureChannel::dynamic_layout_of(map).len(), 10);
        assert_eq!(CaptureChannel::Fader(5).ucm_line_in(map), None);
        assert!(!map.has(CaptureChannel::Fader(5)) && !map.has(CaptureChannel::VirtualFader(6)));
        assert!(
            ChannelMap::PRO_II.has(CaptureChannel::Fader(6))
                && !ChannelMap::PRO_II.has(CaptureChannel::VirtualFader(4))
        );
        assert_eq!(CaptureChannel::from_ucm_name_in(map, "Line5"), Some(CaptureChannel::VirtualFader(1)));
        assert_eq!(CaptureChannel::from_ucm_name("Line5"), Some(CaptureChannel::Fader(5)));
        assert_eq!(CaptureChannel::from_slug("virtual-fader-5"), Some(CaptureChannel::VirtualFader(5)));
    }

    #[test]
    fn line_numbers_follow_the_priority_of_the_ucm_devices() {
        fn lines(faders: u8, virtuals: u8) -> Vec<(String, u8)> {
            let mut devices: Vec<(u32, String)> = vec![(110, "main".into())];
            devices.extend((1..=faders).map(|n| (110 + 10 * u32::from(n), format!("fader_{n}"))));
            devices.extend(
                (1..=virtuals).map(|n| {
                    (110 + 10 * u32::from(faders) + 10 * u32::from(n), format!("fader_virtual_{n}"))
                }),
            );
            for (priority, name) in
                [(110, "chat"), (120, "game"), (130, "music"), (140, "virtual_a"), (150, "virtual_b")]
            {
                devices.push((priority, name.into()));
            }
            devices.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            devices.into_iter().enumerate().map(|(i, (_, name))| (name, i as u8 + 1)).collect()
        }
        for (map, faders, virtuals) in [(ChannelMap::PRO_II, 6, 3), (ChannelMap::DUO, 4, 5)] {
            let table = lines(faders, virtuals);
            let line = |name: &str| table.iter().find(|(n, _)| n == name).map(|(_, l)| *l);
            assert_eq!(line("main"), CaptureChannel::Main.ucm_line_in(map));
            for n in 1..=faders {
                assert_eq!(line(&format!("fader_{n}")), CaptureChannel::Fader(n).ucm_line_in(map));
            }
            for n in 1..=virtuals {
                assert_eq!(
                    line(&format!("fader_virtual_{n}")),
                    CaptureChannel::VirtualFader(n).ucm_line_in(map)
                );
            }
            for channel in PlaybackChannel::ALL {
                if let Some(name) = match channel {
                    PlaybackChannel::Chat => Some("chat"),
                    PlaybackChannel::Game => Some("game"),
                    PlaybackChannel::Music => Some("music"),
                    PlaybackChannel::VirtualA => Some("virtual_a"),
                    PlaybackChannel::VirtualB => Some("virtual_b"),
                    PlaybackChannel::System => None,
                } {
                    assert_eq!(format!("Line{}", line(name).unwrap_or(0)), channel.ucm_name(), "{name}");
                }
            }
        }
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
