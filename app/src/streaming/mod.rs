//! Streaming the console's main mix to radio servers.
//!
//! One module per kind of server, behind [`Output`]: [`icecast`], [`shoutcast1`] and [`shoutcast2`]
//! build the request that opens a source connection, read the answer, and build the call that
//! changes the "now playing" text. Nothing else knows what a kind does, so adding a kind means one
//! module, one variant of [`Kind`] and one line in [`output`]. [`azuracast`] only reads the
//! stations of an AzuraCast server to fill a destination.
//!
//! The audio comes from the same `pw-record` capture as the recordings and the meters
//! ([`crate::capture`]); [`encoder`] runs one `ffmpeg` per codec and bit rate and cuts what it
//! writes into packets; [`session`] keeps one destination connected with a backoff; [`engine`]
//! ties them together on threads of its own, so that the interface never waits for any of it.
//! [`store`] keeps the destinations and their passwords, the latter in files only the user reads.
//!
//! Passwords are only ever arguments: no error, status text or log line holds one.

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

pub mod address;
pub mod azuracast;
pub mod backoff;
pub mod encoder;
pub mod engine;
pub mod http;
pub mod icecast;
mod icy;
pub mod session;
pub mod shoutcast1;
pub mod shoutcast2;
pub mod store;

/// Name sent to servers as the program that sends the audio.
pub fn user_agent() -> String {
    format!("OpenStentor/{}", env!("CARGO_PKG_VERSION"))
}

/// The kinds of server a destination can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Icecast,
    Shoutcast1,
    Shoutcast2,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Icecast, Kind::Shoutcast1, Kind::Shoutcast2];

    pub fn label(self) -> String {
        match self {
            Kind::Icecast => tr!("Icecast"),
            Kind::Shoutcast1 => tr!("SHOUTcast 1"),
            Kind::Shoutcast2 => tr!("SHOUTcast 2"),
        }
    }

    /// The codec that plays everywhere and every server takes.
    pub fn default_codec(self) -> Codec {
        match self {
            Kind::Icecast | Kind::Shoutcast1 | Kind::Shoutcast2 => Codec::Mp3,
        }
    }

    /// The port servers of this kind listen on unless told otherwise.
    pub fn default_port(self) -> u16 {
        8000
    }
}

/// How the audio is compressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Codec {
    /// Opus in an Ogg stream, the default of Icecast.
    Opus,
    Mp3,
    /// AAC in ADTS frames.
    Aac,
}

impl Codec {
    pub const ALL: [Codec; 3] = [Codec::Opus, Codec::Mp3, Codec::Aac];

    pub fn label(self) -> &'static str {
        match self {
            Codec::Opus => "Opus",
            Codec::Mp3 => "MP3",
            Codec::Aac => "AAC",
        }
    }

    /// Bit rates offered, in kilobits per second.
    pub fn bitrates(self) -> &'static [u32] {
        match self {
            Codec::Opus => &[48, 64, 96, 128, 160],
            Codec::Mp3 => &[64, 96, 128, 192, 256, 320],
            Codec::Aac => &[64, 96, 128, 192],
        }
    }

    pub fn default_bitrate(self) -> u32 {
        match self {
            Codec::Opus => 96,
            Codec::Mp3 | Codec::Aac => 128,
        }
    }

    /// The nearest bit rate offered.
    pub fn nearest(self, kbps: u32) -> u32 {
        self.bitrates().iter().copied().min_by_key(|b| b.abs_diff(kbps)).unwrap_or(self.default_bitrate())
    }
}

/// How an Icecast source announces itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    /// `PUT`, and `SOURCE` when the server does not know `PUT` (before Icecast 2.4).
    #[default]
    Auto,
    Put,
    Source,
}

/// A place the stream is sent to. The password is not part of it: see [`Secret`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Destination {
    pub id: String,
    /// What the person calls it.
    pub name: String,
    pub kind: Kind,
    pub host: String,
    /// The port listeners use. SHOUTcast takes sources on the next one.
    pub port: u16,
    /// Icecast: the mount point, with its slash.
    pub mount: String,
    /// Icecast: the user of the source; `source` unless the server says otherwise.
    pub username: String,
    /// SHOUTcast 2: the stream.
    pub stream_id: u32,
    pub codec: Codec,
    pub bitrate: u32,
    pub method: Method,
    /// Whether the server lists the stream in its public directory.
    pub public: bool,
    /// Name, description, genre and page of the radio, as the server shows them.
    pub stream_name: String,
    pub description: String,
    pub genre: String,
    pub url: String,
    /// The AzuraCast station it was made from, when it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub azuracast: Option<azuracast::Origin>,
}

