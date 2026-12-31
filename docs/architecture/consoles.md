# Several consoles

OpenStentor drives every console that is plugged in, at the same time. This page says what belongs to
a console, what belongs to the application, and what makes it impossible to act on the wrong one.

## Decisions

1. **One process, one session per console.** Two processes would fight over what the computer has once
   (control socket, ports, preferences, routing in PipeWire, icon in the background), and neither could
   refuse a storage because it belongs to the other's console.
2. **One window component per session, for as long as the session lives.** In Slint each window has
   its own globals, so what a console put on the screen cannot be read by another. A console that is
   not shown goes on living in a window that is not visible: its transfers advance, its meters move.
3. **Switching swaps the contents of two windows, not the windows.** On Wayland a program cannot put
   a window where another one was. The properties of both windows are exchanged, every callback is made
   again for the new console, and the pages are created again. `app/build.rs` lists the properties from the `.slint` files: a property
   added to a page is exchanged without anybody thinking of it.
4. **Types instead of conventions.** Storage is made from an `Owner`, folders from a `ConsoleKey`,
   pages from an `AppWindow` that carries its session. None of the three can be built without naming
   a console.

## What belongs to whom

| A console (session) | The application |
|---|---|
| connection, worker thread, watchdog, freeze protection | list of sessions, the one shown |
| transfers, transfer marker, storage question | control socket, WebSocket, OSC server |
| converted sounds, backups, restore log | library of saved shows, library of sounds |
| state of every page, undo, dialogs, selection | page shown, simple or advanced mode, theme |
| edits that wait for an answer of the console, doubt after a lost message, limit on a rising gain | |
| sounds copied here before a pad changes | |
| level meters, remembered routing of applications | preferences, icon in the background |
| name, own window | start at login, language |

## Sessions

`fleet::Fleet` watches the bus and keeps one session per `ConsoleKey` (a hash of the serial number,
the same on every port and in every USB mode). A roster gives a key to one session only.

- Nothing plugged in: one *vacant* session, which shows the search and its advice. The first console
  that appears gets it; a session that has a console never gets another.
- A new console: a new session. It does not take the screen from the one shown.
- Unplugged: the session stays and waits for its own key, on any port. The others do not notice.
- Two consoles that give the same serial number: their names and folders follow the port as well.
- Every update carries its `SessionId`, every command goes through the `Remote` of a session.
- Freeze protection is one state per session, read for the device node of its own console: one that is
  not protected is not opened, and the other goes on. The kernel parameter holds four entries, too few
  for every USB mode of two models; only a guard that keeps each console read covers both.
- The advice about that parameter is one for all the consoles of the computer (`quirks::protect_together`),
  because the command replaces it whole: the current USB mode of each first, then one mode of each in turn.
  A model that is away keeps its places when the parameter protects it. The helper script follows the same
  rule, and a test compares both. While the guard listens, one thing is still said: a parameter with more
  than four entries can keep USB keyboards from working at the next start, so it must be shortened.

## Storage, card, sound, MIDI

Two consoles expose the same disk (same label, same folders). Only where they are plugged in tells them
apart: `place::prove` compares the place of a disk with those of **all** consoles present then.

| Proof | Meaning | Where |
|---|---|---|
| same device | the disk is an interface of the console's own USB device | pad storage, sound card, MIDI (seen on a Pro II, firmware 1.7.7) |
| same port | USB 2 and USB 3 halves of one connector (`port/peer` in sysfs) | card reader `05e3:0764`, expected |
| same hub | a hub that holds only the console and the disk | card reader, if the console has a hub |
| appeared | only one console is connected, and the disk was not there when this session asked for it | card reader, once two consoles were met |
| only console | no other console was met since the application started | what OpenStentor did until now |

A disk of another console is never used, and a label never proves anything. A disk of unknown place is
refused as soon as two consoles are connected, with the reason and what to do. When one is left but
another was met before, a disk that was already there may belong to the one that has gone: it is refused
too. A console that is no longer on the bus owns nothing.

