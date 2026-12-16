use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Void,
    Int(i32),
    Bool(bool),
    Double(f64),
    String(String),
    Int64(i64),
    Array(Vec<Value>),
    Binary(Vec<u8>),
    Undefined,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecodeError(pub String);

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DecodeError {}

pub type Result<T> = std::result::Result<T, DecodeError>;

const MAX_ARRAY_DEPTH: usize = 32;

fn fail<T>(msg: impl Into<String>) -> Result<T> {
    Err(DecodeError(msg.into()))
}

pub struct Reader<'a> {
    pub bytes: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    pub fn byte(&mut self) -> Result<u8> {
        let Some(&b) = self.bytes.get(self.pos) else { return fail("unexpected end of message") };
        self.pos += 1;
        Ok(b)
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.remaining() < n {
            return fail(format!("{n} bytes expected, {} left", self.remaining()));
        }
        let t = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(t)
    }

    /// JUCE `readCompressedInt`: a length byte (sign in bit 7) followed by little-endian bytes.
    pub fn compressed_int(&mut self) -> Result<i32> {
        let head = self.byte()?;
        let n = (head & 0x7f) as usize;
        if n > 4 {
            return fail(format!("compressed integer of {n} bytes"));
        }
        let mut v: u32 = 0;
        for (i, b) in self.take(n)?.iter().enumerate() {
            v |= (*b as u32) << (8 * i);
        }
        Ok(if head & 0x80 != 0 { (v as i32).wrapping_neg() } else { v as i32 })
    }

    pub fn index(&mut self) -> Result<usize> {
        let v = self.compressed_int()?;
        if v < 0 {
            return fail(format!("negative index {v}"));
        }
        Ok(v as usize)
    }

    pub fn string(&mut self) -> Result<String> {
        let rest = self.bytes.get(self.pos..).unwrap_or_default();
        let Some(end) = rest.iter().position(|b| *b == 0) else {
            return fail("unterminated string");
        };
        let s = String::from_utf8_lossy(&self.bytes[self.pos..self.pos + end]).into_owned();
        self.pos += end + 1;
        Ok(s)
    }

    /// JUCE `var::readFromStream`: a compressed size, then a type marker and its payload.
    pub fn value(&mut self) -> Result<Value> {
        self.value_at(0)
    }

    fn value_at(&mut self, depth: usize) -> Result<Value> {
        if depth > MAX_ARRAY_DEPTH {
            return fail("arrays nested too deeply");
        }
        let n = self.compressed_int()?;
        if n <= 0 {
            return Ok(Value::Void);
        }
        let n = n as usize;
        let start = self.pos;
        let marker = self.byte()?;
        let payload = n - 1;
        let v = match marker {
            1 => Value::Int(i32::from_le_bytes(self.take(4)?.try_into().unwrap_or_default())),
            2 => Value::Bool(true),
            3 => Value::Bool(false),
            4 => Value::Double(f64::from_le_bytes(self.take(8)?.try_into().unwrap_or_default())),
            5 => {
                let t = self.take(payload)?;
                let end = t.iter().position(|b| *b == 0).unwrap_or(t.len());
                Value::String(String::from_utf8_lossy(&t[..end]).into_owned())
            }
            6 => Value::Int64(i64::from_le_bytes(self.take(8)?.try_into().unwrap_or_default())),
            7 => {
                let count = self.index()?;
                let mut items = Vec::with_capacity(count.min(4096));
                for _ in 0..count {
                    items.push(self.value_at(depth + 1)?);
                }
                Value::Array(items)
            }
            8 => Value::Binary(self.take(payload)?.to_vec()),
            9 => Value::Undefined,
            other => {
                self.take(payload)?;
                return fail(format!("unknown value type {other}"));
            }
        };
        if self.pos != start + n {
            return fail(format!("value of type {marker} declares {n} bytes but uses {}", self.pos - start));
        }
        Ok(v)
    }
}

