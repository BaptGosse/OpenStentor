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
| Keep OpenStentor in the background | 3 | Settings, "Background", the switch |
| Let OBS control the console | 4 | Settings, "Remote control", WebSocket switch, "Copy" the token |
| Send a useful bug report | 4 | Settings, "Diagnostics", "Prepare the report", read it, "Copy" |

## Checks

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E11-01 | static | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | no finding in the files of the epic | to run |
| E11-02 | static | `cargo deny check` | `ksni` and its new dependencies accepted, `Unlicense` is allowed | to run |
| E11-03 | unit | `cargo test -p openstentor-device settings` | calls and CallMe states are read, accounts and the Wi-Fi name never reach `Debug`, versions and codes are typed | to run |
| E11-04 | unit | `cargo test -p openstentor pages::settings_index` | every setting has a unique key and a section; search finds by name, keyword and section | to run |
| E11-05 | unit | `cargo test -p openstentor pages::midi_bindings` | a binding survives the round trip through the editor, bad numbers are refused, a custom action is kept, learning fills the trigger | to run |
| E11-06 | unit | `cargo test -p openstentor pages::app_settings` | origins are cleaned or refused, only non-loopback addresses count as exposed, protection is described | to run |
| E11-07 | unit | `cargo test -p openstentor background` | the autostart entry is created and removed by the switch, programs are quoted as the Desktop Entry specification asks | to run |
| E11-08 | unit | `cargo test -p openstentor api::token` | a regenerated token replaces the old one, mode 0600 | to run |
| E11-09 | unit | `cargo test -p openstentor prefs` | the new `physical_level` preference is off by default and switches the capability on | to run |
| E11-64 | e2e | `openstentor --demo`, drag the fader of channel 1, then Settings, Under test, "Physical channel level" on, drag it again, switch it off, drag it once more | nothing moves, then the level follows, then nothing moves, without a restart; with `--demo --demo=duo` the same on both consoles | to run |
| E11-63 | unit | `cargo test -p openstentor --test app_settings_page what_is_not_proven` | restoring a show, importing a board and deleting unused files are off by default, each switch acts alone and is kept | to run |
| E11-10 | unit | `cargo test -p openstentor --test settings_page` | console settings read, written within bounds, hidden names stay hidden until asked and the password and serial never appear, search finds settings | to run |
| E11-11 | unit | `cargo test -p openstentor --test app_settings_page` | preferences are saved at each change, bridge settings are checked, a MIDI binding is created, edited, deleted and restored | to run |
| E11-12 | unit | `cargo test -p openstentor --test demo_folders` and `cargo test -p openstentor paths` | with `--demo` the data, cache, config and state folders are a `demo` subfolder, so the demonstration never touches real shows, backups or settings | to run |
| E11-20 | e2e | `openstentor --demo --page settings --size 1280x800 --screenshot f.png`, then with `--advanced` | the search is the first object, 64 high, with the keyboard; two groups, "Console" and "OpenStentor", in the list on the left and only the group of the open section lists its sections; the title is 44 bold; "Screen and lights" draws the console display and the listen and mute keys at the light they are set to; advanced adds stored values and nothing moves | to run |
| E11-21 | e2e | same at 900x600, then at 1280x800 with the interface scale at 125 % | the list is hidden behind the name of the section, which opens it and closes again on a choice; no sideways scroll, every control reachable; no text under 13 px; at 1100 wide the display and the two pairs of keys wrap onto two lines | to run |
| E11-22 | e2e | `--state search=night` and `--state search=obs` | the results replace the page, in 28 bold with their section on the right, the first one on a plate; Enter or a click opens the section and lights the line for a moment, scrolled into view; Escape or the cross clears the search | to run |
| E11-23 | e2e | `--state section=10` (remote control) | the local socket is always on, WebSocket and OSC are off, the token is hidden | to run |
| E11-24 | e2e | `--state section=11 --state editor` | the editor of a binding opens beside the list with "Learn" | to run |
| E11-25 | e2e | `--state section=14 --state report` | the report appears in a preview before anything is copied; no user name, host name or serial number | to run |
| E11-31 | e2e | run `openstentor --demo` with the real XDG variables, then list `~/.local/share/openstentor` and `~/.config/openstentor` | only a `demo` subfolder was created or changed there | to run |
| E11-26 | e2e | in the demo, turn "Keep running in the background" on, close the window | with a notification area the window hides and the icon opens and quits OpenStentor; without one the window closes and OpenStentor quits | to run |
| E11-27 | e2e | in the demo, turn "Start at login" on then off | `~/.config/autostart/openstentor.desktop` exists then is gone | to run |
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
| E11-56 | unit | `cargo test -p openstentor --test settings_page the_first_result_of_the_search_opens_its_section` | the search field is reachable by its name, the first result is selected and opens its section with the line to light | to run |
| E11-57 | unit | `cargo test -p openstentor --test settings_page only_the_group_of_the_open_section_lists_its_sections` | with a console section open the application's sections are folded, and the other way round | to run |
| E11-58 | unit | `cargo test -p openstentor --test settings_page on_a_narrow_window_the_name_of_the_section_opens_the_list` | at 900x600 the list is hidden, the name of the section opens it, a choice closes it | to run |
| E11-59 | unit | `cargo test -p openstentor --test settings_page the_about_page_says_the_licence_the_independence_and_where_to_ask` | the About page offers the licence, the project page and the problem report | to run |
| E11-60 | e2e | `openstentor --demo --page settings --size 1280x800`, move "Screen brightness", "Unlit keys" and "Lit keys" | the picture of the display and the pairs of keys follow their fader, between 35 % and full light, and never disappear | to run |
| E11-61 | e2e | `openstentor --demo --page about --size 1280x800 --screenshot f.png`, then at 900x600 | the name, the mark, the fifty bars of the Voice at their own shape and colours, the version, the Mozilla Public License 2.0, the reserved name and logo, independence from RØDE, the Slint attribution, the links to ask for help | to run |
| E11-62 | e2e | `openstentor --demo --page settings` photographed at start-up, before the console has answered | "Waiting for the console" with a key to the settings of the application; the list shows "Not connected" next to "Console" | to run |
| E11-65 | e2e | `--state section=7` (appearance and language) | Theme (System, Light, Dark), Language and Interface mode, in this order, under one title; typing "dark theme" in the search finds it first | to run |
| E11-66 | unit | `cargo test -p openstentor --test app_settings_page what_is_not_proven_on_a_console_is_off_until_it_is_switched_on_one_by_one` and `cargo test -p openstentor prefs::tests::behaviour_under_test_is_off_unless_chosen` | the reverb size and robot voice switch is off by default, comes on alone, is saved, and gives the capability `voice-effects` | to run |
| E11-67 | e2e | `openstentor --demo --page settings`, Under test | five switches; the fifth, "Reverb size and robot voice", is off with its own orange sentence under it; the search finds it with "robot" | to run |
