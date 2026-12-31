//! What the players of this computer say they are playing (a browser, a music application), so that
//! the radio can show the song. The system already knows it for its media keys: it is asked over the
//! session bus (MPRIS) on Linux and BSD, and through the media controls of Windows. macOS does not let
//! a program ask it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

/// Whether this system tells what its players are playing.
pub const KNOWN: bool = cfg!(not(target_os = "macos"));

const EVERY: Duration = Duration::from_secs(2);
const STEP: Duration = Duration::from_millis(250);

/// An application that plays something, or that could.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Player {
    /// The same from one start of the application to the next.
    pub id: String,
    pub name: String,
    pub playing: bool,
    pub artist: String,
    pub title: String,
    /// The process that speaks for it, where the system tells.
    pub process: Option<u32>,
    /// What else the system calls it: its desktop entry, its Flatpak name.
    pub known_as: Vec<String>,
}

impl Player {
    /// "Artist - Title", the way radio servers tell one from the other; empty when nothing plays.
    pub fn song(&self) -> String {
        let (artist, title) = (self.artist.trim(), self.title.trim());
        if !self.playing || title.is_empty() {
            String::new()
        } else if artist.is_empty() {
            title.to_string()
        } else {
            format!("{artist} - {title}")
        }
    }
}

/// What the application whose sound comes from `process` is playing, empty when nobody tells. A browser
/// plays its sound from a child of the process that names the song; a player in a sandbox hides its
/// process and is found by one of the `names` of the application.
pub fn song_of(players: &[Player], process: Option<u32>, names: &[String]) -> String {
    let family = if players.is_empty() { Vec::new() } else { process.map(family).unwrap_or_default() };
    let related = |p: &&Player| p.process.is_some_and(|id| family.contains(&id));
    let named = |p: &&Player| {
        let mut called = [&p.id, &p.name].into_iter().chain(&p.known_as);
        called.any(|own| names.iter().any(|name| name.eq_ignore_ascii_case(own)))
    };
    let song = |p: &Player| Some(p.song()).filter(|song| !song.is_empty());
    let found = if players.iter().any(|p| related(&p)) {
        players.iter().filter(related).find_map(song)
    } else {
        players.iter().filter(named).find_map(song)
    };
    found.unwrap_or_default()
}

/// A process then those of the same program that started it, the closest first. Another program may have
/// opened it, such as a player opening a link in a browser: its song is not this one's.
fn family(process: u32) -> Vec<u32> {
    const DEPTH: usize = 5;
    let mut all = vec![process];
    while all.len() < DEPTH
        && let Some(parent) = all.last().and_then(|id| parent(*id)).filter(|id| *id > 1)
    {
        all.push(parent);
    }
    all
}

#[cfg(target_os = "linux")]
fn parent(process: u32) -> Option<u32> {
    let status = std::fs::read_to_string(format!("/proc/{process}/status")).ok()?;
    let parent = status.lines().find_map(|line| line.strip_prefix("PPid:"))?.trim().parse().ok()?;
    let program = |id: u32| std::fs::read_link(format!("/proc/{id}/exe")).ok();
    program(process).filter(|this| program(parent).as_ref() == Some(this)).map(|_| parent)
}

#[cfg(not(target_os = "linux"))]
fn parent(_process: u32) -> Option<u32> {
    None
}

/// One line per application: the window that plays speaks for the others.
fn one_each(all: Vec<Player>) -> Vec<Player> {
    let mut kept: Vec<Player> = Vec::new();
    for player in all {
        match kept.iter_mut().find(|k| k.id == player.id) {
            Some(known) if !known.playing && player.playing => *known = player,
            Some(_) => {}
            None => kept.push(player),
        }
    }
    kept.sort_by_key(|player| player.name.to_lowercase());
    kept
}

/// Looks at the players on a thread of its own, until it is dropped.
pub struct Watch {
    seen: Arc<Mutex<Vec<Player>>>,
    stop: Arc<AtomicBool>,
}

impl Watch {
    pub fn start() -> Watch {
        let (seen, stop) = (Arc::new(Mutex::new(Vec::new())), Arc::new(AtomicBool::new(false)));
        let (list, over) = (seen.clone(), stop.clone());
        thread::spawn(move || {
            let mut link = None;
            while !over.load(Ordering::Relaxed) {
                link = link.or_else(system::Link::open);
                let found = link.as_ref().and_then(system::Link::players);
                if found.is_none() {
                    link = None;
                }
                *list.lock().unwrap_or_else(PoisonError::into_inner) = found.unwrap_or_default();
                let mut waited = Duration::ZERO;
                while waited < EVERY && !over.load(Ordering::Relaxed) {
                    thread::sleep(STEP);
                    waited += STEP;
                }
            }
        });
        Watch { seen, stop }
    }

    /// One line per application.
    pub fn players(&self) -> Vec<Player> {
        one_each(self.every_player())
    }

