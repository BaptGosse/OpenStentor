//! JSON Patch (RFC 6902): the daemon sends its changes this way.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// One operation. Paths are JSON Pointers (RFC 6901).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum PatchOp {
    Add { path: String, value: Value },
    Remove { path: String },
    Replace { path: String, value: Value },
    Move { from: String, path: String },
    Copy { from: String, path: String },
    Test { path: String, value: Value },
}

/// Why a patch could not be applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatchError {
    /// The path is not a JSON Pointer.
    Pointer(String),
    /// Nothing is at this path, or nothing can be put there.
    Missing(String),
    /// The value to test differs.
    Test(String),
    /// A value cannot be moved inside itself.
    Move(String),
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatchError::Pointer(path) => write!(f, "not a JSON pointer: {path:?}"),
            PatchError::Missing(path) => write!(f, "nothing at {path:?}"),
            PatchError::Test(path) => write!(f, "the value at {path:?} differs"),
            PatchError::Move(path) => write!(f, "{path:?} cannot be moved inside itself"),
        }
    }
}

impl std::error::Error for PatchError {}

/// Applies the operations in order. When one fails, `document` is left as it was.
pub fn apply(document: &mut Value, ops: &[PatchOp]) -> Result<(), PatchError> {
    let mut next = document.clone();
    for op in ops {
        apply_one(&mut next, op)?;
    }
    *document = next;
    Ok(())
}

fn apply_one(document: &mut Value, op: &PatchOp) -> Result<(), PatchError> {
    match op {
        PatchOp::Add { path, value } => add(document, path, value.clone()),
        PatchOp::Remove { path } => remove(document, path).map(drop),
        PatchOp::Replace { path, value } => {
            *existing(document, path)? = value.clone();
            Ok(())
        }
        PatchOp::Move { from, path } => {
            if path.strip_prefix(from.as_str()).is_some_and(|rest| rest.starts_with('/')) {
                return Err(PatchError::Move(from.clone()));
            }
            if from == path {
                return existing(document, from).map(drop);
            }
            let value = remove(document, from)?;
            add(document, path, value)
        }
        PatchOp::Copy { from, path } => {
            let value = existing(document, from)?.clone();
            add(document, path, value)
        }
        PatchOp::Test { path, value } => {
            if same(existing(document, path)?, value) {
                Ok(())
            } else {
                Err(PatchError::Test(path.clone()))
            }
        }
    }
}

/// Equality as RFC 6902 defines it: numbers compare by their value.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y || x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(key, x)| y.get(key).is_some_and(|y| same(x, y)))
        }
        _ => a == b,
    }
}

fn tokens(path: &str) -> Result<Vec<String>, PatchError> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    let bad = || PatchError::Pointer(path.to_string());
    let rest = path.strip_prefix('/').ok_or_else(bad)?;
    rest.split('/')
        .map(|token| {
            let mut out = String::with_capacity(token.len());
            let mut chars = token.chars();
            while let Some(c) = chars.next() {
                if c != '~' {
                    out.push(c);
                    continue;
                }
                match chars.next() {
                    Some('0') => out.push('~'),
                    Some('1') => out.push('/'),
                    _ => return Err(bad()),
                }
            }
            Ok(out)
        })
        .collect()
}

fn index(token: &str) -> Option<usize> {
    let plain = token == "0" || (!token.starts_with('0') && token.bytes().all(|b| b.is_ascii_digit()));
    if plain { token.parse().ok() } else { None }
}

fn child<'a>(value: &'a mut Value, token: &str) -> Option<&'a mut Value> {
    match value {
        Value::Object(map) => map.get_mut(token),
        Value::Array(list) => index(token).and_then(|i| list.get_mut(i)),
        _ => None,
    }
}

fn walk<'a>(document: &'a mut Value, tokens: &[String], path: &str) -> Result<&'a mut Value, PatchError> {
    tokens.iter().try_fold(document, |value, token| {
        child(value, token).ok_or_else(|| PatchError::Missing(path.to_string()))
    })
}