impl Default for Destination {
    fn default() -> Self {
        Destination {
            id: String::new(),
            name: String::new(),
            kind: Kind::Icecast,
            host: String::new(),
            port: 8000,
            mount: "/live".into(),
            username: "source".into(),
            stream_id: 1,
            codec: Codec::Mp3,
            bitrate: Codec::Mp3.default_bitrate(),
            method: Method::Auto,
            public: false,
            stream_name: String::new(),
            description: String::new(),
            genre: String::new(),
            url: String::new(),
            azuracast: None,
        }
    }
}

/// What a destination lacks before it can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    Host,
    Port,
    Mount,
    Password,
    CodecForKind,
}

impl Missing {
    pub fn words(self) -> String {
        match self {
            Missing::Host => tr!("The server address is missing"),
            Missing::Port => tr!("The port is missing"),
            Missing::Mount => tr!("The mount point is missing"),
            Missing::Password => tr!("The password is missing"),
            Missing::CodecForKind => tr!("This kind of server does not take this audio format"),
        }
    }
}

impl Destination {
    /// What stops this destination from starting, if anything.
    pub fn missing(&self, secret: &Secret) -> Option<Missing> {
        if self.host.trim().is_empty() {
            Some(Missing::Host)
        } else if self.port == 0 {
            Some(Missing::Port)
        } else if self.kind == Kind::Icecast && self.mount.trim().is_empty() {
            Some(Missing::Mount)
        } else if secret.password.is_empty() {
            Some(Missing::Password)
        } else if !output(self.kind).supports(self.codec) {
            Some(Missing::CodecForKind)
        } else {
            None
        }
    }

    /// The name to show: the one the person gave, else the server.
    pub fn label(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() { format!("{}:{}", self.host.trim(), self.port) } else { name.to_string() }
    }
}

/// The passwords of a destination.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret {
    /// The source password (Icecast, SHOUTcast).
    pub password: String,
    /// SHOUTcast 2: the administrator password the now playing call needs; the source password
    /// when empty.
    pub admin_password: String,
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// Why a connection did not stay open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    WrongPassword,
    MountInUse,
    FormatRefused,
    /// The server does not know the request used to open a source.
    MethodRefused,
    /// Another refusal, with the HTTP code.
    Refused(u16),
    Unreachable,
    NoAnswer,
    Closed,
    Garbled,
    /// This computer's ffmpeg cannot make the codec.
    CodecMissing,
}

impl Failure {
    /// Whether trying again can help. A wrong password or a format the server refuses do not
    /// change by themselves, and trying a wrong password again and again can lock the person out.
    pub fn retry(self) -> bool {
        match self {
            Failure::WrongPassword | Failure::FormatRefused | Failure::CodecMissing => false,
            Failure::Refused(code) => code >= 500,
            _ => true,
        }
    }

    pub fn words(self) -> String {
        match self {
            Failure::WrongPassword => tr!("Refused: wrong password"),
            Failure::MountInUse => tr!("Refused: the mount point is already in use"),
            Failure::FormatRefused => tr!("Refused: the server does not take this audio format"),
            Failure::MethodRefused => tr!("Refused: the server does not know this way to connect"),
            Failure::Refused(code) => tr!("Refused by the server (code {code})", code = code),
            Failure::Unreachable => tr!("The server is unreachable"),
            Failure::NoAnswer => tr!("The server does not answer"),
            Failure::Closed => tr!("The server closed the connection"),
            Failure::Garbled => tr!("The server answered something unexpected"),
            Failure::CodecMissing => tr!("ffmpeg here cannot make this audio format"),
        }
    }
}

/// Where the opening of a connection stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    /// More of the answer is needed.
    Need,
    /// The server accepted the source: these bytes go first (nothing for most kinds), then the audio.
    Live(Vec<u8>),
    Failed(Failure),
}

/// The opening of one connection: what to send, and what the answers mean.
pub trait Exchange: Send {
    /// The first bytes to send.
    fn opening(&self) -> Vec<u8>;
    /// More of the answer arrived.
    fn feed(&mut self, bytes: &[u8]) -> Progress;
    /// The server closed the connection, or stopped answering, before [`Progress::Live`].
    fn ended(&self) -> Failure;
}

/// A call that sets the "now playing" text, on its own connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub port: u16,
    /// The whole request, ready to write.
    pub request: Vec<u8>,
}

