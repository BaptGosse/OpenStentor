//! Wireless microphones: what the console tells about the transmitters of its built-in receivers.
//!
//! Everything here is read only. No transmitter was ever paired to a console that was observed, so
//! the meaning of the telemetry is the best reading of the property names (see
//! `docs/protocol/values.md`, section 2.4): a figure whose scale is not known is kept as the
//! console sent it and is never turned into a state. Serial numbers are read only by
//! [`revealed_serials`], after the user asked, and never reach a log.

use openstentor_i18n::{tr, tr_noop};
use openstentor_protocol::{Node, Value};

use crate::codes::Coded;
use crate::inputs::{GainAssist, Source, TransmitterModel};
use crate::layout::{Layout, Model};
use crate::settings::Revealed;

/// Receivers a Pro II has: one per wireless source (19 and 20).
pub const PRO_II_RECEIVERS: usize = 2;

/// Receivers a Duo has.
pub const DUO_RECEIVERS: usize = 1;

/// Where a transmitter stands, from what the console reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// Nothing is paired to this receiver (`txDeviceType` is -1 and `txConnected` is false).
    Empty,
    /// A transmitter is paired and the console does not report it connected.
    Away,
    /// `txConnected` is true.
    Connected,
}

impl Presence {
    pub fn label(self) -> &'static str {
        match self {
            Presence::Empty => tr_noop!("No transmitter paired"),
            Presence::Away => tr_noop!("Paired, not connected"),
            Presence::Connected => tr_noop!("Transmitter connected"),
        }
    }

    /// What to do, in a sentence. Empty for a connected transmitter.
    pub fn advice(self) -> &'static str {
        match self {
            Presence::Empty => tr_noop!("Pair a transmitter on the console."),
            Presence::Away => tr_noop!("Switch the transmitter on and bring it close to the console."),
            Presence::Connected => "",
        }
    }

    pub fn shown(self) -> String {
        openstentor_i18n::translate("", self.label())
    }

    /// [`Presence::advice`] in the language in force; empty when there is nothing to do.
    pub fn advice_shown(self) -> String {
        match self.advice() {
            "" => String::new(),
            text => openstentor_i18n::translate("", text),
        }
    }
}

/// One transmitter slot of `RADIO`, with the telemetry the console sends for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transmitter {
    /// 0 for the first; the source `Wireless(index + 1)` plays it.
    pub index: usize,
    pub model: TransmitterModel,
    pub connected: bool,
    /// `txBatteryLevel`. Its scale is not established: 0 to 100 percent is the reading.
    pub battery: Option<i64>,
    pub charging: Option<bool>,
    /// `txRecord`: the transmitter records on its own memory (likely).
    pub recording: Option<bool>,
    /// `txRemoteMute`: the transmitter is muted from the console (likely).
    pub muted: Option<bool>,
    /// `txSignalQuality`, scale not established.
    pub signal_quality: Option<i64>,
    /// `txRssi`, unit not established.
    pub rssi: Option<i64>,
    pub gain_assist: Option<GainAssist>,
}

impl Transmitter {
    pub fn presence(&self) -> Presence {
        if self.connected {
            Presence::Connected
        } else if self.model == TransmitterModel::None {
            Presence::Empty
        } else {
            Presence::Away
        }
    }

    /// The battery as a percentage, only while the transmitter is connected and the figure is
    /// within 1 to 100. Zero is what the console sends when it has nothing to say.
    pub fn battery_percent(&self) -> Option<u8> {
        let level = self.battery.filter(|l| (1..=100).contains(l))?;
        self.connected.then_some(level as u8)
    }

    /// A connected transmitter below 20 percent.
    pub fn battery_low(&self) -> bool {
        self.battery_percent().is_some_and(|p| p < LOW_BATTERY)
    }

    /// The model, when the console named one.
    pub fn model_known(&self) -> bool {
        self.model != TransmitterModel::None
    }

