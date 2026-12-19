# Meaning of the console values

What each value of the console's property tree means: codes, ranges, units, curves and defaults. The facts OpenStentor
needs to talk to the console, gathered for interoperability.

## How to read the tables

Certainty is one of:

- **confirmed**: observed on a real console or in a capture of its traffic;
- **decoded**: established by study, not yet seen on a console;
- **likely**: the best reading of the evidence, not proven;
- **unknown**: no usable evidence.

The last column says where a reader can check the value. It is not the history of how each value was found, and it uses
these short names:

| Name | Source |
|---|---|
| dump | state tree of a Pro II on firmware 1.7.7 (`crates/device/fixtures/rodecaster-pro-ii-1.7.7.json`) |
| capture | USB exchanges of our own Pro II, firmware 1.7.7, some of them recorded while RØDE's application was running |
| [AC] | ShaunPreece/AccessCaster (GPL-3.0), `docs/RODECASTER_PROTOCOL.txt` and its pad tables (measurements on Pro II and Duo, 1.7.3 to 1.7.7) |
| [MCP] | scottdsauer/rodecaster-mcp (MIT), `docs/DUO-PROTOCOL.md` and `docs/PRO2-PROTOCOL.md` (screen readings, Duo 1.7.7 and Pro II 1.8.0) |
| [LC] | GrantAbell/LinCaster (MIT or Apache-2.0), `docs/USB_PROTOCOL.md` and `docs/ARCHITECTURE.md` (Pro II) |
| [CM] | gcdkgrnvle/companion-module-rode-rodecaster2 (MIT; capture on a Pro II 1.7.3) |
| [YR] | Yeradon/rodecaster-protocol (MIT) |
| rcp2-cli | x1h0/rcp2-cli (MIT) |
| CasterManager | ernestoacostame/CasterManager (MIT) |
| alsa-ucm-conf | alsa-project/alsa-ucm-conf (BSD-3-Clause) |

"Writable" below means that one of these sources writes the property and that the console acts on it. The projects are
thanked in [CREDITS.md](../../CREDITS.md).

The program knows a few more values. They are in the code, marked `Decoded` or `Likely` until a console confirms them.

## 1. Values that matter most

1. Source ids, microphone types and output order are fully known (sections 2 and 3). The output order is **not** "main,
   headphones, USB": it starts with the four headphones.
2. A mix level is `level|anchor`. The anchor is the fader position; the level can carry an offset from it, so a
   **negative level is not a stored magnitude**, it is an offset that ends below zero, heard as silence (section 4).
3. All processing units are known, including the rounding the console screen applies (section 5).
4. `padPlayMode` is 0 toggle, 1 hold, 2 one shot (section 6).
5. `transferModeType` is 1 for the SD card and recordings, 2 for pad sounds (section 7).

## 2. Inputs

### 2.1 Source ids

`inputId`, `channelInputSource`, the rows of the `MIX` matrix and `padEffectInput` all use this numbering.

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `channelInputSource` | -1 | no source on this channel | confirmed | capture: written when a channel is emptied |
| `inputId` | 0 to 3 | combo inputs 1 to 4 (on a Duo, 2 is the headset input) | confirmed | [AC] |
| `inputId` | 4, 5, 6 | stereo pairs: inputs 1+2, 2+3, 3+4 | confirmed | [AC] heard them. Only 4 is valid on a Duo |
| `inputId` | 7 | USB 1 (main; "System" when virtual devices are on) | confirmed | [AC], [MCP] |
| `inputId` | 8 | USB 1 chat | confirmed | [AC], [MCP] |
| `inputId` | 9 | USB 2 | confirmed | [AC] |
| `inputId` | 10 | Bluetooth | confirmed | [AC], capture |
| `inputId` | 11 | sound pads | confirmed | [AC], [MCP] |
| `inputId` | 12, 13 | virtual devices Game and Music | confirmed | capture moved the faders of both |
| `inputId` | 16, 17, 18 | CallMe 1, 2, 3 | confirmed | dump: `inputSipCallSlot` 0 to 2; [AC] for 16 |
| `inputId` | 19, 20 | wireless transmitters 1 and 2 | confirmed | dump: `inputType` 3; [MCP] for 19 |

Linking two inputs is done by putting the pair's own id on a channel: write -1 to both channels, then the pair
id to the lower one. The pair uses its own `INPUTSOURCE` node for gain, phantom power and microphone type (confirmed,
[AC]).

### 2.2 Microphone type

`inputMicrophoneType` is the setting the user chooses; `inputType` follows from it.

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `inputMicrophoneType` | 0 | Line-in | confirmed | [AC]; dump: goes with `inputType` 2 |
| `inputMicrophoneType` | 1 | Instrument | confirmed | [AC] |
| `inputMicrophoneType` | 2 | Dynamic (generic) | confirmed | [AC] |
| `inputMicrophoneType` | 3 | Condenser (generic) | confirmed | [AC]; dump: phantom power on |
| `inputMicrophoneType` | 4 | PodMic (factory value) | confirmed | [AC] |
| `inputMicrophoneType` | 5 | Broadcaster | confirmed | [AC] |
| `inputMicrophoneType` | 6 | Procaster | confirmed | [AC] |
| `inputMicrophoneType` | 7 | NT1 | confirmed | [AC] |
| `inputMicrophoneType` | 8 | NT1-A | confirmed | [AC] |
| `inputMicrophoneType` | 9 | RE20 | confirmed | [AC] |
| `inputMicrophoneType` | 10 | SM7B | confirmed | [AC] |
| `inputMicrophoneType` | 11 | Wireless; set by the console, never offered | confirmed | dump (ids 19 and 20) |
| `inputType` | -1 | source without preamp | confirmed | dump |
| `inputType` | 0 | microphone path | confirmed | dump, [AC] |
| `inputType` | 1 | instrument path | confirmed | [AC] |
| `inputType` | 2 | line path | confirmed | dump, [AC] |
| `inputType` | 3 | wireless | confirmed | dump |

Do not write `inputType`: write `inputMicrophoneType` and the console derives the path ([AC]).

**Choosing a type also changes the preamp gain**, so a gain must be written after the type. Gains applied by the console
([AC], confirmed): Dynamic 45 dB, Condenser 25, PodMic 50, Broadcaster 27, Procaster 50, NT1 30, NT1-A 31, RE20 51,
SM7B 55. Line-in leaves the gain alone. Instrument sets `inputInstrumentGain` to 20 and leaves it there afterwards. On a
Duo the type also sets phantom power.

