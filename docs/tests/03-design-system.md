# 03. Design system and shell

Rendering for the e2e lines: `openstentor --demo --page PAGE --size WxH --screenshot FILE.png`, plus
`--advanced`, `--theme light` or `--theme dark` (light without it), or `--busy` to light the lamps of the demo
console. Set `XDG_CONFIG_HOME`,
`XDG_DATA_HOME` and `XDG_CACHE_HOME` to an empty folder first.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E03-01 | static | `cargo check --workspace --all-targets` | no error, no warning | to run |
| E03-02 | unit | `cargo test -p openstentor prefs cli` | all pass | to run |
| E03-03 | unit | `cargo test -p openstentor --test all ui::` | window follows the console, connection states and the mode switch | to run |
| E03-04 | unit | `cargo test -p openstentor --test all channels_page:: pads_page:: mixes_page:: settings_page:: recordings_page:: restore_page:: transfer_page:: trim_page::` | all pass after the move to the shared components | to run |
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
| E03-40 | unit | `cargo test -p openstentor --test all design_parts::the_gain_dial_is_set_by_keys_and_typed_values_and_stays_in_range` | arrows, a typed number and an out of range number all land between 0 and 76 dB, read as "39 dB" | to run |
| E03-41 | unit | `cargo test -p openstentor --test all design_parts::the_lying_slider_reads_what_it_displays_and_moves_by_its_step` | the slider reads its display text, moves by 2 %, clamps at 0 and 100 % | to run |
| E03-42 | unit | `cargo test -p openstentor --test all design_parts::a_slider_around_zero_keeps_its_sign_and_its_decimals` | "-3.5 dB" then "-3.0 dB" after one step | to run |
| E03-43 | unit | `cargo test -p openstentor --test all design_parts::a_disabled_control_says_so` | a disabled slider reports itself disabled to assistive technology | to run |
| E03-44 | unit | `cargo test -p openstentor --test all design_parts::a_switch_toggles_and_a_choice_keeps_one_segment` | the switch changes state, one segment is chosen at a time | to run |
| E03-45 | unit | `cargo test -p openstentor --test all design_parts::the_channel_bar_marks_the_selected_channel_and_the_muted_one` | selected cell and lit mute key are reported by name | to run |
| E03-46 | unit | `cargo test -p openstentor --test all design_parts::the_handles_of_a_curve_have_a_name_a_value_and_a_state` | each handle has name, value, and its enabled state | to run |
| E03-47 | unit | `cargo test -p openstentor --test all design_parts::the_caps_and_knobs_of_the_gallery_are_reachable_by_name` | the faders are sliders with a name and take a key step | to run |
| E03-50 | e2e | `--page gallery --size 1280x1700`, then `900x1750`, in demo mode | the two screens of parts show every part in rest, hover, pressed, focus, disabled, on and off, compact; no text under 13 px, nothing cut | to run |
| E03-51 | e2e | gallery, compare with the pictures of the design (`channels.png`, `channels-adv.png`) side by side | keys, switches, segmented choice, caps, knobs, glass and channel bar have the same proportions, weights, bevels and colours | to run |
| E03-52 | e2e | gallery at 125 % interface scale | same layout, nothing overlaps | to run |
| E03-53 | e2e | Console, Channels and Pads pages at 1280x800 and 900x600, with `--demo` | the Console page is drawn as before; the channel bar is 64 high, black with `--theme dark` and white with `--theme light`, names whole at 1280, tooltip only at 900 | to run |
| E03-54 | e2e | gain dial: drag it up and down, wheel over it, arrows with the focus, double click, click the number and type 52 | each way sets the gain, Escape gives the old number back, a typed 100 stops at 76 | to run |
| E03-55 | e2e | gain dial with a live level (demo, a channel speaking) | bars light from the first to the level, green inside the zone, orange above, red on a clip; the held peak is a white bar; the interface stays smooth at 20 updates a second | to run |
| E03-56 | e2e | gain dial with no level (console not connected) | no bar is lit | to run |
| E03-57 | e2e | turn animations off in the desktop settings, move a cap and a knob from the console | no transition anywhere | to run |
| E03-58 | hardware | move the gain of a microphone channel on the real console while the dial is open | the dial follows the console in 170 ms; speak: the ring is green when the peaks reach the long bars | to run |
| E03-60 | unit | `cargo test -p openstentor --test all theme::the_theme_follows_the_desktop_and_its_changes` | with System, dark then light then dark on the desktop is followed at once | to run |
| E03-61 | unit | `cargo test -p openstentor --test all theme::a_desktop_that_does_not_answer_gets_the_light_theme` | light before any answer, with no preference, and when the desktop stops answering | to run |
| E03-62 | unit | `cargo test -p openstentor --test all theme::a_choice_made_by_hand_wins_until_the_system_is_chosen_again` | the desktop does not undo Light or Dark; back on System, what it said meanwhile counts and its changes are followed | to run |
| E03-63 | unit | `cargo test -p openstentor --test all theme::the_choice_is_applied_at_once_and_kept` | the choice acts without a restart, is written in the preferences and comes back at the next start | to run |
| E03-64 | unit | `cargo test -p openstentor --test all theme::the_window_is_told_when_the_theme_shown_changes` | the frame of the window is told at each change | to run |
| E03-65 | unit | `cargo test -p openstentor --lib theme::tests` | the demo and the pictures are light unless asked otherwise, an unknown word in the preferences follows the system, the frame matches the theme shown | to run |
| E03-66 | unit | `cargo test -p openstentor --lib cli::tests::the_theme_of_a_session_is_named_on_the_command_line` | `--theme light`, `dark` and `system` are read, another word is refused | to run |
| E03-67 | unit | `cargo test -p openstentor --test all theme::text_reads_on_every_ground_of_both_themes` | 4.5 at least for each pair of lettering and ground | to run |
| E03-68 | unit | `cargo test -p openstentor --test all theme::controls_and_signs_stand_out_in_both_themes` | 3 at least for edges, lamps, focus and signs | to run |
| E03-69 | unit | `cargo test -p openstentor --test all theme::a_key_of_any_colour_shows_its_edge_on_the_light_desk` | yellow, lime and white keys included | to run |
| E03-70 | unit | `cargo test -p openstentor --test all theme::the_dark_theme_keeps_the_values_that_were_approved` | the approved values | to run |
| E03-71 | unit | `cargo test -p openstentor --test all theme::no_colour_is_written_outside_the_theme_and_the_materials` | no colour literal in a page or a component | to run |
| E03-72 | e2e | each page in both themes, Simple and Advanced, at 1280x800 and 900x600 (the pictures of the Integration workflow) | nothing of one theme is left in the other; every text reads; the drawn console is the same in both | to run |
| E03-73 | e2e | Settings, "Appearance and language", System; then change the style of the desktop (GNOME: Settings, Appearance) while the window is open | the window, its frame, its menus and its tooltips change at once, nothing else moves | to run |
| E03-74 | e2e | choose Dark on a light desktop, then Light on a dark one; hide the window to the notification area and bring it back; change the desktop again | the choice holds, the frame of the window too; the right click menus of the console have the theme chosen | to run |
| E03-75 | e2e | start ten times with Dark on a light desktop, then with Light on a dark one, filming the screen | no frame of the other theme is seen | to run |
| E03-76 | e2e | stop `xdg-desktop-portal`, or run under a bare window manager, and start with System | the window opens within a second, light | to run |
| E03-77 | e2e | light theme: Tab through the Console page and the Channels page | the focus ring shows on the desk, on the black body and on glass | to run |
| E03-78 | e2e | light theme: open each menu, list, dialog, tooltip and message (`Undo` after a change), drag a slider, type in a field, select its text | white sheets with their edge, black plates beside the pointer, black selection with white letters | to run |
| E03-79 | e2e | light theme: give a channel the yellow then the lime colour, look at Channels (Simple and Advanced), Mixes and Computer | the key keeps its dark edge, the ring and the curves read, no name or number is written in the colour | to run |
| E03-80 | hardware | light theme, console connected: mute and listen to a channel from the console, record, let a channel clip | lit and unlit keys cannot be confused; the meters are green, orange and red as in the dark | to run |
| E03-81 | unit | `cargo test -p openstentor --test all two_windows::every_window_takes_the_theme_those_to_come_too` | the main window and the others change together, and changing console changes nothing | to run |
| E03-82 | unit | `cargo test -p openstentor --lib pages::settings::undo` | a console setting written from the Settings page is recorded with the value the console held; a slider drag or repeated arrow keys are one step; a write whose value the console did not hold (or a brightness the console goes dark at) is sent and not recorded; a new change forgets the redo; 100 steps are kept; a cleared history gives nothing | to run |
| E03-83 | unit | `cargo test -p openstentor --lib pages::history` | the history type shared by the Channels and Settings pages: grouping, arrangement steps, depth, clearing | to run |
| E03-84 | e2e | `openstentor --demo --page settings`: drag Screen brightness, then press Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y; use the two buttons beside the search field; press Tab to reach them | one drag is one step; the buttons are off with "Nothing to undo" and "Nothing to redo" when there is nothing, and read "Undo: Screen brightness" when there is; the slider and the toast follow; the screen readers announce both buttons by that name | to run |
| E03-85 | e2e | in the demo change the language of the console, the record key and a clock option, undo them one by one and redo them; then change a setting of OpenStentor (theme, language of the application) | each console setting goes back and forward alone; the application settings are never offered by Undo | to run |
| E03-86 | e2e | change a setting, switch to another console or disconnect, come back to Settings | the buttons are off again: no step survives the console | to run |
| E03-87 | hardware | **Care, changes the console screen.** Console connected: note the screen brightness, the lit and unlit keys brightness and the dim timer, change each, undo then redo | the console screen follows every step and the values noted come back exactly; nothing is written below the minimum brightness | to run |
| E03-90 | e2e | Navigation at 900 wide, Simple then Advanced | the mode key always reads "Advanced", lit when on, its tip and checked state follow the mode | to run |
| E03-91 | unit | `cargo test -p openstentor --test all pads_page::the_pads_and_their_banks_fit` | in a window of 900x600 and of 1280x800, Simple and Advanced, the board of the pads ends inside the window, its banks included | to run |
