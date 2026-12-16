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
| E12-01 | static | `cargo fmt --check -p opencaster-computer`, `cargo clippy -p opencaster-computer --all-targets` | no warning | to run |
| E12-02 | static | `cargo deny check` (crate adds no dependency beyond serde, serde_json, tempfile for tests) | pass | to run |
| E12-03 | unit | `cargo test -p opencaster-computer tools` | versions parsed, missing tool names its package, old PipeWire refused, system runner times out | to run |
| E12-04 | unit | `cargo test -p opencaster-computer graph` | snapshot, replacement, removal with null info, volume kept on partial update, cookie change is a restart | to run |
| E12-05 | unit | `cargo test -p opencaster-computer console` | product id to mode, UCM line to fader to PCM position table, slugs | to run |
| E12-06 | unit | `cargo test -p opencaster-computer --test scenarios` | dynamic: 6 playback and 11 capture channels with human names; basic: stereo pair only; apps on their channels | to run |
| E12-07 | unit | `cargo test -p opencaster-computer --test scenarios a_stream_appears` | appears, moves to Music, disappears | to run |
| E12-08 | unit | `cargo test -p opencaster-computer --test scenarios pipewire_restart` | Connected, Updated, Restarted; graph rebuilt, old streams gone | to run |
| E12-09 | unit | `cargo test -p opencaster-computer monitor` | stream parsing, reconnection after the command exits, missing program is fatal | to run |
| E12-10 | unit | `cargo test -p opencaster-computer actions` | `pw-metadata` and `wpctl` command lines; pinned stream reported; capture stream refused by a sink | to run |
| E12-11 | unit | `cargo test -p opencaster-computer rules` | matching with `chrome (deleted)`, generic binaries, app id; store round trip; one move per stream, conflict reported once, user move respected | to run |
| E12-12 | unit | `cargo test -p opencaster-computer diagnosis` | ready, basic mode names the console setting, wrong profile, console on USB but unseen, tools missing, sysfs scan ignores serial | to run |
| E12-13 | unit | `cargo test -p opencaster-computer combined` | recipe validation, pads join after the filter, no serial in the text, install, replace, uninstall, foreign file untouched, status | to run |
| E12-14 | unit | `cargo test -p opencaster-computer flow` | no loop in the recorded graph, certain loop in a built one, possible loop through the chat application, hand-made equivalent found | to run |
| E12-15 | unit | `cargo test -p opencaster-computer presets` | classification, four-way split, basic mode skips unavailable channels | to run |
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
