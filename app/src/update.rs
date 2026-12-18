//! Looking for a newer version of OpenStentor.
//!
//! One look is one ordinary HTTPS request to the site, for a small file that names the latest
//! release. Nothing is downloaded or run: the person is told, and goes to the download page or waits
//! for the package manager of the system. The request carries the user agent `OpenStentor` and
//! nothing else, so it says neither the version, the system nor any identifier.
//!
//! The rules that decide when to look, and what to say, are plain functions of values given to them
//! (the clock, the answer, the path of the program), so that they are tested without a network.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::paths;

/// The file that names the latest release, written when the site is built.
pub const ADDRESS: &str = "https://openstentor.baptgosse.eu/version.json";
/// The page the button of a new version opens.
pub const DOWNLOADS: &str = "https://openstentor.baptgosse.eu/downloads/";
const AGENT: &str = "OpenStentor";
/// The largest answer that is read, in bytes.
const LIMIT: usize = 4096;
/// The longest a look may take, from the first byte sent to the last one read.
const TIMEOUT: Duration = Duration::from_secs(10);
/// Seconds between two automatic looks at most.
pub const DAY: u64 = 24 * 60 * 60;
/// Seconds the application runs before it may look by itself.
pub const WAIT: u64 = 60;
/// The files that add the package repositories of OpenStentor to a system: without one of them, a
/// package was installed from its file and nothing brings the next one.
const REPOSITORIES: [&str; 7] = [
    "/etc/yum.repos.d/baptgosse.repo",
    "/etc/yum.repos.d/openstentor.repo",
    "/etc/zypp/repos.d/baptgosse.repo",
    "/etc/apt/sources.list.d/baptgosse.sources",
    "/etc/apt/sources.list.d/openstentor.sources",
    "/etc/pacman.d/baptgosse-mirrorlist",
    "/etc/pacman.d/openstentor-mirrorlist",
];
const MOST_NUMBERS: usize = 4;
const MOST_DIGITS: usize = 9;
/// The version a simulated look finds: the next minor version after this one.
pub fn simulated() -> String {
    let mut numbers = env!("CARGO_PKG_VERSION").split('.').map(|n| n.parse::<u64>().unwrap_or(0));
    let major = numbers.next().unwrap_or(0);
    let minor = numbers.next().unwrap_or(0);
    format!("{major}.{}.0", minor + 1)
}

/// A version made of plain numbers separated by dots, compared as numbers: `0.10.0` is newer than
/// `0.9.0`, and `1.2` is the same as `1.2.0`.
#[derive(Clone, Debug)]
pub struct Version {
    text: String,
    numbers: Vec<u64>,
}

impl Version {
    /// Reads `text`, which must be one to four numbers of at most nine digits, joined by single dots.
    pub fn parse(text: &str) -> Option<Version> {
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() > MOST_NUMBERS {
            return None;
        }
        let mut numbers = Vec::with_capacity(parts.len());
        for part in parts {
            if part.is_empty() || part.len() > MOST_DIGITS || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            numbers.push(part.parse().ok()?);
        }
        Some(Version { text: text.to_string(), numbers })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The numbers without the zeros that end them, which do not change the order.
    fn key(&self) -> &[u64] {
        let end = self.numbers.iter().rposition(|n| *n != 0).map_or(0, |i| i + 1);
        &self.numbers[..end]
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Version) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Version) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Version) -> std::cmp::Ordering {
        self.key().cmp(other.key())
    }
}

/// How the program came to this computer, as far as it matters for an update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// A package of the system, with a repository that brings the next one.
    System,
    /// A snap that came from the store.
    Snap,
    /// Enclosed without the network, so it cannot look.
    Flatpak,
    Nix,
    Homebrew,
    /// An installer, a package installed from its file, an archive, an AppImage, a build of the
    /// person's own, or anything not known.
    Own,
}

impl Install {
    /// Whether a package manager of the system brings the next version. Nix does not: the flake of
    /// OpenStentor moves only when the person updates it.
    pub fn managed(self) -> bool {
        matches!(self, Install::System | Install::Snap | Install::Homebrew)
    }

    /// Whether the program may reach the site at all.
    pub fn can_look(self) -> bool {
        self != Install::Flatpak
    }

