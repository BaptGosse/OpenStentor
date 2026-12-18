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
