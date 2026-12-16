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
| Know what changed | 2 | the show, "What changed since"; between two shows, "Compare with…" then the other one |

## Unit and integration

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-01 | unit | `cargo test -p opencaster-device snapshot` | v2 round trip (JSON and zip), version 1 read, newer version refused with a clear message, headers read without the state, credentials absent from the bytes | to run |
| E09-02 | unit | `cargo test -p opencaster-device snapshot::archive` | stored and deflated entries round trip, same content gives same bytes, damaged checksum refused, unsafe and duplicate names refused, too many entries refused before the list is read, the total counts what comes out, truncated archives never panic | to run |
| E09-03 | unit | `cargo test -p opencaster-device snapshot::manifest` | manifest round trip with extra keys; version 1 `show` key understood | to run |
| E09-04 | unit | `cargo test -p opencaster-device restore::classify` | credentials, requests, live state, `mixLevelWithAnchor`, `inputType` are denied; `outputMultiMode` only reported; unknown properties unclassified; dangers by direction, unmuting included; a microphone type judged on the gain it brings, and on phantom power on a Duo | to run |
| E09-05 | unit | `cargo test -p opencaster-device restore::tests` | plan wording ("Channel 3: compressor turned off"), stages in order, unclassified reported not written, dangerous changes held back and allowed on request, microphone type before gain (and gain again after it), wireless type never written, matching by identity (inputs reordered), different layout restores the common part, selection by channel, by bank and by exactly what is listed under one name, groups, pads add/remove/report, preset last in its channel, custom levels held with the mode of their output, pads that own a file never removed, values out of range never planned, a source never on two channels even during a swap | to run |
| E09-06 | unit | `cargo test -p opencaster-device restore::console` | `SHOWS`, `CURRENTSHOW`, `SHOWCONTROL` read; busy states seen; no write offered | to run |
| E09-07 | unit | `cargo test -p opencaster-device --test restore` | a whole show restored by the engine on the simulated console; nothing excluded is written; faders, declined and reported items are in the report | to run |
| E09-08 | unit | `cargo test -p opencaster-device --test restore_engine` | staged restore proven stage by stage with a fresh full sync; safety backup saved first and a failing backup stops everything; undo; cancel at each of the 6 stages then undo; pause and resume; connection lost; console deaf to the handshake; busy console refused; no backup when there is nothing to write; dangerous changes; other layout; credentials never written; selection; proptest: random alteration restored exactly, then undone exactly | to run |
| E09-09 | unit | `cargo test -p opencaster shows` | library listing cached in `.index.json`, rename, notes and tags, duplicate, trash (folder and freedesktop spec), import and export, compare two shows in words, sounds stored from the local cache, restore and undo through the backend | to run |
| E09-10 | unit | `cargo test -p opencaster backups` | automatic backup skipped when disabled or unchanged (live state is not a change), old ones to the trash by kind, restore log round trip, preferences mapping | to run |
| E09-11 | unit | `cargo test -p opencaster --test restore_page` | the Shows page restores through the staged engine; dangerous changes are listed and off until allowed, for one restore; what is not chosen is not written; simple mode hides the list and never a danger; stages, pause and cancel; a stopped restore says where the console stands; the outcome comes from the console, also when it ignores every write; undo from the result, the library and another page | to run |
| E09-12 | static | `cargo clippy -p opencaster-device -p opencaster --all-targets` and `cargo deny check` | clean; `zip` shared by shows and boards, `proptest` dev only | to run |
| E09-13 | unit | `cargo test -p opencaster-device --test restore_safety` | on a simulated console that reacts by itself, late, is edited during the restore and may ignore writes: no write ever reaches another node, no gain nor phantom power without consent, custom levels only on free cells, the report says everything left aside | to run |
| E09-14 | unit | `cargo test -p opencaster-device restore::target` | a target follows its node when indexes shift, and is not found when it is gone or became something else; nothing outside the table compiles; the level of a linked cell is never written | to run |
| E09-15 | unit | `cargo test -p opencaster-device restore::ranges` | one line per property; hostile values refused; every value of the real state fits its line | to run |
| E09-16 | unit | `cargo test -p opencaster-device simulator::quirks` | the simulated console removes the effects of a pad late, ignores writes and plays scripted changes | to run |
| E09-17 | unit | `cargo test -p opencaster i8_` | the console is never asked to take its storage back while it is mounted or written to; a transfer mode OpenCaster did not start is left alone until the user agrees | to run |
| E09-18 | unit | `cargo test -p opencaster --test connection i7_` and `cargo test -p opencaster --test connection i11_` | a sleep during a restore leads to a new connection; quitting during a paused restore is quick and leaves an undo; a mute is sent at once | to run |
| E09-60 | unit | `cargo test -p opencaster --test shows_page` | saving in one action with a proposed name; rename, notes, tags, search; the picture; duplicate, export, import, trash; two shows compared; sounds and passwords added after; backups apart and kept on request; the backup an undo needs stays; without a console; the two answers about the storage | to run |
| E09-61 | unit | `cargo test -p opencaster-device restore::labels` | changes read as sentences with their unit; decoded values in words; unknown codes stay numbers | to run |
| E09-62 | unit | `cargo test -p opencaster pages::shows` | counts, lists, sizes and file extensions | to run |
| E09-19 | unit | `cargo test -p opencaster shows::tests::i3_` | the undo is on disk before the first write; an interrupted restore run again is undone to the state before the first one | to run |

## Demo mode

Run with `XDG_CACHE_HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` set to a scratch folder.

