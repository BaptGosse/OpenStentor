# Epic 8: Recordings

Rendering for the e2e lines: `openstentor --demo --page recordings --size WxH --screenshot FILE.png`, plus
`--advanced`. Set `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_CACHE_HOME` to an empty folder first.
The demo console has a card with three recordings: stereo mixes, and tracks in a `Multitrack` folder for
recording 2, as real short WAV files made when the demo starts.

## Tasks

| Task | Actions | How |
|------|---------|-----|
| Start a recording and be sure it runs | 1 | record key; the time runs, the lamp is red, "Recording" is written, silence is reported after 10 s |
| Find yesterday's recording and listen | 2 | recordings, play on the line; its position reads `00:12 of 03:45` |
| Bring files to the computer, sure they are good | 3 | tick, "Copy to this computer", "Copy N recordings"; each file is checked by size and SHA-256 |
| Know how long I can still record | 0 | "Room" under the recorder, warning under 30 min and 5 min |
| Record on the computer | 3 | "On this computer", main mix or every channel, "Record" |

## Unit tests

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-01 | unit | `cargo test -p openstentor-device sdcard` | only a USB disk with identity 05e3:0764 is a candidate; an unmounted disk is mounted only when labelled RodeCaster; mounting is `ro`; a card the desktop mounted for writing is mounted again read-only, unless another program uses it; the card is released whoever mounted it, also when it is mounted during the release, and an error says when it stays mounted; the card is recognised by its `RODECaster` folder; the USB identity is read from sysfs | to run |
| E08-02 | unit | `cargo test -p openstentor-device wavwriter` | file valid from creation, header kept up to date, a stale header repaired to whole frames, samples clip, headers for 20 channels | to run |
| E08-03 | unit | `cargo test -p openstentor-device recfiles` | tracks found with the mix first, the files of a long recording (`Main mix part 2.wav`) joined in one track in the order of their numbers, the rate and the container each encoder takes, names safe on any file system, existing names never reused, formats follow ffmpeg encoders, WAV copied without ffmpeg, FLAC conversion when ffmpeg is installed | to run |
| E08-04 | unit | `cargo test -p openstentor-device recordings` | recording options read and written in their stored type, a card lent to the computer is detected | to run |
| E08-05 | unit | `cargo test -p openstentor copies` | readable names, copies recognised even in a renamed folder, names taken are never reused, interrupted copy continues, speed and time left, session follows a batch, notes written, settings round trip | to run |
| E08-06 | unit | `cargo test -p openstentor local` | local list newest first, crash recovery spares the recording in progress and repairs every file of a long one, the file that holds a moment is found, a file of another length does not share the cuts of the mix, raw playback command, playback from a position, waveform path, exports never overwrite | to run |
| E08-07 | unit | `cargo test -p openstentor capture` | tracks planned from the capture, pw-record command does not move other streams, files valid while recording and after stop, lost source ends cleanly, time left stops at the reserve | to run |
| E08-08 | unit | `cargo test -p openstentor pages::files` | warnings (no card, lent card, little room, silence, disk full, source lost), key help follows the record key setting, positions, export summaries | to run |
| E08-09 | unit | `cargo test -p openstentor transfers::tests::a_folder_copy` | folder copy keeps identical files, refuses different ones, never writes to the card, refuses paths that leave the volume | to run |
| E08-10 | unit | `cargo test -p openstentor --test all recordings_copy::` | demo card copied with checks, nothing changed on the card, card given back, copy recognised next time, cancel then finish | to run |
| E08-11 | unit | `cargo test -p openstentor --test all recordings_page::` | list, room left, record, seconds of the recording, marker, no card, console playback, copy needs a tick, deletion explained and not offered, silence warning; play, pause, resume and stop; the bar and the 10 s keys off until allowed; deleting after a question, one recording at a time | to run |
| E08-13 | unit | `cargo test -p openstentor pages::recordings` | the waveform is drawn as 110 bars, each as high as the loudest sample it covers, silence still shows as a dot, a file of one column still draws; the order of the thirteen colours is the one of the Voice | to run |
| E08-14 | unit | `cargo test -p openstentor --test all connection::bl1_` | a card mounted by the desktop is unmounted before the console takes it back: after the application was killed, and when the copy is cancelled before it began; a card in use is not withdrawn and the user is asked | to run |
| E08-15 | unit | `cargo test -p openstentor-device --test simulator im5_` | "Pause" pauses and never stops, whatever the record key of the console is set to do; nothing is asked without storage | to run |
| E08-16 | unit | `cargo test -p openstentor-device cardcare` | the health line says free room, file system and "healthy" with what the computer read, "no problem reported" with what the console says alone; a card not ejected properly, with errors, write-protected, of another size, almost full or unreadable gets its warning and what to do; the dirty and error flags are read where FAT12/16, FAT32 and exFAT keep them; `lsblk` is read in both of its styles; a partition is found on its whole disk; the busy answers of udisks and `diskutil` are recognised and the programs holding the card are named once | to run |
| E08-17 | unit | `cargo test -p openstentor-device sdcard::tests::ejecting sdcard::tests::a_card_a_program sdcard::tests::nothing_is_ejected` | ejecting unmounts the card then switches its disk off; a card a program holds is not switched off and the program is named; no card is an error and nothing is switched off | to run |
| E08-12 | static | `cargo clippy -p openstentor -p openstentor-device --all-targets` | no warning | to run |

