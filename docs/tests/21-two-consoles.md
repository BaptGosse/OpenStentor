# Epic 21: Two consoles at the same time

Covers one session per console, the attribution of disks, sound cards and MIDI ports to a console,
folders per console, the windows and the switcher, the command line, the API, OSC and MIDI with several
consoles, and two simulated consoles. Design: [consoles.md](../architecture/consoles.md). Issue: #21.

No second console was available. Everything about two of them rests on one Pro II read in
`/sys` (firmware 1.7.7, USB `19f7:0094`) and on the simulator. Nothing below has been run yet.

## What is certain and what is assumed

| Fact | Level | Source |
|------|-------|--------|
| The pad storage, the sound card, the MIDI port and the control interface are interfaces of one USB device | confirmed | one Pro II, read in `/sys` |
| No serial port is exposed | confirmed | same console, USB mode `0094` |
| Linux names both halves of a USB 3 port (`port/peer`) | confirmed | same computer |
| The SD card reader (`05e3:0764`) hangs on the port of the console, or on a hub with it | unknown | never seen: check E21-90 |
| Two consoles of the same model have different serial numbers | likely | one serial number seen; equal ones are told apart by their port |
| A Duo exposes its storage like a Pro II | likely | same firmware family, no Duo read |

## Static

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E21-01 | static | `cargo clippy --workspace --all-targets -- -D warnings` | no warning | to run |
| E21-02 | static | `cargo fmt --check` | clean | to run |
| E21-03 | static | `grep -rn "thread_local" app/src/pages` | only `pads/sounds.rs`, whose library of sounds is common to every console | to run |

## Unit

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E21-10 | unit | `cargo test -p openstentor-device place` | a disk belongs to a console by its device, its port or a hub they alone share; never by its label; a disk of unknown place is refused with two consoles; one that was already there is refused when another console was met before, one that appeared after it was asked for is accepted | to run |
| E21-11 | unit | `cargo test -p openstentor-device discovery` | two consoles that give the same serial number get different keys, stable on their port | to run |
| E21-12 | unit | `cargo test -p openstentor-device --test two_consoles` | each session gets its own disk while both look alike; the disk of the other is refused even alone; a disk of unknown place is refused with two consoles and used with one; storage that appears late is waited for; the disk follows a console to another port | to run |
| E21-13 | unit | `cargo test -p openstentor --test all two_consoles::each_console_has_its_own_protection` | the unprotected console is not opened and says so; the other one is connected and stays so | to run |
| E21-28 | unit | `cargo test -p openstentor --test all two_consoles::the_guard_of_one_console` | one guard runs and the other does not: the first console is connected, the second is not opened and is told to start the guard of its own node | to run |
| E21-29 | unit | `cargo test -p openstentor-device sdcard` | a card whose console cannot be told is neither read, unmounted nor said to be free | to run |
| E21-30 | unit | `cargo test -p openstentor-device quirks && cargo test -p openstentor-device safety` | the parameter protects both models, four entries at most, the current modes first; a model that is away keeps its places; the helper script gives the same value; while the guard listens nothing is advised but to shorten a list of more than four entries | to run |
| E21-14 | unit | `cargo test -p openstentor-computer console` | the card followed is the one of the console named; no other is taken when it is absent | to run |
| E21-15 | unit | `cargo test -p openstentor-computer a_source_that_would_take_two_consoles_is_refused` | refused for a channel another console also has, accepted with one console | to run |
| E21-16 | unit | `cargo test -p openstentor --lib consoles` | the home console keeps the folders of the previous version; the others get their own; names are kept; a damaged file is never replaced | to run |
| E21-17 | unit | `cargo test -p openstentor --lib backups` | the undo of a restore is refused for another console than its own | to run |
| E21-18 | unit | `cargo test -p openstentor --lib an_application_two_consoles_remember_goes_to_the_first_one` | the second leaves it alone until the first is gone, and forgets nothing | to run |
| E21-19 | unit | `cargo test -p openstentor --lib cli` | `--demo` can be repeated; `--console` takes a name that is also a command | to run |
| E21-58 | unit | `cargo test -p openstentor --test all two_windows::a_sound_kept_before_its_pad_changes_belongs_to_one_console` | the sound is copied to the folder of the console whose pad changes; the other keeps its pad, and gets neither an undo nor a copy | to run |
| E21-20 | unit | `cargo test -p openstentor --test all two_consoles::each_console_has_its_session_and_its_writes` | a write to one never reaches the other | to run |
| E21-21 | unit | `cargo test -p openstentor --test all two_consoles::a_sound_goes_to_the_console_it_was_sent_to_while_both_look_alike` | the file is on one storage only | to run |
| E21-22 | unit | `cargo test -p openstentor --test all two_consoles::unplugging_one_during_a_copy_to_the_other_changes_nothing_for_it` | the copy ends well | to run |
| E21-23 | unit | `cargo test -p openstentor --test all two_consoles::an_unplugged_console_never_gets_the_disk_of_the_other` | the copy fails and nothing is written | to run |
| E21-24 | unit | `cargo test -p openstentor --test all two_consoles::a_restore_asked_of_one_never_writes_to_the_other` | no write on the other one; its backups and its undo are untouched | to run |
| E21-25 | unit | `cargo test -p openstentor --test all two_consoles::a_console_back_on_another_port_or_in_another_usb_mode_keeps_its_session` | same session, name and undo | to run |
| E21-26 | unit | `cargo test -p openstentor --test all two_consoles::the_first_console_takes_the_vacant_seat_and_the_second_gets_its_own` | two sessions, none vacant | to run |
| E21-27 | unit | `cargo test -p openstentor --test all api::` | a command that cannot be taken back is refused without a name when two consoles are connected; events name their console | to run |
| E21-101 | unit | `cargo test -p openstentor --test all api::a_command_line_that_reads_then_writes_stays_on_the_console_it_read` | the write reaches the console that was read; the one shown meanwhile is untouched | to run |
| E21-102 | unit | `cargo test -p openstentor --test all api::a_shortcut_acts_on_the_console_it_was_pressed_for_even_after_a_switch` | the channel changes on the first console only; the recorder is still refused without a name | to run |

