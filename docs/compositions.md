# Compositions

A composition is a named list of steps that one press runs. "Interview" can switch OBS to the scene Interview, show the
overlay with the guest's name, unmute channel 2, set the music of the radio mix to -20 dB and start recording; "Pause"
can switch to "Be right back", mute every microphone and play the jingle. Compositions are kept on this computer
(`compositions.json` in the data folder), never on the console.

## Making one

On the OBS page, the Compositions tab. The key before a name runs it, or stops it while it runs; "Edit" opens it below the list. "New composition" adds one with a name and a colour. "Add a step" adds a step after the one that
is open; each step has a family and an action, then its choices:

| Family | Actions |
|---|---|
| Console | mute or unmute a channel, set a virtual fader, press a pad, select a bank, start, pause, resume, stop the recording, drop a marker |
| OBS | switch or fade to a scene, take the preview, cut, show or hide a source, mute a source, set its volume, restart a media, studio mode, start or stop OBS recording, streaming, the virtual camera, save the replay, take a screenshot |
| Radio and network | start or stop the radio stream (every destination or one), turn an output of the local network on or off |
| Mixes | set the level of a channel in a mix, mute it, put it in or out |
| This computer | play a tile of the soundboard, stop all sounds |
| Sequence (advanced mode) | wait some time, ask before going on |

The scene, the mix and the sound are picked from what exists now. A step that lacks a name (a scene, a source) is marked
and the composition will not start until it is finished. "Run now" tries it.

Advanced mode adds the sequence steps and "Go on after a step that fails". A wait stops at once when the composition is
stopped. A question waits on the computer (a message says so; OBS, Compositions shows Go on and Stop here, and the
phone card shows them too) and ends the composition if the answer is no or if nobody answers within two minutes.

## How it runs

One composition runs at a time, on its own thread, so the window stays free. The steps run in order, each one by the
executor that already does it for pads, shortcuts and the API (the console commands, OBS through its WebSocket, the radio
destinations, the software mixes, the soundboard). A step that fails stops the composition, with a sentence that says
which step and why, unless the composition goes on after an error: then the others run and the end says how many failed.
Pressing a second composition while one runs is refused with a message; "Stop" ends the running one after its current step.

## Running one

- **A pad of the console.** Pads, Computer, "Run a composition". It is a MIDI trigger pad with a binding of the type
  `composition`, like the other bindings (Settings, MIDI bindings shows it).
- **A video pad.** OBS, Compositions, "Where it runs", "Add a video pad": the composition then replaces what that video
  pad does in OBS (Camera 1, Scene A, Cut and so on). It also works when OBS is not connected. "Video pads drive OBS" has to be on.
- **A keyboard shortcut.** Settings, Keyboard shortcuts lists each composition among the actions, so each has its own key.
  The command line form is `openstentor composition run <name>`.
- **The API.** `compositions.list`, `composition.run`, `composition.stop`, `composition.answer`, and the `compositions` topic
  ([automation.md](automation.md)). They are allowed on the local socket, the WebSocket and the paired phone.
- **The phone.** The remote page has a Compositions card with one key per composition, a Stop key while one runs and the
  question when a step asks one.
- **Companion.** The action "Composition: run it" has a dropdown (a name can be typed), "Composition: stop the one that runs",
  and one preset key per composition. The list is read when the module connects.

## Limits

A composition has at most 60 steps, a wait at most 10 minutes, and there are at most 100 compositions. A file written by a
newer version is shown and never written over. Compositions are not on the console, so a show restore does not bring them
back: they are saved with the data folder of the application.
