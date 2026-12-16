//! The index behind the search of the Settings page: every setting with its name, a few
//! keywords and the section that holds it.

/// Sections of the Settings page, in the order of the list on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Screen = 0,
    Behaviour,
    Storage,
    Network,
    Calls,
    Sync,
    Firmware,
    Appearance,
    General,
    Background,
    Remote,
    Midi,
    Protection,
    UnderTest,
    Diagnostics,
    About,
}

impl Section {
    pub const ALL: [Section; 16] = [
        Section::Screen,
        Section::Behaviour,
        Section::Storage,
        Section::Network,
        Section::Calls,
        Section::Sync,
        Section::Firmware,
        Section::Appearance,
        Section::General,
        Section::Background,
        Section::Remote,
        Section::Midi,
        Section::Protection,
        Section::UnderTest,
        Section::Diagnostics,
        Section::About,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Section::Screen => "Screen and lights",
            Section::Behaviour => "Behaviour",
            Section::Storage => "Storage",
            Section::Network => "Network and Bluetooth",
            Section::Calls => "Calls",
            Section::Sync => "RØDECaster Sync",
            Section::Firmware => "Firmware",
            Section::Appearance => "Appearance and language",
            Section::General => "General",
            Section::Background => "Background",
            Section::Remote => "Remote control",
            Section::Midi => "MIDI bindings",
            Section::Protection => "Freeze protection",
            Section::UnderTest => "Under test",
            Section::Diagnostics => "Diagnostics",
            Section::About => "About",
        }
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
    entry("brightness", "Screen brightness", "dark night dim lower backlight", Section::Screen),
    entry("auto-brightness", "Automatic brightness", "ambient light sensor night", Section::Screen),
    entry("dim", "Dim the screen after", "timer sleep screensaver idle", Section::Screen),
    entry("keys-inactive", "Unlit keys", "button lights brightness night", Section::Screen),
    entry("keys-active", "Lit keys", "button lights brightness night", Section::Screen),
    entry("theme", "Theme of the screen", "colour", Section::Screen),
    entry("haptics", "Haptic feedback", "vibration touch", Section::Behaviour),
    entry("meters", "Meters", "broadcast default level", Section::Behaviour),
    entry("record-button", "Record key", "short press long press pause stop", Section::Behaviour),
    entry("midi-control", "MIDI control", "usb midi pads", Section::Behaviour),
    entry("language", "Language of the console", "english french deutsch", Section::Behaviour),
    entry("timezone", "Time zone", "clock hour date", Section::Behaviour),
    entry("clock", "Clock format", "24 hour 12 time", Section::Behaviour),
    entry("locks", "Locked keys and silenced outputs", "disable buttons headphones line", Section::Behaviour),
    entry("usb-mode", "USB mode", "transfer sd card pad storage", Section::Behaviour),
    entry("recording", "Recording state", "record storage card", Section::Storage),
    entry("volumes", "Storage volumes", "sd card usb drive internal space free", Section::Storage),
    entry("ethernet", "Ethernet", "network cable wired internet", Section::Network),
    entry("wifi", "Wi-Fi", "wifi wireless network internet", Section::Network),
    entry("wifi-name", "Wi-Fi network name", "wifi ssid", Section::Network),
    entry("addresses", "IP addresses", "ip address lan", Section::Network),
    entry("bluetooth", "Bluetooth", "phone pair pairing connect wireless", Section::Network),
    entry("callme", "CallMe", "call phone guest remote", Section::Calls),
    entry("sip", "SIP account", "call register phone voip", Section::Calls),
    entry("call-slots", "Call lines", "slot busy hang up answer dial", Section::Calls),
    entry("sync", "RØDECaster Sync", "video paired", Section::Sync),
    entry("firmware", "Firmware version", "update installed latest", Section::Firmware),
    entry("updater", "Firmware update", "rode central install", Section::Firmware),
    entry(
        "app-theme",
        "Theme of OpenStentor",
        "light dark white black night appearance colour system",
        Section::Appearance,
    ),
    entry("app-language", "Language of OpenStentor", "english french system", Section::Appearance),
    entry("interface-mode", "Interface mode", "simple advanced", Section::Appearance),
    entry("auto-backup", "Automatic backups", "show save connect", Section::General),
    entry("backups-kept", "Backups kept", "history trash", Section::General),
    entry("folders", "Folders", "data config cache shows open", Section::General),
    entry(
        "keep-background",
        "Keep running in the background",
        "close window tray notification area",
        Section::Background,
    ),
    entry("start-hidden", "Start hidden", "window tray", Section::Background),
    entry("autostart", "Start at login", "autostart session boot", Section::Background),
    entry("local-api", "Local control socket", "api cli stream deck unix", Section::Remote),
    entry("websocket", "WebSocket", "obs browser dock web port", Section::Remote),
    entry("listen-address", "Listen address", "network lan localhost ip", Section::Remote),
    entry("origins", "Allowed origins", "web page cors browser", Section::Remote),
    entry("token", "Access token", "secret password copy regenerate", Section::Remote),
    entry("osc", "OSC", "open sound control udp port feedback", Section::Remote),
    entry("midi-bindings", "MIDI bindings", "pad press learn action shortcut program", Section::Midi),
    entry("midi-enabled", "Run MIDI bindings", "usb port", Section::Midi),
    entry("protection", "Freeze protection", "guard kernel quirk freeze hang usbhid", Section::Protection),
    entry(
        "physical-level",
        "Level of physical channels",
        "fader experimental write unlink",
        Section::UnderTest,
    ),
    entry("restore", "Restoring a show", "experimental undo backup write", Section::UnderTest),
    entry("board-import", "Importing a board", "experimental pads bank file sounds", Section::UnderTest),
    entry("unused-files", "Deleting unused files", "experimental sounds storage clean", Section::UnderTest),
    entry("diagnostics", "Diagnostics report", "bug issue copy support", Section::Diagnostics),
    entry("about", "About and licences", "version licence independence", Section::About),
];

/// A found setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub entry: Entry,
}

fn fold(text: &str) -> String {
    text.to_lowercase().replace(['ø', 'Ø'], "o")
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
            let name = fold(e.name);
            let keywords = fold(e.keywords);
            let section = fold(e.section.name());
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
        assert_eq!(keys("dark theme").first(), Some(&"app-theme"));
    }

    #[test]
    fn console_settings_are_hidden_when_there_is_no_console_page() {
        let hits = search("brightness", false);
        assert!(hits.iter().all(|h| !h.entry.section.is_console()));
    }
}
