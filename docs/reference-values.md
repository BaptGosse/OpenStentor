# Reference values

Numbers, names and options documented by RØDE for the RØDECaster Pro II and the RØDECaster Duo.
Each section names its source. Where RØDE publishes no value, the table says "not published": those values must be read
from the console itself (the OpenStentor device crate records what it has observed).

Sources used (all fetched in December 2026):

- [S1] Pro II user guide, getting started: https://rode.com/en-au/user-guides/rodecaster-pro-ii/how-to-get-started-with-the-rodecaster-pro-ii
- [S2] Pro II, on-board processing: https://rode.com/en-au/user-guides/rodecaster-pro-ii/how-to-use-the-on-board-processing
- [S3] Pro II, SMART pads: https://rode.com/en-au/user-guides/rodecaster-pro-ii/using-the-smart-pads
- [S4] Pro II, channels and outputs: https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels
- [S5] Pro II, USB connections: https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii
- [S6] Pro II, recording and exporting: https://rode.com/en-au/user-guides/rodecaster-pro-ii/recording-and-exporting-audio
- [S7] Pro II, callers and guests: https://rode.com/en-au/user-guides/rodecaster-pro-ii/connecting-callers-and-online-guests
- [S8] Pro II, firmware updating: https://rode.com/en-au/user-guides/rodecaster-pro-ii/updating-firmware
- [S9] Pro II, desktop app: https://rode.com/en-au/user-guides/rodecaster-pro-ii/using-rode-central and https://rode.com/en-mt/user-guides/rodecaster-pro-ii/using-the-rodecaster-app
- [S10] Pro II, virtual devices: https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices
- [S11] Pro II, CallMe: https://rode.com/en/user-guides/rodecaster-pro-ii/rode-callme
- [S12] Duo guides: https://rode.com/en/user-guides/rodecaster-duo/setting-up-channels-and-outputs , .../using-the-smart-pads , .../using-the-on-board-processing
- [S13] Pro II data sheet: https://edge.rode.com/pdf/page/2004/modules/5489/RODECaster%20Pro%20II_DataSheet_V06.pdf
- [S14] Firmware release notes: https://rode.com/release-notes/rodecaster
- [S15] RØDECaster Sync: https://rode.com/en-gb/user-guides/rodecaster-video-core/rodecaster-sync
- [S16] Streamer X audio: https://rode.com/en-au/user-guides/streamer-x/audio-control-and-processing
- [S17] Desktop app release notes (RØDE Central page, covers the RØDECaster App)
- [S18] MIDI help articles (second-hand, see note in section 10): https://help.rode.com/hc/en-us/articles/8565481010063 (not read at the source: to be checked)
- [S19] Pro II / Duo comparison: https://help.rode.com/hc/en-us/articles/10956144262543 (not read at the source: to be checked)
- [S20] CallMe tiers: https://help.rode.com/hc/en-us/articles/13026398162959 and https://rode.com/en-cz/about/news-info/rode-callme-redefines-remote-content-creation (not read at the source: to be checked)

## 1. Hardware and audio specification (Pro II) [S13]

| Item | Value |
|---|---|
| Combo inputs | 4 Neutrik combo jacks (mic, line, instrument) |
| Preamp gain range | 0 to 76 dB |
| Equivalent input noise | -131.5 dBV, A-weighted |
| Input dynamic range | 113 dB |
| Microphone input impedance | 4 kOhm |
| Instrument input impedance | 1 MOhm |
| Frequency response | 20 Hz to 20 kHz (mic inputs and monitor outputs) |
| Line output maximum level | 4 dBu |
| Headphone output power | 250 mW |
| Outputs | 2 balanced 1/4 inch line outputs, 4 headphone outputs (1/4 inch) |
| Bit depth and sample rate | 24 bit, 48 kHz (a garbled copy of the data sheet seemed to list further rates; every other source says 48 kHz only) |
| USB interface 1 | one 2-in/16-out multichannel device plus one 2-in/2-out device with mix-minus |
| USB interface 2 | one 2-in/2-out device with mix-minus |
| Bluetooth | audio with Music and Headset profiles (wide-band speech); one device at a time |
| Network | Wi-Fi 802.11 g/n/ac on 2.4 and 5 GHz, Ethernet 100/1000 |
| Recording media | microSDHC, microSDXC, USB-C removable drive in exFAT; 100 MB/s minimum for both |
| SD card reader over USB | USB 3.0, about 130 MB/s |
| Internal storage | 4 GB, for SMART pad sounds |
| Power | 30 W USB-C PD (15 V, 2 A); a power bank gives roughly one hour per 10 Wh [S1] |
| Screen | 5.5 inch touchscreen with haptic feedback, plus rotary encoder |
| Host OS for the official app | macOS 10.15 or later, Windows 10 1803 or later, Windows 11 |

