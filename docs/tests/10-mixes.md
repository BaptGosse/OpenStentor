# Epic 10: Mixes, routing and monitoring

Tasks this page serves, with the number of actions from the Mixes page:

| Task | Actions | How |
|------|---------|-----|
| My caller hears an echo | 2 | Outputs, the caller, "Everything except itself" |
| I do not want my game in the recording | 2 | Outputs, Recording, switch Game off (the output gets its own choice, Undo is offered) |
| Guest 2 wants more of their own voice | 3 | Outputs, their headphones, "My own choice", drag their strip |
| Nobody hears my pads on Discord | 2 | Sources, Sound pads, switch Chat off |
| Why is this output silent | 1 | Check, or "Why?" next to a silent source |

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E10-01 | unit | `cargo test -p openstentor-device signal` | the check names the first cause for each case: emergency mute, channel muted, fader down, cut, off, mix-minus, own level, output muted, auto-mute, headphones off, listening elsewhere | to run |
| E10-02 | unit | `cargo test -p openstentor-device mixes` | output names, modes, own level only in custom mode through the unlink sequence, turning a source off, copy, reset, undo memo | to run |
| E10-03 | unit | `cargo test -p openstentor-device guard` | the risks of a fixed speaker level and of a USB mode change are described | to run |
| E10-04 | unit | `cargo test -p openstentor --test mixes_page` | the page reads outputs and sources, writes only through the engine, asks before risky settings, holds the cell consent for own levels | to run |
| E10-10 | e2e | `--demo --page mixes --size 1280x800 --screenshot` | outputs listed with what each hears, the selected one with its question and its sources in fader order | to run |
| E10-11 | e2e | same with `--advanced`, tab Matrix | 13 columns readable, own level outlined, off and cut written out, row and column highlighted | to run |
| E10-12 | e2e | same at 900x600 | no sideways scroll, nothing cut off | to run |
| E10-13 | e2e | pick Headphones 2 of the demo console | it plays its own choice: Game is off, Music has its own level | to run |
| E10-14 | e2e | Check tab, Game and Recording | the sentence says the source is left out of Recording and the button is not offered for a main mix | to run |
| E10-15 | e2e | Matrix: arrows move the cursor, Space turns a source on or off, Enter edits a level of a custom mix | keyboard only, nothing needs the pointer | to run |
| E10-16 | e2e | Matrix: copy a column to another, reset it, then Undo | the column follows, then comes back as it was | to run |
| E10-17 | e2e | Settings: change the USB mode | a dialog says the console disconnects, nothing is written before "Change USB mode" | to run |
| E10-18 | e2e | Settings: fixed level on the speakers | a dialog says the speakers can open; Cancel writes nothing | to run |
| E10-19 | e2e | `--demo --page mixes --size 1280x800 --screenshot` | the outputs are a row of people and places (four headphone knobs under a "Headphones" bracket, the places, three callers under "Callers"), the chosen one ringed; the question is the title, the tabs sit on its line; one strip per source between printed lines, fader, reading and mute key | to run |
| E10-20 | e2e | Outputs tab on an output that plays the main mix: drag a cap | every cap is outlined before; after the drag a toast says the output has its own choice and Undo brings it back, the dragged cap is white with a coloured gap to the fader mark, the arrow gives it back | to run |
| E10-21 | e2e | "Show all sources" on the demo console, 900x600 then 1280x800 | more than nine strips keep a width of their own and scroll sideways with the two arrow keys; at nine or fewer they share the width | to run |
| E10-22 | e2e | `--demo` with a Duo, Mixes page | only the outputs the console has, brackets cover them, nothing overlaps | to run |
| E10-23 | e2e | Sources tab, pick a source key, then a silent output | one strip per output; "Why?" replaces the reading of a silent one and opens the Check | to run |
| E10-24 | e2e | interface scale 125 % at 1280x800 | the compact layout is used, names are not cut, keys stay above 36 px | to run |
| E10-25 | e2e | Keyboard only: Tab to a cap, arrows, Tab to the mute key, Space | the level moves by steps, the mute key turns the source off here and back, every control has a name | to run |
| E10-30 | hardware | set an output to "Everything except itself" on USB 1 chat, speak in the chat | the caller no longer hears their own voice (**care**: audible change) | to run |
| E10-31 | hardware | make Headphones 4 a custom mix, turn Game off then on | Game disappears from those headphones only, and comes back | to run |
| E10-32 | hardware | drag a level in a custom mix of the speakers (**care**: sound changes; keep the knob low) | the level follows, the fader of the channel is untouched | to run |
| E10-33 | hardware | change the headphone type to a more sensitive one (**care**: louder; knob low first) | the dialog warns first, the output is louder after | to run |
| E10-34 | hardware | change the USB multitrack mode (**care**: the console disconnects for a moment) | the dialog warns, the console comes back and the application reconnects | to run |
| E10-35 | hardware | switch the emergency mute on the console | the page shows it at once and the check says nothing is heard | to run |
| E10-36 | hardware | CallMe 2 and 3 as outputs | confirm their order, then remove "to be confirmed" | to run |
| E10-37 | unit | `cargo test -p openstentor im7_` | a level is written only once the console has taken the source off its fader, with the fader position of that moment, and the output changes to its own mix last; a console that does not answer gets no level and keeps its mode, and the user is told | to run |
| E10-38 | unit | `cargo test -p openstentor --test mixes_page im8_` | an undo whose output was changed since is dropped with a message; a mix nobody touched goes back | to run |
| E10-39 | hardware | **Care, headphones first, never on the stream.** Quiet music on fader 5. On headphones 2, which plays the main mix, drag the level of that source down | no cut and no jump on headphones 1 nor on headphones 2 before the level moves; the other sources of headphones 2 keep their level; "Undo" brings the main mix back | to run |
| E10-60 | unit | `cargo test -p openstentor-device controls::tests::listen` and `cargo test -p openstentor --test mixes_page listen` | listen mode is read from the physical channels only, "Turn listening off" presses the buttons of the channels that are in it and no other, the line names headphones or speakers and the number of channels, the Undo puts the same channels back and gives way to a channel that was changed since | to run |
| E10-61 | e2e | `openstentor --demo --page mixes`, press Listen on three channels on the Console page, then Mixes, Outputs, Headphones 1, then Speakers, then Computer. Check tab on Headphones 1. In both themes, at 900x600 and 1280x800, Simple and Advanced | one calm line under the title on Headphones 1 and on Speakers ("Listen is on for 3 channels: these headphones may play them instead of this mix."), none on the Computer, the same sentence in the Check tab, "Turn listening off" turns the three keys off and nothing else, Undo turns them on again, the line is never cut | to run |
| E10-62 | hardware | **W** Headphones 1 in "My own choice" with an own level for a source that makes sound, then Listen on one channel; try each of Headphones 1 to 4, the speakers, Bluetooth, the computer and Recording, then turn `outputPrefader` and press Listen again; then "Turn listening off" with several channels listened | note which outputs play the listened channel instead of their mix, and whether the pre-fader setting changes what is heard; the mix is back at once when listen is off; "Turn listening off" releases the lit keys and nothing else, Undo lights them again | to run |

