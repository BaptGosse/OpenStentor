# 06. Voice processing

Tasks of a person: set an equaliser by ear (drag the points of the curve while speaking: 1 action per
move, wheel for the width); compare with the original (hold "Before"); copy a good setting to another
channel (copy on a processor or the whole channel, paste on the other).

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E06-01 | unit | `cargo test -p openstentor-device channel_state` | capture, paste, reset and inverse of a group of writes; effects found by channel, not by position | to run |
| E06-02 | unit | `cargo test -p openstentor --lib pages::history` | one gesture is one step of the history, undo and redo, bounded depth | to run |
| E06-03 | unit | `cargo test -p openstentor --lib pages::channels::presets` | own presets saved, listed, imported, exported, deleted; foreign or damaged files refused with a reason | to run |
| E06-04 | unit | `cargo test -p openstentor --lib pages::channels::plots` | axes and paths of the EQ, filter and transfer curves, grid, marker numbers | to run |
| E06-05 | unit | `cargo test -p openstentor --test all channels_page::` | processing writes bring the console's editor and preset with them; paste, reset and undo write what they say | to run |
| E06-06 | unit | `cargo test -p openstentor --lib pages::channels::groups` and `pages::channels::handles` | parameters split by section into values and switches, the equaliser bands in threes; the threshold handle writes the threshold of the gate, the de-esser and the compressor only | to run |
| E06-10 | e2e | `--demo --page channels --advanced --size 1280x800 --screenshot`, compare with `archives/design-pages-2/channels-adv.png` | the chain of ten cells on glass (Voice, High-pass, Gate, De-esser, Compressor, EQ, Aphex, Pan, Compellor, Effects) each with its live drawing, the chosen processor under it with its switch, reset, copy and paste, its curve large, its values below; press each cell in turn: every parameter of today's page is there | to run |
| E06-11 | e2e | drag the mid point of the EQ curve, roll the wheel over it | frequency and gain follow the pointer and show on its plate, the width changes by one step per notch, the three band columns agree | to run |
| E06-12 | e2e | watch the compressor, gate and de-esser curves with the demo meters, and drag the threshold handle | the live level is a vertical line with a dot on the curve; the handle slides along the curve in half decibels and the Threshold knob follows; one undo brings it back | to run |
| E06-13 | e2e | type "-30 dB" over the compressor threshold, then "abc" | the first lands on -30.0 dB, the second shows a message and leaves the value | to run |
| E06-14 | e2e | move Depth, Sparkle and Punch in simple mode, then open advanced mode | the advanced values changed with them; moving an advanced value then shows the note about advanced settings in use | to run |
| E06-15 | e2e | hold "Before", release; press once, press again | processing is bypassed while held; a short press keeps it until the next press; leaving the page releases it | to run |
| E06-21 | unit | `cargo test -p openstentor --lib presets_saved_under_the_former_name_are_still_read` | a voice preset of the former name opens | to run |
| E06-16 | e2e | save a preset under a name, apply it on another channel, export it, delete it, import it | each step answers in the sheet; deleting asks once | to run |
| E06-17 | e2e | copy a channel, select another, paste; then undo | the second channel sounds like the first; undo brings its old settings back | to run |
| E06-18 | e2e | open Effects in advanced mode, switch two effects on, select one | the cell reads "2 on", each row has its own switch, reset, copy and paste, the knobs of the selected effect are under the glass | to run |
| E06-19 | e2e | advanced mode at 900x600 | the glass comes first at full width with names only in the header, the knob and the input follow by scrolling | to run |
| E06-20 | e2e | at 20 updates a second of demo meters, watch the knob ring and the CPU | the ring follows without jumps and the interface stays idle between frames: no bar has a binding of its own | to run |
| E06-30 | hardware | move the EQ points while speaking (**care**: levels change on air) | the console screen shows the same frequency and gain | to run |
| E06-31 | hardware | hold "Before" on a channel with processing | the sound loses its processing and returns on release; the console shows the bypass lamp | to run |
| E06-32 | hardware | apply Depth, Sparkle and Punch at 0 and 100 % | the console's own simple editor reads the same values | to run |
| E06-33 | unit | `cargo test -p openstentor --test all channels_page::the_chain_of_processors` | in advanced mode, at 1280 and 900, the glass is at least as high as the chain of processors and its header on each of the ten stages | to run |
| E06-34 | unit | `cargo test -p openstentor --test all channels_page::in_a_small_window` | at 900x600 in Advanced mode the source stands beside the gain, seen without scrolling, and the processors follow them | to run |
