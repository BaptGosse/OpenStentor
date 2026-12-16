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
