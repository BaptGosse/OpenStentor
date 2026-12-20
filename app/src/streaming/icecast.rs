//! Icecast 2: the source protocol over HTTP.
//!
//! The source sends `PUT <mount> HTTP/1.1` with `Authorization: Basic source:password` and the
//! type of the stream, then the audio follows on the same connection. Icecast 2.4 and later know
//! `PUT` and answer `100 Continue` to `Expect: 100-continue`; before 2.4 the request is `SOURCE`
//! (HTTP/1.0), which is tried when the server does not know `PUT`. The title is set with
//! `/admin/metadata?mode=updinfo`, and only works for streams without their own metadata: an Ogg
//! stream carries it inside, so Opus has no title call.

use super::http::{self, MAX_ANSWER};
use super::{Call, Codec, Destination, Exchange, Failure, Kind, Method, Output, Progress, Secret};

pub struct Icecast;

/// Which request opens the source on attempt `attempt`.
fn request_for(destination: &Destination, attempt: u8) -> Method {
    match (destination.method, attempt) {
        (Method::Source, _) => Method::Source,
        (Method::Put, _) => Method::Put,
        (Method::Auto, 0) => Method::Put,
        (Method::Auto, _) => Method::Source,
    }
}

/// The opening request of a source.
pub fn request(destination: &Destination, secret: &Secret, method: Method) -> Vec<u8> {
    let source = matches!(method, Method::Source);
    let user = if destination.username.trim().is_empty() { "source" } else { destination.username.trim() };
    let mut text = format!(
        "{} {} HTTP/{}\r\nHost: {}\r\nAuthorization: {}\r\nUser-Agent: {}\r\nContent-Type: {}\r\n",
        if source { "SOURCE" } else { "PUT" },
        http::mount_path(&destination.mount),
        if source { "1.0" } else { "1.1" },
        http::host_header(destination.host.trim(), destination.port),
        http::basic(user, &secret.password),
        super::user_agent(),
        super::content_type(Kind::Icecast, destination.codec),
    );
    let mut field = |name: &str, value: &str| {
        let value = http::one_line(value);
        if !value.is_empty() {
            text.push_str(&format!("{name}: {value}\r\n"));
        }
    };
    field("Ice-Name", &destination.stream_name);
    field("Ice-Description", &destination.description);
    field("Ice-Genre", &destination.genre);
    field("Ice-Url", &destination.url);
    text.push_str(&format!("Ice-Public: {}\r\n", u8::from(destination.public)));
    text.push_str(&format!(
        "Ice-Audio-Info: ice-samplerate={};ice-bitrate={};ice-channels=2\r\n",
        super::output_rate(destination.codec),
        destination.bitrate
    ));
    if !source {
        text.push_str("Expect: 100-continue\r\n");
    }
    text.push_str("\r\n");
    text.into_bytes()
}

/// What an answer means. An answer that is still not decided after [`MAX_ANSWER`] bytes is
/// garbled: a server cannot make the source keep reading, and rescanning, forever.
pub fn judge(answer: &[u8]) -> Progress {
    match decide(answer) {
        Progress::Need if answer.len() > MAX_ANSWER => Progress::Failed(Failure::Garbled),
        progress => progress,
    }
}

fn decide(answer: &[u8]) -> Progress {
    let Some(status) = http::status_line(answer) else {
        return if answer.len() > MAX_ANSWER || answer.contains(&b'\n') {
            Progress::Failed(Failure::Garbled)
        } else {
            Progress::Need
        };
    };
    match status.code {
        100 | 200 => Progress::Live(Vec::new()),
        401 => Progress::Failed(Failure::WrongPassword),
        400 | 405 | 501 => Progress::Failed(Failure::MethodRefused),
        403 => {
            let body = http::body_text(answer).to_ascii_lowercase();
            if body.contains("in use") {
                Progress::Failed(Failure::MountInUse)
            } else if body.contains("content-type") || body.contains("not supported") {
                Progress::Failed(Failure::FormatRefused)
            } else if http::headers_end(answer).is_some() && !body.is_empty() {
                Progress::Failed(Failure::Refused(403))
            } else {
                Progress::Need
            }
        }
        code => Progress::Failed(Failure::Refused(code)),
    }
}

struct Opening {
    request: Vec<u8>,
    answer: Vec<u8>,
}

impl Exchange for Opening {
    fn opening(&self) -> Vec<u8> {
        self.request.clone()
    }

    fn feed(&mut self, bytes: &[u8]) -> Progress {
        self.answer.extend_from_slice(bytes);
        judge(&self.answer)
    }

