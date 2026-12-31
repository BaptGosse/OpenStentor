//! Who may listen: the secrets kept in a private file, the allow-list of addresses and the checks.
//!
//! Nothing here writes a key, a password or an address to a log. Comparisons of secrets go through
//! [`crate::api::token::equal`].

use std::collections::HashMap;
use std::fs;
use std::io;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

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

/// The keys of the sharing, kept in a file only its owner reads. The password is kept as a salted
/// hash.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Secrets {
    /// The random key of the private link, as 32 hexadecimal digits.
    pub key: String,
    pub user: String,
    /// `v2:<iterations>:<salt>:<hash>`, empty when there is no password.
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
                Some(("password", v)) if parse_hash(v).is_some() => secrets.password_hash = v.into(),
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

    /// Keeps the password as a hash with a new random salt; an empty password removes it.
    pub fn set_password(&mut self, password: &str) -> io::Result<()> {
        self.password_hash = if password.is_empty() { String::new() } else { hash_password(password)? };
        Ok(())
    }

    pub fn has_password(&self) -> bool {
        !self.password_hash.is_empty()
    }
}

/// Rounds of SHA-256 in a password hash; few in the tests, which make many.
const ITERATIONS: u32 = if cfg!(test) { 1_000 } else { 100_000 };
/// The most rounds a stored hash may ask for, so that a file cannot make a check last forever.
const MOST_ITERATIONS: u32 = 1_000_000;
const SALT_LEN: usize = 16;

