# Checks to make on a real console

Each line settles one item marked "likely" or "unknown" in [values.md](values.md). Do it on the console, read the
property in OpenStentor's read-only view, and compare. Write the result, the model and the firmware version next to the
line. Nothing here requires writing to the console from the computer, except the lines marked **W**.

Before starting: save the current show on the console, and turn the monitors down.

## Inputs

- [ ] Input 1, turn the gain fully down then fully up: expect `inputMicrophoneGain` = 0 then 76.
- [ ] USB 1, turn its level fully down then fully up: note the two limits of `inputDigitalGain`.
- [ ] Input 2, choose Instrument, turn the gain fully down then up: note the two limits of `inputInstrumentGain`.
- [ ] Pair a wireless transmitter: expect `inputType` = 3 and `inputMicrophoneType` = 11, and note `txDeviceType` for the
      model.
- [ ] On that transmitter, step through the GainAssist choices: expect `txGainAssist` = 0 Auto, 1 Dynamic, 2 Off.

## Outputs and levels

- [ ] Outputs, set CallMe 2 to main mix: expect the twelfth `MIXMINUSES` node (index 11) to go from 1 to 0. Same for
      CallMe 3 and index 12.
- [ ] Turn headphone knob 2 only: expect the second `POT` node (index 1) to change.
- [ ] In a custom mix, drag one source down on the console screen: expect one `MIX` cell to change, with its anchor
      unchanged and `level` different from it.
- [ ] Move fader 1 to the 0 dB mark printed on the console: expect an anchor between 0.66 and 0.74.
- [ ] **W** Fader 1 at half, quiet sound playing: send `mixUnlinkRequest` on its 13 cells, then levels 0.4 and 0.6 with the
      current anchor, then `mixLinkRequest`: expect smooth level changes, no cut, and a return to the fader level at the end.
- [ ] **W** The short cut heard while a mix level is dragged in the application (heard by the owner of a Pro II on Headphones 1,
      December 2026, cause unknown). Save the show first. On the Computer output, which this computer can record: play a steady
      tone on one channel, record the output, then try apart, two seconds between each: the switch from "Everything" to "My own
      choice" alone; `mixUnlinkRequest` alone; one level write; 5, 20 and 60 level writes a second over the same range. Look in
      the recording for a gap or a step in the level at each of them. Up to 0.7.0 the application sends the
      unlink once, then one level write for each movement of the pointer; after it, the movements that come together make
      one write, with the newest position.

- [ ] **W** Listen mode and the mixes. Headphones 1 in "My own choice" (`outputMixMinus` = 2), a source that makes sound
      with its own level (cell unlinked, level written and read back), then press Listen on one channel: expect
      `channelCueEnable` true on it, and note what Headphones 1 plays. Repeat for Headphones 2, 3 and 4, the speakers,
      Bluetooth, the computer outputs and Recording, with several channels listened and with the output in main mix.
      Settles which outputs play the listened channels instead of their mix. Then change `outputPrefader` and press
      Listen again: note whether the listened channel is taken before or after its fader. Release Listen: expect the
      mix back at once. Last, "Turn listening off" in the Mixes page with several channels listened: expect every
      `channelCueEnable` false and no other change, then Undo to light them again.

## Processing

- [ ] Pan input 1 fully left, then 50 % right: expect `channelPan` = 0.0, then 0.75.
- [ ] Set Depth to 100 %, Sparkle and Punch to 0 %: expect `channelDepth` = 1.0, `eqLowGain` = 0.625, `aphexAEMix` = 0,
      `compressorGain` = 0.
- [ ] If the advanced screen has wider or narrower high-pass range buttons, press each: note whether `hpfHigherOn` or
      `hpfLowerOn` becomes true and what the frequency shows.
- [ ] Master Compellor: note the four values on screen next to the stored ones. Expect -19.8 dB, 1 ms, 20.3 ms and 2.0 dB
      for 0.67, 0.5, 0.38 and 0.22.
- [ ] Output delay at 500 ms: expect `masterDelaySeconds` = 0.5.
- [ ] Save a user preset on channel 1: expect `channelCurrentFxPreset` = 3 and a new `FXPRESET` with `fxPresetIdx` = 3; note
      the order of the fields of `fxPresetContents`.
- [ ] Apply the Neutral preset, then Broadcast, to an input set to Dynamic, then to one set to Condenser: note Depth,
      Sparkle and Punch each time.
- [ ] Channel echo delay at its maximum: expect `echoDelay` = 1.0, and note the time shown or heard (expected: 1 second).
- [ ] Robot level of an effect pad: move it on the console and note `robotLevel` and what it does. The pad editor shows it and never changes it; copying, moving, swapping and importing a pad carry its value along.
- [ ] Robot voice pad, step through its three choices: expect `robotMix` = 0, 0.333, 0.667, and note the names. Same for the
      five reverb sizes with `reverbModel` = 0, 0.2, 0.4, 0.6, 0.8.

