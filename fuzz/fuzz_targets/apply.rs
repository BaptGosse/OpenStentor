#![no_main]

use libfuzzer_sys::fuzz_target;
use openstentor_protocol::{Node, Value, apply, decode};

fn base() -> Node {
    let mut fader = Node::new("FADER");
    fader.set("faderLevel", Value::Int(0));
    let mut panel = Node::new("PHYSICALINTERFACE");
    panel.children.push(fader);
    panel.children.push(Node::new("POT"));
    let mut tree = Node::new("Rodecaster");
    tree.children.push(panel);
    tree.children.push(Node::new("PAD"));
    tree
}

fuzz_target!(|data: &[u8]| {
    let Ok(change) = decode(data) else { return };
    let mut mirror = Some(base());
    for _ in 0..3 {
        apply(&mut mirror, &change);
    }
    let mut empty = None;
    apply(&mut empty, &change);
    for tree in [mirror, empty].into_iter().flatten() {
        let _ = tree.count();
        let _ = tree.to_json();
    }
});
