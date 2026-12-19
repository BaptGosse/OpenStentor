#![no_main]

use libfuzzer_sys::fuzz_target;
use openstentor_protocol::Node;
use openstentor_protocol::value::Reader;

fuzz_target!(|data: &[u8]| {
    let _ = Reader::new(data).value();
    let _ = Reader::new(data).compressed_int();
    let _ = Reader::new(data).string();
    let mut reader = Reader::new(data);
    if let Ok(node) = Node::read(&mut reader) {
        let _ = node.to_json();
        let _ = node.count();
        let _ = node.find("FADER");
        let mut out = Vec::new();
        node.write(&mut out);
        let again = Node::read(&mut Reader::new(&out)).map(|n| {
            let mut bytes = Vec::new();
            n.write(&mut bytes);
            bytes
        });
        assert_eq!(again.ok(), Some(out));
    }
});