## Demo mode scenarios

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-20 | e2e | Recordings, tick two recordings, "Copy 2 to this computer" | the page becomes the copy: the record key shows the progress in white bars and a percentage, each recording has its bar and its state, speed and time left, then green bars, the summary, "Open folder" and "Done" | to run |
| E08-21 | e2e | Copy again the same two | rows read "Already on this computer", the button says "Nothing to copy" | to run |
| E08-22 | e2e | Copy, cancel in the middle, copy again | what was copied stays, the second run continues | to run |
| E08-23 | e2e | Change the folder, quit, start again | the folder is remembered | to run |
| E08-24 | e2e | "On this computer", pick a recording | waveform drawn, tracks listed (recording 2 has three), play, click the waveform to seek, position moves | to run |
| E08-25 | e2e | Tick two tracks, format FLAC or MP3, "Export" | files in the Exports folder named after the recording and the track (a recording that gives one file is named after the recording alone); a second export gets `(2)` names | to run |
| E08-26 | e2e | "Every channel", "Record", wait, "Stop" | a folder with ten WAV files, listed with its duration | to run |
| E08-27 | e2e | Record on the console in the demo, advanced mode | multitrack, bypass and record key choices shown; bypass disabled unless pre-fader | to run |
| E08-28 | e2e | Open the recordings of the console | the sentence "Deleting cannot be undone." stands under the list, with the advice to copy first as its tooltip; each recording has a delete key that asks a question naming it; the player strip has its bar and its 10 s keys | to run |
| E08-29 | e2e | 900x600 and 1280x800, simple and advanced | no sideways scroll, nothing cut | to run |
| E08-30 | e2e | Record on the console in the demo for 12 s, pause, resume, stop | the time is inside the record key, 12 bars are lit from the top in red, orange while paused, none lit at rest; the long bars mark 15, 30 and 45 s; the title says Recording, Paused, Ready | to run |
| E08-31 | e2e | Copy two recordings, press Cancel half-way | the ring stops on its bars with "Stopped", what was copied stays, the title says "Copy stopped", Done goes back to the list | to run |
| E08-32 | e2e | "On this computer", open a recording, press and drag in the sound, release | the waveform is in the thirteen colours of the Voice, the part not played is veiled, the head follows the pointer and the sound starts where it is released | to run |
| E08-33 | e2e | "On this computer" at 900x600 | the shelf is behind the title; pressing the title opens it, choosing a recording closes it; the tracks are in one column | to run |
| E08-34 | e2e | Keyboard only on the Recordings page | the record key works by holding Space or Enter (a long press stops), each tick, play key and track is reached and says its name and state | to run |

## Hardware

