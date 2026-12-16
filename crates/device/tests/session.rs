use std::time::Duration;

use openstentor_device::{Event, ExportOptions, Session, Show, SimulatedConsole};
use openstentor_protocol::{Change, Value};

const WAIT: Duration = Duration::from_millis(10);

fn connected() -> Session<SimulatedConsole> {
    let mut session = Session::new(SimulatedConsole::sample());
    session.start().expect("start");
    session.wait_full_sync(Duration::from_secs(1)).expect("full sync");
    session
}

#[test]
fn handshake_returns_name_and_full_state() {
    let session = connected();
    assert_eq!(session.name(), Some("Simulated RØDECaster"));
    let tree = session.tree().expect("tree");
    let (panel_path, panel) = tree.find("PHYSICALINTERFACE").expect("panel");
    assert_eq!(panel_path, vec![0]);
    assert_eq!(panel.children_named("FADER").count(), 9);
}

#[test]
fn physical_changes_are_mirrored() {
    let mut session = connected();
    let moved = Change::PropertyChanged { path: vec![0, 2], name: "faderLevel".into(), value: Value::Int(5) };
    session.transport_mut().change(moved.clone());
    assert_eq!(session.poll(WAIT).expect("poll"), Some(Event::Changed(moved)));
    let fader = session.tree().and_then(|t| t.at(&[0, 2])).expect("fader");
    assert_eq!(fader.prop("faderLevel"), Some(&Value::Int(5)));
}

#[test]
fn property_writes_reach_the_console_and_the_mirror() {
    let mut session = connected();
    session.set_property(vec![1], "selectedBank", Value::Int(3)).expect("write");
    assert_eq!(session.transport_mut().received.len(), 1);
    assert_eq!(session.poll(WAIT).expect("poll"), None, "the console does not echo our own writes");
    let gui = session.tree().and_then(|t| t.at(&[1])).expect("gui");
    assert_eq!(gui.prop("selectedBank"), Some(&Value::Int(3)));
    let console_side = session.transport_mut().tree.as_ref().and_then(|t| t.at(&[1])).cloned().expect("gui");
    assert_eq!(console_side.prop("selectedBank"), Some(&Value::Int(3)));
}

#[test]
fn show_export_blanks_secrets_and_round_trips() {
    let session = connected();
    let tree = session.tree().expect("tree");
    let show = Show::from_tree(tree, "Simulated RØDECaster", Some("1.7.7"), ExportOptions::default());
    assert_eq!(show.name, "Studio");
    assert!(show.redacted.contains(&"NETWORK.wifiPSK".to_string()));
    assert!(show.redacted.contains(&"SYSTEM.systemSerialNumber".to_string()));
    let network = show.tree.find("NETWORK").map(|(_, n)| n.clone()).expect("network");
    assert_eq!(network.prop("wifiPSK"), Some(&Value::String(String::new())));

    let back = Show::from_json(&show.to_json()).expect("parse");
    assert_eq!(back, show);

    let full = Show::from_tree(tree, "x", None, ExportOptions { include_sensitive: true });
    assert!(full.redacted.is_empty());
}

#[test]
fn rejects_foreign_files() {
    assert!(Show::from_json(&serde_json::json!({ "format": "other" })).is_err());
}

#[test]
fn sensitivity_rules() {
    for name in [
        "wifiPSK",
        "wifiSSID",
        "sipRodeCode",
        "proxyPassword",
        "btConnectedAddress",
        "systemSerialNumber",
        "wifiScan3",
        "inputWirelessSN",
    ] {
        assert!(openstentor_device::is_sensitive(name), "{name}");
    }
    for name in ["faderLevel", "padName", "inputColour", "currentShowName", "channelInputSource"] {
        assert!(!openstentor_device::is_sensitive(name), "{name}");
    }
}

#[test]
fn drain_collects_every_pending_change_and_skips_bad_messages() {
    let mut session = connected();
    session.transport_mut().send_raw(&[0x09, 0x00]);
    for level in [10, 20, 30] {
        session.transport_mut().change(Change::PropertyChanged {
            path: vec![0, 0],
            name: "faderLevel".into(),
            value: Value::Int(level),
        });
    }
    let events = session.drain(WAIT).expect("drain");
    assert_eq!(events.len(), 3);
    assert_eq!(session.rejected(), 1);
    let fader = session.tree().and_then(|t| t.at(&[0, 0])).expect("fader");
    assert_eq!(fader.prop("faderLevel"), Some(&Value::Int(30)));
    assert!(session.drain(Duration::ZERO).expect("drain").is_empty());
}

#[test]
fn structural_changes_reach_the_console_and_the_mirror() {
    let mut session = connected();
    let (pads, _) =
        session.tree().and_then(|t| t.find("SOUNDPADS")).map(|(p, n)| (p, n.children.len())).expect("pads");
    let change =
        Change::ChildAdded { path: pads.clone(), index: 2, node: openstentor_protocol::Node::new("PAD") };
    session.send_change(change.clone()).expect("send");
    assert_eq!(session.transport_mut().received.last(), Some(&change));
    assert_eq!(session.tree().and_then(|t| t.at(&pads)).map(|n| n.children.len()), Some(3));
    let console_side =
        session.transport_mut().tree.as_ref().and_then(|t| t.at(&pads)).map(|n| n.children.len());
    assert_eq!(console_side, Some(3));
}
