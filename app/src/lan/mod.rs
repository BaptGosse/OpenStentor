//! Sharing the console's sound on the local network.
//!
//! One capture of the console ([`bus`]) feeds any number of outputs at once, each one a protocol
//! in its own module and a small entry in [`outputs`]: an HTTP stream that anything plays
//! ([`http`]), RTP announced by SAP ([`rtp`]), an RTSP server ([`rtsp`]), NDI audio through
//! GStreamer ([`ndi`]), and the VBAN intercom both ways ([`vban_send`], [`vban_receive`]). Everything is off until turned on, listens on the local network only when
//! on, never sends to the internet and writes nothing to the console. Adding an output is adding
//! a module and one line in [`Lan::new`].

pub mod access;
pub mod announce;
pub mod bus;
pub mod ffmpeg;
pub mod http;
pub mod jitter;
pub mod names;
pub mod ndi;
pub mod outputs;
pub mod playback;
pub mod rows;
pub mod rtp;
pub mod rtsp;
pub mod vban;
pub mod vban_receive;
pub mod vban_send;

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{Duration, Instant};

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use access::{Failures, Secrets};
use bus::{Buses, ConsoleProvider};

static LISTEN_PORT: AtomicU16 = AtomicU16::new(0);

/// The port of the open listening page, 0 when there is none or when it is private: the remote
/// page links to it.
pub fn listening_port() -> u16 {
    LISTEN_PORT.load(Ordering::Relaxed)
}

/// The settings of the sharing, kept in the preferences. Keys and passwords are not here: they
/// are in a private file ([`access::Secrets`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanPrefs {
    pub http_on: bool,
    /// `normal`, `high`, `lossless`, or `custom` when the codec settings are used.
    pub http_quality: String,
    pub http_port: u16,
    pub http_path: String,
    pub http_codec: String,
    pub http_kbps: u32,
    pub http_vbr: bool,
    pub http_rate: u32,
    /// 0 for as many as the sound has.
    pub http_channels: u8,
    /// What is sent, as [`bus::ChannelSet::from_slug`] reads it.
    pub http_set: String,
    pub http_max: u32,
    pub http_name: String,
    pub http_description: String,
    pub http_mdns: String,
    pub http_private: bool,
    pub http_login: bool,
    pub http_allow: String,
    pub rtp_on: bool,
    pub rtp_group: String,
    /// A single computer to send to instead of the group: private, and not announced.
    pub rtp_dest: String,
    pub rtp_port: u16,
    pub rtp_ttl: u8,
    pub rtp_ptime: u32,
    pub rtp_name: String,
    pub rtp_set: String,
    pub vban_send_on: bool,
    pub vban_dest: String,
    pub vban_port: u16,
    pub vban_name: String,
    pub vban_set: String,
    pub vban_bits: u8,
    pub vban_frame: u32,
    pub vban_recv_on: bool,
    pub vban_recv_name: String,
    /// The playback channel of the console, by its slug (`chat`, `game`…).
    pub vban_recv_channel: String,
    pub vban_recv_from: String,
    pub vban_jitter_ms: u32,
    pub rtsp_on: bool,
    pub rtsp_port: u16,
    pub rtsp_path: String,
    /// Bits of a sample: 16 or 24.
    pub rtsp_bits: u8,
    pub rtsp_ptime: u32,
    pub rtsp_max: u32,
    pub rtsp_name: String,
    pub rtsp_set: String,
    pub rtsp_login: bool,
    pub rtsp_allow: String,
    pub ndi_on: bool,
    pub ndi_name: String,
    pub ndi_set: String,
}

