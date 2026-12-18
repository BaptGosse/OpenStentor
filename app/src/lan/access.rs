//! Who may listen: the secrets kept in a private file, the allow-list of addresses and the checks.
//!
//! Nothing here writes a key, a password or an address to a log. Comparisons of secrets go through
//! [`crate::api::token::equal`].

use std::fs;
use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use openstentor_i18n::tr;

use crate::api::{remote, token};
use crate::{paths, platform};

pub const SECRETS_FILE: &str = "lan-secrets";

pub fn secrets_path() -> PathBuf {
    paths::config_dir().join(SECRETS_FILE)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The keys of the sharing, kept in a file only its owner reads. The password is kept as a hash.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Secrets {
    /// The random key of the private link, as 32 hexadecimal digits.
    pub key: String,
    pub user: String,
    pub password_hash: String,
}

impl Secrets {
    pub fn load(path: &Path) -> Secrets {
        let mut secrets = Secrets::default();
        for line in fs::read_to_string(path).unwrap_or_default().lines() {
            match line.split_once('=') {
                Some(("key", v)) if v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    secrets.key = v.into();
                }
                Some(("user", v)) => secrets.user = v.into(),
                Some(("password", v)) if v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    secrets.password_hash = v.into();
                }
                _ => {}
            }
        }
        secrets
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let mut file = platform::create_private(path)?;
        let text = format!("key={}\nuser={}\npassword={}\n", self.key, self.user, self.password_hash);
        io::Write::write_all(&mut file, text.as_bytes())
    }

    /// Makes a new key from the random source of the system.
    pub fn renew_key(&mut self) -> io::Result<()> {
        let mut bytes = [0u8; 16];
        platform::random(&mut bytes)?;
        self.key = hex(&bytes);
        Ok(())
    }

    pub fn set_password(&mut self, password: &str) {
        self.password_hash = if password.is_empty() { String::new() } else { hash_password(password) };
    }

    pub fn has_password(&self) -> bool {
        !self.password_hash.is_empty()
    }
}

fn hash_password(password: &str) -> String {
    hex(&remote::sha256(password.as_bytes()))
}

/// One address or a range of addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Net {
    ip: IpAddr,
    bits: u8,
}

fn plain(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4),
        v4 => v4,
    }
}

impl Net {
    /// `192.168.1.5`, `192.168.1.0/24`, `fe80::1` or `fd00::/8`.
    pub fn parse(text: &str) -> Option<Net> {
        let (address, bits) = match text.trim().split_once('/') {
            Some((a, b)) => (a, Some(b.trim().parse::<u8>().ok()?)),
            None => (text.trim(), None),
        };
        let ip = plain(address.trim().parse::<IpAddr>().ok()?);
        let widest = if ip.is_ipv4() { 32 } else { 128 };
        let bits = bits.unwrap_or(widest);
        (bits <= widest).then_some(Net { ip, bits })
    }

    pub fn contains(&self, other: IpAddr) -> bool {
        match (self.ip, plain(other)) {
            (IpAddr::V4(a), IpAddr::V4(b)) => {
                let mask = if self.bits == 0 { 0 } else { u32::MAX << (32 - u32::from(self.bits)) };
                u32::from(a) & mask == u32::from(b) & mask
            }
            (IpAddr::V6(a), IpAddr::V6(b)) => {
                let mask = if self.bits == 0 { 0 } else { u128::MAX << (128 - u32::from(self.bits)) };
                u128::from(a) & mask == u128::from(b) & mask
            }
            _ => false,
        }
    }
}

/// A list of addresses, written one after the other and separated by spaces, commas or lines.
/// The error names the first entry that is not an address.
pub fn parse_list(text: &str) -> Result<Vec<Net>, String> {
    text.split([',', ' ', '\n', ';'])
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(|e| {
            Net::parse(e).ok_or_else(|| {
                tr!("\"{entry}\" is not an address or a range such as 192.168.1.0/24", entry = e)
            })
        })
        .collect()
}

