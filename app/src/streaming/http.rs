//! The few pieces of HTTP the radio protocols need: a status line, the end of a header block,
//! percent-encoding and Basic authentication. Nothing here sees a log: callers pass secrets in and
//! get bytes out.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// Largest answer read from a server before it is called garbled.
pub const MAX_ANSWER: usize = 8 * 1024;

/// The first line of an answer, `HTTP/1.1 401 Unauthorized` or `ICY 200 OK`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLine {
    pub code: u16,
}

/// Reads the status line at the start of `bytes`; `None` when it is not complete or not a status.
pub fn status_line(bytes: &[u8]) -> Option<StatusLine> {
    let end = bytes.iter().position(|b| *b == b'\n')?;
    let line = std::str::from_utf8(&bytes[..end]).ok()?;
    let mut words = line.split_whitespace();
    let version = words.next()?;
    if !(version.starts_with("HTTP/") || version.eq_ignore_ascii_case("ICY")) {
        return None;
    }
    Some(StatusLine { code: words.next()?.parse().ok()? })
}

/// Index of the first byte after the blank line that ends the headers.
pub fn headers_end(bytes: &[u8]) -> Option<usize> {
    bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
        .or_else(|| bytes.windows(2).position(|w| w == b"\n\n").map(|i| i + 2))
}

/// The part of `bytes` after the headers, as lossy text.
pub fn body_text(bytes: &[u8]) -> String {
    headers_end(bytes).map_or_else(String::new, |i| String::from_utf8_lossy(&bytes[i..]).into_owned())
}

/// Percent-encodes everything but the unreserved characters.
pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The value of an `Authorization` header for Basic authentication.
pub fn basic(user: &str, password: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{user}:{password}")))
}

/// A header value on one line: a line break in it would let a field start another header.
pub fn one_line(value: &str) -> String {
    value.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string()
}

/// A mount point with its leading slash.
pub fn mount_path(mount: &str) -> String {
    let m = one_line(mount).replace(' ', "");
    if m.starts_with('/') { m } else { format!("/{m}") }
}

/// The `Host` header value.
pub fn host_header(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{}]:{port}", host.trim_matches(['[', ']']))
    } else {
        format!("{host}:{port}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_lines_of_both_families() {
        assert_eq!(status_line(b"HTTP/1.1 401 Unauthorized\r\n"), Some(StatusLine { code: 401 }));
        assert_eq!(status_line(b"HTTP/1.0 200 OK\r\n\r\n"), Some(StatusLine { code: 200 }));
        assert_eq!(status_line(b"ICY 200 OK\r\nicy-notice1: x\r\n\r\n"), Some(StatusLine { code: 200 }));
        assert_eq!(status_line(b"HTTP/1.1 100 Continue"), None);
        assert_eq!(status_line(b"OK2\r\n"), None);
        assert_eq!(status_line(b"invalid password\r\n"), None);
    }

    #[test]
    fn the_end_of_the_headers_and_the_body() {
        let answer = b"HTTP/1.0 403 Forbidden\r\nContent-Type: text/plain\r\n\r\nMountpoint in use";
        assert_eq!(headers_end(answer), Some(answer.len() - 17));
        assert_eq!(body_text(answer), "Mountpoint in use");
        assert_eq!(headers_end(b"HTTP/1.1 100 Continue\r\n"), None);
    }

    #[test]
    fn percent_encoding_keeps_only_unreserved_characters() {
        assert_eq!(url_encode("Radio Été & co/1"), "Radio%20%C3%89t%C3%A9%20%26%20co%2F1");
        assert_eq!(url_encode("a-b_c.d~e"), "a-b_c.d~e");
    }

    #[test]
    fn basic_authentication() {
        assert_eq!(basic("source", "hackme"), "Basic c291cmNlOmhhY2ttZQ==");
    }

    #[test]
    fn a_header_value_stays_on_one_line() {
        assert_eq!(one_line("Name\r\nX-Evil: 1"), "NameX-Evil: 1");
        assert_eq!(mount_path("live"), "/live");
        assert_eq!(mount_path(" /live stream\n"), "/livestream");
        assert_eq!(host_header("::1", 8000), "[::1]:8000");
        assert_eq!(host_header("radio.example", 8000), "radio.example:8000");
    }
}
