//! SHOUTcast version 1 (DNAS 1.x): the password on a line on the port after the listeners' one,
//! then the `icy-` headers. The title is `/admin.cgi?mode=updinfo&song=` with the password.

use super::http;
use super::icy::{self, Opening};
use super::{Call, Codec, Destination, Exchange, Kind, Output, Secret};

pub struct Shoutcast1;

impl Output for Shoutcast1 {
    fn kind(&self) -> Kind {
        Kind::Shoutcast1
    }

    fn supports(&self, codec: Codec) -> bool {
        icy::supports(codec)
    }

    fn source_port(&self, destination: &Destination) -> u16 {
        destination.port.saturating_add(1)
    }

    fn exchange(&self, destination: &Destination, secret: &Secret, _attempt: u8) -> Box<dyn Exchange> {
        Box::new(Opening::new(Kind::Shoutcast1, destination, http::one_line(&secret.password)))
    }

    fn tells_title(&self, codec: Codec) -> bool {
        icy::supports(codec)
    }

    fn title_call(&self, destination: &Destination, secret: &Secret, title: &str) -> Option<Call> {
        if !self.tells_title(destination.codec) {
            return None;
        }
        let query = format!(
            "pass={}&mode=updinfo&song={}",
            http::url_encode(&secret.password),
            http::url_encode(title)
        );
        Some(Call {
            port: destination.port,
            request: icy::title_request(destination.host.trim(), destination.port, &query),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streaming::{Failure, Progress};

    fn destination() -> Destination {
        Destination {
            kind: Kind::Shoutcast1,
            host: "radio.example".into(),
            port: 8000,
            codec: Codec::Mp3,
            bitrate: 128,
            stream_name: "Late show".into(),
            genre: "Talk".into(),
            public: false,
            ..Destination::default()
        }
    }

    fn secret() -> Secret {
        Secret { password: "hackme".into(), admin_password: String::new() }
    }

    #[test]
    fn the_source_goes_to_the_next_port() {
        assert_eq!(Shoutcast1.source_port(&destination()), 8001);
        let mut d = destination();
        d.port = 65535;
        assert_eq!(Shoutcast1.source_port(&d), 65535);
    }

    #[test]
    fn the_password_line_then_the_headers() {
        let mut e = Shoutcast1.exchange(&destination(), &secret(), 0);
        assert_eq!(e.opening(), b"hackme\r\n");
        let Progress::Live(h) = e.feed(b"OK2\r\nicy-caps:11\r\n\r\n") else { panic!("not live") };
        let h = String::from_utf8(h).expect("text");
        assert!(h.starts_with("content-type:audio/mpeg\r\n"));
        assert!(h.contains("icy-name:Late show\r\n"));
        assert!(h.contains("icy-genre:Talk\r\n"));
        assert!(h.contains("icy-pub:0\r\n"));
        assert!(h.contains("icy-br:128\r\n"));
        assert!(h.ends_with("\r\n\r\n"));
    }

    #[test]
    fn answers() {
        let h = Vec::new();
        assert_eq!(icy::judge(b"OK2\r\n", &h), Progress::Live(Vec::new()));
        assert_eq!(icy::judge(b"OK\r\n", &h), Progress::Live(Vec::new()));
        assert_eq!(icy::judge(b"invalid password\r\n", &h), Progress::Failed(Failure::WrongPassword));
        assert_eq!(icy::judge(b"Invalid Password\n", &h), Progress::Failed(Failure::WrongPassword));
        assert_eq!(icy::judge(b"OK", &h), Progress::Need);
        assert_eq!(icy::judge(b"HTTP/1.0 404 Not Found\r\n", &h), Progress::Failed(Failure::Garbled));
    }

    #[test]
    fn a_closed_connection_after_nothing() {
        let e = Shoutcast1.exchange(&destination(), &secret(), 0);
        assert_eq!(e.ended(), Failure::Closed);
    }

    #[test]
    fn opus_is_not_for_shoutcast() {
        assert!(!Shoutcast1.supports(Codec::Opus));
        assert!(Shoutcast1.supports(Codec::Aac));
        let mut d = destination();
        d.codec = Codec::Opus;
        assert!(Shoutcast1.title_call(&d, &secret(), "x").is_none());
    }

    #[test]
    fn the_title_call() {
        let call = Shoutcast1.title_call(&destination(), &secret(), "Théo & Léa").expect("call");
        assert_eq!(call.port, 8000);
        let r = String::from_utf8(call.request).expect("text");
        assert!(r.starts_with(
            "GET /admin.cgi?pass=hackme&mode=updinfo&song=Th%C3%A9o%20%26%20L%C3%A9a HTTP/1.0\r\n"
        ));
        assert!(r.contains("Host: radio.example:8000\r\n"));
        assert!(r.contains("User-Agent: Mozilla/5.0 (OpenStentor/"));
    }
}
