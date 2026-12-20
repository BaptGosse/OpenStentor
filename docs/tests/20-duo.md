# Epic 20: RØDECaster Duo

Covers the engine side of the Duo: USB identifiers and modes, freeze protection for every mode of
the Pro II and the Duo, the pad grid (6 pads per bank on a Duo, 8 on a Pro II), boards between the
two models, faders, virtual faders and headphones from the layout, the USB channel order of the
meters and of the computer integration, the simulated Duo and `--demo duo`. The Console page has its
own drawing of the Duo (E04-147, E04-153 to E04-157). Issue: #20.

No Duo was available. The drawing keeps the proportions of the real console, as its maker shows it; everything else
rests on `docs/protocol/values.md`, on `docs/reference-values.md`, on RØDE's USB audio profiles in `alsa-ucm-conf` and on
the simulator. Nothing below has been run yet.

## What is certain and what is assumed

| Fact | Level | Source |
|------|-------|--------|
| Duo USB ids `0050` (stereo), `0095` (multitrack both ways), `0093` (multitrack to the computer only), `0079` (multitrack from the computer only), `004e` (second USB port) | confirmed | `alsa-ucm-conf` profile `RODECaster-Duo`, [AC], [MCP] |
| Duo `0073` (legacy multitrack) and `004f` (legacy, to the computer only) | likely | by analogy with the Pro II's `0072` and `0030`; absent from `alsa-ucm-conf` |
| Duo multitrack capture: 20 channels, main, fader 1 to 4, virtual fader 1 to 5, two channels each | confirmed | `alsa-ucm-conf` profile, never read on a real Duo |
| Duo UCM line numbers (`Line12`, `10`, `8`, `6` for faders 1 to 4, `Line5` to `Line1` for virtual faders 1 to 5, `Line15` main) | deduced | same rule as the Pro II's table read on hardware: lines are numbered by decreasing priority then name; not read on a Duo |
| 4 physical + 5 virtual faders, 6 pads per bank, 42 user pads | confirmed | values.md, `alsa-ucm-conf` (settles the contradiction of reference-values.md: five virtual faders) |
| Pad numbering is column by column on both models | to confirm | drawing and numbering to check on a real Duo |
| The Duo's state tree keeps the Pro II's node counts (702 root nodes, four `HEADPHONE` nodes) | likely | values.md; the engine counts headphones from the model, not from the nodes |
| `0030` of the Pro II is a legacy multitrack mode in `alsa-ucm-conf` but "updating" in values.md | disputed | shown as legacy mode; no place in the kernel parameter, which holds four entries |

## Static

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E20-01 | static | `cargo clippy --workspace --all-targets -- -D warnings` | no warning | to run |
| E20-02 | static | `cargo fmt --check` | clean | to run |
| E20-03 | static | `sh -n packaging/linux/openstentor-protect` | no syntax error | to run |
| E20-04 | static | `grep -rnE "(0x19f7:0x00[0-9a-f]{2}:0x0+400,){4}" README.md docs/install.md flake.nix packaging site/src` | no match: nowhere more than the four entries the kernel takes | to run |

