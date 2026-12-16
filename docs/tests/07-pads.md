# Epic 7: pads and soundboard

The engine, then the Pads page built on it. Nothing here has been run yet.

Commands the page will use (worker `Command` and `Update::Batch`, `Update::Board`):
`Batch`, `PadOperation`, `ExportBoard`, `PreviewBoard`, `ImportBoard`; builders `list_unused_request`,
`delete_unused_request`, `copy_from_sd_request`.

## Unit and simulated-console tests

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-01 | unit | `cargo test -p openstentor-device --test pad_ops` | all pass: operations and inverses, typed options and writes, unused file listing, guarded deletion, hash reuse, verified and resumed copies, SD mode writes, batch pad creation, loudness parsing | to run |
| E07-02 | unit | `cargo test -p openstentor-device --test pads --test transfer` | still pass after the play mode labels moved (0 toggle, 1 hold, 2 one shot) | to run |
| E07-03 | unit | `cargo test -p openstentor transfers` | all pass: legacy single-file transfers still behave, a batch of three sounds uses one session, a failing item does not stop the others, a full console is refused before copying, unused files listed and only the confirmed ones deleted, the SD card refuses writes, copy out resumes, moving a sound pad and undoing it, effect pads copied without transfer mode, a board goes out and comes back into another bank with identical sounds reused | to run |
| E07-04 | unit | `cargo test -p openstentor --test library_board` | all pass: board file read back without personal data, preview, import plan, invalid or newer or tampered boards refused, library scan with cache, tags, favourites, search, cancel, preview pipeline, send item with loudness | to run |
| E07-05 | unit | `cargo test -p openstentor-device audio_cache` | pass, including the sounds rendered through the pipeline (speed then loudness) | to run |
| E07-08 | unit | `cargo test -p openstentor transfers::tests::im4_` | while the console records or holds a paused recording, no sound, speed, waveform, board, move, list of unused files nor copy from the card starts, with the reason in words; a recording started while files are prepared is not disturbed either | to run |
| E07-09 | unit | `cargo test -p openstentor --test trim_page im4_` | selecting a pad asks the console for nothing; only the button loads the waveform | to run |
| E07-68 | unit | `cargo test -p openstentor --test pads_page a_pad_that_changes_type` | the name and the colour stay, as the question before the change says | to run |
| E07-69 | unit | `cargo test -p openstentor --lib kept` | sounds copied before a change are deleted one by one after 30 days, or when the copies of a console take more than 500 MB; those the undo can still ask for stay; nothing the application did not put there is deleted | to run |
| E07-64 | unit | `cargo test -p openstentor im12_` and `cargo test -p openstentor-device --test pad_ops im12_` | swapping an effect pad with a sound, both ways, then undoing it, keeps its effects and those of the other effect pads, on a console that removes effects by itself a moment later | to run |
| E07-66 | unit | `cargo test -p openstentor im14_` and `cargo test -p openstentor-device --test pad_ops im14_` | before a pad with a sound is cleared, moved, replaced or changed in type, its sound is copied to this computer; the undo sends the copy again when the console no longer has the file and reuses the file otherwise; a pad whose sound could not be copied is left as it is | to run |
| E07-06 | static | `cargo clippy -p openstentor -p openstentor-device --all-targets` | no warning | to run |
| E07-07 | static | `just deny` | `zip` and `sha2` and their dependencies are allowed by the licence list | to run |

## Demo mode scenarios

Run with `XDG_CACHE_HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME` pointing to a scratch folder.

| Id | Kind | Check | Expected | Result |
|----|------|----------|----------|--------|
| E07-10 | e2e | Send three sound files to three empty pads in one go | one transfer mode visit, three pads named after the files, no leftover mode 2 | to run |
| E07-11 | e2e | Move a sound pad to another bank, then undo | the pad moves with its own copy of the file in the new folder, undo restores the old pad without a transfer | to run |
| E07-12 | e2e | Export bank 1 to an `.osboard`, import it into bank 3 | preview lists 8 pads (one replaced), pads and sounds identical after import | to run |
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
| E07-65 | hardware | **care** Note the settings of an effect pad (reverb on, its mix), swap it with a sound pad, then "Undo" | the effects are on the other pad, then back; the other effect pads are unchanged | to run |
| E07-67 | hardware | **care** On a throwaway pad: send a sound, clear the pad, look at its folder with "Unused files" (Under test), then "Undo" and play the pad | note whether the file is still in the folder after the clear: it decides whether the copy on the computer is needed; the pad plays after the undo in both cases | to run |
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
| E07-30 | unit | `cargo test -p openstentor --test pads_page` | all pass: pads press and select, banks follow the console, overviews count used pads, keys 1 to 8 and Enter, typed pads ask before a type change, effects settings listed | to run |
| E07-31 | unit | `cargo test -p openstentor --test transfer_page` | all pass: a path goes in one batch, eight waiting sounds fill a bank in order, progress per sound and a remedy on failure, undo of a clear | to run |
| E07-32 | unit | `cargo test -p openstentor --test trim_page` | all pass: markers, preview with loudness, apply goes through one batch that renders again from the original | to run |
| E07-33 | unit | `cargo test -p openstentor pages::pads` | all pass: typed rows write nothing when given back their own value, drops become move, swap, copy or send, free slots, picker arguments, preview wording, remedies, progress | to run |
| E07-34 | unit | `cargo test -p openstentor pages::trim` | all pass, including finding the silence, snapping to a quiet column and the four sets of waveform bars | to run |