    fn ended(&self) -> Failure {
        match judge(&self.answer) {
            Progress::Failed(f) => f,
            _ if http::status_line(&self.answer).is_some_and(|s| s.code == 403) => Failure::MountInUse,
            _ => Failure::Closed,
        }
    }
}

impl Output for Icecast {
    fn kind(&self) -> Kind {
        Kind::Icecast
    }

    fn supports(&self, _codec: Codec) -> bool {
        true
    }

    fn source_port(&self, destination: &Destination) -> u16 {
        destination.port
    }

    fn attempts(&self, destination: &Destination) -> u8 {
        if destination.method == Method::Auto { 2 } else { 1 }
    }

    fn exchange(&self, destination: &Destination, secret: &Secret, attempt: u8) -> Box<dyn Exchange> {
        Box::new(Opening {
            request: request(destination, secret, request_for(destination, attempt)),
            answer: Vec::new(),
        })
    }

    fn tells_title(&self, codec: Codec) -> bool {
        codec != Codec::Opus
    }

    fn title_call(&self, destination: &Destination, secret: &Secret, title: &str) -> Option<Call> {
        if !self.tells_title(destination.codec) {
            return None;
        }
        let user =
            if destination.username.trim().is_empty() { "source" } else { destination.username.trim() };
        let request = format!(
            "GET /admin/metadata?mount={}&mode=updinfo&song={}&charset=UTF-8 HTTP/1.0\r\nHost: {}\r\nAuthorization: {}\r\nUser-Agent: {}\r\n\r\n",
            http::url_encode(&http::mount_path(&destination.mount)),
            http::url_encode(title),
            http::host_header(destination.host.trim(), destination.port),
            http::basic(user, &secret.password),
            super::user_agent(),
        );
        Some(Call { port: destination.port, request: request.into_bytes() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn destination() -> Destination {
        Destination {
            host: "radio.example".into(),
            port: 8000,
            mount: "live".into(),
            stream_name: "Late show".into(),
            description: "Voices\r\nInjected: yes".into(),
            genre: "Talk".into(),
            public: true,
            codec: Codec::Mp3,
            bitrate: 128,
            ..Destination::default()
        }
    }

    fn secret() -> Secret {
        Secret { password: "hackme".into(), admin_password: String::new() }
    }

    fn text(bytes: &[u8]) -> String {
        String::from_utf8(bytes.to_vec()).expect("text")
    }

    #[test]
    fn the_put_request() {
        let r = text(&request(&destination(), &secret(), Method::Put));
        assert!(r.starts_with("PUT /live HTTP/1.1\r\n"));
        assert!(r.contains("Host: radio.example:8000\r\n"));
        assert!(r.contains("Authorization: Basic c291cmNlOmhhY2ttZQ==\r\n"));
        assert!(r.contains("Content-Type: audio/mpeg\r\n"));
        assert!(r.contains("Ice-Name: Late show\r\n"));
        assert!(r.contains("Ice-Genre: Talk\r\n"));
        assert!(r.contains("Ice-Public: 1\r\n"));
        assert!(r.contains("Ice-Audio-Info: ice-samplerate=44100;ice-bitrate=128;ice-channels=2\r\n"));
        assert!(r.contains("Expect: 100-continue\r\n"));
        assert!(r.ends_with("\r\n\r\n"));
        assert!(!r.contains("\r\nInjected: yes"));
    }

    #[test]
    fn the_source_request_of_old_servers() {
        let r = text(&request(&destination(), &secret(), Method::Source));
        assert!(r.starts_with("SOURCE /live HTTP/1.0\r\n"));
        assert!(!r.contains("Expect:"));
    }

    #[test]
    fn the_codec_sets_the_content_type() {
        let mut d = destination();
        d.codec = Codec::Opus;
        assert!(text(&request(&d, &secret(), Method::Put)).contains("Content-Type: audio/ogg\r\n"));
        d.codec = Codec::Aac;
        assert!(text(&request(&d, &secret(), Method::Put)).contains("Content-Type: audio/aac\r\n"));
    }

    #[test]
    fn a_user_other_than_source() {
        let mut d = destination();
        d.username = "dj".into();
        assert!(text(&request(&d, &secret(), Method::Put)).contains(&http::basic("dj", "hackme")));
    }

    #[test]
    fn answers() {
        assert_eq!(judge(b"HTTP/1.1 100 Continue\r\n\r\n"), Progress::Live(Vec::new()));
        assert_eq!(judge(b"HTTP/1.0 200 OK\r\n\r\n"), Progress::Live(Vec::new()));
        assert_eq!(
            judge(b"HTTP/1.0 401 Authentication Required\r\n\r\n"),
            Progress::Failed(Failure::WrongPassword)
        );
        assert_eq!(
            judge(b"HTTP/1.0 403 Forbidden\r\nContent-Length: 17\r\n\r\nMountpoint in use"),
            Progress::Failed(Failure::MountInUse)
        );
        assert_eq!(
            judge(b"HTTP/1.0 403 Forbidden\r\n\r\nContent-type not supported"),
            Progress::Failed(Failure::FormatRefused)
        );
        assert_eq!(judge(b"HTTP/1.0 403 Forbidden\r\n\r\n"), Progress::Need);
        assert_eq!(judge(b"HTTP/1.0 403 Forbidden\r\n\r\nNo."), Progress::Failed(Failure::Refused(403)));
        assert_eq!(
            judge(b"HTTP/1.0 405 Method Not Allowed\r\n\r\n"),
            Progress::Failed(Failure::MethodRefused)
        );
        assert_eq!(
            judge(b"HTTP/1.1 503 Service Unavailable\r\n\r\n"),
            Progress::Failed(Failure::Refused(503))
        );
        assert_eq!(judge(b"HTTP/1.1 200"), Progress::Need);
        assert_eq!(judge(b"garbage\r\n"), Progress::Failed(Failure::Garbled));
    }

    #[test]
    fn an_answer_that_never_ends_is_garbled_once_it_is_too_long() {
        let mut head = b"HTTP/1.0 403 Forbidden\r\nX-Pad: ".to_vec();
        assert_eq!(judge(&head), Progress::Need);
        head.resize(MAX_ANSWER, b'a');
        assert_eq!(judge(&head), Progress::Need);
        head.push(b'a');
        assert_eq!(judge(&head), Progress::Failed(Failure::Garbled));
        assert_eq!(judge(&vec![b'x'; MAX_ANSWER + 1]), Progress::Failed(Failure::Garbled));
        let mut open = Icecast.exchange(&destination(), &secret(), 0);
        let mut result = Progress::Need;
        let mut chunks = 0;
        while result == Progress::Need && chunks < 100 {
            result = open.feed(&[b'a'; 1024]);
            chunks += 1;
        }
        assert_eq!(result, Progress::Failed(Failure::Garbled));
        assert!(chunks <= MAX_ANSWER / 1024 + 1);
    }

    #[test]
    fn a_split_answer_is_waited_for() {
        let mut e = Icecast.exchange(&destination(), &secret(), 0);
        assert_eq!(e.feed(b"HTTP/1.0 40"), Progress::Need);
        assert_eq!(e.feed(b"1 Authentication Required\r\n\r\n"), Progress::Failed(Failure::WrongPassword));
    }

    #[test]
    fn a_403_cut_short_is_a_mount_in_use() {
        let mut e = Icecast.exchange(&destination(), &secret(), 0);
        assert_eq!(e.feed(b"HTTP/1.0 403 Forbidden\r\n\r\n"), Progress::Need);
        assert_eq!(e.ended(), Failure::MountInUse);
        let e = Icecast.exchange(&destination(), &secret(), 0);
        assert_eq!(e.ended(), Failure::Closed);
    }

    #[test]
    fn put_then_source_when_automatic() {
        let d = destination();
        assert_eq!(Icecast.attempts(&d), 2);
        assert!(text(&Icecast.exchange(&d, &secret(), 0).opening()).starts_with("PUT "));
        assert!(text(&Icecast.exchange(&d, &secret(), 1).opening()).starts_with("SOURCE "));
        let mut fixed = d;
        fixed.method = Method::Put;
        assert_eq!(Icecast.attempts(&fixed), 1);
        assert!(text(&Icecast.exchange(&fixed, &secret(), 1).opening()).starts_with("PUT "));
    }

    #[test]
    fn the_title_call() {
        let call = Icecast.title_call(&destination(), &secret(), "Jingle & Co").expect("call");
        assert_eq!(call.port, 8000);
        let r = text(&call.request);
        assert!(r.starts_with(
            "GET /admin/metadata?mount=%2Flive&mode=updinfo&song=Jingle%20%26%20Co&charset=UTF-8 HTTP/1.0\r\n"
        ));
        assert!(r.contains("Authorization: Basic c291cmNlOmhhY2ttZQ==\r\n"));
    }

    #[test]
    fn an_ogg_stream_has_no_title_call() {
        let mut d = destination();
        d.codec = Codec::Opus;
        assert!(Icecast.title_call(&d, &secret(), "x").is_none());
        assert!(!Icecast.tells_title(Codec::Opus));
        assert!(Icecast.tells_title(Codec::Mp3));
    }
}
