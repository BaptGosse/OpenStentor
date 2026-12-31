//! Settings of the application itself, kept in `preferences.json` in the configuration folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use openstentor_device::{Capabilities, Capability};
use openstentor_i18n::tr;
use serde::{Deserialize, Serialize};

use crate::api::midi::Binding;
use crate::api::obs_show::Setup as ObsSetup;
use crate::paths;

pub const FILE: &str = "preferences.json";

/// Unknown fields are ignored and missing ones take their default, so that files written by
/// another version still load.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Shows every parameter instead of the essential ones.
    pub advanced: bool,
    /// Interface language as a BCP 47 tag; empty to follow the system.
    pub language: String,
    /// `light` or `dark`; empty to follow the system.
    pub theme: String,
    /// Size of the interface in percent: 90, 100, 115, 130, 150 or 175.
    pub size: u32,
    /// More contrast: `on` or `off`; empty to follow the system.
    pub contrast: String,
    /// Saves the show each time a console connects.
    pub auto_backup: bool,
    /// Automatic backups kept; older ones are moved to the trash.
    pub backups_kept: u32,
    /// Keeps running in the background when the window is closed.
    pub keep_in_background: bool,
    pub start_hidden: bool,
    /// Notifications of the desktop: the console went away during a recording, the recording space
    /// is nearly full, a recording ended, a long copy or export finished, the console is back.
    pub notify_lost: bool,
    pub notify_full: bool,
    pub notify_ended: bool,
    pub notify_copied: bool,
    pub notify_back: bool,
    /// The global shortcuts were chosen once: the portal is asked for them again at each start.
    pub shortcuts_chosen: bool,
    /// The keys chosen in OpenStentor for each global shortcut, where the desktop does not choose them:
    /// the name of the action and its shortcut ("Ctrl+Alt+R").
    pub shortcut_keys: std::collections::BTreeMap<String, String>,
    /// Serves the local control socket, which also keeps the application to one instance.
    pub api_socket: bool,
    /// Address the network bridges listen on; only this computer by default.
    pub bridge_listen: String,
    pub websocket_enabled: bool,
    pub websocket_port: u16,
    /// Web page origins allowed to use the WebSocket besides localhost.
    pub websocket_origins: Vec<String>,
    /// Serves the remote page for phones and tablets, on every network address of this computer.
    pub remote_enabled: bool,
    pub remote_port: u16,
    /// Serves the dock for OBS, on this computer only.
    pub obs_dock_enabled: bool,
    pub obs_dock_port: u16,
    /// Sharing the console's sound on the local network: all off until turned on.
    pub lan: crate::lan::LanPrefs,
    pub osc_enabled: bool,
    pub osc_port: u16,
    /// `host:port` receiving OSC feedback; empty to answer whoever sent messages.
    pub osc_feedback: String,
    /// Reads the console's MIDI port and runs the bindings below.
    pub midi_enabled: bool,
    pub midi_bindings: Vec<Binding>,
    /// `host:port` of the WebSocket server of OBS, for the pads that control it; empty for this computer.
    pub obs_address: String,
    /// Controls OBS: keeps a connection open to follow what it does. Off until chosen.
    pub obs_control: bool,
    /// The scene switcher, the tally and the faders that follow OBS.
    pub obs_setup: ObsSetup,
    /// Folders of sounds the Pads page reads for its library; none until the user adds one.
    pub library_folders: Vec<PathBuf>,
    /// Behaviour that is still being checked on a console: the level of physical channels, writing
    /// a saved show back, importing a board of pads, deleting the sounds no pad plays, choosing the
    /// reverb size and the robot voice of an effect pad.
    pub physical_level: bool,
    pub restore: bool,
    pub board_import: bool,
    pub unused_files: bool,
    pub voice_effects: bool,
    /// The 24 hour clock and the clock on the home screen of the console.
    pub clock_display: bool,
    /// The setup guide was shown: it never opens by itself again.
    pub guide_seen: bool,
    /// The first-visit note of the Mixes page was dismissed.
    pub mixes_intro_seen: bool,
    /// Looks for a newer version once a day while the application runs. Off until chosen.
    pub update_daily: bool,
    /// Offers each channel of the console to other software as a microphone of its own. Off until chosen.
    pub offer_channels: bool,
    /// Key of the source of the computer's sound chosen last in the pad recording panel; empty for the first.
    pub computer_source: String,
    /// Drives a GoXLR through GoXLR Utility.
    pub goxlr: bool,
    /// `host:port` of GoXLR Utility; empty for the usual one on this computer.
    pub goxlr_address: String,
    /// The names given to the GoXLR mixers, by serial number.
    pub goxlr_names: std::collections::BTreeMap<String, String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            advanced: false,
            language: String::new(),
            theme: String::new(),
            size: 100,
            contrast: String::new(),
            auto_backup: true,
            backups_kept: 20,
            keep_in_background: false,
            start_hidden: false,
            notify_lost: true,
            notify_full: true,
            notify_ended: true,
            notify_copied: true,
            notify_back: false,
            shortcuts_chosen: false,
            shortcut_keys: Default::default(),
            api_socket: true,
            bridge_listen: "127.0.0.1".into(),
            websocket_enabled: false,
            websocket_port: 9171,
            websocket_origins: Vec::new(),
            remote_enabled: false,
            remote_port: 9173,
            obs_dock_enabled: false,
            obs_dock_port: crate::api::dock::DEFAULT_PORT,
            lan: crate::lan::LanPrefs::default(),
            osc_enabled: false,
            osc_port: 9172,
            osc_feedback: String::new(),
            midi_enabled: false,
            midi_bindings: Vec::new(),
            obs_address: String::new(),
            obs_control: false,
            obs_setup: ObsSetup::default(),
            library_folders: Vec::new(),
            physical_level: false,
            restore: false,
            board_import: false,
            unused_files: false,
            voice_effects: false,
            clock_display: false,
            guide_seen: false,
            mixes_intro_seen: false,
            update_daily: false,
            offer_channels: false,
            computer_source: String::new(),
            goxlr: true,
            goxlr_address: String::new(),
            goxlr_names: Default::default(),
        }
    }
}

