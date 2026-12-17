//! Suggested routing: which kind of application goes to which console channel.

use crate::apps::Direction;
use crate::apps::{AppIdentity, Application, Destination, Overview, normalise};
use crate::console::{ChannelRef, PlaybackChannel};
use crate::rules::{RuleStore, RuleTarget};
use openstentor_i18n::{tr, tr_noop};

/// What an application mostly does, from its role, name and binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppKind {
    Chat,
    Music,
    Game,
    Browser,
    /// Notifications, event sounds and the desktop.
    System,
    Other,
}

const CHAT: &[&str] = &[
    "discord",
    "vesktop",
    "legcord",
    "equibop",
    "teamspeak",
    "ts3client",
    "mumble",
    "zoom",
    "teams",
    "skype",
    "element",
    "signal",
    "slack",
    "telegram",
    "whatsapp",
    "jitsi",
    "webex",
    "revolt",
    "guilded",
];
const MUSIC: &[&str] = &[
    "spotify",
    "rhythmbox",
    "strawberry",
    "audacious",
    "clementine",
    "amarok",
    "lollypop",
    "deadbeef",
    "tidal",
    "deezer",
    "youtubemusic",
    "ytmusic",
    "qobuz",
    "cider",
    "applemusic",
    "feishin",
    "supersonic",
    "mpd",
    "cmus",
    "musikcube",
    "qmmp",
];
const GAME: &[&str] = &[
    "steam",
    "lutris",
    "heroic",
    "gamescope",
    "retroarch",
    "yuzu",
    "ryujinx",
    "rpcs3",
    "shadps4",
    "dolphin",
    "pcsx2",
    "ppsspp",
    "citra",
    "minecraft",
    "proton",
    "wine",
    "wine64",
    "winepreloader",
    "wine64preloader",
];
const BROWSER: &[&str] = &[
    "firefox",
    "zen",
    "chrome",
    "googlechrome",
    "chromium",
    "brave",
    "vivaldi",
    "opera",
    "edge",
    "librewolf",
    "floorp",
    "epiphany",
    "falkon",
    "thorium",
    "waterfox",
];

fn listed(list: &[&str], app: &Application) -> bool {
    [app.identity.name.as_deref(), app.identity.binary.as_deref()]
        .into_iter()
        .flatten()
        .map(normalise)
        .any(|n| list.iter().any(|k| n == *k || (k.len() >= 5 && n.starts_with(k))))
}

/// Guesses the kind of an application; the role it declares wins over its name.
pub fn classify(app: &Application) -> AppKind {
    let role = app.playback.iter().find_map(|s| s.role.as_deref()).map(str::to_ascii_lowercase);
    match role.as_deref() {
        Some("game") => return AppKind::Game,
        Some("communication" | "phone") => return AppKind::Chat,
        Some("music" | "movie" | "video") => return AppKind::Music,
        Some("event" | "notification" | "accessibility" | "dsp") => return AppKind::System,
        _ => {}
    }
    let binary = app.identity.binary.as_deref().map(normalise).unwrap_or_default();
    if binary.starts_with("steamapp") || binary.ends_with("exe") {
        return AppKind::Game;
    }
    if listed(CHAT, app) {
        AppKind::Chat
    } else if listed(MUSIC, app) {
        AppKind::Music
    } else if listed(GAME, app) {
        AppKind::Game
    } else if listed(BROWSER, app) {
        AppKind::Browser
    } else {
        AppKind::Other
    }
}

/// A ready-made split of applications over the console's channels.
#[derive(Clone, Copy, Debug)]
pub struct RoutingPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    assignments: &'static [(AppKind, PlaybackChannel)],
}

impl RoutingPreset {
    /// Channel this preset gives to a kind of application.
    pub fn channel_for(&self, kind: AppKind) -> PlaybackChannel {
        self.assignments.iter().find(|(k, _)| *k == kind).map_or(PlaybackChannel::System, |(_, c)| *c)
    }
}

pub const PRESETS: [RoutingPreset; 3] = [
    RoutingPreset {
        id: "four-way",
        name: tr_noop!("Game, music, chat and system apart"),
        description: tr_noop!(
            "Each kind of application gets its own fader; browsers and everything else stay on System."
        ),
        assignments: &[
            (AppKind::Chat, PlaybackChannel::Chat),
            (AppKind::Music, PlaybackChannel::Music),
            (AppKind::Game, PlaybackChannel::Game),
        ],
    },
    RoutingPreset {
        id: "chat-apart",
        name: tr_noop!("Chat apart"),
        description: tr_noop!("Voice chat on its own fader so you can lower it without touching the rest."),
        assignments: &[(AppKind::Chat, PlaybackChannel::Chat)],
    },
    RoutingPreset {
        id: "music-off-air",
        name: tr_noop!("Music on a spare fader"),
        description: tr_noop!(
            "Like the four-way split, with music on Virtual A so that it can be kept out of the stream or recording mix on the console."
        ),
        assignments: &[
            (AppKind::Chat, PlaybackChannel::Chat),
            (AppKind::Music, PlaybackChannel::VirtualA),
            (AppKind::Game, PlaybackChannel::Game),
        ],
    },
];