    /// Muted, by the transmitter's own report or because the channel asked it to stop sending.
    pub fn muted_now(&self, channel_mute: Option<bool>) -> bool {
        self.muted == Some(true) || channel_mute == Some(true)
    }

    /// The battery in words, for a connected transmitter whose figure can be read.
    pub fn battery_text(&self) -> Option<String> {
        let percent = self.battery_percent()?;
        Some(if self.charging == Some(true) {
            tr!("{percent} %, charging", percent = percent)
        } else {
            tr!("{percent} %", percent = percent)
        })
    }

    /// One line for a connected transmitter: battery, recording, mute. Empty when it is not connected.
    pub fn detail(&self, channel_mute: Option<bool>) -> String {
        if !self.connected {
            return String::new();
        }
        let mut parts = Vec::new();
        if let Some(battery) = self.battery_text() {
            parts.push(tr!("Battery: {level}", level = battery));
        }
        if self.recording == Some(true) {
            parts.push(tr!("Recording"));
        }
        if self.muted_now(channel_mute) {
            parts.push(tr!("Muted"));
        }
        parts.join(", ")
    }

    /// What the console stores, for advanced mode. Never holds a serial number.
    pub fn raw(&self) -> String {
        format!(
            "txDeviceType {} ({}, likely), txConnected {}, txBatteryLevel {}, txChargingState {}, txRecord {}, txRemoteMute {}, txSignalQuality {}, txRssi {}; scales and units not established",
            self.model.code(),
            self.model.label(),
            self.connected,
            self.battery.map_or_else(|| "-".to_string(), |v| v.to_string()),
            self.charging.map_or("-", |v| if v { "true" } else { "false" }),
            self.recording.map_or("-", |v| if v { "true" } else { "false" }),
            self.muted.map_or("-", |v| if v { "true" } else { "false" }),
            self.signal_quality.map_or_else(|| "-".to_string(), |v| v.to_string()),
            self.rssi.map_or_else(|| "-".to_string(), |v| v.to_string()),
        )
    }
}

/// Percentage under which the battery is called low.
pub const LOW_BATTERY: u8 = 20;

fn flag(n: &Node, key: &str) -> Option<bool> {
    let v = n.prop(key)?;
    v.as_bool().or_else(|| v.as_i64().map(|i| i != 0))
}

fn number(n: &Node, key: &str) -> Option<i64> {
    n.prop(key)?.as_i64()
}

fn read_one(index: usize, node: &Node) -> Transmitter {
    Transmitter {
        index,
        model: TransmitterModel::read(node, "txDeviceType").unwrap_or(TransmitterModel::None),
        connected: flag(node, "txConnected").unwrap_or(false),
        battery: number(node, "txBatteryLevel"),
        charging: flag(node, "txChargingState"),
        recording: flag(node, "txRecord"),
        muted: flag(node, "txRemoteMute"),
        signal_quality: number(node, "txSignalQuality"),
        rssi: number(node, "txRssi"),
        gain_assist: GainAssist::read(node, "txGainAssist"),
    }
}

/// How many receivers the console has: two on a Pro II, one on a Duo. A model this version does not
/// know gets every slot the console lists.
pub fn receivers(tree: &Node) -> usize {
    match Layout::of(tree).model {
        Model::ProII => PRO_II_RECEIVERS,
        Model::Duo => DUO_RECEIVERS,
        Model::Unknown(_) => usize::MAX,
    }
}

/// The transmitter slots of the console, one per receiver. Serial numbers are not read.
pub fn transmitters(tree: &Node) -> Vec<Transmitter> {
    let Some((_, radio)) = tree.find("RADIO") else { return Vec::new() };
    radio
        .children_named("RADIOTX")
        .map(|(_, node)| node)
        .take(receivers(tree))
        .enumerate()
        .map(|(index, node)| read_one(index, node))
        .collect()
}