    /// Every window that plays, or that could.
    pub fn every_player(&self) -> Vec<Player> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod system {
    use std::collections::HashMap;
    use std::time::Duration;

    use zbus::blocking::{Connection, connection::Builder};
    use zbus::zvariant::{OwnedValue, Value};

    use super::Player;

    const PREFIX: &str = "org.mpris.MediaPlayer2.";
    const PATH: &str = "/org/mpris/MediaPlayer2";
    const BUS: &str = "org.freedesktop.DBus";
    /// A player that does not answer is left out.
    const PATIENCE: Duration = Duration::from_secs(1);

    type Properties = HashMap<String, OwnedValue>;

    pub struct Link(Connection);

    impl Link {
        pub fn open() -> Option<Link> {
            Builder::session().ok()?.method_timeout(PATIENCE).build().ok().map(Link)
        }

        pub fn players(&self) -> Option<Vec<Player>> {
            let answer = self.0.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "ListNames", &());
            let names: Vec<String> = answer.ok()?.body().deserialize().ok()?;
            Some(names.iter().filter_map(|name| self.player(name)).collect())
        }

        fn properties(&self, bus: &str, interface: &str) -> Option<Properties> {
            let reader = Some("org.freedesktop.DBus.Properties");
            let answer = self.0.call_method(Some(bus), PATH, reader, "GetAll", &(interface,)).ok()?;
            answer.body().deserialize().ok()
        }

        fn player(&self, bus: &str) -> Option<Player> {
            let id = application(bus)?;
            let state = self.properties(bus, "org.mpris.MediaPlayer2.Player")?;
            let itself = self.properties(bus, "org.mpris.MediaPlayer2").unwrap_or_default();
            let told = |key: &str| itself.get(key).map(|v| words(v)).filter(|text| !text.is_empty());
            let name = told("Identity").unwrap_or_else(|| id.to_string());
            let process = self.process(bus);
            let known_as = told("DesktopEntry").into_iter().chain(process.and_then(sandbox)).collect();
            let about = state.get("Metadata").and_then(|v| v.try_clone().ok());
            let about = about.and_then(|v| Properties::try_from(v).ok()).unwrap_or_default();
            let said = |key: &str| about.get(key).map(|v| words(v)).unwrap_or_default();
            Some(Player {
                id: id.to_string(),
                name,
                playing: state.get("PlaybackStatus").is_some_and(|v| words(v) == "Playing"),
                artist: said("xesam:artist"),
                title: said("xesam:title"),
                process,
                known_as,
            })
        }

        fn process(&self, bus: &str) -> Option<u32> {
            let ask = "GetConnectionUnixProcessID";
            let answer =
                self.0.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), ask, &(bus,)).ok()?;
            answer.body().deserialize().ok()
        }
    }

    /// The application behind a name of the bus: `org.mpris.MediaPlayer2.firefox.instance_1_42` is
    /// `firefox`.
    pub fn application(bus: &str) -> Option<&str> {
        let name = bus.strip_prefix(PREFIX)?;
        name.split(".instance").next().filter(|id| !id.is_empty())
    }

    /// The Flatpak application `process` belongs to: its own processes are hidden behind a proxy, but
    /// systemd names their group after it.
    fn sandbox(process: u32) -> Option<String> {
        flatpak_of(&std::fs::read_to_string(format!("/proc/{process}/cgroup")).ok()?)
    }

    pub fn flatpak_of(group: &str) -> Option<String> {
        let unit = group.trim().rsplit('/').next()?;
        let (id, _) = unit.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?.rsplit_once('-')?;
        Some(id.replace("\\x2d", "-"))
    }

    /// A text, or the texts of a list with commas between them.
    fn words(value: &Value<'_>) -> String {
        match value {
            Value::Str(text) => text.to_string(),
            Value::Value(inner) => words(inner),
            Value::Array(list) => {
                list.iter().map(words).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ")
            }
            _ => String::new(),
        }
    }
}

