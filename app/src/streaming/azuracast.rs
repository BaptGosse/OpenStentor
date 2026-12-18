//! The AzuraCast connector: lists the stations of an AzuraCast server and fills a destination.
//!
//! Only `GET /api/stations` is used, with the key in the `X-API-Key` header. A station comes with
//! its frontend (`icecast` or `shoutcast2`) and its mount points, which tell the audio format the
//! station broadcasts. What AzuraCast does not give with that call is the password of a streamer
//! (a DJ account): the person creates it in AzuraCast and types it here. The port and the mount
//! point a streamer connects to follow what AzuraCast documents for its default installation
//! (the port of the broadcast plus 5, mount point `/`); the person can change them.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use openstentor_i18n::tr;
use serde::Deserialize;

use super::{Codec, Destination, Kind, Secret};

const TIMEOUT: Duration = Duration::from_secs(10);
const LIMIT: u64 = 4 << 20;
/// The port a streamer of a default AzuraCast station connects to, for the Icecast frontend.
pub const STREAMER_PORT: u16 = 8005;

/// What runs the broadcast of a station.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frontend {
    Icecast,
    Shoutcast,
    /// Another one (`remote`): a streamer cannot connect.
    Other(String),
}

impl Frontend {
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Frontend::Icecast => Some(Kind::Icecast),
            Frontend::Shoutcast => Some(Kind::Shoutcast2),
            Frontend::Other(_) => None,
        }
    }

    pub fn label(&self) -> String {
        match self {
            Frontend::Icecast => tr!("Icecast"),
            Frontend::Shoutcast => tr!("SHOUTcast"),
            Frontend::Other(_) => tr!("Other"),
        }
    }
}

/// A mount point of a station, as listeners see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    pub path: String,
    pub format: String,
    pub bitrate: Option<u32>,
    pub default: bool,
}

impl Mount {
    /// The codec of the mount, when it is one OpenStentor makes.
    pub fn codec(&self) -> Option<Codec> {
        match self.format.to_ascii_lowercase().as_str() {
            "mp3" => Some(Codec::Mp3),
            "ogg" | "opus" => Some(Codec::Opus),
            "aac" => Some(Codec::Aac),
            _ => None,
        }
    }
}

/// A station of the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station {
    pub id: u64,
    pub name: String,
    pub shortcode: String,
    pub description: String,
    pub frontend: Frontend,
    pub mounts: Vec<Mount>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawMount {
    name: String,
    path: String,
    format: Option<String>,
    bitrate: Option<u32>,
    is_default: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawStation {
    id: u64,
    name: String,
    shortcode: String,
    description: Option<String>,
    frontend: String,
    mounts: Vec<RawMount>,
}

/// Reads the answer of `/api/stations`.
pub fn parse_stations(json: &str) -> Result<Vec<Station>, serde_json::Error> {
    let raw: Vec<RawStation> = serde_json::from_str(json)?;
    Ok(raw
        .into_iter()
        .map(|s| Station {
            id: s.id,
            name: s.name,
            shortcode: s.shortcode,
            description: s.description.unwrap_or_default(),
            frontend: match s.frontend.as_str() {
                "icecast" => Frontend::Icecast,
                "shoutcast2" | "shoutcast" => Frontend::Shoutcast,
                other => Frontend::Other(other.to_string()),
            },
            mounts: s
                .mounts
                .into_iter()
                .map(|m| Mount {
                    path: if m.path.is_empty() { m.name } else { m.path },
                    format: m.format.unwrap_or_default(),
                    bitrate: m.bitrate,
                    default: m.is_default,
                })
                .collect(),
        })
        .collect())
}

/// What a station is called in a list, with its mount points.
pub fn summary(station: &Station) -> String {
    let mounts: Vec<String> = station
        .mounts
        .iter()
        .map(|m| match m.bitrate {
            Some(b) => format!("{} ({} {b})", m.path, m.format),
            None => m.path.clone(),
        })
        .collect();
    if mounts.is_empty() {
        format!("{} · {}", station.name, station.frontend.label())
    } else {
        format!("{} · {} · {}", station.name, station.frontend.label(), mounts.join(", "))
    }
}

/// Why the stations could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    BadAddress,
    Unreachable,
    /// 401 or 403: the key is wrong or may not list stations.
    Key,
    NotAzuraCast,
    /// The key would travel unencrypted to a server that is not on the local network.
    Insecure,
}

impl Trouble {
    pub fn words(self) -> String {
        match self {
            Trouble::BadAddress => {
                tr!("This is not an address of a web page. Write it like https://radio.example")
            }
            Trouble::Unreachable => tr!("The AzuraCast server does not answer"),
            Trouble::Key => tr!("AzuraCast refused the API key, or the key may not list stations"),
            Trouble::NotAzuraCast => tr!("This address does not answer like AzuraCast"),
            Trouble::Insecure => {
                tr!(
                    "The API key is not sent without encryption to a server that is not on your network. Use https://"
                )
            }
        }
    }
}

