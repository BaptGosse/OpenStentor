use openstentor_protocol::usb::{REPORT_ID_IN, REPORT_SIZE, Reassembler, to_reports};
use openstentor_protocol::value::Reader;
use openstentor_protocol::{Change, Node, Value, apply, decode, encode};
use proptest::prelude::*;

fn value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Void),
        Just(Value::Undefined),
        any::<i32>().prop_map(Value::Int),
        any::<bool>().prop_map(Value::Bool),
        any::<f64>().prop_filter("NaN never equals itself", |d| !d.is_nan()).prop_map(Value::Double),
        "[^\\x00]{0,24}".prop_map(Value::String),
        any::<i64>().prop_map(Value::Int64),
        proptest::collection::vec(any::<u8>(), 0..32).prop_map(Value::Binary),
    ];
    leaf.prop_recursive(3, 24, 6, |inner| proptest::collection::vec(inner, 0..6).prop_map(Value::Array))
}

fn node() -> impl Strategy<Value = Node> {
    let props = proptest::collection::vec(("[a-zA-Z]{1,16}", value()), 0..5);
    let leaf = ("[A-Z]{1,12}", props).prop_map(|(name, props)| Node { name, props, children: vec![] });
    leaf.prop_recursive(4, 48, 5, |inner| {
        (
            "[A-Z]{1,12}",
            proptest::collection::vec(("[a-zA-Z]{1,16}", value()), 0..5),
            proptest::collection::vec(inner, 0..5),
        )
            .prop_map(|(name, props, children)| Node { name, props, children })
    })
}

fn path() -> impl Strategy<Value = Vec<usize>> {
    proptest::collection::vec(0usize..1000, 0..6)
}

fn change() -> impl Strategy<Value = Change> {
    prop_oneof![
        node().prop_map(Change::FullSync),
        (path(), "[a-zA-Z]{1,16}", value()).prop_map(|(path, name, value)| Change::PropertyChanged {
            path,
            name,
            value
        }),
        (path(), "[a-zA-Z]{1,16}").prop_map(|(path, name)| Change::PropertyRemoved { path, name }),
        (path(), 0usize..1000, node()).prop_map(|(path, index, node)| Change::ChildAdded {
            path,
            index,
            node
        }),
        (path(), 0usize..1000).prop_map(|(path, index)| Change::ChildRemoved { path, index }),
        (path(), 0usize..1000, 0usize..1000).prop_map(|(path, from, to)| Change::ChildMoved {
            path,
            from,
            to
        }),
    ]
}

fn as_input(mut wire: Vec<u8>) -> Vec<u8> {
    for i in (0..wire.len()).step_by(REPORT_SIZE) {
        wire[i] = REPORT_ID_IN;
    }
    wire
}

proptest! {
    #[test]
    fn values_round_trip(v in value()) {
        let mut bytes = Vec::new();
        v.write(&mut bytes);
        let mut r = Reader::new(&bytes);
        prop_assert_eq!(r.value().expect("decode"), v);
        prop_assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn trees_round_trip(n in node()) {
        let mut bytes = Vec::new();
        n.write(&mut bytes);
        let mut r = Reader::new(&bytes);
        prop_assert_eq!(Node::read(&mut r).expect("decode"), n);
        prop_assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn changes_round_trip(c in change()) {
        prop_assert_eq!(decode(&encode(&c)).expect("decode"), c);
    }

    #[test]
    fn framing_round_trips(message in proptest::collection::vec(any::<u8>(), 1..4000)) {
        let mut reassembler = Reassembler::default();
        let wire = as_input(to_reports(&message));
        let got = wire.chunks(REPORT_SIZE).find_map(|r| reassembler.push(r));
        prop_assert_eq!(got, Some(message));
    }

    #[test]
    fn decoding_garbage_never_panics(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        let _ = decode(&bytes);
        let _ = Node::read(&mut Reader::new(&bytes));
        let _ = Reader::new(&bytes).value();
    }

    #[test]
    fn reassembling_garbage_never_panics(reports in proptest::collection::vec(proptest::collection::vec(any::<u8>(), 0..300), 0..16)) {
        let mut reassembler = Reassembler::default();
        for r in &reports {
            let _ = reassembler.push(r);
        }
    }

    #[test]
    fn applying_arbitrary_changes_never_panics(base in node(), changes in proptest::collection::vec(change(), 0..16)) {
        let mut mirror = Some(base);
        for c in &changes {
            apply(&mut mirror, c);
        }
    }
}

#[test]
fn most_negative_compressed_int_does_not_overflow() {
    let bytes = [0x84, 0x00, 0x00, 0x00, 0x80];
    assert_eq!(Reader::new(&bytes).compressed_int().expect("decode"), i32::MIN);
}

#[test]
fn oversized_value_is_rejected() {
    let bytes = [0x01, 0x7f, 0x02, b'a', 0x00];
    assert!(Reader::new(&bytes).value().is_err());
}

#[test]
fn deeply_nested_arrays_are_rejected() {
    let mut bytes = Vec::new();
    let mut v = Value::Int(1);
    for _ in 0..200 {
        v = Value::Array(vec![v]);
    }
    v.write(&mut bytes);
    assert!(Reader::new(&bytes).value().is_err());
}
