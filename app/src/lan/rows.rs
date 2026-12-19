//! The settings of the sharing as a list of rows, for the page, and the checks of each value.
//!
//! The page draws any row from its kind, so that a new output only adds rows here. Simple mode
//! has the lines the general public knows; Advanced has every value.

use openstentor_computer::PlaybackChannel;
use openstentor_i18n::tr;

use super::access::{Secrets, parse_list};
use super::bus::{ChannelSet, source_from_slug};
use super::ffmpeg::Codec;
use super::{LanPrefs, State};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Heading,
    Switch,
    Choice,
    Text,
    Number,
    Secret,
    Action,
    /// A line to read and copy.
    Copy,
    /// A line to read.
    Note,
}

/// One line of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: &'static str,
    pub kind: Kind,
    pub label: String,
    pub tip: String,
    pub advanced: bool,
    pub checked: bool,
    pub text: String,
    pub choices: Vec<String>,
    pub current: i32,
    pub min: i32,
    pub max: i32,
    pub value: i32,
}

impl Row {
    fn new(key: &'static str, kind: Kind, label: String) -> Row {
        Row {
            key,
            kind,
            label,
            tip: String::new(),
            advanced: false,
            checked: false,
            text: String::new(),
            choices: Vec::new(),
            current: -1,
            min: 0,
            max: 0,
            value: 0,
        }
    }

    fn tip(mut self, tip: String) -> Row {
        self.tip = tip;
        self
    }

    fn adv(mut self) -> Row {
        self.advanced = true;
        self
    }

    fn switch(key: &'static str, label: String, on: bool) -> Row {
        let mut row = Row::new(key, Kind::Switch, label);
        row.checked = on;
        row
    }

    fn number(key: &'static str, label: String, (min, max): (i32, i32), value: i32) -> Row {
        let mut row = Row::new(key, Kind::Number, label);
        (row.min, row.max, row.value) = (min, max, value);
        row
    }

    fn field(key: &'static str, label: String, text: &str) -> Row {
        let mut row = Row::new(key, Kind::Text, label);
        row.text = text.to_string();
        row
    }

    fn choice(key: &'static str, label: String, choices: Vec<String>, current: i32) -> Row {
        let mut row = Row::new(key, Kind::Choice, label);
        (row.choices, row.current) = (choices, current);
        row
    }
}

/// A change the person made to a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Switch(bool),
    Choice(usize),
    Text(String),
    Number(i64),
    Press,
}

/// The sets of channels offered by name; another list can be typed.
pub const SETS: [&str; 4] = [
    "main",
    "chat-send",
    "usb2-capture",
    "main,fader-1,fader-2,fader-3,fader-4,fader-5,fader-6,fader-7,fader-8",
];

fn mixes() -> Vec<(u16, String)> {
    crate::softmix::shared().list()
}

fn set_labels() -> Vec<String> {
    let mut labels =
        vec![tr!("Main mix"), tr!("Chat send"), tr!("USB 2 capture"), tr!("Main mix and faders 1 to 8")];
    labels.extend(mixes().into_iter().map(|(_, name)| tr!("{name} (mix on this computer)", name = name)));
    labels.push(tr!("Another list of channels"));
    labels
}

/// The place of "another list of channels" among the choices: after the sets and the software mixes.
fn custom_index() -> usize {
    SETS.len() + mixes().len()
}

fn set_index(slug: &str) -> i32 {
    if let Some(i) = SETS.iter().position(|s| *s == slug) {
        return i as i32;
    }
    mixes().iter().position(|(id, _)| slug == format!("mix-{id}")).map_or(custom_index(), |i| SETS.len() + i)
        as i32
}

/// The choices of the "Mix" row: the main mix of the console, then the mixes made on this computer.
fn mix_choices() -> Vec<String> {
    let mut all = vec![tr!("Main mix of the console")];
    all.extend(mixes().into_iter().map(|(_, name)| name));
    all
}

/// The "Mix" choice and the key that makes a mix for an output.
fn mix_rows(mix_key: &'static str, make_key: &'static str, set: &str, advanced: bool) -> Vec<Row> {
    let current = if set == "main" {
        0
    } else {
        mixes().iter().position(|(id, _)| set == format!("mix-{id}")).map_or(-1, |i| i as i32 + 1)
    };
    let mut pick = Row::choice(mix_key, tr!("Mix"), mix_choices(), current)
        .tip(tr!("What this output sends: the main mix of the console, or a mix made on this computer."));
    let mut make = Row::new(make_key, Kind::Action, tr!("Make a mix for this")).tip(tr!(
        "Makes a new mix on this computer, named after this output, and sends it here. Change it on the Mixes tab."
    ));
    pick.advanced = advanced;
    make.advanced = advanced;
    vec![pick, make]
}

/// What an output is called in the name of the mix made for it.
fn output_label(key: &str) -> String {
    match key {
        "http" => tr!("HTTP stream"),
        "rtp" => tr!("RTP"),
        "rtsp" => tr!("RTSP"),
        "ndi" => tr!("NDI"),
        _ => tr!("Intercom"),
    }
}

fn set_of_output<'a>(p: &'a mut LanPrefs, key: &str) -> Option<&'a mut String> {
    Some(match key {
        "http" => &mut p.http_set,
        "rtp" => &mut p.rtp_set,
        "rtsp" => &mut p.rtsp_set,
        "ndi" => &mut p.ndi_set,
        "vban" => &mut p.vban_set,
        _ => return None,
    })
}

const QUALITIES: [&str; 3] = ["normal", "high", "lossless"];

fn playback_choices() -> Vec<String> {
    PlaybackChannel::ALL.iter().map(|c| c.display_name().to_string()).collect()
}

