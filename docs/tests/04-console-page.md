# 04. Console page

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E04-01 | unit | `cargo test -p opencaster view` | names, colours, levels and fader positions of the strips | to run |
| E04-02 | unit | `cargo test -p opencaster --test ui --test meters` | strips and meters drive the window | to run |
| E04-10 | e2e | `--busy --size 2100x1600 --screenshot`, next to your own console | same proportions and places for every part | to run |
| E04-11 | e2e | resize the window from 900x600 to ultra-wide | the console keeps its ratio, always whole, names readable | to run |
| E04-12 | e2e | drag V1 on the drawn display, roll the wheel on it, then turn the encoder | level follows, the reading shows next to it, the encoder moves the strip touched last | to run |
| E04-13 | e2e | press a channel key | white frame on it; the Channels page opens on the same channel | to run |
| E04-14 | e2e | right click on a strip, a pad, the record key and a virtual strip | a menu for that object; each line does what it says | to run |
| E04-15 | e2e | point at fader 5 of the demo console | heard level and fader position, "set apart by software"; the menu explains it | to run |
| E04-16 | e2e | record, then press again | lamp red while recording, orange and steady when paused, state on the drawn display | to run |
| E04-17 | e2e | play a pad | bright key with its progress | to run |
| E04-18 | e2e | advanced mode | meter and percentage on each strip, full strip of the selected channel on the right | to run |
| E04-30 | hardware | move each physical fader | the drawn cap follows without delay | to run |
| E04-31 | hardware | mute and listen from the drawing, then from the console (**care**: cuts the sound of a channel; press again to undo) | lamps agree on both sides | to run |
| E04-32 | hardware | short then long press on the drawn record key (**care**: writes a recording) | records and pauses, then stops, like the real key | to run |
| E04-33 | hardware | compare the meters of the drawing with the display of the console | same channels move together | to run |