pub fn write_compressed_int(out: &mut Vec<u8>, v: i32) {
    let mut un = v.unsigned_abs();
    let mut bytes = Vec::with_capacity(4);
    while un > 0 {
        bytes.push(un as u8);
        un >>= 8;
    }
    out.push(bytes.len() as u8 | if v < 0 { 0x80 } else { 0 });
    out.extend_from_slice(&bytes);
}

pub fn write_string(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(s.as_bytes());
    out.push(0);
}

impl Value {
    pub fn write(&self, out: &mut Vec<u8>) {
        let mut body = Vec::new();
        match self {
            Value::Void => {
                out.push(0);
                return;
            }
            Value::Int(i) => {
                body.push(1);
                body.extend_from_slice(&i.to_le_bytes());
            }
            Value::Bool(b) => body.push(if *b { 2 } else { 3 }),
            Value::Double(d) => {
                body.push(4);
                body.extend_from_slice(&d.to_le_bytes());
            }
            Value::String(s) => {
                body.push(5);
                write_string(&mut body, s);
            }
            Value::Int64(i) => {
                body.push(6);
                body.extend_from_slice(&i.to_le_bytes());
            }
            Value::Array(items) => {
                body.push(7);
                write_compressed_int(&mut body, items.len() as i32);
                for item in items {
                    item.write(&mut body);
                }
            }
            Value::Binary(b) => {
                body.push(8);
                body.extend_from_slice(b);
            }
            Value::Undefined => body.push(9),
        }
        write_compressed_int(out, body.len() as i32);
        out.extend_from_slice(&body);
    }

    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Value::Void | Value::Undefined => serde_json::Value::Null,
            Value::Int(i) => json!(i),
            Value::Bool(b) => json!(b),
            Value::Double(d) => json!(d),
            Value::String(s) => json!(s),
            Value::Int64(i) => json!(i),
            Value::Array(items) => serde_json::Value::Array(items.iter().map(Value::to_json).collect()),
            Value::Binary(b) => json!({ "binary": b.iter().map(|x| format!("{x:02x}")).collect::<String>() }),
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i as i64),
            Value::Int64(i) => Some(*i),
            Value::Double(d) => Some(*d as i64),
            Value::Bool(b) => Some(*b as i64),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Double(d) => Some(*d),
            other => other.as_i64().map(|i| i as f64),
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            other => other.as_i64().map(|i| i != 0),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(v: Value) {
        let mut b = Vec::new();
        v.write(&mut b);
        let mut r = Reader::new(&b);
        assert_eq!(r.value().unwrap(), v);
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn compressed_ints() {
        for v in [0, 1, 24, 255, 256, 666, 702, 65535, 1 << 24, i32::MAX, -1, -666] {
            let mut b = Vec::new();
            write_compressed_int(&mut b, v);
            assert_eq!(Reader::new(&b).compressed_int().unwrap(), v);
        }
        let mut b = Vec::new();
        write_compressed_int(&mut b, 666);
        assert_eq!(b, [0x02, 0x9a, 0x02]);
    }

    #[test]
    fn values() {
        round_trip(Value::Int(127));
        round_trip(Value::Bool(true));
        round_trip(Value::Bool(false));
        round_trip(Value::Double(-12.0));
        round_trip(Value::String("Sound 17".into()));
        round_trip(Value::String(String::new()));
        round_trip(Value::Array(vec![Value::Int(1), Value::String("a".into())]));
        round_trip(Value::Void);
    }

    #[test]
    fn captured_values() {
        assert_eq!(Reader::new(&[0x01, 0x05, 0x01, 0x7f, 0, 0, 0]).value().unwrap(), Value::Int(127));
        assert_eq!(
            Reader::new(&[0x01, 0x09, 0x04, 0, 0, 0, 0, 0, 0, 0x28, 0xc0]).value().unwrap(),
            Value::Double(-12.0)
        );
        assert_eq!(
            Reader::new(b"\x01\x0a\x05Sound 17\x00").value().unwrap(),
            Value::String("Sound 17".into())
        );
        assert_eq!(Reader::new(&[0x01, 0x01, 0x03]).value().unwrap(), Value::Bool(false));
    }
}