| E10-63 | e2e | `openstentor --demo --page mixes`, Outputs, Headphones 1, drag a fader to 0 dB, then to the bottom, in light and dark, at 900x600 | the long mark and a second one facing it on the other side of the slot stand at 0 dB and thicken when the cap is on it; at the bottom the lowest mark is long and red and the reading is -inf; the same in Sources and on the Computer page, where the facing mark is 100 % | to run |
| E10-64 | e2e | `openstentor --demo --page mixes`, Settings, Delay: switch the delay on, press "+100 ms" three times, then "-100 ms", then type 1999 and press "+100 ms", then type 50 and press "-100 ms" | 300 ms, 200 ms, then 2000 ms where "+100 ms" is grayed, then 0 ms where "-100 ms" is grayed; both keys are grayed while the delay is off; nothing is cut at 900x600 | to run |
| E10-65 | unit | `cargo test -p openstentor --test mixes_page the_output_delay_goes_by_the_millisecond_and_by_a_hundred_up_to_two_seconds` | 100 ms, 201 ms and 1 ms are stored as 0.1, 0.201 and 0.001 seconds, 2000 ms and more stay at 2 s, less than nothing stays at 0 | to run |
| E10-66 | hardware | Output delay on: 100 ms with the key, then 1 ms steps with the field, then 2000 ms; listen to the main mix against a picture or a click played on a channel (headphones down first) | `masterDelaySeconds` = 0.1, then 0.001 steps, then 2.0; the main mix is late by that time. Write down whether a headphone output, the speakers or a USB output is also late: it decides whether a per-output delay exists | to run |
