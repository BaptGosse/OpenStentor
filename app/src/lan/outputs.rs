//! The outputs: each protocol of the sharing as an [`Output`] that follows the settings.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread;

use openstentor_computer::PlaybackChannel;
use openstentor_i18n::tr;

use super::access::{Access, Secrets, is_local, parse_list, user_name_is_valid};
use super::announce::{self, Announcement};
use super::bus::ChannelSet;
use super::ffmpeg::{self, Codec, Format};
use super::http::{self, Config, FfmpegEngine, Hub, Server, WavEngine};
use super::ndi;
use super::rtp;
use super::rtsp;
use super::vban::Format as Bits;
use super::vban_receive::{self, Receiving};
use super::vban_send::{self, Sending};
use super::{Context, LISTEN_PORT, LanPrefs, Output, State};
use crate::capture::source_label;

/// The encode the HTTP stream makes: the quality of the simple mode, or the codec settings.
pub fn http_format(p: &LanPrefs) -> Format {
    match p.http_quality.as_str() {
        "normal" => Format { codec: Codec::Mp3, kbps: 128, vbr: false, rate: 48_000, channels: 2 },
        "high" => Format { codec: Codec::Mp3, kbps: 320, vbr: false, rate: 48_000, channels: 2 },
        "lossless" => Format { codec: Codec::Flac, kbps: 0, vbr: false, rate: 48_000, channels: 2 },
        _ => Format {
            codec: Codec::from_slug(&p.http_codec),
            kbps: p.http_kbps,
            vbr: p.http_vbr,
            rate: p.http_rate,
            channels: usize::from(p.http_channels),
        },
    }
}

/// The user name and the password hash of the sharing, when both are there and usable.
fn login_of(secrets: &Secrets) -> Result<Option<(String, String)>, String> {
    if secrets.user.is_empty() || !secrets.has_password() {
        return Err(tr!("Choose a user name and a password first"));
    }
    if !user_name_is_valid(&secrets.user) {
        return Err(tr!("The user name cannot contain a colon"));
    }
    Ok(Some((secrets.user.clone(), secrets.password_hash.clone())))
}

/// The rules of who may listen to the HTTP stream.
pub fn http_access(p: &LanPrefs, secrets: &Secrets) -> Result<Access, String> {
    let allow = parse_list(&p.http_allow)?;
    let key = if p.http_private {
        if secrets.key.is_empty() {
            return Err(tr!("The private link has no key yet: turn it off and on again"));
        }
        Some(secrets.key.clone())
    } else {
        None
    };
    let login = if p.http_login { login_of(secrets)? } else { None };
    Ok(Access { allow, key, login })
}

fn clean_path(path: &str) -> String {
    clean_with(path, "listen")
}

fn clean_with(path: &str, fallback: &str) -> String {
    let kept: String = path
        .trim()
        .trim_matches('/')
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    if kept.is_empty() { fallback.into() } else { kept }
}

type EngineKey = (Format, String, Option<std::path::PathBuf>);

/// The HTTP stream.
#[derive(Default)]
pub struct Http {
    hub: Option<Arc<Hub>>,
    server: Option<(u16, Server)>,
    engine: Option<EngineKey>,
    announcement: Option<((String, u16, String), Announcement)>,
    note: Option<String>,
    address: String,
    sdp_url: String,
    who: String,
}

impl Http {
    fn shut(&mut self) {
        if let Some((_, server)) = self.server.take() {
            server.stop();
        }
        self.announcement = None;
        self.hub = None;
        self.engine = None;
        self.note = None;
        self.address.clear();
        self.sdp_url.clear();
        LISTEN_PORT.store(0, Ordering::Relaxed);
    }
}

