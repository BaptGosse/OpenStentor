# Epic 53: Compositions

Code: `app/src/compositions/` (model, catalogue, runner), `app/src/api/compositions.rs`, `app/src/pages/compositions.rs`,
`crates/ui/ui/pages/broadcast/compositions.slint`, the binding `composition` of `app/src/api/midi.rs`, the video pads of
`app/src/api/video_pads.rs`, `integrations/companion`. A composition is a named list of steps that one press runs.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E53-01 | unit | `cargo test -p openstentor --lib compositions::tests` | the file round trips; a damaged or newer file is left alone; names are unique whatever the case; numbers are never given twice; steps move and stop at the ends | to run |
| E53-02 | unit | `cargo test -p openstentor --lib compositions::catalogue` | every kind comes back as itself, the examples of the owner make the right steps, numbers stay in their scale, an unfinished step says what is missing, a step written in a file is kept as it is | to run |
| E53-03 | unit | `cargo test -p openstentor --lib compositions::run` | steps run in order with their waits; the first failure stops it; "go on after an error" runs all and counts the failures; a stop ends it before the next step or inside a wait; a question goes on with yes and ends with no or silence | to run |
| E53-04 | unit | `cargo test -p openstentor --lib api::compositions` | `compositions.list`, `composition.run`, `composition.stop`, `composition.answer` parse; a request names one composition by id or name; the list says which one runs; the progress event is on the `compositions` topic | to run |
| E53-05 | unit | `cargo test -p openstentor --lib pages::pad_actions` | a pad binding "Run a composition" is built, read back, written as `composition` and refused when none is chosen | to run |
| E53-06 | unit | `cargo test -p openstentor --lib api::video_pads` | a composition assigned to a video pad replaces its OBS meaning, does not light the tally; every video pad choice is listed once | to run |
| E53-07 | unit | `cargo test -p openstentor --lib shortcuts` | a composition has an id that leads back to it and is listed among the shortcuts | to run |
| E53-08 | unit | `cargo test -p openstentor --lib cli` | `composition list`, `composition run <name>` and `composition stop` make the right commands | to run |
| E53-09 | unit | `cargo test -p openstentor --lib api::remote` | the phone may call the four methods and subscribe to the topic; its page has the Compositions card and shows names as text | to run |
| E53-10 | static | `cd integrations/companion && npm ci && npm run build && npm run lint && npm test` | the action, the dropdown, the presets and the signature pass | to run |
| E53-11 | static | `python3 -B tools/translations.py check` | 0 missing in the eight languages | to run |
| E53-12 | e2e | `openstentor --demo --page obs`, tab Compositions | the tab is listed after Scenes and pads; New composition adds one; steps can be added, moved, removed; the pickers list the OBS scenes, the channels, the mixes and the tiles; simple mode hides Wait, Ask and "Go on after a step that fails"; advanced mode shows them | to run |
| E53-13 | e2e | In the demo, make "Pause" (a wait, then a step) and press Run now | the progress line names each step; Stop ends it; a step without a scene refuses to start and says which | to run |
| E53-14 | e2e | Pads, Computer, a MIDI trigger pad, "Run a composition" | the list holds the compositions; the pad's binding is shown in Settings, MIDI bindings; the composition lists the pad under "Where it runs" | to run |
| E53-15 | e2e | Keyboard only through the tab: Tab to the lists, the pickers and the buttons | every control is reachable and named | to run |
| E53-16 | hardware | **Care**: On a real console with OBS, make "Interview" (OBS scene, unmute channel 2, mix level, start recording), press a pad that runs it | each step happens in order; the recording starts; undo by stopping the recording | to run |
| E53-17 | hardware | A video pad (Scene A) assigned to a composition, with OBS closed | the pad runs the composition and does not talk to OBS | to run |
| E53-18 | hardware | Stream Deck through Companion, key "Be right back" | the composition runs; a second key while it runs is refused with a message in the log | to run |
| E53-19 | hardware | The phone remote, Compositions card, a composition with "Ask before going on" | the question shows on the phone and the computer; Go on continues, Stop here ends it | to run |