    /// How this run was installed. `variable` reads the environment and `exists` the file system. The
    /// variables of a snap or an AppImage count only when the program runs from inside it, since a
    /// program started from a snap terminal inherits them. The revision of a snap installed from its
    /// file starts with an `x`.
    pub fn of(
        program: &Path,
        variable: impl Fn(&str) -> Option<String>,
        exists: impl Fn(&str) -> bool,
    ) -> Install {
        let inside = |name: &str| {
            variable(name).is_some_and(|folder| !folder.is_empty() && program.starts_with(folder))
        };
        if variable("APPIMAGE").is_some() && inside("APPDIR") {
            Install::Own
        } else if inside("SNAP") {
            if variable("SNAP_REVISION").is_some_and(|r| r.starts_with('x')) {
                Install::Own
            } else {
                Install::Snap
            }
        } else if variable("FLATPAK_ID").is_some() {
            Install::Flatpak
        } else if program.starts_with("/nix/store") {
            Install::Nix
        } else if is_homebrew(program) {
            Install::Homebrew
        } else if program.starts_with("/usr/bin") && REPOSITORIES.iter().any(|file| exists(file)) {
            Install::System
        } else {
            Install::Own
        }
    }

    pub fn here() -> Install {
        match env::current_exe() {
            Ok(program) => Install::of(
                &program,
                |name| env::var_os(name).map(|value| value.to_string_lossy().into_owned()),
                |file| Path::new(file).exists(),
            ),
            Err(_) => Install::Own,
        }
    }
}

fn is_homebrew(program: &Path) -> bool {
    program.starts_with("/opt/homebrew")
        || program.starts_with("/home/linuxbrew/.linuxbrew")
        || program.components().any(|part| part.as_os_str() == "Cellar")
}

/// What a look found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub current: String,
    pub latest: String,
    pub newer: bool,
}

/// Why a look came back with nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The program runs in an enclosure that has no network.
    Enclosed,
    /// The computer could not reach the site.
    Offline,
    /// The site did not answer in time, or answered with an error.
    NoAnswer,
    /// The answer was not the small file that was asked for, or the address was not https.
    Unreadable,
}

/// The one sentence that says what a look found.
pub fn sentence(verdict: &Verdict, install: Install) -> String {
    if !verdict.newer {
        tr!("You have the latest version.")
    } else if install.managed() {
        tr!(
            "OpenStentor {version} is out. The package manager of your system will bring it.",
            version = verdict.latest
        )
    } else {
        tr!("OpenStentor {version} is out.", version = verdict.latest)
    }
}

/// The one sentence that says why a look could not be made.
pub fn failure_sentence(failure: Failure) -> String {
    match failure {
        Failure::Enclosed => {
            tr!(
                "The Flatpak has no access to the network, so it cannot look. The download page shows the latest version."
            )
        }
        Failure::Offline => tr!("Could not look for a new version: there is no network."),
        Failure::NoAnswer => tr!("Could not look for a new version: the site did not answer."),
        Failure::Unreadable => {
            tr!("Could not look for a new version: the answer of the site cannot be read.")
        }
    }
}

#[derive(Deserialize)]
struct Answer {
    version: String,
}

/// Compares the version in `current` with the one the site named in `body`. An answer over 4 KB, one
/// that is not the expected JSON, and a version that is not plain numbers with dots are refused.
pub fn judge(current: &str, body: &[u8]) -> Result<Verdict, Failure> {
    if body.len() > LIMIT {
        return Err(Failure::Unreadable);
    }
    let answer: Answer = serde_json::from_slice(body).map_err(|_| Failure::Unreadable)?;
    let latest = Version::parse(&answer.version).ok_or(Failure::Unreadable)?;
    let mine = Version::parse(current).ok_or(Failure::Unreadable)?;
    Ok(Verdict { current: current.to_string(), latest: answer.version, newer: latest > mine })
}

fn secure(address: &str) -> bool {
    address.get(..8).is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
}

/// `ring` has no post-quantum algorithms, hence the deprecation, but builds on every system served here
/// without cmake or nasm.
#[allow(deprecated)]
fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .https_only(true)
        .max_redirects(0)
        .user_agent(AGENT)
        .tls_config(tls)
        .build()
        .into()
}

fn failure_of(error: &ureq::Error) -> Failure {
    match error {
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => Failure::Offline,
        ureq::Error::Io(e)
            if matches!(
                e.kind(),
                io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::NetworkUnreachable
                    | io::ErrorKind::HostUnreachable
                    | io::ErrorKind::NotConnected
            ) =>
        {
            Failure::Offline
        }
        ureq::Error::BodyExceedsLimit(_) => Failure::Unreadable,
        _ => Failure::NoAnswer,
    }
}