Read the notes first: **care** marks what lends the card to the computer.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-40 | hardware | **care** With a card in the console, copy one short recording | the console shows its transfer screen, the card appears on the computer as `RodeCaster`, the copy is verified, the console comes back to normal; undo: unplug the cable if it stays in transfer mode | to run |
| E08-41 | hardware | Plug another USB card reader and a USB disk, copy again | only the console's card is read; the other disks are not mounted nor listed | to run |
| E08-42 | hardware | Copy with the card removed from the console | an error says there is no card, the console is not left in transfer mode | to run |
| E08-43 | hardware | Copy a long recording, unplug the cable halfway, plug it back, copy again | the second copy continues the first and ends verified | to run |
| E08-44 | hardware | Record with the console, press the marker, then stop | list shows the new recording; the marker request is accepted by the console | to run |
| E08-45 | hardware | Record on the computer from USB, once with the console sending the main mix and once multitrack | the files play; with multitrack every channel has its own file | to run |
| E08-46 | hardware | Record on the computer and pull the USB cable | the recording ends, a message says so, the files play | to run |
| E08-47 | hardware | Change multitrack mode, bypass and record key in advanced mode, then check on the console's screen | the console shows the same setting | to run |
| E08-48 | hardware | Play a recording from the page while the console is idle, press its key again, again, then "Stop playing" | it plays on the console; the key pauses it (the console shows the pause and the position stays), then resumes from the same moment; Stop unloads it; at the end of the file the player goes back to stopped by itself | to run |
| E08-49 | hardware | **care** With a desktop that mounts disks by itself, copy a recording and run `findmnt -S LABEL=RodeCaster -o OPTIONS` during the copy | the options start with `ro`; the copy ends verified and the card disappears from the desktop before the console comes back | to run |
| E08-50 | hardware | **care** Start a copy and cancel it as soon as the console shows its transfer screen | the card is not left mounted, the desktop shows no error about a disk that was removed, the console comes back | to run |
| E08-51 | hardware | **care** Open a terminal in the folder of the card during a copy and let the copy end | the console keeps lending the card and OpenStentor asks; close the terminal, "Give it back to the console": the card is unmounted, then the console comes back | to run |
| E08-52 | hardware | with the record key set so that a short press stops ("What the record key does" in advanced mode), start a throwaway recording, press F12 twice, then Stop | F12 pauses then resumes, the recording goes on after it, Stop ends it; do it again with the other setting | to run |
| E08-53 | hardware | **care** Copy a multitrack recording that takes more than 15 minutes | it goes on to the end and is verified; a copy that stops moving is cancelled after 15 minutes | to run |

### Card health and eject

Pictures of the page in the demo console are enough for the line; the eject needs a real console and card.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-130 | e2e | Recordings in the demo console, card in place | one line above the recordings reads "Card: N GB free of M GB, no problem reported", with the information icon, no eject key | to run |
| E08-131 | hardware | **care** Linux: lend the card from the console's screen (transfer, SD card), open Recordings | the line gains the file system ("exFAT") and "healthy"; "Eject the card" is offered | to run |
| E08-132 | hardware | **care** Linux: press "Eject the card" with nothing using the card | the card disappears from the file manager, `lsblk` no longer lists the reader, the console comes back to normal and a message says it was ejected safely; the console reads the card again | to run |
| E08-133 | hardware | **care** Linux: open a terminal in the card's folder (or play a recording from it), then press "Eject the card" | nothing changes, the message names the program ("vlc", "bash"); close it, press again: ejected | to run |
| E08-134 | hardware | **care** Start a copy: is "Eject the card" absent, and does the command refuse (send it from the automation or retry quickly) | no key during the copy; a copy that runs is never interrupted by an eject | to run |
| E08-135 | hardware | **care** After E08-72 the console's other USB functions | the console's audio and control are still there: powering off the card reader did not drop the console | to run |
| E08-136 | hardware | **care** macOS: lend the card, "Eject the card"; then again with a Finder window open on it | the first ejects and gives it back; the second says what holds it | to run |
| E08-137 | hardware | **care** Windows: lend the card, "Eject the card"; then again with a file of the card open in a player | the first ejects and gives it back, with no extra dialog; the second says a program uses the card | to run |
| E08-138 | hardware | **care** A card taken out of a camera or phone without ejecting, then put in the console | the line says "The card was not ejected properly. Let the console check it." when the computer can read the boot sector (disk group), otherwise it shows free room and size only | to run |
| E08-139 | hardware | **care** The lock switch of the card on, in the console | "The card is write-protected" warning when lent | to run |

