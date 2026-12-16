# Epic 11: Console settings, network and calls

Issue #11, with #13 for the automation preferences. Code: `app/src/pages/settings.rs`,
`app/src/pages/settings_index.rs`, `app/src/pages/app_settings.rs`, `app/src/pages/midi_bindings.rs`,
`app/src/background.rs`, `crates/device/src/settings.rs`, `crates/ui/ui/pages/settings*`.

## Tasks of a person, counted in actions from any page

| Task | Actions | How |
|------|---------|-----|
| Make the screen less bright at night | 2 | Settings, drag "Screen brightness"; or type "night" in the search and press Enter |
| Connect a phone in Bluetooth | 2 | Settings, "Network and Bluetooth": the state is read there, the pairing itself is made on the console |
| Know whether the console is on the network | 2 | Settings, "Network and Bluetooth": Ethernet and Wi-Fi lines |
| Keep OpenCaster in the background | 3 | Settings, "Background", the switch |
| Let OBS control the console | 4 | Settings, "Remote control", WebSocket switch, "Copy" the token |
| Send a useful bug report | 4 | Settings, "Diagnostics", "Prepare the report", read it, "Copy" |

## Checks

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E11-01 | static | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | no finding in the files of the epic | to run |
| E11-02 | static | `cargo deny check` | `ksni` and its new dependencies accepted, `Unlicense` is allowed | to run |
| E11-03 | unit | `cargo test -p opencaster-device settings` | calls and CallMe states are read, accounts and the Wi-Fi name never reach `Debug`, versions and codes are typed | to run |
| E11-04 | unit | `cargo test -p opencaster pages::settings_index` | every setting has a unique key and a section; search finds by name, keyword and section | to run |
| E11-05 | unit | `cargo test -p opencaster pages::midi_bindings` | a binding survives the round trip through the editor, bad numbers are refused, a custom action is kept, learning fills the trigger | to run |
| E11-06 | unit | `cargo test -p opencaster pages::app_settings` | origins are cleaned or refused, only non-loopback addresses count as exposed, protection is described | to run |
| E11-07 | unit | `cargo test -p opencaster background` | the autostart entry is created and removed by the switch, programs are quoted as the Desktop Entry specification asks | to run |
| E11-08 | unit | `cargo test -p opencaster api::token` | a regenerated token replaces the old one, mode 0600 | to run |
| E11-09 | unit | `cargo test -p opencaster prefs` | the new `physical_level` preference is off by default and switches the capability on | to run |
| E11-10 | unit | `cargo test -p opencaster --test settings_page` | console settings read, written within bounds, hidden names stay hidden until asked and the password and serial never appear, search finds settings | to run |
| E11-11 | unit | `cargo test -p opencaster --test app_settings_page` | preferences are saved at each change, bridge settings are checked, a MIDI binding is created, edited, deleted and restored | to run |
| E11-12 | unit | `cargo test -p opencaster --test demo_folders` and `cargo test -p opencaster paths` | with `--demo` the data, cache, config and state folders are a `demo` subfolder, so the demonstration never touches real shows, backups or settings | to run |
| E11-20 | e2e | `opencaster --demo --page settings --size 1280x800 --screenshot f.png`, then with `--advanced` | two groups, "Console" and "OpenCaster", in the list on the left; advanced adds stored values and nothing moves | to run |
| E11-21 | e2e | same at 900x600 | no sideways scroll, the list of sections scrolls by itself, every control reachable | to run |
| E11-22 | e2e | `--state search=night` and `--state search=obs` | the results list names the setting and its section; Enter or a click opens the section and lights the line for a moment, scrolled into view | to run |
| E11-23 | e2e | `--state section=9` (remote control) | the local socket is always on, WebSocket and OSC are off, the token is hidden | to run |
| E11-24 | e2e | `--state section=10 --state editor` | the editor of a binding opens beside the list with "Learn" | to run |
| E11-25 | e2e | `--state section=13 --state report` | the report appears in a preview before anything is copied; no user name, host name or serial number | to run |
| E11-31 | e2e | run `opencaster --demo` with the real XDG variables, then list `~/.local/share/opencaster` and `~/.config/opencaster` | only a `demo` subfolder was created or changed there | to run |
| E11-26 | e2e | in the demo, turn "Keep running in the background" on, close the window | with a notification area the window hides and the icon opens and quits OpenCaster; without one the window closes and OpenCaster quits | to run |
| E11-27 | e2e | in the demo, turn "Start at login" on then off | `~/.config/autostart/opencaster.desktop` exists then is gone | to run |
| E11-28 | e2e | in the demo, start WebSocket, then "Regenerate" the token and confirm | the old token is refused at once, the new one works, no restart needed | to run |
| E11-29 | e2e | change the listen address to `0.0.0.0` | a warning says that OSC has no password; an invalid address is refused with a message | to run |
| E11-30 | e2e | create a binding with "Learn" after setting a pad to send a note (needs the MIDI port, so hardware E11-52) | the trigger fills in from the pad | to run |
| E11-40 | hardware | drag "Screen brightness" down to the minimum and up | the console screen follows; it never goes fully black | to run |
| E11-41 | hardware | switch "Automatic brightness" on and off | the light sensor takes over then lets go; compare with the official application | to run |
| E11-42 | hardware | choose each "Dim the screen after" value | the console dims after that time | to run |
| E11-43 | hardware | change "Unlit keys" and "Lit keys" | the key lights follow | to run |
| E11-44 | hardware | choose each haptic feedback, meters mode and record key behaviour | the console behaves as the label says; put each back afterwards | to run |
| E11-45 | hardware | change the language of the console, then put it back. **Care**: the console screen changes language | the screen follows | to run |
| E11-46 | hardware | unplug the Ethernet cable, then plug it back | "Ethernet" reads "No cable" then "Connected" | to run |
| E11-47 | hardware | "Show the network name and addresses" | the Wi-Fi network name and the addresses appear; the password never does; hiding them again removes them | to run |
| E11-48 | hardware | pair a phone with the console on the console, then connect and disconnect it | the Bluetooth line follows: paired count and connected device | to run |
| E11-49 | hardware | start a CallMe call and end it | the line shows "Connecting", "In a call", then "Free"; no password in the section | to run |
| E11-50 | hardware | compare "Installed" and "Latest known" with the console's own menu | same installed version; the updater button opens the official page | to run |
| E11-51 | hardware | with the console connected, read "Freeze protection" with and without the kernel setting | the state matches `cat /sys/module/usbhid/parameters/quirks`; with none, the command is shown | to run |
| E11-52 | hardware | set a pad's MIDI trigger on the console, press "Learn", press the pad | the editor takes kind, number and channel from the pad | to run |
| E11-53 | hardware | save the binding "Mute channel 1" and press the pad. **Care**: mutes live sound | channel 1 mutes; unplug and plug the console, it still works | to run |
| E11-54 | hardware | with OBS, load the dock page of `docs/automation.md` with the copied token | the mute button works; a page from another origin is refused until listed | to run |
| E11-55 | hardware | "Physical channel level": read the warning, do not switch it on. **Care**: writing this level once cut the sound | the warning is clear; switching it on asks to confirm | to run |