### 2.3 Gains and switches

| property | code or range | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `inputMicrophoneGain` | integer, 1 dB steps | preamp gain, writable | confirmed | capture: 40 then 39 written; [AC] |
| `inputMicrophoneGain` | 0 to 76 | range | likely | published preamp range; [AC] offers the same bounds |
| `inputDigitalGain` | integer, dB, signed | level of line and digital sources (USB, Bluetooth, chat), writable | confirmed | [AC]: -10 to 0 raised the output by 10.0 dB; dump: -12 on USB sources, 23 and 25 on line inputs |
| `inputDigitalGain` | limits | range | unknown | -12 to 25 observed |
| `inputInstrumentGain` | integer, dB | instrument gain, writable | confirmed | [AC]; limits unknown |
| `inputPower` | -1, 0, 1 | no phantom power on this source, off, on; writable | confirmed | dump, [AC] |
| `inputPhaseFlip` | bool | polarity inverted; writable | confirmed | [AC] |
| `inputColour` | `AARRGGBB` text | channel colour; writable | confirmed | capture |
| `inputSipCallSlot` | -1, 0 to 2 | CallMe slot of the source | confirmed | dump |
| `inputRcvAudioSourceType` | -1 observed | audio source of the paired video unit | likely | name; codes unknown |

### 2.4 Wireless transmitters (`RADIO/RADIOTX`)

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `txDeviceType` | -1 | none | confirmed | dump |
| `txDeviceType` | 0, 1, 2, 3, 4 | Wireless GO II, Wireless PRO, Wireless ME, Interview PRO, Wireless GO | likely | order of RØDE's product list; never seen with a transmitter |
| `txGainAssist` | 0, 1, 2 | Auto, Dynamic, Off | decoded | dump: 2 when nothing is paired |
| `txConnected` | bool | the transmitter is connected now | likely | name; false in the dump. Whether `txDeviceType` keeps its value while the transmitter is away is unknown |
| `txBatteryLevel` | integer | battery of a connected transmitter, read as 1 to 100 percent | likely | name; 0 in the dump and read as "not reported". The scale is not established |
| `txChargingState` | bool | the transmitter is charging | likely | name |
| `txRecord` | bool | the transmitter records on its own memory | likely | name |
| `txRemoteMute` | bool | the transmitter is muted from the console | likely | name |
| `txSignalQuality`, `txRssi` | integers | quality and level of the radio link | unknown | names; 0 in the dump. Scale and unit unknown: shown as sent in advanced mode, never turned into bars or a verdict |
| `txPad` | bool | unknown | unknown | name; false in the dump |
| `txDeviceSN` | text | serial number of the transmitter | confirmed | [MCP]: redacted by the server; sensitive, read only after the user asks, never logged or exported |
| `txConnectionId` | 0, 1 | slot, in the order of the sources: slot 0 is `inputId` 19 and slot 1 is `inputId` 20 | likely | dump |
| `radioPair`, `radioPaired`, `radioUnpair`, `rxRadioId` | -1, 0, "" , "" | pairing and unpairing, and the id of the built-in receiver | unknown | dump. Never written by OpenStentor: pairing is done on the console |
| `channelWirelessMute` (`CHANNEL`) | bool | the console asks the transmitter paired to this channel to stop sending | decoded | [AC]; read only here, never written by OpenStentor, never seen with a transmitter |

The Pro II has two receivers (slots 0 and 1) and the Duo one; the state lists two `RADIOTX` nodes on both, so the
application shows the number its model has. No property carries a name of the transmitter that a person gave it: the
model is the only name the console can send.

## 3. Outputs and routing

### 3.1 Output order

There are 13 outputs. `MIX` cells are `13 * source + output`, and `MIXMINUSES` has one node per output in this order.

| output | meaning | certainty | can be checked with |
|---|---|---|---|
| 0 to 3 | headphones 1 to 4 (a Duo only has 1 and 2, but keeps the numbering) | confirmed | [AC], [YR] |
| 4 | monitor (speakers) | confirmed | [AC], [YR] |
| 5 | recording (stereo mix) | confirmed | [AC], [YR] |
| 6 | Bluetooth | confirmed | [AC], [YR]; dump: mix-minus on by default |
| 7 | USB 1 | confirmed | [AC] measured its level through this cell |
| 8 | USB 1 chat | confirmed | [AC], [YR]; dump: mix-minus on |
| 9 | USB 2 | confirmed | [AC], [YR]; dump: mix-minus on |
| 10 | CallMe 1 | confirmed | [AC]; dump: mix-minus on |
| 11, 12 | CallMe 2 and 3 | likely | [YR]; dump: same defaults as 10 |

The default `outputMixMinus` pattern of the dump (on for 6 and 8 to 12) fits this order exactly: it is on for every
output that leads to someone who is also a source. USB 1 main is the exception.

Always compute the number of outputs from
the tree.

### 3.2 Output mode and cell state

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `outputMixMinus` | 0 | main mix | confirmed | [AC], [CM] |
| `outputMixMinus` | 1 | mix-minus | confirmed | [AC], [CM] |
| `outputMixMinus` | 2 | custom mix | confirmed | [AC], [CM] |
| `mixLink` | bool | the cell follows the fader; set by the console, do not write | confirmed | [AC] |
| `mixLinkRequest` | trigger | asks the console to link the cell; level returns to the fader | confirmed | [AC], [CM] |
| `mixUnlinkRequest` | trigger | asks the console to unlink; the current level is kept | confirmed | [AC], [CM] |
| `mixDisabled` | bool | the source is excluded from this output; writable | confirmed | [AC] |
| `mixMute` | bool | muted in this output; set on the whole row by the channel mute | confirmed | [AC], [MCP]: linked cells only |
| `mixRcSyncLevelRequest` | double, 0.0 | level request used by RØDECaster Sync | unknown | name |

**A custom cell has no audible effect unless the output is in custom mode** (`outputMixMinus` = 2). The write is stored
and reads back all the same ([AC], confirmed).

A cell goes through three states ([CM]):

1. linked: pressing writes `mixUnlinkRequest`;
2. unlinked: pressing writes `mixDisabled` = true;
3. disabled: pressing writes `mixLinkRequest`, then `mixDisabled` = false.

The trigger format is described in section 9.