## Detail, cuts, export and names

Rendering for the e2e lines: demo mode, `OPENSTENTOR_RECORDINGS_STATE` takes `tracks`, `cuts`, `export`,
`exporting`, `ticked`, `rename` or `trash` (words separated by commas) and opens the page on "On this computer" with
the invented recording "Episode 12, rough cut" (two minutes, a mix with four markers, two microphones, a cover).
Pictures at 1280x800 and 900x600, then with `--advanced`.

### Unit tests

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-60 | unit | `cargo test -p openstentor pages::recordings::cuts` | passages that touch become one, short ones are refused, what stays is the rest in order, undo and redo walk the history and a new cut ends the redo, a passage is put back, playback skips what is out, times follow the cuts, the sidecar is kept beside the copy and keeps apart the cuts of a file of another length | to run |
| E08-61 | unit | `cargo test -p openstentor pages::recordings::markers` | cue points and their labels are read back from a WAV file whatever follows the samples, also in an RF64 file; those of a second file count from the start of the first; a file without markers or not a WAV gives none | to run |
| E08-62 | unit | `cargo test -p openstentor pages::recordings::wavecache` | a waveform is read once then found in the cache; a file that changed is read again; every file of a long recording counts | to run |
| E08-63 | unit | `cargo test -p openstentor pages::recordings::export` | filter graph with the files of a long track joined first, trims, fades at the joins, mix before cuts, one channel before loudness, two passes of loudnorm (-16, -19, -14, peaks under -1 dB), measure read from ffmpeg and told from silence, 48 kHz for Opus, tags, cover and chapters only where the format has them, chapters placed after the cuts, estimate of the room, written under a `.part` name until complete, never overwrites, a stopped export leaves nothing and does not touch the files of others; with ffmpeg installed, a real cut and normalised FLAC is written and a cut over the join of two files is exact to the sample | to run |
| E08-64 | unit | `cargo test -p openstentor local::tests::another_speed` | the speed goes through ffmpeg `atempo` and keeps the pitch | to run |
| E08-65 | unit | `cargo test -p openstentor --test all recordings_detail::` | the detail view of a recording: markers and waveform zones, jumps, speed, cuts with undo and redo kept beside the copy and the original untouched, an export that needs ffmpeg says so, a plain export never overwrites, a recording in two files is one sound with its length and its markers, without ffmpeg a WAV is written and the volume stays as recorded, a file of another length keeps its own cuts, one ticked recording is named, several are exported together, rename with cuts and cover following | to run |

### Demo mode scenarios

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-70 | e2e | `OPENSTENTOR_RECORDINGS_STATE=tracks` at 1280x800 and 900x600 | calm detail view: waveform with four markers (flags and lines), Play, position, jumps of 15 and 30 seconds, speed from 1x to 2x, then the tracks and the markers; nothing cut | to run |
| E08-71 | e2e | Press a marker (on the waveform or in the list), a jump, then another speed while it plays | playback starts at the marker, jumps move the head, the new speed applies from where it is | to run |
| E08-72 | e2e | `OPENSTENTOR_RECORDINGS_STATE=cuts` | the two cut passages are veiled in the waveform, the passage being chosen is framed, the list says "The start, up to 00:04" and "From 01:10 to 01:18", the summary gives the length after the cuts, Undo and Redo work | to run |
| E08-73 | e2e | Cuts: move the head, "Cut the start up to here", "Cut the end from here", then "From here", "To here", "Remove it" | each cut appears in the list and in the waveform; "Put back" removes one; playback jumps over what is out | to run |
| E08-74 | e2e | `OPENSTENTOR_RECORDINGS_STATE=export`, advanced mode too | format, four ways to set the volume in plain words ("Loud enough for podcast apps"), the numbers only in advanced mode, title, author, show, cover, chapters note, room needed, "Open exports" | to run |
| E08-75 | e2e | Export with "Podcast" volume and FLAC or MP3, with a cut | the file is named after the recording, shorter by the cuts, with a short fade at each join, title, author, show and cover in its tags, chapters at the markers that were kept (MP3 only: ffmpeg writes none in FLAC, and the page says so), loudness near -16 LUFS | to run |
| E08-76 | e2e | `OPENSTENTOR_RECORDINGS_STATE=ticked,export`, then "Export 2 recordings" | progress bar with "Exporting 1 of 2: ...", Cancel stops it and removes the file being written, a second run finishes with the summary | to run |
| E08-77 | e2e | `OPENSTENTOR_RECORDINGS_STATE=rename`, then rename | the folder is renamed, the cuts and the cover follow, the recording stays open | to run |
| E08-78 | e2e | `OPENSTENTOR_RECORDINGS_STATE=trash`, then confirm | the recording goes to the desktop's trash and can be put back from there; nothing is erased; the console is not touched | to run |
| E08-79 | e2e | Open a recording, quit, start again, open it | the waveform appears at once (cache folder), the cuts are still there | to run |
| E08-80 | e2e | 900x600 and 1280x800, English, German and Russian, simple and advanced | nothing cut, no sideways scroll, every key keeps its words or ends with an ellipsis and a tooltip | to run |
| E08-81 | e2e | Export a long recording and, meanwhile, rename it, move it to the trash, then quit | rename and trash are refused with the reason; after quitting, the Exports folder holds neither the file nor its `.part` | to run |
| E08-82 | e2e | Open a recording, tick another one, "Export" | a line names the ticked one and the key says "Export 1 recording"; that one is written, not the open one | to run |
| E08-83 | e2e | Start without ffmpeg in the path, "Export" | only WAV is offered, "As recorded" is chosen and the other volumes are off with the reason; a recording without cuts is exported | to run |