## Page scenarios in demo mode

Run in demo mode; `OPENSTENTOR_PADS_STATE` takes `library`, `tray`, `send`, `session`, `failed`, `import`, `unused`, `type` or `fetch`, and `OPENSTENTOR_PADS_SOUNDS` the folder of the `send1.wav` to `send8.wav` test sounds.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-40 | e2e | `--page pads` at 1280x800 and 900x600, at 125 % scale, simple and advanced | the pads look like the console's lit keys in a printed frame, two columns numbered column by column in the real colours, the banks under them with a ring on the open one and a green lamp on the console's, no sideways scroll, nothing cut with ordinary names; the right column holds, in this order, key, name, waveform in black glass, Play, behaviour, knobs, type, replace, library | to run |
| E07-41 | e2e | Press a pad, right click a pad | the pad plays and its bar moves; the menu offers play, edit, replace sound, duplicate, move to bank, clear | to run |
| E07-42 | e2e | Keys 1 to 8, arrows, Enter, Delete, Ctrl+Z | selects, moves in the grid, plays, asks to clear, undoes | to run |
| E07-43 | e2e | `OPENSTENTOR_PADS_STATE=tray`, then "Send to bank 2" | eight sounds fill bank 2 as one session: one panel, a line per sound, the notice about the console's controls | to run |
| E07-44 | e2e | Drag a pad onto an empty pad, a full pad (swap), a bank chip, with Ctrl | move, swap, move to the first free pad of the bank, copy; each answers with an Undo | to run |
| E07-45 | e2e | Drop files from the file manager on the window | nothing happens and nothing breaks: the winit backend of Slint 1.18.1 does not receive files dropped from other programs, so the window only accepts drops from inside (waiting sounds, library, pads). Recorded here so that it is checked again when Slint is updated | to run |
| E07-46 | e2e | Select a sound pad, "Load waveform from console", drag the white flags and the two dots, zoom, "Cut the silence", change speed and loudness, hear the original and the result | the waveform appears as bars in the colour of the pad (grey outside start and stop), the nearest handle is ringed before it is grabbed and a plate gives its time while it moves, zoom keeps the bars at the same width, the speed change brings "Hear the original", "Hear the result" and "Apply to the pad" in place of the zoom keys and "Cut the silence", and Apply sends one rendered sound | to run |
| E07-47 | e2e | Make an effects pad, change its type to a sound pad | the loss is explained, "Keep type" changes nothing, "Change type" works and "Undo type change" restores the pad | to run |
| E07-48 | e2e | Open each type in advanced mode | effects, mixer (five actions), MIDI, call and sync show only their own settings in plain words; values marked to be confirmed say so | to run |
| E07-49 | e2e | Sound library: add a folder, search, tag, favourite, hear, send to the selected pad | the list follows the search, tags and favourites survive a restart, the preview plays | to run |
| E07-50 | e2e | Export bank 1, import it into bank 3 from the "Board" menu | the preview lists added, replaced and emptied pads, the choice of bank and of emptying, then one session sends the sounds; Undo import restores bank 3 | to run |
| E07-51 | e2e | "Unused files on the console" | the list shows names and sizes, nothing is ticked, deleting asks once with the number of files, and only ticked files go | to run |
| E07-52 | e2e | `OPENSTENTOR_PADS_STATE=failed` | the failing sound shows its reason and a remedy, the others show done, Undo is offered | to run |
| E07-53 | e2e | Press the key before the pad name, pick a colour; press the name, type another one, Enter, then Escape in a new rename | the colour sheet opens under the title and closes on a pick, on Escape or outside; the pad and its key take the new colour; the rename changes the name, Escape keeps it | to run |
| E07-54 | e2e | Select a sound pad, press the waveform, Up and Down, Left and Right, Shift with Left | a ring shows the chosen handle; Up and Down choose start, fade in, fade out, stop; the arrows move it by 1 % (0.1 % with Shift) and send the envelope each time | to run |
| E07-55 | e2e | `OPENSTENTOR_PADS_STATE=library` at 1280x800 and 900x600 | the library takes the right column with a back arrow in the title, search and tags on black glass, a grey plate on the chosen sound, "Send to pad" is the white key; Escape goes back to the pad | to run |
| E07-56 | e2e | `OPENSTENTOR_PADS_STATE=tray` and `session` at 900x600 | the waiting sounds sit on a strip of black glass along the bottom, the pads shrink to make room and stay readable, the transfer panel stays above the strip and nothing overlaps | to run |
| E07-57 | e2e | Select an empty pad, an effects pad, a mixer pad, a MIDI, a call and a sync pad | an empty pad offers "Add a sound", "From the library" and the six types; the others show their own settings under a title and the type bar, all reachable by keyboard | to run |
| E07-58 | e2e | Duo or `--demo duo`: `--page pads` at 1280x800 | six pads a bank, two columns of three at the same size as on a Pro II, banks drawn with six squares, the printed frame shorter | to run |

