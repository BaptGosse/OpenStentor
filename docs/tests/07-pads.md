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


## Recording a sound for a pad

The "Record" key beside "Add sounds" on an empty pad or a sound pad opens a panel in place of the waveform of the pad.
The computer records what the console already sends over USB (the main mix, one channel, or on Linux the sound of the
computer); nothing reaches the console before the key "Put on pad N". The console's own pad recorder
(`padRecordStateRequest`) is never written. Ten minutes at most. `OPENSTENTOR_PADS_STATE=record`, `recording` or
`recorded` in demo mode opens the panel, starts a take, or stops one.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-100 | unit | `cargo test -p openstentor pages::pads::record` | the sources are the main mix, each channel by the name and colour the console gives it, and the computer; a mono input is recorded as stereo; a console that sends only its main mix says to turn on the multitrack output; without the console every line says why and the computer stays available; the meter reads the track only; the waveform grows bar by bar then shrinks to fit; a name becomes a file the console accepts; a cut is a 48 kHz 24-bit stereo file of the part between the markers; a take is removed file by file; a recording is found again until its pad has it, two of the same name do not replace each other, and one that is thrown away leaves nothing | to run |
| E07-101 | unit | `cargo test -p openstentor capture::tests` | the recorder keeps one column of peaks every 100 ms of the track it meters, the capture of the main mix is found when the console sends nothing else, the computer is recorded from the monitor of its output, a take can begin in silence | to run |
| E07-102 | unit | `cargo test -p openstentor --test pad_record_page` | the panel lists eleven sources on a 20-channel console and one unavailable line with the reason on a stereo one; a take is recorded, its silences proposed, cut, named and sent to the pad in one batch as a console-format file; nothing is sent while recording or before the last key; a pad that does not exist gets nothing; a recording whose transfer is refused, cancelled or loses the console waits again with its file, the next one of the same name leaves it alone, and forgetting it asks first; no write of `padRecordStateRequest` | to run |
| E07-103 | e2e | `openstentor --demo --page pads`, select an empty pad, "Record" | the key sits beside "Add sounds" with the room of nine languages (icon only when compact); the panel replaces the waveform with a back arrow and "Record a sound" in the title; the list names every source with its colour, the chosen one has a ring; the meter moves; Space starts | to run |
| E07-104 | e2e | `OPENSTENTOR_PADS_STATE=recording` at 1280x800 and 900x600, both themes | one large round red key showing a square, the time, the time left, the level meter and the waveform growing on black glass; nothing is cut off | to run |
| E07-105 | e2e | `OPENSTENTOR_PADS_STATE=recorded`, then drag the flags, "Cut the silences", "Keep it all", "Listen", change the name | the silence at the start is proposed, the two flags cut the start and the end, the text says from where to where, Listen plays only the kept part, "Put on pad N" is the white key | to run |
| E07-106 | e2e | `--demo`, with `--language de`, `ru` and `zh`, at 900x600 | every text of the panel is translated, none is cut off, the key beside "Add sounds" still fits | to run |
| E07-107 | e2e | Record on a sound pad, "Put on pad N" | a question warns that the sound is replaced and that this cannot be undone before anything is sent; after it the usual sending panel appears, without an undo | to run |
| E07-108 | e2e | In the panel, press "Throw away", the back arrow and Escape once a take exists | a question comes first each time; "Record again" goes back to the list with the same source | to run |
| E07-109 | e2e | On Windows or macOS (or with the capture not available) | the Record key is disabled and its tip says that recording needs PipeWire and that the file can be added with "Add sounds" | to run |
| E07-110 | hardware | **care** Record the main mix of the console for ten seconds while music plays on its Music channel, cut, name, "Put on pad N" on an empty pad, then play the pad | the console's controls pause for a few seconds once; the pad is named after the recording and plays what was recorded without the silence cut at the ends. | to run |
| E07-111 | hardware | With the multitrack output off, open the panel; turn it on in the Mixes page, press "Look again" | the first time the line for one microphone is unavailable and says to turn the multitrack output on; after "Look again" each microphone and channel is listed by name and colour and the meter follows the one chosen | to run |
| E07-112 | hardware | Record "Sound of this computer" while a video plays on the computer | the meter moves, the take holds what the computer played, and the pad gets it | to run |
| E07-113 | hardware | Unplug the USB cable while the panel is open, then while recording | the meter stops and the panel says the sound stopped arriving; a recording in progress ends with what was recorded kept | to run |
| E07-114 | hardware | Record for more than ten minutes | the recording stops at ten minutes with a message, what was recorded is kept and can be cut and sent | to run |
| E07-115 | hardware | Start a recording on the console, then "Put on pad N"; stop it and send the sound from the waiting sounds. Again with the USB cable unplugged while the sound is copied, then with OpenStentor closed while it is copied and opened again | each time the sound is among the waiting sounds with its name, and "Send to bank" puts it on a pad; once it is on the pad it does not come back at the next start | to run |
| E07-116 | hardware | Press a sound pad of the console and let it play, with `openstentor state` or the Console page open | `padActive` becomes true; note whether `padProgress` goes from 0 to 1 while the sound plays and returns to 0 at its end. The bar of the pad follows it. If the value stays at 0, the bar stays empty and the row "Pad playback progress" of the parity page must say so | to run |
| E07-117 | e2e | `openstentor --demo --page pads`, press a sound pad and look at its foot, light and dark | a track runs along the foot of the pad and a bar fills it for the three seconds of the simulated sound, in the colour of the lettering; the same on the Console page | to run |
| E07-118 | e2e | `openstentor --demo --page pads`, select an effect pad, Under test off, then switch on "Reverb size and robot voice" in Settings | simple mode shows Size (1 to 5) under the reverb Amount, Robot type (Type 1 to 3) under Robot, and "Robot level" with a percentage and "shown only"; with Under test off the two choices are grayed with the sentence "Not proven on a real console yet…" fully readable, wrapped, at 900x600; with it on they answer; the robot level row does not answer | to run |
| E07-119 | unit | `cargo test -p openstentor-device --test pad_ops` and `cargo test -p openstentor pages::pads::options` | the size and the voice are written as `reverbModel` (0, 0.2 to 0.8) and `robotMix` (0, 1/3, 2/3), one property each, nothing when the value is the same, positions clamped; the robot level is read and the pad editor never writes it; both rows are the only ones marked under test | to run |
| E07-120 | hardware | **care** Under test on, on one effect pad you do not mind changing, aimed at a microphone with the headphones down: reverb on, step through the five sizes, then robot on and through the three types | `reverbModel` = 0, 0.2, 0.4, 0.6, 0.8 and `robotMix` = 0, 0.333, 0.667 on the pad; note what each size and each type sounds like and what the console screen calls them, then put the pad back and undo | to run |
| E07-121 | hardware | on the console, move the robot level of the pad | note `robotLevel` and what it does; until then the pad editor shows it and never changes it (copying, moving, swapping and importing carry its value along) | to run |