/// `https://panel.example` and `https://panel.example/` give `https://panel.example/api/stations`.
pub fn stations_url(base: &str) -> Option<String> {
    let base = base.trim().trim_end_matches('/');
    let lower = base.to_ascii_lowercase();
    (lower.starts_with("https://") || lower.starts_with("http://")).then(|| format!("{base}/api/stations"))
}

/// The host of an address, without port or brackets.
pub fn host_of(base: &str) -> Option<String> {
    match super::address::parse(base)? {
        super::address::Address::AzuraCast(url) => host_of_url(&url),
        super::address::Address::Server(found) => Some(found.host),
    }
}

fn host_of_url(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split('/').next()?;
    let host = if let Some(inner) = authority.strip_prefix('[') {
        inner.split(']').next()?.to_string()
    } else {
        authority.rsplit_once(':').map_or(authority, |(h, _)| h).to_string()
    };
    (!host.is_empty()).then_some(host)
}

/// `ring` has no post-quantum algorithms, hence the deprecation, as in the update check.
#[allow(deprecated)]
fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent(super::user_agent())
        .tls_config(tls)
        .build()
        .into()
}

/// Whether a host is on the local network: an address of it, `localhost`, a name without a dot or
/// ending in `.local`, `.lan`, `.home.arpa` or `.internal`.
pub fn is_local_host(host: &str) -> bool {
    let host = host.trim().trim_matches(['[', ']']).to_ascii_lowercase();
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return crate::lan::access::is_local(ip);
    }
    host == "localhost"
        || !host.contains('.')
        || [".local", ".lan", ".home.arpa", ".internal"].iter().any(|s| host.ends_with(s))
}

/// Whether a key may be sent to `url`: always over https, and over http only on the local network.
pub fn may_send_key(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("https://") {
        return true;
    }
    lower.starts_with("http://") && host_of_url(&lower).is_some_and(|host| is_local_host(&host))
}

/// Reads the stations of the server at `base` with `key`. Blocks for some seconds: call it on a thread.
/// The key goes in a header, never over http to a server that is not local, and is in no error.
pub fn fetch(base: &str, key: &str) -> Result<Vec<Station>, Trouble> {
    let url = stations_url(base).ok_or(Trouble::BadAddress)?;
    let mut request = agent().get(url.as_str());
    if !key.trim().is_empty() {
        if !may_send_key(&url) {
            return Err(Trouble::Insecure);
        }
        request = request.header("X-API-Key", key.trim());
    }
    let response = request.call().map_err(|_| Trouble::Unreachable)?;
    match response.status().as_u16() {
        200 => {}
        401 | 403 => return Err(Trouble::Key),
        404 => return Err(Trouble::NotAzuraCast),
        _ => return Err(Trouble::Unreachable),
    }
    let mut body = String::new();
    response
        .into_body()
        .into_reader()
        .take(LIMIT)
        .read_to_string(&mut body)
        .map_err(|_| Trouble::Unreachable)?;
    parse_stations(&body).map_err(|_| Trouble::NotAzuraCast)
}