## Page hardware checks

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-60 | hardware | **care** Add eight sounds to an empty bank from the page, then play them from the console | one visit to transfer mode, eight pads named after the files, they play. Undo: the Undo button clears the eight pads | to run |
| E07-61 | hardware | Press pads on the page while a sound plays, and while the console is in transfer mode | the page plays and stops pads; during a transfer the pads say the controls are paused | to run |
| E07-62 | hardware | Change the type of a pad and undo | the console shows the new type, then the old pad with its settings | to run |
| E07-63 | hardware | **care** Move a pad across banks with the mouse, swap two pads, copy with Ctrl | the console follows each; the sounds play from their new folders | to run |

## Saving the sounds of the pads to this computer

The key "Save sound" next to the title of a sound pad (a key with a download sign in a small window), "Whole sound"
or "Cut at its limits"; "Save the sounds to this computer" in the Board menu for a bank or the whole board;
`openstentor pad save BANK PAD [--cut] [--output DIR]`. Default folder: `Music/OpenStentor/Pad sounds`.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-90 | unit | `cargo test -p openstentor-device audio::tests::a_cut` | the cut is the frames between the limits and nothing else: 0.11 to 0.60 of 203504 frames gives frames 22385 to 122102 (99717 frames), an odd length is padded to an even chunk, the rate, channels and depth are kept (mono 16 bits, stereo 24 bits, float), a cut with no frame is refused before anything is written | to run |
| E07-91 | unit | `cargo test -p openstentor pad_save` | names are cleaned for every system and get " (cut)", a second save is numbered and the first file stays, a sound whose pad changed on the console since its copy was read is refused with the reason, a bank takes its sounds only and names unnamed pads by place, a cut whose limits are at one place leaves no empty file, the music folder is read from the user directories | to run |
| E07-92 | unit | `cargo test -p openstentor transfers::tests::saving_` | one visit to transfer mode reads every sound this computer does not hold, a copy already here is used without touching the console, a save is refused with the reason while the console records, nothing is written then | to run |
| E07-93 | unit | `cargo test -p openstentor --test transfer_page the_save_keys` and `cargo test -p openstentor --test transfer_page a_sound_pad_offers` | the keys ask the session for the pad, the bank or the board and whether to cut, a second save waits for the first, the message names the file and offers "Open folder", a refusal says why | to run |
| E07-94 | unit | `cargo test -p openstentor cli::tests::pads_banks_recorder_and_shows` | `pad save BANK PAD [--cut] [--output DIR]` is read, a missing pad number is a usage error | to run |
| E07-95 | e2e | `openstentor --demo --page pads`, choose a sound pad, "Save sound", "Cut at its limits", choose a folder, press "Open folder" in the message. In both themes, at 900x600 and 1280x800, in Simple and in Advanced, with the keyboard only | the key is reachable and named, the menu says in one line that fades, gain and speed are not applied and that reading the sound pauses the console when this computer has no copy, the file "NAME (cut).wav" is in the folder, nothing is cut or hidden at any size | to run |
| E07-96 | e2e | `openstentor --demo --page pads`, "Board", "Save the sounds to this computer", "This bank", "Whole", then "The whole board", "Cut" | one visit to transfer mode for every sound that has no copy, the progress panel counts them, the message tells how many were saved, none are replaced when it is done twice | to run |
| E07-97 | e2e | `openstentor --demo pad save 1 1 --cut --output DIR` with the application open, then with it closed | open: the path of the file is printed, "(cut)" is in its name. Closed: the command says that the application is needed and why | to run |
| E07-98 | hardware | **care** On a pad whose sound was never loaded, "Save sound", "Whole sound", then "Cut at its limits" after setting its limits on the page | the console's controls pause for a few seconds once, the whole file is the file of the pad (same size, plays the same), the cut starts and ends where the two white flags are and has (stop minus start) times the length in frames, in the same format. The pad itself is not changed | to run |
| E07-99 | hardware | Start a recording, then ask to save a sound that is not on this computer, then one that is | the first is refused with "Stop the recording first" and nothing is written; the second is saved without touching the console | to run |

