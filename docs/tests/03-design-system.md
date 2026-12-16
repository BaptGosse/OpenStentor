# 03. Design system and shell

Rendering for the e2e lines: `opencaster --demo --page PAGE --size WxH --screenshot FILE.png`, plus
`--advanced`, or `--busy` to light the lamps of the demo console. Set `XDG_CONFIG_HOME`,
`XDG_DATA_HOME` and `XDG_CACHE_HOME` to an empty folder first.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E03-01 | static | `cargo check --workspace --all-targets` | no error, no warning | to run |
| E03-02 | unit | `cargo test -p opencaster prefs cli` | all pass | to run |
| E03-03 | unit | `cargo test -p opencaster --test ui` | window follows the console, connection states and the mode switch | to run |
| E03-04 | unit | `cargo test -p opencaster --test channels_page --test pads_page --test mixes_page --test settings_page --test recordings_page --test restore_page --test transfer_page --test trim_page` | all pass after the move to the shared components | to run |
| E03-10 | e2e | `--page gallery --size 1200x4300` | every component in every state, nothing cut, texts readable | to run |
| E03-11 | e2e | each page at 900x600, 1280x800 and 3000x1100 | no horizontal scrolling, nothing overlaps, navigation as icons under 1100 px | to run |
| E03-12 | e2e | each page on a screen scaled at 125 %, 150 % and 200 % | same layout, sharp icons and lettering | to run |
| E03-13 | e2e | flip Simple/Advanced, quit, start again | the choice is kept; `preferences.json` keeps its other values | to run |
| E03-14 | e2e | make the configuration folder read-only, flip the switch | a message says that the mode could not be saved | to run |
| E03-15 | e2e | Tab through each page | every control is reached in reading order with a visible ring; Space and Enter press | to run |
| E03-16 | e2e | on a slider: arrows, Shift+arrows, Page Up, Home, End, double click, click on the number then type | value follows each time; Escape gives the old one back | to run |
| E03-17 | e2e | scroll a page with the wheel while crossing sliders | the page scrolls, no value changes | to run |
| E03-18 | e2e | F1 to F9, then F12, from every page | channels mute and unmute, the recorder starts then pauses | to run |
| E03-19 | e2e | F1 while typing the name of a pad | the channel is muted, the text is not lost | to run |
| E03-20 | e2e | turn animations off in the desktop settings, start again | no transition, the record lamp stays steady | to run |
| E03-21 | e2e | Orca on each page | every control says its name, role and value | to run |
| E03-22 | e2e | gallery, connection states | each state says what happened and what to do; "Copy" puts the command in the clipboard | to run |
| E03-30 | hardware | start without the console, then plug it | "Connect your RØDECaster Pro II", then the console opens by itself | to run |
| E03-31 | hardware | unplug the console on the Mixes page, plug it back | a banner says the controls are paused, then it goes away; changes made meanwhile are reported as not applied | to run |
| E03-32 | hardware | start without the kernel parameter (**care**: never force the connection) | the protection page with the command for this system | to run |
| E03-33 | hardware | start while another program holds the console | "Another program is using the console", then it connects once that program is closed | to run |
