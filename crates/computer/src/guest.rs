//! Remote guests: the link to a VDO.Ninja room, and the routing that lets a call app talk to the
//! console's chat channel.
//!
//! A call app (a browser on a VDO.Ninja link, Discord, Zoom, Jitsi, a phone through Bluetooth) plays
//! on the console's "Chat" channel and listens to the console's "USB 1 chat" return. The console
//! builds that return as a mix-minus: everyone except the guest, so the guest never hears themselves.

use crate::apps::{AppIdentity, Application, Direction, normalise};
use crate::console::{CaptureChannel, PlaybackChannel};
use crate::rules::{RuleStore, RuleTarget};

/// The address of the VDO.Ninja service.
pub const VDO_NINJA: &str = "https://vdo.ninja/";
/// Characters in a room name.
pub const ROOM_LENGTH: usize = 20;
/// The 32 characters a room name is made of: lower case letters and digits without `l`, `o`, `0`, `1`.
pub const ROOM_ALPHABET: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";

/// A room name from random bytes of the operating system. 32 divides 256, so no letter is favoured.
pub fn room_name(random: &[u8; ROOM_LENGTH]) -> String {
    random.iter().map(|b| char::from(ROOM_ALPHABET[usize::from(b & 31)])).collect()
}

/// Whether a text is a room name this module makes.
pub fn is_room_name(text: &str) -> bool {
    text.len() == ROOM_LENGTH && text.bytes().all(|b| ROOM_ALPHABET.contains(&b))
}

/// Percent-encodes a value of a link: only letters, digits, `-`, `_`, `.` and `~` stay as they are.
pub fn encode_value(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(char::from(byte)),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// The two links of one room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invite {
    pub room: String,
    /// What the guest opens: the room, with sound only.
    pub guest_link: String,
    /// What the host opens: the director's page of the same room, with sound only.
    pub host_link: String,
}

impl Invite {
    /// The links of a room made from random bytes.
    pub fn new(random: &[u8; ROOM_LENGTH]) -> Invite {
        Invite::for_room(&room_name(random))
    }

    /// The links of a room by its name, which is encoded.
    pub fn for_room(room: &str) -> Invite {
        let room_value = encode_value(room);
        Invite {
            room: room.to_owned(),
            guest_link: format!("{VDO_NINJA}?room={room_value}&audioonly&novideo"),
            host_link: format!("{VDO_NINJA}?director={room_value}&showdirector&audioonly&novideo"),
        }
    }
}

/// Words that name a browser, compared one by one with the words of the application's names.
const BROWSERS: &[&str] = &[
    "firefox",
    "chrome",
    "chromium",
    "brave",
    "vivaldi",
    "edge",
    "msedge",
    "opera",
    "librewolf",
    "zen",
    "waterfox",
    "floorp",
    "epiphany",
    "falkon",
    "thorium",
    "mullvadbrowser",
    "torbrowser",
];

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    let text = text.trim();
    let text = text.strip_suffix("(deleted)").unwrap_or(text);
    let base = text.rsplit('/').next().unwrap_or(text);
    base.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(normalise)
}

/// Whether an application is a web browser.
pub fn is_browser(app: &AppIdentity) -> bool {
    [&app.name, &app.binary, &app.app_id]
        .into_iter()
        .flatten()
        .any(|text| words(text).any(|word| BROWSERS.contains(&word.as_str())))
}

/// A browser that plays or records sound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Browser {
    pub key: String,
    pub name: String,
}

/// The browsers that have an audio stream, in the order the system lists them.
pub fn browsers(applications: &[Application]) -> Vec<Browser> {
    applications
        .iter()
        .filter(|a| is_browser(&a.identity) && (!a.playback.is_empty() || !a.capture.is_empty()))
        .map(|a| Browser { key: a.key.clone(), name: a.display_name.clone() })
        .collect()
}

/// Which browser carries the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowserChoice {
    /// No browser has sound yet: the host link is not open, or it has not asked for the microphone.
    None,
    One(Browser),
    /// Several browsers have sound: the person says which one.
    Several(Vec<Browser>),
}

pub fn choose_browser(found: Vec<Browser>) -> BrowserChoice {
    match found.len() {
        0 => BrowserChoice::None,
        1 => found.into_iter().next().map_or(BrowserChoice::None, BrowserChoice::One),
        _ => BrowserChoice::Several(found),
    }
}

/// The channel an application plays on to reach the guest.
pub const TO_GUEST: PlaybackChannel = PlaybackChannel::Chat;
/// The channel an application listens to for the guest's own mix-minus.
pub const FROM_CONSOLE: CaptureChannel = CaptureChannel::ChatSend;

/// What an application was remembered for before a call took over, to give it back afterwards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Previous {
    pub playback: Option<RuleTarget>,
    pub capture: Option<RuleTarget>,
}