## Pads

- [ ] Sound pad, gain fully down then fully up: note the two limits of `padGain`.
- [ ] MIDI pad, step through "send on": expect `padTriggerSend` = 0 press, 1 release, 2 both.
- [ ] Call pad, step through the slots: note `padSIPCallSlot` for each choice.
- [ ] Play a sound pad: expect `padActive` true while it plays; note whether `padProgress` goes from 0 to 1 and back to 0 at the end, and how often it changes.
- [ ] Press each of the eight pads once: expect `padButtonPressed` on `PADBUTTON` nodes 0 to 7, in reading order.
- [ ] During a call, use the flash function of a call pad: note `padSIPFlashState`.

## Recorder, player and storage

- [ ] Set recordings to each quality in turn, if the console offers a choice: note `recordingCompressionQuality`.
- [ ] While recording, press the marker button on the screen: expect `requestDropMarker` to change; note the value.
- [ ] Remove the SD card: expect `recordState` = 3 and the first `storageVolumeState` to end in `0|0|0`.
- [ ] Insert a card that is not formatted for the console: expect the first `storageVolumeState` to end in `1|0|0`.
- [ ] Play a recording on the console, pause it, jump forward, change the speed: note `playerState` when paused (expected 1),
      `playerJumpToSample` (expected: position in seconds x 48000) and `playerSpeed` for each speed.
- [ ] Delete a test recording on the console: expect `requestDeleteUID` to take its `recordingUID`.
- [ ] Export a show to the SD card: expect `showControlProgress` to go from 0 to 1 and `showControlLastError` = 0.
- [ ] Export a show with no card and no drive: expect `showControlLastError` = 8.

## Several consoles

- [ ] Where the SD card reader hangs. It decides whether a card can be attributed when two consoles are connected; until
      then its proof counts as missing. One console is enough, and the command only reads `/sys`. On the Recordings page,
      start the copy of a long recording to this computer and, while it runs, type:

      ```sh
      for d in /sys/bus/usb/devices/*-*; do case "$(cat "$d/idVendor" 2>/dev/null)" in 19f7|05e3) echo "$(cat "$d/idVendor"):$(cat "$d/idProduct") $(readlink -f "$d") port $(basename "$(readlink -f "$d/port")") peer $(basename "$(readlink -f "$d/port/peer")")";; esac; done; readlink -f /sys/class/block/sd?
      ```

      Expect one line `19f7:…` for the console, one line `05e3:0764` for the reader, then the disks. Note whether the
      reader (a) has the path of the console at the beginning of its own, (b) has the port of the console as its peer, or
      the other way round, (c) shares with it a hub (`05e3` or another, the parent folder) that nothing else uses, or
      (d) none of these. In the cases (a) to (c) the card is attributed for certain. In the case (d) it is only when it
      appears while a single console is connected: say so in [consoles.md](../architecture/consoles.md).
- [ ] Two consoles, both connected: the same command, plus `ls -l /sys/class/hidraw/*/device`. Expect two `19f7` lines
      with different paths, and each disk below one of them.

## Settings

- [ ] Change the theme on the console: expect `themeId` to change; note one code per theme.
- [ ] Step through the dim timer choices: expect `screenDimAfterSeconds` = 0, 30, 60, 300, 900, 1800, and note any other.
- [ ] Change the listen (solo) settings: expect `outputPrefader` = 1 before the fader, 0 after; note `channelListenSource`.
- [ ] With Broadcast metering and a compressor, gate or de-esser at work, read the state before and during speech: note every property that changes besides the `METER` levels and peaks. Expected: none, so no gain reduction can be shown.
- [ ] Output delay: note whether a headphone output, the speakers or a USB output is late as well as the main mix, and whether any other property holds a delay.
- [ ] Choose each source offered for the meters on the home screen: note `assignableMeterSource`.
- [ ] Connect a phone by Bluetooth, play music, then take a call: note `btConnectedType` each time.
- [ ] Pair a RØDECaster Video with RØDECaster Sync: note `rcSyncState` at each step, and `rcSyncDeviceModel`.

## Models

- [ ] Pro II: note the product id for each combination of USB 1 input and multitrack output (expected: `0037`, `0092`,
      `0078`, `0094`).
- [ ] Duo: same (expected: `0050`, `0093`, `0079`, `0095`), and `boardType` = 1.
- [ ] Streamer X, if available: note `boardType`, `systemName`, product id and the number of `MIX` nodes divided
      by the number of `INPUTSOURCE` nodes.
