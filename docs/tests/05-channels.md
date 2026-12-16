# 05. Inputs and microphones

Tasks of a person, counted in actions from the Channels page: plug a microphone and get a good sound in
under a minute (choose the model, answer the 48 V question if it comes, press "Set the gain", speak, press
"Apply": 4 actions); find why a channel sounds bad (open the page: the list of findings is at the top, 0
actions to read, 1 to fix); copy a good setting to another channel (copy on one channel, select the other,
paste: 3 actions).

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E05-01 | unit | `cargo test -p opencaster-device inputs` | microphone names, gain stage by source and type, gain writes within range, stereo pairs linked and split | to run |
| E05-02 | unit | `cargo test -p opencaster-device advice` | measure, suggested gain, steps of at most 6 dB, findings with their fixes and risks | to run |
| E05-03 | unit | `cargo test -p opencaster --test channels_page` | the page fills from a tree, writes target the source, 48 V and big gain jumps ask first, nothing is written for a missing property | to run |
| E05-04 | unit | `cargo test -p opencaster --lib pages::channels` | labels, source list, colour parsing | to run |
| E05-10 | e2e | `--demo --page channels --size 1280x800 --screenshot` | source with its icon, microphone list with real names, gain with the live level and its zone, 48 V with its question, colour, name | to run |
| E05-11 | e2e | same at 900x600, simple then advanced mode | no sideways scroll, nothing visible in simple mode moves in advanced mode | to run |
| E05-12 | e2e | choose Line, then USB, then Bluetooth, then sound pads as the source of a channel | each source shows only the controls it has; sound pads show no voice processing | to run |
| E05-13 | e2e | press "Set the gain", wait five seconds, press "Apply" | the progress bar fills, the suggestion names the old and new gain, the gain moves 6 dB at a time, a toast offers "Undo" | to run |
| E05-14 | e2e | choose a condenser model with 48 V off | the page says the microphone stays silent without 48 V, and the finding offers "Turn on 48 V" after a confirmation | to run |
| E05-15 | e2e | link inputs 1 and 2 as a stereo pair, then split them | the channel plays "Inputs 1+2", then input 1 again; the next channel gets input 2 back when free | to run |
| E05-16 | e2e | undo and redo with the keys Ctrl+Z and Ctrl+Shift+Z and with the buttons of the header | each press goes one group of changes back or forward | to run |
| E05-30 | hardware | choose each microphone model in turn on an unused input with nothing plugged (**care**: the gain jumps, turn the headphones down first) | the console shows the same type and the gain it applies | to run |
| E05-31 | hardware | press "Set the gain" while speaking into a microphone | the suggested gain makes the peaks land between -18 and -9 dB on the console's meter | to run |
| E05-32 | hardware | turn 48 V on then off on a condenser microphone (**care**: pop on the headphones) | the console lamp follows; the question was asked once | to run |
| E05-33 | hardware | link inputs 1 and 2, then play a mono microphone on input 1 | the console shows the pair and the channel plays both inputs, panned left and right | to run |
