# Epic 9: shows and backups

These lines cover the Shows page, the engine behind it, the library, the backups and what protects
the console. Tests named `b1_` to `b5_` and `i1_` to `i11_` each guard against one
finding of the review made before the first use on a real console. Every result is "to run".

## Tasks

What a person comes to the page for, counted in actions from the page itself.

| Task | Actions | How |
|------|---------|-----|
| Save before trying something | 1 | "Save show"; the name is already there, notes, tags, sounds and passwords come after |
| Go back to last week's setup | 3 | the show, "Restore…", "Restore N changes" |
| Undo a restore I regret | 2 | "Undo…" in the message, the result or the top of the library, then confirm |
| Switch between two setups | 3 | the other show, "Restore…", "Restore N changes" |
| Move my setup to a new console | 2 then 3 | "Export…" and "Import a show…" on another computer, then a restore; on the same one, a restore |
| Know what changed | 2 | the show, "Compare with now"; between two shows, "Compare with…" then the other one |

## Unit and integration

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-01 | unit | `cargo test -p openstentor-device snapshot` | v2 round trip (JSON and zip), version 1 read, newer version refused with a clear message, headers read without the state, credentials absent from the bytes | to run |
| E09-02 | unit | `cargo test -p openstentor-device snapshot::archive` | stored and deflated entries round trip, same content gives same bytes, damaged checksum refused, unsafe and duplicate names refused, too many entries refused before the list is read, the total counts what comes out, truncated archives never panic | to run |
| E09-03 | unit | `cargo test -p openstentor-device snapshot::manifest` | manifest round trip with extra keys; version 1 `show` key understood | to run |
| E09-04 | unit | `cargo test -p openstentor-device restore::classify` | credentials, requests, live state, `mixLevelWithAnchor`, `inputType` are denied; `outputMultiMode` only reported; unknown properties unclassified; dangers by direction, unmuting included; a microphone type judged on the gain it brings, and on phantom power on a Duo | to run |
| E09-05 | unit | `cargo test -p openstentor-device restore::tests` | plan wording ("Channel 3: compressor turned off"), stages in order, unclassified reported not written, dangerous changes held back and allowed on request, microphone type before gain (and gain again after it), wireless type never written, matching by identity (inputs reordered), different layout restores the common part, selection by channel, by bank and by exactly what is listed under one name, groups, pads add/remove/report, preset last in its channel, custom levels held with the mode of their output, pads that own a file never removed, values out of range never planned, a source never on two channels even during a swap | to run |
| E09-06 | unit | `cargo test -p openstentor-device restore::console` | `SHOWS`, `CURRENTSHOW`, `SHOWCONTROL` read; busy states seen; no write offered | to run |
| E09-77 | unit | `cargo test -p openstentor-device bl2_` | the fixed level of the speakers is written only with the consent for opened speakers, the stages after it run, the undo works; the guard of the session holds back nothing else a restore writes; a refusal is never called a lost connection | to run |
| E09-78 | unit | `cargo test -p openstentor --test all connection::bl2_` | a write the guard refuses does not end the connection | to run |
| E09-79 | unit | `cargo test -p openstentor --test all restore_page::a_restore_stays_a_preview` | while "Restore shows" is off in Settings, Under test, the preview is complete, the key is disabled, the page says why, and nothing can be sent | to run |
| E09-84 | unit | `cargo test -p openstentor-device snapshot::tests::what_names` | the serial number of a wireless transmitter, the phones paired or seen, the SIP unit name, the cellular access point and the stream mount point are left out of a show unless asked, and never restored | to run |
| E09-81 | unit | `cargo test -p openstentor-device im9_` | another source on a channel that is not muted waits for the agreement, with every other change of source; a channel the show has muted is muted before its source changes | to run |
| E09-82 | unit | `cargo test -p openstentor-device im10_` | a show of a model this version does not know is refused as a whole, whatever is allowed | to run |
| E09-07 | unit | `cargo test -p openstentor-device --test restore` | a whole show restored by the engine on the simulated console; nothing excluded is written; faders, declined and reported items are in the report; the clock format and the home screen clock are reported and not written while their switch of Under test is off, and restored when it is on | to run |
| E09-08 | unit | `cargo test -p openstentor-device --test restore_engine` | staged restore proven stage by stage with a fresh full sync; safety backup saved first and a failing backup stops everything; undo; cancel at each of the 6 stages then undo; pause and resume; connection lost; console deaf to the handshake; busy console refused; no backup when there is nothing to write; dangerous changes; other layout; credentials never written; selection; proptest: random alteration restored exactly, then undone exactly | to run |
| E09-09 | unit | `cargo test -p openstentor shows` | library listing cached in `.index.json`, rename, notes and tags, duplicate, trash (folder and freedesktop spec), import and export, compare two shows in words, sounds stored from the local cache, restore and undo through the backend | to run |
| E09-10 | unit | `cargo test -p openstentor backups` | automatic backup skipped when disabled or unchanged (live state is not a change), old ones to the trash by kind, restore log round trip, preferences mapping | to run |
| E09-11 | unit | `cargo test -p openstentor --test all restore_page::` | the Shows page restores through the staged engine; dangerous changes are listed and off until allowed, for one restore; what is not chosen is not written; simple mode hides the list and never a danger; stages, pause and cancel; a stopped restore says where the console stands; the outcome comes from the console, also when it ignores every write; undo from the result, the library and another page | to run |
| E09-12 | static | `cargo clippy -p openstentor-device -p openstentor --all-targets` and `cargo deny check` | clean; `zip` shared by shows and boards, `proptest` dev only | to run |
| E09-13 | unit | `cargo test -p openstentor-device --test restore_safety` | on a simulated console that reacts by itself, late, is edited during the restore and may ignore writes: no write ever reaches another node, no gain nor phantom power without consent, custom levels only on free cells, the report says everything left aside | to run |
| E09-14 | unit | `cargo test -p openstentor-device restore::target` | a target follows its node when indexes shift, and is not found when it is gone or became something else; nothing outside the table compiles; the level of a linked cell is never written | to run |
| E09-15 | unit | `cargo test -p openstentor-device restore::ranges` | one line per property; hostile values refused; every value of the real state fits its line | to run |
| E09-16 | unit | `cargo test -p openstentor-device simulator::quirks` | the simulated console removes the effects of a pad late, ignores writes and plays scripted changes | to run |
| E09-17 | unit | `cargo test -p openstentor i8_` | the console is never asked to take its storage back while it is mounted or written to; a transfer mode OpenStentor did not start is left alone until the user agrees | to run |
| E09-18 | unit | `cargo test -p openstentor --test all connection::i7_` and `cargo test -p openstentor --test all connection::i11_` | a sleep during a restore leads to a new connection; quitting during a paused restore is quick and leaves an undo; a mute is sent at once | to run |
| E09-60 | unit | `cargo test -p openstentor --test all shows_page::` | saving in one action with a proposed name; rename, notes, tags, search; the picture; duplicate, export, import, trash; two shows compared; sounds and passwords added after; backups apart and kept on request; the backup an undo needs stays; without a console; the two answers about the storage | to run |
| E09-61 | unit | `cargo test -p openstentor-device restore::labels` | changes read as sentences with their unit; decoded values in words; unknown codes stay numbers | to run |
| E09-62 | unit | `cargo test -p openstentor pages::shows` | counts, lists, sizes and file extensions; the marks of a plan: what is written is lit, a danger rings the key or the mute where it is, faders to move by hand carry where they stand and where they go | to run |
| E09-70 | unit | `cargo test -p openstentor shows::tests::the_picture_of_a_show_is_cached_with_it` | the picture of a show keeps where each fader stands and which channels are on the computer side, and is read back from the index | to run |
| E09-19 | unit | `cargo test -p openstentor shows::tests::i3_` | the undo is on disk before the first write; an interrupted restore run again is undone to the state before the first one | to run |

