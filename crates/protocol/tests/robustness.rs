use openstentor_protocol::usb::{REPORT_ID_IN, REPORT_SIZE, Reassembler, name_reply, to_reports};
use openstentor_protocol::value::Reader;
use openstentor_protocol::{Node, Value, apply, decode, encode};

const SEEDS: &[&[u8]] = &[
    b"\x01\x01\x02\x00\x01\x0afaderLevel\x00\x01\x05\x01\x16\x00\x00\x00",
    b"\x01\x01\x01\x01\x0ftransferModeType\x00\x01\x05\x01\x02\x00\x00\x00",
    b"\x03\x01\x01\x02\x9a\x02\x01\x18PAD\x00\x00\x00",
    b"\x06\x01\x01\x01\x0ftransferModeType\x00",
    b"\x04\x01\x00\x01\x00",
    b"\x05\x01\x00\x01\x00\x01\x01",
    b"\x02Rodecaster\x00\x00\x01\x01PHYSICALINTERFACE\x00\x01\x02onOffSw\x00\x01\x05\x01\x01\x00\x00\x00hwScreenBrightness\x00\x01\x05\x01\xfa\x00\x00\x00\x01\x01POT\x00\x01\x03potMin\x00\x01\x05\x01\x00\x00\x00\x00potMax\x00\x01\x05\x01\x7f\x00\x00\x00potLevel\x00\x01\x05\x01\x1d\x00\x00\x00\x00",
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn byte(&mut self) -> u8 {
        const EDGES: [u8; 8] = [0x00, 0x01, 0x7f, 0x80, 0x84, 0xff, 0x05, 0x07];
        if self.below(3) == 0 { EDGES[self.below(EDGES.len())] } else { self.next() as u8 }
    }

    fn random(&mut self, max: usize) -> Vec<u8> {
        let len = self.below(max + 1);
        (0..len).map(|_| self.byte()).collect()
    }

    fn mutate(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut v = seed.to_vec();
        for _ in 0..1 + self.below(4) {
            match self.below(5) {
                0 if !v.is_empty() => {
                    let i = self.below(v.len());
                    v[i] = self.byte();
                }
                1 if !v.is_empty() => {
                    let i = self.below(v.len());
                    v.remove(i);
                }
                2 => {
                    let i = self.below(v.len() + 1);
                    v.insert(i, self.byte());
                }
                3 => v.truncate(self.below(v.len() + 1)),
                _ if !v.is_empty() => {
                    let i = self.below(v.len());
                    let j = self.below(v.len());
                    let end = (i + 1 + self.below(8)).min(v.len());
                    let piece = v[i..end].to_vec();
                    v.splice(j..j, piece);
                }
                _ => {}
            }
        }
        v
    }
}

fn inputs(rng: &mut Rng, count: usize) -> Vec<Vec<u8>> {
    (0..count)
        .map(|i| match i % 3 {
            0 => rng.random(300),
            _ => {
                let seed = SEEDS[rng.below(SEEDS.len())];
                rng.mutate(seed)
            }
        })
        .collect()
}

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

#[test]
fn decoding_random_and_mutated_messages_never_panics() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for bytes in inputs(&mut rng, 6000) {
        if let Ok(change) = decode(&bytes) {
            let again = encode(&change);
            assert_eq!(decode(&again).map(|c| encode(&c)).ok(), Some(again));
        }
    }
}

#[test]
fn value_and_tree_parsers_never_panic() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for bytes in inputs(&mut rng, 6000) {
        let _ = Reader::new(&bytes).value();
        let _ = Reader::new(&bytes).compressed_int();
        let _ = Reader::new(&bytes).string();
        if let Ok(node) = Node::read(&mut Reader::new(&bytes)) {
            let _ = node.to_json();
            let _ = node.count();
            let _ = node.find("FADER");
        }
    }
}

#[test]
fn reassembling_random_and_mutated_reports_never_panics() {
    let mut rng = Rng(0x0dd_ba11_cafe_f00d);
    for bytes in inputs(&mut rng, 3000) {
        let mut reassembler = Reassembler::default();
        let mut wire = to_reports(&bytes);
        if rng.below(2) == 0 {
            wire = rng.mutate(&wire);
        }
        for i in (0..wire.len()).step_by(REPORT_SIZE) {
            wire[i] = REPORT_ID_IN;
        }
        for report in wire.chunks(REPORT_SIZE).chain(bytes.chunks(64)) {
            let _ = name_reply(report);
            if let Some(message) = reassembler.push(report) {
                let _ = decode(&message);
            }
        }
    }
}

#[test]
fn applying_random_and_mutated_changes_never_panics() {
    let mut rng = Rng(0xfeed_face_dead_beef);
    let mut mirror = Some(base());
    for bytes in inputs(&mut rng, 6000) {
        if let Ok(change) = decode(&bytes) {
            apply(&mut mirror, &change);
        }
        if rng.below(500) == 0 {
            mirror = Some(base());
        }
    }
    if let Some(tree) = &mirror {
        let _ = tree.count();
        let _ = tree.to_json();
    }
}

#[test]
fn huge_declared_lengths_are_rejected_without_allocating() {
    let huge_count = b"\x02Rodecaster\x00\x04\xff\xff\xff\x7f";
    assert!(decode(huge_count).is_err());
    let huge_children = b"\x02Rodecaster\x00\x00\x04\xff\xff\xff\x7f";
    assert!(decode(huge_children).is_err());
    let huge_array = b"\x01\x08\x07\x04\xff\xff\xff\x7f";
    assert!(Reader::new(huge_array).value().is_err());
    let huge_message = [REPORT_ID_IN, 0xff, 0xff, 0xff, 0x7f, 0, 0];
    assert!(Reassembler::default().push(&huge_message).is_none());
}

#[test]
fn deep_trees_and_long_paths_are_rejected() {
    let mut deep = vec![2u8];
    for _ in 0..200 {
        deep.extend_from_slice(b"N\x00\x00\x01\x01");
    }
    assert!(decode(&deep).is_err());
    let mut path = vec![1u8, 0x01, 0x7f];
    path.extend(std::iter::repeat_n(0x00, 200));
    assert!(decode(&path).is_err());
}