**The place of the card reader was never seen.** Until the check of
[hardware-checks.md](../protocol/hardware-checks.md#several-consoles) is made, take it that a card cannot
be attributed while two consoles are connected, and is refused.

`Storage::attach` returns a `Volume`. Its root is only given after a new check: same block device
number, same path in sysfs, proof still valid. Each file operation asks for it again, so a volume that
replaced another at the same mount point during a batch stops the batch. Unmounting follows the same
rule: the card of the other console is left alone.

The sound card, its meters and its MIDI port are found by the same place.

### What each system provides

| | Linux | Windows | macOS |
|---|---|---|---|
| Console | `/sys/class/hidraw/*/device`, up to `idVendor` | `DEVPKEY_Device_ContainerId` of the HID node | location of the HID device (`hidapi`) |
| Disk | `/sys/class/block/*`, up to `idVendor` | same property on the `USBSTOR` node | `location_id` and `Media[].bsd_name` of `system_profiler SPUSBDataType -json` |
| Port | `port`, `port/peer` | not used | not used |
| Sound | `device.sysfs.path` in PipeWire | container of the audio endpoint | location or serial number in the Core Audio identifier |
| MIDI | sound card in sysfs | not told: refused with two consoles | not told: refused with two consoles |

On FreeBSD the console's place is its port in the device tree (`bus-hub.port`, from `sysctl dev.usbhid`). Its disk
has none, because `geom disk list` and `mount -p` say nothing of the USB device: the disk is recognised by its
description and its folder, and storage is refused as soon as two consoles are connected.

On Windows and macOS only "same device" can be proven: neither the other half of a USB 3 port nor a hub
that holds nothing else. A card reader with a place of its own is therefore accepted there when it is the
only explanation ("appeared", "only console"), never by its place.

**None of this was seen with two consoles on Windows or macOS.** Until the checks E15-44 to E15-47 of
[15-platforms.md](../tests/15-platforms.md) are made, storage is refused there while two consoles are
connected, whatever the places say, and a copy that runs stops when a second console appears. The constant
`TRIED_WITH_SEVERAL` of each system (`crates/device/src/platform`) lifts the refusal. Level meters use the
place at once: at worst a level is missing.

## Folders and existing data

`consoles.json` in the configuration folder holds, for each key: name, model, whether it has its own
window, and which console is the *home* one. The home console keeps the folders that exist today:
nothing moves, so nothing can be lost. It is the last console used by the previous version
(`last-console`), or the first one ever connected. The others use `consoles/<key>/` below the
configuration, cache and state folders, and `backups/<key>/` below the shows folder.

A mixer that is not a RØDE console (a GoXLR) has its key from its serial number, never the same as the
one of a RØDE console with that serial number. It is kept in `consoles.json` like the others, with its name
and whether it has its own window, but it never becomes the home console, is never the last console used and
does not count as a console when storage or pads must know whether one is alone. Its session has no worker:
what a RØDE console is asked is dropped.

Saved shows stay common to all consoles: they can be restored to any of them after the usual comparison.
Between a Pro II and a Duo, `restore/across.rs` first makes the show into one of this model: inputs, processing
(it follows the source, whatever channel plays it), master, ducker, screen and behaviour are carried; faders,
mixes, outputs, headphones, pads and the preamp of the headset input stay as they are, and the comparison says
so. A show of a model that is not known is refused whole. Backups and the undo of a restore are not shared. The restore log names its console and is refused
for another one; a log written before has no name and is accepted only for the home console.

## Interface

`window::AppWindow` replaces the generated type in the whole application crate. It is a window and its
session. `as_weak()` gives a handle on the **session**: a thread or a timer that ends after a switch
finds the console that started it, in whatever window it is by then. `state::<T>()` gives the state of
a page for that session and replaces every `thread_local!`.

`desk::Desk` owns the windows. A switch first leaves the field that has the keyboard, as a click
elsewhere does, and releases what the mouse holds. It then exchanges the contents, silences every
callback, connects the pages of both windows again and makes the page on stage anew. A message of a
console that is not shown appears with its name and an action that shows it. A console in its own
window is never in the main one too: choosing it brings its window forward.

When a text is being typed or a question waits for an answer on the page shown, the window keeps its
console and the other one opens in its own window. A question left open on another page is found open
when its console comes back, and is never on screen for the other one.

A window that is not visible is never drawn. It gets the state of its console twice a second at most,
and the levels only to notice a recording of silence.

Remembering an application for one console makes the others forget it. When two consoles already
remember the same one, the first connected has it until it goes, and nothing is erased. A combined
microphone source finds its channels by the name of the sound card, so it would take those of both
consoles of a model: creating one is refused while another such console is connected.

**For the people who write pages.** What a page remembers goes in `ui.state::<T>()`, never in a
`thread_local!`. What has to survive a switch goes in an exported global, as `in` or `in-out`: a
property of the page itself starts again from its default value. `wire` is called again at each switch.
What a thread or a timer does later goes through `ui.as_weak()`.

## Kinds of mixers

`app/src/mixer.rs` is the one place that says what a kind of mixer can do: its family and its features
(pads of its own, recorder, work on the recordings, computer audio, device settings, setup guide, voice
effects, pages filled from rows). Each window has a `Mixer` global, swapped at a switch like the other
globals of a session, whose defaults are those of a Pro II.

The navigation, the page router, the tab bars and the doors to the setup guide read the features, never
the kind. A page, a tab or a button shows only when the mixer of the window has its function, and a window
that lands on a page its mixer does not have goes to the Console page.

In the desk, a mixer of another family is a session like a console, with a window of its own, a row of the
switcher, a name and its own window remembered, but it takes nothing a RØDE console counts on:

- It has no worker and no Computer page: the worker of a RØDE console that is the only RØDE one keeps the
  sound card the system chose, whatever other mixers are there.
- Shown in the main window, it leaves to the last RØDE console shown the commands that name no console, the
  file of the last console used, the folder of the software mixes and the list of saved shows.
- Its window answers on the pages of the application (Broadcast, OBS, Settings, the soundboard): the desk
  connects them again at each switch, as for a console.
- The vacant seat is offered in the switcher only while nothing else is. When a mixer comes and the main
  window holds the vacant seat, the mixer takes its place; a RØDE console plugged later gets the vacant seat
  as before and comes last in the switcher, without taking the screen.
- A mixer whose support is turned off leaves the switcher: another session takes the main window, its own
  window closes, and it comes back as it was when the support is turned on again.

A mixer whose pages are filled from rows tells them through the `MixerPage` global: lines of settings
(`SettingRow`, drawn by `SettingRows`) and a routing table (`RouteCell`, `RouteMatrix`), built with
`app/src/mixer/rows.rs`. What is done on a line comes back with its key. For a GoXLR, `GoxlrDrawing` holds
its drawing and `GoxlrUtility` what belongs to the application: GoXLR Utility and what it sees.

## Command line, API, OSC, MIDI

- `--console NAME|KEY` and the `console` parameter choose a console. Without it, the console shown is
  used. With two or more, a command that cannot be taken back (recorder, named parameters, raw writes,
  realign) is refused with the list of consoles when none is named.
- What reads a console before it writes (a toggle or mute-all of the command line, a desktop shortcut, the
  tray) sends every write to the console it read, even when another one is shown meanwhile.
- Events carry `console`. A subscription follows the console shown unless it names one, or `*`.
- OSC: `/openstentor/console/<name>/…` for one console, the usual addresses for the one shown.
- MIDI: a binding acts on the console its message came from, unless it names another.

## Failures

| What happens | What OpenStentor does |
|---|---|
| A is unplugged while a copy to B runs | A waits; B is not touched |
| B is unplugged during its own copy | the copy fails, the marker stays, the next connection asks |
| Two disks, one not proven | the proven one is used, the other ignored |
| No disk proven, two consoles | refused, the console gets its storage back |
| Two consoles on Windows or macOS | refused until it was tried there, with the reason |
| Console back on another port | same session, place read again |
| A restore asked for A while B is shown | it was sent by A's dialog through A's `Remote`: it runs on A |
| Own window closed | the console goes back to the switcher; its work goes on |