pub fn path() -> PathBuf {
    paths::config_dir().join(FILE)
}

impl Preferences {
    /// The behaviour under test that is switched on, by the preference or by
    /// `OPENSTENTOR_CAPABILITIES`.
    pub fn capabilities(&self) -> Capabilities {
        let mut capabilities = Capabilities::from_env();
        for (chosen, capability) in [
            (self.physical_level, Capability::PhysicalLevel),
            (self.restore, Capability::Restore),
            (self.board_import, Capability::BoardImport),
            (self.unused_files, Capability::UnusedFiles),
            (self.voice_effects, Capability::VoiceEffects),
            (self.clock_display, Capability::ClockDisplay),
        ] {
            if chosen {
                capabilities.set(capability, true);
            }
        }
        capabilities
    }

    fn read(path: &Path) -> Option<Preferences> {
        let text = fs::read_to_string(path).ok()?;
        let mut prefs: Preferences = serde_json::from_str(&text).ok()?;
        let file: serde_json::Value = serde_json::from_str(&text).ok()?;
        if file.get("obs_setup").is_some_and(|setup| setup.get("pads").is_none()) {
            prefs.obs_setup.keep_what_worked(prefs.obs_control, &prefs.midi_bindings);
        }
        Some(prefs)
    }

    /// Reads the preferences; a missing or unreadable file gives the defaults.
    pub fn load(path: &Path) -> Preferences {
        Preferences::read(path).unwrap_or_default()
    }

    /// Takes from the file what other parts of the application write there on their own, so that a
    /// copy read earlier does not undo it: the interface mode, the folders of sounds and the channels offered to other software.
    pub fn take_shared(&mut self, path: &Path) {
        if let Some(file) = Preferences::read(path) {
            self.advanced = file.advanced;
            self.library_folders = file.library_folders;
            self.offer_channels = file.offer_channels;
        }
    }

