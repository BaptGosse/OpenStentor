# Epic 12: computer audio integration (engine)

Engine only (`crates/computer`); its page comes in a later wave. Fixtures are in
`crates/computer/tests/fixtures`: `dynamic.json` and `basic.json` come from a recorded `pw-dump` of
a console in dynamic mode (serial, user, host, Bluetooth device and window titles replaced; ports,
clients, modules and MIDI dropped). The applications (Discord, Spotify, Chrome after an update, a
game, a pinned recorder), the hand-made combined source and every update file are synthetic.
`basic.json` is derived from the dynamic sample by removing the multitrack nodes and changing the
product id to 0x0037: its node list in real basic mode is an assumption to check on hardware
(E12-30). Regenerate with `python3 -I crates/computer/tests/fixtures/generate.py <pw-dump.json> <dir>`.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E12-01 | static | `cargo fmt --check -p openstentor-computer`, `cargo clippy -p openstentor-computer --all-targets` | no warning | to run |
| E12-02 | static | `cargo deny check` (crate adds no dependency beyond serde, serde_json, tempfile for tests) | pass | to run |
| E12-03 | unit | `cargo test -p openstentor-computer tools` | versions parsed, missing tool names its package, old PipeWire refused, system runner times out | to run |
| E12-04 | unit | `cargo test -p openstentor-computer graph` | snapshot, replacement, removal with null info, volume kept on partial update, cookie change is a restart | to run |
| E12-05 | unit | `cargo test -p openstentor-computer console` | product id to mode, UCM line to fader to PCM position table, slugs | to run |
| E12-06 | unit | `cargo test -p openstentor-computer --test scenarios` | dynamic: 6 playback and 11 capture channels with human names; basic: stereo pair only; apps on their channels | to run |
| E12-07 | unit | `cargo test -p openstentor-computer --test scenarios a_stream_appears` | appears, moves to Music, disappears | to run |
| E12-08 | unit | `cargo test -p openstentor-computer --test scenarios pipewire_restart` | Connected, Updated, Restarted; graph rebuilt, old streams gone | to run |
| E12-09 | unit | `cargo test -p openstentor-computer monitor` | stream parsing, reconnection after the command exits, missing program is fatal | to run |
| E12-10 | unit | `cargo test -p openstentor-computer actions` | `pw-metadata` and `wpctl` command lines; pinned stream reported; capture stream refused by a sink | to run |
| E12-11 | unit | `cargo test -p openstentor-computer rules` | matching with `chrome (deleted)`, generic binaries, app id; store round trip; one move per stream, conflict reported once, user move respected | to run |
| E12-12 | unit | `cargo test -p openstentor-computer diagnosis` | ready, basic mode names the console setting, wrong profile, console on USB but unseen, tools missing, sysfs scan ignores serial | to run |
| E12-13 | unit | `cargo test -p openstentor-computer combined` | recipe validation, pads join after the filter, no serial in the text, install, replace, uninstall, foreign file untouched, status | to run |
| E12-14 | unit | `cargo test -p openstentor-computer flow` | no loop in the recorded graph, certain loop in a built one, possible loop through the chat application, hand-made equivalent found | to run |
| E12-15 | unit | `cargo test -p openstentor-computer presets` | classification, four-way split, basic mode skips unavailable channels | to run |
| E12-16 | unit | `cargo check --workspace --all-targets` | compiles | to run |
| E12-20 | e2e | Page not built yet (next wave): demo-mode scenarios will be added with it | n/a | to run |
| E12-30 | hardware | Console in basic mode: dump `pw-dump` and compare the console nodes with `basic.json` | same nodes (Speaker, Line14, Line15, Mic) or update the sample and the diagnosis | to run |
| E12-31 | hardware | Console in dynamic mode, read only: list applications and channels through a scratch program | each running application listed on the channel it really plays on | to run |
| E12-32 | hardware | **Care** (moves a live stream, audible): move one test player to Music with `Controller::move_to_channel` | sound follows to the Music fader; `pw-metadata -n default` shows `target.object` | to run |
| E12-33 | hardware | Reset the stream (`Controller::reset_stream`) | it returns to the default sink | to run |
| E12-34 | hardware | Application that pins its device (Discord with an output device chosen): remembered rule to Chat | reported as a conflict once, no move loop, `pw-metadata` not rewritten every second | to run |
| E12-35 | hardware | Play with the PWA browser after a browser update (`chrome (deleted)`) | rule still applies | to run |
| E12-36 | hardware | Restart PipeWire while the monitor runs (`systemctl --user restart pipewire`) | monitor reports Disconnected then Restarted, graph complete again, no hang | to run |
| E12-37 | hardware | **Care** (restarts audio): install "Clean microphones + pads" into a scratch `XDG_CONFIG_HOME`-style directory only, read the dry run text | text matches the file; nothing written elsewhere | to run |
| E12-38 | hardware | **Care** (restarts audio): install into the real `pipewire.conf.d` on a spare account, restart PipeWire | the source appears in `pw-dump`, usable in OBS and Discord; pads are not filtered; no crash | to run |
| E12-39 | hardware | Check the absolute LADSPA plugin path in the generated filter | filter loads; if PipeWire refuses it, use the relative `ladspa/libdeep_filter_ladspa` form and update the generator | to run |
| E12-40 | hardware | Uninstall, restart PipeWire | source gone, file removed, other `60-` files untouched | to run |
| E12-41 | hardware | On a machine with a hand-made combined source, read only: run the equivalent detection | `MicrosPads` recommended instead of a second source | to run |

