# Epic 2: a connection that never breaks

Covers discovery, reconnection, stall and sleep detection, transfer mode safety, permission
remedies, diagnostics and the Windows and macOS transports. Issue: #2 (transport for Windows and
macOS: #15).

Nothing below has been run yet.

## Static

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-01 | static | `cargo clippy --workspace --all-targets -- -D warnings` | no warning in `crates/device/src/{discovery,reconnect,remedy,diagnostics,safety,session,transport}*` nor `app/src/connection.rs` | to run |
| E02-02 | static | `cargo deny check` | `inotify`, `inotify-sys`, `hidapi`, `cc`, `pkg-config` accepted (licences, advisories, sources) | to run |
| E02-03 | static | `cargo fmt --check` | clean | to run |
| E02-04 | static | `cargo check -p openstentor-device --target x86_64-pc-windows-msvc` and `--target aarch64-apple-darwin` (needs the targets and their C toolchains) | `transport/hid.rs` compiles; it is the only code that cannot be built on Linux | to run |
| E02-05 | static | `grep -rn "unsafe" crates/device/src app/src` | no `unsafe` in our code | to run |

## Unit

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-10 | unit | `cargo test -p openstentor-device reconnect` | backoff doubles to its cap and resets; probe then stall; answer clears the probe; decode streak stalls and resets; boot clock ahead of the monotonic one is a sleep; relaxed patience | to run |
| E02-11 | unit | `cargo test -p openstentor-device discovery` | descriptor matching (vendor page 0xFF00, reports 1 to 4); known ids give model and mode; unknown id needs the descriptor and is "compatible, untested"; known id with a foreign interface refused; identity never shows the serial; presence differences; remembered console file; polling watcher wakes only on change | to run |
| E02-12 | unit | `cargo test -p openstentor-device transport::hidraw` | fake sysfs tree: only RØDE consoles listed, sorted by port, two consoles distinct, foreign interface ignored, empty tree is not an error, inotify watcher wakes when a `hidraw*` node appears and stops when dropped | to run |
| E02-13 | unit | `cargo test -p openstentor-device transport::tests` | open errors sorted into no access, busy, gone, other; raw codes understood; disconnects recognised | to run |
| E02-14 | unit | `cargo test -p openstentor-device safety` | boot loader detection; exact command for rpm-ostree, grubby, GRUB, systemd-boot (kernelstub, `/etc/kernel/cmdline`, manual), unknown; no command ever writes more than four entries, the entries of other devices are kept and an older parameter is replaced; without a free place the remedy says so; nothing pretends to work before the restart | to run |
| E02-15 | unit | `cargo test -p openstentor-device remedy` | the udev command contains every line of `packaging/linux/70-openstentor.rules`; every remedy has a title and steps | to run |
| E02-16 | unit | `cargo test -p openstentor-device diagnostics` | report content; no serial or key; injected user name, host name and home paths removed; the real report of the test machine holds none of its personal values; only the last 10 errors kept | to run |
| E02-17 | unit | `cargo test -p openstentor` (module `connection`, `backend`) | the crate still passes after the `Update` and `Link` changes | to run |
| E02-18 | unit | `cargo test -p openstentor-device quirks` | the kernel's own reading: four places, `(null)` for a free one, a second parameter written over the first, `0x` required; the connected id first, then the normal modes; a boot line that is too long is reported unless a prepared line corrects it; the helper script works out the same value | to run |
| E02-19 | unit | `cargo test -p openstentor-device --test protect_script` | the helper on an invented system: both lines of GRUB counted together, one parameter of four entries at most, state taken from the running kernel, nothing changed without a free place, a Pro II and a Duo share the places also when one is unplugged, a list that is too long is shortened even without a console or a place for it, a microphone is not a console | to run |

## Integration (simulated consoles)

`crates/device/tests/connection.rs`: `cargo test -p openstentor-device --test connection`.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-88 | unit | `cargo test -p openstentor backend::tests::im11_` | after a message that could not be followed, edits of pads are refused with a sentence that says to reconnect, nothing new is sent and channels still answer; with `state-request` in `OPENSTENTOR_CAPABILITIES`, the whole state is asked again once before the edit and the right pad is changed | to run |
| E02-20 | unit | `unplugging_fails_reads_and_writes_at_once` | read and write fail with a disconnect error | to run |
| E02-21 | unit | `a_restart_comes_back_with_the_state_and_a_new_session_syncs_fully` | after 60 ms down, a new session receives the full state, the old one stays dead | to run |
| E02-22 | unit | `a_frozen_console_is_probed_then_declared_stalled` | probe sent, then `Stalled(NoAnswer)` | to run |
| E02-23 | unit | `a_console_that_answers_the_probe_is_never_declared_stalled`, `a_thaw_before_the_deadline_is_forgiven` | no false stall | to run |
| E02-24 | unit | `a_streak_of_undecodable_messages_is_a_stall`, `good_messages_break_the_streak` | stall at 6 in a row, never when good messages interleave | to run |
| E02-25 | unit | `a_sleeping_computer_ends_the_session` | `Stalled(Slept)` once the boot clock runs ahead | to run |
| E02-26 | unit | `open_errors_say_what_is_wrong` | no access, busy, gone | to run |
| E02-27 | unit | `switching_usb_mode_keeps_the_identity_and_changes_the_mode` | same key and port, other mode, old session dead | to run |
| E02-28 | unit | `presence_changes_wake_the_watcher_at_once`, `a_dropped_watcher_is_not_woken` | wake on plug, unplug, replug, mode switch | to run |
| E02-29 | unit | `protection_and_holders_are_reported_by_the_bus` | protection and holders are those the bus gives | to run |