## Unit

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E20-10 | unit | `cargo test -p openstentor-device safety` | a quirk with one id is incomplete for the Pro II and for the Duo, with the missing normal modes listed; the completion remedy names the gap and puts the connected id first | to run |
| E20-11 | unit | `cargo test -p openstentor-device discovery` | each of the 7 Duo ids gives the Duo and its mode, "compatible, untested"; only `0037` and `0094` are "supported"; each model has the 7 modes; the table is sorted; protection ids are the model's, never the other's; a simulated Duo is named a Duo | to run |
| E20-12 | unit | `cargo test -p openstentor-device layout` | the model decides the headphones whatever the node count; both models have nine faders | to run |
| E20-13 | unit | `cargo test -p openstentor-device pads` | grid of 6 and of 8, last slot, bank indices, display order for any number of columns; group by grid | to run |
| E20-14 | unit | `cargo test -p openstentor-device pads::ops` | operations unchanged on a Pro II | to run |
| E20-15 | unit | `cargo test -p openstentor-device --test duo` | Duo banks have 6 slots, video pads are 42 to 47; creation, copy, next free pad, press, transfer target stop at the console's last pad; headphones and strips from the layout; simulated Duo identity; protection ids; restore of a Duo show on the same Duo is identical; a Pro II show on a Duo never writes `boardType` | to run |
| E20-16 | unit | `cargo test -p openstentor-device --test duo a_show_of_the_other_model` | in both directions the processing and the effects go to the channel that plays the source, with the colours, the master and the screen; no fader, source, mix, output, headphone nor pad is written, even when everything is allowed; the plan names both models and what is left | to run |
| E20-27 | unit | `cargo test -p openstentor-device --test duo the_engine_restores` | the engine restores a show of the other model on both simulated consoles, checks it, and a second comparison finds nothing left | to run |
| E20-28 | unit | `cargo test -p openstentor-device --test duo the_headset_input` and `cargo test -p openstentor-device --test duo an_input_the_other` | input 2 keeps its microphone, its gain and its 48 V between two models; an input the console does not have, and a source none of its channels plays, are named | to run |
| E20-29 | unit | `cargo test -p openstentor a_show_of_another_model_is_lit` | the picture of the show lights its own channel, not the one of the console with the same number | to run |
| E20-54 | unit | `cargo test -p openstentor --test all names_shown::the_settings_page_names` | the storage and an empty wireless receiver are told in the language of the person | to run |
| E20-17 | unit | `cargo test -p openstentor-device --test simulator` | the simulated Duo: layout, four `SOLOMUTEBUTTON`, 48 `PADBUTTON`, headphones counted from the model, virtual faders move | to run |
| E20-18 | unit | `cargo test -p openstentor-device diagnostics` | the report shows the USB id and how well the id is known; the Duo's report names a Duo and never a serial | to run |
| E20-19 | unit | `cargo test -p openstentor-device mixes` | headphones beyond the model's are not listed | to run |
| E20-20 | unit | `cargo test -p openstentor-computer console` | every Pro II and Duo id has the mode `alsa-ucm-conf` gives it; half multitrack modes have only the channels they carry; the Duo's lines, PCM positions and names; line numbering follows the UCM priorities for both models | to run |
| E20-21 | unit | `cargo test -p openstentor-computer diagnosis` | unchanged diagnosis for Pro II modes; the two half modes are warnings with their own advice | to run |
| E20-22 | unit | `cargo test -p openstentor meters` | the Duo's 20 channels map to 4 faders and 5 virtual faders; legacy Duo layout is shown as unknown channels; USB 2 of both models | to run |
| E20-23 | unit | `cargo test -p openstentor --test all duo::` | boards between models: preview names the pads that do not fit, nothing is cleared beyond the slots both consoles share, format 2 for a Duo and 1 for a Pro II, invalid pads per bank refused; view of the bank and strips; meter frames | to run |
| E20-24 | unit | `cargo test -p openstentor cli` | `--demo`, `--demo pro-ii`, `--demo duo`, before or after the command, never eats the command name; unknown model refused | to run |
| E20-25 | unit | `cargo test -p openstentor api::socket` | one socket per simulated console | to run |
| E20-26 | unit | `cargo test -p openstentor --test all connection::` | the protection remedy still carries the Pro II ids | to run |

## Demo scenarios

