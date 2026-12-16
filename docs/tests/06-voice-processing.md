# 06. Voice processing

Tasks of a person: set an equaliser by ear (drag the points of the curve while speaking: 1 action per
move, wheel for the width); compare with the original (hold "Before"); copy a good setting to another
channel (copy on a processor or the whole channel, paste on the other).

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E06-01 | unit | `cargo test -p opencaster-device channel_state` | capture, paste, reset and inverse of a group of writes; effects found by channel, not by position | to run |
| E06-02 | unit | `cargo test -p opencaster --lib pages::channels::history` | one gesture is one step of the history, undo and redo, bounded depth | to run |
| E06-03 | unit | `cargo test -p opencaster --lib pages::channels::presets` | own presets saved, listed, imported, exported, deleted; foreign or damaged files refused with a reason | to run |
| E06-04 | unit | `cargo test -p opencaster --lib pages::channels::plots` | axes and paths of the EQ, filter and transfer curves, grid, marker numbers | to run |
| E06-05 | unit | `cargo test -p opencaster --test channels_page` | processing writes bring the console's editor and preset with them; paste, reset and undo write what they say | to run |
| E06-10 | e2e | `--demo --page channels --advanced --size 1280x800 --screenshot` | every processor with its switch, its reset and copy keys, exact units, the EQ curve with three points | to run |
| E06-11 | e2e | drag the mid point of the EQ curve, roll the wheel over it | frequency and gain follow the pointer, the width changes by one step per notch, the sliders agree | to run |
| E06-12 | e2e | watch the compressor, gate and de-esser curves with the demo meters | the live level is a vertical line with a dot on the curve | to run |
| E06-13 | e2e | type "-30 dB" over the compressor threshold, then "abc" | the first lands on -30.0 dB, the second shows a message and leaves the value | to run |
| E06-14 | e2e | move Depth, Sparkle and Punch in simple mode, then open advanced mode | the advanced values changed with them; moving an advanced value then shows the note about advanced settings in use | to run |
| E06-15 | e2e | hold "Before", release; press once, press again | processing is bypassed while held; a short press keeps it until the next press; leaving the page releases it | to run |
| E06-16 | e2e | save a preset under a name, apply it on another channel, export it, delete it, import it | each step answers in the sheet; deleting asks once | to run |
| E06-17 | e2e | copy a channel, select another, paste; then undo | the second channel sounds like the first; undo brings its old settings back | to run |
| E06-30 | hardware | move the EQ points while speaking (**care**: levels change on air) | the console screen shows the same frequency and gain | to run |
| E06-31 | hardware | hold "Before" on a channel with processing | the sound loses its processing and returns on release; the console shows the bypass lamp | to run |
| E06-32 | hardware | apply Depth, Sparkle and Punch at 0 and 100 % | the console's own simple editor reads the same values | to run |