`app/tests/all/connection.rs`: `cargo test -p openstentor --test all connection::`. Each scenario drives the
real worker through a scripted bus and checks the updates the interface receives.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-30 | unit | `a_console_that_is_there_gets_connected` | Connected with name, mode, support, protection | to run |
| E02-31 | unit | `a_console_plugged_after_start_is_found_at_once` | Searching with the "no console" remedy, then Connected well under the rescan period | to run |
| E02-32 | unit | `unplugging_and_replugging_resyncs_everything` | Searching with reason unplugged, then Connected, and the fader moved while away is shown | to run |
| E02-33 | unit | `a_console_restart_of_a_few_seconds_is_survived` | Searching, then Connected, no action by the user | to run |
| E02-34 | unit | `a_frozen_console_is_reconnected_once_it_answers_again` | Resyncing with reason no-answer, then Connected | to run |
| E02-35 | unit | `a_streak_of_garbage_forces_a_reconnection` | Resyncing with reason decode-errors, then Connected | to run |
| E02-36 | unit | `a_computer_sleep_forces_a_full_resync` | Resyncing with reason slept, then Connected | to run |
| E02-37 | unit | `switching_the_usb_mode_reconnects_with_the_new_mode` | Resyncing with reason mode-changed, Connected in standard mode | to run |
| E02-38 | unit | `a_missing_udev_rule_is_explained_with_the_exact_remedy` | NoAccess with commands naming `/etc/udev/rules.d/` and `udevadm`; connects when access is granted, without restart | to run |
| E02-39 | unit | `a_console_held_by_another_program_is_busy_then_connects_when_released` | Busy with the program name in the first step | to run |
| E02-40 | unit | `missing_freeze_protection_comes_with_the_command_to_run` | ProtectionNeeded, text contains the kernel parameter, nothing offered as working before a restart, console never opened | to run |
| E02-41 | unit | `each_console_has_its_session_and_its_writes` | nothing is asked any more: every console is connected, each by its own session (epic 21) | to run |
| E02-42 | unit | `commands_sent_during_a_gap_are_dropped_with_a_notice_not_applied_late` | five commands dropped and counted in the Connected state, none reaches the console, the save request is refused with an error | to run |
| E02-43 | unit | `i8_a_transfer_mode_openstentor_did_not_start_is_left_alone_until_the_user_agrees` | nothing written, the interface gets a question, transfer mode off after the answer | to run |
| E02-44 | unit | `i8_a_transfer_left_by_a_crash_is_unmounted_before_the_console_takes_its_storage_back` | volume unmounted first, then transfer mode off and marker removed | to run |
| E02-45 | unit | `i8_a_transfer_started_elsewhere_while_connected_is_not_taken_for_ours` | no marker for a transfer mode started by something else; still left alone after unplug and replug | to run |
| E02-46 | unit | `the_diagnostics_report_has_no_personal_data`, `the_report_is_available_without_a_console` | counters, reasons and mode in the text; no serial; no user name or home path | to run |
| E02-47 | unit | `an_unsupported_system_says_so_and_still_stops`, `stopping_while_waiting_for_a_console_is_immediate` | Unsupported; the worker joins in under 3 s | to run |
| E02-48 | unit | `cargo test -p openstentor --test all connection::a_guard_that_is_not_listening`, `cargo test -p openstentor --test all connection::another_program_that_listens` | the console is not opened before the guard listens; the command starts the guard of that node; connects by itself afterwards, protection "guarded" | to run |
| E02-49 | unit | `cargo test -p openstentor --test all connection::the_console_is_not_let_go` | closing OpenStentor while the guard is away waits for it, and not for ever | to run |
| E02-77 | unit | `cargo test -p openstentor-device freeze_guard` | reads until the device is gone; a console counts as guarded only while the guard runs, for that plug and that node; two consoles, two guards; a device that is not a console is never opened | to run |
| E02-78 | unit | `cargo test -p openstentor-device --test guard_program` | refuses any path but `/dev/hidrawN`; the unit gives it one device, read-only, and no capability; the rule has no list of products | to run |

## End to end (demo mode)

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-50 | e2e | `openstentor --demo` left open for 2 minutes (XDG folders in a temporary folder) | status stays "Demo console"; no reconnection; faders keep moving (the watchdog probes the simulated console and is answered) | to run |
| E02-51 | e2e | demo mode after a screenshot cycle, state dir listing | no `transfer-mode` marker, no `last-console` file in demo mode | to run |

## Hardware

