//! HID framing. Each message is prefixed with its little-endian `u32` length and split
//! into 255-byte chunks, each sent as a 256-byte report (report id 3 out, 4 in).
//! A new message always starts at a report boundary; the last report is zero-padded.
//!
//! The framing follows [Yeradon/rodecaster-protocol](https://github.com/Yeradon/rodecaster-protocol),
//! MIT licence, Copyright (c) 2026 Yeradon. The text of that licence is in
//! `packaging/licences/rodecaster-protocol.txt`.

pub const REPORT_ID_OUT: u8 = 0x03;
pub const REPORT_ID_IN: u8 = 0x04;
pub const REPORT_SIZE: usize = 256;
pub const REPORT_PAYLOAD: usize = REPORT_SIZE - 1;

/// Session-open body. The console stays silent until it receives it, then sends a full sync.
pub const SESSION_OPEN: [u8; 4] = [0xAD, 0x10, 0xA7, 0xB0];

const MAX_MESSAGE: usize = 4 * 1024 * 1024;

pub fn to_reports(message: &[u8]) -> Vec<u8> {
    let mut framed = (message.len() as u32).to_le_bytes().to_vec();
    framed.extend_from_slice(message);
    let n = framed.len().div_ceil(REPORT_PAYLOAD).max(1);
    let mut out = vec![0u8; n * REPORT_SIZE];
    for (i, chunk) in framed.chunks(REPORT_PAYLOAD).enumerate() {
        out[i * REPORT_SIZE] = REPORT_ID_OUT;
        out[i * REPORT_SIZE + 1..i * REPORT_SIZE + 1 + chunk.len()].copy_from_slice(chunk);
    }
    out
}

/// The 64-byte "name" request on report id 1; the console answers on report id 2 with `A` + its name.
pub fn name_request() -> Vec<u8> {
    let mut r = vec![0u8; 64];
    r[0] = 0x01;
    r[1] = b'N';
    r
}

/// Parses the answer to [`name_request`].
pub fn name_reply(report: &[u8]) -> Option<String> {
    if report.first() != Some(&0x02) || report.get(1) != Some(&b'A') {
        return None;
    }
    let body = &report[2..];
    let end = body.iter().position(|b| *b == 0).unwrap_or(body.len());
    Some(String::from_utf8_lossy(&body[..end]).into_owned())
}

#[derive(Default)]
pub struct Reassembler {
    buffer: Vec<u8>,
    expected: Option<usize>,
    pub skipped: usize,
}

impl Reassembler {
    /// Feeds one input report; returns a complete message when its last report arrives.
    pub fn push(&mut self, report: &[u8]) -> Option<Vec<u8>> {
        if report.first() != Some(&REPORT_ID_IN) || report.len() < 5 {
            return None;
        }
        let payload = &report[1..];
        match self.expected {
            None => {
                let len = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]) as usize;
                if len == 0 || len > MAX_MESSAGE {
                    self.skipped += 1;
                    return None;
                }
                self.buffer.clear();
                self.buffer.extend_from_slice(&payload[4..]);
                self.expected = Some(len);
            }
            Some(_) => self.buffer.extend_from_slice(payload),
        }
        let expected = self.expected?;
        if self.buffer.len() >= expected {
            self.expected = None;
            let mut message = std::mem::take(&mut self.buffer);
            message.truncate(expected);
            return Some(message);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_open_matches_official_app() {
        let r = to_reports(&SESSION_OPEN);
        assert_eq!(r.len(), REPORT_SIZE);
        assert_eq!(&r[..9], &[0x03, 0x04, 0x00, 0x00, 0x00, 0xad, 0x10, 0xa7, 0xb0]);
    }

    #[test]
    fn reassembly() {
        let message: Vec<u8> = (0..700u32).map(|i| (i % 251) as u8).collect();
        let mut wire = to_reports(&message);
        for i in (0..wire.len()).step_by(REPORT_SIZE) {
            wire[i] = REPORT_ID_IN;
        }
        let mut r = Reassembler::default();
        let got = wire.chunks(REPORT_SIZE).find_map(|rep| r.push(rep));
        assert_eq!(got.unwrap(), message);
    }

    #[test]
    fn name() {
        let mut rep = vec![0x02, b'A'];
        rep.extend_from_slice("RØDECaster Pro II".as_bytes());
        rep.resize(64, 0);
        assert_eq!(name_reply(&rep).as_deref(), Some("RØDECaster Pro II"));
    }
}
