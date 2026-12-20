# Feature parity with the official RØDECaster tools

This page lists what the RØDECaster Pro II (and its smaller sibling, the RØDECaster Duo) can do, through its own
touchscreen and through RØDE's desktop software, and how much of it OpenStentor covers today. It is written from
RØDE's public user guides, help articles and firmware release notes (sources and numeric details in
[reference-values.md](reference-values.md)). It does not reproduce RØDE's text.

Reading the columns:

- **Where officially**: `console` (touchscreen and buttons only), `app` (the official desktop application only), `both`.
- **Since FW**: first firmware that offers the feature, when RØDE documents it; `1.0.0` means "from launch";
  a dash means the sources do not say.
- **OpenStentor today**: `yes`, `yes (sim)`, `partial`, `no`, `out of scope` or `n/a`, judged from the code and the test book.
  `yes` means seen working on a real console. `yes (sim)` means written
  and usable with the built-in simulated console, but not yet confirmed on a real one. The tests are written but have not been run
  yet, so `(sim)` does not mean tested. `partial` says in the Notes what is missing. Treat this column as a snapshot: the code is
  changing fast.
- Items that only the official tool can do by nature are marked **out of scope** with a pointer to the official tool.

Naming: RØDE now calls its desktop application the "RØDECaster App" (introduced with app 2.0.94, May 2025). Older guides
and some pages still say "RØDE Central", which today is the name of RØDE's separate multi-product app.