    /// Writes a temporary file next to `path`, then renames it, so that a crash never leaves a
    /// truncated file. A file that cannot be read is left alone.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if fs::read_to_string(path).is_ok_and(|t| serde_json::from_str::<Preferences>(&t).is_err()) {
            return Err(io::Error::other(tr!(
                "{file} cannot be read, so it was left alone",
                file = path.display()
            )));
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        let partial = path.with_extension("json.new");
        fs::write(&partial, text)?;
        fs::rename(&partial, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_survive_a_round_trip_and_partial_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("openstentor").join(FILE);
        assert_eq!(Preferences::load(&path), Preferences::default());
        let prefs = Preferences {
            advanced: true,
            language: "fr".into(),
            theme: "dark".into(),
            ..Preferences::default()
        };
        prefs.save(&path).expect("save");
        assert_eq!(Preferences::load(&path), prefs);
        fs::write(&path, r#"{ "advanced": true, "from_the_future": 3 }"#).expect("write");
        assert_eq!(Preferences::load(&path), Preferences { advanced: true, ..Preferences::default() });
        fs::write(&path, "not json").expect("write");
        assert_eq!(Preferences::load(&path), Preferences::default());
        assert!(prefs.save(&path).is_err(), "what the person wrote by hand is not erased");
        assert_eq!(fs::read_to_string(&path).expect("read"), "not json");
    }

    #[test]
    fn a_copy_read_earlier_keeps_what_others_wrote_since() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(FILE);
        let mut early = Preferences { library_folders: vec!["/old".into()], ..Preferences::default() };
        early.take_shared(&path);
        assert_eq!(early.library_folders, [PathBuf::from("/old")], "there is no file yet");
        let since =
            Preferences { advanced: true, library_folders: vec!["/sounds".into()], ..Preferences::default() };
        since.save(&path).expect("save");
        early.midi_enabled = true;
        early.take_shared(&path);
        early.save(&path).expect("save");
        assert_eq!(Preferences::load(&path), Preferences { midi_enabled: true, ..since });
        fs::write(&path, "not json").expect("write");
        early.take_shared(&path);
        assert_eq!(early.library_folders, [PathBuf::from("/sounds")]);
    }

    #[test]
    fn behaviour_under_test_is_off_unless_chosen() {
        let off = Preferences::default();
        assert!(
            !off.physical_level
                && !off.restore
                && !off.board_import
                && !off.unused_files
                && !off.voice_effects
                && !off.clock_display
        );
        for (prefs, capability) in [
            (Preferences { physical_level: true, ..off.clone() }, Capability::PhysicalLevel),
            (Preferences { restore: true, ..off.clone() }, Capability::Restore),
            (Preferences { board_import: true, ..off.clone() }, Capability::BoardImport),
            (Preferences { unused_files: true, ..off.clone() }, Capability::UnusedFiles),
            (Preferences { voice_effects: true, ..off.clone() }, Capability::VoiceEffects),
            (Preferences { clock_display: true, ..off.clone() }, Capability::ClockDisplay),
        ] {
            assert!(prefs.capabilities().has(capability), "{}", capability.name());
        }
    }