### 3.3 Monitor, Bluetooth, multitrack and headphones

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `outputMonLevel` | 0 to 1 | monitor level; writable | confirmed | [AC] |
| `outputMonFixed` | bool | fixed level on the monitor output. Writing it clears `outputMonMute` and can open the speakers | confirmed | [AC] |
| `outputMonAutoMute` | bool | mutes the monitor while a microphone is unmuted and faded up | confirmed | [AC] |
| `outputBTLevel`, `outputBTMute`, `outputBTAutoMute` | as above | same for the Bluetooth output; writable | confirmed | [AC] |
| `outputPrefader` | 0, 1 | solo is heard after the fader, before the fader | confirmed | [AC] |
| `outputMultiMode` | 0, 1, 2 | USB 1 multitrack: off, pre-fader, post-fader, with the standard USB 1 input | confirmed | [AC] |
| `outputMultiMode` | 3, 4, 5 | the same three, with the expanded USB 1 input (virtual devices) | confirmed | [AC]; dump: 5 |
| `recordingMultitrackMode` | 0, 1, 2 | off, pre-fader, post-fader | confirmed | [AC]; dump: 2 |
| `recordingCompressionQuality` | 0 observed | | unknown | dump |
| `headphoneType` | 0, 1, 2 | RØDE NTH-100, high sensitivity, low sensitivity; writable. 1 raises the output | confirmed | [AC]; capture: 0, 1 and 2 written |

#### Listen mode and the headphone mixes (likely)

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `channelCueEnable` | bool | the channel is in listen mode, its Listen key is lit; the key writes `soloPressed` on the matching `SOLOMUTEBUTTON` | confirmed | dump; our own console, December 2026 |
| effect on an output | | while at least one channel is in listen mode, Headphones 1 plays only the listened channels, at the level of their faders, and not its mix | confirmed | two observations, below |
| effect on the other outputs | | the other headphones and the speakers may do the same | likely | not tried |

Observed on a Pro II by its owner, December 2026: Headphones 1 set to its own mix (`outputMixMinus` = 2), the cell
unlinked with an own level written and received (read back correctly), and nothing was heard while six channels had
`channelCueEnable` true. Likely: these headphones played the listened channels instead of the mix. `outputPrefader` is
the setting that tells where the listened signal is taken, after or before its fader. Again on 19 December 2026 (firmware 1.7.7): Headphones 1 on
its own mix with an own level for Music, which had no effect and followed the fader while Music was in listen mode with
five other channels; with the listen key of Music off and the five others on, Music was no longer heard at all.
With every listen key off, the own level of Music was heard.
Not settled: which other outputs are
concerned (headphones 2 to 4, the speakers, others), and whether the mix returns the moment listen is off. The
check is in [hardware-checks.md](hardware-checks.md), "Listen mode and the mixes". OpenStentor says it in one line on
Headphones and Speakers, and offers "Turn listening off" with an undo; it never changes the listen mode by itself.

Changing `outputMultiMode` makes the console leave the USB bus and come back with another product id (section 10).

## 4. Fader levels

### 4.1 From position to decibels

The same 0 to 1 scale is used by `mixLevelWithAnchor` and by `faderLevel / faderMax`; 0 dB is drawn at 0.709.
The gain was measured on a Pro II by [AC] with a tone (confirmed); it is linear between these points:

| level | dB | level | dB | level | dB |
|---|---|---|---|---|---|
| 0 | silence | 0.40 | -12 | 0.66 to 0.74 | 0 |
| 0.01 | -59 | 0.45 | -9 | 0.75 | +0.25 |
| 0.05 | -54 | 0.50 | -6 | 0.80 | +1.5 |
| 0.10 | -48 | 0.55 | -4.5 | 0.85 | +2.25 |
| 0.15 | -36 | 0.60 | -3 | 0.90 | +3 |
| 0.20 | -24 | 0.61 | -2.5 | 0.95 | +4.5 |
| 0.25 | -21 | 0.62 | -2 | 1.00 | +6 |
| 0.30 | -18 | 0.63 | -1.5 | | |
| 0.35 | -15 | 0.65 | -0.5 | | |

The console screen shows no number for a fader, so this table cannot be checked by reading it.

### 4.2 Virtual and physical faders

| property | code or range | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `faderLevel` | 0 to 127 | level of a **virtual** fader; writable. The console then updates the 13 cells itself | confirmed | [AC]; capture: 40 gives 0.314961 = 40/127 |
| `faderLevel` | 0 | physical faders always read 0 here | confirmed | dump, [AC] |
| `potLevel` | 0 to 127 | position of a knob, one node per headphone output | likely | capture: one knob turned; four nodes |

Virtual faders are indices 6 to 8 on a Pro II and 4 to 8 on a Duo.

The place of a physical fader is read from the anchor of the source it plays (section 4.3); a free one tells nothing.
Not settled: whether the anchor changes as soon as a source arrives on another fader, or only when that fader moves.
Until a check says so (E05-71 of the test book), OpenStentor does not trust an anchor that has not changed since its
source arrived, and says that it does not know whether the fader is up.

### 4.3 `mixLevelWithAnchor`

Text `"<level>|<anchor>"`.

| part | meaning | certainty | can be checked with |
|---|---|---|---|
| anchor | position of the fader, in steps of 1/127 | confirmed | capture, [MCP] |
| level | what the output receives: anchor plus a constant offset | confirmed | capture, [AC], [MCP] |
| level below 0 | offset that ends below zero: silence. Not a hidden magnitude | confirmed | capture: `-0.960633\|0.464567`, `-1.063\|0.362205`, `-0.905518\|0.519685` keep the same difference, -1.4252, while the fader moves |
| `-1\|0` | source never placed on a channel | confirmed | dump, [AC] |
| level equal to anchor | no offset | confirmed | capture |

What the console does with a write (confirmed, [AC]): it keeps `written level - written anchor` as the offset and adds
it to the real fader position. So:

- `x|<current anchor>` sets the level to exactly `x`;
- `x|0` adds `x` to the fader position when the cell is linked, and sets `x` when it is unlinked;
- a write made with an **outdated anchor** lands at the wrong level.

For a cell of a custom mix: read the current value, replace the level, keep the anchor, and write `mixLevelWithAnchor` on
that single cell (decoded).

Why a naive drag of a physical channel cuts the sound and jumps back (likely): the cells stay linked, so each write
becomes an offset from a fader position the host does not know exactly, and the next fader or link event recomputes the
level. The sequence used by [CM] for a physical channel (confirmed on a Pro II 1.7.3) is:

1. `mixUnlinkRequest` on each cell of the source that is linked and not disabled; remember which ones;
2. `mixLevelWithAnchor` = `level|anchor` on those cells, with the anchor last received;
3. `mixLinkRequest` on the same cells to give control back to the fader.

Moving the real fader pushes a new anchor on the 13 cells about five times per second.

## 5. Processing

### 5.1 Conversions

`x` is the stored value, 0 to 1. `round` is to the nearest integer.

| name | display value |
|---|---|
| linear | `min + (max - min) * x` |
| gain | `min + (max - min) * round(100 x) / 100` |
| square | `min + (max - min) * x * x` |
| log | `min * (max / min) ^ x` |
| range | `-(100 - round(100 * sqrt(1 - x)))` dB |
| pan | `2 * (round(100 x) - 50)` percent, negative is left, 0 is centre |

The "gain" rounding is real: the screens of a Duo show -37.8 dB for 0.366667, -28.2 dB for 0.525 and +2.2 dB for 0.59375
([MCP]), which only this formula gives.

### 5.2 Channel parameters

All are doubles from 0 to 1 and writable. The factory column is the value of the untouched channels
of the dump.

| property | conversion | range | unit | factory value | certainty | can be checked with |
|---|---|---|---|---|---|---|
| `eqLowGain`, `eqMidGain`, `eqHighGain` | gain | -12 to 12 | dB | 0 | confirmed | [AC], [MCP] screen |
| `eqLowShelf` | square | 20 to 200 | Hz | 100 | confirmed | [AC] |
| `eqMidBell` | square | 200 to 2000 | Hz | 400 | confirmed | [AC] |
| `eqHighBell` | square | 2000 to 12000 | Hz | 10000 | confirmed | [AC], [MCP] screen |
| `hpfFrequency` | square | 20 to 200 | Hz | 70 | confirmed | [MCP] screen |
| `hpfSlope` | linear, rounded | 6 to 24, in steps of 6 | dB/oct | 12 | confirmed | [MCP] screen at 12 |
| `compressorThreshold` | gain | -60 to 0 | dB | -19.8 | confirmed | [MCP] screen |
| `compressorRatio` | square | 1.5 to 4.5 | :1 | 2 | confirmed | [MCP] screen |
| `compressorAttack` | log | 0.1 to 10 | ms | 0.7 | confirmed | [AC], [MCP] screen |
| `compressorRelease` | log | 5 to 200 | ms | 21 | confirmed | [AC], [MCP] screen |
| `compressorGain` | gain | 0 to 9 | dB | 2 | confirmed | [MCP] screen |
| `noiseGateThreshold` | gain | -60 to 0 | dB | -45 | confirmed | [MCP] screen |
| `noiseGateAttack` | log | 0.1 to 1000 | ms | 30 | confirmed | [AC], [MCP] screen |
| `noiseGateHold` | log | 50 to 2000 | ms | 50 | confirmed | [AC], [MCP] screen |
| `noiseGateRelease` | log | 50 to 2000 | ms | 200 | confirmed | [AC], [MCP] screen |
| `noiseGateRange` | range | 0 to -100 | dB | -16 | confirmed | [MCP] screen: 0.301662 is -16.0; explains the -13, -29 and -100 dB readings of [AC] |
| `noiseGateHysteresis` | linear | 0 to 1 | none (shown as 0.20) | 0.20 | confirmed | [MCP] screen |
| `deesserThreshold` | gain | -60 to 0 | dB | -19.8 | confirmed | [MCP] screen |
| `deesserRatio` | square | 1 to 10 | :1 | 3 | confirmed | [MCP] screen |
| `deesserAttack` | log | 0.1 to 10 | ms | 0.7 | confirmed | [AC], [MCP] screen |
| `deesserRelease` | log | 50 to 2000 | ms | 210 | confirmed | [AC], [MCP] screen |
| `deesserGain` | gain | 0 to 9 | dB | 0 | confirmed | [AC] |
| `deesserFrequency` | log | 1000 to 8000 | Hz | 4816 | confirmed | [AC] |
| `aphexBBTune` | square | 60 to 312 | Hz | 90 | confirmed | [MCP] screen |
| `aphexBBDrive` | linear | 0 to 100 | % | 55 | confirmed | [MCP] screen |
| `aphexAETune` | square | 600 to 5000 | Hz | 3500 | confirmed | [MCP] screen |
| `aphexAEMix` | linear | 0 to 100 | % | 55 | confirmed | [MCP] screen |
| `channelPanL`, `channelPanR` | pan | -100 to 100 | % | left, right | decoded | [AC] heard that stereo sources, linked pairs included, use these two and ignore `channelPan` |

Switches (`eqOn`, `hpfOn`, `compressorOn`, and so on) are plain booleans. `channelBypassProcessing` is true when the whole
chain is bypassed. `hpfHigherOn` and `hpfLowerOn` have an unknown meaning.

### 5.3 Simple and advanced mode

`channelAdvancedProcessing` is false in simple mode, true in advanced mode (confirmed, dump and capture).

In simple mode the three macros set ten parameters. With `d` depth, `s` sparkle, `p` punch (confirmed: equal to
the dump to better than 0.002 on the six channels where a macro had been applied):

| property | stored value |
|---|---|
| `eqLowGain`, `eqHighGain` | `0.5 + 0.125 d` |
| `eqMidGain` | `0.5 - 0.0625 d` |
| `aphexBBDrive` | `0.9 d` |
| `aphexAEMix` | `0.9 s` |
| `compressorThreshold` | `0.766667 - 0.266667 p` |
| `compressorGain` | `p / 3` |
| `deesserThreshold` | `0.583333 - 0.083333 p` |
| `noiseGateThreshold` | `0.25 + p / 6` |
| `noiseGateRange` | `sqrt(0.13 p)` |

A channel that was never edited keeps the factory values of section 5.2 even though its macros read 0.6. Moving a source
to another channel makes the console regenerate these values ([AC], [MCP]).

### 5.4 Presets

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `channelCurrentFxPreset` | -1 | none or modified | confirmed | capture: the console sends it as soon as a value changes |
| `channelCurrentFxPreset` | 0, 1, 2 | Neutral, Podcast Studio, Broadcast | confirmed | [AC] |
| `channelCurrentFxPreset` | 3 and more | user presets, by `fxPresetIdx` | likely | dump: `FXPRESETS` lists 0 to 2 only |

Order of writes: all values first, `channelCurrentFxPreset` last ([AC]).

