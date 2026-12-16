# Roadmap

Each epic lists its stories and what "done" means. Order is the planned order of work.

## E1. Two-way control

Drive the console from OpenCaster, with the console's echo as the source of truth.

- Map every write of the console's settings to a typed API in `opencaster-device`.
- Fader levels: virtual faders (`FADER.faderLevel`) and channel levels (`MIX.mixLevelWithAnchor`,
  13 outputs per source, linked by `mixLink`).
- Mute, solo, listen, cue, talkback per channel.
- Optimistic UI with rollback when the console does not echo the change within 500 ms.
- Rate limiting while dragging (at most one write per frame per control).
- Levels shown and entered in dB, like the console screen: calibrate the fader curve
  (position 0 to 1 → dB, −∞ at the bottom) against readings taken on the console, and keep the
  calibration table in the simulator tests.

Done: every control on the Console page works both ways on real hardware, with simulator tests
for each write.

## E2. Inputs and microphones

- Input source per channel (`channelInputSource`), with human names for the 30 sources.
- Microphone gain, phantom power, microphone type, instrument and line modes, phase flip.
- Every gain in dB with the console's own range and step (input gain, digital and instrument
  gain, pad gain, processing make-up gains), with fine adjustment from the keyboard and the wheel.
- Wireless inputs (serial hidden by default).
- Input colours and custom channel names.

Done: a channel can be fully set up from OpenCaster without touching the console.

## E3. Channel processing

- APHEX (Compellor, Aural Exciter, Big Bottom), EQ (low, mid, high), compressor, noise gate,
  de-esser, high-pass filter, depth, sparkle, punch.
- Simple and advanced modes, bypass, FX presets.
- Graphs for EQ curve and compressor transfer, live gain reduction from meters.

Done: every processing parameter exposed by the console is editable, with value units
(dB, Hz, ms, ratio) matching the console screen.

## E4. Smart pads

- Pad grid: 8 banks of 8, names, colours, play modes (one-shot, toggle, hold, loop, replay).
- Sound pads: send audio files to the console (mass storage transfer mode), trim, gain,
  fade in and out, back-channel routing.
- FX pads (reverb, echo, voice disguise, robot, pitch), mixer pads (fade, ducking, censor),
  trigger pads (MIDI and keyboard).
- Pad recorder, copy and move between banks, import and export of a whole bank.
- Play state and progress shown live.

Done: a full pad set can be built, saved and restored from OpenCaster.

## E5. Shows

- Restore a saved show: compute the difference with the live state, skip live and
  credential properties, apply in order, verify the echo, report what failed.
- Compare two shows, rename, delete, duplicate.
- Native show slots when an SD card is present (`SHOWS`, `SHOWCONTROL`).
- Automatic backup when the console connects (optional, with retention).

Done: save, change everything, restore, and the console is back to the saved state.

## E6. Mixes and outputs

- Headphone mixes (4), monitor mix, mix-minus per output, USB 1 and USB 2 mixes.
- Streamer X mixes and presets.
- Master channel: Compellor, delay, output levels.
- Ducker and emergency mute.

## E7. Console settings and system

- Screen brightness, dim timer, button brightness, theme.
- Recording: see E7a.
- Network and Bluetooth status and pairing (credentials never logged).
- Firmware version check against the latest release, with a link to the official updater.

## E7a. Recordings and storage

- Recordings page and `opencaster recordings`: recorder state and elapsed time, record button
  (press and release of `RECBUTTON.recButtonPressed`, like the hardware button), marker,
  storage volumes (SD, USB, internal) with free space and recording destination, recordings
  list with date, duration and folder. Done in the simulator and headless tests.
- Download recordings from the SD card; delete, erase, eject and format stay out until each
  write is understood.

To verify on hardware:

- `RECORDER.recordState` values: `0` read with a card and no recording, `3` without card;
  `1` (recording) and `2` (paused) are assumed.
- `RECORDER.requestRecordState` values: `255` without card, `3` after a recording on SD.
- The three flags of `STORAGEVOLUME.storageVolumeState` (`capacity|free|f1|f2|f3`), read as
  removable, mounted and formatted; volume kinds assumed from position (0 SD, 1 USB, 2 internal).
- The fields of `RECORDING.recordingContent` after the duration.
- `RECORDER.requestDropMarker` = 1 drops a marker, and is ignored while not recording.
- The press of `recButtonPressed` starts and stops a recording without side effect.
- SD card transfer mode (`SYSTEM.transferModeType` for the SD card) before any download.

## E8. Computer integration

- PipeWire: name virtual channels after the PC streams feeding them, per-application routing.
- Soundboard on the PC, launched from console pads through MIDI.
- Keyboard shortcuts and scripts triggered by pads (Wayland: through the portal or ydotool).
- System tray, start at login, notifications when the console disconnects.

## E9. Interface

- Console page drawn after the real hardware: strips, pads, encoder, screen area.
- Channel detail panel (input, processing, routing) opened from a strip.
- Meters at frame rate, with peak hold, in dBFS: the console sends no levels over the control
  interface, so they are computed from the USB multitrack audio (PipeWire on Linux), one meter
  per channel plus main, USB and headphone buses, with clip indication.
- Keyboard navigation, screen reader labels on every control, high-contrast check.
- French translation (`@tr` is already used everywhere), then other languages.

## E10. Platforms and packaging

- macOS and Windows transports (hidapi or native HID), freeze-protection equivalent checks.
- Flatpak, RPM (Copr), AUR, Debian package, AppImage; signed release builds from CI.
- udev rule installed by the packages.

## E11. Quality

- Simulator grows with each epic (MIX blocks, pads, processing) so every feature has
  integration tests.
- Recorded real sessions replayed in tests (credentials stripped).
- Coverage threshold enforced in CI, fuzzing of the decoder with `cargo fuzz`.
- User documentation and protocol notes.