fn existing<'a>(document: &'a mut Value, path: &str) -> Result<&'a mut Value, PatchError> {
    walk(document, &tokens(path)?, path)
}

fn add(document: &mut Value, path: &str, value: Value) -> Result<(), PatchError> {
    let tokens = tokens(path)?;
    let Some((last, parents)) = tokens.split_last() else {
        *document = value;
        return Ok(());
    };
    let missing = || PatchError::Missing(path.to_string());
    match walk(document, parents, path)? {
        Value::Object(map) => {
            map.insert(last.clone(), value);
        }
        Value::Array(list) => {
            let at = if last == "-" { list.len() } else { index(last).ok_or_else(missing)? };
            if at > list.len() {
                return Err(missing());
            }
            list.insert(at, value);
        }
        _ => return Err(missing()),
    }
    Ok(())
}

fn remove(document: &mut Value, path: &str) -> Result<Value, PatchError> {
    let tokens = tokens(path)?;
    let missing = || PatchError::Missing(path.to_string());
    let (last, parents) = tokens.split_last().ok_or_else(missing)?;
    match walk(document, parents, path)? {
        Value::Object(map) => map.remove(last).ok_or_else(missing),
        Value::Array(list) => {
            let at = index(last).filter(|i| *i < list.len()).ok_or_else(missing)?;
            Ok(list.remove(at))
        }
        _ => Err(missing()),
    }
}

/// The operations that turn `old` into `new`: objects are compared key by key, arrays of the same
/// length index by index, and anything else is replaced.
pub fn diff(old: &Value, new: &Value) -> Vec<PatchOp> {
    let mut ops = Vec::new();
    compare(old, new, &mut String::new(), &mut ops);
    ops
}

fn compare(old: &Value, new: &Value, path: &mut String, ops: &mut Vec<PatchOp>) {
    if old == new {
        return;
    }
    match (old, new) {
        (Value::Object(a), Value::Object(b)) => compare_objects(a, b, path, ops),
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                below(path, &i.to_string(), |path| compare(a, b, path, ops));
            }
        }
        _ => ops.push(PatchOp::Replace { path: path.clone(), value: new.clone() }),
    }
}

fn compare_objects(
    old: &Map<String, Value>,
    new: &Map<String, Value>,
    path: &mut String,
    ops: &mut Vec<PatchOp>,
) {
    for key in old.keys().filter(|key| !new.contains_key(*key)) {
        below(path, key, |path| ops.push(PatchOp::Remove { path: path.clone() }));
    }
    for (key, value) in new {
        below(path, key, |path| match old.get(key) {
            Some(before) => compare(before, value, path, ops),
            None => ops.push(PatchOp::Add { path: path.clone(), value: value.clone() }),
        });
    }
}