    #[test]
    fn the_guide_is_not_seen_until_it_was_shown() {
        assert!(!Preferences::default().guide_seen);
        let loaded: Preferences = serde_json::from_str(r#"{ "advanced": true }"#).expect("parse");
        assert!(!loaded.guide_seen);
        let seen: Preferences = serde_json::from_str(r#"{ "guide_seen": true }"#).expect("parse");
        assert!(seen.guide_seen);
        assert!(!Preferences::default().mixes_intro_seen);
        let intro: Preferences = serde_json::from_str(r#"{ "mixes_intro_seen": true }"#).expect("parse");
        assert!(intro.mixes_intro_seen && !intro.guide_seen);
    }

    #[test]
    fn the_daily_look_for_a_new_version_is_off_until_chosen() {
        assert!(!Preferences::default().update_daily);
        let loaded: Preferences = serde_json::from_str(r#"{ "advanced": true }"#).expect("parse");
        assert!(!loaded.update_daily);
        let chosen: Preferences = serde_json::from_str(r#"{ "update_daily": true }"#).expect("parse");
        assert!(chosen.update_daily);
    }

    #[test]
    fn only_the_return_of_the_console_is_silent_at_first() {
        let defaults = Preferences::default();
        assert!(
            defaults.notify_lost && defaults.notify_full && defaults.notify_ended && defaults.notify_copied
        );
        assert!(!defaults.notify_back);
        assert!(!defaults.shortcuts_chosen);
        let loaded: Preferences = serde_json::from_str(r#"{ "advanced": true }"#).expect("parse");
        assert!(loaded.notify_lost && !loaded.notify_back);
    }

    #[test]
    fn automation_settings_are_safe_by_default_and_round_trip() {
        let defaults = Preferences::default();
        assert!(defaults.api_socket);
        assert!(!defaults.websocket_enabled && !defaults.osc_enabled && !defaults.midi_enabled);
        assert!(!defaults.remote_enabled);
        assert!(!defaults.obs_dock_enabled);
        assert_eq!(defaults.obs_dock_port, 9176);
        assert_eq!(defaults.lan, crate::lan::LanPrefs::default());
        assert!(
            !defaults.lan.http_on
                && !defaults.lan.rtp_on
                && !defaults.lan.vban_send_on
                && !defaults.lan.vban_recv_on
        );
        assert_eq!(defaults.bridge_listen, "127.0.0.1");
        let text = r#"{ "midi_enabled": true, "midi_bindings": [
            { "trigger": { "kind": "note_on", "number": 36 },
              "action": { "type": "shell", "program": "true" } } ] }"#;
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(FILE);
        fs::write(&path, text).expect("write");
        let loaded = Preferences::load(&path);
        assert!(loaded.midi_enabled);
        assert_eq!(loaded.midi_bindings.len(), 1);
        loaded.save(&path).expect("save");
        assert_eq!(Preferences::load(&path), loaded);
    }

    #[test]
    fn an_older_file_keeps_the_functions_of_obs_that_worked() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(FILE);
        let older = r#"{ "obs_control": true, "obs_setup": { "bank": 7, "scenes": ["Intro", "Outro"],
            "transition": { "fade": true, "duration_ms": 400 }, "tally": true, "video": { "enabled": true } } }"#;
        fs::write(&path, older).expect("write");
        let mut read = Preferences::load(&path);
        let setup = &read.obs_setup;
        assert!(!setup.pads, "no pad was linked");
        assert!(setup.video.enabled && setup.video.in_order);
        assert!(setup.transition.own && setup.transition.fade && setup.transition.duration_ms == 400);
        read.obs_setup.video.in_order = false;
        read.save(&path).expect("save");
        assert_eq!(Preferences::load(&path), read, "done once: what is turned off stays off");

        fs::write(&path, r#"{ "advanced": true }"#).expect("write");
        assert_eq!(Preferences::load(&path).obs_setup, ObsSetup::default());
    }

    #[test]
    fn the_obs_dock_is_off_in_an_old_file_and_its_choices_round_trip() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(FILE);
        fs::write(&path, r#"{ "remote_enabled": true, "remote_port": 9300 }"#).expect("write");
        let old = Preferences::load(&path);
        assert!(old.remote_enabled && old.remote_port == 9300);
        assert!(!old.obs_dock_enabled);
        assert_eq!(old.obs_dock_port, 9176);
        let chosen = Preferences { obs_dock_enabled: true, obs_dock_port: 9400, ..old };
        chosen.save(&path).expect("save");
        let again = Preferences::load(&path);
        assert!(again.obs_dock_enabled && again.obs_dock_port == 9400);
        assert_eq!(again, chosen);
        let text = fs::read_to_string(&path).expect("read");
        assert!(text.contains("obs_dock_enabled") && text.contains("obs_dock_port"));
    }
}