/// Whether an address belongs to the local network: private, link-local, loopback, multicast or
/// broadcast.
pub fn is_local(ip: IpAddr) -> bool {
    match plain(ip) {
        IpAddr::V4(v4) => {
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
        }
        IpAddr::V6(v6) => {
            let first = v6.segments()[0];
            v6.is_loopback() || v6.is_multicast() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
        }
    }
}

/// What the checks decide about a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    /// A user name and a password are asked for.
    Unauthorized,
    Forbidden,
}

/// The rules a request is checked against.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Access {
    /// Only these addresses; empty for anyone.
    pub allow: Vec<Net>,
    /// The key of the private link, when it is on.
    pub key: Option<String>,
    /// A user name and the hash of the password, when they are on.
    pub login: Option<(String, String)>,
}

fn query_key(query: &str) -> &str {
    query.split('&').find_map(|pair| pair.strip_prefix("key=")).unwrap_or("")
}

impl Access {
    /// Decides on a request from `peer` for a path with `query` and the `Authorization` header.
    pub fn check(&self, peer: IpAddr, query: &str, authorization: Option<&str>) -> Verdict {
        if !self.allow.is_empty() && !self.allow.iter().any(|n| n.contains(peer)) {
            return Verdict::Forbidden;
        }
        let key_ok = self.key.as_ref().is_none_or(|key| token::equal(query_key(query), key));
        if !key_ok {
            return Verdict::Forbidden;
        }
        if let Some((user, hash)) = &self.login {
            let given = authorization
                .and_then(|h| h.strip_prefix("Basic "))
                .and_then(|b| STANDARD.decode(b.trim()).ok())
                .and_then(|d| String::from_utf8(d).ok())
                .and_then(|t| t.split_once(':').map(|(u, p)| (u.to_string(), p.to_string())));
            let (given_user, given_password) = given.unwrap_or_default();
            let user_ok = token::equal(&given_user, user);
            let password_ok = token::equal(&hash_password(&given_password), hash);
            if !(user_ok & password_ok) {
                return Verdict::Unauthorized;
            }
        }
        Verdict::Allow
    }

    /// Who can listen, in words.
    pub fn who(&self) -> String {
        match (self.allow.is_empty(), self.key.is_some(), self.login.is_some()) {
            (true, false, false) => tr!("Anyone on your network"),
            (false, false, false) => tr!("Only these addresses"),
            (_, true, false) => tr!("Only with the private link"),
            (_, _, true) => tr!("Only with the user name and the password"),
        }
    }
}

