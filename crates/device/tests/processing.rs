use openstentor_device::processing::{
    Kind, PARAMS, Scope, channel_paths, master_path, param, read_channel, read_master, scope_params, set,
    set_display,
};
use openstentor_protocol::{Change, Node, Value, apply};
use serde_json::Value as Json;

fn node_name(scope: Scope) -> &'static str {
    match scope {
        Scope::Channel => "CHANNEL",
        Scope::Master => "MASTERCHANNEL",
        Scope::Ducker => "DUCKER",
        Scope::Effects => "EFFECTS_PARAMETERS",
    }
}

fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    root.children.push(Node::new("PHYSICALINTERFACE"));
    for scope in [Scope::Channel, Scope::Channel, Scope::Master] {
        let mut node = Node::new(node_name(scope));
        for p in scope_params(scope) {
            node.set(p.name, p.default_value().to_value());
        }
        root.children.push(node);
    }
    root
}

#[test]
fn writes_apply_to_the_tree_and_read_back() {
    let mut tree = Some(console());
    let paths = channel_paths(tree.as_ref().expect("tree"));
    assert_eq!(paths, vec![vec![1], vec![2]]);
    let master = master_path(tree.as_ref().expect("tree")).expect("master");

    let changes = [
        set(&paths[1], param("compressorThreshold").expect("p"), 0.4),
        set(&paths[1], param("eqHighOn").expect("p"), false),
        set_display(&paths[1], param("eqHighGain").expect("p"), 6.0).expect("display"),
        set(&master, param("masterCompellorGain").expect("p"), 2.0),
    ];
    for c in &changes {
        assert!(apply(&mut tree, c));
    }
    let tree = tree.expect("tree");
    let ch = read_channel(tree.at(&paths[1]).expect("channel"));
    assert_eq!(ch.compressor.threshold, 0.4);
    assert!(!ch.eq.high.on);
    assert!((ch.eq.high.gain - 0.75).abs() < 1e-9);
    let gain = param("eqHighGain").expect("p");
    let shown = gain.read_display(tree.at(&paths[1]).expect("channel")).expect("display");
    assert!((shown - 6.0).abs() < 1e-9);
    assert_eq!(read_channel(tree.at(&paths[0]).expect("channel")).compressor.threshold, 2.0 / 3.0);
    assert_eq!(read_master(tree.at(&master).expect("master")).compellor.gain, 1.0);
}

#[test]
fn every_write_is_a_property_change_of_the_right_kind() {
    for p in PARAMS {
        let Change::PropertyChanged { name, value, .. } = set(&[0], p, 0.75) else { panic!("{}", p.name) };
        assert_eq!(name, p.name);
        let ok = match p.kind {
            Kind::Bool => matches!(value, Value::Bool(_)),
            Kind::Int => matches!(value, Value::Int(_)),
            Kind::Float => matches!(value, Value::Double(_)),
        };
        assert!(ok, "{}", p.name);
    }
}

fn collect<'a>(node: &'a Json, name: &str, out: &mut Vec<&'a serde_json::Map<String, Json>>) {
    if node.get("nom").and_then(Json::as_str) == Some(name)
        && let Some(props) = node.get("props").and_then(Json::as_object)
    {
        out.push(props);
    }
    if let Some(children) = node.get("enfants").and_then(Json::as_array) {
        for c in children {
            collect(c, name, out);
        }
    }
}

fn to_node(name: &str, props: &serde_json::Map<String, Json>) -> Node {
    let mut node = Node::new(name);
    for p in PARAMS {
        let Some(v) = props.get(p.name) else { continue };
        let value = match v {
            Json::Bool(b) => Value::Bool(*b),
            Json::Number(n) if n.is_i64() => Value::Int(n.as_i64().expect("int") as i32),
            Json::Number(n) => Value::Double(n.as_f64().expect("number")),
            _ => continue,
        };
        node.set(p.name, value);
    }
    node
}

#[test]
fn real_dump_holds_every_parameter() {
    let Some(path) = std::env::var_os("OPENSTENTOR_REAL_JSON") else { return };
    let text = std::fs::read_to_string(path).expect("read dump");
    let json: Json = serde_json::from_str(&text).expect("parse dump");
    let root = json.get("etat").unwrap_or(&json);

    for scope in [Scope::Channel, Scope::Master] {
        let name = node_name(scope);
        let mut nodes = Vec::new();
        collect(root, name, &mut nodes);
        let expected = if scope == Scope::Channel { 10 } else { 1 };
        assert_eq!(nodes.len(), expected, "{name} count");
        for (index, props) in nodes.iter().enumerate() {
            for p in scope_params(scope) {
                let v = props.get(p.name);
                assert!(v.is_some(), "{name} {index} lacks {}", p.name);
                let v = v.expect("present");
                let kind_ok = match p.kind {
                    Kind::Bool => v.is_boolean(),
                    Kind::Int => v.is_i64(),
                    Kind::Float => v.is_number(),
                };
                assert!(kind_ok, "{name} {index}: {} has the wrong kind", p.name);
                if let Some(x) = v.as_f64() {
                    assert!(x >= p.min && x <= p.max, "{name} {index}: {} out of range", p.name);
                }
            }
            let node = to_node(name, props);
            let missing = match scope {
                Scope::Channel => read_channel(&node).missing,
                _ => read_master(&node).missing,
            };
            assert!(missing.is_empty(), "{name} {index} missing {missing:?}");
        }
    }
}