impl Output for Http {
    fn id(&self) -> &'static str {
        "http"
    }

    fn apply(&mut self, p: &LanPrefs, ctx: &Context) -> Result<(), String> {
        if !p.http_on {
            self.shut();
            return Ok(());
        }
        let format = http_format(p);
        if let Err(why) = ffmpeg::check(ctx.ffmpeg.as_deref(), format.codec) {
            self.shut();
            return Err(why);
        }
        let access = match http_access(p, &ctx.secrets) {
            Ok(a) => a,
            Err(why) => {
                self.shut();
                return Err(why);
            }
        };
        let path = clean_path(&p.http_path);
        let config = Config {
            name: if p.http_name.trim().is_empty() {
                "OpenStentor".into()
            } else {
                p.http_name.trim().into()
            },
            description: p.http_description.trim().into(),
            path: path.clone(),
            kbps: format.codec.bitrates().map(|_| format.kbps),
            access: access.clone(),
        };
        let set = ChannelSet::from_slug(&p.http_set);
        let bus = ctx.buses.bus(&set);
        let key: EngineKey = (format.clone(), set.slug(), ctx.ffmpeg.clone());
        let max = p.http_max.clamp(1, 64) as usize;
        let make = || -> Arc<dyn http::Engine> {
            match (&ctx.ffmpeg, format.codec) {
                (Some(ffmpeg), codec) if codec != Codec::Wav => Arc::new(FfmpegEngine {
                    ffmpeg: ffmpeg.clone(),
                    format: format.clone(),
                    bus: bus.clone(),
                }),
                _ => Arc::new(WavEngine { bus: bus.clone() }),
            }
        };
        if let Some(hub) = &self.hub {
            hub.set_max(max);
            if self.engine.as_ref() != Some(&key) {
                self.engine = Some(key);
                hub.set_engine(make())?;
            }
        } else {
            self.hub = Some(Hub::new(make(), max));
            self.engine = Some(key);
        }
        let Some(hub) = self.hub.clone() else { return Ok(()) };
        if self.server.as_ref().is_some_and(|(port, _)| *port != p.http_port)
            && let Some((_, server)) = self.server.take()
        {
            server.stop();
        }
        match &self.server {
            Some((_, server)) => server.set_config(config),
            None => {
                let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), p.http_port);
                match Server::start(addr, hub, config, ctx.failures.clone(), ctx.sdp.clone()) {
                    Ok(server) => self.server = Some((p.http_port, server)),
                    Err(_) => {
                        self.shut();
                        return Err(tr!(
                            "The port {port} is already used or not allowed",
                            port = p.http_port
                        ));
                    }
                }
            }
        }
        self.who = access.who();
        let host = ctx.ip.map_or_else(|| ctx.host.clone(), |ip| ip.to_string());
        self.address = http::stream_url(&format!("{host}:{}", p.http_port), &path, access.key.as_deref());
        self.sdp_url = if p.rtp_on {
            format!(
                "http://{host}:{}{}{}",
                p.http_port,
                http::SDP_PATH,
                http::key_suffix(access.key.as_deref())
            )
        } else {
            String::new()
        };
        LISTEN_PORT.store(
            if access.key.is_some() || access.login.is_some() || !access.allow.is_empty() {
                0
            } else {
                p.http_port
            },
            Ordering::Relaxed,
        );
        let wanted = (
            if p.http_mdns.trim().is_empty() {
                announce::default_name(&ctx.host)
            } else {
                p.http_mdns.trim().into()
            },
            p.http_port,
            path,
        );
        self.note = None;
        if access.key.is_some() {
            self.announcement = None;
            self.note =
                Some(tr!("Not announced on the network: the private link would show in the announcement"));
        } else if self.announcement.as_ref().map(|(k, _)| k) != Some(&wanted) {
            self.announcement = None;
            match announce::publish(&wanted.0, wanted.1, &wanted.2) {
                Ok(a) => self.announcement = Some((wanted, a)),
                Err(why) => self.note = Some(why),
            }
        }
        Ok(())
    }

    fn state(&self) -> State {
        let hub = self.hub.as_ref();
        State {
            running: self.server.is_some(),
            text: hub.and_then(|h| h.problem()).unwrap_or_default(),
            note: self.note.clone().unwrap_or_default(),
            address: self.address.clone(),
            sdp_url: self.sdp_url.clone(),
            who: self.who.clone(),
            count: hub.map_or(0, |h| h.listeners() as u64),
            ..State::default()
        }
    }

    fn stop(&mut self) {
        self.shut();
    }
}

