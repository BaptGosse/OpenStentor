# Epic 54: GoXLR (alpha)

Code: `crates/goxlr` (the client of GoXLR Utility), `app/src/goxlr/` (the controller),
`crates/ui/ui/pages/goxlr.slint` and `pages/goxlr/` (the page), `console/goxlr.slint` (the drawings).
Reference: `docs/goxlr.md`. Nobody working on OpenStentor owns a GoXLR: every hardware line waits for someone
who does.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E54-01 | static | `python3 -B tools/translations.py check` | 0 missing, 0 to review, 0 wrong in the eight languages | to run |
| E54-02 | static | `cargo run --manifest-path tools/goxlr-check/Cargo.toml` | the statuses, commands and names match the types of GoXLR Utility 1.2.4 | to run |
| E54-03 | unit | `cargo test -p openstentor-goxlr` | all pass | to run |
| E54-04 | unit | `cargo test -p openstentor goxlr::` | the status of the daemon becomes the drawing and the lines of the tabs; every line that can be moved sends a command | to run |
| E54-05 | unit | `cargo test -p openstentor --test all goxlr_page::` | against the fake daemon: the item comes and goes with the daemon, faders, mutes, routing, gain, effects, sampler and profiles act on it and follow it, a refused command and a stopped daemon are told | to run |
| E54-06 | e2e | `openstentor --demo --demo-goxlr full`, open GoXLR in the side panel | the drawing of the GoXLR with its four faders, the alpha tag beside the name, the seven tabs | to run |
| E54-07 | e2e | `openstentor --demo --demo-goxlr mini` | the drawing of the Mini; no Effects and no Sampler tab | to run |
| E54-08 | e2e | `openstentor --demo --demo-goxlr both` | a choice of GoXLR at the top of the page; each shows its own settings | to run |
| E54-09 | e2e | `openstentor --demo-goxlr full` with no RØDE console | the application opens on the GoXLR page; Console, Channels, Pads, Mixes, Recordings and Shows are not in the side panel | to run |
| E54-10 | e2e | In Settings, GoXLR, turn the switch off then on | the item leaves the side panel and comes back | to run |
| E54-11 | hardware | With GoXLR Utility running, move each fader on the GoXLR, then drag each cap on screen | the screen follows the device, and the motorised faders follow the screen | to run |
| E54-12 | hardware | Press and hold each mute key and the cough key, on the device and on screen, with the cough key in both modes | both show the same state; what is cut is what the key says | to run |
| E54-13 | hardware | Change the colours in GoXLR Utility | the drawing takes the same colours | to run |
| E54-14 | hardware | Listen while moving volumes and routing cells | the sound follows. Undo: load the profile again without saving | to run |
| E54-15 | hardware | Change the microphone type, gain, gate, compressor and equaliser while speaking. **Care**: the Condenser type sends 48 V to the microphone, choose it only for a condenser microphone | the voice changes as shown. Undo: load the microphone profile again | to run |
| E54-16 | hardware | On a GoXLR, switch effects and play samples from the screen | the keys of the device light up and the sound follows | to run |
| E54-17 | hardware | Save the profile under a new name, load another one, come back | the profile is in the list of GoXLR Utility and restores what was saved | to run |
| E54-18 | hardware | Plug the GoXLR in with GoXLR Utility stopped, on Linux, then start it | the page says the daemon does not answer and how to start it, then shows the GoXLR within a few seconds | to run |
