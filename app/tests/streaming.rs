//! The destinations against fake servers on local ports: what a source sends, what the page shows
//! for each answer, the reconnection, the title and the test of the connection.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use openstentor_app::streaming::encoder::{Piece, Shared};
use openstentor_app::streaming::session::{self, Link, Params, Title};
use openstentor_app::streaming::{Codec, Destination, Failure, Kind, Secret};

#[derive(Default)]
struct Seen {
    /// The first bytes of each connection, up to the blank line.
    requests: Vec<String>,
    /// What came after the headers of the first connection that streamed.
    audio: Vec<u8>,
}

/// A server that answers each connection with `answer(connection number, request)`.
fn fake(
    answer: impl Fn(usize, &str) -> Option<&'static str> + Send + Sync + 'static,
) -> (u16, Arc<Mutex<Seen>>) {
    fake_with(answer, false)
}

/// Like [`fake`]; the first connection is closed by the server after the first audio it reads.
fn fake_with(
    answer: impl Fn(usize, &str) -> Option<&'static str> + Send + Sync + 'static,
    drop_first: bool,
) -> (u16, Arc<Mutex<Seen>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let record = seen.clone();
    let answer = Arc::new(answer);
    thread::spawn(move || {
        for (number, stream) in listener.incoming().enumerate() {
            let Ok(mut stream) = stream else { break };
            let (record, answer) = (record.clone(), answer.clone());
            thread::spawn(move || {
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    if stream.read(&mut byte).unwrap_or(0) == 0 {
                        return;
                    }
                    head.push(byte[0]);
                }
                let request = String::from_utf8_lossy(&head).into_owned();
                record.lock().expect("lock").requests.push(request.clone());
                let Some(reply) = answer(number, &request) else { return };
                let _ = stream.write_all(reply.as_bytes());
                if reply.contains(" 200") || reply.contains("100 Continue") {
                    let mut buffer = [0u8; 4096];
                    while let Ok(n) = stream.read(&mut buffer) {
                        if n == 0 {
                            break;
                        }
                        record.lock().expect("lock").audio.extend_from_slice(&buffer[..n]);
                        if drop_first && number == 0 {
                            break;
                        }
                    }
                }
            });
        }
    });
    (port, seen)
}

struct Running {
    shared: Arc<Shared>,
    link: Arc<Mutex<Link>>,
    stop: Arc<AtomicBool>,
    title: Arc<Title>,
    join: Option<JoinHandle<()>>,
}

impl Running {
    fn start(destination: Destination, password: &str) -> Running {
        let shared = Arc::new(Shared::default());
        let link = Arc::new(Mutex::new(Link::Idle));
        let stop = Arc::new(AtomicBool::new(false));
        let title = Arc::new(Title::default());
        let join = session::spawn(Params {
            destination,
            secret: Secret { password: password.into(), admin_password: String::new() },
            packets: shared.subscribe(),
            shared: shared.clone(),
            link: link.clone(),
            stop: stop.clone(),
            title: title.clone(),
            sent: Arc::new(AtomicU64::new(0)),
        });
        Running { shared, link, stop, title, join: Some(join) }
    }

    fn link(&self) -> Link {
        *self.link.lock().expect("lock")
    }