Gain steps, fader curve in dB, and headphone and monitor level ranges in dB are not published; they must be calibrated
against the console screen.

## 2. Channels, faders and sources

| Item | Value | Source |
|---|---|---|
| Mixer channels (Pro II) | 9: 6 physical faders and 3 virtual faders | S4, S13 |
| Default assignment (Pro II) | 1 to 4 XLR/TRS 1 to 4, 5 Bluetooth, 6 SMART pads, 7 USB 1, 8 USB 1 Chat, 9 USB 2 | S4 |
| Default assignment (Duo) | 1 and 2 XLR/TRS, 3 Bluetooth, 4 SMART pads, 5 USB 1, 6 USB 1 Chat, 7 USB 2 | S12 |
| Mixer channels (Duo) | 7: 4 physical and 3 virtual (guide). Firmware 1.7.3 notes say two virtual faders were added to the Duo for a 9-channel mixer, which contradicts the guide | S12, S14 |
| Link of inputs | Only adjacent inputs (1-2, 2-3, 3-4); pan hard left and right | S1 |
| Input types selectable in channel setup | microphone models, Universal dynamic, Universal condenser, Line-in, Instrument, Wireless, Bluetooth, USB, CallMe, virtual devices | S1, S4, S10, S11 |
| Microphone locker list | Not published as a list. RØDE only says that non-listed microphones should use the universal dynamic or universal condenser entry | S1 |
| Microphone presets | Neutral, Podcast Studio, Broadcast (default); users can add and delete their own | S1, S2 |
| Wireless receivers | 2 (Pro II), 1 (Duo), RØDE Series IV (Wireless GO II, Wireless ME); Wireless PRO control since 1.3.2 | S4, S12, S14 |
| USB 2 hosted RØDE microphones | PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100; later also Wireless ME, Wireless GO II, Wireless GO (Gen 3), Wireless PRO, Wireless MICRO CAMERA | S4, S5, S14 |
| Metering modes | Default (markers and unity marker), Broadcast (dBFS markers and gain-reduction meter) | S4 |
| Listen modes | After-fader, pre-fader (host on Headphones 1 only) | S4 |
| Mute | Red button per physical fader; virtual faders by tapping meter or holding the encoder | S4 |
| Languages | 10 UI languages; the guide names English, Chinese, Japanese, Korean, French, German, Italian, Spanish, Portuguese and counts 10 (one name is missing from the list) | S1 |

## 3. Processing (APHEX) [S2, S16]

The public guides give no numeric ranges. What is documented:

| Processor | Documented controls and facts |
|---|---|
| VoxLab (Simple) | Depth (low end richness), Sparkle (high-frequency detail), Punch (compression plus noise gate adjustment). Each drives several parameters. |
| Compressor | Threshold, ratio, attack, release, make-up gain (names from the device state; ranges not published). A gain-reduction meter appears in Broadcast metering. |
| EQ | Three-band parametric: low, mid and high bands, gain and frequency per band (ranges not published). |
| De-esser | Compressor aimed at one frequency band. |
| Aural Exciter | Adds high-frequency harmonics. |
| Noise gate | Labels corrected in 1.0.6; device state has threshold, attack, hold, release, range and hysteresis. |
| Big Bottom | Adds low-frequency harmonics. |
| High-pass filter | Cut-off frequency (range not published). |
| Pan | Stereo position; linked inputs are hard-panned. |
| Compellor master compressor | Applies only to outputs on Main Mix; also applied to the main-mix recording file since 1.3.2. |
| Output delay | 0 to 2 seconds; 1 ms steps with the encoder, 100 ms with the +100 and -100 buttons. |
| Always-on channel effects | Reverb and echo per channel (Effects tab). |
| Processing availability | Any channel except the SMART pad channel, including USB and Bluetooth. Not available on a hosted USB microphone. |
| Presets | Default Neutral, Podcast Studio, Broadcast; custom saved with "+", deleted with the bin icon. |

