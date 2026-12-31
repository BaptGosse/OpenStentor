//! The source protocol of SHOUTcast, shared by its two versions.
//!
//! The source connects to the port after the listeners' one and sends the password on a line. The
//! server answers `OK2` (or `OK`), or `invalid password`. The source then sends its description as
//! `icy-` header lines ended by a blank line, and the audio follows.

use super::http::{self, MAX_ANSWER};
use super::{Codec, Destination, Exchange, Failure, Kind, Progress};

/// The header lines that follow the acceptance of the password.
pub fn headers(kind: Kind, destination: &Destination) -> Vec<u8> {
    let mut text = format!("content-type:{}\r\n", super::content_type(kind, destination.codec));
    let mut field = |name: &str, value: &str| {
        let value = http::one_line(value);
        if !value.is_empty() {
            text.push_str(&format!("{name}:{value}\r\n"));
        }
    };
    field("icy-name", &destination.stream_name);
    field("icy-genre", &destination.genre);
    field("icy-url", &destination.url);
    text.push_str(&format!("icy-pub:{}\r\n", u8::from(destination.public)));
    text.push_str(&format!("icy-br:{}\r\n", destination.bitrate));
    text.push_str("\r\n");
    text.into_bytes()
}

/// What the first line of the answer means.
pub fn judge(answer: &[u8], headers: &[u8]) -> Progress {
    match decide(answer, headers) {
        Progress::Need if answer.len() > MAX_ANSWER => Progress::Failed(Failure::Garbled),
        progress => progress,
    }
}

fn decide(answer: &[u8], headers: &[u8]) -> Progress {
    let Some(end) = answer.iter().position(|b| *b == b'\n') else {
        return if answer.len() > MAX_ANSWER { Progress::Failed(Failure::Garbled) } else { Progress::Need };
    };
    let line = String::from_utf8_lossy(&answer[..end]).trim().to_ascii_lowercase();
    if line == "ok" || line == "ok2" {
        Progress::Live(headers.to_vec())
    } else if line.contains("invalid password") || line.contains("bad password") {
        Progress::Failed(Failure::WrongPassword)
    } else if line.contains("stream") && line.contains("in use") {
        Progress::Failed(Failure::MountInUse)
    } else {
        Progress::Failed(Failure::Garbled)
    }
}

/// The opening of a SHOUTcast source: `line` is what is sent first, the password and, for the
/// second version, the stream.
pub struct Opening {
    line: Vec<u8>,
    headers: Vec<u8>,
    answer: Vec<u8>,
}

impl Opening {
    pub fn new(kind: Kind, destination: &Destination, line: String) -> Opening {
        let mut line = line.into_bytes();
        line.extend_from_slice(b"\r\n");
        Opening { line, headers: headers(kind, destination), answer: Vec::new() }
    }
}

impl Exchange for Opening {
    fn opening(&self) -> Vec<u8> {
        self.line.clone()
    }

    fn feed(&mut self, bytes: &[u8]) -> Progress {
        self.answer.extend_from_slice(bytes);
        judge(&self.answer, &self.headers)
    }

    fn ended(&self) -> Failure {
        match judge(&self.answer, &self.headers) {
            Progress::Failed(f) => f,
            _ => Failure::Closed,
        }
    }
}

/// SHOUTcast takes MP3 and AAC, not Ogg.
pub fn supports(codec: Codec) -> bool {
    codec != Codec::Opus
}

/// The request of the call that sets the title.
pub fn title_request(host: &str, port: u16, query: &str) -> Vec<u8> {
    format!(
        "GET /admin.cgi?{query} HTTP/1.0\r\nHost: {}\r\nUser-Agent: Mozilla/5.0 ({})\r\n\r\n",
        http::host_header(host, port),
        super::user_agent(),
    )
    .into_bytes()
}
