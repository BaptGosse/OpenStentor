//! Understanding an address the person pastes, and telling the servers apart.
//!
//! `icecast://source:secret@radio.example:8000/live`, `http://radio.example:8000/live`,
//! `shoutcast://radio.example:8000` and the address of an AzuraCast station or panel all fill the
//! kind of server and its fields. A SHOUTcast address does not say which version the server is:
//! [`detect`] asks the server, and [`classify`] reads its answer.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use super::Kind;
use super::http;
use super::session;

/// What an address says. A field it does not say is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub kind: Option<Kind>,
    pub host: String,
    pub port: Option<u16>,
    pub mount: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}

/// What a pasted address is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Address {
    Server(Found),
    /// An AzuraCast panel or station: the address of the panel, without a path.
    AzuraCast(String),
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| char::from(b).to_digit(16);
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parses what the person pasted; `None` when it is not an address.
pub fn parse(text: &str) -> Option<Address> {
    let text = text.trim();
    if text.is_empty() || text.contains(char::is_whitespace) {
        return None;
    }
    let (scheme, rest) = match text.split_once("://") {
        Some((s, r)) => (s.to_ascii_lowercase(), r),
        None => ("http".to_string(), text),
    };
    let (authority, path) = match rest.find(['/', '?', '#']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let path = path.split(['?', '#']).next().unwrap_or("");
    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((u, h)) => (Some(u), h),
        None => (None, authority),
    };
    let (host, port) = if let Some(inner) = hostport.strip_prefix('[') {
        let (h, after) = inner.split_once(']')?;
        (h.to_string(), after.strip_prefix(':').and_then(|p| p.parse::<u16>().ok()))
    } else {
        match hostport.rsplit_once(':') {
            Some((h, p)) => (h.to_string(), Some(p.parse::<u16>().ok()?)),
            None => (hostport.to_string(), None),
        }
    };
    if host.is_empty() || host.contains(['/', '\\']) {
        return None;
    }
    let kind = match scheme.as_str() {
        "icecast" | "icecast2" => Some(Kind::Icecast),
        "shoutcast" | "shoutcast1" | "icy" => Some(Kind::Shoutcast1),
        "shoutcast2" => Some(Kind::Shoutcast2),
        "http" | "https" => None,
        _ => return None,
    };
    let azura = ["/listen/", "/public/", "/station/", "/dashboard", "/login", "/admin", "/api/"]
        .iter()
        .any(|p| path.starts_with(p) || path.contains(p));
    if kind.is_none() && azura {
        let secure = if scheme == "https" { "https" } else { "http" };
        let at = port.map_or(String::new(), |p| format!(":{p}"));
        let shown = if host.contains(':') { format!("[{host}]") } else { host };
        return Some(Address::AzuraCast(format!("{secure}://{shown}{at}")));
    }
    let (username, password) = match userinfo {
        None => (None, None),
        Some(u) => match u.split_once(':') {
            Some((name, pw)) => {
                ((!name.is_empty()).then(|| decode(name)), (!pw.is_empty()).then(|| decode(pw)))
            }
            None if kind.is_some_and(|k| k != Kind::Icecast) => (None, Some(decode(u))),
            None => (Some(decode(u)), None),
        },
    };
    let mount = (path.len() > 1).then(|| path.to_string());
    let kind = kind.or(mount.is_some().then_some(Kind::Icecast));
    Some(Address::Server(Found { kind, host, port, mount, username, password }))
}

/// What the answer of a server to a request for `path` shows about it.
pub fn classify(path: &str, code: u16, body: &str) -> Option<Kind> {
    if code != 200 {
        return None;
    }
    let lower = body.to_ascii_lowercase();
    match path {
        "/status-json.xsl" if lower.contains("icestats") => Some(Kind::Icecast),
        "/statistics?json=1" if lower.contains("\"streams\"") || lower.contains("shoutcastserver") => {
            Some(Kind::Shoutcast2)
        }
        "/7.html" => {
            let inner = lower.split("<body>").nth(1)?;
            let fields: Vec<&str> = inner.trim().trim_end_matches("</body></html>").split(',').collect();
            (fields.len() >= 7 && fields[0].trim().chars().all(|c| c.is_ascii_digit()))
                .then_some(Kind::Shoutcast1)
        }
        _ => None,
    }
}

/// The requests [`detect`] makes, in order.
pub const PROBES: [&str; 3] = ["/status-json.xsl", "/statistics?json=1", "/7.html"];

/// How long [`detect`] takes at most, all its requests together.
pub const DETECT_BUDGET: Duration = Duration::from_secs(8);
const STEP: Duration = Duration::from_secs(4);

fn get(host: &str, port: u16, path: &str, deadline: Instant) -> Option<(u16, String)> {
    let left = || deadline.saturating_duration_since(Instant::now());
    if left().is_zero() {
        return None;
    }
    let mut stream = session::connect(host, port, left().min(STEP)).ok()?;
    let _ = stream.set_write_timeout(Some(left().max(Duration::from_millis(1)).min(STEP)));
    let request = format!(
        "GET {path} HTTP/1.0\r\nHost: {}\r\nUser-Agent: Mozilla/5.0 ({})\r\n\r\n",
        http::host_header(host, port),
        super::user_agent()
    );
    stream.write_all(request.as_bytes()).ok()?;
    let mut answer = Vec::new();
    let mut chunk = [0u8; 4096];
    while answer.len() < 64 * 1024 {
        let wait = left();
        if wait.is_zero() {
            break;
        }
        let _ = stream.set_read_timeout(Some(wait.min(STEP)));
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => answer.extend_from_slice(&chunk[..n]),
        }
    }
    let code = http::status_line(&answer)?.code;
    Some((code, http::body_text(&answer)))
}