Read-only unless flagged **care**.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-60 | hardware | Start OpenStentor with the console on, then unplug the USB cable and plug it back | status goes to searching within one second, back to connected within three seconds of plugging, faders and mutes match the console | to run |
| E02-61 | hardware | While the console is unplugged, move a fader by hand is impossible: instead unplug, change the mix on the console screen, replug | after reconnecting, OpenStentor shows the new values (full resync) | to run |
| E02-62 | hardware | Plug the cable into another USB port, then through a dock or hub | connected each time with no restart; the port shown in the diagnostics changes | to run |
| E02-63 | hardware | Switch the console's USB mode on its screen (multitrack and the other mode), back and forth | OpenStentor reports the mode change, reconnects, shows the new mode; the freeze protection stays satisfied in both modes | to run |
| E02-64 | hardware | **care** Restart the console from its menu (about 8 s) | OpenStentor goes through searching or resyncing and reconnects alone | to run |
| E02-65 | hardware | Suspend the computer for 30 s with the console on, then resume. Move a fader during the sleep if the console stays powered | after resume OpenStentor reports the sleep, reconnects, state correct | to run |
| E02-66 | hardware | `cat /sys/module/usbhid/parameters/quirks` while OpenStentor is connected | four places at most, the one of the current USB id (`lsusb -d 19f7:`) among them with `0x00000400`; free places show `(null)` | to run |
| E02-67 | hardware | **care** Reboot without the kernel parameter (spare boot entry), start OpenStentor | status "protection needed" with the command for this system (grubby on Fedora) and at most four entries; OpenStentor does not open the console; after the command and a restart it connects | to run |
| E02-68 | hardware | **care** Temporarily move `/etc/udev/rules.d/70-openstentor.rules` away if installed, replug | status "no access" with the exact commands; running them makes OpenStentor connect without restarting it. Put the rule back afterwards | to run |
| E02-69 | hardware | After installing the updated rule: `cat /sys/bus/usb/devices/<port>/power/control` | `on` | to run |
| E02-70 | hardware | **care** Start a sound assignment to a pad, kill OpenStentor with `kill -9` while the file is copying, start it again | the console leaves transfer mode (its storage disappears from the file manager); no marker file remains | to run |
| E02-71 | hardware | Two consoles at once | not testable here (one console available): see E21-91 to E21-99 | to run |
| E02-72 | hardware | A "compatible, untested" model | not testable here: covered by E02-11 and E02-12 only | to run |
| E02-73 | hardware | Windows 11, `hidapi`: plug, unplug, restart, sleep, with the console in each USB mode | same results as E02-60 to E02-65; confirm that the system keeps the console drained (no freeze when OpenStentor exits) | to run |
| E02-74 | hardware | macOS, `hidapi`: same as E02-73 | same | to run |
| E02-75 | hardware | A write to a frozen console, if one is ever observed: check that OpenStentor still stops when asked | the window can close; if it blocks, report it, as a blocking `write` on hidraw cannot be interrupted | to run |
| E02-76 | hardware | `openstentor raw watch` for 45 s without touching the console | the console answers the idle question every 4 s, sends no full state, and its controls keep working | to run |

## The freeze guard on a real console

In this order. Nothing here changes a setting of the console. Stop any recording first: the last two can freeze the console, which
then needs a restart.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E02-80 | hardware | Install the package with the console plugged in, then `systemctl list-units 'openstentor-guard@*'` | one unit, active (running), and the console answers as before. If it failed: `journalctl -u 'openstentor-guard@*'` | to run |
| E02-81 | hardware | `cat /run/openstentor-guard/hidrawN/console`, then `readlink /sys/class/hidraw/hidrawN/device`, with the number of the unit | the same name, `0003:19F7:` then the product id and the number of the plug | to run |
| E02-82 | hardware | Unplug the console, plug it in again, then change its USB mode on its screen | each time the old unit is gone and a new one is active within a second | to run |
| E02-83 | hardware | Open and close OpenStentor three times while moving a fader | OpenStentor follows the fader each time; the guard keeps the same process number (`systemctl show -p MainPID`) | to run |
| E02-84 | hardware | Suspend the computer for 30 s, resume, move the faders | the guard has the same process number, the console answers | to run |
| E02-85 | hardware | **care** Start the computer once without the kernel parameter (remove `usbhid.quirks=...` from the line in the boot menu, nothing is saved), then `openstentor info` | "active (the guard is listening to the console)" | to run |
| E02-86 | hardware | **care** Same start: use OpenStentor, close it, then move every fader and mute for a minute; unplug and plug the console in again, and do the same | the console answers all along. If it freezes, restart it: the guard does not protect it, say at which moment | to run |
| E02-87 | hardware | **care**, last, on purpose: same start, OpenStentor used then closed, `sudo systemctl stop` the unit, move a fader until the console freezes, then start the unit again | tells whether a console comes back when a reader returns; if not, restart the console | to run |

The Windows and macOS transport (`crates/device/src/transport/hid.rs`) is about 100 lines and
cannot be built or run on the development machine. Only E02-04, E02-73 and E02-74 cover it.