/// RTP announced by SAP.
#[derive(Default)]
pub struct Rtp {
    sending: Option<(String, rtp::Sending)>,
    published: Option<rtp::Published>,
    address: String,
    who: String,
}

impl Rtp {
    fn publish(&self) {
        if let Some(slot) = &self.published {
            *slot.lock().unwrap_or_else(|e| e.into_inner()) =
                self.sending.as_ref().map(|(_, s)| s.sdp.clone());
        }
    }
}

impl Output for Rtp {
    fn id(&self) -> &'static str {
        "rtp"
    }

    fn apply(&mut self, p: &LanPrefs, ctx: &Context) -> Result<(), String> {
        self.published = Some(ctx.sdp.clone());
        if !p.rtp_on {
            self.sending = None;
            self.publish();
            return Ok(());
        }
        let origin = ctx.ip.ok_or_else(|| tr!("No network address was found for this computer"))?;
        let unicast = !p.rtp_dest.trim().is_empty();
        let destination = if unicast {
            match vban_send::destination(&p.rtp_dest, p.rtp_port)?.ip() {
                IpAddr::V4(ip) => ip,
                IpAddr::V6(_) => return Err(tr!("Only IPv4 addresses are handled here")),
            }
        } else {
            p.rtp_group
                .trim()
                .parse::<Ipv4Addr>()
                .ok()
                .filter(|ip| ip.is_multicast())
                .ok_or_else(|| tr!("The group must be a multicast address such as 239.255.74.1"))?
        };
        if !(1..=16).contains(&p.rtp_ttl) {
            return Err(tr!("The reach (TTL) is a number from 1 to 16"));
        }
        if !(1..=40).contains(&p.rtp_ptime) {
            return Err(tr!("The packet time is from 1 to 40 ms"));
        }
        let set = ChannelSet::from_slug(&p.rtp_set);
        let key = format!(
            "{destination}|{}|{}|{}|{}|{}|{origin}",
            p.rtp_port,
            p.rtp_ttl,
            p.rtp_ptime,
            p.rtp_name,
            set.slug()
        );
        if self.sending.as_ref().map(|(k, _)| k) != Some(&key) {
            self.sending = None;
            let mut id = [0u8; 8];
            crate::platform::random(&mut id).map_err(|e| e.to_string())?;
            let plan = rtp::Plan {
                name: if p.rtp_name.trim().is_empty() {
                    "OpenStentor".into()
                } else {
                    p.rtp_name.trim().into()
                },
                destination,
                port: p.rtp_port,
                ttl: p.rtp_ttl,
                ptime_ms: p.rtp_ptime,
                origin,
                channel_names: set.0.iter().map(|s| source_label(*s)).collect(),
            };
            let sending = rtp::start(&ctx.buses.bus(&set), plan, u64::from_le_bytes(id))?;
            self.sending = Some((key, sending));
        }
        self.publish();
        self.address = format!("{destination}:{}", p.rtp_port);
        self.who = if unicast {
            tr!("Only {address}", address = destination)
        } else {
            tr!("Anyone on your network: a multicast stream cannot be protected")
        };
        Ok(())
    }

    fn state(&self) -> State {
        State {
            running: self.sending.is_some(),
            address: self.address.clone(),
            who: self.who.clone(),
            count: self.sending.as_ref().map_or(0, |(_, s)| s.counters.packets.load(Ordering::Relaxed)),
            ..State::default()
        }
    }

    fn stop(&mut self) {
        self.sending = None;
        self.publish();
    }
}

/// The rules of who may open the RTSP stream: the list of addresses and the user name and password.
pub fn rtsp_access(p: &LanPrefs, secrets: &Secrets) -> Result<Access, String> {
    let allow = parse_list(&p.rtsp_allow)?;
    let login = if p.rtsp_login { login_of(secrets)? } else { None };
    Ok(Access { allow, key: None, login })
}

