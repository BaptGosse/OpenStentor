use serde_json::{Map, Value as Json, json};

use crate::value::{DecodeError, Reader, Result, Value, write_compressed_int, write_string};

/// One `ValueTree` node: a type name, typed properties and ordered children.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Node {
    pub name: String,
    pub props: Vec<(String, Value)>,
    pub children: Vec<Node>,
}

const MAX_DEPTH: usize = 64;

impl Node {
    pub fn new(name: impl Into<String>) -> Self {
        Node { name: name.into(), ..Default::default() }
    }

    pub fn read(r: &mut Reader) -> Result<Node> {
        Self::read_at(r, 0)
    }

    fn read_at(r: &mut Reader, depth: usize) -> Result<Node> {
        if depth > MAX_DEPTH {
            return Err(DecodeError("tree too deep".into()));
        }
        let name = r.string()?;
        if name.is_empty() {
            return Err(DecodeError(format!("unnamed node at byte {}", r.pos)));
        }
        let prop_count = r.index()?;
        let mut props = Vec::with_capacity(prop_count.min(1024));
        for _ in 0..prop_count {
            let key = r.string()?;
            props.push((key, r.value()?));
        }
        let child_count = r.index()?;
        let mut children = Vec::with_capacity(child_count.min(4096));
        for _ in 0..child_count {
            children.push(Self::read_at(r, depth + 1)?);
        }
        Ok(Node { name, props, children })
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        write_string(out, &self.name);
        write_compressed_int(out, self.props.len() as i32);
        for (k, v) in &self.props {
            write_string(out, k);
            v.write(out);
        }
        write_compressed_int(out, self.children.len() as i32);
        for c in &self.children {
            c.write(out);
        }
    }

    pub fn prop(&self, key: &str) -> Option<&Value> {
        self.props.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn set(&mut self, key: &str, v: Value) {
        match self.props.iter_mut().find(|(k, _)| k == key) {
            Some((_, old)) => *old = v,
            None => self.props.push((key.to_string(), v)),
        }
    }

    pub fn remove(&mut self, key: &str) {
        self.props.retain(|(k, _)| k != key);
    }

    pub fn at(&self, path: &[usize]) -> Option<&Node> {
        path.iter().try_fold(self, |n, i| n.children.get(*i))
    }

    pub fn at_mut(&mut self, path: &[usize]) -> Option<&mut Node> {
        path.iter().try_fold(self, |n, i| n.children.get_mut(*i))
    }

    /// Children of the given type, with their index in this node.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = (usize, &'a Node)> + 'a {
        self.children.iter().enumerate().filter(move |(_, n)| n.name == name)
    }

    /// First node of the given type in depth-first order, with its path from this node.
    pub fn find(&self, name: &str) -> Option<(Vec<usize>, &Node)> {
        if self.name == name {
            return Some((Vec::new(), self));
        }
        self.children.iter().enumerate().find_map(|(i, c)| {
            c.find(name).map(|(mut p, n)| {
                p.insert(0, i);
                (p, n)
            })
        })
    }

    /// (node count, property count) of this subtree.
    pub fn count(&self) -> (usize, usize) {
        self.children.iter().fold((1, self.props.len()), |(n, p), c| {
            let (cn, cp) = c.count();
            (n + cn, p + cp)
        })
    }

    pub fn to_json(&self) -> Json {
        let mut props = Map::new();
        for (k, v) in &self.props {
            props.insert(k.clone(), v.to_json());
        }
        let mut o = Map::new();
        o.insert("type".into(), json!(self.name));
        if !props.is_empty() {
            o.insert("props".into(), Json::Object(props));
        }
        if !self.children.is_empty() {
            o.insert("children".into(), Json::Array(self.children.iter().map(Node::to_json).collect()));
        }
        Json::Object(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Node {
        Node {
            name: "Rodecaster".into(),
            props: vec![],
            children: vec![
                Node {
                    name: "PHYSICALINTERFACE".into(),
                    props: vec![
                        ("onOffSw".into(), Value::Int(1)),
                        ("hwScreenBrightness".into(), Value::Int(250)),
                    ],
                    children: vec![Node {
                        name: "FADER".into(),
                        props: vec![
                            ("faderMin".into(), Value::Int(0)),
                            ("faderMax".into(), Value::Int(127)),
                            ("faderLevel".into(), Value::Int(29)),
                        ],
                        children: vec![],
                    }],
                },
                Node {
                    name: "PAD".into(),
                    props: vec![("padName".into(), Value::String("Applause".into()))],
                    children: vec![],
                },
            ],
        }
    }

    #[test]
    fn round_trip() {
        let a = sample();
        let mut b = Vec::new();
        a.write(&mut b);
        let mut r = Reader::new(&b);
        assert_eq!(Node::read(&mut r).unwrap(), a);
        assert_eq!(r.remaining(), 0);
        assert_eq!(a.find("FADER").unwrap().0, vec![0, 0]);
        assert_eq!(a.count(), (4, 6));
    }

    #[test]
    fn captured_prefix() {
        let b = b"Rodecaster\x00\x00\x01\x01PHYSICALINTERFACE\x00\x01\x02onOffSw\x00\x01\x05\x01\x01\x00\x00\x00hwScreenBrightness\x00\x01\x05\x01\xfa\x00\x00\x00\x01\x01POT\x00\x01\x03potMin\x00\x01\x05\x01\x00\x00\x00\x00potMax\x00\x01\x05\x01\x7f\x00\x00\x00potLevel\x00\x01\x05\x01\x1d\x00\x00\x00\x00";
        let n = Node::read(&mut Reader::new(b)).unwrap();
        assert_eq!(n.at(&[0, 0]).unwrap().prop("potLevel"), Some(&Value::Int(29)));
        assert_eq!(n.at(&[0]).unwrap().prop("hwScreenBrightness"), Some(&Value::Int(250)));
    }
}