## Windows

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E21-40 | unit | `cargo test -p openstentor --test all two_windows::one_console_looks_as_before` | no list, the usual status | to run |
| E21-41 | unit | `cargo test -p openstentor --test all two_windows::switching_shows_everything_of_the_other_and_comes_back_to_the_same_place` | selection, panels and levels are those of the console shown; the page stays | to run |
| E21-42 | unit | `cargo test -p openstentor --test all two_windows::the_window_acts_on_the_console_it_shows` | a mute reaches that console only | to run |
| E21-43 | unit | `cargo test -p openstentor --test all two_windows::an_answer_that_comes_after_a_switch_finds_its_own_console` | nothing of it is on the other | to run |
| E21-44 | unit | `cargo test -p openstentor --test all two_windows::a_restore_asked_of_one_runs_on_it_while_the_other_is_shown` | it runs on the first; the message names it; its panel is not on the other | to run |
| E21-45 | unit | `cargo test -p openstentor --test all two_windows::an_undo_offered_for_one_is_never_taken_for_the_other` | after a switch the button shows the console, and undoes nothing | to run |
| E21-46 | unit | `cargo test -p openstentor --test all two_windows::a_text_being_typed_stays_in_its_window` | the other console opens in its own window | to run |
| E21-47 | unit | `cargo test -p openstentor --test all two_windows::a_question_that_waits_stays_in_its_window` | same, and the question stays with its console | to run |
| E21-48 | unit | `cargo test -p openstentor --test all two_windows::closing` | the console goes back to the navigation; the window that is left shows any console | to run |
| E21-49 | unit | `cargo test -p openstentor --test all two_windows::what_the_mouse_holds_is_released_before_another_console_comes` | the pad goes up on the console where it went down | to run |
| E21-50 | unit | `cargo test -p openstentor --test all two_windows::the_keyboard_chooses_a_console` | Ctrl+1 and Ctrl+2, on a French keyboard too | to run |
| E21-55 | unit | `cargo test -p openstentor --test all two_windows::leaving_a_name_by_the_keyboard_never_renames_the_show_of_the_other` | no show changes its name | to run |
| E21-56 | unit | `cargo test -p openstentor --test all two_windows::the_history_of_the_channels_belongs_to_one_console` | a change made on one is taken back on it only, also after a switch and after the link of the other was lost | to run |
| E21-57 | unit | `cargo test -p openstentor --test all two_windows::the_question_before_an_undo_stays_with_its_console` | the other console opens in its own window | to run |
| E21-103 | unit | `cargo test -p openstentor --test all two_windows::the_copy_offered_by_a_notification_is_the_one_of_the_console_it_names` | the console named comes in, on its recordings, with its copy open; the other has none | to run |
| E21-104 | unit | `cargo test -p openstentor --test all two_windows::a_restore_and_its_undo_name_the_console_they_go_to` | the title of the restore, the line beside its key and the question before an undo name the console of the window | to run |
| E21-105 | unit | `cargo test -p openstentor --test all two_windows::what_the_settings_connect_still_answers_after_a_switch` | the editor of what a pad runs on this computer answers; levels are still read in decibels | to run |
| E21-51 | unit | `cargo test -p openstentor --test all two_windows::` | all pass | to run |
| E21-52 | e2e | `openstentor --demo pro-ii --demo duo --size 900x600`, narrow window | both consoles readable, nothing cut, the number and the lamp of each | to run |
| E21-53 | e2e | `openstentor --demo --demo`, then rename one "Studio" and open it in its own window | the title, the navigation and the messages say "Studio"; quitting and starting again opens both windows | to run |
| E21-54 | e2e | `openstentor --demo pro-ii --demo duo`, memory of the process with one console shown, then the same with `--demo` alone | less than 40 MB more; no drawing for the window that is not visible | to run |

