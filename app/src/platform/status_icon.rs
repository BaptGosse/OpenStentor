//! The icon of the notification area on Linux, through the StatusNotifierItem protocol.
//!
//! It says what is going on at a glance: a red disc while a recording runs, an orange one when
//! everything is muted, a grey one when the console is away. Its menu holds the three actions
//! that are asked most often.

use std::sync::{Arc, Mutex, PoisonError};

use ksni::blocking::TrayMethods;
use openstentor_i18n::{tr, trn};

use crate::background::{APP_ID, TrayAction, TrayActions, TrayState};
use crate::shortcuts::Emergency;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Ready,
    Recording,
    Muted,
    Away,
}

fn look(state: TrayState) -> Look {
    if state.away {
        Look::Away
    } else if state.recording || state.paused {
        Look::Recording
    } else if state.all_muted {
        Look::Muted
    } else {
        Look::Ready
    }
}

fn words(state: TrayState) -> String {
    match look(state) {
        Look::Away => tr!("Console away"),
        Look::Recording if state.paused => tr!("Recording paused"),
        Look::Recording => tr!("Recording"),
        Look::Muted => tr!("Everything is muted"),
        Look::Ready if state.muted > 0 => {
            trn!("{n} channel muted", "{n} channels muted", state.muted)
        }
        Look::Ready => tr!("Ready"),
    }
}

/// A disc of one colour on a transparent square, as the ARGB32 pixels the protocol takes.
fn disc(size: i32, rgb: [u8; 3]) -> ksni::Icon {
    let (centre, radius) = (f64::from(size) / 2.0, f64::from(size) / 2.0 - 1.0);
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let distance = (f64::from(x) + 0.5 - centre).hypot(f64::from(y) + 0.5 - centre);
            let alpha = ((radius + 0.5 - distance).clamp(0.0, 1.0) * 255.0) as u8;
            data.extend_from_slice(&[alpha, rgb[0], rgb[1], rgb[2]]);
        }
    }
    ksni::Icon { width: size, height: size, data }
}

fn colour(look: Look) -> Option<[u8; 3]> {
    match look {
        Look::Ready => None,
        Look::Recording => Some([0xd9, 0x3a, 0x4a]),
        Look::Muted => Some([0xe8, 0x8a, 0x2e]),
        Look::Away => Some([0x8a, 0x8f, 0x9c]),
    }
}

struct Icon {
    actions: TrayActions,
    state: Arc<Mutex<TrayState>>,
}

impl Icon {
    fn now(&self) -> TrayState {
        *self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ksni::Tray for Icon {
    fn id(&self) -> String {
        APP_ID.into()
    }

    fn icon_name(&self) -> String {
        if colour(look(self.now())).is_some() { String::new() } else { APP_ID.into() }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        colour(look(self.now()))
            .map(|rgb| vec![disc(22, rgb), disc(32, rgb), disc(48, rgb)])
            .unwrap_or_default()
    }

    fn status(&self) -> ksni::Status {
        if look(self.now()) == Look::Recording { ksni::Status::NeedsAttention } else { ksni::Status::Active }
    }

    fn attention_icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon_pixmap()
    }

    fn title(&self) -> String {
        "OpenStentor".into()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "OpenStentor".into(),
            description: words(self.now()),
            icon_name: String::new(),
            icon_pixmap: Vec::new(),
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        (self.actions.show)();
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::MenuItem;
        use ksni::menu::StandardItem;
        let state = self.now();
        let running = state.recording || state.paused;
        let act = |action: TrayAction| -> Box<dyn Fn(&mut Self) + Send> {
            Box::new(move |t: &mut Self| (t.actions.act)(action))
        };
        vec![
            StandardItem { label: words(state), enabled: false, ..Default::default() }.into(),
            MenuItem::Separator,
            StandardItem {
                label: if running { tr!("Stop recording") } else { tr!("Start recording") },
                icon_name: if running { "media-playback-stop".into() } else { "media-record".into() },
                activate: act(TrayAction::Record),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: match state.emergency {
                    Emergency::PutsBack => tr!("Put the channels back"),
                    Emergency::Mutes | Emergency::Nothing => tr!("Mute everything"),
                },
                icon_name: "audio-volume-muted".into(),
                enabled: state.emergency != Emergency::Nothing,
                activate: act(TrayAction::MuteAll),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: tr!("Add a marker"),
                icon_name: "bookmark-new".into(),
                enabled: running,
                activate: act(TrayAction::Marker),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: tr!("Show OpenStentor"),
                icon_name: "window-new".into(),
                activate: Box::new(|t: &mut Self| (t.actions.show)()),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: tr!("Quit"),
                icon_name: "application-exit".into(),
                activate: Box::new(|t: &mut Self| (t.actions.quit)()),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub struct Handle(ksni::blocking::Handle<Icon>);

impl Handle {
    pub fn stop(self) {
        drop(self.0.shutdown());
    }

    /// Asks the desktop to read the icon and the menu again, after the language or the state changed.
    pub fn refresh(&self) {
        let handle = self.0.clone();
        std::thread::spawn(move || {
            let _ = handle.update(|_| ());
        });
    }
}

pub fn spawn(actions: TrayActions, state: Arc<Mutex<TrayState>>) -> Result<Handle, String> {
    Icon { actions, state }.spawn().map(Handle).map_err(|e| e.to_string())
}

/// What to tell the person when no program of the desktop shows icons: GNOME does not, without an
/// extension.
pub fn missing_host_hint() -> Option<String> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    desktop.split(':').any(|part| part == "gnome").then(crate::background::gnome_extension_hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_says_the_most_urgent_thing() {
        let calm = TrayState::default();
        assert_eq!(look(calm), Look::Ready);
        assert_eq!(look(TrayState { recording: true, ..calm }), Look::Recording);
        assert_eq!(look(TrayState { all_muted: true, ..calm }), Look::Muted);
        assert_eq!(look(TrayState { recording: true, all_muted: true, ..calm }), Look::Recording);
        assert_eq!(look(TrayState { recording: true, away: true, ..calm }), Look::Away);
    }

    #[test]
    fn a_disc_is_opaque_in_the_middle_and_clear_in_the_corners() {
        let icon = disc(22, [10, 20, 30]);
        assert_eq!((icon.width, icon.height, icon.data.len()), (22, 22, 22 * 22 * 4));
        let pixel = |x: usize, y: usize| &icon.data[(y * 22 + x) * 4..][..4];
        assert_eq!(pixel(11, 11), &[255, 10, 20, 30]);
        assert_eq!(pixel(0, 0)[0], 0);
    }

    #[test]
    fn the_words_follow_the_look() {
        let calm = TrayState::default();
        assert_eq!(words(calm), "Ready");
        assert_eq!(words(TrayState { recording: true, ..calm }), "Recording");
        assert_eq!(words(TrayState { recording: true, paused: true, ..calm }), "Recording paused");
        assert_eq!(words(TrayState { away: true, ..calm }), "Console away");
        assert_eq!(words(TrayState { muted: 2, ..calm }), "2 channels muted");
        assert_eq!(words(TrayState { muted: 1, ..calm }), "1 channel muted");
    }
}
