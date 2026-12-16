use openstentor_protocol::usb::{REPORT_ID_IN, REPORT_SIZE, Reassembler, to_reports};
use openstentor_protocol::{Change, Node, Value, decode, encode};

fn large_tree() -> Node {
    let mut root = Node::new("Rodecaster");
    for i in 0..400 {
        let mut mix = Node::new("MIX");
        mix.set("mixLevelWithAnchor", Value::String(format!("0.{i}|0.{i}")));
        mix.set("mixMute", Value::Bool(i % 3 == 0));
        mix.set("mixGain", Value::Double(i as f64 / 7.0));
        root.children.push(mix);
    }
    root
}

#[test]
fn full_sync_survives_hid_framing() {
    let tree = large_tree();
    let message = encode(&Change::FullSync(tree.clone()));
    assert!(message.len() > 10 * REPORT_SIZE, "the test must span many reports");

    let mut wire = to_reports(&message);
    for i in (0..wire.len()).step_by(REPORT_SIZE) {
        wire[i] = REPORT_ID_IN;
    }
    let mut reassembler = Reassembler::default();
    let received = wire.chunks(REPORT_SIZE).find_map(|r| reassembler.push(r)).expect("message");
    assert_eq!(decode(&received).expect("decode"), Change::FullSync(tree));
}

#[test]
fn garbage_reports_are_skipped() {
    let mut reassembler = Reassembler::default();
    assert!(reassembler.push(&[0x02, b'A', 0, 0, 0]).is_none());
    assert!(reassembler.push(&[REPORT_ID_IN, 0, 0, 0, 0, 0]).is_none());
    assert_eq!(reassembler.skipped, 1);
}