## Demo mode

Run with `XDG_CACHE_HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` set to a scratch folder.

| Id | Kind | Check | Expected | Result |
|----|------|----------|----------|--------|
| E09-20 | e2e | `openstentor --demo --page shows`, save a show, change a channel switch, restore | preview lists the change in words, unmuting and raised levels apart and off; the restore shows its stages and ends with "checked on the console"; `backups/` holds one "before restore" file | to run |
| E09-21 | e2e | Right after, ask for the undo | the switch returns to its state before the restore; a second undo says there is nothing to undo | to run |
| E09-22 | e2e | Start the demo twice with no change in between | the first start writes one `auto` backup, the second none | to run |
| E09-23 | e2e | `auto_backup` off, or `backups_kept` at 2 with 4 different starts | no backup / only the 2 newest remain and the others are in the desktop trash | to run |
| E09-24 | e2e | Delete a show from the library | it appears in the desktop trash and can be restored from there | to run |
| E09-25 | e2e | Close the window during a restore, start again, undo | the window closes at once; the library says that the restore stopped before its end, and the undo brings the first state back | to run |
| E09-63 | e2e | `openstentor --demo --page shows --shows-state library --size 1280x800 --screenshot FILE.png`, then `backups`, `plan`, `changes`, `compare`, `running`, `stopped` and `result`, each with `--advanced` and at 900x600 | nothing cut, no sideways scroll; each show is recognised by its picture | to run |
| E09-64 | e2e | Type a name, press Enter; then type notes and press somewhere else | the show is saved under that name; the notes are kept without a button | to run |
| E09-65 | e2e | Turn the advanced mode on in a restore preview | the raw settings not understood and the pace appear below; nothing that was visible moves, and the next preview opens with its list | to run |
| E09-66 | e2e | During a restore (`--shows-state running`), open the Console page and mute a channel | a banner says that a restore runs; the channel is muted at once | to run |
| E09-67 | e2e | Export to a name ending in `.json` a show that holds sounds, then import both | the `.json` one has no sound, the `.osshow` one has them | to run |
| E09-68 | e2e | Save with no console connected | "Save show", "Restore…" and "Compare with now" are off and say why; the rest of the library works | to run |
| E09-71 | e2e | `--shows-state plan` at 1280x800 | the console of the show on the left at 520 wide, only what changes lit; the dangers in the one orange frame, each with its switch off, what it touches and its reason; "To move by hand" under it; "Restore N changes" at the bottom right, 222 by 56, away from "Close" | to run |
| E09-72 | e2e | In the preview turn a danger on, then off | the switch is orange while on and the number on the main key grows by what it adds, then goes back | to run |
| E09-73 | e2e | A preview with more than three dangers | the orange frame scrolls inside, the main key never moves | to run |
| E09-74 | e2e | Open a preview and press the key that opened it twice quickly | the second press reaches nothing: Close ignores presses for its first 400 ms | to run |
| E09-75 | e2e | `--shows-state running`, then `stopped` and `result` | the console lights up stage by stage, Pause and Cancel stand where the main key was; a stopped restore says where the console stands and offers the way back; success is announced only when the console proved it | to run |
| E09-76 | e2e | Two shows, a Duo and a Pro II setup | each is recognised by the picture of its console, with the number of faders it has | to run |
| E09-87 | e2e | `openstentor --demo`: save a show, change the clock format in Settings, Behaviour with "Clock format and home screen clock" on, switch it off, then ask for the restore; switch it on and ask again | first the clock format is listed among what cannot be restored ("switched off in Settings, Under test"), then it is a change like the others; what the preview says is what the restore does | to run |
| E09-69 | e2e | Orca and the keyboard only, on the library and on a preview | every show, change and agreement is reached in reading order and says its name and state | to run |
| E09-85 | unit | `cargo test -p openstentor-device shows_saved_under_the_former_name_are_still_read` | a show saved before the new name opens unchanged, with either extension | to run |
| E09-86 | unit | `cargo test -p openstentor --lib folders_of_the_former_name_are_copied_once_and_left_in_place` | shows, settings and state of the former name are copied once, the originals stay | to run |