With preset 1 (Podcast Studio) the dump shows depth, sparkle and punch at 0.75, 0.80, 0.70 on some channels and at 0.70,
0.75, 0.70 on others, according to `inputMicrophoneType`. Non-microphone sources with preset 1 read 0.6, 0.6, 0.6.

`fxPresetContents` is one text with `|` between fields. Read a real preset and find the order before writing one.

### 5.5 Effects (`EFFECTS_PARAMETERS`)

`effectsIdx` 0 to 10 are the channels' own effects; under `PADEFFECTS` it equals `padIdx` (confirmed, dump and [AC]).

| property | conversion | range | factory value | certainty | can be checked with |
|---|---|---|---|---|---|
| `reverbModel` | five positions | 0, 0.2, 0.4, 0.6, 0.8 | 0.6 | confirmed | [LC] capture; names of the sizes unknown |
| `pitchShiftSemitones` | stored as is | -12 to 12 semitones | 7 | confirmed | [AC], [LC]; not normalised |
| `distortionIntensity` | ten positions | multiples of 1/9 | 0.7 | confirmed | [LC] capture |
| `robotMix` | three positions | 0, 1/3, 2/3 | 0 | confirmed | [LC] capture; which robot each one is stays unknown |
| `robotLevel` | linear | 0 to 1 | 0 | unknown | dump |
| `voiceDisguiseOn` | bool | no parameter | off | confirmed | [LC] |

### 5.6 Master channel and ducker

| property | conversion | range | factory value | certainty | can be checked with |
|---|---|---|---|---|---|
| `masterDelaySeconds` | stored in seconds | 0 to 2 s, 0.5 ms steps | 0 | confirmed | [AC] for the unit, RØDE's guide for the range; not normalised. It is the only delay of the state: one `MASTERCHANNEL` node, and no property of an output or of its `MIXMINUSES` node mentions a delay (dump) |
| `duckerDepth` | stored in dB | -12 to 0 dB, 0.1 dB steps | -9 | decoded | [AC] heard the effect down to -90 |

## 6. Pads

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `padType` | 0 | empty | confirmed | capture |
| `padType` | 1, 2, 3, 4 | sound, voice effect, mixer, MIDI trigger | confirmed | capture, [AC] |
| `padType` | 5 | CallMe quick dial | confirmed | [AC] |
| `padType` | 6 | video (RØDECaster Sync) | confirmed | dump, [LC] |
| `padPlayMode` | 0 | toggle: one press starts it, the next one stops it | confirmed | heard by [AC] |
| `padPlayMode` | 1 | hold: plays while pressed | confirmed | heard by [AC] |
| `padPlayMode` | 2 | one shot: a press restarts it, it cannot be stopped; no loop | confirmed | heard by [AC] |
| `padReplay` | bool | true: plays from the start each time; false: pause and resume | confirmed | [AC] |
| `padColourIndex` | 0 to 11 | palette colour | confirmed | capture, [AC] |
| `padColourIndex` | -1 | no palette colour, seen on video pads | confirmed | dump |
| `padEnvStart`, `padEnvFadeIn`, `padEnvFadeOut`, `padEnvStop` | 0 to 1 | four **positions** in the sound, not durations | confirmed | heard by [AC]: 0.5 starts halfway |
| `padGain` | double, dB | gain of the sound, or of the censor beep; writable | confirmed | dump: -12.0; [AC], [LC] |
| `padGain` | limits for a sound pad | | unknown | |
| `padEffectInput` | source id | source the effect is applied to: 0 to 3 inputs, 19 and 20 wireless | confirmed | [AC], [LC] capture |
| `padEffectTriggerMode`, `padMixerTriggerMode`, `padTriggerMode` | 0, 1 | momentary, latching | confirmed | measured by [AC]. [LC] documents two of them the other way round |
| `padMixerMode` | 0, 1, 2, 3, 4 | censor, trash talk, fade in/out, back channel, ducking | confirmed | [AC], [LC] |
| `padMixerCensorCustom` | bool | own sound instead of the beep | confirmed | [AC] |
| `padMixerFadeExcludeHost` | bool | the host microphone is left out of the fade | confirmed | [AC] |
| `padTriggerSend` | 0, 1, 2 | on press, on release, on both | decoded | [LC] agrees |
| `padTriggerType` | 0, 1 | control change, note | confirmed | [AC] |
| `padTriggerCustom` | bool | own mapping. Writing false resets control, channel, on and off values | confirmed | [AC] |
| `padTriggerControl`, `padTriggerOn`, `padTriggerOff` | 0 to 127 | controller or note number, values sent | confirmed | [LC]; defaults: `padIdx`, 127, 0 |
| `padTriggerChannel` | 1 to 16 | MIDI channel | confirmed | [LC] |
| `padActive` | bool | the pad plays | likely | dump: false at rest; the program's reading, not yet seen true on a console |
| `padProgress` | 0 to 1 | position in the sound that plays | likely | dump: 0.0 at rest; name and type double. Not yet seen moving on a console |
| `padSIPFlashState` | 0 observed | | unknown | name |

`padRCVSyncPadType` (0 to 3, 6 to 10, 13 to 17, 20 to 24 and 27 to 29 captured by [LC]; the others follow the same order):

| codes | meaning |
|---|---|
| 0 to 5 | video inputs 1 to 6 |
| 6 to 12 | media A to G |
| 13 to 19 | scenes A to G |
| 20 to 26 | overlays A to G |
| 27, 28, 29 | fade to black, automatic transition, cut |

`padIdx` 56 to 63 (bank 8) on a Pro II and 42 to 47 on a Duo are the factory video pads ([AC]).

Seen on a RØDECaster Pro II 1.7.7 with no RØDECaster Video (capture, 19 Dec 2026): pressing a video pad of the bank
shown gives `padButtonPressed` true then false on its `PADBUTTON` (`0,35+slot`), like any pad, and nothing else changes:
the console keeps no "current scene" or "overlay shown" of its own. Choosing a video function on the console's screen
writes `padRCVSyncPadType`, `padName` (the console's own label, "Overlay D", "Cut") and `padColourIndex` (7 for an
overlay, -1 for a control) on the pad.

Pad button order: the first eight `PADBUTTON` nodes are the pads of the current bank in order (confirmed for pad 1 on a
Duo, [MCP]; likely for the others).

`PADRECORDER`: `padRecordStateRequest` is a trigger holding an integer. Its codes are unknown. Recording to a pad
restarted a Pro II three times out of three for [AC], so leave it alone.