/// An IPv4 address of this computer on the local network, found without sending anything.
pub fn lan_ip() -> Option<Ipv4Addr> {
    let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() && !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().expect("address")
    }

    #[test]
    fn ranges_match_their_addresses() {
        let net = Net::parse("192.168.1.0/24").expect("net");
        assert!(net.contains(ip("192.168.1.77")));
        assert!(!net.contains(ip("192.168.2.1")));
        let one = Net::parse("10.0.0.5").expect("one");
        assert!(one.contains(ip("10.0.0.5")) && !one.contains(ip("10.0.0.6")));
        assert!(Net::parse("0.0.0.0/0").expect("all").contains(ip("8.8.8.8")));
        let v6 = Net::parse("fd00::/8").expect("v6");
        assert!(v6.contains(ip("fd12::1")) && !v6.contains(ip("fe80::1")));
        assert!(Net::parse("10.0.0.0/24").expect("v4").contains(ip("::ffff:10.0.0.9")));
        assert!(Net::parse("10.0.0.0/33").is_none());
        assert!(Net::parse("nonsense").is_none());
    }

    #[test]
    fn a_list_names_its_first_mistake() {
        assert_eq!(parse_list("192.168.1.0/24, 10.0.0.1\nfe80::1").expect("list").len(), 3);
        assert!(parse_list("").expect("empty").is_empty());
        assert!(parse_list("192.168.1.1, bob").expect_err("mistake").contains("bob"));
    }

    #[test]
    fn the_local_network_is_told_from_the_internet() {
        for local in [
            "192.168.0.4",
            "10.1.2.3",
            "172.16.0.1",
            "169.254.1.1",
            "127.0.0.1",
            "239.255.1.1",
            "255.255.255.255",
            "fd00::1",
            "fe80::1",
            "::1",
        ] {
            assert!(is_local(ip(local)), "{local}");
        }
        for far in ["8.8.8.8", "93.184.216.34", "2001:db8::1", "172.32.0.1"] {
            assert!(!is_local(ip(far)), "{far}");
        }
    }

    #[test]
    fn the_allow_list_refuses_other_addresses() {
        let access = Access { allow: parse_list("192.168.1.0/24").expect("list"), ..Access::default() };
        assert_eq!(access.check(ip("192.168.1.9"), "", None), Verdict::Allow);
        assert_eq!(access.check(ip("192.168.2.9"), "", None), Verdict::Forbidden);
        assert_eq!(Access::default().check(ip("8.8.8.8"), "", None), Verdict::Allow);
    }

    #[test]
    fn the_private_link_needs_its_key() {
        let access = Access { key: Some("0123456789abcdef0123456789abcdef".into()), ..Access::default() };
        let me = ip("192.168.1.9");
        assert_eq!(access.check(me, "key=0123456789abcdef0123456789abcdef", None), Verdict::Allow);
        assert_eq!(access.check(me, "a=1&key=0123456789abcdef0123456789abcdef", None), Verdict::Allow);
        assert_eq!(access.check(me, "", None), Verdict::Forbidden);
        assert_eq!(access.check(me, "key=0123456789abcdef0123456789abcdee", None), Verdict::Forbidden);
        assert_eq!(access.check(me, "key=", None), Verdict::Forbidden);
    }

    #[test]
    fn a_user_and_a_password_are_checked_together() {
        let access = Access { login: Some(("ana".into(), hash_password("s3cret"))), ..Access::default() };
        let me = ip("192.168.1.9");
        let header = |u: &str, p: &str| format!("Basic {}", STANDARD.encode(format!("{u}:{p}")));
        assert_eq!(access.check(me, "", Some(&header("ana", "s3cret"))), Verdict::Allow);
        assert_eq!(access.check(me, "", Some(&header("ana", "nope"))), Verdict::Unauthorized);
        assert_eq!(access.check(me, "", Some(&header("bob", "s3cret"))), Verdict::Unauthorized);
        assert_eq!(access.check(me, "", Some("Basic !!!")), Verdict::Unauthorized);
        assert_eq!(access.check(me, "", Some("Bearer x")), Verdict::Unauthorized);
        assert_eq!(access.check(me, "", None), Verdict::Unauthorized);
    }

    #[test]
    fn who_can_listen_is_said_in_words() {
        assert_eq!(Access::default().who(), "Anyone on your network");
        let list = Access { allow: parse_list("10.0.0.1").expect("list"), ..Access::default() };
        assert_eq!(list.who(), "Only these addresses");
        let key = Access { key: Some("k".into()), ..Access::default() };
        assert_eq!(key.who(), "Only with the private link");
    }

    #[test]
    fn secrets_are_kept_in_a_file_without_the_password() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join(SECRETS_FILE);
        let mut secrets = Secrets::default();
        secrets.renew_key().expect("key");
        secrets.user = "ana".into();
        secrets.set_password("s3cret");
        secrets.save(&path).expect("saved");
        let text = fs::read_to_string(&path).expect("read");
        assert!(!text.contains("s3cret"));
        assert_eq!(secrets.key.len(), 32);
        assert_eq!(Secrets::load(&path), secrets);
        let mut other = secrets.clone();
        other.renew_key().expect("key");
        assert_ne!(other.key, secrets.key);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&path).expect("meta").permissions().mode() & 0o077, 0);
        }
        secrets.set_password("");
        assert!(!secrets.has_password());
    }
}