fn derive(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut seed = Vec::with_capacity(salt.len() + password.len());
    seed.extend_from_slice(salt);
    seed.extend_from_slice(password);
    let mut digest = remote::sha256(&seed);
    let mut round = vec![0u8; 32 + seed.len()];
    round[32..].copy_from_slice(&seed);
    for _ in 1..iterations {
        round[..32].copy_from_slice(&digest);
        digest = remote::sha256(&round);
    }
    digest
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

/// The parts of a stored hash: the rounds, the salt and the hash.
fn parse_hash(stored: &str) -> Option<(u32, Vec<u8>, Vec<u8>)> {
    let mut parts = stored.split(':');
    if parts.next()? != "v2" {
        return None;
    }
    let iterations: u32 = parts.next()?.parse().ok().filter(|n| (1..=MOST_ITERATIONS).contains(n))?;
    let salt = unhex(parts.next()?).filter(|s| s.len() == SALT_LEN)?;
    let hash = unhex(parts.next()?).filter(|h| h.len() == 32)?;
    parts.next().is_none().then_some((iterations, salt, hash))
}

fn hash_with(password: &str, salt: &[u8], iterations: u32) -> String {
    format!("v2:{iterations}:{}:{}", hex(salt), hex(&derive(password.as_bytes(), salt, iterations)))
}

/// A salted, iterated hash of a password, ready to be kept.
pub fn hash_password(password: &str) -> io::Result<String> {
    let mut salt = [0u8; SALT_LEN];
    platform::random(&mut salt)?;
    Ok(hash_with(password, &salt, ITERATIONS))
}

/// Whether `password` is the one a stored hash was made from. The comparison does not stop at the
/// first difference; a stored hash that cannot be read matches nothing.
pub fn password_matches(stored: &str, password: &str) -> bool {
    let Some((iterations, salt, hash)) = parse_hash(stored) else { return false };
    token::equal(&hex(&derive(password.as_bytes(), &salt, iterations)), &hex(&hash))
}

/// Whether a user name can be used for a login: the colon separates it from the password.
pub fn user_name_is_valid(user: &str) -> bool {
    !user.is_empty() && !user.contains(':') && !user.chars().any(char::is_control)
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

/// Whether an address is one this computer shares a network with by default: the local network
/// ([`is_local`]) or the private overlay networks of the 100.64.0.0/10 block (Tailscale and the
/// like).
pub fn is_trusted(ip: IpAddr) -> bool {
    match plain(ip) {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            is_local(IpAddr::V4(v4)) || (a == 100 && (64..=127).contains(&b))
        }
        v6 => is_local(v6),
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
    /// Only these addresses; empty for any address of the local network (see [`is_trusted`]).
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
    /// Whether `peer` may even be answered: it is in the list, or, without a list, on the local
    /// network.
    pub fn admits(&self, peer: IpAddr) -> bool {
        if self.allow.is_empty() { is_trusted(peer) } else { self.allow.iter().any(|n| n.contains(peer)) }
    }

    /// Decides on a request from `peer` for a path with `query` and the `Authorization` header.
    pub fn check(&self, peer: IpAddr, query: &str, authorization: Option<&str>) -> Verdict {
        if !self.admits(peer) {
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
            let Some((given_user, given_password)) = given else { return Verdict::Unauthorized };
            let user_ok = token::equal(&given_user, user);
            let password_ok = password_matches(hash, &given_password);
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

/// Failed tries that cost nothing before the waiting starts.
pub const FREE_TRIES: u32 = 3;
const FIRST_WAIT: Duration = Duration::from_millis(250);
const LONGEST_WAIT: Duration = Duration::from_secs(5);
const FORGET_AFTER: Duration = Duration::from_secs(10 * 60);
const MOST_TRACKED: usize = 1024;

/// How long an address must wait after its `count`th failed try.
pub fn wait_after(count: u32) -> Duration {
    if count <= FREE_TRIES {
        return Duration::ZERO;
    }
    let doublings = (count - FREE_TRIES - 1).min(8);
    (FIRST_WAIT * 2u32.pow(doublings)).min(LONGEST_WAIT)
}

/// The failed tries of each address, shared by the servers of the sharing. After a few failures an
/// address is not answered for a while, a while that grows with each failure.
#[derive(Debug, Default)]
pub struct Failures {
    seen: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl Failures {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<IpAddr, (u32, Instant)>> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Notes a failed try of `peer` at `now` and says how many it has made.
    pub fn record(&self, peer: IpAddr, now: Instant) -> u32 {
        let key = plain(peer);
        let mut seen = self.lock();
        if seen.len() >= MOST_TRACKED && !seen.contains_key(&key) {
            seen.retain(|_, (_, last)| now.saturating_duration_since(*last) < FORGET_AFTER);
            if seen.len() >= MOST_TRACKED {
                return FREE_TRIES + 1;
            }
        }
        let entry = seen.entry(key).or_insert((0, now));
        if now.saturating_duration_since(entry.1) >= FORGET_AFTER {
            entry.0 = 0;
        }
        *entry = (entry.0.saturating_add(1), now);
        entry.0
    }

    /// How much longer `peer` must wait at `now` before it is answered again; zero when it may.
    pub fn wait(&self, peer: IpAddr, now: Instant) -> Duration {
        let Some((count, last)) = self.lock().get(&plain(peer)).copied() else { return Duration::ZERO };
        if now.saturating_duration_since(last) >= FORGET_AFTER {
            return Duration::ZERO;
        }
        wait_after(count).saturating_sub(now.saturating_duration_since(last))
    }

    /// Forgets the failures of `peer`, for when it got in.
    pub fn clear(&self, peer: IpAddr) {
        self.lock().remove(&plain(peer));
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
    }

    #[test]
    fn without_a_list_only_the_local_network_is_answered() {
        let open = Access::default();
        for near in [
            "192.168.1.9",
            "10.0.0.2",
            "127.0.0.1",
            "::1",
            "fe80::2",
            "fd12::5",
            "100.64.0.1",
            "100.127.255.254",
        ] {
            assert_eq!(open.check(ip(near), "", None), Verdict::Allow, "{near}");
            assert!(open.admits(ip(near)), "{near}");
        }
        for far in
            ["8.8.8.8", "93.184.216.34", "2001:db8::1", "100.63.255.255", "100.128.0.1", "::ffff:8.8.8.8"]
        {
            assert_eq!(open.check(ip(far), "", None), Verdict::Forbidden, "{far}");
            assert!(!open.admits(ip(far)), "{far}");
        }
        assert!(open.admits(ip("::ffff:192.168.1.9")));
        let listed = Access { allow: parse_list("8.8.8.0/24").expect("list"), ..Access::default() };
        assert_eq!(listed.check(ip("8.8.8.8"), "", None), Verdict::Allow);
        assert_eq!(listed.check(ip("192.168.1.9"), "", None), Verdict::Forbidden);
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
        let stored = hash_password("s3cret").expect("hash");
        let access = Access { login: Some(("ana".into(), stored)), ..Access::default() };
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
        secrets.set_password("s3cret").expect("password");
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
        secrets.set_password("").expect("password");
        assert!(!secrets.has_password());
    }

    #[test]
    fn a_password_is_salted_and_checked_against_its_hash() {
        let first = hash_password("s3cret-pass").expect("hash");
        let second = hash_password("s3cret-pass").expect("hash");
        assert_ne!(first, second);
        assert!(first.starts_with("v2:") && !first.contains("s3cret"));
        assert!(password_matches(&first, "s3cret-pass") && password_matches(&second, "s3cret-pass"));
        assert!(!password_matches(&first, "s3cret-pasS") && !password_matches(&first, ""));
        assert!(!password_matches("", "") && !password_matches("nonsense", "x"));
        let salt = [7u8; SALT_LEN];
        assert_eq!(hash_with("pw", &salt, 5), hash_with("pw", &salt, 5));
        assert_ne!(hash_with("pw", &salt, 5), hash_with("pw", &salt, 6));
        assert!(password_matches(&hash_with("pw", &salt, 5), "pw"));
    }

    #[test]
    fn a_stored_hash_cannot_ask_for_endless_work_or_be_malformed() {
        let salt = hex(&[1u8; SALT_LEN]);
        let hash = hex(&[2u8; 32]);
        assert!(parse_hash(&format!("v2:10:{salt}:{hash}")).is_some());
        assert!(parse_hash(&format!("v2:0:{salt}:{hash}")).is_none());
        assert!(parse_hash(&format!("v2:{}:{salt}:{hash}", MOST_ITERATIONS + 1)).is_none());
        assert!(parse_hash(&format!("v2:10:{salt}")).is_none());
        assert!(parse_hash(&format!("v2:10:{salt}:{hash}:more")).is_none());
        assert!(parse_hash(&format!("v1:10:{salt}:{hash}")).is_none());
        assert!(parse_hash(&format!("v2:10:abcd:{hash}")).is_none());
    }

    #[test]
    fn an_old_unsalted_password_is_dropped_so_that_it_is_asked_again() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join(SECRETS_FILE);
        let old = hex(&remote::sha256(b"s3cret"));
        fs::write(&path, format!("key=0123456789abcdef0123456789abcdef\nuser=ana\npassword={old}\n"))
            .expect("write");
        let loaded = Secrets::load(&path);
        assert_eq!(loaded.user, "ana");
        assert_eq!(loaded.key.len(), 32);
        assert!(!loaded.has_password());
        let mut renewed = loaded;
        renewed.set_password("s3cret").expect("password");
        renewed.save(&path).expect("saved");
        let again = Secrets::load(&path);
        assert!(again.has_password() && password_matches(&again.password_hash, "s3cret"));
    }

    #[test]
    fn a_user_name_with_a_colon_cannot_be_used() {
        assert!(user_name_is_valid("ana"));
        assert!(user_name_is_valid("ana b"));
        assert!(!user_name_is_valid("ana:b"));
        assert!(!user_name_is_valid(""));
        assert!(!user_name_is_valid("a\nb"));
    }

    #[test]
    fn a_password_with_a_colon_still_works() {
        let stored = hash_password("pa:ss:word").expect("hash");
        let access = Access { login: Some(("ana".into(), stored)), ..Access::default() };
        let header = format!("Basic {}", STANDARD.encode("ana:pa:ss:word"));
        assert_eq!(access.check(ip("192.168.1.9"), "", Some(&header)), Verdict::Allow);
    }

    #[test]
    fn the_wait_grows_with_the_failures_and_stops_growing() {
        for count in 0..=FREE_TRIES {
            assert_eq!(wait_after(count), Duration::ZERO);
        }
        assert_eq!(wait_after(FREE_TRIES + 1), Duration::from_millis(250));
        assert_eq!(wait_after(FREE_TRIES + 2), Duration::from_millis(500));
        assert_eq!(wait_after(FREE_TRIES + 3), Duration::from_secs(1));
        assert_eq!(wait_after(FREE_TRIES + 20), LONGEST_WAIT);
        assert_eq!(wait_after(u32::MAX), LONGEST_WAIT);
    }

    #[test]
    fn an_address_that_keeps_failing_is_made_to_wait_and_forgiven_later() {
        let failures = Failures::default();
        let (bad, other) = (ip("192.168.1.50"), ip("192.168.1.51"));
        let start = Instant::now();
        for n in 1..=FREE_TRIES {
            assert_eq!(failures.record(bad, start), n);
            assert_eq!(failures.wait(bad, start), Duration::ZERO);
        }
        assert_eq!(failures.record(bad, start), FREE_TRIES + 1);
        assert_eq!(failures.wait(bad, start), Duration::from_millis(250));
        assert_eq!(failures.wait(bad, start + Duration::from_millis(100)), Duration::from_millis(150));
        assert_eq!(failures.wait(bad, start + Duration::from_millis(250)), Duration::ZERO);
        failures.record(bad, start);
        assert_eq!(failures.wait(bad, start), Duration::from_millis(500));
        assert_eq!(failures.wait(other, start), Duration::ZERO);
        assert_eq!(failures.wait(ip("::ffff:192.168.1.50"), start), Duration::from_millis(500));
        failures.clear(bad);
        assert_eq!(failures.wait(bad, start), Duration::ZERO);
        assert_eq!(failures.record(bad, start), 1);
        let later = start + FORGET_AFTER + Duration::from_secs(1);
        assert_eq!(failures.record(bad, later), 1);
    }

    #[test]
    fn the_failures_kept_are_bounded() {
        let failures = Failures::default();
        let now = Instant::now();
        for n in 0..(MOST_TRACKED as u32 + 50) {
            failures.record(IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + n)), now);
        }
        assert!(failures.lock().len() <= MOST_TRACKED);
    }
}
