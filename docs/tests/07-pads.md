# Epic 7: pads and soundboard (engine)

Engine only: the page is redesigned on top of these commands. Nothing here has been run yet.

Commands the page will use (worker `Command` and `Update::Batch`, `Update::Board`):
`Batch`, `PadOperation`, `ExportBoard`, `PreviewBoard`, `ImportBoard`; builders `list_unused_request`,
`delete_unused_request`, `copy_from_sd_request`.

## Unit and simulated-console tests

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-01 | unit | `cargo test -p opencaster-device --test pad_ops` | all pass: operations and inverses, typed options and writes, unused file listing, guarded deletion, hash reuse, verified and resumed copies, SD mode writes, batch pad creation, loudness parsing | to run |
| E07-02 | unit | `cargo test -p opencaster-device --test pads --test transfer` | still pass after the play mode labels moved (0 toggle, 1 hold, 2 one shot) | to run |
| E07-03 | unit | `cargo test -p opencaster transfers` | all pass: legacy single-file transfers still behave, a batch of three sounds uses one session, a failing item does not stop the others, a full console is refused before copying, unused files listed and only the confirmed ones deleted, the SD card refuses writes, copy out resumes, moving a sound pad and undoing it, effect pads copied without transfer mode, a board goes out and comes back into another bank with identical sounds reused | to run |
| E07-04 | unit | `cargo test -p opencaster --test library_board` | all pass: board file read back without personal data, preview, import plan, invalid or newer or tampered boards refused, library scan with cache, tags, favourites, search, cancel, preview pipeline, send item with loudness | to run |
| E07-05 | unit | `cargo test -p opencaster-device audio_cache` | pass, including the sounds rendered through the pipeline (speed then loudness) | to run |
| E07-06 | static | `cargo clippy -p opencaster -p opencaster-device --all-targets` | no warning | to run |
| E07-07 | static | `just deny` | `zip` and `sha2` and their dependencies are allowed by the licence list | to run |

## Demo mode scenarios

Run with `XDG_CACHE_HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME` pointing to a scratch folder.

| Id | Kind | Scenario | Expected | Result |
|----|------|----------|----------|--------|
| E07-10 | e2e | Send three sound files to three empty pads in one go | one transfer mode visit, three pads named after the files, no leftover mode 2 | to run |
| E07-11 | e2e | Move a sound pad to another bank, then undo | the pad moves with its own copy of the file in the new folder, undo restores the old pad without a transfer | to run |
| E07-12 | e2e | Export bank 1 to an `.ocboard`, import it into bank 3 | preview lists 8 pads (one replaced), pads and sounds identical after import | to run |
| E07-13 | e2e | Import the same board again over its own bank | no sound is sent again (all reused) | to run |
| E07-14 | e2e | List unused files, confirm one, delete | only that file disappears, the pads still play | to run |
| E07-15 | e2e | Cancel a batch while it copies | console leaves transfer mode, finished items stay, the others are reported cancelled | to run |
| E07-16 | e2e | Library: add a folder, search, tag, favourite, preview a sound at 1.25x with loudness | list updates, tags survive a rescan, preview plays through pw-play | to run |

## Hardware

Always read the notes first: **care** marks what writes to the console's storage.

| Id | Kind | Manipulation | Expected | Result |
|----|------|--------------|----------|--------|
| E07-20 | hardware | **care** Send three sounds in one batch to empty pads, then play them | one visit to transfer mode (console controls paused once), the three pads play, read-back verification passes. Undo: clear the three pads | to run |
| E07-21 | hardware | Cancel a batch during the copy | console is back to mode 0 within seconds, no pad is left pointing at a half-written file | to run |
| E07-22 | hardware | **care** Move a sound pad to another slot, play it, then undo | the moved pad plays; the old file may still be in its old folder | to run |
| E07-23 | hardware | After clearing a sound pad, list the files of its folder (list unused files) | tells whether the console deletes the file itself; the answer decides how safe an undo of a clear is | to run |
| E07-24 | hardware | **care** Export bank 1, import it into an empty bank, play every pad | sounds and settings identical, pad numbering column by column preserved | to run |
| E07-25 | hardware | **care** Delete one unused file | the file is gone, nothing else changed | to run |
| E07-26 | hardware | Fill a bank and check the free space refusal message on a nearly full storage | refused before any copy | to run |
| E07-27 | hardware | Copy a recording from the SD card with `copy_from_sd_request` after the SD volume factory exists, interrupt, resume | the copy resumes, hash equal, card never written | to run |
| E07-28 | hardware | Change the mixer action, trigger mode, effects knobs of a pad through the typed writes | the console follows; no property outside the typed ones is ever written | to run |