## Hardware

Two consoles are needed from E21-91 on. Save the show of both and turn the monitors down before.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E21-90 | hardware | One console: the read-only command of [hardware-checks.md](../protocol/hardware-checks.md#several-consoles), while a recording is copied | the place of the card reader beside the one of the console | to run |
| E21-91 | hardware | Plug the second console while the first one is shown | it appears in the navigation; the first one is not interrupted | to run |
| E21-92 | hardware | Same command with both connected, during a copy of a sound to each in turn | each disk is below its own console | to run |
| E21-93 | hardware | **Care.** Send a sound to a pad of B while A is shown, then look at the pads of both | the sound is on B only | to run |
| E21-94 | hardware | **Care.** Unplug A during a copy to B, then plug it back on another port | the copy to B ends well; A comes back with its name | to run |
| E21-95 | hardware | Copy a recording from A while B also has a card | the recording of A is copied, or the copy is refused with the reason; never one of B | to run |
| E21-96 | hardware | Change the USB mode of B on its screen | same session, same name | to run |
| E21-97 | hardware | Play a sound on one console only | the levels move on that one only | to run |
| E21-98 | hardware | A pad of B that sends a MIDI note bound to "mute channel 1" | channel 1 of B is muted, not the one of A | to run |
| E21-106 | hardware | Settings, MIDI bindings: learn a message with A shown, switch to B before pressing, then press a pad of A that sends a MIDI note | the binding answers that pad of A, never the same pad of B | to run |
| E21-100 | hardware | **Care.** A Pro II and a Duo on a computer without the guard: run the command OpenStentor shows, restart, then start OpenStentor | `/sys/module/usbhid/parameters/quirks` holds two entries of each, both consoles connect, and neither advice asks to replace the parameter again | to run |
| E21-99 | hardware | Quit OpenStentor with both connected | neither console freezes; both answer on their screen | to run |
| E21-107 | hardware | On Windows, with two consoles, open the second in a window of its own, mute a channel there, quit and start again | the mute reaches the second console only; the second window opens again at the next start (the two automatic tests of this are skipped on Windows, where showing a second window hangs in the testing backend) | to run |
| E21-108 | unit | `cargo test -p openstentor a_delivery_ends_while_letters_keep_coming` | two consoles that tell more than a slow computer can show do not freeze the windows | to run |
| E21-109 | unit | `cargo test -p openstentor a_state_already_replaced_is_not_shown` | only the newest of several waiting states of a console is shown; messages and levels keep their order | to run |
