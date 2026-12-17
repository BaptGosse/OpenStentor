# 05. Inputs and microphones

Tasks of a person, counted in actions from the Channels page: plug a microphone and get a good sound in
under a minute (choose the model, answer the 48 V question if it comes, press "Set the gain", speak, press
"Apply": 4 actions); find why a channel sounds bad (open the page: the list of findings is at the top, 0
actions to read, 1 to fix); copy a good setting to another channel (copy on one channel, select the other,
paste: 3 actions).

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E05-01 | unit | `cargo test -p openstentor-device inputs` | microphone names, gain stage by source and type, gain writes within range, stereo pairs linked and split | to run |
| E05-02 | unit | `cargo test -p openstentor-device advice` | measure, suggested gain, steps of at most 6 dB, findings with their fixes and risks | to run |
| E05-03 | unit | `cargo test -p openstentor --test channels_page` | the page fills from a tree, writes target the source, 48 V and big gain jumps ask first, nothing is written for a missing property | to run |
| E05-04 | unit | `cargo test -p openstentor --lib pages::channels` | labels, source list, colour parsing | to run |
| E05-10 | e2e | `--demo --page channels --size 1280x800 --screenshot`, compare with `archives/design-pages-2/channels.png` | the lit key and the name of the channel, the large gain knob ringed by its live level (green inside the zone), source, microphone with 48 V, Voice with its preset and three knobs, "Peaks at" with "Set the gain" under the knob | to run |
| E05-34 | unit | `cargo test -p openstentor-device channel_state::tests::im1_` | the undo of a microphone type writes the type first, then the gains and the phantom power as they were, also after Line-in, which changes no gain | to run |
| E05-35 | unit | `cargo test -p openstentor --test channels_page im2_` | an undo or a redo that turns 48 V on or raises a gain by 6 dB or more asks first and sends nothing before the answer | to run |
| E05-36 | unit | `cargo test -p openstentor im3_` | a new connection forgets the undo steps and the questions of the Channels, Mixes and Pads pages; a "before" left on ends when the same console is back | to run |
| E05-39 | unit | `cargo test -p openstentor climb` and `cargo test -p openstentor --test channels_page a_dragged_gain` | a raise under the hand takes 6 dB at once, then 12 dB a second; the gain comes down at once | to run |
| E05-11 | e2e | same at 900x600 (`channels-900.png`), then at 1280x800 with interface scale 125 %, simple then advanced mode | no sideways scroll, nothing cut, the knob shrinks instead of overlapping the sentence, the knob scales and moves when advanced mode opens | to run |
| E05-12 | e2e | choose Line, then USB, then Bluetooth, then a call, then sound pads as the source of a channel | a source with a gain keeps the knob (named "Level" for the digital ones); a source without one shows its level large on glass with a sentence; sound pads offer "Open the pads" and show no voice processing; no empty knob anywhere | to run |
| E05-13 | e2e | press "Set the gain", wait five seconds, press "Apply" | the progress bar fills, the suggestion names the old and new gain, the gain moves 6 dB at a time, a toast offers "Undo" | to run |
| E05-14 | e2e | choose a condenser model with 48 V off | the page says the microphone stays silent without 48 V, and the finding offers "Turn on 48 V" after a confirmation | to run |
| E05-15 | e2e | link inputs 1 and 2 as a stereo pair, then split them | the channel plays "Inputs 1+2", then input 1 again; the next channel gets input 2 back when free | to run |
| E05-16 | e2e | undo and redo with the keys Ctrl+Z and Ctrl+Shift+Z and with the buttons of the header | each press goes one group of changes back or forward | to run |
| E05-17 | e2e | press the lit key before the name, pick a colour with the mouse, then with the arrow keys and Enter; in advanced mode type a colour code | the key, the bridge and the console follow; Escape closes the colours; the code field takes `AARRGGBB` | to run |
| E05-18 | e2e | clip a channel in the demo, then turn 48 V off on a condenser | one line per finding between the title and the knob, with its key; the knob ring turns red; the lines leave when fixed | to run |
| E05-30 | hardware | choose each microphone model in turn on an unused input with nothing plugged (**care**: the gain jumps, turn the headphones down first) | the console shows the same type and the gain it applies | to run |
| E05-31 | hardware | press "Set the gain" while speaking into a microphone | the suggested gain makes the peaks land between -18 and -9 dB on the console's meter | to run |
| E05-32 | hardware | turn 48 V on then off on a condenser microphone (**care**: pop on the headphones) | the console lamp follows; the question was asked once | to run |
| E05-33 | hardware | link inputs 1 and 2, then play a mono microphone on input 1 | the console shows the pair and the channel plays both inputs, panned left and right | to run |
| E05-37 | hardware | headphones down, nothing plugged: note the gain of an input, choose Condenser, then "Undo"; again with Line-in (**care**: the gain jumps) | the type, the gain and 48 V are back to what was noted, on the console too | to run |
| E05-38 | hardware | change a colour on an input, switch the USB mode of the console (Settings), come back to Channels | "Undo" is gone; nothing was written to another input | to run |
| E05-40 | hardware | With the compressor, the gate and the de-esser engaged on a channel and a voice that makes them work, read the whole state of the console with `openstentor state` (or the diagnostics report) before and during speech, with Broadcast metering chosen on the console and `broadcastMeters` on | the console screen shows a gain-reduction meter; list every property of the state that changes with the speech and is not a `METER` level or peak. Expected: none, which is why the application shows no gain reduction. If one appears, write its name, its range and which processor it belongs to in `docs/protocol/values.md`: only then can it be drawn | to run |