/// Remembers that an application plays on Chat and listens to USB 1 chat. Returns what it replaced.
pub fn route(rules: &mut RuleStore, app: &AppIdentity) -> Previous {
    let previous = Previous {
        playback: rules.rule_for(app, Direction::Playback).map(|r| r.target.clone()),
        capture: rules.rule_for(app, Direction::Capture).map(|r| r.target.clone()),
    };
    rules.remember(app, Direction::Playback, RuleTarget::Playback { channel: TO_GUEST });
    rules.remember(app, Direction::Capture, RuleTarget::Capture { channel: FROM_CONSOLE });
    previous
}

/// Whether an application is remembered on both sides of the call.
pub fn is_routed(rules: &RuleStore, app: &AppIdentity) -> bool {
    let plays = rules
        .rule_for(app, Direction::Playback)
        .is_some_and(|r| r.target == RuleTarget::Playback { channel: TO_GUEST });
    let listens = rules
        .rule_for(app, Direction::Capture)
        .is_some_and(|r| r.target == RuleTarget::Capture { channel: FROM_CONSOLE });
    plays && listens
}

/// Takes the two rules of a call away and puts back what they replaced. Rules that are not the
/// call's own are never touched. Returns whether something changed.
pub fn unroute(rules: &mut RuleStore, app: &AppIdentity, previous: &Previous) -> bool {
    let mut changed = false;
    let sides = [
        (Direction::Playback, RuleTarget::Playback { channel: TO_GUEST }, &previous.playback),
        (Direction::Capture, RuleTarget::Capture { channel: FROM_CONSOLE }, &previous.capture),
    ];
    for (direction, ours, before) in sides {
        let Some(rule) = rules.rule_for(app, direction) else { continue };
        if rule.target != ours {
            continue;
        }
        let id = rule.id.clone();
        match before {
            Some(target) => {
                rules.remember(app, direction, target.clone());
            }
            None => {
                rules.forget(&id);
            }
        }
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::Destination;
    use crate::apps::Stream;
    use crate::graph::NodeState;

    fn identity(name: &str, binary: &str, app_id: Option<&str>) -> AppIdentity {
        AppIdentity {
            name: Some(name.into()),
            binary: Some(binary.into()),
            app_id: app_id.map(str::to_owned),
        }
    }

    fn stream(direction: Direction) -> Stream {
        Stream {
            node_id: 1,
            serial: 1,
            direction,
            state: NodeState::Running,
            media_name: None,
            role: None,
            volume: None,
            mute: None,
            destination: Destination::Unlinked,
            requested: None,
            declared: None,
            pin: None,
        }
    }

    fn application(key: &str, who: AppIdentity, with_stream: bool) -> Application {
        Application {
            key: key.into(),
            display_name: who.name.clone().unwrap_or_default(),
            identity: who,
            icon_name: None,
            process_id: None,
            playback: if with_stream { vec![stream(Direction::Playback)] } else { vec![] },
            capture: vec![],
        }
    }

    #[test]
    fn room_names_have_the_length_and_alphabet() {
        let all: Vec<u8> = (0..=255).collect();
        for chunk in all.chunks(ROOM_LENGTH).filter(|c| c.len() == ROOM_LENGTH) {
            let mut bytes = [0u8; ROOM_LENGTH];
            bytes.copy_from_slice(chunk);
            let name = room_name(&bytes);
            assert_eq!(name.len(), ROOM_LENGTH);
            assert!(is_room_name(&name), "{name}");
            assert!(!name.contains(['l', 'o', '0', '1']));
        }
    }

    #[test]
    fn every_byte_value_maps_evenly() {
        let mut counts = [0u32; 32];
        for b in 0..=255u8 {
            let mut bytes = [0u8; ROOM_LENGTH];
            bytes[0] = b;
            let first = room_name(&bytes).as_bytes()[0];
            let at = ROOM_ALPHABET.iter().position(|c| *c == first);
            counts[at.unwrap_or(0)] += 1;
        }
        assert!(counts.iter().all(|c| *c == 8));
    }

    #[test]
    fn different_bytes_make_different_rooms() {
        assert_ne!(room_name(&[1; ROOM_LENGTH]), room_name(&[2; ROOM_LENGTH]));
        assert!(!is_room_name("short"));
        assert!(!is_room_name(&"A".repeat(ROOM_LENGTH)));
    }

    #[test]
    fn the_links_carry_only_documented_parameters() {
        let invite = Invite::new(&[0; ROOM_LENGTH]);
        assert_eq!(invite.room, "a".repeat(ROOM_LENGTH));
        assert_eq!(invite.guest_link, format!("https://vdo.ninja/?room={}&audioonly&novideo", invite.room));
        assert_eq!(
            invite.host_link,
            format!("https://vdo.ninja/?director={}&showdirector&audioonly&novideo", invite.room)
        );
        assert!(!invite.guest_link.contains("director"));
    }

    #[test]
    fn a_room_name_is_percent_encoded() {
        let invite = Invite::for_room("my show&x=1 é");
        assert_eq!(invite.guest_link, "https://vdo.ninja/?room=my%20show%26x%3D1%20%C3%A9&audioonly&novideo");
        assert_eq!(encode_value("a-b_c.d~e"), "a-b_c.d~e");
    }

    #[test]
    fn browsers_are_told_by_their_words() {
        assert!(is_browser(&identity("Firefox", "firefox", None)));
        assert!(is_browser(&identity("Google Chrome", "chrome (deleted)", None)));
        assert!(is_browser(&identity(
            "Chromium",
            "/usr/lib/chromium/chromium",
            Some("org.chromium.Chromium")
        )));
        assert!(is_browser(&identity("Zen", "zen-bin", Some("app.zen_browser.zen"))));
        assert!(is_browser(&identity("Microsoft Edge", "msedge", None)));
        assert!(!is_browser(&identity("Discord", "Discord", None)));
        assert!(!is_browser(&identity("Zenity", "zenity", None)));
        assert!(!is_browser(&identity("Spotify", "spotify", None)));
    }

    #[test]
    fn only_browsers_with_sound_are_offered() {
        let apps = vec![
            application("a", identity("Firefox", "firefox", None), true),
            application("b", identity("Discord", "Discord", None), true),
            application("c", identity("Chromium", "chromium", None), false),
        ];
        let found = browsers(&apps);
        assert_eq!(found, vec![Browser { key: "a".into(), name: "Firefox".into() }]);
    }

    #[test]
    fn the_choice_asks_only_when_several_browsers_have_sound() {
        let one = Browser { key: "a".into(), name: "Firefox".into() };
        let two = Browser { key: "b".into(), name: "Chromium".into() };
        assert_eq!(choose_browser(vec![]), BrowserChoice::None);
        assert_eq!(choose_browser(vec![one.clone()]), BrowserChoice::One(one.clone()));
        assert_eq!(choose_browser(vec![one.clone(), two.clone()]), BrowserChoice::Several(vec![one, two]));
    }

    #[test]
    fn routing_creates_two_rules_and_removing_them_leaves_other_applications_alone() {
        let mut rules = RuleStore::new();
        let browser = identity("Firefox", "firefox", None);
        let other = identity("Spotify", "spotify", None);
        rules.remember(&other, Direction::Playback, RuleTarget::Playback { channel: PlaybackChannel::Music });
        assert!(!is_routed(&rules, &browser));
        let previous = route(&mut rules, &browser);
        assert_eq!(previous, Previous::default());
        assert!(is_routed(&rules, &browser));
        assert_eq!(rules.rules().len(), 3);
        assert_eq!(
            rules.rule_for(&browser, Direction::Playback).map(|r| r.target.clone()),
            Some(RuleTarget::Playback { channel: PlaybackChannel::Chat })
        );
        assert_eq!(
            rules.rule_for(&browser, Direction::Capture).map(|r| r.target.clone()),
            Some(RuleTarget::Capture { channel: CaptureChannel::ChatSend })
        );
        assert!(unroute(&mut rules, &browser, &previous));
        assert!(!is_routed(&rules, &browser));
        assert_eq!(rules.rules().len(), 1);
        assert_eq!(
            rules.rule_for(&other, Direction::Playback).map(|r| r.target.clone()),
            Some(RuleTarget::Playback { channel: PlaybackChannel::Music })
        );
    }

    #[test]
    fn removing_the_routing_gives_back_what_it_replaced() {
        let mut rules = RuleStore::new();
        let browser = identity("Firefox", "firefox", None);
        rules.remember(
            &browser,
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Music },
        );
        let previous = route(&mut rules, &browser);
        assert_eq!(previous.playback, Some(RuleTarget::Playback { channel: PlaybackChannel::Music }));
        assert_eq!(previous.capture, None);
        assert!(unroute(&mut rules, &browser, &previous));
        assert_eq!(rules.rules().len(), 1);
        assert_eq!(
            rules.rule_for(&browser, Direction::Playback).map(|r| r.target.clone()),
            Some(RuleTarget::Playback { channel: PlaybackChannel::Music })
        );
    }

    #[test]
    fn a_rule_the_person_changed_meanwhile_is_not_removed() {
        let mut rules = RuleStore::new();
        let browser = identity("Firefox", "firefox", None);
        let previous = route(&mut rules, &browser);
        rules.remember(
            &browser,
            Direction::Playback,
            RuleTarget::Playback { channel: PlaybackChannel::Game },
        );
        assert!(unroute(&mut rules, &browser, &previous));
        assert_eq!(
            rules.rule_for(&browser, Direction::Playback).map(|r| r.target.clone()),
            Some(RuleTarget::Playback { channel: PlaybackChannel::Game })
        );
        assert!(rules.rule_for(&browser, Direction::Capture).is_none());
        assert!(!unroute(&mut rules, &browser, &previous));
    }
}
