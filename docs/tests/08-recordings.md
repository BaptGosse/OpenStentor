# Epic 8: Recordings

Rendering for the e2e lines: `opencaster --demo --page recordings --size WxH --screenshot FILE.png`, plus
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
| E08-01 | unit | `cargo test -p opencaster-device sdcard` | only a USB disk with identity 05e3:0764 is a candidate; an unmounted disk is mounted only when labelled RodeCaster; mounting is `ro`; the card is recognised by its `RODECaster` folder; the USB identity is read from sysfs | to run |
| E08-02 | unit | `cargo test -p opencaster-device wavwriter` | file valid from creation, header kept up to date, a stale header repaired to whole frames, samples clip, headers for 20 channels | to run |
| E08-03 | unit | `cargo test -p opencaster-device recfiles` | tracks found with the mix first, names safe on any file system, existing names never reused, formats follow ffmpeg encoders, WAV copied without ffmpeg, FLAC conversion when ffmpeg is installed | to run |
| E08-04 | unit | `cargo test -p opencaster-device recordings` | recording options read and written in their stored type, a card lent to the computer is detected | to run |
| E08-05 | unit | `cargo test -p opencaster copies` | readable names, copies recognised even in a renamed folder, names taken are never reused, interrupted copy continues, speed and time left, session follows a batch, notes written, settings round trip | to run |
| E08-06 | unit | `cargo test -p opencaster local` | local list newest first, crash recovery spares the recording in progress, raw playback command, playback from a position, waveform path, exports never overwrite | to run |
| E08-07 | unit | `cargo test -p opencaster capture` | tracks planned from the capture, pw-record command does not move other streams, files valid while recording and after stop, lost source ends cleanly, time left stops at the reserve | to run |
| E08-08 | unit | `cargo test -p opencaster pages::files` | warnings (no card, lent card, little room, silence, disk full, source lost), key help follows the record key setting, positions, export summaries | to run |
| E08-09 | unit | `cargo test -p opencaster transfers::tests::a_folder_copy` | folder copy keeps identical files, refuses different ones, never writes to the card, refuses paths that leave the volume | to run |
| E08-10 | unit | `cargo test -p opencaster --test recordings_copy` | demo card copied with checks, nothing changed on the card, card given back, copy recognised next time, cancel then finish | to run |
| E08-11 | unit | `cargo test -p opencaster --test recordings_page` | list, record, marker, no card, console playback, copy needs a tick, deletion not offered, silence warning | to run |
| E08-12 | static | `cargo clippy -p opencaster -p opencaster-device --all-targets` | no warning | to run |

## Demo mode scenarios

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E08-20 | e2e | Recordings, tick two recordings, "Copy to this computer", start | sheet lists the names `date time name`, progress with speed and time left, "2 recordings copied and checked", "Open folder" works | to run |
| E08-21 | e2e | Copy again the same two | rows read "Already on this computer", the button says "Nothing to copy" | to run |
| E08-22 | e2e | Copy, cancel in the middle, copy again | what was copied stays, the second run continues | to run |
| E08-23 | e2e | Change the folder, quit, start again | the folder is remembered | to run |
| E08-24 | e2e | "On this computer", pick a recording | waveform drawn, tracks listed (recording 2 has three), play, click the waveform to seek, position moves | to run |
| E08-25 | e2e | Tick two tracks, format FLAC or MP3, "Export" | files in the Exports folder named after the recording and the track; a second export gets `(2)` names | to run |
| E08-26 | e2e | "Every channel", "Record", wait, "Stop" | a folder with ten WAV files, listed with its duration | to run |
| E08-27 | e2e | Record on the console in the demo, advanced mode | multitrack, bypass and record key choices shown; bypass disabled unless pre-fader | to run |
| E08-28 | e2e | Look for delete, rename, format | Delete is disabled with the reason; no rename or format control | to run |
| E08-29 | e2e | 900x600 and 1280x800, simple and advanced | no sideways scroll, nothing cut | to run |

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
| E08-48 | hardware | Play a recording from the page while the console is idle | it plays on the console; pressing again stops it | to run |