## Hardware

Follow the order of the tables. The first one writes nothing. Stop at the first line that fails:
the next ones rely on it. Keep the backups folder; every restore can be undone from it.

### 0. First step of the session: the state asked twice (E09-30)

A restore, and the repair of a lost message, ask the console for its whole state on a connection that
is already open. No console has received that message twice on one connection yet. This step writes no
setting and takes two minutes.

Before: save the show on the console, turn the speakers down, close OpenStentor, and check that
`openstentor info` says that the freeze protection is active. If it does not, stop here.

1. Play something quiet through the console and leave it playing.
2. Run `openstentor raw resync`. Within a second or so it must say
   `Full state received again in N ms, identical`.
3. On the console: move a fader, press a pad, touch the screen. Everything must answer at once and the
   sound must not have stopped.
4. Run `openstentor raw watch`, move the same fader: one line for each movement. Leave it running for ten
   minutes of normal use (pads, faders, a menu, a short recording), then press Ctrl+C. Count the lines
   that start with `LOST:`.

To stop at any moment: Ctrl+C. If the command ends with an error, or if the console no longer answers,
unplug its USB cable, wait ten seconds and plug it back; if the screen stays frozen, switch the
console off and on. Then note the step, do not run the rest of this page, and leave "Restore shows" off.