/// The RTSP server.
#[derive(Default)]
pub struct Rtsp {
    running: Option<(String, rtsp::Server)>,
    address: String,
    who: String,
}

impl Rtsp {
    fn shut(&mut self) {
        if let Some((_, server)) = self.running.take() {
            server.stop();
        }
        self.address.clear();
    }
}

impl Output for Rtsp {
    fn id(&self) -> &'static str {
        "rtsp"
    }

    fn apply(&mut self, p: &LanPrefs, ctx: &Context) -> Result<(), String> {
        if !p.rtsp_on {
            self.shut();
            return Ok(());
        }
        let access = match rtsp_access(p, &ctx.secrets) {
            Ok(a) => a,
            Err(why) => {
                self.shut();
                return Err(why);
            }
        };
        let path = clean_with(&p.rtsp_path, rtsp::DEFAULT_PATH);
        let set = ChannelSet::from_slug(&p.rtsp_set);
        let bits = if p.rtsp_bits == 24 { 24 } else { 16 };
        let config = rtsp::Config {
            name: if p.rtsp_name.trim().is_empty() {
                "OpenStentor".into()
            } else {
                p.rtsp_name.trim().into()
            },
            path: path.clone(),
            access: access.clone(),
            max: p.rtsp_max.clamp(1, 64) as usize,
            channel_names: set.0.iter().map(|s| source_label(*s)).collect(),
        };
        let key = format!("{}|{}|{bits}|{}", p.rtsp_port, set.slug(), p.rtsp_ptime);
        if self.running.as_ref().is_some_and(|(k, _)| *k != key) {
            self.shut();
        }
        match &self.running {
            Some((_, server)) => server.set_config(config),
            None => {
                let hub =
                    rtsp::Hub::new(ctx.buses.bus(&set), bits, p.rtsp_ptime).map_err(|e| e.to_string())?;
                let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), p.rtsp_port);
                let server = rtsp::Server::start(addr, hub, config, ctx.failures.clone())
                    .map_err(|_| tr!("The port {port} is already used or not allowed", port = p.rtsp_port))?;
                self.running = Some((key, server));
            }
        }
        self.who = access.who();
        let host = ctx.ip.map_or_else(|| ctx.host.clone(), |ip| ip.to_string());
        self.address = format!("rtsp://{host}:{}/{path}", p.rtsp_port);
        Ok(())
    }

    fn state(&self) -> State {
        State {
            running: self.running.is_some(),
            address: self.address.clone(),
            who: self.who.clone(),
            count: self.running.as_ref().map_or(0, |(_, s)| s.hub().playing() as u64),
            ..State::default()
        }
    }

    fn stop(&mut self) {
        self.shut();
    }
}

/// Where the start of NDI is: looking for GStreamer, running, or failed.
enum Launch {
    Starting,
    Running(ndi::Sender),
    Failed(String),
}

type Slot = Arc<Mutex<Launch>>;

/// What the page shows of an NDI start: whether it runs, and what is going on or wrong.
fn describe(launch: &Launch) -> (bool, String) {
    match launch {
        Launch::Starting => (true, tr!("Looking for GStreamer and the NDI plugin")),
        Launch::Failed(why) => (false, why.clone()),
        Launch::Running(sender) => {
            let problem = sender.problem();
            (problem.is_none(), problem.unwrap_or_default())
        }
    }
}

/// Looks for GStreamer and its NDI plugin and starts the sender. It runs programs and waits for
/// them, so it is not done on the thread of the interface.
fn start_ndi(bus: &Arc<super::bus::Bus>, name: &str) -> Result<ndi::Sender, String> {
    let tools = ndi::find_tools();
    let support =
        ndi::detect(tools.is_some(), &|element| tools.as_ref().and_then(|t| ndi::inspect(t, element)));
    let (ndi::Support::Ready(mode), Some(tools)) = (support, tools) else {
        return Err(support.problem().unwrap_or_default());
    };
    let sub = bus.subscribe()?;
    let args = ndi::launch_args(mode, name, bus.width());
    ndi::Sender::start(&tools.launch, args, sub)
}

