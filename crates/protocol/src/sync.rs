use crate::tree::Node;
use crate::value::{DecodeError, Reader, Result, Value, write_compressed_int, write_string};

const PROPERTY_CHANGED: u8 = 1;
const FULL_SYNC: u8 = 2;
const CHILD_ADDED: u8 = 3;
const CHILD_REMOVED: u8 = 4;
const CHILD_MOVED: u8 = 5;
const PROPERTY_REMOVED: u8 = 6;

/// A `ValueTreeSynchroniser` message. Paths are child indices from the root.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    FullSync(Node),
    PropertyChanged { path: Vec<usize>, name: String, value: Value },
    PropertyRemoved { path: Vec<usize>, name: String },
    ChildAdded { path: Vec<usize>, index: usize, node: Node },
    ChildRemoved { path: Vec<usize>, index: usize },
    ChildMoved { path: Vec<usize>, from: usize, to: usize },
}

fn read_path(r: &mut Reader) -> Result<Vec<usize>> {
    let n = r.index()?;
    if n > 64 {
        return Err(DecodeError(format!("path of {n} levels")));
    }
    (0..n).map(|_| r.index()).collect()
}

fn write_path(out: &mut Vec<u8>, path: &[usize]) {
    write_compressed_int(out, path.len() as i32);
    for i in path {
        write_compressed_int(out, *i as i32);
    }
}

pub fn decode(message: &[u8]) -> Result<Change> {
    let mut r = Reader::new(message);
    let kind = r.byte()?;
    if kind == FULL_SYNC {
        return Ok(Change::FullSync(Node::read(&mut r)?));
    }
    let path = read_path(&mut r)?;
    Ok(match kind {
        PROPERTY_CHANGED => {
            let name = r.string()?;
            Change::PropertyChanged { path, name, value: r.value()? }
        }
        PROPERTY_REMOVED => Change::PropertyRemoved { path, name: r.string()? },
        CHILD_ADDED => {
            let index = r.index()?;
            Change::ChildAdded { path, index, node: Node::read(&mut r)? }
        }
        CHILD_REMOVED => Change::ChildRemoved { path, index: r.index()? },
        CHILD_MOVED => {
            let from = r.index()?;
            Change::ChildMoved { path, from, to: r.index()? }
        }
        other => return Err(DecodeError(format!("unknown message type {other}"))),
    })
}

pub fn encode(c: &Change) -> Vec<u8> {
    let mut out = Vec::new();
    match c {
        Change::FullSync(n) => {
            out.push(FULL_SYNC);
            n.write(&mut out);
        }
        Change::PropertyChanged { path, name, value } => {
            out.push(PROPERTY_CHANGED);
            write_path(&mut out, path);
            write_string(&mut out, name);
            value.write(&mut out);
        }
        Change::PropertyRemoved { path, name } => {
            out.push(PROPERTY_REMOVED);
            write_path(&mut out, path);
            write_string(&mut out, name);
        }
        Change::ChildAdded { path, index, node } => {
            out.push(CHILD_ADDED);
            write_path(&mut out, path);
            write_compressed_int(&mut out, *index as i32);
            node.write(&mut out);
        }
        Change::ChildRemoved { path, index } => {
            out.push(CHILD_REMOVED);
            write_path(&mut out, path);
            write_compressed_int(&mut out, *index as i32);
        }
        Change::ChildMoved { path, from, to } => {
            out.push(CHILD_MOVED);
            write_path(&mut out, path);
            write_compressed_int(&mut out, *from as i32);
            write_compressed_int(&mut out, *to as i32);
        }
    }
    out
}

/// Applies a change to a local mirror of the console tree. Returns false if the path is unknown.
pub fn apply(root: &mut Option<Node>, c: &Change) -> bool {
    if let Change::FullSync(n) = c {
        *root = Some(n.clone());
        return true;
    }
    let Some(r) = root.as_mut() else { return false };
    match c {
        Change::PropertyChanged { path, name, value } => {
            r.at_mut(path).map(|n| n.set(name, value.clone())).is_some()
        }
        Change::PropertyRemoved { path, name } => r.at_mut(path).map(|n| n.remove(name)).is_some(),
        Change::ChildAdded { path, index, node } => match r.at_mut(path) {
            Some(n) => {
                let i = (*index).min(n.children.len());
                n.children.insert(i, node.clone());
                true
            }
            None => false,
        },
        Change::ChildRemoved { path, index } => match r.at_mut(path) {
            Some(n) if *index < n.children.len() => {
                n.children.remove(*index);
                true
            }
            _ => false,
        },
        Change::ChildMoved { path, from, to } => match r.at_mut(path) {
            Some(n) if *from < n.children.len() && *to < n.children.len() => {
                let child = n.children.remove(*from);
                n.children.insert(*to, child);
                true
            }
            _ => false,
        },
        Change::FullSync(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captured_messages() {
        let fader = b"\x01\x01\x02\x00\x01\x0afaderLevel\x00\x01\x05\x01\x16\x00\x00\x00";
        assert_eq!(
            decode(fader).unwrap(),
            Change::PropertyChanged { path: vec![0, 10], name: "faderLevel".into(), value: Value::Int(22) }
        );
        assert_eq!(encode(&decode(fader).unwrap()), fader);

        let transfer = b"\x01\x01\x01\x01\x0ftransferModeType\x00\x01\x05\x01\x02\x00\x00\x00";
        assert_eq!(
            decode(transfer).unwrap(),
            Change::PropertyChanged { path: vec![15], name: "transferModeType".into(), value: Value::Int(2) }
        );

        let pad = b"\x03\x01\x01\x02\x9a\x02\x01\x18PAD\x00\x00\x00";
        assert_eq!(
            decode(pad).unwrap(),
            Change::ChildAdded { path: vec![666], index: 24, node: Node::new("PAD") }
        );
        assert_eq!(encode(&decode(pad).unwrap()), pad);
    }

    #[test]
    fn mirror() {
        let mut root = None;
        let mut fader = Node::new("FADER");
        fader.set("faderLevel", Value::Int(0));
        let mut panel = Node::new("PHYSICALINTERFACE");
        panel.children.push(fader);
        let mut tree = Node::new("Rodecaster");
        tree.children.push(panel);
        assert!(apply(&mut root, &decode(&encode(&Change::FullSync(tree))).unwrap()));
        let c =
            Change::PropertyChanged { path: vec![0, 0], name: "faderLevel".into(), value: Value::Int(40) };
        assert!(apply(&mut root, &c));
        assert_eq!(root.as_ref().unwrap().at(&[0, 0]).unwrap().prop("faderLevel"), Some(&Value::Int(40)));
        assert!(!apply(&mut root, &Change::ChildRemoved { path: vec![9], index: 0 }));
    }
}
