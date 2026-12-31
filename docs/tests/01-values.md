# Epic 1: Know every console value

Nothing here has been run. The device model is checked against `docs/protocol/values.md`; the
hardware lines need a real console and say how to undo them. Demo runs use a scratch profile:

```sh
export XDG_CACHE_HOME=<scratch>/cache XDG_DATA_HOME=<scratch>/data XDG_CONFIG_HOME=<scratch>/config
openstentor --demo
```

## Unit tests

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E01-01 | unit | `cargo test -p openstentor-device codes` | coded enums keep unknown codes, certainty is ordered | to run |
| E01-02 | unit | `cargo test -p openstentor-device level` | measured table exact at every point, interpolation linear, never decreasing, round trip dB to position, `-6`, `-6 dB`, `+1,5`, `-inf` parse, console formatting | to run |
| E01-03 | unit | `cargo test -p openstentor-device guard` | guarded properties refused without a permit, `mixLink` and `inputType` always refused, a level on a cell that follows its fader refused, volume 2 protected, capabilities off by default | to run |
| E01-04 | unit | `cargo test -p openstentor-device layout` | Pro II 6 sliders and 4 headphones, Duo 4 sliders and 2 headphones, unknown model still gets a layout, missing nodes tolerated | to run |
| E01-05 | unit | `cargo test -p openstentor-device controls` | trigger value is request then flipping flag (`01 01 02 01 01 02` first), physical sequence is unlink, level, link, a detached strip is read from the tree and handed back | to run |
| E01-06 | unit | `cargo test -p openstentor-device inputs` | every input id 0 to 29 has a name and round trips, microphone type writes type then gain (45, 25, 50, 27, 50, 30, 31, 51, 55), 48 V and gain increases of 6 dB or more are risks, Duo phantom risk, pair linking sequence | to run |
| E01-07 | unit | `cargo test -p openstentor-device mixes` | output order and names, three output modes as codes 0 1 2, cell cycle linked then unlinked then disabled with the same requests, own level only on an unlinked cell, ducker -12 to 0 in 0.1 steps | to run |
| E01-08 | unit | `cargo test -p openstentor-device processing` | factory values show 70 Hz, -19.8 dB, 2.0:1, 0.7 ms, 21 ms, -45 dB, 30 ms, 200 ms, -16 dB, 3.0:1, 4816 Hz, 100 Hz, 400 Hz, 10 kHz; EQ range 12 dB; compressor ratio 1.5 to 4.5; the 1 % rounding (-37.8, -28.2, +2.2 dB); round trips; macros and presets | to run |
| E01-09 | unit | `cargo test -p openstentor-device response` | flat EQ is flat, a bell peaks at its gain on its frequency, high-pass -3 dB at its cutoff, compressor and gate transfer curves | to run |
| E01-10 | unit | `cargo test -p openstentor-device settings recordings` | record state 0 stopped, 1 paused, 2 recording, 3 no storage; requests 0 1 2; player never gets the pause code; volume flags inserted, mounted, formatted; dim timer 0, 30, 60, 300, 900, 1800; brightness 8 to 255 | to run |
| E01-11 | unit | `cargo test -p openstentor-device --test coverage` | every property of the reference state is read or listed as ignored with a reason, no stale ignore entry; the third test prints the documented names the code does not mention | to run |
| E01-12 | unit | `cargo test -p openstentor-device --test simulator --test inputs --test mixes --test processing --test settings` | all pass, including the Duo simulator, the link and unlink behaviour and the refusal of a level on a linked cell | to run |
| E01-13 | unit | `cargo test -p openstentor --test all channels_page:: mixes_page::` | pages show console names and units, no "unverified" label | to run |