impl Default for LanPrefs {
    fn default() -> Self {
        LanPrefs {
            http_on: false,
            http_quality: "normal".into(),
            http_port: 9174,
            http_path: "listen".into(),
            http_codec: "mp3".into(),
            http_kbps: 128,
            http_vbr: false,
            http_rate: 48_000,
            http_channels: 2,
            http_set: "main".into(),
            http_max: 16,
            http_name: "OpenStentor".into(),
            http_description: String::new(),
            http_mdns: String::new(),
            http_private: false,
            http_login: false,
            http_allow: String::new(),
            rtp_on: false,
            rtp_group: "239.255.74.1".into(),
            rtp_dest: String::new(),
            rtp_port: 5004,
            rtp_ttl: 1,
            rtp_ptime: 10,
            rtp_name: "OpenStentor".into(),
            rtp_set: "main".into(),
            vban_send_on: false,
            vban_dest: String::new(),
            vban_port: vban::DEFAULT_PORT,
            vban_name: "OpenStentor".into(),
            vban_set: "main".into(),
            vban_bits: 16,
            vban_frame: 256,
            vban_recv_on: false,
            vban_recv_name: "OpenStentor".into(),
            vban_recv_channel: "chat".into(),
            vban_recv_from: String::new(),
            vban_jitter_ms: 20,
            rtsp_on: false,
            rtsp_port: rtsp::DEFAULT_PORT,
            rtsp_path: rtsp::DEFAULT_PATH.into(),
            rtsp_bits: 16,
            rtsp_ptime: 5,
            rtsp_max: 8,
            rtsp_name: "OpenStentor".into(),
            rtsp_set: "main".into(),
            rtsp_login: false,
            rtsp_allow: String::new(),
            ndi_on: false,
            ndi_name: ndi::DEFAULT_NAME.into(),
            ndi_set: "main".into(),
        }
    }
}

/// What an output tells the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub running: bool,
    /// What is wrong, in words, or what is going on while it starts.
    pub text: String,
    /// It is on its way: `text` says what it waits for.
    pub starting: bool,
    /// Something to know while it runs well.
    pub note: String,
    /// The address to copy.
    pub address: String,
    /// Who can listen with the current settings, in words.
    pub who: String,
    /// Where a player opens the description of the RTP stream, when the HTTP server can hand it out.
    pub sdp_url: String,
    /// Listeners or packets, according to the output.
    pub count: u64,
    /// The level of what is received, in dB.
    pub level: Option<f32>,
}

/// What the outputs share while they are applied.
pub struct Context {
    pub buses: Arc<Buses>,
    pub ffmpeg: Option<PathBuf>,
    pub secrets: Secrets,
    pub host: String,
    pub ip: Option<Ipv4Addr>,
    /// The failed tries of each address, shared by the servers that ask for a login.
    pub failures: Arc<Failures>,
    /// The description of the RTP stream, which the HTTP server hands out.
    pub sdp: rtp::Published,
}

/// One way of sharing the sound. [`Output::apply`] starts, restarts or stops it so that it matches
/// the settings; what did not change keeps running.
pub trait Output: Send {
    fn id(&self) -> &'static str;
    fn apply(&mut self, prefs: &LanPrefs, ctx: &Context) -> Result<(), String>;
    fn state(&self) -> State;
    fn stop(&mut self);
}

/// The outputs that are on and send a mix of this computer that is not among `mixes`: they have
/// nothing to send.
fn without_mix(p: &LanPrefs, mixes: &[(u16, String)]) -> Vec<&'static str> {
    let known = |id: &str| mixes.iter().any(|(mix, _)| mix.to_string() == id);
    [
        ("http", p.http_on, &p.http_set),
        ("rtp", p.rtp_on, &p.rtp_set),
        ("rtsp", p.rtsp_on, &p.rtsp_set),
        ("ndi", p.ndi_on, &p.ndi_set),
        ("vban-send", p.vban_send_on, &p.vban_set),
    ]
    .into_iter()
    .filter(|(_, on, set)| *on && set.strip_prefix("mix-").is_some_and(|id| !known(id)))
    .map(|(output, _, _)| output)
    .collect()
}

/// The outputs that are on and whose mix does not exist for the console shown. The mixes are not known
/// before a console is there.
pub fn lost_outputs(p: &LanPrefs) -> Vec<&'static str> {
    let registry = crate::softmix::shared();
    if registry.folder().is_none() { Vec::new() } else { without_mix(p, &registry.list()) }
}

/// The host name of this computer.
pub fn host_name() -> String {
    ["HOSTNAME", "COMPUTERNAME"]
        .iter()
        .find_map(|v| std::env::var(v).ok())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "computer".into())
}

/// Between two tries of an output that could not start.
const TRY_AGAIN: Duration = Duration::from_secs(5);

