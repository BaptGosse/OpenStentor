# 04. Console page

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E04-01 | unit | `cargo test -p openstentor view` | names, colours, levels and fader positions of the strips | to run |
| E04-02 | unit | `cargo test -p openstentor --test ui --test meters` | strips and meters drive the window | to run |
| E04-10 | e2e | `--busy --size 2100x1600 --screenshot`, next to your own console | same proportions and places for every part | to run |
| E04-11 | e2e | resize the window from 900x600 to ultra-wide | the console keeps its ratio, always whole, names readable | to run |
| E04-12 | e2e | drag V1 on the drawn display, roll the wheel on it, then turn the encoder | level follows, the reading shows next to it, the encoder moves the strip touched last | to run |
| E04-13 | e2e | press a channel key | white frame on it and its panel opens beside the console (see E04-40 and following) | to run |
| E04-14 | e2e | right click on a strip, a pad, the record key and a virtual strip | a menu for that object; each line does what it says | to run |
| E04-15 | e2e | point at fader 5 of the demo console | heard level and fader position, "set apart by software"; the menu explains it | to run |
| E04-16 | e2e | record, then press again | lamp red while recording, orange and steady when paused, state on the drawn display | to run |
| E04-17 | e2e | play a pad | bright key with its progress on the body (the display has no pads any more) | to run |
| E04-18 | e2e | advanced mode | meter and percentage on each strip, full strip of the selected channel on the right | to run |
| E04-30 | hardware | move each physical fader | the drawn cap follows without delay | to run |
| E04-31 | hardware | mute and listen from the drawing, then from the console (**care**: cuts the sound of a channel; press again to undo) | lamps agree on both sides | to run |
| E04-32 | hardware | short then long press on the drawn record key (**care**: writes a recording) | records and pauses, then stops, like the real key | to run |
| E04-33 | hardware | compare the meters of the drawing with the display of the console | same channels move together | to run |
| E04-40 | unit | Press the key Channel 1, then Channel 4: `cargo test -p openstentor --test console_page e04_40_a_channel_key_opens_its_panel` | The panel Details of channel 1 opens beside the console, then moves to channel 4; the key reads as checked | to run |
| E04-41 | unit | Press Channel 2 twice: `cargo test -p openstentor --test console_page e04_41_a_second_press_closes_the_panel` | The panel opens, then closes | to run |
| E04-42 | unit | Press Channel 1 then Channel 5: `cargo test -p openstentor --test console_page e04_42_the_panel_follows_the_key_pressed` | The panel shows channel 5 only; the Channels page selection is channel 5 | to run |
| E04-43 | unit | Press Close channel 3 in the panel: `cargo test -p openstentor --test console_page e04_43_the_close_key_closes_the_panel` | The panel closes | to run |
| E04-44 | unit | Open a panel, press Escape: `cargo test -p openstentor --test console_page e04_44_escape_closes_the_panel` | The panel closes | to run |
| E04-45 | unit | Advanced mode, press Channel 3 twice: `cargo test -p openstentor --test console_page e04_45_in_advanced_mode_the_strip_is_permanent_and_follows_the_key` | The strip is there without a press, has no close key, follows the key and stays open | to run |
| E04-46 | unit | Choose another Input source in the panel: `cargo test -p openstentor --test console_page e04_46_the_panel_changes_the_source` | channelInputSource of the channel changes on the console | to run |
| E04-47 | unit | Set Microphone gain to 30 in the panel: `cargo test -p openstentor --test console_page e04_47_the_panel_sets_the_microphone_gain` | The gain reads 30 dB and is written to the console | to run |
| E04-48 | unit | Toggle Phantom power in the panel: off, then on, then confirm: `cargo test -p openstentor --test console_page e04_48_phantom_power_asks_once_and_then_turns_on` | Off is immediate; on asks Turn on phantom power? and only changes after the confirming key | to run |
| E04-49 | unit | Toggle Phantom power on, then Cancel: `cargo test -p openstentor --test console_page e04_49_refusing_the_phantom_question_changes_nothing` | Nothing changes, the question closes | to run |
| E04-50 | unit | Toggle Voice processing twice in the panel: `cargo test -p openstentor --test console_page e04_50_the_panel_turns_voice_processing_off_and_on` | channelBypassProcessing goes true then false | to run |
| E04-51 | unit | Tap V1 on the drawn screen, raise Level of channel V1: `cargo test -p openstentor --test console_page e04_51_the_panel_moves_a_virtual_level` | The panel opens on V1 and its level rises | to run |
| E04-52 | unit | Press Listen to channel 2 twice in the panel: `cargo test -p openstentor --test console_page e04_52_the_panel_listens_to_a_channel` | The listen lamp of channel 2 lights, then goes out | to run |
| E04-53 | unit | Press Mute channel 1 twice in the panel: `cargo test -p openstentor --test console_page e04_53_the_panel_mutes_a_channel` | The channel is muted, then heard again | to run |
| E04-54 | unit | Press Open channel 4 in the panel: `cargo test -p openstentor --test console_page e04_54_all_settings_opens_the_channels_page_on_that_channel` | The Channels page opens on channel 4 | to run |
| E04-55 | unit | Open the panel of a physical channel, look for its level: `cargo test -p openstentor --test console_page e04_55_a_physical_channel_panel_says_its_fader_is_moved_by_hand` | The sentence says a physical fader is moved by hand; no slider offers its level | to run |
| E04-56 | unit | Press, then drag, the cap of a physical fader: `cargo test -p openstentor --test console_page e04_56_a_press_on_a_physical_fader_explains_why_it_does_not_move` | A small hint explains it is moved by hand; the level does not change | to run |
| E04-57 | unit | PhysicalLevel on, drag the cap of fader 1: `cargo test -p openstentor --test console_page e04_57_with_physical_level_a_drag_detaches_the_channel_and_shows_the_way_back` | The level follows, the channel shows as set apart, its panel opens with the way back; the physical fader did not move | to run |
| E04-58 | unit | Press Give channel 1 back to its fader: `cargo test -p openstentor --test console_page e04_58_give_back_to_the_fader_puts_the_level_on_the_fader` | The channel is no longer set apart and its level is the fader position | to run |
| E04-59 | unit | Press Listen 3 twice: `cargo test -p openstentor --test console_page e04_59_the_listen_key_listens` | The channel is listened to, then not | to run |
| E04-60 | unit | Press Mute 4 twice: `cargo test -p openstentor --test console_page e04_60_the_mute_key_mutes` | The channel is muted, then heard again | to run |
| E04-61 | unit | Press Mute V2 twice on the drawn screen: `cargo test -p openstentor --test console_page e04_61_a_virtual_strip_of_the_screen_has_its_own_mute` | V2 is muted, then heard again | to run |
| E04-62 | unit | Activate Pad 1 by keyboard or assistive technology: `cargo test -p openstentor --test console_page e04_62_a_pad_plays_when_pressed_by_keyboard_or_assistive_technology` | The pad plays and reads as checked | to run |
| E04-63 | unit | Press and hold a hold pad with the mouse, then release: `cargo test -p openstentor --test console_page e04_63_a_hold_pad_holds_while_the_mouse_button_is_down` | The console sees the press, the pad plays; on release the console sees the release and it stops | to run |
| E04-64 | unit | Click a toggle pad twice: `cargo test -p openstentor --test console_page e04_64_a_short_click_plays_a_toggle_pad` | It plays, then stops | to run |
| E04-65 | unit | Hold the mouse on a pad for over half a second: `cargo test -p openstentor --test console_page e04_65_a_long_press_edits_the_pad` | The Pads page opens on that slot; the pad does not play | to run |
| E04-66 | unit | Press an empty pad: `cargo test -p openstentor --test console_page e04_66_an_empty_pad_opens_the_creation_of_a_pad` | The Pads page opens on that slot, ready to create a pad | to run |
| E04-67 | unit | Press Next bank: `cargo test -p openstentor --test console_page e04_67_the_next_bank_key_shows_the_next_bank` | Bank 2 is shown with its pads | to run |
| E04-68 | unit | Press Next bank then Previous bank: `cargo test -p openstentor --test console_page e04_68_the_previous_bank_key_shows_the_previous_bank` | Back on bank 1 | to run |
| E04-69 | unit | Roll the wheel over the pad area: `cargo test -p openstentor --test console_page e04_69_the_wheel_on_the_pad_area_changes_bank` | The bank changes, once per movement | to run |
| E04-70 | unit | Swipe sideways in the gap between pads: `cargo test -p openstentor --test console_page e04_70_a_sideways_swipe_on_the_pad_area_changes_bank` | Left shows the next bank, right the previous one | to run |
| E04-71 | unit | Activate Record twice: `cargo test -p openstentor --test console_page e04_71_the_record_key_records_and_pauses` | Recording starts, then pauses; the key says so | to run |
| E04-72 | unit | Press and release the record key with the mouse: `cargo test -p openstentor --test console_page e04_72_the_record_key_follows_the_mouse_button` | Recording starts | to run |
| E04-73 | unit | Activate Headphones 2: `cargo test -p openstentor --test console_page e04_73_a_headphone_knob_opens_the_settings_of_that_output` | The Mixes page opens, output 2 selected | to run |
| E04-74 | unit | Turn the Encoder (increment): `cargo test -p openstentor --test console_page e04_74_the_encoder_turns_the_selected_virtual_channel` | Level of V1 rises | to run |
| E04-75 | unit | Activate Encoder twice: `cargo test -p openstentor --test console_page e04_75_pressing_the_encoder_opens_the_channel_it_turns` | The panel of the channel it turns opens, then closes | to run |
| E04-76 | unit | Tap V3, turn the Encoder: `cargo test -p openstentor --test console_page e04_76_the_encoder_follows_the_selected_virtual_channel` | V3 rises, not V1 | to run |
| E04-77 | unit | Activate Screen record: `cargo test -p openstentor --test console_page e04_77_record_on_the_screen_records` | Recording starts | to run |
| E04-78 | unit | Activate Screen recording time: `cargo test -p openstentor --test console_page e04_78_the_time_on_the_screen_opens_the_recordings` | The Recordings page opens | to run |
| E04-79 | unit | Activate Screen storage: `cargo test -p openstentor --test console_page e04_79_the_storage_on_the_screen_opens_the_recordings` | The Recordings page opens | to run |
| E04-80 | unit | Activate Screen speaker: `cargo test -p openstentor --test console_page e04_80_the_speaker_on_the_screen_mutes_the_monitors` | The speakers are muted at once | to run |
| E04-81 | unit | Activate Screen speaker when muted: `cargo test -p openstentor --test console_page e04_81_unmuting_the_speakers_asks_first` | Unmute the speakers? is asked; Cancel keeps them muted, the confirming key unmutes | to run |
| E04-82 | unit | Activate Screen main level: `cargo test -p openstentor --test console_page e04_82_the_main_meters_open_the_mixes` | The Mixes page opens on the main mix | to run |
| E04-83 | unit | Activate Screen settings: `cargo test -p openstentor --test console_page e04_83_the_wheel_on_the_screen_opens_the_settings` | The Settings page opens | to run |
| E04-84 | unit | Activate Screen channel 3 twice: `cargo test -p openstentor --test console_page e04_84_the_name_of_a_physical_strip_on_the_screen_opens_the_channel` | The panel of channel 3 opens, then closes | to run |
| E04-85 | unit | Drag Screen fader 3 on the screen: `cargo test -p openstentor --test console_page e04_85_dragging_a_physical_strip_on_the_screen_explains_why_it_stays` | A hint says the fader is moved by hand; the level does not change | to run |
| E04-86 | unit | Tap Screen fader 2: `cargo test -p openstentor --test console_page e04_86_a_tap_on_a_physical_strip_on_the_screen_opens_it_without_a_hint` | The panel of channel 2 opens with no hint | to run |
| E04-87 | unit | Set Fader V1 to 25: `cargo test -p openstentor --test console_page e04_87_a_virtual_strip_of_the_screen_sets_its_level_by_value` | V1 moves to 25 % | to run |
| E04-88 | unit | Drag V2 upward on the screen: `cargo test -p openstentor --test console_page e04_88_dragging_a_virtual_strip_of_the_screen_moves_its_level` | V2 rises and the panel does not open | to run |
| E04-89 | unit | PhysicalLevel on, drag Screen fader 3: `cargo test -p openstentor --test console_page e04_89_with_physical_level_a_physical_strip_of_the_screen_can_be_dragged` | The level follows, the channel shows as set apart, its panel opens | to run |
| E04-94 | unit | Open channel 5 from its panel, then press Console: `cargo test -p openstentor --test console_page e04_94_the_channel_opened_on_the_console_is_the_one_of_the_channels_page` | Channels page on channel 5; back on the console the channel and its panel are kept | to run |
| E04-95 | unit | Pick channel 3 on the Channels page, go to Console: `cargo test -p openstentor --test console_page e04_95_a_channel_chosen_on_another_page_is_the_one_of_the_console` | The console shows channel 3 selected | to run |
| E04-96 | unit | Hold pad 5 on the console, go to Console and Pads: `cargo test -p openstentor --test console_page e04_96_the_pad_opened_on_the_console_is_the_one_of_the_pads_page_and_stays` | The Pads page is on slot 5, and stays there | to run |
| E04-97 | unit | Activate Headphones 3, go to Console and Mixes: `cargo test -p openstentor --test console_page e04_97_the_output_opened_on_the_console_is_kept_for_the_mixes_page` | Output 3 stays selected | to run |
| E04-98 | unit | Open the speaker output: `cargo test -p openstentor --test console_page e04_98_the_speaker_menu_entry_selects_the_monitor_output` | The Mixes page opens with the monitor output selected | to run |
| E04-100 | unit | Press Console in the navigation: `cargo test -p openstentor --test console_page e04_100_navigation_console` | The Console page opens and its entry reads as selected | to run |
| E04-101 | unit | Press Channels in the navigation: `cargo test -p openstentor --test console_page e04_101_navigation_channels` | The Channels page opens and its entry reads as selected | to run |
| E04-102 | unit | Press Pads in the navigation: `cargo test -p openstentor --test console_page e04_102_navigation_pads` | The Pads page opens and its entry reads as selected | to run |
| E04-103 | unit | Press Mixes in the navigation: `cargo test -p openstentor --test console_page e04_103_navigation_mixes` | The Mixes page opens and its entry reads as selected | to run |
| E04-104 | unit | Press Recordings in the navigation: `cargo test -p openstentor --test console_page e04_104_navigation_recordings` | The Recordings page opens and its entry reads as selected | to run |
| E04-105 | unit | Press Shows in the navigation: `cargo test -p openstentor --test console_page e04_105_navigation_shows` | The Shows page opens and its entry reads as selected | to run |
| E04-106 | unit | Press Settings in the navigation: `cargo test -p openstentor --test console_page e04_106_navigation_settings` | The Settings page opens and its entry reads as selected | to run |
| E04-107 | unit | Press About in the navigation: `cargo test -p openstentor --test console_page e04_107_navigation_about` | The About page opens and its entry reads as selected | to run |
| E04-108 | unit | Press Advanced interface: `cargo test -p openstentor --test console_page e04_108_the_switch_turns_advanced_mode_on` | Advanced mode is on and the strip of the channel appears | to run |
| E04-109 | unit | Press Simple interface: `cargo test -p openstentor --test console_page e04_109_the_switch_turns_simple_mode_back_on` | Simple mode is on and the strip is gone | to run |
| E04-110 | unit | Window 900x600, press the mode key twice: `cargo test -p openstentor --test console_page e04_110_the_compact_navigation_has_its_own_mode_key` | Advanced, then simple | to run |
| E04-111 | unit | Press the state of the console, at the bottom of the navigation: `cargo test -p openstentor --test console_page e04_111_the_state_of_the_console_leads_to_the_console_page` | The Console page opens | to run |
| E04-112 | unit | Press Hide this message: `cargo test -p openstentor --test console_page e04_112_the_demo_message_can_be_hidden` | The demo message goes and stays hidden | to run |
| E04-113 | unit | Lose the console on another page, press What to do: `cargo test -p openstentor --test console_page e04_113_the_banner_of_a_lost_console_leads_to_what_to_do` | The Console page opens with the explanation | to run |
| E04-114 | unit | Press a channel tab of the meter bridge: `cargo test -p openstentor --test console_page e04_114_a_tab_of_the_meter_bridge_opens_that_channel` | The Channels page opens on that channel and the selection is shared | to run |
| E04-115 | unit | Press Mute channel 3 in the meter bridge twice: `cargo test -p openstentor --test console_page e04_115_the_meter_bridge_mutes_a_channel` | Muted, then heard again | to run |
| E04-116 | unit | Press Record now in the meter bridge: `cargo test -p openstentor --test console_page e04_116_the_meter_bridge_records` | Recording starts; the key becomes Pause the recording | to run |
| E04-117 | unit | Press the time of the meter bridge: `cargo test -p openstentor --test console_page e04_117_the_time_of_the_meter_bridge_opens_the_recordings` | The Recordings page opens | to run |
| E04-118 | unit | Show a message with an action, press its key: `cargo test -p openstentor --test console_page e04_118_the_button_of_a_message_does_what_it_says` | The action is performed and the message goes | to run |
| E04-119 | unit | Show a message, press Dismiss; show another and wait: `cargo test -p openstentor --test console_page e04_119_a_message_can_be_dismissed_and_goes_by_itself` | It goes at once, the other goes by itself | to run |
| E04-120 | unit | Press F1 twice: `cargo test -p openstentor --test console_page e04_120_f1_mutes_the_first_channel` | Channel 1 is muted, then heard again | to run |
| E04-121 | unit | Press F7: `cargo test -p openstentor --test console_page e04_121_f7_mutes_the_first_virtual_channel` | V1 is muted | to run |
| E04-122 | unit | Press F12: `cargo test -p openstentor --test console_page e04_122_f12_records_and_pauses` | Recording starts | to run |
| E04-124 | unit | Console without answer, press Copy diagnostics: `cargo test -p openstentor --test console_page e04_124_the_connection_page_copies_the_diagnostics` | The diagnostics are asked for and copied | to run |
| E04-125 | unit | `cargo test -p openstentor-device controls::tests::a_hold_sends_one_edge_at_a_time` | a hold sends its press and its release as two separate writes; a release never changes bank | to run |
| E04-126 | unit | `cargo test -p openstentor-device controls::tests::a_drag_goes_on_through_the_cells_it_already_unlinked` | the writes that follow the first move of a physical drag need no permit | to run |
| E04-127 | unit | `cargo test -p openstentor-device --test simulator a_hold_pad_stops_on_release` | the simulated console stops a hold pad when its key is released | to run |
| E04-130 | e2e | right click on a channel strip, then each line of the menu | Mute, Listen, Give back to the fader, Why the coloured gap, Change source, Change colour, Set up channel each do what they say; the last three open the Channels page on that channel | to run |
| E04-131 | e2e | right click on a virtual strip of the screen | Mute and Set up channel work | to run |
| E04-132 | e2e | right click on a pad | Play or Stop, Rename, Colour, Edit pad, Clear each act; the three editing ones open the Pads page on that slot | to run |
| E04-133 | e2e | right click on the record key | Start, Pause, Resume, Stop, Drop a marker, Show recordings each act | to run |
| E04-134 | e2e | right click on the speaker of the screen | Mute or Unmute (asks first) and Speaker settings (Mixes, monitor output) | to run |
| E04-135 | e2e | `--demo --busy --size 900x600`, simple then advanced, panel open | the console stays whole and readable with the panel beside it | to run |
| E04-136 | e2e | resize from 900x600 to ultra-wide with the panel open | no sideways scroll, the console keeps its ratio, the panel scrolls inside | to run |
| E04-140 | hardware | press each coloured channel key of the drawn console, then press it again | the panel opens, then closes; nothing is written to the console | to run |
| E04-141 | hardware | drag a pad of the drawn console in hold mode (**care**: plays on air if the channel is up) | plays while the button is down, stops on release, like the real pad | to run |
| E04-142 | hardware | `OPENSTENTOR_CAPABILITIES=physical-level`, drag the cap of a physical fader of the drawing, then Give back to the fader (**care**: can cut the sound of a channel; check E01-HW-01 first) | the level follows, the physical fader stays, then the level returns to the fader | to run |
| E04-143 | hardware | press the speaker of the drawn screen to unmute, confirm (**care**: opens the speakers; mute again) | the speakers unmute only after the question | to run |
| E04-144 | e2e | `--demo --size 1280x800 --screenshot`, then the same with Simple and Advanced | no name, no logo and no firmware on the body; the display shows the time, the Voice and the nine channels with their number, level, fader, mute and listening readable without zooming | to run |
| E04-145 | e2e | start a recording, pause it, resume it, stop it | the ground behind the time is red while recording, orange with black text when paused, black at rest; the words Recording, Paused, Ready; "No storage" when the console has no destination | to run |
| E04-146 | e2e | play music or speak into the main mix, then stop | the Voice moves outwards from the middle with the real level, shows a flat line in silence, and stops redrawing a second after the sound ends; with reduced motion every bar follows the present level | to run |
| E04-147 | e2e | `--demo duo --size 1280x800 --screenshot`, then `--size 900x600`, with and without the right panel | the body in the proportions of the real Duo (almost square, 1434 by 1498 units): four strips, six pads in two columns with their bracket and bank keys, two headphone knobs with 1 and 2 under them, the encoder with its line to the display; no record key, no lamp, no name, no logo; the zones of the maker's marks stay empty; the whole console is visible at both sizes | to run |
| E04-148 | e2e | open the panel on a channel with a preamp, on a virtual channel, on a channel without preamp, at 1280x800 and at 900x600 | gain knob with its minus and plus keys, Listen and Mute, Level heard, Source, 48 V and Voice; virtual: Mute alone and a lying fader; under 700 high the content scrolls and All settings stays | to run |
| E04-149 | e2e | record with the demo console while moving the window or turning the encoder, watch the frame rate | the body is not drawn again for each meter update (CPU of the drawing stays low next to a run with no meters) | to run |
| E04-150 | unit | A Duo: `cargo test -p openstentor --test console_page e04_150_a_duo_is_drawn_with_four_channels_and_six_pads` | Channel 4, Pad 6 and Headphones 2 exist; Channel 5 and Pad 7 do not | to run |
| E04-151 | unit | A Duo: `cargo test -p openstentor --test console_page e04_151_the_display_of_a_duo_has_nine_channels` | The display has Screen channel 4, Fader V1 and Fader V5 | to run |
| E04-152 | unit | A Duo, tap Fader V5, raise its level in the panel: `cargo test -p openstentor --test console_page e04_152_a_virtual_level_of_a_duo_is_moved_from_its_panel` | The panel of V5 opens and its level rises | to run |
| E04-153 | unit | A Duo has no record key: `cargo test -p openstentor --test console_page e04_153_a_duo_has_no_record_key_and_records_from_its_screen` | Nothing is named Record; Screen record starts, then pauses the recording | to run |
| E04-154 | unit | F12 on a Duo: `cargo test -p openstentor --test console_page e04_154_f12_records_on_a_duo` | Recording starts | to run |
| E04-155 | unit | Mouse down and up on Screen record of a Duo at 900x600: `cargo test -p openstentor --test console_page e04_155_the_screen_record_zone_of_a_duo_answers_the_mouse` | Recording starts | to run |
| E04-156 | e2e | on `--demo duo`, point at the recorder zone of the display, right click it | a frame like a key with the word Record, a tip saying the Duo has no record key and that F12 does the same; the menu has Start, Pause or Resume, Stop, Drop a marker, Show recordings, each acting | to run |
| E04-157 | hardware | on a real Duo, compare the drawing with the console from above (strips, pads, knobs, encoder, display frame) | same layout; tell what differs | to run |
| E04-158 | e2e | `OPENSTENTOR_CAPABILITIES=physical-level openstentor --demo --page console --mode advanced`, drag the cap of channel 1 to the long mark (0 dB), then to the bottom, light and dark, at 900x600 | on 0 dB the long mark left of the fader is thicker and brighter and the reading says 0.0 dB; at the bottom the lowest mark is long, thick and red, with the reading -inf; nothing is cut and no text is under 13 px | to run |
| E04-159 | hardware | move a physical fader of the console by hand to its lowest end, one step up, then to the printed long mark | the red mark shows at the very bottom only; the long mark thickens when the level text reads 0.0 dB, the cap standing a pixel or two under the printed mark | to run |