## Demo mode

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E01-20 | e2e | `openstentor --demo`, Channels page, channel 1 | source named "Input 1", microphone type shown by name, compressor ratio "2.0:1", threshold "-19.8 dB", EQ gain "0.0 dB", no hint reading "unverified" or "guess" | to run |
| E01-21 | e2e | Channels page, step the microphone type | names change (Line in, Instrument, Dynamic, Condenser, PodMic, Broadcaster, Procaster, NT1, NT1-A, RE20, SM7B), the gain follows the documented value | to run |
| E01-22 | e2e | Mixes page | outputs read Headphones 1 to 4, Monitor, Recording, Bluetooth, USB 1, USB 1 chat, USB 2, CallMe 1 to 3; mix-minus on Bluetooth, USB 1 chat, USB 2, CallMe | to run |
| E01-23 | e2e | `openstentor realign --demo` | the outputs of channel 5 are listed with their level, the command says that nothing was changed, and a second run lists the same | to run |
| E01-117 | unit | `cargo test -p openstentor-device im6_` | only the cells OpenStentor unlinked are given back to the fader, with a link request and never with a level; unheard levels of custom mixes are told and left alone | to run |
| E01-118 | unit | `cargo test -p openstentor --test all console_page::im6_` | "Give back to the fader" is offered only for a channel OpenStentor unlinked, writes nothing otherwise, and its message offers an undo | to run |
| E01-24 | e2e | Faders: try to move a physical fader from the interface | nothing is written (the capability is off) | to run |
| E01-25 | e2e | Run the demo with the Duo simulator (`SimulatedConsole::duo()` in a test harness) | 4 sliders then 5 virtual faders labelled V1 to V5, 2 headphone outputs, no crash on the missing ones | to run |

## Hardware

Turn the monitors and headphones down before each line.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E01-101 | hardware | **Care, can cut the sound.** Physical level from the computer, once the interface offers the capability (`Capabilities::parse("physical-level")`, or `OPENSTENTOR_CAPABILITIES=physical-level` read by `Capabilities::from_env`). Fader 1 at half, quiet sound playing. Drag the level in the application. Undo: "Give back to the fader" in the details of the channel; after a crash, "Follow the fader" for that source on the Mixes page. | the sequence is unlink on each linked cell of the strip, `level\|anchor`, then link; the level follows the drag without a cut; when the drag ends the strip is back on the hardware fader; nothing stays detached (`realign` lists the same levels as before) | to run |
| E01-102 | hardware | Same strip, drag while moving the real fader | the console pushes new anchors, the next write uses them, no jump | to run |
| E01-103 | hardware | Read the table of `docs/protocol/values.md` section 4.1: move a virtual fader to 0.709 and to 1.0 with a tone on USB 1, measure with the meters | 0 dB and +6 dB within 1 dB | to run |
| E01-104 | hardware | **Care, changes gain.** Input 1: choose each microphone type from the application, one by one | each type shows the documented gain (Dynamic 45, Condenser 25, PodMic 50, Broadcaster 27, Procaster 50, NT1 30, NT1-A 31, RE20 51, SM7B 55); Line in leaves it; Instrument sets the instrument gain to 20; undo by choosing the previous type and gain | to run |
| E01-105 | hardware | Duo, if available: choose a condenser type | the console also sets phantom power; the application announced it | to run |
| E01-106 | hardware | On a Duo, open the application | 4 sliders then 5 virtual faders, 2 headphone outputs, 6 pads per bank, input 2 named Headset | to run |
| E01-107 | hardware | Output 4 (Monitor) to custom mix on the console, then press the cell button of one source from the application three times | linked, unlinked, disabled, linked, the console screen follows each step | to run |
| E01-108 | hardware | Set a custom cell level from the application on an unlinked cell | the console screen shows the level; the fader of the source is unchanged. Undo: press the cell button until it is linked again | to run |
| E01-109 | hardware | Set EQ high gain to +2.2 dB on the console screen, read the state | stored value between 0.585 and 0.595, the application shows +2.2 dB; stored 0.59375 also shows +2.2 dB on a Duo screen | to run |
| E01-110 | hardware | Compressor ratio at both ends on the console screen | 1.5:1 and 4.5:1 | to run |
| E01-111 | hardware | Step the dim timer on the console | 0, 30, 60, 300, 900, 1800 seconds | to run |
| E01-112 | hardware | Screen brightness to its minimum on the console | 8 | to run |
| E01-113 | hardware | Record, pause, resume and stop on the console | `recordState` 2, 1, 2, 0; with no card 3; the application shows Recording, Paused, Recording, Stopped, No storage | to run |
| E01-114 | hardware | Ask stop, pause and record from the application (requests 0, 1, 2) | the console acts, `requestRecordState` returns to 3 | to run |
| E01-115 | hardware | Play a recording from the application, then press play again | the player stops (the pause code is never written) | to run |
| E01-116 | hardware | Try to write a refused property from a scratch script through the session (`inputType`, `storageVolumeErase`) | refused before anything is sent | to run |
