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
| E10-01 | unit | `cargo test -p opencaster-device signal` | the check names the first cause for each case: emergency mute, channel muted, fader down, cut, off, mix-minus, own level, output muted, auto-mute, headphones off, listening elsewhere | to run |
| E10-02 | unit | `cargo test -p opencaster-device mixes` | output names, modes, own level only in custom mode through the unlink sequence, turning a source off, copy, reset, undo memo | to run |
| E10-03 | unit | `cargo test -p opencaster-device guard` | the risks of a fixed speaker level and of a USB mode change are described | to run |
| E10-04 | unit | `cargo test -p opencaster --test mixes_page` | the page reads outputs and sources, writes only through the engine, asks before risky settings, holds the cell consent for own levels | to run |
| E10-10 | e2e | `--demo --page mixes --size 1280x800 --screenshot` | outputs listed with what each hears, the selected one with its question and its sources in fader order | to run |
| E10-11 | e2e | same with `--advanced`, tab Matrix | 13 columns readable, own level outlined, off and cut written out, row and column highlighted | to run |
| E10-12 | e2e | same at 900x600 | no sideways scroll, nothing cut off | to run |
| E10-13 | e2e | pick Headphones 2 of the demo console | it plays its own choice: Game is off, Music has its own level | to run |
| E10-14 | e2e | Check tab, Game and Recording | the sentence says the source is left out of Recording and the button is not offered for a main mix | to run |
| E10-15 | e2e | Matrix: arrows move the cursor, Space turns a source on or off, Enter edits a level of a custom mix | keyboard only, nothing needs the pointer | to run |
| E10-16 | e2e | Matrix: copy a column to another, reset it, then Undo | the column follows, then comes back as it was | to run |
| E10-17 | e2e | Settings: change the USB mode | a dialog says the console disconnects, nothing is written before "Change USB mode" | to run |
| E10-18 | e2e | Settings: fixed level on the speakers | a dialog says the speakers can open; Cancel writes nothing | to run |
| E10-30 | hardware | set an output to "Everything except itself" on USB 1 chat, speak in the chat | the caller no longer hears their own voice (**care**: audible change) | to run |
| E10-31 | hardware | make Headphones 4 a custom mix, turn Game off then on | Game disappears from those headphones only, and comes back | to run |
| E10-32 | hardware | drag a level in a custom mix of the speakers (**care**: sound changes; keep the knob low) | the level follows, the fader of the channel is untouched | to run |
| E10-33 | hardware | change the headphone type to a more sensitive one (**care**: louder; knob low first) | the dialog warns first, the output is louder after | to run |
| E10-34 | hardware | change the USB multitrack mode (**care**: the console disconnects for a moment) | the dialog warns, the console comes back and the application reconnects | to run |
| E10-35 | hardware | switch the emergency mute on the console | the page shows it at once and the check says nothing is heard | to run |
| E10-36 | hardware | CallMe 2 and 3 as outputs | confirm their order, then remove "to be confirmed" | to run |