/// The transmitter a wireless source plays, `None` for any other source.
pub fn for_source(tree: &Node, source: Source) -> Option<Transmitter> {
    let Source::Wireless(n) = source else { return None };
    let index = usize::from(n).checked_sub(1)?;
    transmitters(tree).into_iter().find(|t| t.index == index)
}

/// `channelWirelessMute` of channel `channel` (0 for the first): the console asks the transmitter
/// of the channel to stop sending. Read only.
pub fn channel_mute(tree: &Node, channel: usize) -> Option<bool> {
    let (_, node) = tree.children_named("CHANNEL").nth(channel)?;
    flag(node, "channelWirelessMute")
}

/// `channelWirelessMute` of the channel that plays the wireless source of `transmitter`.
pub fn mute_for(tree: &Node, transmitter: &Transmitter) -> Option<bool> {
    let id = Source::Wireless(u8::try_from(transmitter.index + 1).ok()?).id();
    let channels = tree.children_named("CHANNEL").count();
    let channel = (0..channels).find(|c| crate::inputs::channel_source(tree, *c) == Some(id))?;
    channel_mute(tree, channel)
}

/// The serial number of each transmitter slot, `None` for an empty one. Call only after the user
/// asked to see them; the result hides them from `Debug`, and nothing here logs them.
pub fn revealed_serials(tree: &Node) -> Vec<Option<Revealed>> {
    let Some((_, radio)) = tree.find("RADIO") else { return Vec::new() };
    radio
        .children_named("RADIOTX")
        .take(receivers(tree))
        .map(|(_, node)| {
            node.prop("txDeviceSN")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| Revealed::new(s.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(props: &[(&str, Value)]) -> Node {
        let mut n = Node::new("RADIOTX");
        for (k, v) in props {
            n.set(k, v.clone());
        }
        n
    }

    fn tree(slots: Vec<Node>) -> Node {
        let mut root = Node::new("Rodecaster");
        let mut system = Node::new("SYSTEM");
        system.set("boardType", Value::Int(0));
        root.children.push(system);
        let mut radio = Node::new("RADIO");
        radio.children = slots;
        root.children.push(radio);
        root
    }

    fn connected() -> Node {
        slot(&[
            ("txDeviceType", Value::Int(1)),
            ("txConnected", Value::Bool(true)),
            ("txBatteryLevel", Value::Int(80)),
            ("txChargingState", Value::Bool(false)),
            ("txRecord", Value::Bool(true)),
            ("txRemoteMute", Value::Bool(false)),
            ("txSignalQuality", Value::Int(3)),
            ("txRssi", Value::Int(-52)),
            ("txGainAssist", Value::Int(0)),
            ("txDeviceSN", Value::String("SERIAL123".into())),
        ])
    }

    fn empty() -> Node {
        slot(&[
            ("txDeviceType", Value::Int(-1)),
            ("txConnected", Value::Bool(false)),
            ("txBatteryLevel", Value::Int(0)),
        ])
    }

    #[test]
    fn a_connected_transmitter_is_read_with_its_telemetry() {
        let found = transmitters(&tree(vec![connected(), empty()]));
        assert_eq!(found.len(), 2);
        let t = found[0];
        assert_eq!(t.presence(), Presence::Connected);
        assert_eq!(t.model, TransmitterModel::WirelessPro);
        assert_eq!(t.battery_percent(), Some(80));
        assert!(!t.battery_low());
        assert_eq!((t.recording, t.muted, t.charging), (Some(true), Some(false), Some(false)));
        assert_eq!((t.signal_quality, t.rssi), (Some(3), Some(-52)));
        assert_eq!(t.gain_assist, Some(GainAssist::Auto));
        assert_eq!(found[1].presence(), Presence::Empty);
        assert_eq!(found[1].battery_percent(), None);
    }

    #[test]
    fn the_detail_line_names_only_what_the_console_said() {
        let t = transmitters(&tree(vec![connected(), empty()]));
        assert_eq!(t[0].detail(None), "Battery: 80 %, Recording");
        assert_eq!(t[0].detail(Some(true)), "Battery: 80 %, Recording, Muted");
        assert_eq!(t[1].detail(Some(true)), "");
        let mut node = connected();
        node.set("txChargingState", Value::Bool(true));
        node.set("txRemoteMute", Value::Bool(true));
        let charging = transmitters(&tree(vec![node]))[0];
        assert_eq!(charging.battery_text().as_deref(), Some("80 %, charging"));
        assert!(charging.muted_now(None));
        assert!(!charging.raw().contains("SERIAL123"));
    }

    #[test]
    fn a_paired_transmitter_that_is_not_connected_is_away_and_has_no_battery() {
        let away = slot(&[
            ("txDeviceType", Value::Int(0)),
            ("txConnected", Value::Bool(false)),
            ("txBatteryLevel", Value::Int(55)),
        ]);
        let t = transmitters(&tree(vec![away]))[0];
        assert_eq!(t.presence(), Presence::Away);
        assert_eq!(t.battery_percent(), None);
        assert!(!Presence::Away.advice().is_empty() && Presence::Connected.advice().is_empty());
    }

    #[test]
    fn a_battery_outside_its_reading_is_not_shown_and_a_low_one_is_called_low() {
        let mut node = connected();
        node.set("txBatteryLevel", Value::Int(250));
        assert_eq!(transmitters(&tree(vec![node.clone()]))[0].battery_percent(), None);
        node.set("txBatteryLevel", Value::Int(0));
        assert_eq!(transmitters(&tree(vec![node.clone()]))[0].battery_percent(), None);
        node.set("txBatteryLevel", Value::Int(12));
        assert!(transmitters(&tree(vec![node]))[0].battery_low());
    }

    #[test]
    fn a_model_code_nobody_knows_still_counts_as_paired() {
        let odd = slot(&[("txDeviceType", Value::Int(9)), ("txConnected", Value::Bool(false))]);
        let t = transmitters(&tree(vec![odd]))[0];
        assert_eq!(t.presence(), Presence::Away);
        assert!(t.model_known());
    }

    #[test]
    fn a_duo_has_one_receiver_and_a_pro_has_two() {
        let mut duo = tree(vec![connected(), connected()]);
        duo.children[0].set("boardType", Value::Int(1));
        assert_eq!(transmitters(&duo).len(), 1);
        assert_eq!(transmitters(&tree(vec![connected(), connected(), connected()])).len(), 2);
    }

    #[test]
    fn a_wireless_source_finds_its_transmitter_and_no_other_does() {
        let t = tree(vec![connected(), empty()]);
        assert_eq!(for_source(&t, Source::Wireless(1)).map(|t| t.index), Some(0));
        assert_eq!(for_source(&t, Source::Wireless(2)).map(|t| t.presence()), Some(Presence::Empty));
        assert_eq!(for_source(&t, Source::Combo(1)), None);
        assert_eq!(for_source(&t, Source::Bluetooth), None);
    }

    #[test]
    fn serial_numbers_come_only_from_the_function_that_hides_them() {
        let t = tree(vec![connected(), empty()]);
        assert!(!format!("{:?}", transmitters(&t)).contains("SERIAL123"));
        let serials = revealed_serials(&t);
        assert_eq!(serials[0].as_ref().map(Revealed::as_str), Some("SERIAL123"));
        assert!(serials[1].is_none());
        assert!(!format!("{serials:?}").contains("SERIAL123"));
    }

    #[test]
    fn the_mute_of_a_channel_is_read_from_its_own_block() {
        let mut root = tree(vec![]);
        for muted in [false, true] {
            let mut c = Node::new("CHANNEL");
            c.set("channelWirelessMute", Value::Bool(muted));
            root.children.push(c);
        }
        assert_eq!(channel_mute(&root, 0), Some(false));
        assert_eq!(channel_mute(&root, 1), Some(true));
        assert_eq!(channel_mute(&root, 2), None);
    }
}