/// The rows of the page. `advanced` adds every value; `state` gives what each output is doing.
/// How to open the RTP stream in VLC: it needs the description, which a link or a file gives it.
fn vlc_rows(rtp: &State, http: &State, advanced: bool) -> Vec<Row> {
    let mark = |row: Row| if advanced { row.adv() } else { row };
    let mut out = Vec::new();
    if !http.sdp_url.is_empty() {
        let mut link = Row::new("rtp.vlc", Kind::Copy, tr!("Open in VLC"));
        link.text = http.sdp_url.clone();
        out.push(mark(link));
    }
    if rtp.running {
        out.push(mark(
            Row::new("rtp.sdp.save", Kind::Action, tr!("Save a file for VLC"))
                .tip(tr!("Writes OpenStentor.sdp in your Downloads folder.")),
        ));
    }
    out.push(mark(Row::new(
        "rtp.vlc.file",
        Kind::Note,
        tr!("In VLC: Media, Open File, choose OpenStentor.sdp"),
    )));
    out.push(mark(Row::new(
        "rtp.vlc.sap",
        Kind::Note,
        tr!("or Playlist, Local network, Network streams (SAP)"),
    )));
    out
}

pub fn rows(p: &LanPrefs, secrets: &Secrets, advanced: bool, state: &dyn Fn(&str) -> State) -> Vec<Row> {
    let http = state("http");
    let mut out = vec![
        Row::new("http.heading", Kind::Heading, tr!("Listen on the local network")).tip(tr!(
            "Anything on your network can play the sound of the console from an address: a browser, VLC, OBS, a phone. It only serves your local network."
        )),
        Row::switch("http.on", tr!("Share the sound on the local network"), p.http_on),
    ];
    if p.http_on {
        if !http.text.is_empty() {
            out.push(Row::new("http.state", Kind::Note, http.text.clone()));
        }
        out.push(
            Row::choice(
                "http.quality",
                tr!("Quality"),
                vec![tr!("Normal"), tr!("High"), tr!("Lossless")],
                QUALITIES.iter().position(|q| *q == p.http_quality).map_or(-1, |i| i as i32),
            )
            .tip(tr!(
                "Normal is MP3 at 128 kbit/s, High is MP3 at 320 kbit/s, Lossless is FLAC. Changing it makes listeners start again."
            )),
        );
        if !http.address.is_empty() {
            let mut a = Row::new("http.address", Kind::Copy, tr!("Address to copy"));
            a.text = http.address.clone();
            out.push(a);
            out.push(Row::new("http.listeners", Kind::Note, tr!("{n} listening", n = http.count)));
            out.push(Row::new("http.who", Kind::Note, tr!("Who can listen: {who}", who = http.who)));
        }
        out.extend(mix_rows("http.mix", "http.mkmix", &p.http_set, false));
        out.push(Row::switch("http.private", tr!("Private link"), p.http_private).tip(tr!(
            "Adds a secret key to the address. Only people who have the whole address can listen."
        )));
        if p.http_private {
            out.push(
                Row::new("http.key.renew", Kind::Action, tr!("Make a new private link"))
                    .tip(tr!("The old address stops working.")),
            );
        }
    }
    if !advanced {
        if p.rtp_on {
            out.push(Row::new("rtp.heading", Kind::Heading, tr!("Low-latency stream (RTP and SAP)")));
            out.extend(vlc_rows(&state("rtp"), &state("http"), false));
        }
        return out;
    }
    let codec = Codec::from_slug(&p.http_codec);
    out.push(
        Row::choice(
            "http.codec",
            tr!("Codec"),
            vec![tr!("MP3"), tr!("Opus"), tr!("AAC"), tr!("FLAC (lossless)"), tr!("WAV (no compression)")],
            Codec::ALL.iter().position(|x| *x == codec).map_or(0, |i| i as i32),
        )
        .tip(tr!(
            "MP3 and AAC are stereo. Opus and FLAC hold up to 8 channels, WAV any number. Changing the codec makes listeners start again."
        ))
        .adv(),
    );
    if let Some((low, high)) = codec.bitrates() {
        out.push(
            Row::number("http.kbps", tr!("Bit rate (kbit/s)"), (low as i32, high as i32), p.http_kbps as i32)
                .adv(),
        );
    }
    if codec.has_vbr() {
        out.push(Row::switch("http.vbr", tr!("Variable bit rate"), p.http_vbr).adv());
    }
    out.push(
        Row::choice(
            "http.rate",
            tr!("Sample rate"),
            vec![tr!("48 kHz"), tr!("44.1 kHz")],
            i32::from(p.http_rate == 44_100),
        )
        .adv(),
    );
    out.push(
        Row::choice(
            "http.channels",
            tr!("Channels"),
            vec![tr!("As many as the sound has"), tr!("Mono"), tr!("Stereo")],
            i32::from(p.http_channels.min(2)),
        )
        .adv(),
    );
    out.push(Row::choice("http.set", tr!("What is sent"), set_labels(), set_index(&p.http_set)).adv());
    if set_index(&p.http_set) as usize >= custom_index() {
        out.push(
            Row::field("http.setlist", tr!("Channels"), &p.http_set)
                .tip(tr!("Names separated by commas, such as main,fader-1,fader-2 or chat-send."))
                .adv(),
        );
    }
    out.push(Row::number("http.port", tr!("Port"), (1024, 65_535), i32::from(p.http_port)).adv());
    out.push(Row::number("http.max", tr!("Most listeners"), (1, 64), p.http_max as i32).adv());
    out.push(Row::field("http.path", tr!("Path of the stream"), &p.http_path).adv());
    out.push(Row::field("http.name", tr!("Name of the stream"), &p.http_name).adv());
    out.push(Row::field("http.description", tr!("Description"), &p.http_description).adv());
    out.push(Row::field("http.mdns", tr!("Name announced on the network"), &p.http_mdns).adv());
    out.push(
        Row::switch("http.login", tr!("User name and password"), p.http_login)
            .tip(tr!(
                "Players ask for them, or take them in the address. They are kept in a private file, not in the settings."
            ))
            .adv(),
    );
    if p.http_login || p.rtsp_login {
        out.push(Row::field("http.user", tr!("User name"), &secrets.user).adv());
        let mut password = Row::new("http.password", Kind::Secret, tr!("Password")).adv();
        password.checked = secrets.has_password();
        out.push(password);
    }
    out.push(
        Row::field("http.allow", tr!("Only these addresses"), &p.http_allow)
            .tip(tr!(
                "Addresses or ranges separated by commas, such as 192.168.1.0/24. Empty lets the whole network in."
            ))
            .adv(),
    );

    let rtp = state("rtp");
    out.push(
        Row::new("rtp.heading", Kind::Heading, tr!("Low-latency stream (RTP and SAP)"))
            .tip(tr!(
                "About 100 ms. VLC lists it in its network streams and PipeWire can receive it. A multicast stream cannot have a password: give one computer below to keep it private."
            ))
            .adv(),
    );
    out.push(Row::switch("rtp.on", tr!("Announce a low-latency stream"), p.rtp_on).adv());
    if p.rtp_on {
        out.extend(mix_rows("rtp.mix", "rtp.mkmix", &p.rtp_set, true));
        if !rtp.text.is_empty() {
            out.push(Row::new("rtp.state", Kind::Note, rtp.text.clone()).adv());
        }
        if !rtp.who.is_empty() {
            out.push(Row::new("rtp.who", Kind::Note, tr!("Who can listen: {who}", who = rtp.who)).adv());
        }
        out.extend(vlc_rows(&rtp, &http, true));
    }
    out.push(Row::field("rtp.group", tr!("Multicast group"), &p.rtp_group).adv());
    out.push(Row::field("rtp.dest", tr!("One computer only (private)"), &p.rtp_dest).adv());
    out.push(Row::number("rtp.port", tr!("Port"), (1024, 65_535), i32::from(p.rtp_port)).adv());
    out.push(Row::number("rtp.ttl", tr!("Reach (TTL)"), (1, 16), i32::from(p.rtp_ttl)).adv());
    out.push(Row::number("rtp.ptime", tr!("Packet time (ms)"), (1, 40), p.rtp_ptime as i32).adv());
    out.push(Row::field("rtp.name", tr!("Name announced"), &p.rtp_name).adv());
    out.push(
        Row::choice(
            "rtp.set",
            tr!("What is sent"),
            set_labels()[..custom_index()].to_vec(),
            set_index(&p.rtp_set).min(custom_index() as i32 - 1),
        )
        .adv(),
    );

    let rtsp = state("rtsp");
    out.push(
        Row::new("rtsp.heading", Kind::Heading, tr!("RTSP stream (VLC, ffplay, OBS)"))
            .tip(tr!(
                "VLC, ffplay and the Media Source of OBS (with Local File off) open the address below. The sound is not compressed and arrives after about 100 ms. Several players can listen at once."
            ))
            .adv(),
    );
    out.push(Row::switch("rtsp.on", tr!("Serve the sound over RTSP"), p.rtsp_on).adv());
    if p.rtsp_on {
        out.extend(mix_rows("rtsp.mix", "rtsp.mkmix", &p.rtsp_set, true));
        if !rtsp.text.is_empty() {
            out.push(Row::new("rtsp.state", Kind::Note, rtsp.text.clone()).adv());
        }
        if !rtsp.address.is_empty() {
            let mut a = Row::new("rtsp.address", Kind::Copy, tr!("Address to copy")).adv();
            a.text = rtsp.address.clone();
            out.push(a);
            out.push(Row::new("rtsp.listeners", Kind::Note, tr!("{n} listening", n = rtsp.count)).adv());
            out.push(Row::new("rtsp.who", Kind::Note, tr!("Who can listen: {who}", who = rtsp.who)).adv());
        }
    }
    out.push(Row::number("rtsp.port", tr!("Port"), (1024, 65_535), i32::from(p.rtsp_port)).adv());
    out.push(Row::field("rtsp.path", tr!("Path of the stream"), &p.rtsp_path).adv());
    out.push(Row::field("rtsp.name", tr!("Name of the stream"), &p.rtsp_name).adv());
    out.push(
        Row::choice(
            "rtsp.bits",
            tr!("Sample size"),
            vec![tr!("16 bits"), tr!("24 bits")],
            i32::from(p.rtsp_bits == 24),
        )
        .adv(),
    );
    out.push(Row::number("rtsp.ptime", tr!("Packet time (ms)"), (1, 40), p.rtsp_ptime as i32).adv());
    out.push(Row::number("rtsp.max", tr!("Most listeners"), (1, 64), p.rtsp_max as i32).adv());
    out.push(
        Row::choice(
            "rtsp.set",
            tr!("What is sent"),
            set_labels()[..custom_index()].to_vec(),
            set_index(&p.rtsp_set).min(custom_index() as i32 - 1),
        )
        .adv(),
    );
    out.push(
        Row::switch("rtsp.login", tr!("User name and password"), p.rtsp_login)
            .tip(tr!(
                "Players ask for them. They are the user name and password chosen for the HTTP stream above, and they travel unencrypted on your network."
            ))
            .adv(),
    );
    out.push(
        Row::field("rtsp.allow", tr!("Only these addresses"), &p.rtsp_allow)
            .tip(tr!(
                "Addresses or ranges separated by commas, such as 192.168.1.0/24. Empty lets the whole network in."
            ))
            .adv(),
    );

    let ndi = state("ndi");
    out.push(
        Row::new("ndi.heading", Kind::Heading, tr!("NDI audio (OBS, vMix, NDI Tools)"))
            .tip(tr!(
                "Sends the sound as an NDI source that NDI software finds on your network. NDI is never bundled: it needs GStreamer, its NDI plugin and the NDI runtime installed from ndi.video. NDI cannot be protected by a password here."
            ))
            .adv(),
    );
    out.push(Row::switch("ndi.on", tr!("Send the sound as an NDI source"), p.ndi_on).adv());
    if p.ndi_on {
        out.extend(mix_rows("ndi.mix", "ndi.mkmix", &p.ndi_set, true));
        if !ndi.text.is_empty() {
            out.push(Row::new("ndi.state", Kind::Note, ndi.text.clone()).adv());
        } else if !ndi.address.is_empty() {
            out.push(
                Row::new("ndi.address", Kind::Note, tr!("Appears in NDI as {name}", name = ndi.address))
                    .adv(),
            );
        }
    }
    out.push(Row::field("ndi.name", tr!("Name of the NDI source"), &p.ndi_name).adv());
    out.push(
        Row::choice(
            "ndi.set",
            tr!("What is sent"),
            set_labels()[..custom_index()].to_vec(),
            set_index(&p.ndi_set).min(custom_index() as i32 - 1),
        )
        .adv(),
    );
    out.push(
        Row::new("ndi.trademark", Kind::Note, tr!("NDI® is a registered trademark of Vizrt NDI AB")).adv(),
    );

    let send = state("vban-send");
    let recv = state("vban-receive");
    out.push(
        Row::new("vban.heading", Kind::Heading, tr!("Intercom (VBAN)"))
            .tip(tr!(
                "Talk across the local network with about 20 ms of delay, with Voicemeeter, VBAN phone apps or another OpenStentor. VBAN has no password: only the addresses below are used."
            ))
            .adv(),
    );
    out.push(Row::switch("vban.send.on", tr!("Send the sound to another computer"), p.vban_send_on).adv());
    if p.vban_send_on {
        out.extend(mix_rows("vban.mix", "vban.mkmix", &p.vban_set, true));
        let note =
            if send.text.is_empty() { tr!("{n} packets sent", n = send.count) } else { send.text.clone() };
        out.push(Row::new("vban.send.state", Kind::Note, note).adv());
    }
    out.push(Row::field("vban.dest", tr!("Address of the other computer"), &p.vban_dest).adv());
    out.push(Row::number("vban.port", tr!("Port"), (1024, 65_535), i32::from(p.vban_port)).adv());
    out.push(Row::field("vban.name", tr!("Stream name"), &p.vban_name).adv());
    out.push(Row::number("vban.frame", tr!("Samples per packet"), (16, 256), p.vban_frame as i32).adv());
    out.push(
        Row::choice(
            "vban.bits",
            tr!("Sample size"),
            vec![tr!("16 bits"), tr!("24 bits")],
            i32::from(p.vban_bits == 24),
        )
        .adv(),
    );
    out.push(
        Row::choice(
            "vban.set",
            tr!("What is sent"),
            set_labels()[..custom_index()].to_vec(),
            set_index(&p.vban_set).min(custom_index() as i32 - 1),
        )
        .adv(),
    );
    out.push(Row::switch("vban.recv.on", tr!("Play a stream into the console"), p.vban_recv_on).adv());
    if p.vban_recv_on {
        if !recv.text.is_empty() {
            out.push(Row::new("vban.recv.state", Kind::Note, recv.text.clone()).adv());
        }
        if let Some(db) = recv.level {
            out.push(
                Row::new("vban.recv.level", Kind::Note, tr!("Level: {db} dB", db = format!("{db:.0}"))).adv(),
            );
        }
    }
    out.push(Row::field("vban.recv.name", tr!("Name of the stream to play"), &p.vban_recv_name).adv());
    out.push(
        Row::choice(
            "vban.recv.channel",
            tr!("Console channel"),
            playback_choices(),
            PlaybackChannel::ALL.iter().position(|c| c.slug() == p.vban_recv_channel).map_or(0, |i| i as i32),
        )
        .tip(tr!("The channel has its own fader on the console."))
        .adv(),
    );
    out.push(
        Row::field("vban.recv.from", tr!("Accept from these addresses"), &p.vban_recv_from)
            .tip(format!(
                "{} {}",
                tr!("Empty accepts only the address typed above."),
                tr!("The address of a sender can be faked on a local network.")
            ))
            .adv(),
    );
    out.push(Row::number("vban.recv.jitter", tr!("Buffer (ms)"), (5, 500), p.vban_jitter_ms as i32).adv());
    out
}