## 7. Recorder, player and storage

### 7.1 Recorder

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `recordState` | 0, 1, 2 | stopped, paused, recording | confirmed | capture, [MCP] |
| `recordState` | 3 | no storage to record on | confirmed | dump; [AC]: after the card is ejected |
| `requestRecordState` | 0, 1, 2 | request stop, pause, record | confirmed | [MCP], used by x1h0/rcp2-cli and [CM] |
| `requestRecordState` | 3 | idle: the console puts it back within 5 ms | confirmed | [MCP] |
| `requestRecordState` | 255 | idle value before any request | confirmed | dump |
| `requestDropMarker` | 1 | drops a marker | likely | [CM] writes 1.0; stored as an integer in the dump |
| `recordTimeMs` | integer, ms | elapsed time, not pushed while recording (stays 0 on firmware 1.7.7); the application counts the time itself from the record state, and uses this value only when it is larger | confirmed | [MCP] |
| `recordBytesPerSecond` | bytes/s | data rate of the next recording | likely | dump: 384000 |
| `lastRecordingID` | integer | goes up at each start | confirmed | [MCP] |
| `systemRecButtonSetting` | 0 | a short press pauses, a long press stops | confirmed | [AC] |
| `systemRecButtonSetting` | 1 | a short press stops, a long press pauses | confirmed | [AC] |

### 7.2 Storage volumes

`SYSTEM/STORAGEVOLUME` nodes: 0 is the SD card, 1 the USB drive, 2 the internal pad storage (confirmed, [AC] and [LC]).
A fourth one appears while recording: it repeats the target drive with live free space ([AC]).

`storageVolumeState` is `capacity|free|a|b|c`, sizes in bytes (confirmed). It is the only reliable source: the separate
`storageVolume*` numbers and flags stay at zero.

| field | meaning | certainty | can be checked with |
|---|---|---|---|
| `a` | inserted | likely | same order as the properties `Inserted`, `Mounted`, `Formatted` |
| `b` | mounted | likely | as above |
| `c` | formatted | likely | as above |

Observed: card in place `1|1|1`; card lent to the computer `1|0|0`; card ejected `0|0|0`; empty slot `0|0|0`; internal
storage `0|1|1`. "Removable" for `a`, as some projects name it, does not fit the ejected card. All readings agree that
the volume is usable when `b` and `c` are 1.

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `storageVolumeEject` | true, false | dismounts the volume, mounts it again | confirmed | [AC]; the flag stays true until written back |
| `storageVolumeErase` | true | **formats the volume** | confirmed | [AC] |
| `storageVolumeRecDestination` | bool | recordings may go there | likely | dump, [AC] |
| `storageVolumeTransfer` | bool | no effect seen | confirmed | [AC], [LC] |

Never write to volume 2: it holds the pad sounds.

### 7.3 Transfer mode

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `transferModeType` | 0 | normal | confirmed | capture |
| `transferModeType` | 1 | the SD card, with the recordings, appears on the computer | confirmed | [LC], x1h0/rcp2-cli, CasterManager |
| `transferModeType` | 2 | the pad storage appears | confirmed | capture |
| `transferModeType` | 3 | publishes the list of shows, exposes no drive | confirmed | [LC] |
| `transferModeType` | 4 and more | ignored | confirmed | [LC] |

In mode 1 the card is **a separate USB device**: card reader `05e3:0764`, exFAT, label `RodeCaster`, recordings in
`RODECaster/<n> - <date>/` ([LC]). It is not the `Linux File-Stor Gadget` drive of mode 2. The partition appears a moment
after the disk. The console behaves as if the slot were empty until mode 0 is restored, and the card can take more than a
few seconds to come back.

### 7.4 Recordings and shows

`recordingContent` is `name|uuid|path|...|date|duration|flags`. The date is in milliseconds since 1970 UTC and the
duration, in seconds, is the field after it (confirmed, [AC], [LC]). Firmware 1.7.6 added an empty field after the path,
so find the date as the first 13-digit field. The flags are unknown. Empty slots read `|||0|0|...`.

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `requestDeleteUID` | a `recordingUID`, an integer on the `RECORDINGS` node | deletes a recording: written for recording 10, which left the list and the card; the others stayed | confirmed | capture, 18 Dec 2026, RØDECaster Pro II 1.7.7, `openstentor recording delete 10 --yes` |

No property renames a recording on the console: neither the captures, the dumps nor the other software read or write one. OpenStentor renames the copies on this computer only.
| `showControlImport`, `showControlDelete`, `showControlExportImport` | -1 idle, else a show | act on one show | likely | dump: -1; [AC] uses import |
| `showControlExport` | bool | export in progress or requested | likely | dump; [LC]: writing an index returned false and error 8 |
| `showControlNewFromDefault` | true | **restores the factory show** | confirmed | [AC] |
| `showControlNewFromDefaultMuted` | true | same, starting muted | likely | name |
| `showControlProgress` | 0 to 1 | progress | likely | name, type double |
| `showControlLastError` | 0 | no error | confirmed | factory value ([AC]) |
| `showControlLastError` | 8 | export impossible: no drive to write to | likely | [LC] got it when exporting without a drive; the dump, without storage, also reads 8 |
| `showControlLastError` | others | | unknown | |

`showControlImport` and `showControlNewFromDefault` made a Pro II stop answering in a noticeable share of trials ([AC]).

### 7.5 Player

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `playerFilePath` | path on the console | file to open: the path field of `recordingContent`, such as `/Application/sd-card-mount/RODECaster/11 - 18 Dec 2026/Stereo Mix.wav` | confirmed | [AC]; capture, 18 Dec 2026 (firmware 1.7.7) |
| `playerFilePath` | empty string | unloads the file, after `playerState` 0 | confirmed | capture, 18 Dec 2026 |
| `playerState` | 0 | stopped; the console writes it by itself, with the position back at 0, at the end of the file | confirmed | [AC]; capture, 18 Dec 2026 |
| `playerState` | 2 | plays once a file is loaded; position is pushed every 50 ms. Written while paused, it resumes from the same position | confirmed | [AC]; capture, 18 Dec 2026 |
| `playerState` | 1 | pauses while playing: the state reads 1 and the position stays (8.043 s after two seconds of pause) | confirmed | capture: 2, 1, 2 on the console's screen; written, capture 18 Dec 2026 (firmware 1.7.7) |
| sound of the player | none | while `playerState` is 2, the recording's sound does not reach the computer over USB: a 90 s capture of the 20-channel USB input during playback held only the music of the computer on the Music fader and in the main mix, nothing of the recording. It goes to the console's own outputs (headphones plugged into the console, monitor speakers, Bluetooth) | confirmed | capture, 18 Dec 2026 (firmware 1.7.7) |
| `playerState` | 3 | stored, no visible effect | likely | [AC] |
| `playerProgress` | 0 to 1 | position; advances in step with the time | confirmed | [AC]; capture, 18 Dec 2026 (2.5 s per 2.5 s) |
| `playerCurrentPositionTime` | seconds | position | confirmed | [AC]; capture, 18 Dec 2026 |
| `playerJumpToSample` | trigger holding an integer | seek, in samples at 48 kHz: written 288000 (6 s) while playing, the position jumped from 2.03 s to 6.09 s and kept playing | confirmed | capture, 18 Dec 2026, RØDECaster Pro II 1.7.7, `openstentor recording seek 11 6` |
| `playerSpeed` | 0 observed | | unknown | dump |

