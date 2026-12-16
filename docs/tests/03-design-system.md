# 03. Design system and shell

Rendering for the e2e lines: `openstentor --demo --page PAGE --size WxH --screenshot FILE.png`, plus
`--advanced`, or `--busy` to light the lamps of the demo console. Set `XDG_CONFIG_HOME`,
`XDG_DATA_HOME` and `XDG_CACHE_HOME` to an empty folder first.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E03-01 | static | `cargo check --workspace --all-targets` | no error, no warning | to run |
| E03-02 | unit | `cargo test -p openstentor prefs cli` | all pass | to run |
| E03-03 | unit | `cargo test -p openstentor --test ui` | window follows the console, connection states and the mode switch | to run |
| E03-04 | unit | `cargo test -p openstentor --test channels_page --test pads_page --test mixes_page --test settings_page --test recordings_page --test restore_page --test transfer_page --test trim_page` | all pass after the move to the shared components | to run |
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
| E03-30 | hardware | start without the console, then plug it | "Connect your RØDECaster", then the console opens by itself | to run |
| E03-31 | hardware | unplug the console on the Mixes page, plug it back | a banner says the controls are paused, then it goes away; changes made meanwhile are reported as not applied | to run |
| E03-32 | hardware | start without the kernel parameter (**care**: never force the connection) | the protection page with the command for this system | to run |
| E03-33 | hardware | start while another program holds the console | "Another program is using the console", then it connects once that program is closed | to run |
| E03-40 | unit | `cargo test -p openstentor --test design_parts the_gain_dial_is_set_by_keys_and_typed_values_and_stays_in_range` | arrows, a typed number and an out of range number all land between 0 and 76 dB, read as "39 dB" | to run |
| E03-41 | unit | `cargo test -p openstentor --test design_parts the_lying_slider_reads_what_it_displays_and_moves_by_its_step` | the slider reads its display text, moves by 2 %, clamps at 0 and 100 % | to run |
| E03-42 | unit | `cargo test -p openstentor --test design_parts a_slider_around_zero_keeps_its_sign_and_its_decimals` | "-3.5 dB" then "-3.0 dB" after one step | to run |
| E03-43 | unit | `cargo test -p openstentor --test design_parts a_disabled_control_says_so` | a disabled slider reports itself disabled to assistive technology | to run |
| E03-44 | unit | `cargo test -p openstentor --test design_parts a_switch_toggles_and_a_choice_keeps_one_segment` | the switch changes state, one segment is chosen at a time | to run |
| E03-45 | unit | `cargo test -p openstentor --test design_parts the_channel_bar_marks_the_selected_channel_and_the_muted_one` | selected cell and lit mute key are reported by name | to run |
| E03-46 | unit | `cargo test -p openstentor --test design_parts the_handles_of_a_curve_have_a_name_a_value_and_a_state` | each handle has name, value, and its enabled state | to run |
| E03-47 | unit | `cargo test -p openstentor --test design_parts the_caps_and_knobs_of_the_gallery_are_reachable_by_name` | the faders are sliders with a name and take a key step | to run |
| E03-50 | e2e | `--page gallery --size 1280x1700`, then `900x1750`, in demo mode | the two screens of parts show every part in rest, hover, pressed, focus, disabled, on and off, compact; no text under 13 px, nothing cut | to run |
| E03-51 | e2e | gallery, compare with the pictures of the design (`channels.png`, `channels-adv.png`) side by side | keys, switches, segmented choice, caps, knobs, glass and channel bar have the same proportions, weights, bevels and colours | to run |
| E03-52 | e2e | gallery at 125 % interface scale | same layout, nothing overlaps | to run |
| E03-53 | e2e | Console, Channels and Pads pages at 1280x800 and 900x600, with `--demo` | the Console page is drawn as before; the channel bar is black, 64 high, names whole at 1280, tooltip only at 900 | to run |
| E03-54 | e2e | gain dial: drag it up and down, wheel over it, arrows with the focus, double click, click the number and type 52 | each way sets the gain, Escape gives the old number back, a typed 100 stops at 76 | to run |
| E03-55 | e2e | gain dial with a live level (demo, a channel speaking) | bars light from the first to the level, green inside the zone, orange above, red on a clip; the held peak is a white bar; the interface stays smooth at 20 updates a second | to run |
| E03-56 | e2e | gain dial with no level (console not connected) | no bar is lit | to run |
| E03-57 | e2e | turn animations off in the desktop settings, move a cap and a knob from the console | no transition anywhere | to run |
| E03-58 | hardware | move the gain of a microphone channel on the real console while the dial is open | the dial follows the console in 170 ms; speak: the ring is green when the peaks reach the long bars | to run |