fn range(n: i64, low: i64, high: i64, what: String) -> Result<i64, String> {
    if (low..=high).contains(&n) {
        Ok(n)
    } else {
        Err(tr!("{what} must be from {low} to {high}", what = what, low = low, high = high))
    }
}

fn name(text: &str, what: String) -> Result<String, String> {
    let text = text.trim();
    if text.chars().count() > 64 || text.chars().any(char::is_control) {
        Err(tr!("{what} is at most 64 characters", what = what))
    } else {
        Ok(text.to_string())
    }
}

fn stream_name(text: &str) -> Result<String, String> {
    let text = name(text, tr!("The name"))?;
    if text.is_empty() || text.len() > super::vban::NAME_LEN {
        return Err(tr!("The stream name is 1 to 16 characters"));
    }
    Ok(text)
}

fn channel_list(text: &str) -> Result<String, String> {
    let items: Vec<&str> = text.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    if items.is_empty() {
        return Err(tr!("Give at least one channel"));
    }
    if let Some(bad) = items.iter().find(|s| source_from_slug(s).is_none()) {
        return Err(tr!("\"{name}\" is not a channel of the console", name = *bad));
    }
    Ok(ChannelSet::from_slug(text).slug())
}

fn set_of(i: usize) -> Result<String, String> {
    if let Some(set) = SETS.get(i) {
        return Ok(set.to_string());
    }
    mixes().get(i - SETS.len()).map(|(id, _)| format!("mix-{id}")).ok_or_else(|| tr!("Not a choice"))
}