/// NDI audio through GStreamer, when it and its NDI plugin are installed.
#[derive(Default)]
pub struct Ndi {
    sending: Option<(String, Slot)>,
    name: String,
}

impl Output for Ndi {
    fn id(&self) -> &'static str {
        "ndi"
    }

    fn apply(&mut self, p: &LanPrefs, ctx: &Context) -> Result<(), String> {
        if !p.ndi_on {
            self.sending = None;
            return Ok(());
        }
        let set = ChannelSet::from_slug(&p.ndi_set);
        let name = ndi::clean_name(&p.ndi_name);
        let key = format!("{}|{name}", set.slug());
        if self.sending.as_ref().map(|(k, _)| k) == Some(&key) {
            return Ok(());
        }
        self.sending = None;
        let slot: Slot = Arc::new(Mutex::new(Launch::Starting));
        let (job, bus, source) = (slot.clone(), ctx.buses.bus(&set), name.clone());
        thread::spawn(move || {
            let launch = match start_ndi(&bus, &source) {
                Ok(sender) => Launch::Running(sender),
                Err(why) => Launch::Failed(why),
            };
            *job.lock().unwrap_or_else(|e| e.into_inner()) = launch;
        });
        self.sending = Some((key, slot));
        self.name = format!("{} ({name})", ctx.host);
        Ok(())
    }

    fn state(&self) -> State {
        let (running, text, listed, starting) = match &self.sending {
            None => (false, String::new(), false, false),
            Some((_, slot)) => {
                let launch = slot.lock().unwrap_or_else(|e| e.into_inner());
                let (running, text) = describe(&launch);
                let starting = matches!(&*launch, Launch::Starting);
                (running, text, !matches!(&*launch, Launch::Failed(_)), starting)
            }
        };
        State {
            running,
            text,
            starting,
            address: if listed { self.name.clone() } else { String::new() },
            who: tr!("Anyone on your network: NDI cannot be protected here"),
            ..State::default()
        }
    }

    fn stop(&mut self) {
        self.sending = None;
    }
}

/// The intercom, sending.
#[derive(Default)]
pub struct VbanSend {
    sending: Option<(String, Sending)>,
    address: String,
}

impl Output for VbanSend {
    fn id(&self) -> &'static str {
        "vban-send"
    }

    fn apply(&mut self, p: &LanPrefs, ctx: &Context) -> Result<(), String> {
        if !p.vban_send_on {
            self.sending = None;
            return Ok(());
        }
        let to = vban_send::destination(&p.vban_dest, p.vban_port)?;
        let format = if p.vban_bits == 24 { Bits::I24 } else { Bits::I16 };
        let set = ChannelSet::from_slug(&p.vban_set);
        let key = format!("{to}|{}|{}|{}|{}", p.vban_name, set.slug(), p.vban_bits, p.vban_frame);
        let finished = self
            .sending
            .as_ref()
            .is_some_and(|(_, s)| s.stats.problem.lock().unwrap_or_else(|e| e.into_inner()).is_some());
        if finished || self.sending.as_ref().map(|(k, _)| k) != Some(&key) {
            self.sending = None;
            let plan =
                vban_send::Plan { to, name: p.vban_name.clone(), format, frame: p.vban_frame as usize };
            self.sending = Some((key, vban_send::start(&ctx.buses.bus(&set), plan)?));
        }
        self.address = to.to_string();
        Ok(())
    }

    fn state(&self) -> State {
        let problem = self
            .sending
            .as_ref()
            .and_then(|(_, s)| s.stats.problem.lock().unwrap_or_else(|e| e.into_inner()).clone());
        State {
            running: self.sending.is_some() && problem.is_none(),
            text: problem.unwrap_or_default(),
            address: self.address.clone(),
            who: tr!("Only {address}", address = self.address),
            count: self.sending.as_ref().map_or(0, |(_, s)| s.stats.packets.load(Ordering::Relaxed)),
            ..State::default()
        }
    }

    fn stop(&mut self) {
        self.sending = None;
    }
}