/// Looks a preset up by id.
pub fn preset(id: &str) -> Option<&'static RoutingPreset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// A rule the preset suggests for one application.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposedRule {
    pub app_key: String,
    pub display_name: String,
    pub identity: AppIdentity,
    pub kind: AppKind,
    pub channel: PlaybackChannel,
    /// The application already plays to that channel.
    pub already_there: bool,
}

/// Why an application got no suggestion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skipped {
    pub display_name: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proposal {
    pub rules: Vec<ProposedRule>,
    pub skipped: Vec<Skipped>,
}

impl Proposal {
    /// Remembers every proposed rule; returns how many were stored.
    pub fn apply_to(&self, store: &mut RuleStore) -> usize {
        for rule in &self.rules {
            store.remember(
                &rule.identity,
                Direction::Playback,
                RuleTarget::Playback { channel: rule.channel },
            );
        }
        self.rules.len()
    }
}

/// Suggests a channel for each application that plays sound.
pub fn propose(preset: &RoutingPreset, overview: &Overview) -> Proposal {
    let mut proposal = Proposal::default();
    for app in overview.applications.iter().filter(|a| !a.playback.is_empty()) {
        let kind = classify(app);
        let channel = preset.channel_for(kind);
        let available = overview.console.as_ref().is_some_and(|c| c.playback_node(channel).is_some());
        if !available {
            proposal.skipped.push(Skipped {
                display_name: app.display_name.clone(),
                reason: tr!(
                    "the console has no {channel} channel in its current mode",
                    channel = channel.display_name()
                ),
            });
            continue;
        }
        let already_there = app
            .playback
            .iter()
            .all(|s| matches!(s.destination, Destination::Console(ChannelRef::Playback(c)) if c == channel));
        proposal.rules.push(ProposedRule {
            app_key: app.key.clone(),
            display_name: app.display_name.clone(),
            identity: app.identity.clone(),
            kind,
            channel,
            already_there,
        });
    }
    proposal
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::Graph;

    fn overview(text: &str) -> Overview {
        Overview::from_graph(&Graph::from_dump(text).unwrap())
    }

    fn kind_of(overview: &Overview, name: &str) -> AppKind {
        classify(overview.applications.iter().find(|a| a.display_name == name).unwrap())
    }

    #[test]
    fn classifies_known_applications() {
        let o = overview(include_str!("../tests/fixtures/dynamic.json"));
        assert_eq!(kind_of(&o, "Discord"), AppKind::Chat);
        assert_eq!(kind_of(&o, "spotify"), AppKind::Music);
        assert_eq!(kind_of(&o, "Zen"), AppKind::Browser);
        assert_eq!(kind_of(&o, "Google Chrome"), AppKind::Browser);
        assert_eq!(kind_of(&o, "Game"), AppKind::Game);
        assert_eq!(kind_of(&o, "Pinned Recorder"), AppKind::Other);
    }

    #[test]
    fn four_way_split_for_the_recorded_desktop() {
        let o = overview(include_str!("../tests/fixtures/dynamic.json"));
        let p = propose(preset("four-way").unwrap(), &o);
        let channel = |name: &str| p.rules.iter().find(|r| r.display_name == name).unwrap().channel;
        assert_eq!(channel("Discord"), PlaybackChannel::Chat);
        assert_eq!(channel("spotify"), PlaybackChannel::Music);
        assert_eq!(channel("Game"), PlaybackChannel::Game);
        assert_eq!(channel("Zen"), PlaybackChannel::System);
        assert!(p.rules.iter().find(|r| r.display_name == "Discord").unwrap().already_there);
        assert!(!p.rules.iter().find(|r| r.display_name == "spotify").unwrap().already_there);
        assert!(p.skipped.is_empty());
    }

    #[test]
    fn basic_mode_skips_what_it_cannot_route() {
        let o = overview(include_str!("../tests/fixtures/basic.json"));
        let p = propose(preset("four-way").unwrap(), &o);
        assert!(p.skipped.iter().any(|s| s.display_name == "spotify" && s.reason.contains("Music")));
        assert!(p.rules.iter().any(|r| r.channel == PlaybackChannel::System));
    }

    #[test]
    fn applying_a_proposal_stores_rules() {
        let o = overview(include_str!("../tests/fixtures/dynamic.json"));
        let p = propose(preset("chat-apart").unwrap(), &o);
        let mut store = RuleStore::new();
        assert_eq!(p.apply_to(&mut store), p.rules.len());
        let spotify = o.applications.iter().find(|a| a.display_name == "spotify").unwrap();
        let rule = store.rule_for(&spotify.identity, Direction::Playback).unwrap();
        assert_eq!(rule.target, RuleTarget::Playback { channel: PlaybackChannel::System });
    }

    #[test]
    fn declared_roles_win() {
        let o = overview(include_str!("../tests/fixtures/dynamic.json"));
        let mut app = o.applications.iter().find(|a| a.display_name == "Zen").unwrap().clone();
        app.playback[0].role = Some("Game".into());
        assert_eq!(classify(&app), AppKind::Game);
    }

    #[test]
    fn preset_lookup() {
        assert!(preset("nope").is_none());
        assert_eq!(PRESETS.len(), 3);
        assert_eq!(preset("music-off-air").unwrap().channel_for(AppKind::Music), PlaybackChannel::VirtualA);
    }
}