/// A destination for a streamer of `station`, on the server at `base`. `mount` is the mount point
/// whose format the stream takes; the streamer's `user` is the DJ account made in AzuraCast.
/// `None` when the station's frontend takes no streamer.
pub fn destination(
    base: &str,
    station: &Station,
    mount: Option<&Mount>,
    user: &str,
    password: &str,
) -> Option<(Destination, Secret)> {
    let kind = station.frontend.kind()?;
    let codec =
        mount.and_then(Mount::codec).filter(|c| super::output(kind).supports(*c)).unwrap_or(Codec::Mp3);
    let bitrate = codec.nearest(mount.and_then(|m| m.bitrate).unwrap_or(codec.default_bitrate()));
    let streamer = user.trim();
    let destination = Destination {
        name: station.name.clone(),
        kind,
        host: host_of(base)?,
        port: if kind == Kind::Icecast { STREAMER_PORT } else { STREAMER_PORT - 1 },
        mount: "/".into(),
        username: if kind == Kind::Icecast { streamer.to_string() } else { "source".into() },
        codec,
        bitrate,
        public: false,
        stream_name: station.name.clone(),
        description: station.description.clone(),
        ..Destination::default()
    };
    let password = match kind {
        Kind::Icecast => password.to_string(),
        _ => format!("{streamer}:{password}"),
    };
    Some((destination, Secret { password, admin_password: String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"[
      {"id":1,"name":"Late Show","shortcode":"late_show","description":"Talk at night","frontend":"icecast",
       "backend":"liquidsoap","listen_url":"https://radio.example/listen/late_show/radio.mp3","is_public":true,
       "mounts":[{"id":1,"name":"/radio.mp3","path":"/radio.mp3","url":"https://radio.example/listen/late_show/radio.mp3",
                  "bitrate":128,"format":"mp3","is_default":true},
                 {"id":2,"name":"/radio.ogg","url":"https://radio.example/listen/late_show/radio.ogg",
                  "bitrate":96,"format":"ogg","is_default":false}],
       "remotes":[]},
      {"id":2,"name":"Jazz","shortcode":"jazz","description":null,"frontend":"shoutcast2","mounts":[]},
      {"id":3,"name":"Relay","shortcode":"relay","frontend":"remote"}
    ]"#;

    #[test]
    fn the_stations_of_a_sample() {
        let stations = parse_stations(SAMPLE).expect("parse");
        assert_eq!(stations.len(), 3);
        let first = &stations[0];
        assert_eq!(
            (first.id, first.name.as_str(), first.frontend.clone()),
            (1, "Late Show", Frontend::Icecast)
        );
        assert_eq!(first.mounts.len(), 2);
        assert_eq!(
            first.mounts[0],
            Mount { path: "/radio.mp3".into(), format: "mp3".into(), bitrate: Some(128), default: true }
        );
        assert_eq!(first.mounts[1].path, "/radio.ogg");
        assert_eq!(stations[1].frontend, Frontend::Shoutcast);
        assert_eq!(stations[1].description, "");
        assert_eq!(stations[2].frontend, Frontend::Other("remote".into()));
    }

    #[test]
    fn something_else_is_not_a_list_of_stations() {
        assert!(parse_stations("<html>").is_err());
        assert!(parse_stations("{\"code\":403}").is_err());
        assert_eq!(parse_stations("[]").expect("empty"), Vec::new());
    }

    #[test]
    fn the_address_of_the_list() {
        assert_eq!(
            stations_url("https://radio.example/").as_deref(),
            Some("https://radio.example/api/stations")
        );
        assert_eq!(
            stations_url(" http://azura.lan:8080 ").as_deref(),
            Some("http://azura.lan:8080/api/stations")
        );
        assert_eq!(stations_url("radio.example"), None);
    }

    #[test]
    fn a_key_never_goes_unencrypted_to_a_server_that_is_not_local() {
        assert!(may_send_key("https://radio.example/api/stations"));
        assert!(may_send_key("http://192.168.1.20:8080/api/stations"));
        assert!(may_send_key("http://azura.lan/api/stations"));
        assert!(may_send_key("http://azura.local:8000/api/stations"));
        assert!(may_send_key("http://localhost/api/stations"));
        assert!(may_send_key("http://azura/api/stations"));
        assert!(may_send_key("http://[::1]:8000/api/stations"));
        assert!(!may_send_key("http://radio.example/api/stations"));
        assert!(!may_send_key("http://8.8.8.8/api/stations"));
        assert!(!may_send_key("http://192.168.1.20.evil.example/api/stations"));
        assert!(!may_send_key("ftp://x"));
        assert_eq!(fetch("http://radio.example", "secret").err(), Some(Trouble::Insecure));
        assert_eq!(fetch("radio.example", "secret").err(), Some(Trouble::BadAddress));
        assert!(Trouble::Insecure.words().contains("https://"));
    }

    #[test]
    fn the_host_of_a_panel() {
        assert_eq!(host_of("https://radio.example:8443").as_deref(), Some("radio.example"));
        assert_eq!(host_of("https://radio.example/public/late_show").as_deref(), Some("radio.example"));
    }

    #[test]
    fn a_summary_lists_the_mounts() {
        let stations = parse_stations(SAMPLE).expect("parse");
        assert_eq!(summary(&stations[0]), "Late Show · Icecast · /radio.mp3 (mp3 128), /radio.ogg (ogg 96)");
        assert_eq!(summary(&stations[1]), "Jazz · SHOUTcast");
    }

    #[test]
    fn a_destination_for_an_icecast_streamer() {
        let stations = parse_stations(SAMPLE).expect("parse");
        let (d, s) = destination(
            "https://radio.example",
            &stations[0],
            stations[0].mounts.get(1),
            "dj_baptiste",
            "pw",
        )
        .expect("destination");
        assert_eq!(
            (d.kind, d.host.as_str(), d.port, d.mount.as_str()),
            (Kind::Icecast, "radio.example", 8005, "/")
        );
        assert_eq!((d.username.as_str(), d.codec, d.bitrate), ("dj_baptiste", Codec::Opus, 96));
        assert_eq!(s.password, "pw");
    }

    #[test]
    fn a_destination_for_a_shoutcast_streamer_and_none_for_a_relay() {
        let stations = parse_stations(SAMPLE).expect("parse");
        let (d, s) =
            destination("https://radio.example", &stations[1], None, "dj", "pw").expect("destination");
        assert_eq!((d.kind, d.port, d.codec), (Kind::Shoutcast2, 8004, Codec::Mp3));
        assert_eq!(s.password, "dj:pw");
        assert!(destination("https://radio.example", &stations[2], None, "dj", "pw").is_none());
    }
}