/// The intercom, receiving.
#[derive(Default)]
pub struct VbanReceive {
    receiving: Option<(String, Receiving)>,
    who: String,
}

/// The addresses a stream is listened to from: the list, or the single address typed as the
/// destination of the intercom.
pub fn receive_allow(p: &LanPrefs) -> Result<Vec<super::access::Net>, String> {
    let listed = parse_list(&p.vban_recv_from)?;
    if !listed.is_empty() {
        return Ok(listed);
    }
    p.vban_dest
        .trim()
        .parse::<IpAddr>()
        .ok()
        .filter(|ip| is_local(*ip))
        .and_then(|ip| super::access::Net::parse(&ip.to_string()))
        .map(|n| vec![n])
        .ok_or_else(|| tr!("Type the address of the computer that sends the intercom"))
}

impl Output for VbanReceive {
    fn id(&self) -> &'static str {
        "vban-receive"
    }

    fn apply(&mut self, p: &LanPrefs, _ctx: &Context) -> Result<(), String> {
        if !p.vban_recv_on {
            self.receiving = None;
            return Ok(());
        }
        let allow = receive_allow(p)?;
        if p.vban_recv_name.trim().is_empty() {
            return Err(tr!("Type the name of the stream to listen to"));
        }
        let channel = PlaybackChannel::from_slug(&p.vban_recv_channel).unwrap_or(PlaybackChannel::Chat);
        let key = format!(
            "{}|{}|{}|{:?}|{}",
            p.vban_port,
            p.vban_recv_name,
            channel.slug(),
            allow,
            p.vban_jitter_ms
        );
        if self.receiving.as_ref().map(|(k, _)| k) != Some(&key) {
            self.receiving = None;
            let plan = vban_receive::Plan {
                port: p.vban_port,
                name: p.vban_recv_name.clone(),
                channel,
                allow,
                jitter_ms: p.vban_jitter_ms,
            };
            self.receiving = Some((key, vban_receive::start(plan)?));
        }
        self.who = tr!("Only these addresses");
        Ok(())
    }

    fn state(&self) -> State {
        let Some((_, r)) = &self.receiving else { return State::default() };
        let level = r.stats.level_db();
        State {
            running: true,
            text: r.stats.problem.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default(),
            who: self.who.clone(),
            count: r.stats.packets.load(Ordering::Relaxed),
            level: level.is_finite().then_some(level),
            ..State::default()
        }
    }

    fn stop(&mut self) {
        self.receiving = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secrets() -> Secrets {
        let mut s = Secrets {
            key: "0123456789abcdef0123456789abcdef".into(),
            user: "ana".into(),
            ..Secrets::default()
        };
        s.set_password("pw").expect("password");
        s
    }

    #[test]
    fn the_three_qualities_are_what_they_say() {
        let mut p = LanPrefs::default();
        let normal = http_format(&p);
        assert_eq!((normal.codec, normal.kbps), (Codec::Mp3, 128));
        p.http_quality = "high".into();
        assert_eq!(http_format(&p).kbps, 320);
        p.http_quality = "lossless".into();
        assert_eq!(http_format(&p).codec, Codec::Flac);
        p.http_quality = "custom".into();
        p.http_codec = "opus".into();
        p.http_kbps = 96;
        p.http_channels = 0;
        let f = http_format(&p);
        assert_eq!((f.codec, f.kbps, f.channels), (Codec::Opus, 96, 0));
    }

    #[test]
    fn who_may_listen_follows_the_settings() {
        let mut p = LanPrefs::default();
        let open = http_access(&p, &secrets()).expect("access");
        assert_eq!(open.who(), "Anyone on your network");
        p.http_private = true;
        assert_eq!(
            http_access(&p, &secrets()).expect("access").key.as_deref(),
            Some("0123456789abcdef0123456789abcdef")
        );
        assert!(http_access(&p, &Secrets::default()).is_err());
        p.http_private = false;
        p.http_login = true;
        assert!(http_access(&p, &secrets()).expect("access").login.is_some());
        assert!(http_access(&p, &Secrets::default()).is_err());
        p.http_login = false;
        p.http_allow = "192.168.1.0/24".into();
        assert_eq!(http_access(&p, &secrets()).expect("access").who(), "Only these addresses");
        p.http_allow = "nonsense".into();
        assert!(http_access(&p, &secrets()).is_err());
    }

    #[test]
    fn the_rtsp_stream_is_protected_like_the_others_and_never_by_a_link() {
        let mut p = LanPrefs::default();
        assert_eq!(rtsp_access(&p, &secrets()).expect("access"), Access::default());
        p.rtsp_login = true;
        let access = rtsp_access(&p, &secrets()).expect("access");
        assert!(access.login.is_some() && access.key.is_none());
        assert!(rtsp_access(&p, &Secrets::default()).is_err());
        p.rtsp_login = false;
        p.rtsp_allow = "192.168.1.0/24".into();
        assert_eq!(rtsp_access(&p, &secrets()).expect("access").who(), "Only these addresses");
        p.rtsp_allow = "nonsense".into();
        assert!(rtsp_access(&p, &secrets()).is_err());
    }

    #[test]
    fn the_page_is_told_what_ndi_is_doing_while_it_looks_for_gstreamer() {
        let (running, text) = describe(&Launch::Starting);
        assert!(running && !text.is_empty());
        assert_eq!(
            describe(&Launch::Failed("GStreamer is missing".into())),
            (false, "GStreamer is missing".into())
        );
    }

    #[test]
    fn turning_ndi_on_does_not_wait_for_the_detection() {
        use crate::lan::bus::Buses;
        use crate::lan::bus::tests::Fake;
        let mut output = Ndi::default();
        let ctx = Context {
            buses: Arc::new(Buses::new(Arc::new(Fake { opened: std::sync::atomic::AtomicUsize::new(0) }))),
            ffmpeg: None,
            secrets: Secrets::default(),
            host: "desk".into(),
            ip: None,
            failures: Arc::default(),
            sdp: Arc::default(),
        };
        let p = LanPrefs { ndi_on: true, ..LanPrefs::default() };
        let started = std::time::Instant::now();
        assert_eq!(output.apply(&p, &ctx), Ok(()));
        assert!(started.elapsed() < std::time::Duration::from_millis(500));
        assert!(output.state().running || !output.state().text.is_empty());
        output.stop();
        assert!(!output.state().running);
    }

    #[test]
    fn a_login_needs_a_user_name_that_can_be_typed_in_a_header() {
        let mut p = LanPrefs { http_login: true, rtsp_login: true, ..LanPrefs::default() };
        let mut colon = secrets();
        colon.user = "ana:b".into();
        assert!(http_access(&p, &colon).is_err());
        assert!(rtsp_access(&p, &colon).is_err());
        assert!(http_access(&p, &secrets()).is_ok() && rtsp_access(&p, &secrets()).is_ok());
        p.http_login = false;
        p.rtsp_login = false;
        assert!(http_access(&p, &colon).is_ok());
    }

    #[test]
    fn the_rtsp_path_has_its_own_default() {
        assert_eq!(clean_with("", rtsp::DEFAULT_PATH), "mix");
        assert_eq!(clean_with("/studio/", rtsp::DEFAULT_PATH), "studio");
    }

    #[test]
    fn the_stream_path_is_cleaned() {
        assert_eq!(clean_path("/mix/"), "mix");
        assert_eq!(clean_path("a b?c"), "abc");
        assert_eq!(clean_path(""), "listen");
    }

    #[test]
    fn the_intercom_listens_to_the_typed_address_by_default() {
        let mut p = LanPrefs::default();
        assert!(receive_allow(&p).is_err());
        p.vban_dest = "192.168.1.30".into();
        assert_eq!(receive_allow(&p).expect("allow").len(), 1);
        p.vban_dest = "8.8.8.8".into();
        assert!(receive_allow(&p).is_err());
        p.vban_recv_from = "192.168.1.0/24, 10.0.0.2".into();
        assert_eq!(receive_allow(&p).expect("allow").len(), 2);
    }
}