## 1. Inputs and microphones

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Four XLR/TRS combo inputs (mic, line, instrument) | both | 1.0.0 | yes (sim) | Input list and per-input state are read; see rows below for what can be written. |
| Microphone gain in dB (+ and - steps) | both | 1.0.0 | yes (sim) | Preamp range is 0 to 76 dB. |
| Phantom power (48 V) on/off | both | 1.0.0 | yes (sim) | |
| Microphone type ("mic locker": per-microphone level and voicing) | both | 1.0.0 | yes (sim) | The eleven types the console offers can be chosen. |
| Universal dynamic / condenser, Line-in, Instrument input modes | both | 1.0.0 | yes (sim) | Gain and processing state are remembered per input type since 1.2.0. |
| Phase (polarity) flip | console | - | yes (sim) | Not documented in the public guide. |
| Stereo linking of adjacent inputs (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | Linked pair is hard-panned left and right, two meters per fader. |
| Channel colour | both | 1.0.0 | yes (sim) | |
| Custom channel names | console | - | partial | You can name a channel from the title of the Channels page; the name stays on this computer, for each console and each channel, and is never written to the console. It shows while the channel plays the source it was given for; emptying it gives the name of the source back. |
| Bluetooth channel (one device at a time) | both | 1.0.0 | yes (sim) | Gain/trim active since 1.1.2. |
| USB 1 Main, USB 1 Chat, USB 2 channels | both | 1.0.0 | yes (sim) | The source can be chosen and its level set. |
| Wireless channels: RØDE Series IV receivers built in (two on Pro II, one on Duo) | both | 1.2.0 | partial | A wireless channel can be given to a fader. Settings, Wireless microphones, and the Channels page show each receiver's transmitter: connected or not, battery, mute and recording, as far as the console sends them. Nothing has been read from a real transmitter yet, so the meaning of these values is the best reading of their names (see [values.md](protocol/values.md), section 2.4). The name of a transmitter is not sent: only its model, which is a likely reading. |
| Pair new / unpair a wireless transmitter, status (connection, recording, mute, battery) | both | 1.2.0 | partial | The status is read, never written. Pairing and unpairing are done on the console. Serial numbers are hidden until asked, and never logged or exported. The signal figures are shown as sent in advanced mode: their scale is not known. |
| Wireless PRO transmitter control from the console | console | 1.3.2 | no | |
| Wireless GO II / GO (Gen 3) / ME / PRO receiver on USB 2 as an extra stereo channel | both | 1.5.0 | no | |
| Wireless MICRO CAMERA receiver on USB 2 | both | 1.6.5 | no | |
| RØDE USB microphones hosted on USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | The console's own processing does not apply to them; the microphone's own processing is controlled from the channel screen. Third-party USB microphones are not supported by RØDE. |
| CallMe channels (remote guests) as mixer inputs | both | 1.6.3 | partial | Call channels can be given to a fader and their level set. See section 9. |
| Virtual-device inputs (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | On Linux the Computer page moves applications onto them. |
| 3.5 mm TRRS headset input (Duo only) | console | Duo launch | yes (sim) | Shares the Headphones 1 mix. |

## 2. Channel processing

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Processing on/off per channel (any channel except SMART pads) | both | 1.0.0 | yes (sim) | Fixed in 1.3.3: processing stayed on after reboot when it had been turned off. |
| Simple editor (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | Displayed scale is assumed, to confirm on hardware. |
| Advanced editor, one page per APHEX processor, live visualiser | both | 1.0.0 | yes (sim) | Curves are drawn for the EQ, filter, gate, de-esser and compressor. Gain reduction is not shown: the console sends no value for it (see the Broadcast metering row). |
| High-pass filter | both | 1.0.0 | yes (sim) | Some range extension flags have unknown meaning. |
| Noise gate (threshold, attack, hold, release, range, hysteresis) | both | 1.0.0 | yes (sim) | Display units are still being calibrated. Labels corrected in 1.0.6. |
| De-esser | both | 1.0.0 | yes (sim) | |
| Compressor | both | 1.0.0 | yes (sim) | Ratio handling fixed in 1.6.3 and 1.7.0. Ratio display curve unconfirmed. |
| Three-band parametric EQ (low shelf, mid bell, high bell, gain, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Noise issue fixed in 1.5.2. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Pan | both | 1.0.0 | yes (sim) | Stereo-linked channels are hard-panned. |
| Processing presets: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | Preset selection is written; presets are not cleared on new show before 1.0.8. |
| Save and delete user processing presets | console | 1.0.0 | partial | Your presets are saved on the computer, not on the console. |
| Always-on channel effects: reverb and echo | console | 1.0.0 | yes (sim) | Reverb and echo are in the Effects step of the Channels page. |
| Gain reduction meter shown in Broadcast metering mode | console | 1.0.0 | no | Nothing to draw: the state of the console has level and peak meters only, and no document of the protocol names a value for what the compressor, the gate or the de-esser take away. Not shown rather than invented. The test book (E05-40) asks a console for it. |
| Voice effects fine controls | console | 1.0.9 | yes (sim) | The Effects step of the Channels page has them. |

## 3. Faders and mixes

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Six physical faders and three virtual faders (Pro II); four plus three (Duo) | both | 1.0.0 | yes | Live positions, colours and mutes are displayed. |
| Assign any input to any fader; drag-and-drop layout | both | 1.0.0 | partial | The source of a channel is chosen on the Channels page. "Arrange the channels" (the key at the top of that page) shows the faders in order with the sources that are on none: drag a source or a fader onto a fader to put it there or change places, drop a fader on the list to free it, or choose one and then choose where it goes, with the keyboard too. Nothing is written while arranging: the changes are listed ("Fader 3: Music instead of Game"), a source that would be heard as soon as it arrives is announced before applying (a fader that is up, one whose place the console does not tell, a channel in listen mode, a source with its own level in a mix), then the steps are written one at a time, in an order that never asks for a source on two faders, stopping if a source is changed on the console meanwhile, and the result is compared with the whole state of the console before it is said to be done. Only the source moves: the page says that the gate, the EQ, the compressor, the de-esser, the preset, the pan and the mute stay with the fader. One undo, with the same question, brings the former arrangement back, and after a stop half way it can be brought back into the draft. Arrangements can be kept under a name for each console, and "as on a new console" is offered for the Pro II and the Duo (guides). Written; not yet run on the simulator or on a real console. |
| Fader level control from the computer | app | - | yes | Seen on the virtual faders. The level of a physical fader can be written only after you switch it on in Settings. |
| Mute per channel | both | 1.0.0 | yes | From the Console page, the Mixes page and the command line. |
| Listen (solo) per channel, after-fader or pre-fader mode | both | 1.0.0 | yes | Solo is heard only on Headphones 1. |
| Back-channel by pressing Listen and Mute together | console | 1.0.0 | no | |
| Level meters: Default or Broadcast (dBFS plus gain reduction) | console | 1.0.0 | partial | The style can be chosen in Settings; gain reduction is not shown, the console sends no value for it. |
| Unity gain markers, "fader at zero" indication | console | 1.0.5 | yes (sim) | On the faders drawn in Mixes, Computer and on the Console page: the long mark stands at 0 dB and a second one faces it; both thicken when the cap is on 0 dB, and the lowest mark turns long and red when the fader is at the bottom. Nothing is written. |
| Encoder: press cycles monitor outputs and virtual channels, hold mutes the selected virtual channel | console | 1.0.5 / 1.0.6 | no | Hardware action only. |
| Custom sub-mix per output: per-channel level, link to main mix with offset, mute | both | 1.0.8 | yes (sim) | Level, link to the main mix and mute are set in the matrix of the Mixes page. |
| Mix-minus per output (default on for USB Chat, USB 2 and CallMe) | both | 1.0.0 | yes (sim) | Each output can leave out its own source. |
| Main Mix option per output (default for headphones since 1.1.2) | both | 1.1.2 | yes (sim) | |
| Custom routing for USB 1 Main, USB 1 Chat, USB 2 and Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (depth control, applies to sound channels too) | console | 1.3.2 / 1.3.3 | yes (sim) | The ducker depth can be set on the Mixes page. |
| Emergency mute | console | - | partial | Read only. |

## 4. Outputs and monitoring

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Four headphone outputs (Pro II), two (Duo), independent hardware level knobs | console | 1.0.0 | partial | Levels read. |
| Headphone type: high or low sensitivity | both | 1.0.0 | yes (sim) | Optimises gain staging. |
| Headphone mix mode (Main Mix default; custom) | both | 1.1.2 | yes (sim) | |
| Stereo balanced monitor (speaker) output with encoder level | console | 1.0.0 | partial | The level follows the console's encoder; mute, auto-mute and fixed level can be set. |
| Monitor auto-mute when a mic fader is up | both | 1.0.0 | yes (sim) | Auto-mute is triggered only by microphone faders since 1.0.4. |
| Bluetooth output auto-mute | both | 1.0.4 | yes (sim) | |
| Fixed (line-level) monitor output level | both | 1.0.0 | yes (sim) | |
| Output level control for monitor and Bluetooth on the recording playback screen | console | 1.0.5 | no | |
| Master Compellor (compressor on the Main Mix outputs) | both | 1.0.0 | yes (sim) | Applied to main-mix recording files since 1.3.2. |
| Output delay, 0 to 2 s, 1 ms steps (100 ms buttons) | both | 1.0.0 | partial | The delay of the main mix goes by the millisecond or by 100 ms keys, from 0 to 2 s. The console keeps one delay (`masterDelayOn`, `masterDelaySeconds`) and no property of any other output is known, so there is no per-output delay to offer. |
| USB 1 Main stereo or multitrack switch | both | 1.0.5 | yes (sim) | The console disconnects for a moment when it changes; OpenStentor asks first. |
| Expanded (virtual device) USB 1 input mode | both | 1.3.4 | partial | Windows and macOS driver feature. On Linux, the switch "Offer each channel to other software" (Computer page, at the foot of Virtual channels) makes one virtual microphone for the main mix and for each fader that carries a source, named after what the application shows ("RØDECaster: Alice"), with a key that copies the name. Written, not yet run; see [platforms.md](platforms.md#channels-offered-to-other-software). |
| Listen mode (pre/post-fader) | both | 1.0.0 | yes (sim) | |

## 5. SMART pads (all types)

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| 8 pads per bank, 8 banks (64 actions) on Pro II; 6 pads, 48 actions on Duo | both | 1.0.0 | yes | Bank switching and pad list. |
| Pad names, colours | both | 1.0.0 | yes (sim) | |
| Clear pad, change pad type | both | 1.0.0 | yes (sim) | |
| Pad options cleared when switching bank (behaviour) | console | 1.0.5 | n/a | |
| Sound pad: assign a WAV or MP3 file | both | 1.0.0 | yes | Via transfer mode; converts to 48 kHz 24-bit stereo WAV with ffmpeg. |
| Sound pad: export the audio to the computer | app | 1.0.0 | yes (sim) | Saved whole or cut at its limits. |
| Sound pad playback: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Sound pad: Loop (not in One Shot) | both | 1.0.0 | yes (sim) | |
| Sound pad: Replay or Continue (in Toggle) | both | 1.0.2 | yes (sim) | |
| Sound pad: trim start and end, fade in and out, scrubber | both | 1.0.0 | yes (sim) | Own page. |
| Sound pad: per-pad trim (gain) | both | 1.3.2 | yes (sim) | Trim kept across reboots since 1.4.4. |
| Sound pad: record straight into a pad from the mixer | console | 1.0.0 | yes | The computer records, from the main mix, one channel or the computer’s own sound, then puts it on the pad. The main mix and the channels are recorded on Linux, Windows and macOS (written, to try on hardware); the computer’s own sound on Linux only. |
| Sound pad: back-channel routing, including CallMe | both | 1.6.4 | no | |
| Effects pad: choose one microphone channel (one per pad since 1.1.1) | both | 1.1.1 | yes (sim) | Four microphones and two wireless channels can be chosen. |
| Effects pad: Latching or momentary | both | 1.0.0 | yes (sim) | |
| Effects pad: reverb (low cut, high cut, size/type) | both | 1.0.0 | partial | Amount, low cut and high cut can be set. The size is chosen among the console's five, named 1 to 5 because the names are not known; it is behind Under test. |
| Effects pad: echo (level, low cut, high cut, delay up to 1 s, decay) | both | 1.0.0 | yes (sim) | |
| Effects pad: megaphone (intensity) | both | 1.0.0 | yes (sim) | |
| Effects pad: robot (three voice types, level), voice disguise, pitch shift (coarse and fine, plus or minus 12 semitones) | both | 1.0.0 (more control 1.0.9) | partial | Robot, voice disguise and pitch shift can be set. The three robot types are chosen behind Under test, named 1 to 3 because the names are not known. The robot level is shown and the pad editor never changes it, because its meaning is only guessed; copying, moving or swapping a pad, a new effect pad, a board import and a restore carry its value along, and a board import refuses a value outside the range of its property. |
| Mixer pad: Censor (default beep or custom recorded sound, latching or momentary, level trim since 1.6.9) | both | 1.0.0 | partial | The beep level and mode can be set; the own sound is chosen on the console. |
| Mixer pad: Trash Talk (cuts the feed to mix-minus USB and Bluetooth channels) | both | 1.0.0 | yes (sim) | |
| Mixer pad: Fade In/Out (fade times, Exclude Host option) | both | 1.0.0 | yes (sim) | |
| Mixer pad: Back Channel (choose participating sources) | both | 1.0.0 | yes (sim) | The sources that hear you while the pad is held can be ticked. |
| Mixer pad: Ducking | both | 1.0.0 | yes (sim) | |
| Trigger pad: MIDI message (CC or Note, number, channel, value, on / off / both) | both | 1.0.0 | yes (sim) | MIDI mapping starts at channel 1 since 1.0.8. |
| Trigger pad: play a sound on the computer | none | - | partial | The editor of a trigger pad has "On this computer": a sound of the library, the output (the usual one or a channel of the console, Linux), the volume (Linux and macOS), toggle, one shot or hold, and stop all. Not an official feature. Never heard on a real console yet. |
| Trigger pad: keyboard shortcut | none | - | partial | The shortcut is recorded by pressing it. It is pressed through the RemoteDesktop portal of the desktop (GNOME, KDE), which asks once, or by the system itself on Windows, macOS (Accessibility permission) and X11 desktops without the portal; Wayland without the portal cannot press it, and the page says so. Written, not yet run on Windows and macOS. Not an official feature. |
| Trigger pad: run a command or an action of OpenStentor | none | - | yes (sim) | Set from the pad; the binding is the one of Settings, MIDI bindings. It only works while OpenStentor runs. |
| Quick Dial pad (CallMe, with call-state indication since 1.7.0) | both | 1.6.5 | partial | The phone book entry and the call slot can be set. |
| Video pad (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) in Sync mode | console | 1.7.3 | yes (sim) | The action and its input or letter can be chosen. |
| Pad playback progress shown on screen | console | - | yes (sim) | A bar runs along the foot of the pad while its sound plays, on the Pads page and on the Console page, from `padProgress`. Nothing is written. It is not known whether a real console pushes that value while a sound plays: the test book (E07-116) looks. |
| Copy, move, import and export a whole bank | none | - | yes (sim) | Importing stays off until you switch it on in Settings. |

## 6. Recording and storage

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Record to microSD (SDHC/SDXC) and to a USB-C drive, simultaneously | console | 1.0.0 | partial | Volumes, free space and destination are read. |
| Card health and safe eject of the SD card | app | - | partial | A health line (free room, file system, errors the computer can read without writing) and "Eject the card" when the console lends it. Written, not tried on a real console. |
| Format / erase a card or drive | console, app | 1.0.0 | no | Left out on purpose until each write is understood. |
| Start, stop, pause with the REC button; two button modes (pause on short press, or stop on short press) | console | 1.0.0 | yes (sim) | Start, pause, resume and stop from the Console and Recordings pages. |
| Minimum recording length 3 s | console | - | n/a | |
| Place a marker while recording (tap timer; pause also drops one since 1.0.2, in recordings made while paused since 1.6.3) | console | 1.0.2 | yes (sim) | Markers can be dropped while recording. |
| Multitrack on microSD / USB: off, pre-fader or post-fader | both | 1.0.0 | yes (sim) | |
| Bypass processing in multitrack files | console | 1.0.0 | yes (sim) | Main mix file stays processed. |
| Multitrack content follows mixer channel arrangement (CallMe and Wireless included) | console | 1.7.3 | no | CallMe channels are not in USB multitrack. |
| Recording list and on-device playback, 15 s and 30 s jumps, marker jumps | console | 1.0.0 | partial | On the console: the list, play, stop and moving to another moment (bar and keys of 10 seconds; confirmed on a console, 18 Dec 2026). What the console plays does not reach the computer over USB (capture, 18 Dec 2026): the page says so and, once a recording is copied, offers to play the copy on this computer. On the copies: play from any place, jumps of 15 and 30 seconds, 1x to 2x, markers. |
| On-device non-destructive trim and fades | console | 1.0.0 | partial | Done on the copies on the computer, which are never changed: the cuts are applied to the export. |
| Delete recordings (on console or from the app) | both | 1.0.0 | yes | A copy on the computer goes to the trash. Deleting on the console asks first, naming the recordings and saying it cannot be undone (confirmed on a console, 18 Dec 2026). |
| Download recordings from the SD card | app | 1.0.0 | yes (sim) | Each file is checked after it is copied. |
| Export with platform presets or custom format, sample rate, bit rate, loudness; trim; batch export | app | - | partial | WAV, FLAC, MP3, AAC or Opus, at the volume that podcasts or video sites ask for, with cuts, cover and chapters; in advanced mode the sample rate can be 44.1 or 48 kHz (as recorded by default; Opus is always 48 kHz and MP3 never above 48 kHz). |
| USB multitrack to a DAW: 16 channels | both | 1.0.0 | partial | Linux: PipeWire exposes the device as one input of 20 channels (16 in the older layout) whose ports are called `AUX0` and so on; the console then reads "Line 3" in a DAW. OpenStentor can offer each channel as a named microphone of its own (see the expanded mode above). Written, not yet run. |
| REC button sends MIDI CC 17 (channel 1) to start a DAW | console | 1.0.0 | no | |
| Upload recordings to RØDECaster Studio | both | 1.8.0 beta | out of scope | Cloud service of RØDE; out of scope. |

## 7. Shows (configuration snapshots)

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Export the full configuration as a show to microSD or USB drive | console | 1.0.0 | yes | OpenStentor saves to the computer instead, redacting credentials. |
| Import a show | console | 1.0.0 | partial | OpenStentor restores the shows it saved itself; restoring stays off until you switch it on. |
| New show with the setup wizard; keeps mute and solo (1.0.2) | console | 1.0.0 | n/a | Done on the console: OpenStentor never creates, erases or resets a show there. The setup guide says so, and offers to save the console as it is now. |
| Setup wizard (language, time, firmware, headphones, mixer layout) | console | 1.0.0 | partial | A setup guide of OpenStentor, in six skippable steps: language and theme of the application, the console with its model and firmware, the microphones with 48 V and the gain assistant, the headphone models, the arrangement of the faders, then what was set and a proposal to save a show. It opens by itself once, at the first start with a console this computer has not seen, and from Settings and About. It writes only through the controls of the other pages, with their questions and their undo. The language and the time of the console are not set by it. Not yet seen on a real console. |
| Compatibility with shows exported from older firmware | console | 1.0.7, 1.6.4 | n/a | Must be handled when restoring old shows. |
| Compare, rename, duplicate shows | none | - | yes (sim) | Done on the shows saved on this computer. |

## 8. Soundboard and file transfer

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Transfer mode (console exposes storage; audio paused) | app | 1.0.1 | yes | Always taken out of transfer mode after use. |
| Drag-and-drop sound files to pads | app | 1.0.0 | yes (sim) | File dialog (zenity or kdialog, several files at once) or path field; several files can also be dropped from the file manager on the pads (name order, skipping pads that have a sound, a question before replacing). Written; not yet run. |
| Only WAV and MP3 accepted; corrupt files are removed | both | 1.0.1 | yes (sim) | OpenStentor converts to the console's native WAV format. |
| 4 GB internal storage for pad sounds | both | 1.0.0 | partial | Space is checked before sending; unused files can be listed and deleted. |
| Soundboard on the PC triggered by pads | none | - | yes (sim) | The Pads page has a second side, "On this computer": tiles in pages that you name, each with a name, a colour, a sound of the library, a volume and toggle, one shot or hold. A tile plays from a click, a MIDI trigger pad of the console, a global keyboard shortcut, the command line (`openstentor sound play NAME`) or the local API. The sounds play on the computer, through the usual output or a channel of the console, and nothing is written to the console. A tile can be copied to a pad, and a pad whose sound is in the library can become a tile. |

## 9. Bluetooth, network and calls

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Bluetooth pairing (Settings, System, Bluetooth) with wide-band speech; one device at a time | console | 1.0.0 | partial | Status read: connected or not, how many are paired, visible or not, with what to do when nothing is connected. The address of the phone is never shown and pairing is done on the console. |
| Bluetooth headset output device support, auto-mute, ambient noise handling | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi (2.4 and 5 GHz) and Ethernet, with simultaneous connections | console | 1.6.3 | partial | Settings, Network and Bluetooth, says what is connected (Ethernet, Wi-Fi), with what to do when nothing is, and a refused Wi-Fi password is named. Names and addresses stay hidden until asked; passwords are never read, shown or logged. The signal strength is not sent by the console. WEP supported since 1.0.4; WPA3 networks not listed (1.6.6). |
| Date and time, NTP sync, time zone, show on home screen | console | 1.0.7 | partial | Time zone, daylight saving, clock format and clock on the home screen are shown. The date, the time and the NTP setting are not in the console's state, so the application says so instead of showing a value. The clock format and the home-screen clock are written only behind Settings, Under test. The time zone is read, never written: only one zone is named and a write does not move the clock. |
| Language (10 UI languages) | both | 1.0.0 | yes (sim) | Sets the language of the console screen. |
| RØDE CallMe: RØDECaster-to-RØDECaster calls by code | console | 1.6.3 (final 1.6.5) | partial | Not reproduced: it needs device registration on RØDE's portal. The alternative is the Guests tab of the Broadcast page, which sends any call application (Discord, Zoom, Jitsi, a phone through Bluetooth) to the Chat channel and gives it USB 1 chat, a mix-minus, to listen to. Written, not yet run. See [guests.md](guests.md). |
| CallMe web-browser guests (URL and QR code) | console | 1.6.3 | partial | The alternative is "Invite a guest": a VDO.Ninja room with a random name, a link to copy for the guest and the host's link opened in the browser, then the host's browser is sent to Chat and USB 1 chat. Also `openstentor guest invite`. No QR code. Written, not yet run. See [guests.md](guests.md). |
| CallMe hosting toggle, accept or decline, queue up to two callers | console | 1.6.3 | partial | The hosting switch and the state of each call slot (free, connecting, in a call, about to end) are shown in plain words, never changed. The other side of a call is never read. |
| CallMe Quick Dial slots, delete confirmation (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, auto-answer), codecs (Opus, G.722, G.711, PCM), jitter buffer, up to three channels | console | 1.6.3 | partial | Whether an account is filled in and whether the console is registered are shown; the account name stays hidden until asked and the passwords are never read. Not changed. Payments are out of scope. |
| CallMe: Icecast streaming output ("CALLME ICECAST") | console | 1.7.4 beta | partial | Heard on air with a real console through SHOUTcast 2 and through an AzuraCast station reached with its Icecast settings; its own AzuraCast mode is not tried yet. OpenStentor streams the main mix of the console to Icecast, SHOUTcast and AzuraCast servers itself, from this computer, instead of going through RØDE's cloud: see [streaming.md](streaming.md). |
| End-to-end encryption of CallMe audio | console | 1.6.3 | n/a | |
| Tailscale or other private-network use | none | - | n/a | Not an official feature. |

## 10. MIDI

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| USB MIDI device ("RØDECaster Pro MIDI" on USB 1) enable in system settings | both | 1.0.0 | yes (sim) | |
| Default pad messages: CC on channel 1, numbered by position | console | 1.0.0 | partial | Trigger pads are editable. |
| Control messages received by the console: REC (CC 17), pad bank (CC 0), channel button (CC 20), listen (CC 24), mute (CC 27), pad (CC 35), pad colour (CC 37) | console | - | no | From RØDE's help articles; verify before relying. |
| Duplicate-message and Note On/Off fixes | console | 1.0.6, 1.0.8 | n/a | |
| MIDI mapping templates for DAW and Stream Deck | none | - | no | RØDE publishes how-to articles only. |

## 11. RØDECaster Sync and Video

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Sync mode: one USB-C cable to a RØDECaster Video CORE; shared nine-channel mixer | console | 1.7.3 | partial | The Sync state and the video channels are shown; Sync is switched on the console. |
| Extended compatibility with RØDECaster Video and Video S (needs their 1.4 firmware) | console | 1.7.6 | no | |
| Auto-mute fix with wireless and Sync | console | 1.7.7 | n/a | |
| Video pads (see section 5), REC starts the video recording | console | 1.7.3 | partial | Video pads can be set, see section 5. Used with OBS: with "Video pads drive OBS" a press switches scenes, restarts media, shows overlays, fades to black, takes or cuts in OBS (OBS, Scenes and pads). |
| Scene Builder, ISO, switch-to and scene-audio items | app | app 2.0.65 | out of scope | Out of scope: video product. |
| Control two RØDECaster units from one app | app | 1.3.4 | yes (sim) | Several consoles can be connected at once. |

## 12. Streamer X

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Stream mix and monitor mix faders per channel | app | - | partial | Stream mix presets are shown and can be chosen. |
| Profiles: Streaming, Presentation, Video Call, Gaming, Custom (saved in the app) | app | app 2.0.62 | partial | The stream mix preset can be chosen. Your own profiles of a mix are kept on this computer: what an output plays is saved under a name and brought back on any output, after a question that says what would change; the factory profiles are not reproduced. |
| Per-channel APHEX processing, phantom power, instrument mode, wireless pairing | app | - | partial | The processing, phantom power and input modes are set from the Channels page (see sections 1 and 2). Pairing a wireless transmitter is done on the console (see section 1). |
| Presentation mode for pads | app | - | partial | Written, not yet run: the "Presentation" key of the Pads page (or Ctrl+Shift+P) shows the pads of the bank alone, as big as the window allows, for a touch screen or a second screen; Escape or "Leave" returns, with a full screen key. |
| Firmware of the Streamer X | app | - | out of scope | Use the official RØDECaster App. |

## 13. Headphones and monitoring screen (console only)

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Home-screen show icon, recordings access, storage icon | console | 1.0.0 | n/a | |
| LED ring feedback on Duo headphone volume | console | 1.3.3 | n/a | |
| RØDECaster Duo headphone levels registered at boot | console | 1.5.0 | n/a | |
| Preview of sound pads on bank 2 and later (Duo) | console | 1.5.0 | n/a | |

## 14. System settings

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Screen brightness | both | 1.4.4 persistent | yes (sim) | |
| Button LED brightness | both | - | yes (sim) | |
| Dim timer | console | - | yes (sim) | A fixed list of times is offered. |
| Theme | console | - | partial | The theme number is shown in advanced mode. What each number looks like is not known, so it is not changed. |
| Metering style (Default or Broadcast) | both | 1.0.0 | yes (sim) | |
| REC button behaviour | console | 1.0.0 | yes (sim) | |
| Device information (serial, firmware, storage) | both | 1.0.0 | partial | Firmware, storage and build details are shown; the serial number is hidden. |
| Factory reset ("Erase and Reset Device") | both | 1.0.0 | out of scope | App version reinstalls firmware (also used to leave beta). Out of scope for OpenStentor: write-heavy and destructive. |
| Power: 30 W USB-C PD (15 V, 2 A); low-power warning | console | 1.0.0 | n/a | |
| Power button double-press shutdown | console | 1.0.6 | n/a | |
| Audio sample rate, buffer, latency, USB channel counts | none | - | yes (sim) | Read-only diagnostics. |
| Console name | both | - | partial | The console only sends its model ("RODECaster Pro II"), not a name that a person gave it, so Settings shows it as the model. |

## 15. Firmware

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Firmware update from the console (Wi-Fi or Ethernet) | console | 1.0.0 | out of scope | Settings, Firmware says on every system to update on the console (Settings, System, Firmware update, console on Wi-Fi or Ethernet) and shows when an update is available; there is no RØDE Central on Linux and BSD, so the link to it appears on Windows and macOS only. |
| Firmware update through the desktop app over USB | app | 1.0.0 | out of scope | OpenStentor links to the official tool. |
| Beta channel (tap the info box in Device Information about a dozen times) | console | - | out of scope | |
| Revert to stable via factory reset in the app | app | - | out of scope | |
| Check of the installed version against the latest release, with a link | none | - | partial | OpenStentor shows firmware status and opens the updater URL. |
| Optional firmware updates can be disabled (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Shortcuts and automation

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Stream Deck control through MIDI | none (help article) | - | partial | A Stream Deck can run OpenStentor commands; it does not go through MIDI. |
| Stream Deck plugin for the console (RØDE's own plugin) | app | - | partial | OpenStentor's Bitfocus Companion module drives mutes, virtual faders, pads, banks and the recorder with live feedback and level bars. Not covered: anything the API does not expose (OBS, streaming, shows). RØDE's own plugin was not examined, and nothing was tried on a real console. |
| Keyboard shortcuts and scripts triggered by pads | none | - | partial | Pads run commands, sounds and shortcuts through MIDI bindings, set from the Pads page or from Settings. Global shortcuts work where the desktop offers them (GNOME 48 and later, KDE), and on Windows, macOS and X11 desktops with keys recorded in Settings (written, not yet run there). |
| Command line: `save-show`, `info` | none | - | yes (sim) | Not an official feature. |
| System tray, start at login, disconnect notifications | none | - | yes (sim) | Notifications each have their switch. GNOME shows no tray icon without its extension. |
| OBS Studio: scenes switched by a bank of pads, studio mode with a take pad, cut or fade, and a tally on the pads | none | - | partial | From 0.7.0, through the WebSocket server built into OBS 28 and later, so nothing is installed in OBS. OBS, Scenes and pads: each pad of a bank gets a scene, a take pad puts the preview on air, the transition is a cut or a fade, and the pad of the scene on air is lit on the page and, if you ask, on the console. Written; not yet run with OBS and a real console. |
| OBS Studio: show or hide a source, mute an input, replay buffer, screenshot, virtual camera, recording and streaming from a pad; a virtual fader that moves the volume of an input | none | - | partial | Each is a pad action under "Control OBS" in the editor of a pad. In advanced mode a virtual fader can be linked to an input of OBS, and a physical fader is never moved. Written; not yet run with OBS and a real console. |
| Remote control from a phone or tablet: faders, mutes, pads, recorder | none | - | partial | A page served by OpenStentor on the same network, for Android and iOS with nothing to install. It is off until you turn it on, a 6-digit code pairs each device, and the traffic is plain HTTP, so use a network you trust. Settings, Remote control lists the paired devices and forgets them. Written; not yet run with a real console. |
| Undo and redo of the console settings changed from OpenStentor | none | - | partial | Settings has Undo and Redo keys beside the search field, with Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y. A drag of a slider is one step. The history ends with the console, and the settings of OpenStentor itself are not part of it. Written; not yet run with a real console. |
| Sharing the mix on the local network: an HTTP stream (browser, VLC, OBS), a low-latency RTP stream announced by SAP, the VBAN intercom both ways | none | - | partial | Not in the official tools. Off until turned on, local network only, written nowhere on the console. Broadcast, Local network. Written without a console and without being compiled: see [local-network.md](local-network.md) for what is unverified. |
| Network sound outputs: an RTSP server (VLC, ffplay, OBS Media Source; UDP and over TCP, password and allow-list) and NDI audio through GStreamer when its NDI plugin and the NDI runtime are installed | none | - | partial | Not in the official tools. Advanced, off by default. NDI's library is never bundled and NDI® is a registered trademark of Vizrt NDI AB. Written without a console and without a compiler: see [local-network.md](local-network.md). |
| Mixes made on this computer from the console's channels, to send what each output needs and leave channels out | none | - | partial | Nothing is written to the console: the mixes only exist on this computer. Each channel has an in-or-out switch and a level, and in advanced mode a mute and a pan; the mix is mono or stereo, with a limiter at -1 dBFS. The network outputs, the intercom and radio streaming can send it, and on Linux it can be offered to other software. Written without a console and without a compiler: see [local-network.md](local-network.md). |
| Virtual channels: one microphone made of several channels of the console, with a low cut, noise reduction and other effects, for Discord, OBS or a call | none | - | partial | A tab of the Computer page, between Playback and Microphones; it is also a mix of Broadcast, Mixes, so the radio and the network outputs can send it. Eight effects in an order you choose, and a noise reduction (RNNoise) that is the same on every system and adds 20 ms. On Linux it is a microphone of its own; on Windows and macOS it is played into a virtual cable that you install. Nothing is written to the console. Written, effects tested on made sounds, not tried in a real call, on Windows or on macOS: see [virtual-channels.md](virtual-channels.md). |
| macOS and Windows | app | - | partial | Both install and open on test machines; neither was used with a console yet. |

## Not reproduced on purpose

RØDECaster Studio (cloud upload, account login), CallMe subscription management and payments, RØDE account registration,
and the video side of RØDECaster Video are out of scope: they depend on RØDE's online services or on another product.