/// One kind of server.
pub trait Output: Send + Sync {
    fn kind(&self) -> Kind;
    fn supports(&self, codec: Codec) -> bool;
    /// The port the source connects to.
    fn source_port(&self, destination: &Destination) -> u16;
    /// How many ways to open a source are tried before giving up, one after the other.
    fn attempts(&self, destination: &Destination) -> u8 {
        let _ = destination;
        1
    }
    /// The opening of the connection; `attempt` counts from 0.
    fn exchange(&self, destination: &Destination, secret: &Secret, attempt: u8) -> Box<dyn Exchange>;
    /// Whether the server can be told the title without restarting the stream.
    fn tells_title(&self, codec: Codec) -> bool;
    /// The call that sets the title; `None` when this kind cannot with this codec.
    fn title_call(&self, destination: &Destination, secret: &Secret, title: &str) -> Option<Call>;
}

static ICECAST: icecast::Icecast = icecast::Icecast;
static SHOUTCAST1: shoutcast1::Shoutcast1 = shoutcast1::Shoutcast1;
static SHOUTCAST2: shoutcast2::Shoutcast2 = shoutcast2::Shoutcast2;

/// The module of a kind.
pub fn output(kind: Kind) -> &'static dyn Output {
    match kind {
        Kind::Icecast => &ICECAST,
        Kind::Shoutcast1 => &SHOUTCAST1,
        Kind::Shoutcast2 => &SHOUTCAST2,
    }
}

/// The type of the content of the stream, as servers want it.
pub fn content_type(kind: Kind, codec: Codec) -> &'static str {
    match (kind, codec) {
        (_, Codec::Opus) => "audio/ogg",
        (_, Codec::Mp3) => "audio/mpeg",
        (Kind::Icecast, Codec::Aac) => "audio/aac",
        (_, Codec::Aac) => "audio/aacp",
    }
}

/// Sample rate of what is encoded, in hertz.
pub fn output_rate(codec: Codec) -> u32 {
    match codec {
        Codec::Opus => 48_000,
        Codec::Mp3 | Codec::Aac => 44_100,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(password: &str) -> Secret {
        Secret { password: password.into(), admin_password: String::new() }
    }

    #[test]
    fn what_a_destination_lacks() {
        let mut d = Destination::default();
        assert_eq!(d.missing(&secret("x")), Some(Missing::Host));
        d.host = "radio.example".into();
        assert_eq!(d.missing(&secret("")), Some(Missing::Password));
        assert_eq!(d.missing(&secret("x")), None);
        d.mount = " ".into();
        assert_eq!(d.missing(&secret("x")), Some(Missing::Mount));
        d.mount = "/".into();
        assert_eq!(
            d.missing(&secret("x")),
            None,
            "the streamers of an AzuraCast station connect to the root"
        );
        d.kind = Kind::Shoutcast1;
        d.codec = Codec::Opus;
        assert_eq!(d.missing(&secret("x")), Some(Missing::CodecForKind));
        d.codec = Codec::Mp3;
        assert_eq!(d.missing(&secret("x")), None);
        d.port = 0;
        assert_eq!(d.missing(&secret("x")), Some(Missing::Port));
    }

    #[test]
    fn the_nearest_bit_rate() {
        assert_eq!(Codec::Mp3.nearest(100), 96);
        assert_eq!(Codec::Opus.nearest(1000), 160);
        assert_eq!(Codec::Aac.nearest(0), 64);
    }

    #[test]
    fn a_wrong_password_is_not_retried() {
        assert!(!Failure::WrongPassword.retry());
        assert!(!Failure::Refused(404).retry());
        assert!(Failure::Refused(503).retry());
        assert!(Failure::MountInUse.retry());
        assert!(Failure::Unreachable.retry());
    }

    #[test]
    fn content_types() {
        assert_eq!(content_type(Kind::Icecast, Codec::Opus), "audio/ogg");
        assert_eq!(content_type(Kind::Shoutcast1, Codec::Mp3), "audio/mpeg");
        assert_eq!(content_type(Kind::Icecast, Codec::Aac), "audio/aac");
        assert_eq!(content_type(Kind::Shoutcast2, Codec::Aac), "audio/aacp");
    }

    #[test]
    fn a_secret_never_prints() {
        let text = format!("{:?}", secret("hunter2"));
        assert!(!text.contains("hunter2"));
    }

    #[test]
    fn a_destination_round_trips_without_a_password() {
        let d = Destination { name: "Main".into(), host: "radio.example".into(), ..Destination::default() };
        let json = serde_json::to_string(&d).expect("json");
        assert!(!json.contains("password"));
        assert_eq!(serde_json::from_str::<Destination>(&json).expect("back"), d);
        assert_eq!(serde_json::from_str::<Destination>("{}").expect("empty"), Destination::default());
    }
}
