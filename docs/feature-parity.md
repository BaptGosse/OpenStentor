# Feature parity with the official RØDECaster tools

This page lists what the RØDECaster Pro II (and its smaller sibling, the RØDECaster Duo) can do, through its own
touchscreen and through RØDE's desktop software, and how much of it OpenStentor covers today. It is written from
RØDE's public user guides, help articles and firmware release notes (sources and numeric details in
[reference-values.md](reference-values.md)). It does not reproduce RØDE's text.

Reading the columns:

- **Where officially**: `console` (touchscreen and buttons only), `app` (the official desktop application only), `both`.
- **Since FW**: first firmware that offers the feature, when RØDE documents it; `1.0.0` means "from launch";
  a dash means the sources do not say.
- **OpenStentor today**: `yes`, `partial` or `no`, judged from the repository (README, ROADMAP, page code and the
  device crate). Items marked `(sim)` are implemented and tested against the built-in simulator but not yet confirmed
  on real hardware. Treat this column as a snapshot: the code is changing fast.
- Items that only the official tool can do by nature are marked **out of scope** with a pointer to the official tool.

Naming: RØDE now calls its desktop application the "RØDECaster App" (introduced with app 2.0.94, May 2025). Older guides
and some pages still say "RØDE Central", which today is the name of RØDE's separate multi-product app.