/// Asks `address` for the file that names the latest release and compares it with `current`. Blocks
/// for ten seconds at most, so it belongs on a thread of its own.
pub fn look_at(address: &str, current: &str) -> Result<Verdict, Failure> {
    if !secure(address) {
        return Err(Failure::Unreadable);
    }
    let response = agent().get(address).call().map_err(|e| failure_of(&e))?;
    let mut body = Vec::new();
    response
        .into_body()
        .into_reader()
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut body)
        .map_err(|_| Failure::NoAnswer)?;
    judge(current, &body)
}

/// A look at the site for the version that runs.
pub fn look() -> Result<Verdict, Failure> {
    look_at(ADDRESS, env!("CARGO_PKG_VERSION"))
}

/// What a simulated look finds, for the pictures and the tests of the interface: it never uses the
/// network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Simulation {
    Latest,
    Newer,
    /// A newer version, for a program that a package manager keeps.
    Package,
    /// A Flatpak, which has no network.
    Enclosed,
    Offline,
    NoAnswer,
    Unreadable,
}

impl Simulation {
    pub fn named(name: &str) -> Option<Simulation> {
        Some(match name {
            "latest" => Simulation::Latest,
            "new" => Simulation::Newer,
            "package" => Simulation::Package,
            "enclosed" => Simulation::Enclosed,
            "offline" => Simulation::Offline,
            "no-answer" => Simulation::NoAnswer,
            "unreadable" => Simulation::Unreadable,
            _ => return None,
        })
    }

    /// The one that a command line names with `--state update=NAME`, or the latest version.
    pub fn from_states(states: &[String]) -> Simulation {
        states
            .iter()
            .find_map(|state| state.strip_prefix("update=").and_then(Simulation::named))
            .unwrap_or(Simulation::Latest)
    }

    pub fn look(self) -> (Result<Verdict, Failure>, Install) {
        let current = env!("CARGO_PKG_VERSION");
        let found = |newer: bool| -> Result<Verdict, Failure> {
            let latest = if newer { simulated() } else { current.to_string() };
            Ok(Verdict { current: current.to_string(), latest, newer })
        };
        match self {
            Simulation::Latest => (found(false), Install::Own),
            Simulation::Newer => (found(true), Install::Own),
            Simulation::Package => (found(true), Install::System),
            Simulation::Enclosed => (Err(Failure::Enclosed), Install::Flatpak),
            Simulation::Offline => (Err(Failure::Offline), Install::Own),
            Simulation::NoAnswer => (Err(Failure::NoAnswer), Install::Own),
            Simulation::Unreadable => (Err(Failure::Unreadable), Install::Own),
        }
    }
}

/// A look, simulated when `simulation` is given.
pub fn check(simulation: Option<Simulation>) -> (Result<Verdict, Failure>, Install) {
    match simulation {
        Some(simulation) => simulation.look(),
        None => {
            let install = Install::here();
            (if install.can_look() { look() } else { Err(Failure::Enclosed) }, install)
        }
    }
}

/// Seconds since 1970 on the clock of this computer.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

/// Whether the application should look by itself now: the person asked for it, no recording runs,
/// the application has run for a minute, and the last look was a day ago or more. A last look in the
/// far future means the clock was set back, and does not hold the next one off.
pub fn due(daily: bool, recording: bool, last_look: Option<u64>, opened: u64, now: u64) -> bool {
    let rested = match last_look {
        None => true,
        Some(last) => now >= last.saturating_add(DAY) || last > now.saturating_add(DAY),
    };
    daily && !recording && now >= opened.saturating_add(WAIT) && rested
}

/// What is kept between two runs: when the last look was made, and the version the person was
/// told about, which is never told again.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    pub last_look: Option<u64>,
    pub told: String,
}

pub const FILE: &str = "update.json";

pub fn memory_path() -> PathBuf {
    paths::state_dir().join(FILE)
}