    /// Publishes audio until `done` holds.
    fn feed_until(&self, what: &str, done: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(15);
        while !done() {
            assert!(Instant::now() < end, "timed out: {what}");
            self.shared.publish(Piece::Audio(b"AUDIO".to_vec()));
            thread::sleep(Duration::from_millis(40));
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn icecast(port: u16) -> Destination {
    Destination {
        host: "127.0.0.1".into(),
        port,
        mount: "/live".into(),
        stream_name: "Late show".into(),
        codec: Codec::Mp3,
        bitrate: 128,
        ..Destination::default()
    }
}

#[test]
fn an_icecast_source_sends_its_headers_then_the_audio() {
    let (port, seen) = fake(|_, _| Some("HTTP/1.1 100 Continue\r\n\r\n"));
    let run = Running::start(icecast(port), "hackme");
    run.feed_until("audio at the server", || seen.lock().expect("lock").audio.len() > 20);
    assert!(run.link().is_live());
    let seen = seen.lock().expect("lock");
    let request = &seen.requests[0];
    assert!(request.starts_with("PUT /live HTTP/1.1\r\n"));
    assert!(request.contains("Authorization: Basic c291cmNlOmhhY2ttZQ==\r\n"));
    assert!(request.contains("Content-Type: audio/mpeg\r\n"));
    assert!(request.contains("Ice-Name: Late show\r\n"));
    assert!(request.contains("Expect: 100-continue\r\n"));
    assert!(seen.audio.windows(5).any(|w| w == b"AUDIO"));
}

#[test]
fn a_wrong_password_is_shown_and_not_tried_again() {
    let (port, seen) = fake(|_, _| Some("HTTP/1.0 401 Authentication Required\r\n\r\n"));
    let run = Running::start(icecast(port), "nope");
    run.feed_until("a refusal", || run.link() == Link::Failed(Failure::WrongPassword));
    thread::sleep(Duration::from_millis(500));
    assert_eq!(seen.lock().expect("lock").requests.len(), 1);
}

#[test]
fn a_mount_in_use_is_tried_again_later() {
    let (port, _) = fake(|_, _| Some("HTTP/1.0 403 Forbidden\r\n\r\nMountpoint in use"));
    let run = Running::start(icecast(port), "hackme");
    run.feed_until("a retry", || matches!(run.link(), Link::Retry { why: Failure::MountInUse, .. }));
}

#[test]
fn an_old_server_gets_the_source_request_after_put() {
    let (port, seen) = fake(|_, request| {
        if request.starts_with("PUT") {
            Some("HTTP/1.0 405 Method Not Allowed\r\n\r\n")
        } else {
            Some("HTTP/1.0 200 OK\r\n\r\n")
        }
    });
    let run = Running::start(icecast(port), "hackme");
    run.feed_until("audio", || seen.lock().expect("lock").audio.len() > 5);
    let requests = seen.lock().expect("lock").requests.clone();
    assert!(requests[0].starts_with("PUT /live"));
    assert!(requests[1].starts_with("SOURCE /live HTTP/1.0"));
}

#[test]
fn a_dropped_connection_is_opened_again() {
    let (port, seen) = fake_with(|_, _| Some("HTTP/1.1 100 Continue\r\n\r\n"), true);
    let run = Running::start(icecast(port), "hackme");
    run.feed_until("a second connection", || seen.lock().expect("lock").requests.len() >= 2);
    run.feed_until("audio again", || run.link().is_live());
}

#[test]
fn a_shoutcast_source_sends_the_password_then_the_headers() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let source_port = listener.local_addr().expect("addr").port();
    let got = Arc::new(Mutex::new(Vec::<u8>::new()));
    let record = got.clone();
    thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else { return };
        let mut line = Vec::new();
        let mut byte = [0u8; 1];
        while !line.ends_with(b"\r\n") {
            if stream.read(&mut byte).unwrap_or(0) == 0 {
                return;
            }
            line.push(byte[0]);
        }
        record.lock().expect("lock").extend_from_slice(&line);
        let _ = stream.write_all(b"OK2\r\nicy-caps:11\r\n\r\n");
        let mut buffer = [0u8; 4096];
        while let Ok(n) = stream.read(&mut buffer) {
            if n == 0 {
                break;
            }
            record.lock().expect("lock").extend_from_slice(&buffer[..n]);
        }
    });
    let destination = Destination {
        kind: Kind::Shoutcast2,
        host: "127.0.0.1".into(),
        port: source_port - 1,
        stream_id: 3,
        codec: Codec::Mp3,
        stream_name: "Night".into(),
        ..Destination::default()
    };
    let run = Running::start(destination, "hackme");
    run.feed_until("headers and audio", || {
        let g = got.lock().expect("lock");
        g.windows(5).any(|w| w == b"AUDIO")
    });
    let text = String::from_utf8_lossy(&got.lock().expect("lock")).into_owned();
    assert!(text.starts_with("hackme:#3\r\n"));
    assert!(text.contains("content-type:audio/mpeg\r\n"));
    assert!(text.contains("icy-name:Night\r\n"));
    assert!(text.find("icy-name").expect("headers") < text.find("AUDIO").expect("audio"));
}

#[test]
fn the_title_is_sent_to_the_server_once_live() {
    let (port, seen) = fake(|_, request| {
        if request.starts_with("GET /admin/metadata") {
            Some("HTTP/1.0 200 OK\r\n\r\n")
        } else {
            Some("HTTP/1.1 100 Continue\r\n\r\n")
        }
    });
    let run = Running::start(icecast(port), "hackme");
    run.title.set("Jingle & Co");
    run.feed_until("the title call", || {
        seen.lock().expect("lock").requests.iter().any(|r| r.starts_with("GET /admin/metadata"))
    });
    let requests = seen.lock().expect("lock").requests.clone();
    let call = requests.iter().find(|r| r.starts_with("GET /admin/metadata")).expect("call");
    assert!(call.starts_with(
        "GET /admin/metadata?mount=%2Flive&mode=updinfo&song=Jingle%20%26%20Co&charset=UTF-8 HTTP/1.0"
    ));
    assert!(call.contains("Authorization: Basic c291cmNlOmhhY2ttZQ=="));
}

#[test]
fn the_test_of_the_connection() {
    let (port, _) = fake(|_, _| Some("HTTP/1.1 100 Continue\r\n\r\n"));
    let secret = Secret { password: "hackme".into(), admin_password: String::new() };
    assert_eq!(session::test(&icecast(port), &secret), Ok(()));
    let (refusing, _) = fake(|_, _| Some("HTTP/1.0 401 Authentication Required\r\n\r\n"));
    assert_eq!(session::test(&icecast(refusing), &secret), Err(Failure::WrongPassword));
    let closed = {
        let l = TcpListener::bind("127.0.0.1:0").expect("bind");
        l.local_addr().expect("addr").port()
    };
    assert_eq!(session::test(&icecast(closed), &secret), Err(Failure::Unreachable));
}