## 1. Inputs and microphones

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Four XLR/TRS combo inputs (mic, line, instrument) | both | 1.0.0 | partial | Input list and per-input state are read; see rows below for what can be written. |
| Microphone gain in dB (+ and - steps) | both | 1.0.0 | yes (sim) | Preamp range is 0 to 76 dB. |
| Phantom power (48 V) on/off | both | 1.0.0 | yes (sim) | |
| Microphone type ("mic locker": per-microphone level and voicing) | both | 1.0.0 | partial | Type index is written; human names for the list are incomplete because RØDE does not publish the list. |
| Universal dynamic / condenser, Line-in, Instrument input modes | both | 1.0.0 | yes (sim) | Gain and processing state are remembered per input type since 1.2.0. |
| Phase (polarity) flip | console | - | yes (sim) | Present in the state tree; not documented in the public guide. |
| Stereo linking of adjacent inputs (1-2, 2-3, 3-4) | both | 1.0.0 | no | Linked pair is hard-panned left and right, two meters per fader. |
| Channel colour | both | 1.0.0 | yes (sim) | |
| Custom channel names | console | - | partial | Names are readable; check writability. |
| Bluetooth channel (one device at a time) | both | 1.0.0 | no | Gain/trim active since 1.1.2. |
| USB 1 Main, USB 1 Chat, USB 2 channels | both | 1.0.0 | partial | Source assignment only. |
| Wireless channels: RØDE Series IV receivers built in (two on Pro II, one on Duo) | both | 1.2.0 | no | Own channel type since 1.7.3 so they can be mixed with XLR channels. |
| Pair new / unpair a wireless transmitter, status (connection, recording, mute, battery) | both | 1.2.0 | no | Serial numbers are sensitive: hide by default. |
| Wireless PRO transmitter control from the console | console | 1.3.2 | no | |
| Wireless GO II / GO (Gen 3) / ME / PRO receiver on USB 2 as an extra stereo channel | both | 1.5.0 | no | |
| Wireless MICRO CAMERA receiver on USB 2 | both | 1.6.5 | no | |
| RØDE USB microphones hosted on USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | The console's own processing does not apply to them; the microphone's own processing is controlled from the channel screen. Third-party USB microphones are not supported by RØDE. |
| CallMe channels (remote guests) as mixer inputs | both | 1.6.3 | no | See section 9. |
| Virtual-device inputs (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | no | Needs RØDE's driver on Windows and macOS. On Linux the equivalent is PipeWire; see roadmap E8. |
| 3.5 mm TRRS headset input (Duo only) | console | Duo launch | no | Shares the Headphones 1 mix. |

## 2. Channel processing

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Processing on/off per channel (any channel except SMART pads) | both | 1.0.0 | yes (sim) | Fixed in 1.3.3: processing stayed on after reboot when it had been turned off. |
| Simple editor (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | Displayed scale is assumed, to confirm on hardware. |
| Advanced editor, one page per APHEX processor, live visualiser | both | 1.0.0 | partial | Parameters are editable; graphs (EQ curve, transfer curve, gain reduction) are planned (E3). |
| High-pass filter | both | 1.0.0 | partial | Some range extension flags have unknown meaning. |
| Noise gate (threshold, attack, hold, release, range, hysteresis) | both | 1.0.0 | partial | Display units are still being calibrated. Labels corrected in 1.0.6. |
| De-esser | both | 1.0.0 | partial | |
| Compressor | both | 1.0.0 | partial | Ratio handling fixed in 1.6.3 and 1.7.0. Ratio display curve unconfirmed. |
| Three-band parametric EQ (low shelf, mid bell, high bell, gain, Q) | both | 1.0.0 | partial | |
| Aural Exciter | both | 1.0.0 | partial | Noise issue fixed in 1.5.2. |
| Big Bottom | both | 1.0.0 | partial | |
| Pan | both | 1.0.0 | partial | Stereo-linked channels are hard-panned. |
| Processing presets: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | partial | Preset selection is written; presets are not cleared on new show before 1.0.8. |
| Save and delete user processing presets | console | 1.0.0 | no | |
| Always-on channel effects: reverb and echo | console | 1.0.0 | no | |
| Gain reduction meter shown in Broadcast metering mode | console | 1.0.0 | no | Meters are not sent over the control interface; planned from USB audio (E9). |
| Voice effects fine controls | console | 1.0.9 | no | See section 5. |

## 3. Faders and mixes

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Six physical faders and three virtual faders (Pro II); four plus three (Duo, see reference values for a contradiction) | both | 1.0.0 | yes | Live positions, colours and mutes are displayed. |
| Assign any input to any fader; drag-and-drop layout | both | 1.0.0 | partial | Source assignment written; layout editing UI not complete. |
| Fader level control from the computer | app | - | partial | Virtual faders and channel levels planned in E1. |
| Mute per channel | both | 1.0.0 | partial | Mute writes exist for mix cells. |
| Listen (solo) per channel, after-fader or pre-fader mode | both | 1.0.0 | no | Solo is heard only on Headphones 1. |
| Back-channel by pressing Listen and Mute together | console | 1.0.0 | no | |
| Level meters: Default or Broadcast (dBFS plus gain reduction) | console | 1.0.0 | no | |
| Unity gain markers, "fader at zero" indication | console | 1.0.5 | no | |
| Encoder: press cycles monitor outputs and virtual channels, hold mutes the selected virtual channel | console | 1.0.5 / 1.0.6 | no | Hardware action only. |
| Custom sub-mix per output: per-channel level, link to main mix with offset, mute | both | 1.0.8 | partial | Matrix is read and mix mutes can be written; levels planned in E1/E6. |
| Mix-minus per output (default on for USB Chat, USB 2 and CallMe) | both | 1.0.0 | partial | Read. |
| Main Mix option per output (default for headphones since 1.1.2) | both | 1.1.2 | partial | |
| Custom routing for USB 1 Main, USB 1 Chat, USB 2 and Bluetooth | both | 1.0.5 | partial | |
| Ducking (depth control, applies to sound channels too) | console | 1.3.2 / 1.3.3 | partial | Ducker depth is read. |
| Emergency mute | state tree | - | partial | Read only. |

## 4. Outputs and monitoring

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Four headphone outputs (Pro II), two (Duo), independent hardware level knobs | console | 1.0.0 | partial | Levels read. |
| Headphone type: high or low sensitivity | both | 1.0.0 | no | Optimises gain staging. |
| Headphone mix mode (Main Mix default; custom) | both | 1.1.2 | partial | |
| Stereo balanced monitor (speaker) output with encoder level | console | 1.0.0 | partial | |
| Monitor auto-mute when a mic fader is up | both | 1.0.0 | no | Auto-mute is triggered only by microphone faders since 1.0.4. |
| Bluetooth output auto-mute | both | 1.0.4 | no | |
| Fixed (line-level) monitor output level | both | 1.0.0 | no | |
| Output level control for monitor and Bluetooth on the recording playback screen | console | 1.0.5 | no | |
| Master Compellor (compressor on the Main Mix outputs) | both | 1.0.0 | partial | Parameters read; applied to main-mix recording files since 1.3.2. |
| Output delay, 0 to 2 s, 1 ms steps (100 ms buttons) | both | 1.0.0 | partial | Per-output delay on USB 1 Main and USB 2 since 1.0.6. |
| USB 1 Main stereo or multitrack switch | both | 1.0.5 | no | |
| Expanded (virtual device) USB 1 input mode | both | 1.3.4 | no | Windows and macOS driver feature. |
| Listen mode (pre/post-fader) | both | 1.0.0 | no | |

## 5. SMART pads (all types)

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| 8 pads per bank, 8 banks (64 actions) on Pro II; 6 pads, 48 actions on Duo | both | 1.0.0 | yes | Bank switching and pad list. |
| Pad names, colours | both | 1.0.0 | yes (sim) | |
| Clear pad, change pad type | both | 1.0.0 | yes (sim) | |
| Pad options cleared when switching bank (behaviour) | console | 1.0.5 | n/a | |
| Sound pad: assign a WAV or MP3 file | both | 1.0.0 | yes | Via transfer mode; converts to 48 kHz 24-bit stereo WAV with ffmpeg. |
| Sound pad: export the audio to the computer | app | 1.0.0 | no | |
| Sound pad playback: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Sound pad: Loop (not in One Shot) | both | 1.0.0 | yes (sim) | |
| Sound pad: Replay or Continue (in Toggle) | both | 1.0.2 | yes (sim) | |
| Sound pad: trim start and end, fade in and out, scrubber | both | 1.0.0 | yes (sim) | Own page. |
| Sound pad: per-pad trim (gain) | both | 1.3.2 | yes (sim) | Trim kept across reboots since 1.4.4. |
| Sound pad: record straight into a pad from the mixer | console | 1.0.0 | no | |
| Sound pad: back-channel routing, including CallMe | both | 1.6.4 | partial | |
| Effects pad: choose one microphone channel (one per pad since 1.1.1) | both | 1.1.1 | partial | Parameters are located in the tree. |
| Effects pad: Latching or momentary | both | 1.0.0 | partial | |
| Effects pad: reverb (low cut, high cut, size/type) | both | 1.0.0 | partial | |
| Effects pad: echo (level, low cut, high cut, delay up to 1 s, decay) | both | 1.0.0 | partial | |
| Effects pad: megaphone (intensity) | both | 1.0.0 | partial | |
| Effects pad: robot (three voice types, level), voice disguise, pitch shift (coarse and fine, plus or minus 12 semitones) | both | 1.0.0 (more control 1.0.9) | partial | |
| Mixer pad: Censor (default beep or custom recorded sound, latching or momentary, level trim since 1.6.9) | both | 1.0.0 | partial | |
| Mixer pad: Trash Talk (cuts the feed to mix-minus USB and Bluetooth channels) | both | 1.0.0 | partial | |
| Mixer pad: Fade In/Out (fade times, Exclude Host option) | both | 1.0.0 | partial | |
| Mixer pad: Back Channel (choose participating sources) | both | 1.0.0 | partial | Back-channel data is parsed. |
| Mixer pad: Ducking | both | 1.0.0 | partial | |
| Trigger pad: MIDI message (CC or Note, number, channel, value, on / off / both) | both | 1.0.0 | yes (sim) | MIDI mapping starts at channel 1 since 1.0.8. |
| Trigger pad: keyboard shortcut | none | - | no | OpenStentor plan (E4, E8). Not an official feature. |
| Quick Dial pad (CallMe, with call-state indication since 1.7.0) | both | 1.6.5 | partial | SIP settings parsed. |
| Video pad (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) in Sync mode | console | 1.7.3 | no | |
| Pad playback progress shown on screen | console | - | no | |
| Copy, move, import and export a whole bank | none | - | no | OpenStentor plan (E4). |

## 6. Recording and storage

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Record to microSD (SDHC/SDXC) and to a USB-C drive, simultaneously | console | 1.0.0 | partial | Volumes, free space and destination are read. |
| Format / erase a card or drive | console, app | 1.0.0 | no | Left out on purpose until each write is understood. |
| Start, stop, pause with the REC button; two button modes (pause on short press, or stop on short press) | console | 1.0.0 | partial | Record press implemented (sim). |
| Minimum recording length 3 s | console | - | n/a | |
| Place a marker while recording (tap timer; pause also drops one since 1.0.2, in recordings made while paused since 1.6.3) | console | 1.0.2 | partial | Marker write implemented (sim). |
| Multitrack on microSD / USB: off, pre-fader or post-fader | both | 1.0.0 | no | |
| Bypass processing in multitrack files | console | 1.0.0 | no | Main mix file stays processed. |
| Multitrack content follows mixer channel arrangement (CallMe and Wireless included) | console | 1.7.3 | no | CallMe channels are not in USB multitrack. |
| Recording list and on-device playback, 15 s and 30 s jumps, marker jumps | console | 1.0.0 | partial | List only. |
| On-device non-destructive trim and fades | console | 1.0.0 | no | |
| Delete recordings (on console or from the app) | both | 1.0.0 | no | |
| Download recordings from the SD card | app | 1.0.0 | partial | Planned; see ROADMAP E7a. |
| Export with platform presets or custom format, sample rate, bit rate, loudness; trim; batch export | app | - | no | |
| USB multitrack to a DAW: 16 channels | both | 1.0.0 | no | Linux: PipeWire exposes the device. |
| REC button sends MIDI CC 17 (channel 1) to start a DAW | console | 1.0.0 | no | |
| Upload recordings to RØDECaster Studio | both | 1.8.0 beta | no | Cloud service of RØDE; out of scope. |

## 7. Shows (configuration snapshots)

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Export the full configuration as a show to microSD or USB drive | console | 1.0.0 | yes | OpenStentor saves to the computer instead, redacting credentials. |
| Import a show | console | 1.0.0 | partial | Restore logic exists; see ROADMAP E5. |
| New show with the setup wizard; keeps mute and solo (1.0.2) | console | 1.0.0 | no | |
| Setup wizard (language, time, firmware, headphones, mixer layout) | console | 1.0.0 | no | |
| Compatibility with shows exported from older firmware | console | 1.0.7, 1.6.4 | n/a | Must be handled when restoring old shows. |
| Compare, rename, duplicate shows | none | - | no | OpenStentor plan. |

## 8. Soundboard and file transfer

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Transfer mode (console exposes storage; audio paused) | app | 1.0.1 | yes | Always taken out of transfer mode after use. |
| Drag-and-drop sound files to pads | app | 1.0.0 | yes | File dialog (zenity or kdialog) or path field. |
| Only WAV and MP3 accepted; corrupt files are removed | both | 1.0.1 | yes | OpenStentor converts to the console's native WAV format. |
| 4 GB internal storage for pad sounds | both | 1.0.0 | partial | |
| Soundboard on the PC triggered by pads | none | - | no | OpenStentor plan (E8). |

## 9. Bluetooth, network and calls

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Bluetooth pairing (Settings, System, Bluetooth) with wide-band speech; one device at a time | console | 1.0.0 | partial | Status read. |
| Bluetooth headset output device support, auto-mute, ambient noise handling | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi (2.4 and 5 GHz) and Ethernet, with simultaneous connections | console | 1.6.3 | partial | Status read; credentials never logged. WEP supported since 1.0.4; WPA3 networks not listed (1.6.6). |
| Date and time, NTP sync, time zone, show on home screen | console | 1.0.7 | no | |
| Language (10 UI languages) | both | 1.0.0 | no | |
| RØDE CallMe: RØDECaster-to-RØDECaster calls by code | console | 1.6.3 (final 1.6.5) | no | Needs device registration on RØDE's portal. |
| CallMe web-browser guests (URL and QR code) | console | 1.6.3 | no | |
| CallMe hosting toggle, accept or decline, queue up to two callers | console | 1.6.3 | no | |
| CallMe Quick Dial slots, delete confirmation (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, auto-answer), codecs (Opus, G.722, G.711, PCM), jitter buffer, up to three channels | console | 1.6.3 | no | Subscription tiers; payments out of scope. |
| CallMe: Icecast streaming output ("CALLME ICECAST") | console | 1.7.4 beta | no | |
| End-to-end encryption of CallMe audio | console | 1.6.3 | n/a | |
| Tailscale or other private-network use | none | - | n/a | Not an official feature. |

## 10. MIDI

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| USB MIDI device ("RØDECaster Pro MIDI" on USB 1) enable in system settings | both | 1.0.0 | no | |
| Default pad messages: CC on channel 1, numbered by position | console | 1.0.0 | partial | Trigger pads are editable. |
| Control messages received by the console: REC (CC 17), pad bank (CC 0), channel button (CC 20), listen (CC 24), mute (CC 27), pad (CC 35), pad colour (CC 37) | console | - | no | From RØDE's help articles; verify before relying. |
| Duplicate-message and Note On/Off fixes | console | 1.0.6, 1.0.8 | n/a | |
| MIDI mapping templates for DAW and Stream Deck | none | - | no | RØDE publishes how-to articles only. |

## 11. RØDECaster Sync and Video

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Sync mode: one USB-C cable to a RØDECaster Video CORE; shared nine-channel mixer | console | 1.7.3 | no | Settings, Operation Mode. |
| Extended compatibility with RØDECaster Video and Video S (needs their 1.4 firmware) | console | 1.7.6 | no | |
| Auto-mute fix with wireless and Sync | console | 1.7.7 | n/a | |
| Video pads (see section 5), REC starts the video recording | console | 1.7.3 | no | |
| Scene Builder, ISO, switch-to and scene-audio items | app | app 2.0.65 | no | Out of scope: video product. |
| Control two RØDECaster units from one app | app | 1.3.4 | no | |

## 12. Streamer X

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Stream mix and monitor mix faders per channel | app | - | partial | Presets and mix are read from the tree. |
| Profiles: Streaming, Presentation, Video Call, Gaming, Custom (saved in the app) | app | app 2.0.62 | partial | |
| Per-channel APHEX processing, phantom power, instrument mode, wireless pairing | app | - | no | |
| Presentation mode for pads | app | - | no | |
| Firmware of the Streamer X | app | - | out of scope: use the official RØDECaster App | |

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
| Dim timer | console | - | yes (sim) | Values written are those OpenStentor observed, see reference values. |
| Theme | console | - | yes (sim) | |
| Metering style (Default or Broadcast) | both | 1.0.0 | no | |
| REC button behaviour | console | 1.0.0 | no | |
| Device information (serial, firmware, storage) | both | 1.0.0 | partial | |
| Factory reset ("Erase and Reset Device") | both | 1.0.0 | no | App version reinstalls firmware (also used to leave beta). Out of scope for OpenStentor: write-heavy and destructive. |
| Power: 30 W USB-C PD (15 V, 2 A); low-power warning | console | 1.0.0 | n/a | |
| Power button double-press shutdown | console | 1.0.6 | n/a | |
| Audio sample rate, buffer, latency, USB channel counts | none | - | yes | Read-only diagnostics. |
| Console name | both | - | partial | |

## 15. Firmware

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Firmware update from the console (Wi-Fi or Ethernet) | console | 1.0.0 | out of scope: use the console or the official RØDECaster App | |
| Firmware update through the desktop app over USB | app | 1.0.0 | out of scope: link to the official tool | |
| Beta channel (tap the info box in Device Information about a dozen times) | console | - | out of scope | |
| Revert to stable via factory reset in the app | app | - | out of scope | |
| Check of the installed version against the latest release, with a link | none | - | partial | OpenStentor shows firmware status and opens the updater URL. |
| Optional firmware updates can be disabled (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Shortcuts and automation

| Feature | Where officially | Since FW | OpenStentor today | Notes |
|---|---|---|---|---|
| Stream Deck control through MIDI | none (help article) | - | no | |
| Keyboard shortcuts and scripts triggered by pads | none | - | no | OpenStentor plan (E8). |
| Command line: `save-show`, `info` | none | - | yes | Not an official feature. |
| System tray, start at login, disconnect notifications | none | - | no | OpenStentor plan (E8). |
| macOS and Windows | app | - | no | OpenStentor plan (E10). |

## Not reproduced on purpose

RØDECaster Studio (cloud upload, account login), CallMe subscription management and payments, RØDE account registration,
and the video side of RØDECaster Video are out of scope: they depend on RØDE's online services or on another product.