## 4. SMART pads [S3, S12]

| Item | Pro II | Duo |
|---|---|---|
| Pads per bank | 8 | 6 |
| Banks | 8 (two bank buttons) | 8 |
| Total actions | 64 | 48 |
| Pad types | Sound, Effects (FX), Mixer, Trigger, Quick Dial; Video (in Sync mode, since 1.7.3) | same |
| Sound file formats accepted | MP3, WAV | same |
| Sound playback options | Toggle / One Shot / Hold; Loop (not with One Shot); Replay or Continue (Toggle) | same |
| Sound editing | Trim start and end, fade in and out, per-pad trim gain (1.3.2) | same |
| Record into a pad | From the mixer, every channel except the pads; overwrite warning | same |
| Effects available | Reverb (low cut, high cut, size), echo (level, low cut, high cut, delay max 1 s, decay), megaphone (intensity), robot (3 types, level), voice disguise (on/off), pitch shift (coarse and fine, +/- 12 semitones) | same |
| FX pad target | One microphone channel per pad (since 1.1.1); latching or momentary | same |
| Mixer actions | Censor, Trash Talk, Fade In/Out, Back Channel, Ducking | same |
| Censor | Default beep, or custom recording that loops while active; trim control for the level since 1.6.9; latching or momentary | same |
| Fade In/Out | Separate fade-in and fade-out durations; Exclude Host keeps microphone 1 out of the fade | same |
| Ducking | Lowers every source except host (mic 1); depth control since 1.3.2; also applies to sound channels since 1.3.3 | same |
| Back Channel | Selected sources are muted from the mix and talk to each other; Listen and Mute glow yellow | same |
| MIDI trigger default | Control Change on MIDI channel 1: pad 1 of bank 1 is CC 0, the pad below CC 1, down the first column, then the second column up to CC 7; bank 2 starts at CC 8 | same layout, 6 pads |
| MIDI custom | Type CC or Note, number, channel, value; send On only, Off only or both (On on press, Off on release) | same |
| Video pads (Sync) | Input 1 to 4, Scene A to E, Media A to E, Overlay A to E, Auto, Cut, FTB | same |
| Quick Dial pad | Points to a saved CallMe contact | same |
| Internal sound storage | 4 GB | not stated |

Note on banks: firmware 1.3.3 fixed a case where an inaccessible "bank 9" was shown, so the layout is 8 banks.

## 5. Outputs and routing [S4, S5]

| Item | Value |
|---|---|
| Outputs (Pro II) | 10: 4 headphones, stereo monitor, Bluetooth, microSD recording, 3 USB outputs |
| Outputs (Duo) | 8: 2 headphones, monitor, Bluetooth, recording, 3 USB (the front 3.5 mm headset output shares the Headphones 1 mix) |
| Output mix choices | Main Mix, Mix-Minus (digital outputs), Custom |
| Custom mix per source | Level slider, link state (linked with offset, unlinked, muted); muting clears the custom level |
| USB audio devices | USB 1: "RØDECaster Pro II Main" and "RØDECaster Pro II Chat"; USB 2: "RØDECaster Pro II Secondary" |
| USB multitrack channel layout (16 channels) | 1-2 Mix L/R, 3 to 6 XLR/TRS 1 to 4, 7-8 Bluetooth, 9-10 SMART pads, 11-12 USB Main, 13-14 USB Chat, 15-16 USB Secondary |
| Names when multitrack is off or on | "Main Stereo" or "Main Multitrack" on macOS; "Main" on Windows in both cases |
| Which USB interface offers what | Multitrack only on USB 1 Main; app and SD-card data transfer only on USB 1; iOS (Lightning cable, MFi) only on USB 2; mix-minus and custom routing on both |
| Mix-minus defaults | On for USB Chat, USB 2 and CallMe |
| Virtual devices (from 1.3.4, Windows and macOS) | Game, Music, A, B; USB 1 input set to "Expanded"; the host then uses "System (RODECaster)" instead of Main |
| Headphone sensitivity types | High sensitivity, low sensitivity |
| Monitor options | Auto-mute output, auto-mute Bluetooth output, fixed output level (line level) |