## 8. Settings

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `screenDimAfterSeconds` | 0, 30, 60, 300, 900, 1800 | never, or that many seconds | confirmed | capture: 0 written |
| `screenBrightness`, `activeButtonsBrightness`, `inactiveButtonsBrightness` | 8 to 255 | brightness, shown as a percentage of 255; 8 is the lowest value offered | confirmed | capture |
| `autoBrightness` | 0, 1 | ambient light sensor | confirmed | [AC] |
| `metering` | 0, 1 | default meters, broadcast meters | confirmed | [AC] |
| `broadcastMeters` | bool | sends the meters to the computer | likely | [MCP]: no meter traffic while false |
| gain reduction | none | what the compressor, the gate and the de-esser take away, drawn by the console in Broadcast metering: no property of the state carries it. The `METER` nodes hold `meterLevelL`, `meterLevelR`, `meterPeakL`, `meterPeakR` and `meterStereo` only | unknown | dump; no source names one |
| `systemHapticSetting` | 0, 1, 2 | off, on long press, always | confirmed | [AC] |
| `systemMidiControl` | 0, 1 | MIDI control off, on | confirmed | [AC] |
| `systemChannelSelected` | -1, 0 to 9 | channel chosen on the console; -1 gives the encoder back to the virtual faders and the monitor | confirmed | capture, [AC] |
| `systemDateTime24h` | bool | 24 hour clock; 12 hours with am and pm when false | decoded | [AC] offers it as a switch; written by OpenStentor only behind Settings, Under test |
| `systemDateTimeOnHome` | bool | the clock is shown on the home screen | decoded | [AC]; same condition |
| `systemDateTimeDaylightSavings` | bool | daylight saving | decoded | [AC]: a write is stored and the clock does not move, because the touchscreen applies it. Read only |
| date, time, automatic setting (NTP) | none | the current date and time and whether the console sets them from the network | unknown | no property of the state carries them (dump, every source); the application says so instead of showing a value |
| `systemDateTimezone` | 0 to 136 | position in a list of 137 time zones, west to east; 49 is Amsterdam, Berlin, Rome | confirmed | x1h0/rcp2-cli `settings_labels.rs`. Writing it does not move the clock ([AC]) |
| `lang` | en, es, fr, it, pt, de, ru, ko, zh, ja | language | confirmed | x1h0/rcp2-cli |
| `boardType` | 0, 1 | Pro II, Duo | confirmed | dump, [MCP] |
| `boardType` | others | other models have their own code | unknown | |
| `disableAllPhysicalButtons`, `disableAllHeadphoneOutputs`, `disableAllLineoutOutputs` | bool | lock the buttons, silence the headphones, silence the line outputs | confirmed | [AC] |
| `systemName` | text | the model name (`RODECaster Pro II`), the one device detection reads | confirmed | [AC], dump. It is not a name a person gives: no property holds one, so the application calls it the model |
| `themeId` | 0 | theme of the screen; what each number looks like is unknown | unknown | dump: 0. Shown as "Theme 1" in advanced mode, never written |
| `assignableMeterSource`, `channelListenSource`, `engineMode`, `unifyMode`, `playerSpeed`, `systemMixSelected` | 0, 1, 0, false, 0, 13 observed | | unknown | dump |
| `eqParamModeLow`, `eqParamModeMid`, `eqParamModeHigh`, `appOutputDevice`, `appMonitorMix`, `appRecording`, `appCompression` | | preferences of RØDE's application kept in the console; no effect on sound seen | confirmed | [AC] |
| `shareAnom`, `shareResource` | bool | probably usage statistics | unknown | [AC] |

Firmware (`SYSTEM`), confirmed by [AC] on a real update:

| property | meaning |
|---|---|
| `updateCheckRequested` | true starts a check; `updateChecking` goes true then false |
| `osUpdateAvailable`, `appUpdateAvailable`, `updateVersion` | result: full system update, application update, version |
| `updateNoInternet` | the check could not reach the server (likely) |
| `downloadInitiateRequested`, `downloadCancelRequested` | start and cancel the download. Write false before true: the console acts on the change |
| `updateDownloadProgress` | 0 to 100 |
| `updateInstalledProgress` | 5000 at the start of the installation, 10000 when done or at rest |
| `updateInitiateRequested`, `updateComplete`, `updateRebootRequested` | install, installed, restart |
| `updateResetAfterFWURequested`, `updateResetDeviceRequested` | **factory wipe**; while the first is true, a restart request wipes the console |

RØDECaster Sync (`rcSync*`, `RCSYNCMIX`, `RCSYNCMIXMINUES`):

| property | code | meaning | certainty | can be checked with |
|---|---|---|---|---|
| `rcSyncState` | 0 | not paired | confirmed | dump |
| `rcSyncState` | others | | unknown | |
| `rcSyncDeviceModel` | -1 | no device | confirmed | dump; other codes unknown |
| `RCSYNCMIX` | 17 outputs of 9 sources | mix towards the paired device; grows with the number of supported devices | likely | dump: 153 = 17 x 9; [AC] |

Network and Bluetooth (`NETWORK`). Credentials, names and addresses are sensitive: the application reads them only
after the user asks, and never logs, exports or shows a password.