| Id | Kind | Check | Expected | Result |
|----|------|----------|----------|--------|
| E09-20 | e2e | `opencaster --demo --page shows`, save a show, change a channel switch, restore | preview lists the change in words, unmuting and raised levels apart and off; the restore shows its stages and ends with "checked on the console"; `backups/` holds one "before restore" file | to run |
| E09-21 | e2e | Right after, ask for the undo | the switch returns to its state before the restore; a second undo says there is nothing to undo | to run |
| E09-22 | e2e | Start the demo twice with no change in between | the first start writes one `auto` backup, the second none | to run |
| E09-23 | e2e | `auto_backup` off, or `backups_kept` at 2 with 4 different starts | no backup / only the 2 newest remain and the others are in the desktop trash | to run |
| E09-24 | e2e | Delete a show from the library | it appears in the desktop trash and can be restored from there | to run |
| E09-25 | e2e | Close the window during a restore, start again, undo | the window closes at once; the library says that the restore stopped before its end, and the undo brings the first state back | to run |
| E09-63 | e2e | `opencaster --demo --page shows --shows-state library --size 1280x800 --screenshot FILE.png`, then `backups`, `plan`, `changes`, `compare`, `running`, `stopped` and `result`, each with `--advanced` and at 900x600 | nothing cut, no sideways scroll; each show is recognised by its picture | to run |
| E09-64 | e2e | Type a name, press Enter; then type notes and press somewhere else | the show is saved under that name; the notes are kept without a button | to run |
| E09-65 | e2e | Turn the advanced mode on in a restore preview | the raw settings not understood and the pace appear below; nothing that was visible moves, and the next preview opens with its list | to run |
| E09-66 | e2e | During a restore (`--shows-state running`), open the Console page and mute a channel | a banner says that a restore runs; the channel is muted at once | to run |
| E09-67 | e2e | Export to a name ending in `.json` a show that holds sounds, then import both | the `.json` one has no sound, the `.ocshow` one has them | to run |
| E09-68 | e2e | Save with no console connected | "Save show", "Restore…" and "What changed since" are off and say why; the rest of the library works | to run |
| E09-69 | e2e | Orca and the keyboard only, on the library and on a preview | every show, change and agreement is reached in reading order and says its name and state | to run |

## Hardware

Follow the order of the tables. The first one writes nothing. Stop at the first line that fails:
the next ones rely on it. Keep the backups folder; every restore can be undone from it.

### 1. Read-only

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-30 | hardware | `opencaster raw resync`: asks for a fresh state on the open connection (the handshake the engine sends between stages), without writing anything | the console answers with its whole state, the interface stays open, no freeze, meters and faders keep working | to run |
| E09-40 | hardware | `opencaster raw resync --repeat 10`, then the same after five minutes | always the same answer, identical state, about the same time | to run |
| E09-41 | hardware | At the end of the previous command, move one fader and press one pad while it listens | changes are received, 0 of them twice | to run |
| E09-42 | hardware | Save a show, then at once "What changed since" on it | no difference at all: nothing to write, nothing held back, nothing left to do by hand | to run |
| E09-43 | hardware | On the console change one gain, one microphone type, one pad type, one custom mix level and one effect preset, then compare with the show saved before | each of the five is named; the gain, the type and the custom level are in the right list (held back when they raise something) | to run |
| E09-44 | hardware | On the console change the multitrack mode, reconnect, compare | the mode is in "Also different", with the advice to change it on the console | to run |
| E09-45 | hardware | `opencaster raw watch`: take the SD card out, then put it back | `recordState` is 3 without the card and 0 with it | to run |
| E09-46 | hardware | `opencaster raw watch`: delete an effect pad on the console, then a mixer pad | note every message and index: one `ChildRemoved` under `SOUNDPADS`, then one under `PADEFFECTS` for the effect pad; whether the mixer pad gives one too | to run |
| E09-47 | hardware | Note `outputMultiMode`, then `cat /sys/module/usbhid/parameters/quirks` | the list names the four normal product ids of the console (0037, 0078, 0092, 0094), or as many as other devices leave room for, the current one among them | to run |

### 2. First writes, one at a time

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
| E09-35 | hardware | **Care.** Restore a show whose microphone type differs from the console | the type is written before the gain, the gain is right at the end | to run |
| E09-53 | hardware | **Care.** Restore a show with one effect pad less and one trigger pad more | both done; the effects of the other pads unchanged; undo brings the effect pad back with its effects | to run |
| E09-54 | hardware | **Care.** During a long restore of pads (many names changed), delete one pad on the console | the restore goes on, no other pad gets its name or colour, the deleted pad is announced | to run |
| E09-34 | hardware | Cancel a restore between two stages, then undo | console consistent, undo returns the state before the restore | to run |
| E09-55 | hardware | **Care.** Quit OpenCaster in the middle of a restore, start it again, undo | quits within a few seconds; the undo brings the first state back | to run |
| E09-33 | hardware | **Care.** Restore a full show of the same console and firmware, all stages | each stage reports "proven"; physical faders listed with the position to set by hand and never written; no sound cut | to run |
| E09-56 | hardware | **Care.** Suspend the computer during a restore, wake it up | OpenCaster says the connection was lost, connects again by itself and offers the undo | to run |
| E09-57 | hardware | **Care, storage.** Quit during the copy of a long sound to a pad | the volume disappears from the computer before the console leaves transfer mode; the pads still play afterwards | to run |
| E09-58 | hardware | **Care.** Enter transfer mode from another program, then start OpenCaster | a question is asked and nothing happens until the answer | to run |
| E09-59 | hardware | **Care, may cut the sound.** One channel on one output in custom mode, its level changed: restore with "Levels of custom mixes" allowed, listening | the level returns; no cut on the other outputs; the undo works too | to run |
