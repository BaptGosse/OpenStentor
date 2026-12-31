//! The automation interface against the simulated console, through real sockets.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use openstentor_app::api::dock::{Dock, DockServer};
use openstentor_app::api::exec::Access;
use openstentor_app::api::osc::{self, Arg, OscConfig, OscServer};
use openstentor_app::api::remote::{Pairing, RemoteServer};
use openstentor_app::api::socket::{self, BindError, Client};
use openstentor_app::api::types::{
    ChannelInfo, ChannelRef, Command, Event, RecorderInfo, StateInfo, SubscribeParams, Topic,
};
use openstentor_app::api::ws::{Policy, WebSocketServer};
use openstentor_app::api::{ErrorCode, Hub, Roster, Service};
use openstentor_app::consoles::{Bases, Registry};
use openstentor_app::fleet::Fleet;
use openstentor_app::platform::ipc::Stream;
use openstentor_app::prefs::Preferences;
use openstentor_app::worker::Source;
use serde_json::{Value, json};

/// A channel of its own for one test: a socket file, or on Windows a pipe name.
fn channel_in(dir: &Path, name: &str) -> PathBuf {
    if cfg!(windows) {
        let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        PathBuf::from(format!(r"\\.\pipe\{name}-{}-{folder}", std::process::id()))
    } else {
        dir.join("run").join(format!("{name}.sock"))
    }
}

struct Rig {
    _dir: tempfile::TempDir,
    path: PathBuf,
    shows: PathBuf,
    hub: Arc<Hub>,
    service: Service,
    worker: Fleet,
    raised: Arc<AtomicBool>,
}

fn rig() -> Rig {
    rig_of(&[Source::Demo])
}

fn rig_of(models: &[Source]) -> Rig {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = channel_in(dir.path(), "openstentor");
    let shows = dir.path().join("shows");
    let roster = Roster::new();
    let record = roster.clone();
    let registry = Arc::new(Registry::open(Bases::below(dir.path())));
    let worker = Fleet::demo(models, registry, move |id, event| record.record(id, &event));
    let hub = roster.entries()[0].hub.clone();
    let listener = socket::bind(&path).expect("bind");
    let raised = Arc::new(AtomicBool::new(false));
    let flag = raised.clone();
    let service = Service::start(
        &Preferences::default(),
        roster.clone(),
        shows.clone(),
        move || flag.store(true, Ordering::SeqCst),
        Some((listener, path.clone())),
    );
    let started = Instant::now();
    while roster.entries().iter().any(|e| e.hub.snapshot().state.tree.is_none()) {
        assert!(started.elapsed() < Duration::from_secs(10), "the demo console never connected");
        std::thread::sleep(Duration::from_millis(10));
    }
    Rig { _dir: dir, path, shows, hub, service, worker, raised }
}

impl Rig {
    fn client(&self) -> Client {
        Client::connect(&self.path).expect("connect")
    }