/// Every output and what they say.
pub struct Lan {
    buses: Arc<Buses>,
    outputs: Vec<Box<dyn Output>>,
    errors: HashMap<&'static str, String>,
    /// The outputs that were not started because their mix does not exist.
    lost: Vec<&'static str>,
    /// When the outputs were last started.
    tried: Option<Instant>,
    secrets_path: PathBuf,
    failures: Arc<Failures>,
    sdp: rtp::Published,
}

impl Lan {
    pub fn new(secrets_path: PathBuf) -> Lan {
        Lan::with(secrets_path, Arc::new(Buses::new(Arc::new(ConsoleProvider))))
    }

    pub fn with(secrets_path: PathBuf, buses: Arc<Buses>) -> Lan {
        Lan {
            buses,
            outputs: vec![
                Box::new(outputs::Http::default()),
                Box::new(outputs::Rtp::default()),
                Box::new(outputs::Rtsp::default()),
                Box::new(outputs::Ndi::default()),
                Box::new(outputs::VbanSend::default()),
                Box::new(outputs::VbanReceive::default()),
            ],
            errors: HashMap::new(),
            lost: Vec::new(),
            tried: None,
            secrets_path,
            failures: Arc::default(),
            sdp: Arc::default(),
        }
    }

    /// Makes every output match `prefs`. One whose settings are wrong does not run.
    pub fn apply(&mut self, prefs: &LanPrefs) {
        self.apply_without(prefs, lost_outputs(prefs));
    }

    fn apply_without(&mut self, prefs: &LanPrefs, lost: Vec<&'static str>) {
        self.lost = lost;
        if !(prefs.http_on
            || prefs.rtp_on
            || prefs.rtsp_on
            || prefs.ndi_on
            || prefs.vban_send_on
            || prefs.vban_recv_on)
        {
            self.errors.clear();
            self.stop();
            return;
        }
        let ctx = self.context();
        self.tried = Some(Instant::now());
        self.errors.clear();
        for output in &mut self.outputs {
            let applied = if self.lost.contains(&output.id()) {
                Err(tr!("The mix it sends does not exist any more: choose one in its settings"))
            } else {
                output.apply(prefs, &ctx)
            };
            if let Err(why) = applied {
                output.stop();
                self.errors.insert(output.id(), why);
            }
        }
    }

    fn context(&self) -> Context {
        Context {
            buses: self.buses.clone(),
            ffmpeg: ffmpeg::find(),
            secrets: Secrets::load(&self.secrets_path),
            host: host_name(),
            ip: access::lan_ip(),
            failures: self.failures.clone(),
            sdp: self.sdp.clone(),
        }
    }

    /// Starts again, every few seconds, the outputs that are on and were refused: the port may be free
    /// again, the console back. The others are left alone, and so are those without a mix.
    pub fn try_again(&mut self, prefs: &LanPrefs, now: Instant) {
        let refused: Vec<&'static str> =
            self.errors.keys().copied().filter(|id| !self.lost.contains(id)).collect();
        let early = self.tried.is_some_and(|at| now.saturating_duration_since(at) < TRY_AGAIN);
        if refused.is_empty() || early {
            return;
        }
        self.tried = Some(now);
        let ctx = self.context();
        for output in self.outputs.iter_mut().filter(|o| refused.contains(&o.id())) {
            match output.apply(prefs, &ctx) {
                Ok(()) => {
                    self.errors.remove(output.id());
                }
                Err(why) => {
                    output.stop();
                    self.errors.insert(output.id(), why);
                }
            }
        }
    }

    /// The outputs that were not started because their mix does not exist.
    pub fn lost(&self) -> &[&'static str] {
        &self.lost
    }