| property | meaning | certainty | can be checked with |
|---|---|---|---|
| `wiredConnected` | a cable is connected | likely | name; [AC] reads "online" from it and from `wifiIpAddress` |
| `wifi` | Wi-Fi is on | likely | dump |
| `wifiIpAddress` | filled once Wi-Fi has joined a network: the application counts that as connected | decoded | [AC] (`online()`: "a wifi address means joined; the radio being on does not") |
| `wifiIncorrectPSK` | the console refused the password | likely | name |
| `wifiSSID`, `ipAddress`, `wifiIpAddress`, `cellIpAddress`, `wifiPSK` | network name, addresses, password | confirmed | dump; hidden until asked, and the password is never read |
| signal strength of Wi-Fi, quality of Ethernet | none | unknown | no property of `NETWORK` carries them (dump): the application says "not sent by the console" |
| `btConnectedAddress` | filled while a phone is connected; its content is an address and is never shown | likely | name |
| `btPairedNumber1` to `btPairedNumber5` | one entry per paired phone; the application only counts them | likely | name |
| `btVisible` | the console is visible to other devices | likely | name |
| `btConnectedType` | 3 with nothing connected; the other values are unknown | unknown | dump |
| `btDoPair`, `btDoUnPair`, `btDoConnect`, `btDoDisconnect`, `btDoScan`, `wifiScan`, `staticIpSet` | pairing, connecting and scanning | unknown | dump. Never written by OpenStentor; `staticIpSet` is a flag with no operands ([AC]) |

CallMe and SIP (`SIPCALLSLOTS`, `SIPCALLING`, `SIPADVANCED`):

| property | meaning | certainty | can be checked with |
|---|---|---|---|
| `sipSlotCallState` | `Idle` or a small JSON text with `state` (`Connecting`, `Active`, `Expiring`, `Idle`) and `reason` | confirmed | [AC]. The application says "Free", "Connecting", "In a call", "Call about to end"; the last reading of `Expiring` is likely |
| `sipSlotCallQuality`, `sipSlotCallJitter`, `sipSlotCallBitrate`, `sipSlotCallPacketLoss` | figures of the line while it is busy | unknown | names; 0 in the dump. Scale and unit unknown: shown as sent in advanced mode |
| `sipSlotCallIsHost` | this console started the call | likely | name |
| `sipSlotCallAddress`, `sipSlotCallUUID`, `sipIncomingCallDetails`, `sipOutgoingCallDetails`, `sipRegistrationDetails` | who is on the line | confirmed | dump; sensitive, never read |
| `sipCallHostingEnabled` | the console accepts CallMe calls | likely | name |
| `sipRegistrationIsRegistered` (two `SIPREGISTRATION` nodes) | registered with a server | likely | dump: true then false. Which service each node is for is unknown, so the application counts them |
| `sipAccountUsername`, `sipAccountDomain` | the SIP account | confirmed | dump; hidden until asked. The passwords (`sipAccountPassword`, `sipWebPassword`) are never read |
| `sipUnitName`, `sipAccountTransport` | name of the unit and transport (`UDP`) | confirmed | dump |
| `sipRemainingCalltime` | time left; unit unknown | unknown | dump: 600 |

The state of a call is only read: placing, answering and ending a call are never written.

## 9. Trigger values

Requests and some events hold a binary value (type 8) made of two ordinary values: the request, then a boolean.

| property | bytes | certainty | can be checked with |
|---|---|---|---|
| `mixLinkRequest`, `mixUnlinkRequest` | `01 07 08` `01 01 02` `01 01 02` | confirmed | capture by [AC]; the second boolean was true |
| `encoderSignal` | `01 0b 08` `01 05 01 <int32>` `01 01 <02 or 03>` | confirmed | capture |
| `playerJumpToSample`, `padRecordStateRequest` | same shape as `encoderSignal` | confirmed | dump (format only) |
| `sipSlotCallDisconnect` | two booleans | confirmed | dump, [AC] |

In `encoderSignal` the integer is the number of detents since the last message, negative in the other direction, and the
boolean flips on every message. Its purpose is therefore to make two equal requests different (likely for the other
properties: flip it each time).

## 10. Models and USB ids

Vendor id `19f7`. The product id depends on the USB mode, not only on the model, so identify a console by `boardType`
and `systemName` after connecting.

| model | product ids | certainty | can be checked with |
|---|---|---|---|
| Pro II | `0037`, `0078`, `0092`, `0094` | confirmed | [AC] by mode: `0037` for `outputMultiMode` 0, `0092` for 1 and 2, `0078` for 3, `0094` for 4 and 5 |
| Pro II, unknown mode | `0072` | decoded | alsa-ucm-conf |
| Pro II, updating | `0030` | confirmed | [AC] |
| Pro II, second USB port | `0026` | confirmed | [MCP], [AC]: accepts no commands |
| Duo | `0050`, `0093` | confirmed | [MCP], [AC]: `0050` for `outputMultiMode` 0, `0093` for 2 |
| Duo, other modes | `0079`, `0095` | decoded | alsa-ucm-conf; probably the same order of modes as the Pro II |
| Duo, second USB port | `004e` | likely | x1h0/rcp2-cli table |

Freeze: once a program has opened a session, the console waits for each of its updates to be read. If nothing
reads the interface any more, it stops answering until it restarts (seen on a Pro II; whether a new reader
frees it is unknown). `usbhid.quirks=0x19f7:PRODUCT:0x400` (`HID_QUIRK_ALWAYS_POLL`) makes Linux read it all the time,
for one product id. The kernel takes four entries in all (`MAX_USBHID_BOOT_QUIRKS`, Linux source): in order, the id the
console shows, then the normal modes of its model, `0037`, `0092`, `0078`, `0094` or `0050`, `0093`, `0079`, `0095`.
The second port and the updating ids are not worth a place. The packages start a guard instead, which keeps the
interface open and reads it (`docs/install.md`).

The control interface is number 9, usage page `ff00`, usage 1. The second port shows the same usage page on interface 3:
check the interface number. The Streamer X is reported on interface 6 (likely, CasterManager).

| | Pro II | Duo |
|---|---|---|
| physical faders | 6 | 4 |
| virtual faders | 3 | 5 |
| `CHANNEL` nodes | 10 | 10 |
| combo inputs | 4 | 2, plus a headset input |
| headphone outputs | 4 | 2 |
| pads per bank, banks | 8, 8 | 6, 8 |
| user pads | 56 | 42 |

Both have 702 root nodes, but **their order varies between units, firmware versions and USB modes**: families can be split
into several runs ([AC], [MCP]). Find nodes by name and occurrence, never by a fixed position.

The RØDECaster Video is out of scope: it does not use this property tree.