    fn finish(self) {
        self.service.stop();
        self.worker.stop();
    }
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(started.elapsed() < Duration::from_secs(5), "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn state(client: &mut Client) -> StateInfo {
    serde_json::from_value(client.call(&Command::State).expect("state")).expect("typed state")
}

fn channel(client: &mut Client, number: usize) -> ChannelInfo {
    state(client).channels[number - 1].clone()
}

fn error_code(result: Result<Value, openstentor_app::api::ApiError>) -> ErrorCode {
    result.expect_err("the request should fail").code
}

fn lines(stream: &Stream) -> BufReader<Stream> {
    BufReader::new(stream.try_clone().expect("clone"))
}

fn read_json(reader: &mut BufReader<Stream>) -> Value {
    let mut line = String::new();
    reader.read_line(&mut line).expect("read");
    serde_json::from_str(&line).expect("json line")
}

#[test]
fn the_state_describes_the_console() {
    let rig = rig();
    let mut client = rig.client();
    let info = state(&mut client);
    assert_eq!(info.api_version, 1);
    assert_eq!(info.connection.state, "demo");
    assert_eq!(info.channels.len(), 9);
    assert!(info.channels[6].is_virtual);
    assert_eq!(info.pads.bank, 1);
    assert_eq!(info.recorder.state, "idle");
    let version = client.call(&Command::Version).expect("version");
    assert_eq!(version["api_version"], 1);
    rig.finish();
}

#[test]
fn channels_are_muted_by_number_and_by_name() {
    let rig = rig();
    let mut client = rig.client();
    client.call(&Command::ChannelMute { channel: ChannelRef::Number(1), muted: true }).expect("mute");
    wait_until("channel 1 to be muted", || channel(&mut rig.client(), 1).muted);
    client
        .call(&Command::ChannelMute { channel: ChannelRef::Name("1".into()), muted: false })
        .expect("unmute");
    wait_until("channel 1 to be unmuted", || !channel(&mut rig.client(), 1).muted);
    client
        .call(&Command::ChannelMute { channel: ChannelRef::Name("v2".into()), muted: true })
        .expect("mute V2");
    wait_until("V2 to be muted", || channel(&mut rig.client(), 8).muted);
    rig.finish();
}

#[test]
fn many_short_connections_in_a_row_are_all_answered() {
    let rig = rig();
    for n in 0..100 {
        if let Err(e) = rig.client().call(&Command::State) {
            panic!("connection {n}: {e:?}");
        }
    }
    rig.finish();
}

#[test]
fn only_virtual_faders_take_a_level() {
    let rig = rig();
    let mut client = rig.client();
    let physical = Command::ChannelLevel { channel: ChannelRef::Number(1), level: 0.5 };
    assert_eq!(error_code(client.call(&physical)), ErrorCode::NotAllowed);
    let out_of_range = Command::ChannelLevel { channel: ChannelRef::Number(8), level: 80.0 };
    assert_eq!(error_code(client.call(&out_of_range)), ErrorCode::InvalidParams);
    client.call(&Command::ChannelLevel { channel: ChannelRef::Number(8), level: 0.25 }).expect("level");
    wait_until("the level to follow", || (channel(&mut rig.client(), 8).level - 0.25).abs() < 0.02);
    rig.finish();
}

#[test]
fn mistakes_get_stable_error_codes() {
    let rig = rig();
    let mut client = rig.client();
    let mute = |channel: ChannelRef| Command::ChannelMute { channel, muted: true };
    assert_eq!(error_code(client.call(&mute(ChannelRef::Number(10)))), ErrorCode::UnknownChannel);
    assert_eq!(error_code(client.call(&mute(ChannelRef::Name("nobody".into())))), ErrorCode::UnknownChannel);
    assert_eq!(error_code(client.call(&Command::PadPress { bank: 9, pad: 1 })), ErrorCode::InvalidParams);
    assert_eq!(error_code(client.call(&Command::RecorderStop)), ErrorCode::WrongState);
    assert_eq!(
        error_code(client.call(&Command::ParamGet { name: "nothing.here".into() })),
        ErrorCode::UnknownParameter
    );
    assert_eq!(
        error_code(client.call(&Command::ParamSet { name: "console.device".into(), value: json!("x") })),
        ErrorCode::ReadOnly
    );
    let raw = Command::RawGet { path: vec![0], name: "x".into(), allow_unsafe: false };
    assert_eq!(error_code(client.call(&raw)), ErrorCode::NotAllowed);
    let raw = Command::RawGet { path: vec![0], name: "noSuchProperty".into(), allow_unsafe: true };
    assert_eq!(error_code(client.call(&raw)), ErrorCode::InvalidParams);
    rig.finish();
}

#[test]
fn what_leaves_the_application_is_checked_before_it_is_done() {
    use openstentor_app::api::types::Pick;
    let rig = rig();
    let mut client = rig.client();
    let obs = client.call(&Command::ObsState).expect("obs state");
    assert_eq!(obs["connected"], json!(false));
    assert!(obs["scenes"].as_array().is_some());
    assert_eq!(error_code(client.call(&Command::ObsScene { scene: "  ".into() })), ErrorCode::InvalidParams);
    let mixes = client.call(&Command::Mixes).expect("mixes");
    assert!(mixes["mixes"].as_array().is_some());
    let strip = |mix: Pick| Command::MixStrip {
        mix,
        channel: ChannelRef::Number(1),
        level_db: Some(-3.0),
        muted: None,
        in_mix: None,
    };
    assert_eq!(error_code(client.call(&strip(Pick::Name("no such mix".into())))), ErrorCode::InvalidParams);
    let nothing = Command::MixStrip {
        mix: Pick::Number(1),
        channel: ChannelRef::Number(1),
        level_db: None,
        muted: None,
        in_mix: None,
    };
    assert_eq!(error_code(client.call(&nothing)), ErrorCode::InvalidParams);
    let unknown = Command::LanOutput { name: "airplay".into(), on: true };
    assert_eq!(error_code(client.call(&unknown)), ErrorCode::InvalidParams);
    let api = rig.service.api();
    let network = Command::LanOutput { name: "vban-receive".into(), on: true };
    let refused = api.execute(network, None, Access::Network).expect_err("refused");
    assert_eq!(refused.code, ErrorCode::NotAllowed);
    rig.finish();
}

#[test]
fn named_parameters_read_and_write() {
    let rig = rig();
    let mut client = rig.client();
    client.call(&Command::ParamSet { name: "channel.2.mute".into(), value: json!(true) }).expect("set");
    wait_until("parameter to change", || {
        rig.client().call(&Command::ParamGet { name: "channel.2.mute".into() }).expect("get") == json!(true)
    });
    let bank = client.call(&Command::ParamGet { name: "pads.bank".into() }).expect("bank");
    assert_eq!(bank, json!(1));
    client.call(&Command::ParamSet { name: "pads.bank".into(), value: json!(3) }).expect("select bank");
    wait_until("bank 3", || {
        rig.client().call(&Command::ParamGet { name: "pads.bank".into() }).expect("get") == json!(3)
    });
    let list = client.call(&Command::ParamList).expect("list");
    assert!(list.as_array().is_some_and(|l| l.len() > 5));
    rig.finish();
}

#[test]
fn pads_and_banks() {
    let rig = rig();
    let mut client = rig.client();
    let pads = client.call(&Command::Pads).expect("pads");
    let first = pads.as_array().and_then(|p| p.first()).expect("the demo console has pads").clone();
    let (bank, pad) =
        (first["bank"].as_u64().expect("bank") as u8, first["pad"].as_u64().expect("pad") as u8);
    client.call(&Command::PadPress { bank, pad }).expect("press");
    client.call(&Command::BankStep { step: 1 }).expect("step");
    wait_until("the bank to change", || state(&mut rig.client()).pads.bank != u8::from(bank == 0));
    rig.finish();
}

#[test]
fn the_recorder_follows_commands() {
    let rig = rig();
    let mut client = rig.client();
    client.call(&Command::RecorderStart).expect("start");
    wait_until("recording", || state(&mut rig.client()).recorder.state == "recording");
    assert_eq!(error_code(client.call(&Command::RecorderStart)), ErrorCode::WrongState);
    client.call(&Command::RecorderStop).expect("stop");
    wait_until("idle", || state(&mut rig.client()).recorder.state == "idle");
    let recorder: RecorderInfo =
        serde_json::from_value(client.call(&Command::Recorder).expect("recorder")).expect("typed");
    assert_eq!(recorder.state, "idle");
    rig.finish();
}

#[test]
fn shows_are_saved_and_listed() {
    let rig = rig();
    let mut client = rig.client();
    let saved = client.call(&Command::ShowSave { include_credentials: false, output: None }).expect("save");
    let path = PathBuf::from(saved["path"].as_str().expect("local clients get the path"));
    assert!(path.starts_with(&rig.shows));
    assert!(path.exists());
    let list = client.call(&Command::Shows).expect("list");
    assert_eq!(list.as_array().map(Vec::len), Some(1));
    rig.finish();
}

#[test]
fn events_reach_subscribers() {
    let rig = rig();
    let stream = Stream::connect(&rig.path).expect("connect");
    let mut reader = lines(&stream);
    let mut writer = stream;
    let subscribe = json!({
        "jsonrpc": "2.0", "id": 1, "method": "events.subscribe",
        "params": { "topics": ["channel"], "channels": [3] }
    });
    writeln!(writer, "{subscribe}").expect("write");
    assert_eq!(read_json(&mut reader)["result"]["subscribed"], true);
    let mut other = rig.client();
    other.call(&Command::ChannelMute { channel: ChannelRef::Number(4), muted: true }).expect("mute 4");
    other.call(&Command::ChannelMute { channel: ChannelRef::Number(3), muted: true }).expect("mute 3");
    let event = read_json(&mut reader);
    assert_eq!(event["method"], "event");
    let event: Event = serde_json::from_value(event["params"].clone()).expect("typed event");
    assert!(matches!(event, Event::Channel(c) if c.channel == 3 && c.muted));
    rig.finish();
}

#[test]
fn meters_are_opt_in() {
    let rig = rig();
    let stream = Stream::connect(&rig.path).expect("connect");
    let mut reader = lines(&stream);
    let mut writer = stream;
    let params = SubscribeParams { topics: vec![Topic::Meters], channels: vec![], meters_hz: Some(5) };
    let request = json!({ "jsonrpc": "2.0", "id": 1, "method": "events.subscribe", "params": params });
    writeln!(writer, "{request}").expect("write");
    assert_eq!(read_json(&mut reader)["result"]["subscribed"], true);
    let event = read_json(&mut reader);
    assert_eq!(event["params"]["topic"], "meters");
    assert_eq!(event["params"]["channels"].as_array().map(Vec::len), Some(9));
    rig.finish();
}

#[test]
fn malformed_input_is_answered_not_fatal() {
    let rig = rig();
    let stream = Stream::connect(&rig.path).expect("connect");
    let mut reader = lines(&stream);
    let mut writer = stream;
    let mut ask = |text: &str| {
        writeln!(writer, "{text}").expect("write");
        read_json(&mut reader)
    };
    assert_eq!(ask("this is not json")["error"]["data"]["code"], "parse_error");
    assert_eq!(ask("[1, 2]")["error"]["data"]["code"], "invalid_request");
    assert_eq!(ask(r#"{"id": 1, "method": "state.get"}"#)["error"]["data"]["code"], "invalid_request");
    assert_eq!(
        ask(r#"{"jsonrpc": "2.0", "id": {}, "method": "state.get"}"#)["error"]["data"]["code"],
        "invalid_request"
    );
    let unknown = ask(r#"{"jsonrpc": "2.0", "id": 7, "method": "no.such"}"#);
    assert_eq!(unknown["id"], 7);
    assert_eq!(unknown["error"]["data"]["code"], "method_not_found");
    assert_eq!(unknown["error"]["code"], -32601);
    let bad = ask(r#"{"jsonrpc": "2.0", "id": 8, "method": "channel.mute", "params": {"channel": 1}}"#);
    assert_eq!(bad["error"]["data"]["code"], "invalid_params");
    let ok = ask(r#"{"jsonrpc": "2.0", "id": "abc", "method": "api.version"}"#);
    assert_eq!(ok["id"], "abc");
    assert_eq!(ok["result"]["api_version"], 1);
    rig.finish();
}

#[test]
fn notifications_get_no_answer() {
    let rig = rig();
    let stream = Stream::connect(&rig.path).expect("connect");
    let mut reader = lines(&stream);
    let mut writer = stream;
    writeln!(
        writer,
        r#"{{"jsonrpc": "2.0", "method": "channel.mute", "params": {{"channel": 5, "muted": true}}}}"#
    )
    .expect("write");
    writeln!(writer, r#"{{"jsonrpc": "2.0", "id": 2, "method": "api.version"}}"#).expect("write");
    assert_eq!(read_json(&mut reader)["id"], 2);
    wait_until("the notification to take effect", || channel(&mut rig.client(), 5).muted);
    rig.finish();
}

#[test]
fn an_oversized_request_is_refused_and_the_client_dropped() {
    let rig = rig();
    let stream = Stream::connect(&rig.path).expect("connect");
    let mut reader = lines(&stream);
    let mut writer = stream;
    let huge = vec![b'a'; socket::MAX_LINE + 10];
    let _ = writer.write_all(&huge);
    let _ = writer.write_all(b"\n");
    let answer = read_json(&mut reader);
    assert_eq!(answer["error"]["data"]["code"], "too_large");
    let mut rest = String::new();
    assert_eq!(reader.read_to_string(&mut rest).unwrap_or(0), 0);
    let mut healthy = rig.client();
    assert_eq!(state(&mut healthy).channels.len(), 9);
    rig.finish();
}

#[test]
fn the_socket_is_private_and_a_second_instance_is_redirected() {
    let rig = rig();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&rig.path).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    assert!(matches!(socket::bind(&rig.path), Err(BindError::AlreadyRunning)));
    assert!(socket::activate_existing(&rig.path).expect("activate"));
    assert!(rig.raised.load(Ordering::SeqCst));
    let nothing = channel_in(rig.shows.as_path(), "nobody");
    assert!(!socket::activate_existing(&nothing).expect("no one there"));
    rig.finish();
}

#[cfg(unix)]
#[test]
fn the_socket_file_goes_away_when_the_service_stops() {
    let rig = rig();
    let path = rig.path.clone();
    assert!(path.exists());
    rig.service.stop();
    assert!(!path.exists());
    rig.worker.stop();
}

fn masked_text(text: &str) -> Vec<u8> {
    let mask = [9u8, 8, 7, 6];
    let payload = text.as_bytes();
    let mut out = vec![0x81];
    if payload.len() < 126 {
        out.push(0x80 | payload.len() as u8);
    } else {
        out.push(0x80 | 126);
        out.extend((payload.len() as u16).to_be_bytes());
    }
    out.extend(mask);
    out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    out
}

fn server_text(stream: &mut TcpStream) -> String {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head).expect("frame header");
    assert_eq!(head[0], 0x81);
    let length = match head[1] {
        126 => {
            let mut b = [0u8; 2];
            stream.read_exact(&mut b).expect("length");
            usize::from(u16::from_be_bytes(b))
        }
        n => usize::from(n),
    };
    let mut payload = vec![0u8; length];
    stream.read_exact(&mut payload).expect("payload");
    String::from_utf8(payload).expect("text")
}

fn upgrade(addr: std::net::SocketAddr, target: &str, extra: &str) -> (TcpStream, String) {
    let mut stream = TcpStream::connect(addr).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
    write!(
        stream,
        "GET {target} HTTP/1.1\r\nHost: {addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n{extra}\r\n"
    )
    .expect("write");
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if stream.read(&mut byte).expect("read") == 0 {
            break;
        }
        head.push(byte[0]);
    }
    (stream, String::from_utf8_lossy(&head).into_owned())
}

#[test]
fn the_websocket_needs_the_token_and_a_local_origin() {
    let rig = rig();
    let policy = Policy { token: "0123456789abcdef".into(), origins: vec![] };
    let server =
        WebSocketServer::start("127.0.0.1:0".parse().expect("address"), rig.service.api().clone(), policy)
            .expect("start");
    let addr = server.addr();

    let (_, reply) = upgrade(addr, "/?token=wrong", "");
    assert!(reply.starts_with("HTTP/1.1 401"), "{reply}");
    let (_, reply) = upgrade(addr, "/?token=0123456789abcdef", "Origin: https://evil.example\r\n");
    assert!(reply.starts_with("HTTP/1.1 403"), "{reply}");

    let (mut stream, reply) = upgrade(addr, "/?token=0123456789abcdef", "Origin: http://localhost:8080\r\n");
    assert!(reply.starts_with("HTTP/1.1 101"), "{reply}");
    assert!(reply.contains("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="));
    stream.write_all(&masked_text(r#"{"jsonrpc":"2.0","id":1,"method":"state.get"}"#)).expect("send");
    let answer: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(answer["result"]["connection"]["state"], "demo");

    stream
        .write_all(&masked_text(
            r#"{"jsonrpc":"2.0","id":2,"method":"raw.get","params":{"path":[0],"name":"x","unsafe":true}}"#,
        ))
        .expect("send");
    let refused: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(refused["error"]["data"]["code"], "not_allowed");

    stream
        .write_all(&masked_text(
            r#"{"jsonrpc":"2.0","id":3,"method":"show.save","params":{"output":"/tmp"}}"#,
        ))
        .expect("send");
    let refused: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(refused["error"]["data"]["code"], "not_allowed");

    server.stop();
    rig.finish();
}

fn http(addr: std::net::SocketAddr, request: &str) -> String {
    let mut stream = TcpStream::connect(addr).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
    stream.write_all(request.as_bytes()).expect("write");
    let mut reply = String::new();
    let _ = stream.read_to_string(&mut reply);
    reply
}

#[test]
fn the_remote_page_pairs_a_phone_and_keeps_it_to_its_scope() {
    let rig = rig();
    let dir = tempfile::tempdir().expect("temp dir");
    let pairing = Arc::new(Pairing::load(dir.path().join("remote-devices")));
    let server = RemoteServer::start(
        "127.0.0.1:0".parse().expect("address"),
        rig.service.api().clone(),
        pairing.clone(),
    )
    .expect("start");
    let addr = server.addr();

    let page = http(addr, &format!("GET /remote HTTP/1.1\r\nHost: {addr}\r\n\r\n"));
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(page.contains("text/html") && page.contains("Content-Security-Policy"));
    assert!(page.contains("pad.hold"));
    let other = http(addr, &format!("GET /api-token HTTP/1.1\r\nHost: {addr}\r\n\r\n"));
    assert!(other.starts_with("HTTP/1.1 404"), "{other}");
    let rebound = http(addr, "GET /remote HTTP/1.1\r\nHost: evil.example.com\r\n\r\n");
    assert!(rebound.starts_with("HTTP/1.1 403"), "{rebound}");

    let (_, reply) = upgrade(addr, "/remote/ws?token=nope", "");
    assert!(reply.starts_with("HTTP/1.1 401"), "{reply}");

    let post = |code: &str| {
        let body = format!(r#"{{"code":"{code}"}}"#);
        http(
            addr,
            &format!(
                "POST /remote/pair HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            ),
        )
    };
    let code = pairing.code();
    let wrong = if code == "000000" { "000001" } else { "000000" };
    assert!(post(wrong).starts_with("HTTP/1.1 403"));
    let paired = post(&code);
    assert!(paired.starts_with("HTTP/1.1 200"), "{paired}");
    let token = paired.rsplit("\r\n\r\n").next().and_then(|b| serde_json::from_str::<Value>(b).ok());
    let token = token.and_then(|v| v["token"].as_str().map(str::to_string)).expect("token");

    let (mut stream, reply) =
        upgrade(addr, &format!("/remote/ws?token={token}"), &format!("Origin: http://{addr}\r\n"));
    assert!(reply.starts_with("HTTP/1.1 101"), "{reply}");
    stream.write_all(&masked_text(r#"{"jsonrpc":"2.0","id":1,"method":"state.get"}"#)).expect("send");
    let answer: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(answer["result"]["connection"]["state"], "demo");
    assert!(answer["result"]["pads"]["slots"][0].get("hold").is_some());
    for (id, method) in [
        (2, "raw.get"),
        (3, "param.set"),
        (4, "show.save"),
        (5, "pad.save"),
        (7, "obs.scene"),
        (8, "lan.output"),
        (9, "mix.strip"),
    ] {
        let line = format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{{}}}}"#);
        stream.write_all(&masked_text(&line)).expect("send");
        let refused: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
        assert_eq!(refused["error"]["data"]["code"], "not_allowed", "{method}");
    }
    stream
        .write_all(&masked_text(
            r#"{"jsonrpc":"2.0","id":6,"method":"channel.level","params":{"channel":1,"level":0.5}}"#,
        ))
        .expect("send");
    let refused: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(refused["error"]["data"]["code"], "not_allowed");

    pairing.forget_all().expect("forget");
    let (_, reply) = upgrade(addr, &format!("/remote/ws?token={token}"), "");
    assert!(reply.starts_with("HTTP/1.1 401"), "{reply}");
    server.stop();
    rig.finish();
}

#[test]
fn the_obs_dock_answers_only_to_its_own_key_and_keeps_to_its_scope() {
    let rig = rig();
    let dir = tempfile::tempdir().expect("temp dir");
    let dock = Arc::new(Dock::load(dir.path().join("obs-dock-key")).expect("dock"));
    let server = DockServer::start(0, rig.service.api().clone(), dock.clone()).expect("start");
    let addr = server.addr();
    assert!(addr.ip().is_loopback());
    let key = dock.secret();
    let get =
        |target: &str, host: &str| http(addr, &format!("GET {target} HTTP/1.1\r\nHost: {host}\r\n\r\n"));

    let page = get(&format!("/dock?key={key}"), &addr.to_string());
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(page.contains("text/html") && page.contains("Content-Security-Policy"));
    assert!(page.contains("frame-ancestors 'none'") && page.contains("Cache-Control: no-store"));
    assert!(page.contains("pad.hold") && page.contains("obs.scene"));
    assert!(!page.contains(&key), "the page is never served with the key");
    let by_name = get(&format!("/dock?key={key}"), &format!("localhost:{}", addr.port()));
    assert!(by_name.starts_with("HTTP/1.1 200"), "{by_name}");

    for target in ["/dock", "/dock?key=", "/dock?key=nope", "/dock/ws"] {
        let refused = get(target, &addr.to_string());
        assert!(refused.starts_with("HTTP/1.1 401"), "{target}: {refused}");
        assert!(!refused.contains("<html"), "{target}");
    }
    let rebound = get(&format!("/dock?key={key}"), "evil.example.com");
    assert!(rebound.starts_with("HTTP/1.1 403"), "{rebound}");
    let other_port = get(&format!("/dock?key={key}"), &format!("127.0.0.1:{}", addr.port().wrapping_add(1)));
    assert!(other_port.starts_with("HTTP/1.1 403"), "{other_port}");
    assert!(get("/api-token", &addr.to_string()).starts_with("HTTP/1.1 404"));

    let (_, reply) = upgrade(addr, "/dock/ws?key=nope", "");
    assert!(reply.starts_with("HTTP/1.1 401"), "{reply}");
    let (_, reply) = upgrade(addr, &format!("/dock/ws?key={key}"), "Origin: https://evil.example\r\n");
    assert!(reply.starts_with("HTTP/1.1 403"), "{reply}");

    let own = format!("Origin: http://{addr}\r\n");
    let (mut stream, reply) = upgrade(addr, &format!("/dock/ws?key={key}"), &own);
    assert!(reply.starts_with("HTTP/1.1 101"), "{reply}");
    stream.write_all(&masked_text(r#"{"jsonrpc":"2.0","id":1,"method":"state.get"}"#)).expect("send");
    let answer: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(answer["result"]["connection"]["state"], "demo");
    stream.write_all(&masked_text(r#"{"jsonrpc":"2.0","id":2,"method":"obs.state"}"#)).expect("send");
    let answer: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert!(answer["result"]["state"].is_string(), "{answer}");
    for (id, method) in [
        (3, "raw.get"),
        (4, "param.set"),
        (5, "streaming.start"),
        (6, "channel.level"),
        (7, "lan.output"),
        (8, "show.save"),
    ] {
        let line = format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{{}}}}"#);
        stream.write_all(&masked_text(&line)).expect("send");
        let refused: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
        assert_eq!(refused["error"]["data"]["code"], "not_allowed", "{method}");
    }
    stream
        .write_all(&masked_text(
            r#"{"jsonrpc":"2.0","id":9,"method":"events.subscribe","params":{"topics":["obs","streaming"]}}"#,
        ))
        .expect("send");
    let refused: Value = serde_json::from_str(&server_text(&mut stream)).expect("json");
    assert_eq!(refused["error"]["data"]["code"], "not_allowed");

    let renewed = dock.renew().expect("renew");
    loop {
        let mut byte = [0u8; 1];
        match stream.read(&mut byte) {
            Ok(0) => break,
            Ok(_) => continue,
            Err(e) => {
                assert!(
                    !matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut),
                    "the dock is still open after a new address"
                );
                break;
            }
        }
    }
    let (_, reply) = upgrade(addr, &format!("/dock/ws?key={key}"), "");
    assert!(reply.starts_with("HTTP/1.1 401"), "{reply}");
    let (_, reply) = upgrade(addr, &format!("/dock/ws?key={renewed}"), &own);
    assert!(reply.starts_with("HTTP/1.1 101"), "{reply}");

    server.stop();
    rig.finish();
}

#[test]
fn osc_commands_and_feedback() {
    let rig = rig();
    let server = OscServer::start(
        OscConfig { listen: "127.0.0.1:0".parse().expect("address"), feedback: None },
        rig.service.api().clone(),
    )
    .expect("start");
    let client = UdpSocket::bind("127.0.0.1:0").expect("bind");
    client.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
    let send = |address: &str, args: Vec<Arg>| {
        client.send_to(&osc::encode(&osc::Message::new(address, args)), server.addr()).expect("send");
    };

    send("/openstentor/channel/6/mute", vec![Arg::Int(1)]);
    wait_until("channel 6 to be muted", || channel(&mut rig.client(), 6).muted);

    send("/openstentor/sync", vec![]);
    let mut buffer = [0u8; 2048];
    let mut seen = Vec::new();
    while seen.len() < 20 {
        let (n, _) = client.recv_from(&mut buffer).expect("feedback");
        seen.extend(osc::parse_packet(&buffer[..n]).expect("packet"));
        if seen.iter().any(|m| m.address == "/openstentor/channel/6/mute" && m.args == vec![Arg::Int(1)]) {
            break;
        }
    }
    assert!(seen.iter().any(|m| m.address == "/openstentor/channel/6/mute" && m.args == vec![Arg::Int(1)]));

    send("/openstentor/channel/99/mute", vec![Arg::Int(1)]);
    loop {
        let (n, _) = client.recv_from(&mut buffer).expect("error message");
        let messages = osc::parse_packet(&buffer[..n]).expect("packet");
        if messages.iter().any(|m| m.address == "/openstentor/error") {
            break;
        }
    }
    server.stop();
    rig.finish();
}

#[test]
fn the_hub_keeps_the_latest_state_for_late_clients() {
    let rig = rig();
    let snap = rig.hub.snapshot();
    assert!(snap.state.tree.is_some());
    assert_eq!(snap.state.strips.len(), 9);
    rig.finish();
}

#[test]
fn two_consoles_are_told_apart_by_every_request() {
    let rig = rig_of(&[Source::Demo, Source::DemoDuo]);
    let mut client = rig.client();
    let list = client.call(&Command::Consoles).expect("consoles");
    assert_eq!(list[0]["name"], "RØDECaster Pro II");
    assert_eq!((&list[1]["name"], &list[1]["shown"]), (&json!("RØDECaster Duo"), &json!(false)));
    let key = list[1]["key"].as_str().expect("the local socket gets the keys").to_string();

    let mute = Command::ChannelMute { channel: ChannelRef::Number(2), muted: true };
    let muted = |console: Option<&str>| {
        let state = rig.client().call_on(console, &Command::State).expect("state");
        state["channels"][1]["muted"] == json!(true)
    };
    let before = muted(None);
    client.call_on(Some("rødecaster duo"), &mute).expect("mute the duo");
    wait_until("the duo to be muted", || muted(Some(&key)));
    assert_eq!(muted(None), before, "the console shown was left alone");

    assert_eq!(error_code(client.call(&Command::RecorderStart)), ErrorCode::AmbiguousConsole);
    assert_eq!(error_code(client.call_on(Some("nobody"), &mute)), ErrorCode::UnknownConsole);
    client.call_on(Some("2"), &Command::RecorderStart).expect("named, so allowed");
    let recording = |console: &str| {
        let state = rig.client().call_on(Some(console), &Command::Recorder).expect("recorder");
        state["state"] == json!("recording")
    };
    wait_until("the duo to record", || recording("2"));
    assert!(!recording("1"));
    rig.finish();
}

#[test]
fn osc_names_a_console_in_the_address() {
    let rig = rig_of(&[Source::Demo, Source::DemoDuo]);
    let server = OscServer::start(
        OscConfig { listen: "127.0.0.1:0".parse().expect("address"), feedback: None },
        rig.service.api().clone(),
    )
    .expect("start");
    let client = UdpSocket::bind("127.0.0.1:0").expect("bind");
    client.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
    let address = "/openstentor/console/rødecaster-duo/channel/3/mute";
    let message = osc::Message::new(address, vec![Arg::Int(1)]);
    client.send_to(&osc::encode(&message), server.addr()).expect("send");
    let mut buffer = [0u8; 2048];
    loop {
        let (n, _) = client.recv_from(&mut buffer).expect("feedback");
        let messages = osc::parse_packet(&buffer[..n]).expect("packet");
        assert!(
            messages.iter().all(|m| m.address != "/openstentor/channel/3/mute"),
            "not from the one shown"
        );
        if messages.iter().any(|m| m.address == address && m.args == vec![Arg::Int(1)]) {
            break;
        }
    }
    server.stop();
    rig.finish();
}

/// Whether channel 3 of the console called `console` is muted.
fn third_muted(rig: &Rig, console: &str) -> bool {
    let state = rig.client().call_on(Some(console), &Command::State).expect("state");
    state["channels"][2]["muted"] == json!(true)
}

#[test]
fn a_command_line_that_reads_then_writes_stays_on_the_console_it_read() {
    let rig = rig_of(&[Source::Demo, Source::DemoDuo]);
    let roster = rig.service.api().roster().clone();
    let keys: Vec<String> =
        roster.entries().iter().map(|e| e.remote.seat().key().expect("a key").to_hex()).collect();
    let mut client = rig.client();
    let pinned = client.shown_console().expect("consoles").expect("one is shown");
    assert_eq!(pinned, keys[0]);
    let was = third_muted(&rig, &pinned);
    let other = third_muted(&rig, &keys[1]);

    roster.show(roster.entries()[1].remote.id());
    let toggle = Command::ChannelMute { channel: ChannelRef::Number(3), muted: !was };
    client.call_on(Some(&pinned), &toggle).expect("toggle");
    wait_until("the console read to change", || third_muted(&rig, &keys[0]) != was);
    assert_eq!(third_muted(&rig, &keys[1]), other, "the console shown meanwhile was left alone");
    rig.finish();
}

#[test]
fn a_shortcut_acts_on_the_console_it_was_pressed_for_even_after_a_switch() {
    let rig = rig_of(&[Source::Demo, Source::DemoDuo]);
    let api = rig.service.api().clone();
    let roster = api.roster().clone();
    let keys: Vec<String> =
        roster.entries().iter().map(|e| e.remote.seat().key().expect("a key").to_hex()).collect();
    let first = roster.entries()[0].remote.id();
    let (was, other) = (third_muted(&rig, &keys[0]), third_muted(&rig, &keys[1]));

    roster.show(roster.entries()[1].remote.id());
    let toggle = Command::ChannelMute { channel: ChannelRef::Number(3), muted: !was };
    api.execute_at(first, toggle, Access::Local).expect("toggle");
    wait_until("the first console to change", || third_muted(&rig, &keys[0]) != was);
    assert_eq!(third_muted(&rig, &keys[1]), other, "the console shown meanwhile was left alone");

    let refused = api.execute_at(first, Command::RecorderStart, Access::Local);
    assert_eq!(error_code(refused), ErrorCode::AmbiguousConsole, "the recorder still needs a name");
    rig.finish();
}
