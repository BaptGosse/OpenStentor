//! SHOUTcast version 2 (DNAS 2.x), through its legacy source mode.
//!
//! DNAS 2 has its own source protocol (a framed binary one, "uvox"), which is not documented in
//! public detail. What it documents is that it still takes sources written for version 1 on the
//! port after the listeners' one, and that such a source names its stream by appending `:#<id>` to
//! the password. That is what this module does: the same exchange as [`super::shoutcast1`], with
//! the password line `password:#id`. The title call carries the stream too (`sid=`), and the
//! administrator password of the server, which DNAS 2 keeps apart from the source one.

use super::http;
use super::icy::{self, Opening};
use super::{Call, Codec, Destination, Exchange, Kind, Output, Secret};

pub struct Shoutcast2;

/// The line the source sends first.
pub fn password_line(destination: &Destination, secret: &Secret) -> String {
    format!("{}:#{}", http::one_line(&secret.password), destination.stream_id.max(1))
}

impl Output for Shoutcast2 {
    fn kind(&self) -> Kind {
        Kind::Shoutcast2
    }

    fn supports(&self, codec: Codec) -> bool {
        icy::supports(codec)
    }

    fn source_port(&self, destination: &Destination) -> u16 {
        destination.port.saturating_add(1)
    }

    fn exchange(&self, destination: &Destination, secret: &Secret, _attempt: u8) -> Box<dyn Exchange> {
        Box::new(Opening::new(Kind::Shoutcast2, destination, password_line(destination, secret)))
    }

    fn tells_title(&self, codec: Codec) -> bool {
        icy::supports(codec)
    }

    fn title_call(&self, destination: &Destination, secret: &Secret, title: &str) -> Option<Call> {
        if !self.tells_title(destination.codec) {
            return None;
        }
        let admin = if secret.admin_password.is_empty() { &secret.password } else { &secret.admin_password };
        let query = format!(
            "sid={}&pass={}&mode=updinfo&song={}",
            destination.stream_id.max(1),
            http::url_encode(admin),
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

    fn destination() -> Destination {
        Destination {
            kind: Kind::Shoutcast2,
            host: "radio.example".into(),
            port: 8000,
            stream_id: 2,
            codec: Codec::Aac,
            bitrate: 96,
            ..Destination::default()
        }
    }

    #[test]
    fn the_stream_is_named_in_the_password_line() {
        let s = Secret { password: "hackme".into(), admin_password: String::new() };
        assert_eq!(password_line(&destination(), &s), "hackme:#2");
        assert_eq!(Shoutcast2.exchange(&destination(), &s, 0).opening(), b"hackme:#2\r\n");
        let mut d = destination();
        d.stream_id = 0;
        assert_eq!(password_line(&d, &s), "hackme:#1");
    }

    #[test]
    fn the_headers_name_the_codec() {
        let s = Secret { password: "p".into(), admin_password: String::new() };
        let mut e = Shoutcast2.exchange(&destination(), &s, 0);
        match e.feed(b"OK2\r\n") {
            crate::streaming::Progress::Live(h) => {
                assert!(String::from_utf8(h).expect("text").starts_with("content-type:audio/aacp\r\n"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_title_call_uses_the_admin_password_and_the_stream() {
        let s = Secret { password: "src".into(), admin_password: "adm in".into() };
        let call = Shoutcast2.title_call(&destination(), &s, "A B").expect("call");
        let r = String::from_utf8(call.request).expect("text");
        assert!(r.starts_with("GET /admin.cgi?sid=2&pass=adm%20in&mode=updinfo&song=A%20B HTTP/1.0\r\n"));
        let plain = Secret { password: "src".into(), admin_password: String::new() };
        let r = String::from_utf8(Shoutcast2.title_call(&destination(), &plain, "x").expect("call").request)
            .expect("text");
        assert!(r.contains("pass=src&"));
    }

    #[test]
    fn the_source_port_is_the_next_one() {
        assert_eq!(Shoutcast2.source_port(&destination()), 8001);
    }
}
