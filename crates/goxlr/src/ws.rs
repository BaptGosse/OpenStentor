//! The part of the WebSocket (RFC 6455) both ends need: the key of the handshake, text messages
//! also in fragments, ping, pong and close.

use std::io::{self, BufRead, Read};
use std::net::TcpStream;
use std::time::Instant;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_HEAD: usize = 8192;
/// Largest message accepted, in bytes.
pub const MAX_MESSAGE: usize = 16 * 1024 * 1024;

pub const CONTINUATION: u8 = 0x0;
pub const TEXT: u8 = 0x1;
pub const CLOSE: u8 = 0x8;
pub const PING: u8 = 0x9;
pub const PONG: u8 = 0xA;

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend(((data.len() as u64) * 8).to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let next = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = next;
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn accept_key(key: &str) -> String {
    STANDARD.encode(sha1(format!("{key}{GUID}").as_bytes()))
}

/// Bytes nobody can guess, as the key of the handshake and the masks ask.
pub fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(bytes)
}

pub fn new_key() -> io::Result<String> {
    Ok(STANDARD.encode(random::<16>()?))
}

/// The value of a header in the head of a request or an answer.
pub fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.split("\r\n")
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .find(|(n, _)| n.trim().eq_ignore_ascii_case(name))
        .map(|(_, value)| value.trim())
}

/// Reads a head up to its empty line, all of it before `until`.
pub fn read_head(reader: &mut io::BufReader<TcpStream>, until: Instant) -> io::Result<String> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        reader.get_ref().set_read_timeout(Some(left))?;
        let available = reader.fill_buf()?;
        let Some(&byte) = available.first() else { return Err(io::ErrorKind::UnexpectedEof.into()) };
        reader.consume(1);
        head.push(byte);
        if head.len() > MAX_HEAD {
            return Err(invalid("head too large"));
        }
    }
    String::from_utf8(head).map_err(|_| invalid("head is not text"))
}

fn invalid(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_string())
}

struct Frame {
    fin: bool,
    opcode: u8,
    payload: Vec<u8>,
}

fn read_frame(reader: &mut impl Read, masked: bool) -> io::Result<Frame> {
    let mut head = [0u8; 2];
    reader.read_exact(&mut head)?;
    let fin = head[0] & 0x80 != 0;
    if head[0] & 0x70 != 0 {
        return Err(invalid("reserved bits are set"));
    }
    let opcode = head[0] & 0x0F;
    if (head[1] & 0x80 != 0) != masked {
        return Err(invalid("wrong masking"));
    }
    let length = match head[1] & 0x7F {
        126 => {
            let mut b = [0u8; 2];
            reader.read_exact(&mut b)?;
            u64::from(u16::from_be_bytes(b))
        }
        127 => {
            let mut b = [0u8; 8];
            reader.read_exact(&mut b)?;
            u64::from_be_bytes(b)
        }
        n => u64::from(n),
    };
    if opcode >= CLOSE && (!fin || length > 125) {
        return Err(invalid("bad control frame"));
    }
    if length > MAX_MESSAGE as u64 {
        return Err(invalid("message too large"));
    }
    let mut mask = [0u8; 4];
    if masked {
        reader.read_exact(&mut mask)?;
    }
    let mut payload = vec![0u8; length as usize];
    reader.read_exact(&mut payload)?;
    if masked {
        apply_mask(&mut payload, mask);
    }
    Ok(Frame { fin, opcode, payload })
}

fn apply_mask(payload: &mut [u8], mask: [u8; 4]) {
    for (i, byte) in payload.iter_mut().enumerate() {
        *byte ^= mask[i % 4];
    }
}

/// A whole frame; a client gives a mask, a server none.
pub fn encode_frame(fin: bool, opcode: u8, payload: &[u8], mask: Option<[u8; 4]>) -> Vec<u8> {
    let mut out = vec![if fin { 0x80 } else { 0 } | opcode];
    let masked = if mask.is_some() { 0x80 } else { 0 };
    match payload.len() {
        n if n < 126 => out.push(masked | n as u8),
        n if n <= usize::from(u16::MAX) => {
            out.push(masked | 126);
            out.extend((n as u16).to_be_bytes());
        }
        n => {
            out.push(masked | 127);
            out.extend((n as u64).to_be_bytes());
        }
    }
    if let Some(mask) = mask {
        out.extend(mask);
    }
    let start = out.len();
    out.extend_from_slice(payload);
    if let Some(mask) = mask {
        apply_mask(&mut out[start..], mask);
    }
    out
}

pub enum Message {
    Text(String),
    Ping(Vec<u8>),
    Close,
}

/// Puts fragments back together.
#[derive(Default)]
pub struct Messages {
    partial: Option<Vec<u8>>,
}

impl Messages {
    pub fn next(&mut self, reader: &mut impl Read, masked: bool) -> io::Result<Message> {
        loop {
            let frame = read_frame(reader, masked)?;
            match frame.opcode {
                PING => return Ok(Message::Ping(frame.payload)),
                PONG => continue,
                CLOSE => return Ok(Message::Close),
                TEXT if self.partial.is_none() => self.partial = Some(frame.payload),
                CONTINUATION => {
                    let partial = self.partial.as_mut().ok_or_else(|| invalid("nothing to continue"))?;
                    if partial.len() + frame.payload.len() > MAX_MESSAGE {
                        return Err(invalid("message too large"));
                    }
                    partial.extend(frame.payload);
                }
                _ => return Err(invalid("unexpected frame")),
            }
            if frame.fin {
                let whole = self.partial.take().unwrap_or_default();
                return String::from_utf8(whole).map(Message::Text).map_err(|_| invalid("not text"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_key_of_rfc_6455() {
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    #[test]
    fn fragments_with_a_ping_between_them() {
        let long = "x".repeat(70_000);
        let mut wire = encode_frame(false, TEXT, b"he", None);
        wire.extend(encode_frame(true, PING, b"?", None));
        wire.extend(encode_frame(true, CONTINUATION, b"llo", None));
        wire.extend(encode_frame(true, TEXT, long.as_bytes(), None));
        let (mut reader, mut messages) = (wire.as_slice(), Messages::default());
        assert!(matches!(messages.next(&mut reader, false), Ok(Message::Ping(p)) if p == b"?"));
        assert!(matches!(messages.next(&mut reader, false), Ok(Message::Text(t)) if t == "hello"));
        assert!(matches!(messages.next(&mut reader, false), Ok(Message::Text(t)) if t == long));
        assert!(messages.next(&mut reader, false).is_err());
    }

    #[test]
    fn a_masked_frame_reads_back() {
        let wire = encode_frame(true, TEXT, b"hello", Some([1, 2, 3, 4]));
        assert!(!wire.windows(5).any(|w| w == b"hello"));
        let message = Messages::default().next(&mut wire.as_slice(), true);
        assert!(matches!(message, Ok(Message::Text(t)) if t == "hello"));
        assert!(Messages::default().next(&mut wire.as_slice(), false).is_err());
    }
}
