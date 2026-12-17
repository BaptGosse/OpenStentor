# Epic 13: automation and remote control

Issue #13. Code: `app/src/api/`, `app/src/cli.rs`, `app/src/main.rs`, preferences in
`app/src/prefs.rs`. Reference: `docs/automation.md`.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E13-01 | static | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | no finding in `app/src/api`, `cli.rs`, `main.rs` | to run |
| E13-02 | static | `cargo deny check` | clap, clap_complete, clap_mangen, roff, rustix features accepted | to run |
| E13-03 | unit | `cargo test -p openstentor api::` | all pass (types, exec, hub, dispatch, midi, osc, ws, socket, token, error) | to run |
| E13-04 | unit | `cargo test -p openstentor cli::` | all pass (existing commands, new grammar, errors, completions) | to run |
| E13-05 | unit | `cargo test -p openstentor --test api` | all pass: API through a real socket in a temp dir, errors, events, meters opt-in, malformed and oversized input, socket mode 0600, single instance, WebSocket token and origin, OSC commands and feedback | to run |
| E13-06 | unit | `cargo test -p openstentor prefs` | preferences round trip with the new fields, old files still load | to run |
| E13-39 | unit | `cargo test -p openstentor api::exec` | a raw write that the guard refuses, or that restarts the console or takes its storage, is answered as refused; the network cannot save a show with its passwords | to run |
| E13-10 | e2e | start `OPENSTENTOR_SOCKET=$T/o.sock openstentor --demo` (XDG folders in a scratch dir), then `OPENSTENTOR_SOCKET=$T/o.sock openstentor --demo channel 1 mute` | the demo window shows channel 1 muted | to run |
| E13-11 | e2e | same setup, `openstentor --demo --json info` | JSON of the running demo, 9 channels | to run |
| E13-12 | e2e | same setup, start `openstentor --demo` a second time | exits 0 at once, the first window comes to the front, no second window | to run |
| E13-13 | e2e | `kill -9` the demo application, then start it again | starts normally (stale socket replaced) | to run |
| E13-14 | e2e | without any application: `openstentor --demo channel 3 mute toggle` then `record status` | works on its own simulated console, no socket left behind | to run |
| E13-15 | e2e | `openstentor --demo watch --topic channel` while another terminal runs `channel 2 mute` | one `channel 2 ... muted` line appears | to run |
| E13-16 | e2e | `openstentor completions bash`, `zsh`, `fish`, then `openstentor man \| man -l -` | scripts and page are produced | to run |
| E13-17 | e2e | `ls -l $XDG_RUNTIME_DIR/openstentor*.sock` while the demo runs | mode `srw-------`, owned by you | to run |
| E13-18 | e2e | enable `websocket_enabled` in a scratch preferences file, run the OBS dock page of the documentation | the mute button and the state text work; a page from another origin is refused | to run |
| E13-19 | e2e | enable `osc_enabled`, send `/openstentor/channel/2/mute 1` with `oscsend`, listen with `oscdump` | channel 2 muted in the demo, feedback received | to run |
| E13-20 | e2e | `openstentor --demo raw set 0 x 1` | refused, asks for `--unsafe` | to run |
| E13-30 | hardware | with the application running on the real console: `openstentor info`, `openstentor channels`, `openstentor watch --topic channel` | state matches the console, moving a fader or pressing mute prints events; no second process opens the hidraw device | to run |
| E13-31 | hardware | `openstentor channel 3 mute`, then `unmute` (undo) | the channel LED and the sound follow; **care**: this mutes live sound | to run |
| E13-32 | hardware | `openstentor channel V2 level 50%`, then back | the virtual fader moves on screen and on the console | to run |
| E13-33 | hardware | `openstentor channel 1 level 50%` | refused with `not_allowed`, nothing changes | to run |
| E13-34 | hardware | `openstentor pad press 1 1` on a pad with a sound | the pad plays as if pushed (**care**: audible) | to run |
| E13-35 | hardware | `openstentor record start`, wait, `marker`, `stop` | the recorder starts, a marker is dropped, it stops and a recording appears; the effect of `requestDropMarker` is unverified. **Care**: writes a recording to the card | to run |
| E13-36 | hardware | `openstentor midi devices`, then `openstentor midi monitor` and press a pad configured to send a note | the port is found; the note is printed | to run |
| E13-37 | hardware | add a binding (note trigger to `channel.mute`) in the preferences with `midi_enabled`, restart the application, press the pad | the channel mutes; unplug and replug the console, it still works | to run |
| E13-38 | hardware | `openstentor midi note 10 36` | what the console does depends on its MIDI input settings; check nothing unwanted is triggered. **Care** | to run |
| E13-50 | unit | `cargo test -p openstentor notices::` | all pass: lost only during a recording, no repeat, nearly full once per recording, ended with its length and the copy offer, silent when the window is in front or a recording runs, a long job only, switches | to run |
| E13-51 | unit | `cargo test -p openstentor shortcuts::` | all pass: every action leads back to its name, the command line of each, the emergency puts back what it muted and nothing else, each console has its own memory, everything muted by hand stays muted, one press heard twice runs once, a key held down acts once | to run |
| E13-52 | unit | `cargo test -p openstentor desktop::` and `cargo test -p openstentor platform::status_icon` | all pass: the tray says recording, muted and away, a demonstration keeps its notices, the pictures have their states, the disc is drawn, shortcuts the desktop ended are said to have stopped, a portal that starts again is asked again unless it keeps stopping | to run |
| E13-53 | unit | `cargo test -p openstentor cli::` | `record toggle`, `mute-all [on\|off\|toggle]` and `pad shown N` are read | to run |
| E13-54 | e2e | `openstentor --demo record toggle`, again, then `openstentor --demo mute-all`, `mute-all toggle` and `pad shown 3` against a running demo | the recorder starts then stops, every channel mutes then unmutes, pad 3 of the bank shown plays | to run |
| E13-55 | e2e | `OPENSTENTOR_DESKTOP_STATE=shortcuts-bound openstentor --demo --page settings --state section=11` at 1280x800 and 900x600 | the page lists every action with its key, then the command line block with a Copy key; nothing is cut in German and Russian (`--language de`, `ru`) | to run |
| E13-56 | e2e | the same with `shortcuts-none`, then without the variable | without a portal the rows disappear and the note says what to do; without the variable the button Choose the keys is there and no key is set | to run |
| E13-57 | e2e | `--demo --page settings --state section=10` | five switches, the first four on and the last off, the service line, the rule under them; no notification reaches the desktop | to run |
| E13-58 | e2e | `--demo --page settings --state section=9 --state tray-gnome` | the Background section says plainly that GNOME needs its extension | to run |
| E13-59 | hardware | on GNOME 48 or later under Wayland: Settings, Keyboard shortcuts, Choose the keys, give a key to Marker and Mute everything | the dialog of GNOME lists the actions; the keys work while another program is in front; a second press of Mute everything puts the channels back; restart: they still work | to run |
| E13-60 | hardware | on KDE Plasma 6: the same | the same, keys listed in the system settings, Shortcuts | to run |
| E13-61 | hardware | on GNOME without the AppIndicator extension, switch on Keep running in the background | the page says the extension is missing; closing the window quits the application | to run |
| E13-62 | hardware | on GNOME with the extension: record from the console | the icon turns into a red disc, its menu says Recording and offers Stop recording and Add a marker | to run |
| E13-63 | hardware | **Care** (writes a recording): start a recording on the real console, unplug the USB cable, plug it again | a notification says the console went away; with Console is back on, another says it is back | to run |
| E13-64 | hardware | stop a recording from the console while the window is behind another | a notification gives its length with Copy it; the button opens the Recordings page on that recording without starting the copy. Nothing when stopped from the window | to run |
| E13-65 | hardware | in a Flatpak, trigger the same notifications and the shortcut dialog | they work with the manifest as it is | to run |
| E13-66 | hardware | on Windows 11 and macOS: trigger a notification | it shows under the name OpenStentor on Windows, under the Script Editor on macOS; no button | to run |
| E13-67 | hardware | with a key on Marker, `systemctl --user restart xdg-desktop-portal`, wait five seconds, press the key; then keep the key of Mute everything down for two seconds | the key still works and no dialog opened; everything is muted once and stays muted | to run |
| E13-68 | hardware | press the key of Mute everything, unmute one channel by hand, press again; then mute every channel by hand and press once | the channels it muted come back, the one opened by hand stays open; the last press changes nothing | to run |

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E13-69 | unit | `cargo test -p openstentor api::midi` | the `sound`, `keys` and `stop_sounds` actions are read and written by the preferences file with their defaults, and the release of a held pad stops a held sound, whatever value the pad sends then; a binding with a `source` answers that console only and one without answers all of them; a binding that presses a pad does not run again for what the console answers | to run |
| E13-70 | e2e | `--demo --page settings --state section=14` after a sound and a shortcut were chosen on a pad | the list shows "Play <file>" and "Press <keys>" with the message of the pad; the editor of such a line says that it is set from its pad on the Pads page and keeps it as it is; "Stop all sounds of this computer" is in the list of actions; the program is still the last choice but one | to run |
| E13-71 | hardware | Choose a sound for a pad, then edit its message on the console, once with the editor of the pad open in OpenStentor and once with another pad open | with the editor open the sound follows the new message; with another pad open the binding keeps the old message and stays in Settings, and the pad shows nothing until something is chosen | to run |
| E13-72 | hardware | **care** Choose "Do an action of OpenStentor", "Press a pad", on a trigger pad, with its own bank and number, and press it once | note whether the console sends the MIDI message of a pad that is pressed from the computer; the binding runs at most once in 0.4 s and nothing goes on by itself | to run |
| E13-73 | hardware | Turn the record key on and off with `openstentor midi monitor` open, the bindings off | note the message: controller 17 on channel 1 with 1 then 0 is expected; it decides whether the warning of the pads that send it is right | to run |
| E13-74 | unit | `cargo test -p openstentor prefs::` | saving a copy of the preferences read earlier keeps the folders of sounds and the interface mode written since; a file that cannot be read is neither replaced nor taken for an empty one | to run |
| E13-75 | unit | `cargo test -p openstentor api::exec::tests::a_raw_source` | a raw write of `channelInputSource` that would put a source on two channels, or bring it where it is heard at once, is refused without `unsafe` with the reason in the message ("… would be on two channels", "… would be heard at once on channel 3: its fader is up…") and goes through with it; freeing a channel and any other property are not commented | to run |
| E13-76 | e2e | `openstentor --demo raw set PATH channelInputSource N` where PATH is a channel of the demo and N the source another channel plays, then the same with `--unsafe`, then `raw get PATH channelInputSource` | without `--unsafe` the error names why (source on two channels, or heard at once) and asks for `--unsafe`; with it the value is written as given (the demonstration console does not move a source off another channel) | to run |