The editor of a MIDI trigger pad and what the pad does on this computer: a sound, a shortcut, a command or an action of OpenStentor. The choice is a binding of Settings, MIDI bindings. Nothing here has been run.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E07-122 | unit | `cargo test -p openstentor chord::` | a shortcut is read whatever the case or the order of its modifiers; `Ctrl++` has the plus as its key; wrong words say what is wrong; the key symbols follow the X11 tables, F1 to F24 included; what the interface hears (a letter with Shift, F5, Space, Backtab, Page Up) becomes a shortcut and a modifier alone does not; a shortcut written and read again is the same | to run |
| E07-123 | unit | `cargo test -p openstentor pages::pad_actions` | the usual message of a pad is a controller numbered like the pad on channel 1; the trigger of a binding made for a pad answers what the pad sends, press or release, note or controller; two pads with the same message are found, so is one that sends what the record key sends, and the free number is not sent by another pad on that note or channel, nor by the record key; the editor builds a sound, a shortcut, a command and an action of OpenStentor, refuses a wrong shortcut or number, keeps an action it cannot show and the arguments that have spaces; applying creates, changes (keeping the name) or removes the binding of the pad and never one made for any channel, any value or, with several consoles, any console; a choice that lacks something leaves what the pad does; a binding follows the message of its pad unless another pad or another binding has to do with the old or the new one; what a release still runs is found; an output that is gone stays in the list under its name | to run |
| E07-124 | unit | `cargo test -p openstentor api::sounds` | a sound reads from JSON with its defaults (volume 100, toggle, usual output); the same file on another output is another sound; a toggle starts then stops, a one shot starts again from the start, a hold stops on release and only on release; two sounds play together and stop together; a converted sound is never found half written and a conversion that fails leaves nothing; a file that cannot be read is named in the error | to run |
| E07-125 | unit | `cargo test -p openstentor api::midi` | a note off ends the press of a note on, any value but the one of the press ends the press of a controller, and only 0 when the binding waits for any value; bindings with a sound, a shortcut and `stop_sounds` read from JSON, are written back identically and keep their defaults | to run |
| E07-126 | unit | `cargo test -p openstentor pages::midi_bindings` | the sound and the shortcut of a pad are listed as "Play horn.wav" and "Press Ctrl+Shift+M" and are kept as they are by the editor of Settings; "Stop all sounds of this computer" can be chosen and the program stays at the same place of the list; arguments with spaces, quotes or nothing in them are the same once written in the field and read again | to run |
| E07-127 | e2e | `openstentor --demo --page pads`, select the MIDI trigger pad of the demonstration, light and dark, 1280x800 and 900x600 | the first section, above the message rows, is "On this computer" and says what the pad sends; its choice shows Nothing; choosing Play a sound shows the Sound key, the output, the note about the computer and the console, the volume, Toggle, One shot and Hold with their sentence, Play and Stop all sounds; every text is at least 13 px, wraps and nothing is cut off; in the demonstration Play, Stop all sounds and Allow pressing keys are grayed and nothing is played, pressed or asked | to run |
| E07-128 | e2e | same pad, "Choose a sound…", pick a sound in the library, then look at Settings, MIDI bindings | the library opens with the sentence "Choose the sound this pad plays on the computer." and a key "Play this sound from the computer"; after it the pad shows the file name; Settings lists "Play <file>" with the message of the pad; "Run the bindings" is as it was, and while it is off the pad says in orange that it does nothing on the computer, with a key "Run the bindings" that turns it on; deleting the line in Settings empties the choice on the pad; a folder added in the library for this sound is still there after a restart | to run |
| E07-129 | e2e | same pad, choose Press a keyboard shortcut, then Run a command, then Do an action of OpenStentor | the first says what the desktop does (or that this one does not let an application press keys), the second shows the program and its arguments with the sentence about the shell, the third the list of actions with its numbers; a binding appears in Settings only when the choice is complete, until then the pad keeps what it did and says "Until then, this pad still does this: …", and the sentence "This only works while OpenStentor is running." with the key "Keep running in the background" is under each choice, the key opening Settings on that switch | to run |
| E07-130 | e2e | `--demo`, set two trigger pads to the same note and channel in advanced mode | both pads say "Pad N of bank M sends the same message." in orange with a key "Use number K"; the key writes the own message and the number of that pad and the warning goes | to run |
| E07-131 | e2e | `--demo --language de`, `ru` and `zh`, 900x600 | every text of the section is translated and none is cut off | to run |
| E07-132 | hardware | Set a pad of the real console to a MIDI trigger (note, own message), choose "Play a sound" with a sound of the library, the usual output, Toggle, and press the pad with OpenStentor open | the sound plays on the computer's usual output; a second press stops it; the pad does nothing else on the console | to run |
| E07-133 | hardware | Same pad: One shot, press it twice quickly; then Hold with Sends set to Both, hold it and let go; then two pads with two sounds at once, then the key "Stop all sounds" | One shot starts again from the start; Hold plays only while the pad is down; the two sounds are heard together; the key stops everything. Note whether a hold with Sends on press only plays to the end | to run |
| E07-134 | hardware | Choose a channel of the console in "Plays on" (Game, say) and press the pad while the stream or the recording runs | the sound is on that channel of the console, follows its fader and is in the main mix and the recording; with the fader down it is not heard in the mix; with the volume at 30 % it is quieter | to run |
| E07-135 | hardware | Press a pad bound to a sound that is an MP3, then press it again | the first press may wait a second while the sound is converted (the editor converts it when it is chosen), the second starts at once | to run |
| E07-136 | hardware | On GNOME under Wayland: choose Press a keyboard shortcut, "Allow pressing keys", answer the dialog, record Ctrl+Shift+M, then focus a text editor that reacts to it and press the pad | the desktop asks once, the button turns into the recorder, the pad presses the shortcut in the program that has the focus; quit OpenStentor, start it again, press the pad: no dialog and it still works; refuse the dialog: the page says it was not allowed and nothing is pressed; leave the dialog open a minute: the window stays alive, another trigger pad opens at once, and the pads pressed meanwhile press nothing, neither then nor after the answer | to run |
| E07-137 | hardware | On KDE Plasma 6, the same; then on a desktop without the portal, and on Windows and macOS | KDE behaves as GNOME; the others say in words that they cannot press keys and offer nothing to allow | to run |
| E07-138 | hardware | Revoke the permission in the settings of the desktop, then press the pad | the desktop asks at most once, at the first press; refused, or left for 20 seconds, nothing is pressed, the next presses open nothing and the editor offers "Allow pressing keys" again; `ls -l ~/.local/state/openstentor/keyboard-token` shows `-rw-------` while it is allowed | to run |
| E07-139 | hardware | Choose Run a command with `notify-send` and `Hello`, press the pad; then Do an action with Drop a marker while recording | the notification shows; the marker is dropped on the console's recorder; neither needs a window of OpenStentor in front | to run |
| E07-140 | hardware | Close the window with Keep running in the background on, press a bound pad; then quit OpenStentor and press it | the sound plays with the window closed; with the application quit nothing happens | to run |
| E07-141 | hardware | **care** Two pads of the real console on the same default message; open one of them, press "Use number K" | the pad gets its own message (note or controller number K on its channel) through `padTriggerCustom` and `padTriggerControl`; its binding is not carried over, the other pad keeps it, and the page says "This stays on the message the pad sent before" with a key "Remove it"; to undo, turn "Own message" off on that pad | to run |
| E07-142 | hardware | Make a binding in Settings, MIDI bindings, with Learn on a pad (note on, any velocity), then open that pad | the pad's editor shows the binding of the settings; editing it there changes the same line in Settings; set the line to "Any channel": the pad shows Nothing and lists it under "This pad also does this", with a key that opens Settings, and choosing Nothing does not remove it | to run |
| E07-143 | unit | `cargo test -p openstentor --test pad_computer_page` | a command, then a sound chosen on a pad become one binding of the settings, found by the message of the pad (a note on its own channel, or the usual controller), changed and not doubled when edited again, removed by "Nothing" with an undo on the page and in the settings; the bindings are only switched on by the key of the pad, which says how many others will run; folders added meanwhile stay in the file; nothing changes until the choice is complete, and an undo in the settings wins over a choice that was begun; a command typed without Enter goes to the pad it was typed for; a binding made in the settings, with its name and its console, is what the pad shows and edits, and one for any channel is listed and left alone; an action follows the message of its pad or the page says where it stayed, with a way to remove it; two pads with the same message are told and offered a free number; a pad that is not a trigger pad changes nothing | to run |
| E07-144 | unit | `cargo test -p openstentor board::tests` | a board whose effect pad holds a value outside its range (a reverb size of 40, a robot level of 3, 30 semitones down) or of another type is imported with the default of that property and lists it among the ignored properties; values inside the range are kept | to run |
| E07-171 | e2e | `--demo --page pads`, the MIDI trigger pad, Run a command, `notify-send` and `-t 10 "Fader at the top"`, then press another pad without Enter; come back; then go to Settings without Enter after a change | the command is kept in both cases with its quotes, and Settings lists it | to run |
| E07-172 | e2e | `OPENSTENTOR_PADS_STATE=selected OPENSTENTOR_SELECT_PAD=N --demo --page pads` with the preferences of the demonstration holding a binding for the pad, one for any channel, and `midi_enabled` off; light and dark, 1280x800 and 900x600 | under "Do this", in this order: the sentence that the bindings are off with its key, then each other binding with its message and its key; orange stays legible on the light theme, every text wraps and nothing is cut off | to run |
| E07-173 | e2e | same pad with a binding, choose Nothing, then "Undo"; choose Nothing again and go to another pad and back | "Removed from this pad: …" with "Undo" under the choice; the undo brings back the line, its name and its choice on the pad, and the list shows what the pad does; the same undo is in Settings | to run |
| E07-174 | hardware | Hold, Sends on Both, "Value when released" at 10: hold the pad and let go; then hold it and unplug the console | the sound stops when the pad is let go, and within a second when the console goes away | to run |
| E07-175 | hardware | Change Sends from When released to Both, then the number, the channel and the type of the message of a pad that plays a sound, one at a time, and press the pad after each | the sound plays once at each press, never at the release, and Settings shows the new message on the same line | to run |
| E07-176 | hardware | Press a pad bound to a long MP3 that was never played, and again while it is converted; quit OpenStentor during a conversion and press it after the next start | the sound is whole each time, never cut in the middle | to run |