## Computer page

Tasks the page serves, counted in actions from the Computer page: put a game on its own fader (2: open the card's menu or drag it, pick the channel; 3 with "Always here"); make Discord hear the microphones and pads and not the music (3: Microphones tab, source list, "Always"); find why nothing reaches the console (1: the banner names it, Checks tab gives the fix); keep Spotify on the right channel after each restart (3: menu, "Always here", done once). Demo scenarios: `--demo --page computer [--computer-state NAME]` with NAME one of `normal`, `basic`, `profile`, `absent`, `tools`, followed by `,mics`, `,checks`, `,form` or `,presets` to open a view.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E12-50 | unit | `cargo test -p openstentor-computer demo` and `cargo test -p openstentor computer` | the page logic compiles and its unit tests pass (lanes order, one volume per burst, applications on their channels, pinned application explained, hand-made source recommended, every diagnosis scenario) | to run |
| E12-51 | unit | `cargo test -p openstentor --test computer_page` | demo computer: applications in the columns of their channels, nothing moved without a rule, move, always here and forget, volume and mute at once, basic mode, wrong profile fixed after confirmation, tools missing, preset previewed then applied, combined source checked, refused with an equivalent, written, removed | to run |
| E12-52 | unit | `cargo test -p openstentor pages::computer` | each playback channel is found on the fader that carries it, with the console's colour; faders are named after their source | to run |
| E12-53 | unit | `cargo test -p openstentor computer::icons` | PNG icons decoded, names that climb out of the icon folder refused, a file that is not a PNG ignored | to run |
| E12-54 | e2e | `openstentor --demo --page computer --size 1280x800 --screenshot f.png`, simple then `--advanced`, then 900x600 | seven columns: Other outputs then System, Chat, Game, Music, Virtual A, Virtual B in the console's colours with their fader; cards carry icon or letter, name, activity lamp, volume and mute; nothing cut or scrolling sideways | to run |
| E12-55 | e2e | In the demo page, press the key of an application, choose Game in its menu with the keyboard (arrows, Return) | the card moves to the Game column at once, a toast says so | to run |
| E12-56 | e2e | In the demo page, drag the key of an application to another lane, then to an unavailable one | it moves to the first; the second refuses and the card stays | to run |
| E12-57 | e2e | Open the menu of the pinned recorder | no move choices; the text names the application and the exact setting to change | to run |
| E12-58 | e2e | Menu, "Always here", then restart the demo with the same folders | the lock mark shows and the application is on that channel from the start; "Forget" on the Checks tab removes it | to run |
| E12-59 | e2e | `--computer-state basic`, `--computer-state profile`, `--computer-state absent`, `--computer-state tools` | each shows its banner and its fix on the Checks tab; the profile one has a "Switch profile" button that asks before acting | to run |
| E12-60 | e2e | Microphones tab in the demo: change what Discord listens to, tick "Always" | the choice is applied at once and remembered; the main mix warns about the music on a call | to run |
| E12-61 | e2e | "New combined source" in the demo, choose microphones, noise reduction, pads | the checks update; the hand-made source is reported as equivalent and "Install" stays disabled; "Install anyway" asks; advanced mode shows the file text; after writing, the restart command is offered to copy and is not run | to run |
| E12-62 | e2e | Presets sheet in the demo | each preset shows its preview (application, kind, channel) before "Apply"; nothing moves before | to run |
| E12-66 | unit | `cargo test -p openstentor pages::computer_sources` | the left column runs from combined sources to the other inputs, the faders are keys on one line, a source is found by its line and key | to run |
| E12-67 | e2e | Playback tab in the demo: hold the key of an application over another lane | the key grows, its place stays outlined, the lane under it lightens and its key is ringed, a plate names the lane; over a lane that refuses, the plate gives the reason and there is no ring | to run |
| E12-68 | e2e | Playback tab with three applications on one channel, then seven | the lane grows by 74 px for each one beyond two, empty lanes shrink, and beyond that the page scrolls sideways with the arrow keys | to run |
| E12-69 | e2e | Microphones tab: drag the jack of an application to a source, to a fader key, then press its key and choose from the list with the keyboard | the cable follows in each case and the choice is remembered when "Always" is on; an application that chooses its own input has a grey jack and cannot be dragged | to run |
| E12-70 | e2e | `--demo --page computer --computer-state normal,mics` at 900x600 | cables, jacks and keys stay readable, nothing is cut, the list of faders wraps onto a second line when it must | to run |
| E12-71 | e2e | Checks tab with a warning and an error | each finding is an icon, its title and the fix; the key appears only when it can be fixed | to run |
| E12-63 | hardware | Open the page on the real computer with the console in dynamic mode, change nothing | applications listed on the channels they really play on; no `pw-metadata` or `wpctl` command run; `~/.config/openstentor` not created | to run |
| E12-64 | hardware | **Care** (moves a live stream, audible): move a test player with the menu, then "Always here", restart the player | sound follows to the chosen fader; after the restart it goes there again | to run |
| E12-65 | hardware | **Care** (restarts audio only if the user does it): write a combined source from the page, copy the restart command, run it in a terminal | the page never restarts PipeWire; after the restart the source appears in Discord | to run |
| E12-80 | e2e | start a copy of many recordings that takes more than 20 seconds with the window behind another one | a notification says the copy is finished, its text is the one of the toast; none when the window is in front, none when a recording runs | to run |
| E12-81 | e2e | export tracks of a long computer recording with the window behind another one | the same notification at the end of the export | to run |
| E12-82 | e2e | `openstentor --demo --page computer`, drag the fader of an application lane to 100 %, then to the bottom | the mark facing the long one stands at 100 % and thickens on it; at the bottom the lowest mark is long and red; nothing else moves | to run |
| E12-83 | unit | `cargo test -p openstentor-computer guest` | room names are 20 characters of the 32-letter alphabet and every byte value maps evenly; the guest link and the host link carry only `room`, `director`, `showdirector`, `audioonly` and `novideo`; a room name is percent-encoded | to run |
| E12-84 | unit | `cargo test -p openstentor-computer guest` | a browser is told by the words of its names (Firefox, Google Chrome, Zen, Microsoft Edge) and Discord or Zenity is not; only browsers with an audio stream are offered; one browser is chosen alone, several are asked | to run |
| E12-85 | unit | `cargo test -p openstentor-computer guest` | routing an application creates its Chat and USB 1 chat rules; removing them gives back what they replaced, leaves the rules of other applications alone and keeps a rule the person changed meanwhile | to run |
| E12-86 | unit | `cargo test -p openstentor computer::snapshot guest` | the guest list puts browsers first, tells which are routed, and lists applications that are not browsers | to run |
| E12-87 | unit | `cargo test -p openstentor guests cli::tests::inviting` | two invites are two different rooms of the right shape; the text gives the guest link before the host link; `guest invite` opens the browser unless `--no-open`, and `--json` is read | to run |
| E12-88 | e2e | `openstentor --demo --page computer`, Guests tab, "Invite a guest" | a link appears with Copy and New room; the explanation of VDO.Ninja and of the room name is readable at 900x600 and in the longest language; the host link opens in the default browser | to run |
| E12-89 | e2e | Guests tab in the demo with Google Chrome and Zen playing | both browsers are listed and a sentence asks which one holds the link; "Use for the call" on one moves only that one, "Stop" gives it back | to run |
| E12-90 | e2e | Guests tab, "My own call app" | every application with sound is listed, Discord included; "Use for the call" sends it to Chat and USB 1 chat; the explanation of the mix-minus is shown | to run |
| E12-91 | e2e | `openstentor guest invite --no-open` and `openstentor --json guest invite --no-open` | two links are printed, then a JSON line with `room`, `guest` and `host`; nothing is opened | to run |
| E12-92 | hardware | **Care** (opens a browser and a live call, moves a stream, audible): `openstentor guest invite`, open the guest link on a phone, allow the microphone on both, then "Use for the call" on the host browser | the guest is heard on the console on Chat, hears the console's mix without their own voice, and no other application moved; "Stop" ends the routing; the second room made with "New room" has another name | to run |
| E12-93 | hardware | **Care** (audible): "My own call app" with Discord, then a phone paired to the computer through Bluetooth | the same routing, the same mix-minus; the rule is forgotten with "Stop" | to run |
