# Epic 7: pads and soundboard

The engine, then the Pads page built on it. Nothing here has been run yet.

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

| Id | Kind | Check | Expected | Result |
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

| Id | Kind | Check | Expected | Result |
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

## Tasks of the Pads page

Counted in actions (press, key, drag) from the Pads page. Each one has a demo-mode scenario below.

| Task | Actions | How |
|------|---------|-----|
| Put eight sounds on a bank in one go | 3 | "Add sounds", select the eight files, "Send to bank N" |
| Start a sound at once | 2 | press its pad, "Cut the silence" |
| Find a sound and play it | 2 | "Sound library" tab, type, play |
| Swap two pads | 1 | drag one onto the other |
| Take the whole board to another computer | 3 | "Board", "Export the whole board", name the file; "Import a board" on the other computer |

## Interface and page unit tests

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-30 | unit | `cargo test -p opencaster --test pads_page` | all pass: pads press and select, banks follow the console, overviews count used pads, keys 1 to 8 and Enter, typed pads ask before a type change, effects settings listed | to run |
| E07-31 | unit | `cargo test -p opencaster --test transfer_page` | all pass: a path goes in one batch, eight waiting sounds fill a bank in order, progress per sound and a remedy on failure, undo of a clear | to run |
| E07-32 | unit | `cargo test -p opencaster --test trim_page` | all pass: markers, preview with loudness, apply goes through one batch that renders again from the original | to run |
| E07-33 | unit | `cargo test -p opencaster pages::pads` | all pass: typed rows write nothing when given back their own value, drops become move, swap, copy or send, free slots, picker arguments, preview wording, remedies, progress | to run |
| E07-34 | unit | `cargo test -p opencaster pages::trim` | all pass, including finding the silence and snapping to a quiet column | to run |

## Page scenarios in demo mode

Run in demo mode; `OPENCASTER_PADS_STATE` takes `library`, `tray`, `send`, `session`, `failed`, `import`, `unused`, `type` or `fetch`, and `OPENCASTER_PADS_SOUNDS` the folder of the `send1.wav` to `send8.wav` test sounds.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-40 | e2e | `--page pads` at 1280x800 and 900x600, simple and advanced | two columns numbered column by column in the real colours, eight bank overviews with a lamp on the console's bank, no sideways scroll | to run |
| E07-41 | e2e | Press a pad, right click a pad | the pad plays and its bar moves; the menu offers play, edit, replace sound, duplicate, move to bank, clear | to run |
| E07-42 | e2e | Keys 1 to 8, arrows, Enter, Delete, Ctrl+Z | selects, moves in the grid, plays, asks to clear, undoes | to run |
| E07-43 | e2e | `OPENCASTER_PADS_STATE=tray`, then "Send to bank 2" | eight sounds fill bank 2 as one session: one panel, a line per sound, the notice about the console's controls | to run |
| E07-44 | e2e | Drag a pad onto an empty pad, a full pad (swap), a bank chip, with Ctrl | move, swap, move to the first free pad of the bank, copy; each answers with an Undo | to run |
| E07-45 | e2e | Drop files from the file manager on the window | nothing happens and nothing breaks: the winit backend of Slint 1.18.1 does not receive files dropped from other programs, so the window only accepts drops from inside (waiting sounds, library, pads). Recorded here so that it is checked again when Slint is updated | to run |
| E07-46 | e2e | Select a sound pad, "Load waveform from console", drag markers, zoom, "Cut the silence", change speed and loudness, hear the original and the result | waveform appears, markers move, the length shown updates, "Apply to the pad" sends one rendered sound | to run |
| E07-47 | e2e | Make an effects pad, change its type to a sound pad | the loss is explained, "Keep type" changes nothing, "Change type" works and "Undo type change" restores the pad | to run |
| E07-48 | e2e | Open each type in advanced mode | effects, mixer (five actions), MIDI, call and sync show only their own settings in plain words; values marked to be confirmed say so | to run |
| E07-49 | e2e | Sound library: add a folder, search, tag, favourite, hear, send to the selected pad | the list follows the search, tags and favourites survive a restart, the preview plays | to run |
| E07-50 | e2e | Export bank 1, import it into bank 3 from the "Board" menu | the preview lists added, replaced and emptied pads, the choice of bank and of emptying, then one session sends the sounds; Undo import restores bank 3 | to run |
| E07-51 | e2e | "Unused files on the console" | the list shows names and sizes, nothing is ticked, deleting asks once with the number of files, and only ticked files go | to run |
| E07-52 | e2e | `OPENCASTER_PADS_STATE=failed` | the failing sound shows its reason and a remedy, the others show done, Undo is offered | to run |

## Page hardware checks

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-60 | hardware | **care** Add eight sounds to an empty bank from the page, then play them from the console | one visit to transfer mode, eight pads named after the files, they play. Undo: the Undo button clears the eight pads | to run |
| E07-61 | hardware | Press pads on the page while a sound plays, and while the console is in transfer mode | the page plays and stops pads; during a transfer the pads say the controls are paused | to run |
| E07-62 | hardware | Change the type of a pad and undo | the console shows the new type, then the old pad with its settings | to run |
| E07-63 | hardware | **care** Move a pad across banks with the mouse, swap two pads, copy with Ctrl | the console follows each; the sounds play from their new folders | to run |
