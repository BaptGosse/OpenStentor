//! The index behind the search of the Settings page: every setting with its name, a few
//! keywords and the section that holds it.

use openstentor_i18n::{self as i18n, tr_noop};

/// Sections of the Settings page, in the order of the list on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Screen = 0,
    Behaviour,
    Storage,
    Network,
    Wireless,
    Calls,
    Sync,
    Firmware,
    Appearance,
    General,
    Background,
    Notifications,
    Shortcuts,
    Remote,
    Midi,
    Goxlr,
    Obs,
    Streaming,
    Protection,
    UnderTest,
    Diagnostics,
    About,
}

impl Section {
    pub const ALL: [Section; 22] = [
        Section::Screen,
        Section::Behaviour,
        Section::Storage,
        Section::Network,
        Section::Wireless,
        Section::Calls,
        Section::Sync,
        Section::Firmware,
        Section::Appearance,
        Section::General,
        Section::Background,
        Section::Notifications,
        Section::Shortcuts,
        Section::Remote,
        Section::Midi,
        Section::Goxlr,
        Section::Obs,
        Section::Streaming,
        Section::Protection,
        Section::UnderTest,
        Section::Diagnostics,
        Section::About,
    ];

    /// The English name, which is the key of its translation.
    pub fn name(self) -> &'static str {
        match self {
            Section::Screen => tr_noop!("Screen and lights"),
            Section::Behaviour => tr_noop!("Behaviour"),
            Section::Storage => tr_noop!("Storage"),
            Section::Network => tr_noop!("Network and Bluetooth"),
            Section::Wireless => tr_noop!("Wireless microphones"),
            Section::Calls => tr_noop!("Calls"),
            Section::Sync => tr_noop!("RØDECaster Sync"),
            Section::Firmware => tr_noop!("Firmware"),
            Section::Appearance => tr_noop!("Appearance and language"),
            Section::General => tr_noop!("General"),
            Section::Background => tr_noop!("Background"),
            Section::Notifications => tr_noop!("Notifications"),
            Section::Shortcuts => tr_noop!("Keyboard shortcuts"),
            Section::Remote => tr_noop!("Remote control"),
            Section::Midi => tr_noop!("MIDI bindings"),
            Section::Goxlr => "GoXLR",
            Section::Obs => tr_noop!("OBS"),
            Section::Streaming => tr_noop!("Streaming"),
            Section::Protection => tr_noop!("Freeze protection"),
            Section::UnderTest => tr_noop!("Under test"),
            Section::Diagnostics => tr_noop!("Diagnostics"),
            Section::About => tr_noop!("About"),
        }
    }

    /// The name in the language in force.
    pub fn title(self) -> String {
        i18n::t(self.name())
    }

    /// Settings of the console, as opposed to those of the application.
    pub fn is_console(self) -> bool {
        (self as usize) <= Section::Firmware as usize
    }

    pub fn from_index(index: usize) -> Option<Section> {
        Section::ALL.get(index).copied()
    }
}

/// One searchable setting. `key` is the identifier the page highlights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: &'static str,
    pub name: &'static str,
    pub keywords: &'static str,
    pub section: Section,
}

const fn entry(key: &'static str, name: &'static str, keywords: &'static str, section: Section) -> Entry {
    Entry { key, name, keywords, section }
}