### Hardware

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-90 | hardware | Copy a recording on which markers were dropped, open it | the markers dropped on the console show on the waveform and in the list; if none shows, the console does not write them as WAV cue points and the reading must follow what it writes | to run |
| E08-91 | hardware | Export a cut recording as MP3 and as AAC, open the files in a podcast app | title, author, show, cover and chapters show; the volume is the same as other podcasts | to run |
| E08-92 | hardware | Record on this computer for more than 3 h 40, open it, listen over the join, cut a passage around it, export as WAV and as MP3 | one track with the whole length, playback goes on in the second file, the exports are as long as the summary says and the passage is out | to run |
| E08-93 | hardware | Copy a recording of the console of more than 4 GB, open it | it is listed with its whole length; if the console made several files, note their names here: they are shown as separate tracks | to run |
| E08-94 | unit | `cargo test -p openstentor pages::recordings::export` | the rate is asked with `-ar` only when it is chosen (or with the loudness); Opus writes 48000 only and MP3 48000 at most; a WAV is copied plainly only when its rate does not change; the room needed follows the rate; a rate to convert without ffmpeg is refused and leaves no file, not even a partial one | to run |
| E08-95 | e2e | `openstentor --demo --page recordings --advanced`, open a recording, Export tab | "Sample rate" shows under the volume with "As recorded" chosen, 44.1 kHz and 48 kHz; with Opus the 44.1 choice is off and says Opus is always written at 48 kHz; in Simple mode the whole block is absent; light and dark, 900x600 | to run |
| E08-96 | hardware | Export one recording as WAV at 44.1 kHz, as FLAC at 48 kHz, as MP3 at 44.1 kHz and as Opus, then read the rate of each file (`ffprobe`) | 44100, 48000, 44100 and 48000; "As recorded" gives back the rate of the recording (48000 for MP3 if it was higher); cancelling an export leaves no file | to run |
| E08-97 | unit | `cargo test -p openstentor-device recordings::tests::clock` | the recorder clock starts at 0 when a recording begins, counts while it runs, freezes while paused and resumes, goes back to 0 when the recorder stops or has no storage, restarts at 0 for the next recording, joins a recording already running (the console value if not 0, else from the first sight), takes the console value when it is larger, and is written into the tree as `recordTimeMs` | to run |
| E08-98 | hardware | Start a recording on the console and watch the Recordings page and `openstentor record status` for 10 s; pause; resume; stop | the time counts up every second on the page, in the top bar and in the status; paused, it stops; resumed, it goes on from the same value; stopped, it goes back to 00:00 | to run |
| E08-99 | unit | `cargo test -p openstentor-device recordings::tests::the_player_plays_pauses_resumes_and_stops` | a key on a recording that plays writes `playerState` 1, on a paused one 2; another recording is loaded first (`playerFilePath`, then 2); pause and resume write nothing in the wrong state; stop writes 0 then an empty path | to run |
| E08-100 | unit | `cargo test -p openstentor-device recordings::tests::a_seek` and `recordings::tests::two_equal_seeks` | seconds become samples at 48 kHz, held between 0 and the length, the trigger flag flips between two equal jumps, nothing is written without a loaded recording | to run |
| E08-101 | unit | `cargo test -p openstentor-device recordings::tests::deleting` and `recordings::tests::several_recordings` and `recordings::tests::a_recording_that_stays` and `recordings::tests::the_recording_that_plays` | `requestDeleteUID` is refused by the guard without a permit; several recordings are asked for one at a time, each once the previous left the list; one that stays ends the series with a failure and the rest is not asked for; the recording that plays is stopped first | to run |
| E08-102 | unit | `cargo test -p openstentor-device --test simulator the_player_plays` and `cargo test -p openstentor-device --test simulator deleting_recordings_removes` | the simulated console plays, pauses, resumes, seeks and stops, goes back to stopped at the end of the file, and deletes recordings and updates the totals | to run |
| E08-103 | unit | `cargo test -p openstentor api::exec::tests` and `cargo test -p openstentor cli::tests::pads_banks_recorder_and_shows` and `cargo test -p openstentor deletion` | `recording.play`, `pause`, `resume`, `stop` follow the state of the player; `recording.seek` and `recording.delete` are refused until their behaviour under test is on; `recording.delete` is local only and needs `confirm`; the CLI words parse | to run |
| E08-104 | unit | `cargo test -p openstentor --test all app_settings_page::` and `cargo test -p openstentor prefs::tests::behaviour_under_test_is_off_unless_chosen` | the two switches "Move around in a recording the console plays" and "Delete recordings from the console" are off, come on one by one and are saved | to run |
| E08-105 | hardware | Play a recording of more than a minute on the page, press "+10 s", "-10 s", then click the middle of the bar and drag it | the console jumps by 10 s each time (its screen shows the new position), the bar follows the console, a click goes to that share of the recording, two jumps to the same place both work; a jump past the end stops at the end. If the console ignores or misplaces the jump, note what it did here: the jump is a defect to report | to run |
| E08-106 | hardware | **care** Copy a recording you do not need to this computer. Press the bin on that recording, read the question, "Delete" | the question names the recording, says it cannot be undone and that a copy is kept; the recording leaves the list and the console's list, the free room grows, "1 recording deleted from the console." shows; Cancel in the question deletes nothing | to run |
| E08-107 | hardware | **care** Tick two throwaway recordings (one with a copy on the computer, one without), "Delete 2 from the console" | the question says one of them has no copy; they leave the list one after the other (the status counts "Deleting 1 of 2…"); if one stays, an error names it after about 8 s and the other is not asked for | to run |
| E08-108 | hardware | **care** Play a throwaway recording on the console, then delete it from the page | the player stops first, then the recording is deleted and the player strip disappears | to run |
| E08-109 | e2e | `openstentor --demo`, allow both switches, Recordings: play, pause, "+10 s", the bar, stop; bin on a recording, then tick two and delete | the strip shows the name, "Playing" or "Paused" and `00:12 of 03:45`; the bar moves; deleted recordings leave the list; light and dark, 900x600 and 1280x800 | to run |
| E08-110 | e2e | `OPENSTENTOR_CAPABILITIES=delete-recordings,player-seek openstentor --demo recording play 2`, then `recording seek 2 3`, `recording pause`, `recording resume`, `recording stop`, `recording delete 3` and `recording delete 3 --yes` | play, seek, pause, resume and stop answer at once; delete without `--yes` is refused with the reason; with it the recording leaves `openstentor recordings`; without the variable seek and delete say which switch to turn on | to run |
| E08-111 | e2e | Look for a way to rename a recording of the console | none is offered: no property of the console renames a recording (`docs/protocol/values.md` 7.4); only the copy on this computer is renamed, from "On this computer" | to run |
| E08-112 | unit | `cargo test -p openstentor capture::tests::every_channel_is_recorded_from_the_shared_reader_in_step_with_the_mix` | a recording of every channel read from the shared hub makes ten valid files (the mix and nine tracks of a 20-channel multitrack) of the same length, and the stream closes with the last reader | to run |
| E08-113 | unit | `cargo test -p openstentor capture::tests` and `cargo test -p openstentor pages::pads::record::tests` | file names (channel name, duplicates, safe characters), the take folder and its note, and the lists of sources still pass; on a system where recording is not offered every line says why | to run |
| E08-114 | hardware | Windows, console on USB 1, multitrack on. Recordings, "Record on this computer" in main mix, then with "Every channel", speak on two faders, stop | the take folder holds the main mix and one WAV per channel named after the channel, all of the same length, valid when opened in an editor; the meter moves while recording; the page offered it without PipeWire text | to run |
| E08-115 | hardware | macOS, same as E08-114 (microphone permission granted) | same result | to run |
| E08-116 | hardware | Windows then macOS, Pads, record into a pad from "Everything you hear" and from one channel, while the radio stream or a network output runs | the take is cut and put on the pad; the other output keeps playing without a gap; "What the computer plays" is shown as not available | to run |
| E08-117 | unit | `cargo test -p openstentor capture::tests` and `cargo test -p openstentor pages::pads::record::tests` | virtual loopback devices recognised by name (BlackHole, Loopback, Soundflower, not a microphone or the console); stream keys and source numbers independent of the order; macOS versions below 14.6 refused and 14.6, 15 and 26 accepted; Windows sources with the default output first and no duplicate; macOS sources with the tap first when the system allows it, then only virtual devices; the source chosen last time comes first; the source of a number wins, first is the fallback; the offer lists each source or says what to install; any rate and channel count becomes stereo 48 kHz (rate doubled, halved, mono on both sides, first two channels of six); the list shows one line for each source, or the line with why it is greyed | to run |
| E08-118 | hardware | Windows, Pads, record into a pad from "Sound of this computer" while a video plays on the default output | the level moves with the video, the take holds the video's sound and the output is still heard; no permission is asked | to run |
| E08-119 | hardware | Windows, same with the default output a 5.1 or 44.1 kHz device, then with a headset plugged in while recording | the take is stereo at the right speed (not faster or slower); an unplugged default ends the take cleanly with a message | to run |
| E08-120 | hardware | Windows, nothing plays for 5 s, then a sound starts | the panel may say nothing arrives (WASAPI loopback sends no frames in silence); the take starts when the sound does, no crash | to run |
| E08-121 | hardware | macOS 14.6 or later, no virtual device, Pads, "Sound of this computer" | the line reads "Everything this Mac plays"; the first time macOS asks for "System Audio Recording Only" (the text of `NSAudioCaptureUsageDescription` shows); after allowing, the take holds what plays and the speakers still sound | to run |
| E08-122 | hardware | macOS 14.6 or later, refuse the permission (or remove it in System Settings, Privacy & Security, Screen & System Audio Recording), choose the line | either the message "The sound of this computer cannot be opened: …" with the place in System Settings, or silence with the panel saying nothing arrives; note which one macOS gives here | to run |
| E08-123 | hardware | macOS older than 14.6, with BlackHole 2ch and a multi-output device (speakers + BlackHole) as output | no tap line; the line reads "What plays through BlackHole 2ch"; the take holds what plays; microphone permission asked once | to run |
| E08-124 | hardware | macOS 14.6 or later with BlackHole installed | two lines, the tap first and BlackHole second; choose BlackHole, close and open the panel: it comes first and `computer_source` is saved in the preferences file | to run |
| E08-125 | hardware | macOS without a virtual device and older than 14.6 | the line is greyed and says to install a virtual sound device such as BlackHole and how to route the output; the other sources still work | to run |
| E08-126 | hardware | macOS, install BlackHole while the panel is closed, open it again | the line is offered without restarting the application | to run |
| E08-127 | hardware | Windows with two outputs (speakers and a headset), Pads | two lines, the default output first; record from the second while the first is the system default: the take holds what plays on the second; the choice is remembered at the next opening | to run |
| E08-128 | hardware | Disable the sound output used by the chosen source, or unplug it, then start the take | a message that begins "The sound of this computer cannot be opened:" (not "The console's sound") | to run |
| E08-129 | hardware | Linux, Pads, "Sound of this computer" (regression) | one line, still records the monitor of the default output with `pw-record` | to run |
| E08-140 | unit | `cargo test -p openstentor pages::recordings::tests` | the line saying where the sound goes shows while the console plays or pauses a file, and not when it is stopped or nothing is loaded; the key is "Listen on this computer" when a copy is here, "Copy and listen here" when there is none and a copy can start, and none otherwise | to run |
| E08-141 | hardware | Console with a copy of a recording on this computer, headphones plugged into the computer. Recordings, press Play on the console's list | the player panel says "This sound comes out of the console, in its headphones and speakers, not on this computer."; nothing is heard on the computer; "Listen on this computer" is offered | to run |
| E08-142 | hardware | Press "Listen on this computer" (E08-141) | the console stops playing, the page shows the copy on this computer and plays its main mix in the headphones of the computer | to run |
| E08-143 | hardware | Play on the console a recording that has no copy here, press "Copy and listen here" | the copy runs; when it ends, the page opens the copy on this computer and plays it; with a copy already running or no card, the key is not offered | to run |
| E08-144 | hardware | **care** `OPENSTENTOR_CAPABILITIES=player-seek openstentor recording play 11`, then `openstentor recording seek 11 6` while it plays, `openstentor raw watch` beside it | the position jumps to about 6 s and the recording plays on to its end, then the player stops by itself | to run |
| E08-145 | hardware | **care** `OPENSTENTOR_CAPABILITIES=delete-recordings openstentor recording delete UID --yes` on a throwaway recording, then `openstentor recordings` | "1 recording deleted."; the recording is gone from the list, the others are still there | to run |
| E08-146 | hardware | Recordings, "On the card": press Play on the row of a recording, then the green pause key of the same row (and again for the panel's pause key) | the console's screen shows the pause; the position stops; a second press resumes from the same place; the panel shows back 10 s, pause, stop and forward 10 s at the default window width | to run |
| E08-147 | hardware | While the console plays, press the headphones key of the row (copy already here, then none here) | with a copy: the console stops and the computer plays the copy from the same position; without: "Copy and listen here" copies it and plays it, or a line says that the card cannot be lent | to run |
| E08-148 | unit | `cargo test -p openstentor-device pause_and_resume_put_the_same_bytes`; `cargo test -p openstentor pages::recordings::tests::a_changed_row` | pause writes `playerState` as an Int of 1 and resume an Int of 2; a changed row is updated in place and the model is kept | to run |
| E08-170 | unit | `cargo test -p openstentor-device transfer::tests::one_size_function_reads_decimal` | one `size_text` for every page, decimal: 128 200 000 000 bytes read "128.2 GB", 512 read "512 B" | to run |
| E08-171 | e2e | Console with a card: compare "Card: … free of …" at the top of Recordings, "SD card, … free of …" under Settings, and the pads storage | the same card reads the same two sizes everywhere (decimal GB) | to run |
| E08-172 | e2e | Recordings with nothing ticked | the key reads "Delete from the console" (never "Delete 0"), disabled with its tip; "Deleting cannot be undone." is not printed; ticking one recording prints both | to run |
| E08-173 | unit | `cargo test -p openstentor pages::files::tests::the_folder_name_is_the_part_that_stays` | a long destination keeps its last folder: ".../second-session", the full path in the tip | to run |
| E08-174 | e2e | Recordings at 1280 and 900 | the bar under the record key is captioned "Card used"; the list ends on a printed line when it scrolls | to run |
| E08-175 | e2e | Recordings at rest, recording, paused (key set to stop on a short press too) | a line under the dial reads "Press to record", "Press to pause" ("Press to stop"), "Press to resume"; nothing when no card | to run |
| E08-176 | unit | `cargo test -p openstentor a_short_date_keeps_the_time` | in a small window the date of a recording keeps its time in the year in force ("3 Nov, 23:59") and its year otherwise ("3 Nov 2026"); the whole date is read by a screen reader | to run |