    /// The description of the RTP stream running now.
    pub fn sdp(&self) -> Option<String> {
        self.sdp.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// The state of the output called `id`, with its mistake when it could not start.
    pub fn state(&self, id: &str) -> State {
        let mut state = self.outputs.iter().find(|o| o.id() == id).map(|o| o.state()).unwrap_or_default();
        if let Some(why) = self.errors.iter().find(|(k, _)| **k == id).map(|(_, v)| v.clone()) {
            state.running = false;
            state.text = why;
        }
        state
    }

    pub fn stop(&mut self) {
        for output in &mut self.outputs {
            output.stop();
        }
    }
}

impl Drop for Lan {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_off_by_default() {
        let d = LanPrefs::default();
        assert!(!d.http_on && !d.rtp_on && !d.vban_send_on && !d.vban_recv_on);
        assert!(!d.rtsp_on && !d.ndi_on && !d.rtsp_login);
        assert_eq!((d.rtsp_port, d.rtsp_path.as_str(), d.rtsp_bits), (8554, "mix", 16));
        assert!(!d.http_private && !d.http_login);
        assert_eq!((d.http_port, d.http_kbps, d.rtp_ttl, d.vban_port), (9174, 128, 1, 6980));
    }

    #[test]
    fn old_preference_files_still_load() {
        let prefs: LanPrefs = serde_json::from_str(r#"{"http_on": true, "unknown": 1}"#).expect("loaded");
        assert!(prefs.http_on);
        assert_eq!(prefs.http_port, 9174);
        let text = serde_json::to_string(&LanPrefs::default()).expect("written");
        assert!(!text.contains("password") && !text.contains("key"));
    }

    #[test]
    fn only_the_outputs_that_are_on_need_their_mix() {
        let prefs = LanPrefs {
            http_on: true,
            http_set: "mix-1".into(),
            rtsp_on: true,
            rtsp_set: "mix-11".into(),
            rtp_on: true,
            ndi_set: "mix-9".into(),
            ..LanPrefs::default()
        };
        assert_eq!(without_mix(&prefs, &[(1, "Radio".into())]), ["rtsp"]);
        assert_eq!(without_mix(&prefs, &[]), ["http", "rtsp"]);
        assert!(without_mix(&LanPrefs::default(), &[]).is_empty());
    }

    #[test]
    fn an_output_whose_mix_is_gone_does_not_run_until_it_is_back() {
        let dir = tempfile::tempdir().expect("dir");
        let mut lan = Lan::new(dir.path().join("secrets"));
        let prefs = LanPrefs { rtsp_on: true, rtsp_port: 0, rtsp_set: "mix-1".into(), ..LanPrefs::default() };
        lan.apply_without(&prefs, vec!["rtsp"]);
        assert!(!lan.state("rtsp").running);
        assert!(lan.state("rtsp").text.contains("does not exist any more"), "{}", lan.state("rtsp").text);
        assert_eq!(lan.lost(), ["rtsp"]);
        lan.apply_without(&prefs, Vec::new());
        assert!(lan.state("rtsp").running, "{}", lan.state("rtsp").text);
        lan.apply_without(&prefs, vec!["rtsp"]);
        assert!(!lan.state("rtsp").running, "the server that ran is stopped");
        assert_eq!(lan.state("rtsp").address, "");
    }

    #[test]
    fn an_output_starts_by_itself_once_its_port_is_free() {
        let dir = tempfile::tempdir().expect("dir");
        let mut lan = Lan::new(dir.path().join("secrets"));
        let taken = std::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).expect("a port");
        let rtsp_port = taken.local_addr().expect("address").port();
        let prefs = LanPrefs { rtsp_on: true, rtsp_port, ..LanPrefs::default() };
        lan.apply_without(&prefs, Vec::new());
        assert!(!lan.state("rtsp").running && !lan.state("rtsp").text.is_empty());
        let later = Instant::now() + TRY_AGAIN;
        lan.try_again(&prefs, later);
        assert!(!lan.state("rtsp").running, "the port is still taken");
        drop(taken);
        lan.try_again(&prefs, later);
        assert!(!lan.state("rtsp").running, "it waits between two tries");
        lan.try_again(&prefs, later + TRY_AGAIN);
        assert!(lan.state("rtsp").running, "{}", lan.state("rtsp").text);
        assert_eq!(lan.state("rtsp").text, "");
    }

    #[test]
    fn nothing_listens_while_everything_is_off() {
        let dir = tempfile::tempdir().expect("dir");
        let mut lan = Lan::new(dir.path().join("secrets"));
        lan.apply(&LanPrefs::default());
        for id in ["http", "rtp", "rtsp", "ndi", "vban-send", "vban-receive"] {
            assert!(!lan.state(id).running, "{id}");
        }
        assert_eq!(listening_port(), 0);
    }
}