pub const ENTRIES: &[Entry] = &[
    entry(
        "brightness",
        tr_noop!("Screen brightness"),
        tr_noop!("dark night dim lower backlight"),
        Section::Screen,
    ),
    entry(
        "auto-brightness",
        tr_noop!("Automatic brightness"),
        tr_noop!("ambient light sensor night"),
        Section::Screen,
    ),
    entry("dim", tr_noop!("Dim the screen after"), tr_noop!("timer sleep screensaver idle"), Section::Screen),
    entry(
        "keys-inactive",
        tr_noop!("Unlit keys"),
        tr_noop!("button lights brightness night"),
        Section::Screen,
    ),
    entry("keys-active", tr_noop!("Lit keys"), tr_noop!("button lights brightness night"), Section::Screen),
    entry("theme", tr_noop!("Theme of the screen"), tr_noop!("colour"), Section::Screen),
    entry("haptics", tr_noop!("Haptic feedback"), tr_noop!("vibration touch"), Section::Behaviour),
    entry("meters", tr_noop!("Meters"), tr_noop!("broadcast default level"), Section::Behaviour),
    entry(
        "record-button",
        tr_noop!("Record key"),
        tr_noop!("short press long press pause stop"),
        Section::Behaviour,
    ),
    entry("midi-control", tr_noop!("MIDI control"), tr_noop!("usb midi pads"), Section::Behaviour),
    entry(
        "language",
        tr_noop!("Language of the console"),
        tr_noop!("english french deutsch"),
        Section::Behaviour,
    ),
    entry("timezone", tr_noop!("Time zone"), tr_noop!("clock hour date"), Section::Behaviour),
    entry("clock", tr_noop!("Clock format"), tr_noop!("24 hour 12 time"), Section::Behaviour),
    entry("clock-home", tr_noop!("Clock on the home screen"), tr_noop!("hour display"), Section::Behaviour),
    entry("daylight", tr_noop!("Daylight saving"), tr_noop!("summer winter hour"), Section::Behaviour),
    entry(
        "datetime",
        tr_noop!("Date and time"),
        tr_noop!("clock ntp automatic internet"),
        Section::Behaviour,
    ),
    entry(
        "locks",
        tr_noop!("Locked keys and silenced outputs"),
        tr_noop!("disable buttons headphones line"),
        Section::Behaviour,
    ),
    entry("usb-mode", tr_noop!("USB mode"), tr_noop!("transfer sd card pad storage"), Section::Behaviour),
    entry("recording", tr_noop!("Recording state"), tr_noop!("record storage card"), Section::Storage),
    entry(
        "volumes",
        tr_noop!("Storage volumes"),
        tr_noop!("sd card usb drive internal space free"),
        Section::Storage,
    ),
    entry("ethernet", tr_noop!("Ethernet"), tr_noop!("network cable wired internet"), Section::Network),
    entry("wifi", tr_noop!("Wi-Fi"), tr_noop!("wifi wireless network internet"), Section::Network),
    entry("wifi-name", tr_noop!("Wi-Fi network name"), tr_noop!("wifi ssid"), Section::Network),
    entry("addresses", tr_noop!("IP addresses"), tr_noop!("ip address lan"), Section::Network),
    entry(
        "bluetooth",
        tr_noop!("Bluetooth"),
        tr_noop!("phone pair pairing connect wireless"),
        Section::Network,
    ),
    entry(
        "wireless-1",
        tr_noop!("Wireless 1"),
        tr_noop!("transmitter receiver battery mute recording lavalier"),
        Section::Wireless,
    ),
    entry(
        "wireless-1-battery",
        tr_noop!("Battery, wireless 1"),
        tr_noop!("charge level low"),
        Section::Wireless,
    ),
    entry("wireless-1-mute", tr_noop!("Mute, wireless 1"), tr_noop!("silence muted"), Section::Wireless),
    entry(
        "wireless-1-recording",
        tr_noop!("Recording, wireless 1"),
        tr_noop!("record transmitter"),
        Section::Wireless,
    ),
    entry(
        "wireless-1-serial",
        tr_noop!("Serial number, wireless 1"),
        tr_noop!("hidden reveal show identity"),
        Section::Wireless,
    ),
    entry(
        "wireless-2",
        tr_noop!("Wireless 2"),
        tr_noop!("transmitter receiver battery mute recording lavalier"),
        Section::Wireless,
    ),
    entry(
        "wireless-2-battery",
        tr_noop!("Battery, wireless 2"),
        tr_noop!("charge level low"),
        Section::Wireless,
    ),
    entry("wireless-2-mute", tr_noop!("Mute, wireless 2"), tr_noop!("silence muted"), Section::Wireless),
    entry(
        "wireless-2-recording",
        tr_noop!("Recording, wireless 2"),
        tr_noop!("record transmitter"),
        Section::Wireless,
    ),
    entry(
        "wireless-2-serial",
        tr_noop!("Serial number, wireless 2"),
        tr_noop!("hidden reveal show identity"),
        Section::Wireless,
    ),
    entry("callme", tr_noop!("CallMe"), tr_noop!("call phone guest remote"), Section::Calls),
    entry("sip", tr_noop!("SIP account"), tr_noop!("call register phone voip"), Section::Calls),
    entry("call-slots", tr_noop!("Call lines"), tr_noop!("slot busy hang up answer dial"), Section::Calls),
    entry("sync", tr_noop!("RØDECaster Sync"), tr_noop!("video paired"), Section::Sync),
    entry("firmware", tr_noop!("Firmware version"), tr_noop!("update installed latest"), Section::Firmware),
    entry("updater", tr_noop!("Firmware update"), tr_noop!("rode central install"), Section::Firmware),
    entry(
        "app-theme",
        tr_noop!("Theme"),
        tr_noop!("light dark white black night appearance colour system"),
        Section::Appearance,
    ),
    entry(
        "app-language",
        tr_noop!("Language of OpenStentor"),
        tr_noop!("english french system"),
        Section::Appearance,
    ),
    entry("interface-mode", tr_noop!("Interface mode"), tr_noop!("simple advanced"), Section::Appearance),
    entry(
        "setup-guide",
        tr_noop!("Setup guide"),
        tr_noop!("welcome wizard first start help"),
        Section::Appearance,
    ),
    entry("auto-backup", tr_noop!("Automatic backups"), tr_noop!("show save connect"), Section::General),
    entry("backups-kept", tr_noop!("Backups kept"), tr_noop!("history trash"), Section::General),
    entry("folders", tr_noop!("Folders"), tr_noop!("data config cache shows open"), Section::General),
    entry(
        "keep-background",
        tr_noop!("Keep running in the background"),
        tr_noop!("close window tray notification area"),
        Section::Background,
    ),
    entry("start-hidden", tr_noop!("Start hidden"), tr_noop!("window tray"), Section::Background),
    entry("autostart", tr_noop!("Start at login"), tr_noop!("autostart session boot"), Section::Background),
    entry(
        "notify-service",
        tr_noop!("Notifications of the desktop"),
        tr_noop!("alert toast message desktop"),
        Section::Notifications,
    ),
    entry(
        "notify-lost",
        tr_noop!("Console lost during a recording"),
        tr_noop!("notification unplugged usb cable away"),
        Section::Notifications,
    ),
    entry(
        "notify-full",
        tr_noop!("Recording space nearly full"),
        tr_noop!("notification card sd storage minutes left"),
        Section::Notifications,
    ),
    entry(
        "notify-ended",
        tr_noop!("Recording ended"),
        tr_noop!("notification length copy stopped"),
        Section::Notifications,
    ),
    entry(
        "notify-copied",
        tr_noop!("Long copy or export finished"),
        tr_noop!("notification recordings transfer"),
        Section::Notifications,
    ),
    entry(
        "notify-back",
        tr_noop!("Console is back"),
        tr_noop!("notification reconnected plugged"),
        Section::Notifications,
    ),
    entry(
        "shortcuts",
        tr_noop!("Global keyboard shortcuts"),
        tr_noop!("keys hotkey mute record marker pad listen portal wayland"),
        Section::Shortcuts,
    ),
    entry(
        "shortcuts-command",
        tr_noop!("Shortcut commands"),
        tr_noop!("command line copy bind keyboard settings"),
        Section::Shortcuts,
    ),
    entry(
        "local-api",
        tr_noop!("Local control socket"),
        tr_noop!("api cli stream deck unix"),
        Section::Remote,
    ),
    entry("websocket", tr_noop!("WebSocket"), tr_noop!("obs browser dock web port"), Section::Remote),
    entry(
        "listen-address",
        tr_noop!("Listen address"),
        tr_noop!("network lan localhost ip"),
        Section::Remote,
    ),
    entry("origins", tr_noop!("Allowed origins"), tr_noop!("web page cors browser"), Section::Remote),
    entry("token", tr_noop!("Access token"), tr_noop!("secret password copy regenerate"), Section::Remote),
    entry(
        "obs-control",
        tr_noop!("Control OBS"),
        tr_noop!("obs scene switcher video stream deck studio take tally"),
        Section::Obs,
    ),
    entry(
        "obs-address",
        tr_noop!("OBS address"),
        tr_noop!("obs websocket scene pad studio host port"),
        Section::Obs,
    ),
    entry("obs-password", tr_noop!("OBS password"), tr_noop!("obs websocket scene secret"), Section::Obs),
    entry(
        "obs-video",
        tr_noop!("Video pads drive OBS"),
        tr_noop!("obs video camera scene media overlay bank tally"),
        Section::Obs,
    ),
    entry(
        "obs-switch",
        tr_noop!("Scenes on ordinary pads"),
        tr_noop!("obs scene pads switcher bank take studio mode preview tally colour red on air"),
        Section::Obs,
    ),
    entry(
        "obs-faders",
        tr_noop!("Volumes of OBS on the virtual faders"),
        tr_noop!("obs volume input fader"),
        Section::Obs,
    ),
    entry(
        "obs-dock",
        tr_noop!("Dock in OBS"),
        tr_noop!("obs browser custom docks web page scenes pads recorder mute address key"),
        Section::Obs,
    ),
    entry("obs-dock-port", tr_noop!("Dock port"), tr_noop!("obs dock web page address"), Section::Obs),
    entry("obs-transition", tr_noop!("Transition"), tr_noop!("obs cut fade duration"), Section::Obs),
    entry(
        "streaming-go",
        tr_noop!("On air"),
        tr_noop!("streaming radio icecast shoutcast azuracast broadcast live go start stop"),
        Section::Streaming,
    ),
    entry(
        "streaming-where",
        tr_noop!("Where do you stream?"),
        tr_noop!("radio server icecast shoutcast azuracast"),
        Section::Streaming,
    ),
    entry(
        "streaming-address",
        tr_noop!("Paste the address you were given"),
        tr_noop!("url link server radio"),
        Section::Streaming,
    ),
    entry(
        "streaming-azura-url",
        tr_noop!("AzuraCast address"),
        tr_noop!("panel server station"),
        Section::Streaming,
    ),
    entry(
        "streaming-azura-key",
        tr_noop!("AzuraCast API key"),
        tr_noop!("secret token stations"),
        Section::Streaming,
    ),
    entry(
        "streaming-host",
        tr_noop!("Server address"),
        tr_noop!("host port radio icecast shoutcast"),
        Section::Streaming,
    ),
    entry("streaming-mount", tr_noop!("Mount point"), tr_noop!("icecast stream path"), Section::Streaming),
    entry(
        "streaming-password",
        tr_noop!("Password"),
        tr_noop!("source secret radio server"),
        Section::Streaming,
    ),
    entry(
        "streaming-test",
        tr_noop!("Test the connection"),
        tr_noop!("radio server check"),
        Section::Streaming,
    ),
    entry(
        "streaming-show",
        tr_noop!("Show name"),
        tr_noop!("now playing title metadata radio"),
        Section::Streaming,
    ),
    entry(
        "streaming-title",
        tr_noop!("What is playing"),
        tr_noop!("now playing song title artist metadata youtube spotify radio"),
        Section::Streaming,
    ),
    entry(
        "streaming-codec",
        tr_noop!("Audio format"),
        tr_noop!("mp3 opus aac codec radio"),
        Section::Streaming,
    ),
    entry("streaming-bitrate", tr_noop!("Bit rate"), tr_noop!("kbit quality radio"), Section::Streaming),
    entry(
        "streaming-follow",
        tr_noop!("Go on air when the console starts recording"),
        tr_noop!("radio automatic record"),
        Section::Streaming,
    ),
    entry(
        "streaming-pads",
        tr_noop!("Show the name of the sound that plays"),
        tr_noop!("now playing title soundboard radio"),
        Section::Streaming,
    ),
    entry(
        "remote",
        tr_noop!("Remote control from a phone or tablet"),
        tr_noop!("phone tablet web page pairing code android ios network"),
        Section::Remote,
    ),
    entry("osc", tr_noop!("OSC"), tr_noop!("open sound control udp port feedback"), Section::Remote),
    entry(
        "midi-bindings",
        tr_noop!("MIDI bindings"),
        tr_noop!("pad press learn action shortcut program"),
        Section::Midi,
    ),
    entry("midi-enabled", tr_noop!("Run MIDI bindings"), tr_noop!("usb port"), Section::Midi),
    entry(
        "goxlr",
        tr_noop!("Drive a GoXLR through GoXLR Utility"),
        tr_noop!("mixer tc-helicon mini daemon"),
        Section::Goxlr,
    ),
    entry(
        "goxlr-address",
        tr_noop!("Address of GoXLR Utility"),
        tr_noop!("goxlr port websocket"),
        Section::Goxlr,
    ),
    entry(
        "protection",
        tr_noop!("Freeze protection"),
        tr_noop!("guard kernel quirk freeze hang usbhid"),
        Section::Protection,
    ),
    entry(
        "physical-level",
        tr_noop!("Level of physical channels"),
        tr_noop!("fader experimental write unlink"),
        Section::UnderTest,
    ),
    entry(
        "restore",
        tr_noop!("Restoring a show"),
        tr_noop!("experimental undo backup write"),
        Section::UnderTest,
    ),
    entry(
        "board-import",
        tr_noop!("Importing a board"),
        tr_noop!("experimental pads bank file sounds"),
        Section::UnderTest,
    ),
    entry(
        "unused-files",
        tr_noop!("Deleting unused files"),
        tr_noop!("experimental sounds storage clean"),
        Section::UnderTest,
    ),
    entry(
        "voice-effects",
        tr_noop!("Reverb size and robot voice"),
        tr_noop!("experimental pads effects reverb robot level voice"),
        Section::UnderTest,
    ),
    entry(
        "clock-display",
        tr_noop!("Clock format and home screen clock"),
        tr_noop!("experimental time hours 24 12 clock home screen"),
        Section::UnderTest,
    ),
    entry(
        "diagnostics",
        tr_noop!("Diagnostics report"),
        tr_noop!("bug issue copy support"),
        Section::Diagnostics,
    ),
    entry("about", tr_noop!("About and licences"), tr_noop!("version licence independence"), Section::About),
    entry(
        "update-look",
        tr_noop!("Look for a new version"),
        tr_noop!("update upgrade release newer check download"),
        Section::About,
    ),
    entry(
        "update-daily",
        tr_noop!("Look once a day"),
        tr_noop!("update upgrade release newer automatic check network"),
        Section::About,
    ),
];

