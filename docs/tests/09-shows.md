# Epic 9: shows and backups (engine)

The page is redesigned in the next wave; these lines cover the engine, the library and the
backups. Every result is "to run".

## Unit and integration

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E09-01 | unit | `cargo test -p opencaster-device snapshot` | v2 round trip (JSON and zip), version 1 read, newer version refused with a clear message, headers read without the state, credentials absent from the bytes | to run |
| E09-02 | unit | `cargo test -p opencaster-device snapshot::archive` | stored and deflated entries round trip, same content gives same bytes, damaged checksum refused, unsafe names refused, truncated archives never panic | to run |
| E09-03 | unit | `cargo test -p opencaster-device snapshot::manifest` | manifest round trip with extra keys; version 1 `show` key understood | to run |
| E09-04 | unit | `cargo test -p opencaster-device restore::classify` | credentials, requests, live state, `mixLevelWithAnchor`, `inputType` are denied; unknown properties unclassified; danger directions | to run |
| E09-05 | unit | `cargo test -p opencaster-device restore::tests` | plan wording ("Channel 3 · Compressor on → off"), stages in order, unclassified reported not written, dangerous changes held back and allowed on request, microphone type before gain (and gain again after it), wireless type never written, matching by identity (inputs reordered), different layout restores the common part, selection by channel and by bank, groups, pads add/remove/report | to run |
| E09-06 | unit | `cargo test -p opencaster-device restore::console` | `SHOWS`, `CURRENTSHOW`, `SHOWCONTROL` read; busy states seen; no write offered | to run |
| E09-07 | unit | `cargo test -p opencaster-device --test restore` | previous restore scenario on the simulated console, with the new allow list | to run |
| E09-08 | unit | `cargo test -p opencaster-device --test restore_engine` | staged restore proven stage by stage with a fresh full sync; safety backup saved first and a failing backup stops everything; undo; cancel at each of the 6 stages then undo; pause and resume; connection lost; console deaf to the handshake; no verification mode; busy console refused; dangerous changes; other layout; credentials never written; selection; proptest: random alteration restored exactly, then undone exactly | to run |
| E09-09 | unit | `cargo test -p opencaster shows` | library listing cached in `.index.json`, rename, notes and tags, duplicate, trash (folder and freedesktop spec), import and export, compare two shows in words, sounds stored from the local cache, restore and undo through the backend | to run |
| E09-10 | unit | `cargo test -p opencaster backups` | automatic backup skipped when disabled or unchanged (live state is not a change), old ones to the trash by kind, restore log round trip, preferences mapping | to run |
| E09-11 | unit | `cargo test -p opencaster --test restore_page` | the current Shows page still works through `Command::Edit(restore_edit)`; a safety backup is written in the test's own folder | to run |
| E09-12 | static | `cargo clippy -p opencaster-device -p opencaster --all-targets` and `cargo deny check` | clean; `flate2` and `crc32fast` allowed, `proptest` dev only | to run |

## Demo mode

Run with `XDG_CACHE_HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` set to a scratch folder.

| Id | Kind | Check | Expected | Result |
|----|------|----------|----------|--------|
| E09-20 | e2e | `opencaster --demo --page shows`, save a show, change a channel switch, restore | preview lists the change in words; the restore ends with "checked on the console"; `backups/` holds one "before restore" file | to run |
| E09-21 | e2e | Right after, ask for the undo | the switch returns to its state before the restore; a second undo says there is nothing to undo | to run |
| E09-22 | e2e | Start the demo twice with no change in between | the first start writes one `auto` backup, the second none | to run |
| E09-23 | e2e | `auto_backup` off, or `backups_kept` at 2 with 4 different starts | no backup / only the 2 newest remain and the others are in the desktop trash | to run |
| E09-24 | e2e | Delete a show from the library | it appears in the desktop trash and can be restored from there | to run |

## Hardware

Read-only checks first. Keep the safety backup folder; every restore can be undone from it.

| Id | Kind | Check | Expected | Result |
|----|------|--------------|----------|--------|
| E09-30 | hardware | `opencaster raw resync`: asks for a fresh state on the open connection (the handshake the engine sends between stages), without writing anything | the console answers with its whole state, the interface stays open, no freeze, meters and faders keep working | to run |
| E09-31 | hardware | **Care.** Restore a show that differs by one switch (mute of one channel) with the default pace | one write, stage "Processing" verified by the fresh state, switch changed on the screen | to run |
| E09-32 | hardware | Undo the previous restore | the switch returns; nothing else changed | to run |
| E09-33 | hardware | **Care.** Restore a full show of the same console and firmware, all stages | each stage reports "proven"; physical faders listed with the position to set by hand and never written; no sound cut | to run |
| E09-34 | hardware | Cancel a restore between two stages, then undo | console consistent, undo returns the state before the restore | to run |
| E09-35 | hardware | **Care.** Restore a show whose microphone type differs from the console | the type is written before the gain, the gain is right at the end | to run |
| E09-36 | hardware | A show that raises a gain by more than 6 dB, phantom power or the monitor level | held back by default, listed with its reason; written only after the matching opt-in | to run |