Passed: steps 2 and 3 as written. Note the figure of step 4 too: it decides whether edits may be refused
after a lost message.

### 1. Read-only

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-30 | hardware | The first step above: `openstentor raw resync`, which asks for a fresh state on the open connection and writes nothing | the console answers with its whole state, the interface stays open, no freeze, meters and faders keep working | to run |
| E09-80 | hardware | Step 4 above: `openstentor raw watch` during ten minutes of normal use | no line starts with `LOST:`; otherwise note how many, and what was done at that moment | to run |
| E09-40 | hardware | `openstentor raw resync --repeat 10`, then the same after five minutes | always the same answer, identical state, about the same time | to run |
| E09-41 | hardware | At the end of the previous command, move one fader and press one pad while it listens | changes are received, 0 of them twice | to run |
| E09-42 | hardware | Save a show, then at once "Compare with now" on it | no difference at all: nothing to write, nothing held back, nothing left to do by hand | to run |
| E09-43 | hardware | On the console change one gain, one microphone type, one pad type, one custom mix level and one effect preset, then compare with the show saved before | each of the five is named; the gain, the type and the custom level are in the right list (held back when they raise something) | to run |
| E09-44 | hardware | On the console change the multitrack mode, reconnect, compare | the mode is in "Also different", with the advice to change it on the console | to run |
| E09-45 | hardware | `openstentor raw watch`: take the SD card out, then put it back | `recordState` is 3 without the card and 0 with it | to run |
| E09-46 | hardware | `openstentor raw watch`: delete an effect pad on the console, then a mixer pad | note every message and index: one `ChildRemoved` under `SOUNDPADS`, then one under `PADEFFECTS` for the effect pad; whether the mixer pad gives one too | to run |
| E09-47 | hardware | Note `outputMultiMode`, then `cat /sys/module/usbhid/parameters/quirks` | the list names the four normal product ids of the console (0037, 0078, 0092, 0094), or as many as other devices leave room for, the current one among them | to run |

### 2. First writes, one at a time

Turn on "Restore shows" in Settings, Under test, first. Once the lines of this part pass on a Pro II, the
switch can go.

Speakers off, headphones down, and the show also saved on the console itself.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-50 | hardware | **Care.** Save a show, change only the screen brightness on the console, restore the show | exactly one change announced and written, brightness back, "checked on the console" | to run |
| E09-51 | hardware | Undo it | the other brightness returns, nothing else changed (compare with a show saved just before) | to run |
| E09-31 | hardware | **Care.** Restore a show that differs by one switch (EQ of one channel) with the default pace | the switch and the preset of the channel are written, stage "Processing" verified by the fresh state, switch changed on the screen, preset kept | to run |
| E09-32 | hardware | Undo the previous restore | the switch returns; nothing else changed | to run |
| E09-52 | hardware | Take the SD card out and do E09-50 again | the restore runs: no card is not a recording | to run |