/// A found setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub entry: Entry,
}

fn fold(text: &str) -> String {
    text.to_lowercase().replace(['ø', 'Ø'], "o")
}

/// The setting whose line has this key.
pub fn find(key: &str) -> Option<Entry> {
    ENTRIES.iter().find(|entry| entry.key == key).copied()
}

/// Settings matching every word of `query`, best matches first. A match on the name beats one
/// on the keywords, which beats one on the section; the console sections come first on a tie.
pub fn search(query: &str, console_visible: bool) -> Vec<Hit> {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(u32, usize, Entry)> = ENTRIES
        .iter()
        .enumerate()
        .filter(|(_, e)| console_visible || !e.section.is_console())
        .filter_map(|(i, e)| {
            let name = fold(&i18n::t(e.name));
            let keywords = format!("{} {}", fold(&i18n::t(e.keywords)), fold(e.keywords));
            let section = fold(&e.section.title());
            let mut score = 0;
            for w in &words {
                score += if name.starts_with(w.as_str()) {
                    0
                } else if name.contains(w.as_str()) {
                    1
                } else if keywords.contains(w.as_str()) {
                    2
                } else if section.contains(w.as_str()) {
                    3
                } else {
                    return None;
                };
            }
            Some((score, i, *e))
        })
        .collect();
    scored.sort_by_key(|(score, i, _)| (*score, *i));
    scored.into_iter().map(|(_, _, entry)| Hit { entry }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_sections_ordered() {
        for (i, a) in ENTRIES.iter().enumerate() {
            assert!(ENTRIES[i + 1..].iter().all(|b| a.key != b.key), "{} twice", a.key);
        }
        for (i, s) in Section::ALL.iter().enumerate() {
            assert_eq!(*s as usize, i);
        }
        assert!(Section::Firmware.is_console() && !Section::Appearance.is_console());
        assert!(Section::ALL.iter().all(|s| ENTRIES.iter().any(|e| e.section == *s)));
    }

    #[test]
    fn the_settings_other_pages_lead_to_are_found_by_their_key() {
        assert_eq!(find("keep-background").map(|e| e.section), Some(Section::Background));
        assert_eq!(find("midi-bindings").map(|e| e.section), Some(Section::Midi));
        assert_eq!(find("no-such-setting"), None);
    }

    #[test]
    fn search_finds_by_name_keyword_and_section() {
        let keys = |q: &str| search(q, true).iter().map(|h| h.entry.key).collect::<Vec<_>>();
        assert_eq!(keys("night").first(), Some(&"brightness"));
        assert!(keys("night").contains(&"keys-inactive"));
        assert_eq!(keys("bluetooth").first(), Some(&"bluetooth"));
        assert!(keys("phone").contains(&"bluetooth"));
        assert_eq!(keys("wifi name"), vec!["wifi-name"]);
        assert_eq!(keys("rodecaster").first(), Some(&"sync"));
        assert!(keys("zzzz").is_empty());
        assert!(keys("   ").is_empty());
        assert!(keys("obs").contains(&"websocket"));
        assert_eq!(keys("dock").first(), Some(&"obs-dock"));
        assert!(keys("browser dock").contains(&"obs-dock"));
        assert_eq!(keys("dark theme").first(), Some(&"app-theme"));
        assert!(keys("wizard").contains(&"setup-guide"));
    }

    #[test]
    fn console_settings_are_hidden_when_there_is_no_console_page() {
        let hits = search("brightness", false);
        assert!(hits.iter().all(|h| !h.entry.section.is_console()));
    }
}