/// Applies a change to the settings after checking it. `Ok(true)` when the private file of keys
/// changed and must be saved; the error is a plain message for the row.
pub fn change(p: &mut LanPrefs, secrets: &mut Secrets, key: &str, change: Change) -> Result<bool, String> {
    use Change::{Choice, Number, Press, Switch, Text};
    match (key, change) {
        ("http.on", Switch(on)) => p.http_on = on,
        ("http.quality", Choice(i)) => {
            p.http_quality = QUALITIES.get(i).ok_or_else(|| tr!("Not a choice"))?.to_string();
        }
        ("http.private", Switch(on)) => {
            p.http_private = on;
            if on && secrets.key.is_empty() {
                secrets.renew_key().map_err(|e| e.to_string())?;
                return Ok(true);
            }
        }
        ("http.key.renew", Press) => {
            secrets.renew_key().map_err(|e| e.to_string())?;
            return Ok(true);
        }
        ("http.codec", Choice(i)) => {
            p.http_codec = Codec::ALL.get(i).ok_or_else(|| tr!("Not a choice"))?.slug().to_string();
            p.http_quality = "custom".into();
            let codec = Codec::from_slug(&p.http_codec);
            if let Some((low, high)) = codec.bitrates() {
                p.http_kbps = p.http_kbps.clamp(low, high);
            }
            if !codec.takes_rate(p.http_rate) {
                p.http_rate = 48_000;
            }
        }
        ("http.kbps", Number(n)) => {
            let (low, high) = Codec::from_slug(&p.http_codec).bitrates().unwrap_or((32, 320));
            p.http_kbps = range(n, i64::from(low), i64::from(high), tr!("The bit rate"))? as u32;
            p.http_quality = "custom".into();
        }
        ("http.vbr", Switch(on)) => {
            p.http_vbr = on;
            p.http_quality = "custom".into();
        }
        ("http.rate", Choice(i)) => {
            let rate = if i == 1 { 44_100 } else { 48_000 };
            if !Codec::from_slug(&p.http_codec).takes_rate(rate) {
                return Err(tr!("Opus works at 48 kHz only"));
            }
            p.http_rate = rate;
            p.http_quality = "custom".into();
        }
        ("http.channels", Choice(i)) => {
            p.http_channels = u8::try_from(i).map_err(|_| tr!("Not a choice"))?.min(2);
            p.http_quality = "custom".into();
        }
        (key, Choice(i)) if key.ends_with(".mix") => {
            let output = key.trim_end_matches(".mix");
            let slug = if i == 0 {
                "main".to_string()
            } else {
                mixes().get(i - 1).map(|(id, _)| format!("mix-{id}")).ok_or_else(|| tr!("Not a choice"))?
            };
            *set_of_output(p, output).ok_or_else(|| tr!("Not a choice"))? = slug;
        }
        (key, Press) if key.ends_with(".mkmix") => {
            let output = key.trim_end_matches(".mkmix");
            let label = output_label(output);
            let id = crate::softmix::desk::make_for(
                crate::softmix::shared(),
                &crate::softmix::rows::console_sources(),
                &label,
            )?;
            *set_of_output(p, output).ok_or_else(|| tr!("Not a choice"))? = format!("mix-{id}");
        }
        ("http.set", Choice(i)) => {
            p.http_set = if i < custom_index() { set_of(i)? } else { "main,fader-1".into() };
        }
        ("http.setlist", Text(t)) => p.http_set = channel_list(&t)?,
        ("http.port", Number(n)) => p.http_port = range(n, 1024, 65_535, tr!("The port"))? as u16,
        ("http.max", Number(n)) => p.http_max = range(n, 1, 64, tr!("The number of listeners"))? as u32,
        ("http.path", Text(t)) => {
            let t = t.trim().trim_matches('/').to_string();
            if t.is_empty() || !t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
                return Err(tr!("The path has letters, digits, - and _ only"));
            }
            p.http_path = t;
        }
        ("http.name", Text(t)) => p.http_name = name(&t, tr!("The name"))?,
        ("http.description", Text(t)) => p.http_description = name(&t, tr!("The description"))?,
        ("http.mdns", Text(t)) => {
            let text = name(&t, tr!("The name"))?;
            if text.starts_with('-') {
                return Err(tr!("The name cannot start with a dash"));
            }
            p.http_mdns = text;
        }
        ("http.login", Switch(on)) => p.http_login = on,
        ("http.user", Text(t)) => {
            let user = name(&t, tr!("The user name"))?;
            if user.contains(':') {
                return Err(tr!("The user name cannot contain a colon"));
            }
            secrets.user = user;
            return Ok(true);
        }
        ("http.password", Text(t)) => {
            if !t.is_empty() && t.chars().count() < 8 {
                return Err(tr!("The password is at least 8 characters"));
            }
            secrets.set_password(&t).map_err(|e| e.to_string())?;
            return Ok(true);
        }
        ("http.allow", Text(t)) => {
            parse_list(&t)?;
            p.http_allow = t.trim().to_string();
        }
        ("rtp.on", Switch(on)) => p.rtp_on = on,
        ("rtp.group", Text(t)) => {
            let ok = t.trim().parse::<std::net::Ipv4Addr>().is_ok_and(|ip| ip.is_multicast());
            if !ok {
                return Err(tr!("The group must be a multicast address such as 239.255.74.1"));
            }
            p.rtp_group = t.trim().to_string();
        }
        ("rtp.dest", Text(t)) => p.rtp_dest = name(&t, tr!("The address"))?,
        ("rtp.port", Number(n)) => p.rtp_port = range(n, 1024, 65_535, tr!("The port"))? as u16,
        ("rtp.ttl", Number(n)) => p.rtp_ttl = range(n, 1, 16, tr!("The reach"))? as u8,
        ("rtp.ptime", Number(n)) => p.rtp_ptime = range(n, 1, 40, tr!("The packet time"))? as u32,
        ("rtp.name", Text(t)) => p.rtp_name = name(&t, tr!("The name"))?,
        ("rtp.set", Choice(i)) => p.rtp_set = set_of(i)?,
        ("rtsp.on", Switch(on)) => p.rtsp_on = on,
        ("rtsp.port", Number(n)) => p.rtsp_port = range(n, 1024, 65_535, tr!("The port"))? as u16,
        ("rtsp.path", Text(t)) => {
            let t = t.trim().trim_matches('/').to_string();
            if t.is_empty() || !t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
                return Err(tr!("The path has letters, digits, - and _ only"));
            }
            p.rtsp_path = t;
        }
        ("rtsp.name", Text(t)) => p.rtsp_name = name(&t, tr!("The name"))?,
        ("rtsp.bits", Choice(i)) => p.rtsp_bits = if i == 1 { 24 } else { 16 },
        ("rtsp.ptime", Number(n)) => p.rtsp_ptime = range(n, 1, 40, tr!("The packet time"))? as u32,
        ("rtsp.max", Number(n)) => p.rtsp_max = range(n, 1, 64, tr!("The number of listeners"))? as u32,
        ("rtsp.set", Choice(i)) => p.rtsp_set = set_of(i)?,
        ("rtsp.login", Switch(on)) => p.rtsp_login = on,
        ("rtsp.allow", Text(t)) => {
            parse_list(&t)?;
            p.rtsp_allow = t.trim().to_string();
        }
        ("ndi.on", Switch(on)) => p.ndi_on = on,
        ("ndi.name", Text(t)) => p.ndi_name = name(&t, tr!("The name"))?,
        ("ndi.set", Choice(i)) => p.ndi_set = set_of(i)?,
        ("vban.send.on", Switch(on)) => p.vban_send_on = on,
        ("vban.dest", Text(t)) => p.vban_dest = name(&t, tr!("The address"))?,
        ("vban.port", Number(n)) => p.vban_port = range(n, 1024, 65_535, tr!("The port"))? as u16,
        ("vban.name", Text(t)) => p.vban_name = stream_name(&t)?,
        ("vban.frame", Number(n)) => p.vban_frame = range(n, 16, 256, tr!("The packet size"))? as u32,
        ("vban.bits", Choice(i)) => p.vban_bits = if i == 1 { 24 } else { 16 },
        ("vban.set", Choice(i)) => p.vban_set = set_of(i)?,
        ("vban.recv.on", Switch(on)) => p.vban_recv_on = on,
        ("vban.recv.name", Text(t)) => p.vban_recv_name = stream_name(&t)?,
        ("vban.recv.channel", Choice(i)) => {
            p.vban_recv_channel =
                PlaybackChannel::ALL.get(i).ok_or_else(|| tr!("Not a choice"))?.slug().to_string();
        }
        ("vban.recv.from", Text(t)) => {
            parse_list(&t)?;
            p.vban_recv_from = t.trim().to_string();
        }
        ("vban.recv.jitter", Number(n)) => p.vban_jitter_ms = range(n, 5, 500, tr!("The buffer"))? as u32,
        _ => return Err(tr!("Not a setting")),
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle(_: &str) -> State {
        State::default()
    }

    fn keys(rows: &[Row]) -> Vec<&'static str> {
        rows.iter().map(|r| r.key).collect()
    }

    #[test]
    fn simple_mode_has_the_switch_and_nothing_technical() {
        let off = rows(&LanPrefs::default(), &Secrets::default(), false, &idle);
        assert_eq!(keys(&off), ["http.heading", "http.on"]);
        let on = LanPrefs { http_on: true, ..LanPrefs::default() };
        let shown = rows(&on, &Secrets::default(), false, &idle);
        let names = keys(&shown);
        assert!(names.contains(&"http.quality") && names.contains(&"http.private"));
        assert!(!names.iter().any(|k| k.starts_with("rtp") || k.starts_with("vban") || *k == "http.kbps"));
        assert!(shown.iter().all(|r| !r.advanced));
    }

    #[test]
    fn the_rtp_card_says_how_to_open_it_in_vlc_in_both_modes() {
        let on = LanPrefs { rtp_on: true, http_on: true, ..LanPrefs::default() };
        let state = |id: &str| match id {
            "rtp" => State { running: true, ..State::default() },
            "http" => State { sdp_url: "http://192.168.1.20:9174/rtp.sdp".into(), ..State::default() },
            _ => State::default(),
        };
        for advanced in [false, true] {
            let shown = rows(&on, &Secrets::default(), advanced, &state);
            let link = shown.iter().find(|r| r.key == "rtp.vlc").expect("link");
            assert_eq!((link.kind, link.text.as_str()), (Kind::Copy, "http://192.168.1.20:9174/rtp.sdp"));
            for key in ["rtp.sdp.save", "rtp.vlc.file", "rtp.vlc.sap"] {
                assert!(keys(&shown).contains(&key), "{key}");
            }
        }
        let without = rows(&on, &Secrets::default(), false, &|id: &str| {
            if id == "rtp" { State { running: true, ..State::default() } } else { State::default() }
        });
        assert!(!keys(&without).contains(&"rtp.vlc") && keys(&without).contains(&"rtp.sdp.save"));
    }

    #[test]
    fn advanced_mode_has_every_output() {
        let all = rows(&LanPrefs::default(), &Secrets::default(), true, &idle);
        for key in [
            "http.codec",
            "http.kbps",
            "http.port",
            "http.allow",
            "rtp.on",
            "rtp.dest",
            "rtsp.on",
            "rtsp.path",
            "rtsp.allow",
            "ndi.on",
            "ndi.trademark",
            "vban.send.on",
            "vban.recv.on",
            "vban.recv.channel",
        ] {
            assert!(keys(&all).contains(&key), "{key}");
        }
        let mut seen = keys(&all);
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), all.len());
    }

    #[test]
    fn the_rtsp_and_ndi_rows_are_advanced_and_off_until_asked() {
        let all = rows(&LanPrefs::default(), &Secrets::default(), true, &idle);
        for row in all.iter().filter(|r| r.key.starts_with("rtsp.") || r.key.starts_with("ndi.")) {
            assert!(row.advanced, "{}", row.key);
        }
        for key in ["rtsp.on", "ndi.on"] {
            assert!(!all.iter().find(|r| r.key == key).expect("row").checked, "{key}");
        }
        let simple = rows(&LanPrefs::default(), &Secrets::default(), false, &idle);
        assert!(!keys(&simple).iter().any(|k| k.starts_with("rtsp.") || k.starts_with("ndi.")));
        assert!(all.iter().find(|r| r.key == "ndi.trademark").expect("row").label.contains("Vizrt NDI AB"));
    }

    #[test]
    fn the_rtsp_address_and_the_ndi_name_are_shown_when_they_run() {
        let p = LanPrefs { rtsp_on: true, ndi_on: true, ..LanPrefs::default() };
        let state = |id: &str| match id {
            "rtsp" => State {
                running: true,
                address: "rtsp://192.168.1.20:8554/mix".into(),
                who: "Anyone on your network".into(),
                count: 2,
                ..State::default()
            },
            "ndi" => State { running: true, address: "OpenStentor".into(), ..State::default() },
            _ => State::default(),
        };
        let shown = rows(&p, &Secrets::default(), true, &state);
        assert_eq!(
            shown.iter().find(|r| r.key == "rtsp.address").expect("row").text,
            "rtsp://192.168.1.20:8554/mix"
        );
        assert_eq!(shown.iter().find(|r| r.key == "rtsp.listeners").expect("row").label, "2 listening");
        assert!(shown.iter().find(|r| r.key == "ndi.address").expect("row").label.contains("OpenStentor"));
        let broken = |id: &str| State {
            text: if id == "ndi" { "Install the NDI runtime".into() } else { String::new() },
            ..State::default()
        };
        let shown = rows(&p, &Secrets::default(), true, &broken);
        assert!(keys(&shown).contains(&"ndi.state") && !keys(&shown).contains(&"ndi.address"));
    }

    #[test]
    fn the_rtsp_values_are_checked_and_the_login_shows_the_user_rows() {
        let mut p = LanPrefs::default();
        let mut s = Secrets::default();
        let mut try_it = |key: &str, c: Change| change(&mut p, &mut s, key, c);
        assert!(try_it("rtsp.port", Change::Number(80)).is_err());
        assert!(try_it("rtsp.port", Change::Number(8555)).is_ok());
        assert!(try_it("rtsp.path", Change::Text("a b".into())).is_err());
        assert!(try_it("rtsp.path", Change::Text("/studio/".into())).is_ok());
        assert!(try_it("rtsp.ptime", Change::Number(41)).is_err());
        assert!(try_it("rtsp.max", Change::Number(0)).is_err());
        assert!(try_it("rtsp.allow", Change::Text("bob".into())).is_err());
        assert!(try_it("rtsp.bits", Change::Choice(1)).is_ok());
        assert!(try_it("rtsp.login", Change::Switch(true)).is_ok());
        assert!(try_it("ndi.name", Change::Text("Studio".into())).is_ok());
        assert!(try_it("ndi.set", Change::Choice(9)).is_err());
        assert_eq!(
            (p.rtsp_port, p.rtsp_path.as_str(), p.rtsp_bits, p.ndi_name.as_str()),
            (8555, "studio", 24, "Studio")
        );
        let shown = rows(&p, &Secrets::default(), true, &idle);
        assert!(keys(&shown).contains(&"http.user") && keys(&shown).contains(&"http.password"));
    }

    #[test]
    fn the_bit_rate_range_follows_the_codec() {
        let mut p =
            LanPrefs { http_codec: "opus".into(), http_quality: "custom".into(), ..LanPrefs::default() };
        let all = rows(&p, &Secrets::default(), true, &idle);
        let kbps = all.iter().find(|r| r.key == "http.kbps").expect("row");
        assert_eq!((kbps.min, kbps.max), (6, 510));
        p.http_codec = "flac".into();
        assert!(!keys(&rows(&p, &Secrets::default(), true, &idle)).contains(&"http.kbps"));
    }

    #[test]
    fn every_value_is_checked_with_a_plain_message() {
        let mut p = LanPrefs::default();
        let mut s = Secrets::default();
        let mut try_it = |key: &str, c: Change| change(&mut p, &mut s, key, c);
        assert!(try_it("http.port", Change::Number(80)).expect_err("low").contains("1024"));
        assert!(try_it("http.port", Change::Number(9300)).is_ok());
        assert!(try_it("http.max", Change::Number(0)).is_err());
        assert!(try_it("http.path", Change::Text("a b".into())).is_err());
        assert!(try_it("http.allow", Change::Text("bob".into())).is_err());
        assert!(try_it("http.allow", Change::Text("192.168.1.0/24".into())).is_ok());
        assert!(try_it("rtp.group", Change::Text("192.168.1.5".into())).is_err());
        assert!(try_it("rtp.ttl", Change::Number(99)).is_err());
        assert!(try_it("vban.name", Change::Text("a name that is far too long".into())).is_err());
        assert!(try_it("vban.recv.from", Change::Text("x".into())).is_err());
        assert!(try_it("http.password", Change::Text("short".into())).is_err());
        assert!(try_it("http.mdns", Change::Text("-oops".into())).is_err());
        assert!(try_it("http.mdns", Change::Text("Studio - main".into())).is_ok());
        assert!(try_it("http.user", Change::Text("ana:b".into())).expect_err("colon").contains("colon"));
        assert_eq!(try_it("http.user", Change::Text(" ana ".into())), Ok(true));
        assert!(try_it("nothing", Change::Press).is_err());
        assert!(try_it("http.setlist", Change::Text("main, fader-2".into())).is_ok());
        assert!(try_it("http.setlist", Change::Text("main, banana".into())).is_err());
        assert_eq!(p.http_port, 9300);
        assert_eq!(p.http_set, "main,fader-2");
    }

    #[test]
    fn the_private_link_makes_its_key_once_and_a_new_one_on_request() {
        let mut p = LanPrefs::default();
        let mut s = Secrets::default();
        assert_eq!(change(&mut p, &mut s, "http.private", Change::Switch(true)), Ok(true));
        assert!(p.http_private && s.key.len() == 32);
        let first = s.key.clone();
        change(&mut p, &mut s, "http.private", Change::Switch(false)).expect("off");
        change(&mut p, &mut s, "http.private", Change::Switch(true)).expect("on");
        assert_eq!(s.key, first);
        assert_eq!(change(&mut p, &mut s, "http.key.renew", Change::Press), Ok(true));
        assert_ne!(s.key, first);
    }

    #[test]
    fn a_password_is_kept_as_a_hash_and_never_shown() {
        let mut p = LanPrefs { http_login: true, http_on: true, ..LanPrefs::default() };
        let mut s = Secrets::default();
        change(&mut p, &mut s, "http.password", Change::Text("long enough".into())).expect("set");
        assert!(s.has_password());
        let shown = rows(&p, &s, true, &idle);
        let row = shown.iter().find(|r| r.key == "http.password").expect("row");
        assert!(row.checked && row.text.is_empty());
        assert!(!format!("{shown:?}").contains("long enough"));
    }

    #[test]
    fn choosing_a_codec_keeps_the_values_valid() {
        let mut p = LanPrefs { http_rate: 44_100, http_kbps: 400, ..LanPrefs::default() };
        let mut s = Secrets::default();
        change(&mut p, &mut s, "http.codec", Change::Choice(1)).expect("opus");
        assert_eq!((p.http_codec.as_str(), p.http_rate, p.http_quality.as_str()), ("opus", 48_000, "custom"));
        assert_eq!(p.http_kbps, 400);
        change(&mut p, &mut s, "http.codec", Change::Choice(0)).expect("mp3");
        assert_eq!(p.http_kbps, 320);
        change(&mut p, &mut s, "http.codec", Change::Choice(1)).expect("opus again");
        assert!(change(&mut p, &mut s, "http.rate", Change::Choice(1)).is_err());
    }

    #[test]
    fn the_listeners_and_who_can_listen_are_shown() {
        let p = LanPrefs { http_on: true, ..LanPrefs::default() };
        let state = |id: &str| {
            if id == "http" {
                State {
                    running: true,
                    address: "http://192.168.1.20:9174/listen".into(),
                    who: "Anyone on your network".into(),
                    count: 3,
                    ..State::default()
                }
            } else {
                State::default()
            }
        };
        let shown = rows(&p, &Secrets::default(), false, &state);
        assert_eq!(
            shown.iter().find(|r| r.key == "http.address").expect("row").text,
            "http://192.168.1.20:9174/listen"
        );
        assert_eq!(shown.iter().find(|r| r.key == "http.listeners").expect("row").label, "3 listening");
        assert!(
            shown.iter().find(|r| r.key == "http.who").expect("row").label.contains("Anyone on your network")
        );
    }

    #[test]
    fn every_output_that_is_on_has_a_mix_choice_and_a_key_to_make_a_mix() {
        let mut p = LanPrefs { http_on: true, ndi_on: true, ..LanPrefs::default() };
        let simple = rows(&p, &Secrets::default(), false, &idle);
        assert!(keys(&simple).contains(&"http.mix") && keys(&simple).contains(&"http.mkmix"));
        assert!(!keys(&simple).contains(&"ndi.mix"));
        let advanced = rows(&p, &Secrets::default(), true, &idle);
        assert!(keys(&advanced).contains(&"ndi.mix") && keys(&advanced).contains(&"ndi.mkmix"));
        let mut s = Secrets::default();
        assert!(change(&mut p, &mut s, "ndi.mix", Change::Choice(0)).is_ok());
        assert_eq!(p.ndi_set, "main");
        assert!(change(&mut p, &mut s, "ndi.mix", Change::Choice(99)).is_err());
    }
}
