# Epic 52: The Broadcast page

Code: `crates/ui/ui/pages/broadcast.slint` and `broadcast/` (the tabs), `app/tests/broadcast_page.rs`. The radio stream,
the sharing on the local network, the software mixes, OBS and the guests left Settings and the Computer page.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E52-01 | static | `python3 -B tools/translations.py check` | 0 missing, 0 to review, 0 wrong in the eight languages | to run |
| E52-02 | unit | `cargo test -p openstentor --test broadcast_page` | the Radio tab holds "Go on air" and the OBS and Guests tabs do not; the tabs are named; the pointers of Settings open the page on the right tab; a search hit on the radio opens the page | to run |
| E52-03 | e2e | `openstentor --demo --page broadcast`, simple then advanced mode | the sidebar lists Broadcast after Computer; five tabs; advanced mode adds the parameters each section already hid in simple mode | to run |
| E52-04 | e2e | Settings, OBS then Streaming, Remote control (end of the page) | each shows one line and "Open Broadcast", which opens the right tab | to run |
| E52-05 | e2e | Settings search for "icecast", "obs address", "mount point", press Enter | the Broadcast page opens on the Radio or OBS tab and the line found is marked for a moment | to run |
| E52-06 | e2e | Computer page | three tabs: Playback, Microphones, Checks; the guests are on Broadcast | to run |
| E52-07 | e2e | Keyboard only: Tab to the sidebar entry Broadcast, Enter; Tab to the tabs | the entry is reachable and announced as selected; the tabs are a list of tabs with their names | to run |
| E52-08 | e2e | Screenshots `--page=broadcast` with `--state broadcast-tab=0..4`, light and dark, 1280x800 and 900x600 | nothing cut or overlapping | to run |
| E52-09 | unit | `cargo test -p openstentor softmix::` | the strip fields (trim, tone, compressor, master, delay) are clamped, kept and read back; the effects behave (high-pass cuts 20 Hz, shelves and peak move their band, compressor lowers a loud sound only, delay holds frames back); copies and mixes made for an output get unique names; chips and the "On air" line read as written | to run |
| E52-10 | unit | `cargo test -p openstentor --test broadcast_page` | the desk has a strip per channel; a fader move, the master, the mute and "in the mix" edit the mix; the chooser selects, duplicates and deletes; the page says "Nothing is on air" with nothing running | to run |
| E52-11 | e2e | Broadcast, Mixes, with the demo console: move a fader, mute, switch a channel out, watch the meters with sound | the mix changes and the meters move; the desk scrolls sideways when the window is narrow; light and dark | to run |
| E52-12 | e2e | Local network, NDI on in Advanced: "Make a mix for this" | a mix named "NDI" appears on the Mixes tab, is chosen for NDI, and the chip "NDI" shows above its desk | to run |
| E52-13 | e2e | Radio, Simple mode: the "Mix" choice and "Make a mix for this"; go on air | the choice is visible without Advanced; the meter beside "Go on air" moves for a mix of this computer; the top of the page reads "On air: Icecast: name (Radio)" | to run |
| E52-14 | e2e | Two outputs at once (Icecast with one mix, NDI with another) in OBS or an NDI monitor and a radio player | each hears its own mix; moving a fader of one mix changes only that one | to run |
| E52-15 | e2e | Advanced: high-pass, tone, compressor, trim on a channel; delay on the mix; listen with headphones | each is audible and smooth, without clicks; the delay is heard against a picture; "Listen here" plays and stops when the desk is left | to run |
| E52-16 | e2e | Advanced: save a preset, change levels, load it; compare two mixes and switch between them | the preset brings the levels back; the switch shows the other mix and keeps this one as the other | to run |
| E52-17 | e2e | Keyboard and screen reader on the desk: Tab through the strips, arrows on a fader, Space on the keys | every control is reached and named with its channel ("Level of Mic 1", "Mute Mic 1") | to run |
| E52-18 | unit | `cargo test -p openstentor --test broadcast_page` | the key of a strip is checked while its channel is in the mix, and pressing it takes the channel out and puts it back; the gain, the three bands, the high-pass filter, the compressor, the limiter, the delay, the comparison and the pan are named in advanced mode only | to run |
| E52-19 | unit | `cargo test -p openstentor softmix::desk` | a channel without a key in the bar shows the first letter of its name | to run |
| E52-20 | e2e | Screenshots `--page=broadcast --state broadcast-tab=2 --state desk-mix`, simple and advanced, light and dark, 1280x800, 900x600 and 1630x930 | one strip per channel at the width of the Mixes page, nothing overlapping; names elided inside their strip; keys in the colours and numbers of the bar; meter beside each fader; the master after a gap with its meter and, in advanced mode, "Limiter" on one line beside its switch; the effects named with their readings in dB; the lines of the whole mix not cut at the bottom | to run |
| E52-21 | e2e | Broadcast, Mixes, with a mix: wheel over the strips, then over the effects | the page scrolls down to the lines of the whole mix; the strips scroll sideways with the arrows next to "Sent to" | to run |
| E52-22 | hardware | Linux, console connected: a software mix sent to the RTSP output, mute one channel of that mix on the desk while listening in VLC | the muted channel disappears from the RTSP stream at once, the other outputs keep it | to run |
