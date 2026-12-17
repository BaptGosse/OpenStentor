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

| E10-63 | unit | `cargo test -p openstentor-device mix_profiles` and `cargo test -p openstentor mix_profiles` | a profile keeps what an output plays cell by cell, whatever its mode; bringing it back on another output makes it play the same mix through the engine of the undo and keeps the cell consent; where it already plays nothing is written; the preview says what is turned on, off, given an own level or sent back to the fader, and counts the sources the console does not have; the file `mix-profiles.json` survives a restart and a damaged one is never replaced | to run |
| E10-64 | unit | `cargo test -p openstentor --test mixes_page a_mix_kept` and `cargo test -p openstentor --test mixes_page bringing_a_mix_back` and `cargo test -p openstentor --test mixes_page a_mix_under_a_name` | saving writes nothing to the console; bringing a profile back asks first and says what would change, writes nothing before the answer, writes only after it, and the Undo of the page takes the mix back; where nothing would change it says so and asks nothing; a name used again replaces the profile | to run |
| E10-65 | unit | `cargo test -p openstentor --test mixes_page the_sources_are_called` and `cargo test -p openstentor-device signal::tests::the_sentences_call` | the strips, the sources list, the matrix, the Check sentences and the undo labels call a source by the name given to its channel | to run |
| E10-66 | e2e | `openstentor --demo --page mixes`, Outputs, Headphones 2 (own choice), "Profiles", name it Podcast, Save; pick Speakers in the list of the sheet, press Podcast, read the question, Cancel, then press it again and "Bring it back"; then Undo on the page. Light and dark, 900x600 and 1280x800, Simple and Advanced | the question says what would change in a few lines that fit; Cancel changes nothing; the speakers play the same mix as Headphones 2 afterwards; Undo brings the speakers back as they were; the button "Profiles" and the sheet are never cut | to run |
| E10-67 | hardware | **Care, headphones first, never on the stream.** On a real console put Headphones 2 on its own choice with one source off and one at an own level, save the profile, bring it back on Headphones 3 | the console shows Headphones 3 on "My own choice" with the same sources off and at the same level, in this order of writes: cells, then mode; no cut and no jump on the other outputs; Undo puts Headphones 3 back | to run |