/// Asks the server on `host:port` what it is. Blocks for some seconds, [`DETECT_BUDGET`] at most:
/// call it on a thread.
pub fn detect(host: &str, port: u16) -> Option<Kind> {
    detect_until(host, port, Instant::now() + DETECT_BUDGET)
}

/// Like [`detect`], with the moment by which every request must be over.
pub fn detect_until(host: &str, port: u16, deadline: Instant) -> Option<Kind> {
    PROBES.iter().find_map(|path| {
        let (code, body) = get(host, port, path, deadline)?;
        classify(path, code, &body)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(text: &str) -> Found {
        match parse(text) {
            Some(Address::Server(f)) => f,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_icecast_address_with_everything() {
        let f = server("icecast://source:s%40cret@radio.example:8000/live");
        assert_eq!(f.kind, Some(Kind::Icecast));
        assert_eq!(f.host, "radio.example");
        assert_eq!(f.port, Some(8000));
        assert_eq!(f.mount.as_deref(), Some("/live"));
        assert_eq!(f.username.as_deref(), Some("source"));
        assert_eq!(f.password.as_deref(), Some("s@cret"));
    }

    #[test]
    fn a_plain_http_address_with_a_mount_is_icecast() {
        let f = server("http://radio.example:8000/stream.mp3");
        assert_eq!((f.kind, f.mount.as_deref()), (Some(Kind::Icecast), Some("/stream.mp3")));
        let bare = server("radio.example:8000/live");
        assert_eq!((bare.host.as_str(), bare.port), ("radio.example", Some(8000)));
    }

    #[test]
    fn a_shoutcast_address_has_a_password_and_no_mount() {
        let f = server("shoutcast://:hunter2@radio.example:8000");
        assert_eq!(f.kind, Some(Kind::Shoutcast1));
        assert_eq!(f.password.as_deref(), Some("hunter2"));
        assert_eq!(f.username, None);
        assert_eq!(f.mount, None);
        assert_eq!(server("shoutcast2://radio.example:8000").kind, Some(Kind::Shoutcast2));
        assert_eq!(server("shoutcast://hunter2@radio.example").password.as_deref(), Some("hunter2"));
    }

    #[test]
    fn an_address_with_no_path_leaves_the_kind_open() {
        let f = server("http://radio.example:8000");
        assert_eq!((f.kind, f.mount), (None, None));
    }

    #[test]
    fn an_azuracast_station_or_panel() {
        assert_eq!(
            parse("https://radio.example/public/my_station"),
            Some(Address::AzuraCast("https://radio.example".into()))
        );
        assert_eq!(
            parse("https://radio.example:8443/listen/my_station/radio.mp3"),
            Some(Address::AzuraCast("https://radio.example:8443".into()))
        );
        assert_eq!(parse("http://azura.lan/login"), Some(Address::AzuraCast("http://azura.lan".into())));
    }

    #[test]
    fn what_is_not_an_address() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("two words"), None);
        assert_eq!(parse("ftp://radio.example"), None);
        assert_eq!(parse("http://:8000"), None);
        assert_eq!(parse("http://radio.example:notaport"), None);
    }

    #[test]
    fn an_ipv6_host() {
        let f = server("icecast://[::1]:8000/live");
        assert_eq!((f.host.as_str(), f.port), ("::1", Some(8000)));
    }

    #[test]
    fn a_server_that_drips_its_answer_is_given_up_on_at_the_deadline() {
        use std::net::TcpListener;
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("listener");
        let port = listener.local_addr().expect("addr").port();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(3) {
                let Ok(mut stream) = stream else { continue };
                std::thread::spawn(move || {
                    let _ = stream.write_all(b"HTTP/1.0 200 OK\r\n\r\n");
                    for _ in 0..60 {
                        std::thread::sleep(Duration::from_millis(100));
                        if stream.write_all(b"x").is_err() {
                            break;
                        }
                    }
                });
            }
        });
        let started = Instant::now();
        assert_eq!(detect_until("127.0.0.1", port, started + Duration::from_millis(900)), None);
        assert!(started.elapsed() < Duration::from_millis(2500), "{:?}", started.elapsed());
        assert_eq!(detect_until("127.0.0.1", port, started), None);
    }

    #[test]
    fn servers_told_apart_by_their_answers() {
        assert_eq!(
            classify("/status-json.xsl", 200, "{\"icestats\":{\"admin\":\"x\"}}"),
            Some(Kind::Icecast)
        );
        assert_eq!(classify("/statistics?json=1", 200, "{\"streams\":[{}]}"), Some(Kind::Shoutcast2));
        assert_eq!(
            classify(
                "/7.html",
                200,
                "<HTML><meta http-equiv=\"Pragma\" content=\"no-cache\"></head><body>1,1,5,100,1,128,Title</body></html>"
            ),
            Some(Kind::Shoutcast1)
        );
        assert_eq!(classify("/7.html", 404, "<body>1,1,5,100,1,128,Title"), None);
        assert_eq!(classify("/7.html", 200, "<body>hello</body>"), None);
        assert_eq!(classify("/status-json.xsl", 200, "{}"), None);
    }
}