fn below(path: &mut String, token: &str, then: impl FnOnce(&mut String)) {
    let length = path.len();
    path.push('/');
    path.push_str(&token.replace('~', "~0").replace('/', "~1"));
    then(path);
    path.truncate(length);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(mut document: Value, patch: Value) -> Result<Value, PatchError> {
        let ops: Vec<PatchOp> = serde_json::from_value(patch).unwrap();
        apply(&mut document, &ops).map(|()| document)
    }

    #[test]
    fn examples_of_rfc_6902() {
        let cases = [
            (
                json!({"foo": "bar"}),
                json!([{"op": "add", "path": "/baz", "value": "qux"}]),
                json!({"baz": "qux", "foo": "bar"}),
            ),
            (
                json!({"foo": ["bar", "baz"]}),
                json!([{"op": "add", "path": "/foo/1", "value": "qux"}]),
                json!({"foo": ["bar", "qux", "baz"]}),
            ),
            (
                json!({"baz": "qux", "foo": "bar"}),
                json!([{"op": "remove", "path": "/baz"}]),
                json!({"foo": "bar"}),
            ),
            (
                json!({"foo": ["bar", "qux", "baz"]}),
                json!([{"op": "remove", "path": "/foo/1"}]),
                json!({"foo": ["bar", "baz"]}),
            ),
            (
                json!({"baz": "qux", "foo": "bar"}),
                json!([{"op": "replace", "path": "/baz", "value": "boo"}]),
                json!({"baz": "boo", "foo": "bar"}),
            ),
            (
                json!({"foo": {"bar": "baz", "waldo": "fred"}, "qux": {"corge": "grault"}}),
                json!([{"op": "move", "from": "/foo/waldo", "path": "/qux/thud"}]),
                json!({"foo": {"bar": "baz"}, "qux": {"corge": "grault", "thud": "fred"}}),
            ),
            (
                json!({"foo": ["all", "grass", "cows", "eat"]}),
                json!([{"op": "move", "from": "/foo/1", "path": "/foo/3"}]),
                json!({"foo": ["all", "cows", "eat", "grass"]}),
            ),
            (
                json!({"foo": "bar"}),
                json!([{"op": "add", "path": "/child", "value": {"grandchild": {}}}]),
                json!({"foo": "bar", "child": {"grandchild": {}}}),
            ),
            (
                json!({"foo": ["bar"]}),
                json!([{"op": "add", "path": "/foo/-", "value": ["abc", "def"]}]),
                json!({"foo": ["bar", ["abc", "def"]]}),
            ),
            (
                json!({"/": 9, "~1": 10}),
                json!([{"op": "test", "path": "/~01", "value": 10}]),
                json!({"/": 9, "~1": 10}),
            ),
            (
                json!({"a": [1]}),
                json!([{"op": "copy", "from": "/a", "path": "/b"}]),
                json!({"a": [1], "b": [1]}),
            ),
            (json!({"a": 1}), json!([{"op": "replace", "path": "", "value": [2]}]), json!([2])),
        ];
        for (document, patch, expected) in cases {
            assert_eq!(run(document, patch.clone()).unwrap(), expected, "{patch}");
        }
    }

    #[test]
    fn a_failed_patch_leaves_the_document_alone() {
        let before = json!({"a": {"b": 1}, "list": [1, 2]});
        for failing in [
            json!({"op": "test", "path": "/a/b", "value": 2}),
            json!({"op": "add", "path": "/nothing/here", "value": 1}),
            json!({"op": "add", "path": "/list/3", "value": 1}),
            json!({"op": "remove", "path": "/list/01"}),
            json!({"op": "replace", "path": "/a/c", "value": 1}),
            json!({"op": "move", "from": "/a", "path": "/a/b/c"}),
            json!({"op": "remove", "path": "a"}),
            json!({"op": "remove", "path": "/a/~2"}),
        ] {
            let ops: Vec<PatchOp> =
                serde_json::from_value(json!([{"op": "replace", "path": "/a/b", "value": 5}, failing]))
                    .unwrap();
            let mut document = before.clone();
            assert!(apply(&mut document, &ops).is_err(), "{ops:?}");
            assert_eq!(document, before);
        }
    }

    #[test]
    fn a_value_is_required_where_the_operation_has_one() {
        assert!(serde_json::from_value::<PatchOp>(json!({"op": "add", "path": "/a"})).is_err());
    }

    #[test]
    fn a_difference_applies_back() {
        let documents = [
            json!(null),
            json!({}),
            json!({"a": 1, "b/c": {"~d": [1, 2, 3]}}),
            json!({"a": 2, "b/c": {"~d": [1, 5, 3]}, "e": null}),
            json!({"b/c": {"~d": [1]}}),
            json!([1, {"a": []}]),
        ];
        for old in &documents {
            for new in &documents {
                let mut document = old.clone();
                apply(&mut document, &diff(old, new)).unwrap();
                assert_eq!(&document, new, "{old} to {new}");
            }
        }
    }

    #[test]
    fn a_difference_is_fine_grained() {
        let old = json!({"a": {"b": [1, 2], "c": 1}});
        let new = json!({"a": {"b": [1, 3], "c": 1}});
        assert_eq!(diff(&old, &new), [PatchOp::Replace { path: "/a/b/1".into(), value: json!(3) }]);
    }
}