Run with `openstentor --demo duo` (own socket, never answers for a real console). E20-30 to E20-33 run by themselves in the
campaign (`site/campaign/scenarios.json`).

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E20-30 | e2e | `openstentor --demo duo info` | says RØDECaster Duo; 9 channels: 1 to 4 then V1 to V5; the console is a simulation | to run |
| E20-31 | e2e | `openstentor --demo duo pad press 1 6` then `pad press 1 7` | the first works, the second says "pad must be between 1 and 6" | to run |
| E20-32 | e2e | `openstentor --demo duo --json pads` | bank 1 lists pads 1 to 6; `openstentor --demo --json pads` lists 1 to 8 | to run |
| E20-33 | e2e | `openstentor --demo duo channel V5 level 50%` | works; `channel 4 level 50%` is refused and names channels 5 to 9 | to run |
| E20-34 | e2e | `openstentor --demo duo --page pads` (screenshot) | six pads in the bank | to run |
| E20-37 | e2e | `openstentor --demo duo --page console --size 1280x800 --screenshot` and `--size 900x600` | the Duo in its own drawing: no record key, no lamp, recorder on the display (frame and word Record), F12 records; nothing of the Pro II's four headphone knobs or eight pads | to run |
| E20-51 | e2e | `openstentor --demo duo --language fr --page mixes` and the top bar | channel 2 is called « Casque-micro » in the top bar, on Channels and in the Mixes column; the same on the Shows picture | to run |
| E20-52 | e2e | `openstentor --demo duo --page settings`, section Screen and lights | the screen picture shows 1 2 3 4 then V1 to V5; on `--demo` (Pro II) 1 to 6 then V1 to V3 | to run |
| E20-53 | e2e | `openstentor --demo duo --page computer`, Other outputs | the USB outputs of the console are named for the Duo, not for the Pro II | to run |
| E20-35 | e2e | `openstentor --demo` and `openstentor --demo pro-ii` | the Pro II as before | to run |
| E20-36 | e2e | export a bank board on `--demo`, import it on `--demo duo` and back | the preview lists pads 7 and 8 as not fitting, then nothing is cleared beyond slot 6 | to run |

## Hardware: for a volunteer who owns a RØDECaster Duo

First round: nothing here writes to the console. The only change is on your computer, if the
freeze protection is missing (step 2), and `undo` removes it. Send back the text you see, with
your user name and any serial number replaced by `xxx`.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E20-40 | hardware | `lsusb -d 19f7:` with the console on, note the console's firmware and its USB output setting | one line `19f7:0050` with the multitrack output off, `19f7:0095` or `19f7:0093` with it on; send the line | to run |
| E20-41 | hardware | `sudo /usr/libexec/openstentor/openstentor-protect` with the console plugged in (it only shows its plan) | says what the running kernel holds, whether the protection is active, incomplete or missing for the four normal USB modes of the Duo, and plans four entries at most, starting with the id of step 40; send the text | to run |
| E20-42 | hardware | **care** (boot parameters of your computer, not of the console): if step 41 says incomplete or missing, `sudo /usr/libexec/openstentor/openstentor-protect apply`, restart, then step 41 again | active; the same command with `undo` removes it | to run |
| E20-43 | hardware | `openstentor info` | RØDECaster Duo, "compatible, untested", your USB mode, protection active; send the text | to run |
| E20-44 | hardware | `openstentor raw resync` | "Full state received again in N ms, identical" or "with changes"; send the line | to run |
| E20-45 | hardware | `openstentor --json state`, count the channels and the pads of bank 1 | 9 channels (1 to 4, V1 to V5) and 6 pads; send the numbers | to run |
| E20-46 | hardware | `openstentor pads`, compare with the console's screen | pad 1 at the top left, pad 2 under it, then down the next column; say if it is not so | to run |
| E20-47 | hardware | `openstentor watch --topic pad`, press the pads of bank 1 one by one on the console | bank 1, pad 1 to 6 in the order you pressed them; send what it prints | to run |
| E20-48 | hardware | the diagnostic report button of the connection screen | the report lists `USB id`, the mode and how well the id is known; send it | to run |
| E20-49 | hardware | with the multitrack output on: `pw-dump \| grep -E 'node.name\|node.description\|audio.channels'`, replace the serial in the names by `xxx` | 20 channels on the multitrack capture; nodes ending `Line15` (Main), `Line12`, `Line10`, `Line8`, `Line6` (Fader 1 to 4), `Line5` to `Line1` (Virtual Fader 1 to 5), `Mic`; send the whole output | to run |
| E20-50 | hardware | second round, **care** (changes a setting on the console, by you, on its screen): switch the USB multitrack output off, pre-fader, post-fader, and the expanded USB 1 input, running `lsusb -d 19f7:` each time | `0050` off; `0093` with the output on and the standard input; `0079` with the expanded input and the output off; `0095` with both; note the menu names; OpenStentor reconnects by itself and says the mode changed | to run |

### What to send back

- the lines asked in the table, as text;
- the console's firmware version and the name of the USB menu you used;
- anything that looked wrong on the screen or in the numbers, even if it seems small;
- never a serial number, a network name or a password: the report removes your user name and host
  name, check the rest.