#[cfg(target_os = "windows")]
mod system {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };

    use super::Player;

    pub struct Link(Manager);

    impl Link {
        pub fn open() -> Option<Link> {
            Manager::RequestAsync().ok()?.join().ok().map(Link)
        }

        pub fn players(&self) -> Option<Vec<Player>> {
            let sessions = self.0.GetSessions().ok()?;
            let count = sessions.Size().ok()?;
            Some((0..count).filter_map(|i| player(&sessions.GetAt(i).ok()?)).collect())
        }
    }

    fn player(session: &Session) -> Option<Player> {
        let id = session.SourceAppUserModelId().ok()?.to_string();
        let about = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let status = session.GetPlaybackInfo().and_then(|info| info.PlaybackStatus()).ok()?;
        Some(Player {
            name: application(&id).to_string(),
            id,
            playing: status == Status::Playing,
            artist: about.Artist().map(|t| t.to_string()).unwrap_or_default(),
            title: about.Title().map(|t| t.to_string()).unwrap_or_default(),
            process: None,
            known_as: Vec::new(),
        })
    }

    /// The name in an identity such as `Spotify.exe` or `SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`.
    pub fn application(id: &str) -> &str {
        let last = id.rsplit(['!', '\\']).next().unwrap_or(id);
        last.strip_suffix(".exe").unwrap_or(last)
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::Player;

    pub struct Link;

    impl Link {
        pub fn open() -> Option<Link> {
            None
        }

        pub fn players(&self) -> Option<Vec<Player>> {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(id: &str, playing: bool, artist: &str, title: &str) -> Player {
        let (id, artist, title) = (id.to_string(), artist.to_string(), title.to_string());
        Player { name: id.clone(), id, playing, artist, title, process: None, known_as: Vec::new() }
    }

    #[test]
    fn a_song_goes_to_the_application_that_started_the_sound() {
        let me = std::process::id();
        let browser = Player { process: Some(me), ..player("chromium", true, "", "A video") };
        let other = Player { process: Some(u32::MAX), ..player("firefox", true, "", "Another") };
        let all = [other, browser];
        assert_eq!(song_of(&all, Some(me), &["Google Chrome".into()]), "A video");
        assert_eq!(song_of(&all, None, &["Firefox".into()]), "Another", "by its name");
        assert_eq!(song_of(&all, None, &["Discord".into()]), "");
        let paused = [Player { process: Some(me), ..player("firefox", false, "", "Paused") }, all[0].clone()];
        assert_eq!(song_of(&paused, Some(me), &["Firefox".into()]), "", "the other window is not this one");
    }

    #[test]
    fn a_song_finds_its_application_behind_a_sandbox() {
        let known_as = vec!["zen".to_string(), "app.zen_browser.zen".to_string()];
        let zen = [Player { process: Some(u32::MAX), known_as, ..player("firefox", true, "", "A video") }];
        assert_eq!(song_of(&zen, Some(2), &["Zen".into()]), "A video", "by its desktop entry");
        assert_eq!(song_of(&zen, Some(2), &["app.zen_browser.zen".into()]), "A video", "by its Flatpak name");
        assert_eq!(song_of(&zen, Some(2), &["LibreWolf".into()]), "");
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_flatpak_application_is_named_by_the_group_of_its_processes() {
        let group = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/";
        let named = |unit: &str| system::flatpak_of(&format!("{group}{unit}\n"));
        assert_eq!(
            named("app-flatpak-app.zen_browser.zen-1415273622.scope").as_deref(),
            Some("app.zen_browser.zen")
        );
        assert_eq!(
            named("app-flatpak-org.some\\x2dplayer.App-12.scope").as_deref(),
            Some("org.some-player.App")
        );
        assert_eq!(named("app-gnome-google\\x2dchrome-4242.scope"), None);
        assert_eq!(named("session.slice"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_family_of_a_process_stops_at_another_program() {
        let sleeper = std::process::Command::new("sleep").arg("30").spawn();
        let mut sleeper = sleeper.expect("a child of another program");
        let seen = family(sleeper.id());
        let _ = sleeper.kill();
        let _ = sleeper.wait();
        assert_eq!(seen, [sleeper.id()], "this test started it, and is not it");
    }

    #[test]
    fn a_song_is_the_artist_then_the_title_while_it_plays() {
        assert_eq!(
            player("a", true, "Jean-Jacques Goldman", "Envole-moi").song(),
            "Jean-Jacques Goldman - Envole-moi"
        );
        assert_eq!(player("a", true, " ", "A video").song(), "A video");
        assert_eq!(player("a", true, "Somebody", "").song(), "");
        assert_eq!(player("a", false, "Jean-Jacques Goldman", "Envole-moi").song(), "", "on pause");
    }

    #[test]
    fn the_window_that_plays_speaks_for_its_application() {
        let seen = one_each(vec![
            player("firefox", false, "", "Paused"),
            player("chromium", true, "", "First"),
            player("firefox", true, "", "Playing"),
            player("chromium", true, "", "Second"),
        ]);
        let titles: Vec<(&str, &str)> = seen.iter().map(|p| (p.id.as_str(), p.title.as_str())).collect();
        assert_eq!(titles, [("chromium", "First"), ("firefox", "Playing")]);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn an_application_keeps_its_name_from_one_start_to_the_next() {
        let named = system::application;
        assert_eq!(named("org.mpris.MediaPlayer2.firefox.instance_1_1978"), Some("firefox"));
        assert_eq!(named("org.mpris.MediaPlayer2.chromium.instance4169935"), Some("chromium"));
        assert_eq!(named("org.mpris.MediaPlayer2.spotify"), Some("spotify"));
        assert_eq!(named("org.freedesktop.Notifications"), None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn an_application_is_named_after_its_identity() {
        assert_eq!(system::application("Spotify.exe"), "Spotify");
        assert_eq!(system::application("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
    }
}