impl Memory {
    /// What `path` holds; a missing or unreadable file gives an empty memory.
    pub fn load(path: &Path) -> Memory {
        fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string(self).map_err(io::Error::other)?;
        let partial = path.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, path)
    }

    /// Whether `version` is one the person has not been told about.
    pub fn is_news(&self, version: &str) -> bool {
        self.told != version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::parse(text).expect("a version")
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(version("0.10.0") > version("0.9.0"));
        assert!(version("0.4.2") > version("0.4.1"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version("0.4.1") < version("0.4.1.1"));
        assert_eq!(version("1.2"), version("1.2.0"));
        assert_eq!(version("1"), version("1.0.0.0"));
        assert_eq!(version("0.4.1").cmp(&version("0.4.1.0")), std::cmp::Ordering::Equal);
        assert_eq!(version("0.5.0").as_str(), "0.5.0");
    }

    #[test]
    fn only_plain_numbers_with_dots_are_a_version() {
        for bad in [
            "",
            ".",
            "1.",
            ".1",
            "1..2",
            " 1.2",
            "1.2 ",
            "v1.2",
            "1.2-beta",
            "1.2+3",
            "1.2.3.4.5",
            "1.x",
            "-1",
            "1_000",
            "1234567890",
            "\u{661}.\u{662}",
            "1.2\n",
        ] {
            assert!(Version::parse(bad).is_none(), "{bad:?}");
        }
        for good in ["0", "1.2", "0.4.1", "10.20.30.40", "123456789.0"] {
            assert!(Version::parse(good).is_some(), "{good:?}");
        }
    }

    #[test]
    fn a_newer_and_an_equal_version_are_told_apart() {
        let newer = judge("0.4.1", br#"{"version":"0.5.0","date":"2026-12-18"}"#).expect("verdict");
        assert_eq!(newer, Verdict { current: "0.4.1".into(), latest: "0.5.0".into(), newer: true });
        let same = judge("0.4.1", br#"{"version":"0.4.1","date":"2026-12-18"}"#).expect("verdict");
        assert!(!same.newer);
        let older = judge("0.5.0", br#"{"version":"0.4.1"}"#).expect("verdict");
        assert!(!older.newer, "a build that is ahead of the site has nothing to update");
        assert!(judge("0.9.0", br#"{"version":"0.10.0"}"#).expect("verdict").newer);
    }

    #[test]
    fn a_bad_answer_is_refused() {
        let refused = |body: &[u8]| judge("0.4.1", body).expect_err("refused");
        assert_eq!(refused(b""), Failure::Unreadable);
        assert_eq!(refused(b"<html>moved</html>"), Failure::Unreadable);
        assert_eq!(refused(br#"{"date":"2026-12-18"}"#), Failure::Unreadable);
        assert_eq!(refused(br#"{"version":null,"date":null}"#), Failure::Unreadable);
        assert_eq!(refused(br#"{"version":5}"#), Failure::Unreadable);
        assert_eq!(refused(br#"{"version":"0.5.0-rc1"}"#), Failure::Unreadable);
        assert_eq!(refused(br#"{"version":"latest"}"#), Failure::Unreadable);
        assert_eq!(refused(br#"{"version":"1.2.3.4.5"}"#), Failure::Unreadable);
        assert_eq!(judge("not a version", br#"{"version":"0.5.0"}"#), Err(Failure::Unreadable));
    }

    #[test]
    fn an_answer_over_four_kilobytes_is_refused_even_when_it_is_valid() {
        let padding = " ".repeat(LIMIT);
        let long = format!(r#"{{"version":"0.5.0"{padding}}}"#);
        assert!(long.len() > LIMIT);
        assert_eq!(judge("0.4.1", long.as_bytes()), Err(Failure::Unreadable));
        let exact = format!(r#"{{"version":"0.5.0"{}}}"#, " ".repeat(LIMIT - 19));
        assert_eq!(exact.len(), LIMIT);
        assert!(judge("0.4.1", exact.as_bytes()).expect("verdict").newer);
    }

    #[test]
    fn an_address_that_is_not_https_is_refused_before_anything_is_sent() {
        for bad in [
            "http://openstentor.baptgosse.eu/version.json",
            "ftp://openstentor.baptgosse.eu/version.json",
            "file:///etc/passwd",
            "//openstentor.baptgosse.eu/version.json",
            "openstentor.baptgosse.eu/version.json",
            "",
            "https:/",
        ] {
            assert_eq!(look_at(bad, "0.4.1"), Err(Failure::Unreadable), "{bad:?}");
        }
        assert!(secure(ADDRESS) && secure(DOWNLOADS) && secure("HTTPS://example.org/"));
    }

    fn how(program: &str, set: &[&str]) -> Install {
        how_with(program, set, &["/etc/apt/sources.list.d/baptgosse.sources"])
    }

    /// `set` holds names, or `NAME=VALUE`.
    fn how_with(program: &str, set: &[&str], files: &[&str]) -> Install {
        let variable = |name: &str| {
            set.iter().find_map(|entry| {
                let (key, value) = entry.split_once('=').unwrap_or((entry, "1"));
                (key == name).then(|| value.to_string())
            })
        };
        Install::of(Path::new(program), variable, |file| files.contains(&file))
    }

    #[test]
    fn a_package_installed_from_its_file_is_offered_a_download() {
        assert_eq!(how_with("/usr/bin/openstentor", &[], &[]), Install::Own);
        for file in REPOSITORIES {
            assert_eq!(how_with("/usr/bin/openstentor", &[], &[file]), Install::System);
        }
        let snap = "/snap/openstentor/x1/bin/openstentor";
        assert_eq!(how_with(snap, &["SNAP=/snap/openstentor/x1", "SNAP_REVISION=x1"], &[]), Install::Own);
        let snap = "/snap/openstentor/12/bin/openstentor";
        assert_eq!(how_with(snap, &["SNAP=/snap/openstentor/12", "SNAP_REVISION=12"], &[]), Install::Snap);
    }

    #[test]
    fn a_flatpak_does_not_look_and_shows_the_download_page() {
        assert!(!Install::Flatpak.can_look() && !Install::Flatpak.managed());
        assert!(Install::Own.can_look() && Install::System.can_look());
        assert_eq!(Simulation::Enclosed.look(), (Err(Failure::Enclosed), Install::Flatpak));
    }

    #[test]
    fn the_way_the_program_was_installed_is_read_from_where_it_runs() {
        assert_eq!(how("/usr/bin/openstentor", &[]), Install::System);
        assert_eq!(how("/nix/store/abc123-openstentor-0.4.1/bin/openstentor", &[]), Install::Nix);
        assert_eq!(how("/opt/homebrew/Cellar/openstentor/0.4.1/bin/openstentor", &[]), Install::Homebrew);
        assert_eq!(how("/usr/local/Cellar/openstentor/0.4.1/bin/openstentor", &[]), Install::Homebrew);
        assert_eq!(how("/home/linuxbrew/.linuxbrew/bin/openstentor", &[]), Install::Homebrew);
        assert_eq!(
            how("/snap/openstentor/12/bin/openstentor", &["SNAP=/snap/openstentor/12"]),
            Install::Snap
        );
        assert_eq!(how("/app/bin/openstentor", &["FLATPAK_ID"]), Install::Flatpak);
    }

    #[test]
    fn what_the_person_put_there_is_offered_a_download() {
        assert_eq!(how("/home/ana/Downloads/openstentor", &[]), Install::Own);
        assert_eq!(how("/usr/local/bin/openstentor", &[]), Install::Own);
        assert_eq!(how("/opt/openstentor/openstentor", &[]), Install::Own);
        assert_eq!(how("/home/ana/OpenStentor/target/release/openstentor", &[]), Install::Own);
        assert_eq!(how("/usr/binary/openstentor", &[]), Install::Own);
        assert_eq!(how("C:\\Program Files\\OpenStentor\\openstentor.exe", &[]), Install::Own);
        let mount = ["APPIMAGE=/home/ana/OpenStentor.AppImage", "APPDIR=/tmp/.mount_OpenStxyz"];
        assert_eq!(how("/tmp/.mount_OpenStxyz/usr/bin/openstentor", &mount), Install::Own);
        assert!(!Install::Own.managed());
        assert!(!Install::Nix.managed(), "the flake moves only when the person updates it");
        for packaged in [Install::System, Install::Snap, Install::Homebrew] {
            assert!(packaged.managed());
        }
    }

    #[test]
    fn variables_inherited_from_a_snap_or_an_appimage_do_not_count() {
        let terminal = ["SNAP=/snap/code/180", "SNAP_REVISION=180"];
        assert_eq!(how("/usr/bin/openstentor", &terminal), Install::System);
        assert_eq!(how("/home/ana/Downloads/openstentor", &terminal), Install::Own);
        let launcher = ["APPIMAGE=/home/ana/Launcher.AppImage", "APPDIR=/tmp/.mount_Launchabc"];
        assert_eq!(how("/usr/bin/openstentor", &launcher), Install::System);
        assert_eq!(how("/usr/bin/openstentor", &["SNAP="]), Install::System);
    }

    #[test]
    fn the_sentence_names_the_package_manager_instead_of_a_download() {
        let newer = Verdict { current: "0.4.1".into(), latest: "0.5.0".into(), newer: true };
        assert_eq!(sentence(&newer, Install::Own), "OpenStentor 0.5.0 is out.");
        assert_eq!(
            sentence(&newer, Install::System),
            "OpenStentor 0.5.0 is out. The package manager of your system will bring it."
        );
        let same = Verdict { newer: false, latest: "0.4.1".into(), ..newer };
        assert_eq!(sentence(&same, Install::System), "You have the latest version.");
    }

    const HOUR: u64 = 3600;

    #[test]
    fn the_application_looks_by_itself_once_a_day_at_most() {
        let (opened, day) = (1_000_000, DAY);
        assert!(due(true, false, None, opened, opened + WAIT));
        assert!(!due(true, false, Some(opened + 100), opened, opened + 100 + day - 1));
        assert!(due(true, false, Some(opened + 100), opened, opened + 100 + day));
        assert!(!due(true, false, Some(opened + HOUR), opened, opened + 2 * HOUR));
        assert!(due(true, false, Some(opened - day - 1), opened, opened + WAIT));
    }

    #[test]
    fn it_never_looks_at_the_moment_of_opening() {
        let opened = 5_000_000;
        assert!(!due(true, false, None, opened, opened));
        assert!(!due(true, false, None, opened, opened + WAIT - 1));
        assert!(due(true, false, None, opened, opened + WAIT));
    }

    #[test]
    fn it_does_not_look_when_it_was_not_asked_or_while_a_recording_runs() {
        let opened = 5_000_000;
        let later = opened + DAY * 3;
        assert!(!due(false, false, None, opened, later));
        assert!(!due(true, true, None, opened, later));
        assert!(due(true, false, None, opened, later));
    }

    #[test]
    fn a_clock_set_back_does_not_hold_the_next_look_off_for_ever() {
        let opened = 5_000_000;
        let now = opened + WAIT;
        assert!(!due(true, false, Some(now + HOUR), opened, now), "a look an hour ahead is a recent one");
        assert!(due(true, false, Some(now + DAY + 1), opened, now));
        assert!(!due(true, false, Some(u64::MAX), opened, u64::MAX - 1), "no overflow at the end of time");
    }

    #[test]
    fn the_memory_survives_a_run_and_a_damaged_file_is_forgotten() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("state").join(FILE);
        assert_eq!(Memory::load(&path), Memory::default());
        let memory = Memory { last_look: Some(42), told: "0.5.0".into() };
        memory.save(&path).expect("save");
        assert_eq!(Memory::load(&path), memory);
        assert!(!memory.is_news("0.5.0") && memory.is_news("0.5.1") && Memory::default().is_news("0.5.0"));
        fs::write(&path, "not json").expect("write");
        assert_eq!(Memory::load(&path), Memory::default());
        fs::write(&path, r#"{ "last_look": 7, "from_the_future": true }"#).expect("write");
        assert_eq!(Memory::load(&path), Memory { last_look: Some(7), told: String::new() });
    }

    #[test]
    fn a_simulated_look_never_needs_the_network_and_names_its_states() {
        let states = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(Simulation::from_states(&states(&[])), Simulation::Latest);
        assert_eq!(Simulation::from_states(&states(&["section=3", "update=new"])), Simulation::Newer);
        assert_eq!(Simulation::from_states(&states(&["update=nonsense"])), Simulation::Latest);
        let (found, install) = Simulation::Newer.look();
        assert_eq!((found.expect("verdict").latest, install), (simulated(), Install::Own));
        assert!(Version::parse(&simulated()) > Version::parse(env!("CARGO_PKG_VERSION")));
        assert_eq!(Simulation::Package.look().1, Install::System);
        assert!(!Simulation::Latest.look().0.expect("verdict").newer);
        assert_eq!(Simulation::Offline.look().0, Err(Failure::Offline));
        assert_eq!(check(Some(Simulation::NoAnswer)).0, Err(Failure::NoAnswer));
        assert_eq!(check(Some(Simulation::Unreadable)).0, Err(Failure::Unreadable));
    }
}