### 3. The rest

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-36 | hardware | A show that unmutes a channel, raises a gain by more than 6 dB, turns on phantom power or raises the monitor level | held back by default, listed with its reason; written only after the matching opt-in | to run |
| E09-83 | hardware | **Care.** Speakers off. Music on fader 3, up. Restore a show that has a microphone on it, once with the channel muted in the show and once not | muted in the show: the channel is muted, then the source changes, nothing is heard; not muted: the change waits under "Channels unmuted or turned up" | to run |
| E09-35 | hardware | **Care.** Restore a show whose microphone type differs from the console | the type is written before the gain, the gain is right at the end | to run |
| E09-53 | hardware | **Care.** Restore a show with one effect pad less and one trigger pad more | both done; the effects of the other pads unchanged; undo brings the effect pad back with its effects | to run |
| E09-54 | hardware | **Care.** During a long restore of pads (many names changed), delete one pad on the console | the restore goes on, no other pad gets its name or colour, the deleted pad is announced | to run |
| E09-34 | hardware | Cancel a restore between two stages, then undo | console consistent, undo returns the state before the restore | to run |
| E09-55 | hardware | **Care.** Quit OpenStentor in the middle of a restore, start it again, undo | quits within a few seconds; the undo brings the first state back | to run |
| E09-33 | hardware | **Care.** Restore a full show of the same console and firmware, all stages | each stage reports "proven"; physical faders listed with the position to set by hand and never written; no sound cut | to run |
| E09-56 | hardware | **Care.** Suspend the computer during a restore, wake it up | OpenStentor says the connection was lost, connects again by itself and offers the undo | to run |
| E09-57 | hardware | **Care, storage.** Quit during the copy of a long sound to a pad | the volume disappears from the computer before the console leaves transfer mode; the pads still play afterwards | to run |
| E09-58 | hardware | **Care.** Enter transfer mode from another program, then start OpenStentor | a question is asked and nothing happens until the answer | to run |
| E09-59 | hardware | **Care, may cut the sound.** One channel on one output in custom mode, its level changed: restore with "Levels of custom mixes" allowed, listening | the level returns; no cut on the other outputs; the undo works too | to run |
| E09-90 | e2e | Shows with two shows, at 1280 by 800 and 900 by 800 | thumbnails draw no number or letter on the strips (no garbled text over the Voice); the open show's picture shows its channel numbers | to run |
| E09-91 | e2e | Shows at 1280 by 800 | title, picture and the row "Compare with, Duplicate, Export, Move to trash" are whole; the facts scroll above a printed line; the note and tags stand under the picture | to run |
| E09-92 | e2e | Shows at 900 by 800 with a long show name | "Compare with now" and "Restore" stand whole on their own line; the title elides first | to run |
| E09-93 | e2e | Read the open show's keys and sounds line | "Compare with now"; "Add the sounds to the show" | to run |
| E09-94 | e2e | List, subtitle "was restored on …" and the Advanced "Saved" row | dates read "27 Oct 2026, 20:55" as on Recordings, never 2026-12-19 | to run |
| E09-95 | e2e | Finish a restore on the Shows page, then on another page | on Shows no toast covers the keys; on another page the toast with "Undo…" still appears; the library banner offers the undo | to run |
| E09-96 | e2e | `openstentor --demo --page shows --size 900x600` then `1280x800`, English and French, a show with a two-line note | no key under the show is cut (they are on two lines at 900x600); at 1280x800 the two-line note is whole, with a small gap above the printed line | to run |
| E09-97 | unit | `cargo test -p openstentor --test all restore_page::the_key_that_restores_stays_inside_a_small_window` | in windows 1280, 1024 and 900 wide, the key that restores ends inside the window and does not cover the key of the list | to run |
| E09-98 | unit | `cargo test -p openstentor-device --lib restore::labels::tests::changes_read_as_sentences` | a change too small to show reads "EQ high gain changed", never "from +2.2 to +2.2 dB" | to run |