## 6. Recording [S6, S14]

| Item | Value |
|---|---|
| Sample format | 24 bit, 48 kHz |
| Targets | microSD and USB drive at once; or computer over USB |
| Multitrack mode | Off, pre-fader, post-fader; bypass of channel processing; the stereo mix is always recorded post-fader and processed |
| REC button modes | Press to pause (default, long press stops), or press to stop (long press pauses) |
| Minimum length | 3 seconds |
| Markers | Tap the timer; pause drops one (1.0.2) |
| Playback jumps | 15 s and 30 s, marker to marker |
| Container details (file naming, folder layout, multitrack file format) | not published; read from the device |
| Export presets in the app | Podcast platform presets or custom: format, sample rate, bit rate, loudness (loudness and bit depth since app 2.0.99) |

## 7. Shows and storage [S1]

A show contains channel setup, mixer, SMART pads, processing, effects and device configuration. It is exported
to microSD or USB drive from the Show icon or Settings, Show, Export, and imported the same way. Menu path of the
factory reset: Settings, System, Information, View Device Information, Erase and Reset Device.

## 8. System, time and timers

| Item | Value | Source |
|---|---|---|
| Dim timer choices written by OpenStentor | never, 30 s, 1, 5, 15, 30 min (not documented by RØDE: see [values.md](protocol/values.md#8-settings)) | OpenStentor code |
| Screen and button brightness | percentages; documented only as "brightness" | S9 |
| Theme count written by OpenStentor | 2 | OpenStentor code |
| Time and date | set at first boot, NTP synchronisation, optional display on the home screen | S1, S14 |
| Power button | double press shuts down (1.0.6) | S14 |
| Beta firmware | Settings, System, Information, View Device Information, tap the black box about a dozen times | S8 |

## 9. Network and CallMe [S11, S14, S20]

| Item | Value |
|---|---|
| Registration | Unit must be registered on RØDE's account portal |
| Requirements | Firmware 1.6.5 or later and RØDECaster App 2.0.98 or later |
| Call types | RØDECaster to RØDECaster by unique code; web browser guest by URL and QR code; SIP (Pro tier) |
| Plans | Lite (free), CallMe, CallMe Pro. Lite: 10 hours a month of RØDECaster-to-RØDECaster and a 5 hour web trial; mid tier adds a second contributor and unlimited calls; Pro adds SIP and three channels (launch announcement) |
| Call length | One hour on Lite and mid plans, extendable by the host for another hour, with a warning at the hour |
| Queue | Up to two callers while one is live |
| SIP | UDP, TCP, TLS, auto-answer, custom quick dials, Opus, G.722, G.711, PCM, adjustable jitter buffer, RFC 7198 |
| Icecast | "CALLME ICECAST" output since 1.7.4 beta |
| Recording | CallMe channels are in microSD multitrack files, not in USB multitrack |
| Wi-Fi | WEP supported from 1.0.4; WPA3 networks hidden from scan list (1.6.6); special characters in SSID or password fixed in 1.6.4 and 1.6.6 |
| Security | End-to-end encrypted, peer-to-peer where possible, relayed (still encrypted) behind strict firewalls; call metadata is stored by RØDE |

## 10. MIDI [S3, S6, S18]

- REC button: CC 17, MIDI channel 1, value 1 for On and 0 for Off. Documented in the user guide [S6] and confirmed as
  send and receive by RØDE's help article.
- Control messages the console receives, from RØDE's help articles (second-hand, to verify on hardware): pad bank CC 0,
  channel button CC 20 on channels 1 to 6 (Duo 1 to 4), listen CC 24, mute CC 27, pad CC 35, pad colour CC 37 with values 1 to 127.
- The device appears in the computer as "RØDECaster Pro MIDI" on USB 1 according to the user guide; the help article
  summary calls it "MIDI Function" in DAWs.
- MIDI must be enabled in system settings.

## 11. Duo compared with the Pro II [S12, S19]

| Item | Pro II | Duo |
|---|---|---|
| Combo inputs | 4 | 2 |
| Headphone outputs | 4 | 2 plus a front 3.5 mm TRRS headset jack |
| Physical faders | 6 | 4 |
| Virtual faders | 3 | 3 (5 after 1.7.3 according to the release notes, unconfirmed) |
| Mixer channels | 9 | 7 (9 after 1.7.3) |
| Pads | 8 per bank | 6 per bank |
| Outputs | 10 | 8 |
| Wireless receivers | 2 | 1 (up to two transmitters) |
| Preamps, processing, USB, CallMe | same | same |

## 12. What recent firmware changed (1.6.x to 1.8.x) [S14]

| Version (date as listed) | Change |
|---|---|
| 1.8.1 beta (2026-12-09) | Faster, more stable RØDECaster Studio login and upload |
| 1.8.0 beta (2026-11-26) | Upload of recordings to RØDECaster Studio; auto-mute fix with wireless and Sync |
| 1.7.7 (2026-10-21) | Auto-mute fix with Sync |
| 1.7.6 (2026-09-23) | Sync with RØDECaster Video and Video S (their firmware 1.4) |
| 1.7.5 beta (2026-09-03) | Sync fixes |
| 1.7.4 beta (2026-07-15) | CallMe Icecast; auto-mute from wireless channels fixed |
| 1.7.3 (2026-03-11) | RØDECaster Sync; Wireless channel type; USB multitrack follows mixer layout (CallMe and Wireless included, new ASIO and virtual device driver); two virtual faders added to the Duo |
| 1.7.0 beta (2026-01-28) | Quick Dial status display; CallMe Lite outgoing fix; compressor ratio coefficient fix |
| 1.6.9 beta (2025-12-04) | Censor level trim; CallMe connection logic; wireless receiver activation fix |
| 1.6.8 (2025-10-28) | Delete warning on Quick Dials; USB 2 distortion fix |
| 1.6.7 beta (2025-09-22) | Faster auto switching with RØDECaster Video; CallMe Lite incoming calls skip slot choice; trigger-mode switching playback fix |
| 1.6.6 (2025-08-19) | CallMe hours decrease only while hosting on Lite; Wi-Fi special characters; WPA3 hidden |
| 1.6.5 (2025-07-30) | CallMe final; Wireless MICRO CAMERA receiver on USB 2; drag-and-drop responsiveness |
| 1.6.4 beta (2025-07-10) | CallMe in pad back-channel options; older show import handling |
| 1.6.3 beta (2025-07-01) | CallMe (up to 3 stereo channels); simultaneous Wi-Fi and Ethernet; markers while paused |
| 1.5.0 and later | Wireless receivers on USB 2 (1.5.0); virtual device inputs (1.4.4); full list in the source |

Desktop app: RØDECaster App 2.0.94 (2025-05-08) is the first release under that name; 2.0.99 added loudness and
bit depth to export; 2.0.103 added a trimming tool for partial exports; 2.0.111 added loading recordings from a
local folder [S17].

## Contradictions between sources

1. Duo mixer size: the Duo guide says 4 physical and 3 virtual faders (7 channels); firmware 1.7.3 says two virtual
   faders were added for a 9-channel mixer.
2. Data sheet sample rate: one copy seems to list several rates; the rest of RØDE's material says 48 kHz only.
3. App naming: the desktop app is called RØDECaster App in the newest guides and RØDE Central in older guide
   pages; RØDE's release-notes page names "RØDE Central" as a separate product that also hosts the RØDECaster App notes.
4. CallMe Lite hours: the launch announcement gives 10 hours a month, the user guide gives a one-hour call length, and
   firmware 1.6.6 says remaining hours decrease only while hosting.
5. Dates: one source placed a CallMe Quick Dial fix in March 2026; the release notes list it under 1.7.0 in January 2026.
6. MIDI device name: the user guide says "RØDECaster Pro MIDI", a help article says "MIDI Function".
