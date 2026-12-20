# Automation and remote control

Every control of the console can be scripted, and several programs can use it at once.
Only one process talks to the console: the application. While it runs, the command line and every
other program go through its **local socket**; when it does not run, the command line opens the
console itself. The same commands are available, when you turn them on, over **WebSocket** and
**OSC**, and the console's **MIDI** pad triggers can start any of them.

- Version of the interface: **1** (`api.version`). It only changes when something is removed or
  changes meaning; new methods and new fields can appear at any time, so clients must ignore
  fields they do not know.
- Commands use human names: a channel is a number from 1 to 9 or a name, a pad is a bank and a
  pad counting from 1. Raw paths into the console's state tree are never needed.

## Command line

```
openstentor                              # open the application (a second launch shows the first window)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # channel 3, or V1, V2, "Combo 1", or the name you gave it
openstentor channel Alice mute                  # a channel you named Alice on the Channels page
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # physical channels only
openstentor channel V2 level 80%                # virtual faders only (7 to 9); 0.8 works too
openstentor mute-all [on|off|toggle]            # every channel at once, for an emergency
openstentor pad press BANK PAD
openstentor pad shown PAD                       # a pad of the bank the console shows now
openstentor pad save BANK PAD [--cut] [--output DIR]   # save the sound of a pad to this computer
openstentor sound play NAME                     # a tile of the soundboard of this computer, whatever the case
openstentor sound stop [NAME]                   # one tile, or every sound of this computer
openstentor virtual list | create [START] [--name NAME] [--offer]   # virtual channels, see virtual-channels.md
openstentor virtual channels CHANNEL [INPUT]... | offer CHANNEL [on|off]
openstentor virtual effect CHANNEL EFFECT [on|off] [SETTING=VALUE]... [--place N]
openstentor guest invite [--no-open]           # a VDO.Ninja room for a remote guest, see guests.md
openstentor sound list                          # the tiles, page by page
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor recording play UID | pause|resume|stop [UID]   # what the console plays (UID: the number `recordings` lists)
openstentor recording seek UID [SECONDS]       # jump on the console (confirmed on a console)
openstentor recording delete UID... --yes      # cannot be undone; local socket only
openstentor show list | save [--include-credentials] [--output DIR]   # (also: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # every console, with the names --console takes
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # developers only
openstentor raw watch                                   # every property change (console to itself)
openstentor realign                                     # tell which levels are not the one of the fader
openstentor check-update                                # is a newer version out? (also --check-update; with --demo, simulated)
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # manual page on standard output
```

`--console NAME|KEY` chooses a console when several are connected, see [Several
consoles](#several-consoles). `--json` prints the result of any command as JSON, `--demo` uses the simulated console (`--demo duo` the simulated RØDECaster Duo, `--demo pro-ii` or `--demo` alone the Pro II) (and the
application's demo socket, if a demo application runs). Repeat `--demo` to simulate several
consoles at once: `--demo pro-ii --demo duo`. Exit codes: 0 success, 1 failure, 2 wrong
usage. `--page PAGE`, `--screenshot FILE` and `--theme light|dark|system` still apply to the application
without a command. `--demo` and `--screenshot` are light without `--theme`, whatever the computer.

`openstentor check-update` makes one look, prints the result and exits with 0 whether or not there is a newer version; it fails
only when it could not look (no network, the site did not answer, an answer that cannot be read). It sends one request to
`https://openstentor.baptgosse.eu/version.json` with the user agent `OpenStentor` and nothing else, and never downloads or installs
anything. With `--json` it prints `{"current", "latest", "newer", "install"}`, where `install` is `package-manager` when the program
comes from one of our repositories (the next version then arrives with the system) and `download` otherwise. With `--demo` the look is
simulated and never uses the network: `--state update=new` (also `latest`, `package`, `offline`, `no-answer`, `unreadable`) says what it finds.

Install completions and the manual page, for example:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` is now `raw set PATH NAME VALUE --unsafe`, and the old `watch` output is
`raw watch`; `watch` prints the human events below.

## Local socket

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` for `--demo`, `openstentor-demo-duo.sock` for `--demo duo`, the names joined for several; `OPENSTENTOR_SOCKET`
overrides the path). JSON-RPC 2.0, one JSON message per line, UTF-8. Lines are limited to 64 KiB.
A client that reads too slowly (256 messages behind) or sends an oversized line is disconnected.
Requests without `id` are notifications and get no answer.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Writes are queued for the console and answered at once; read the state (or subscribe to events)
to see the effect, which the console confirms a few milliseconds later. Batch requests are not
supported.

### Methods

| Method | Params | Result |
|---|---|---|
| `api.version` | none | `{api_version, app, app_version}`; on the local socket also `program`, the copy that answers, and `folder`, where it keeps its files |
| `consoles.list` | none | `[{number, name, model, state, shown}]`, with `key` on the local socket |
| `state.get` | none | connection, console, `channels[]`, current pad bank (each slot has `colour`, the index 0 to 11 of the console's pad palette, and `hold`), recorder |
| `channels.list` | none | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` is the name given to the channel, absent when there is none |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (physical channels) | `{ok}` |
| `channel.level` | `channel`, `level` 0 to 1 (virtual faders only) | `{ok}` |
| `pads.list` | none | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` 1 to 8, `pad` 1 to 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (local socket only) | `{folder, files[], skipped[]}`; paths on the local socket only |
| `pad.hold` | `bank`, `pad`, `down` | `{ok}`: one edge of a pad that plays only while held (`hold` in `state.get`); other pads answer `invalid_params`, use `pad.press` |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | none | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | none | `{ok}` |
| `recordings.list` | none | storage volumes, recorder, recordings |
| `recording.play` | `uid` | `{ok}`: plays that recording of the card on the console, or resumes it when it is paused; `invalid_params` for a number the console does not list, `wrong_state` when it already plays |
| `recording.pause` `resume` `stop` | optional `uid` | `{ok}`: pause needs a recording that plays, resume a paused one, stop any loaded one; `wrong_state` otherwise, or when `uid` is not the recording the console has loaded |
| `recording.seek` | `seconds`, optional `uid` | `{ok}`: moves the loaded recording to `seconds` from its start, held between 0 and its length (`playerJumpToSample`, in samples at 48 kHz). `not_allowed` until `player-seek` is on |
| `recording.delete` | `uids`, `confirm` | `{ok, deleted}`: local socket only; deletes the recordings from the card one at a time, each once the previous one has left the list. `not_allowed` until `delete-recordings` is on and without `"confirm": true` (`--yes`); `failed` when a recording is still listed after a few seconds, the others are then not asked for. The recording that plays is stopped first |
| `shows.list` | none | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (local socket only) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | see below |
| `midi.note` | `channel` 1 to 16, `note`, `velocity` (100), `duration_ms` (100, max 5000) | `{ok}` |
| `app.show` | none | `{ok}`, raises the window |
| `sounds.list` | none | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`; `file` on the local socket only |
| `sound.play` | `name` | `{ok}`: presses the tile of the soundboard called `name`; no console is needed |
| `sound.stop` | `name` (every sound without it) | `{ok, stopped}` |
| `obs.state` | none | `{state, connected, detail?, scenes[], program, preview, studio, recording, streaming}`; `state` is `off` (the application does not follow OBS: turn on "Control OBS" in OBS, Scenes and pads), `connecting`, `connected` or `down` (`detail` says why); no password, ever |
| `obs.scene` | `scene` | `{ok}`: puts the scene on air, or in preview when studio mode is on (the switcher of the OBS pads); `invalid_params` for a scene OBS does not have, `not_connected` when OBS does not answer |
| `obs.transition` | none | `{ok}`: studio mode, takes the preview on air with the transition chosen in OBS, Scenes and pads; `wrong_state` when studio mode is off |
| `obs.studio` | `on` | `{ok}`: turns studio mode on or off |
| `streaming.state` | none | `{code, state, running, on_air, destinations[]}`; `code` is `off`, `starting`, `on` or `ended`, `state` the same in words; each destination is `{index, name, kind, code, state, live, trouble, server?}` with `code` one of `off`, `incomplete`, `connecting`, `live`, `retrying`, `failed`, `stopped`; `server` (address without any password) on the local socket only |
| `streaming.start` | optional `destination` | `{ok}`: starts the radio stream and returns at once (`code` goes `starting`, then `on`). `destination` is the number from `streaming.state` or a name and starts that one alone; `wrong_state` when a stream already runs or no destination is set up |
| `streaming.stop` | optional `destination` | `{ok}`: stops all of it, or one destination while the others stay on air (the stream ends with the last one); `wrong_state` when nothing runs |
| `lan.state` | none | `{sharing, outputs[]}`, one entry for each of `http`, `rtp`, `rtsp`, `ndi`, `vban-send`, `vban-receive`: `{name, label, on, running, text, address?, who, private, listeners?, packets?}`; `on` is the switch, `running` whether it serves now (`text` says why not); `address` is left out when it holds the private key of the HTTP stream (`private`), on the network |
| `lan.share` | `on` | `{ok, output}`: the HTTP stream of Simple mode, as its switch in Broadcast, Local network; `output` is its entry as in `lan.state`, so a refusal (no ffmpeg, a port in use) shows in `text` |
| `lan.output` | `name`, `on` | `{ok, output}`: one output by name, as its switch does; `invalid_params` for another name; turning `vban-receive` on is `not_allowed` from the network |
| `mixes.list` | none | `{mixes: [{id, name, stereo, limiter, offer, microphone?, delay_ms, effects: [{effect, on, settings}], channels: [{channel, source, name, in, muted, level_db, pan, around}]}]}`: the mixes of this computer (Broadcast, Mixes), which are also its virtual channels, for the console shown; `effects` are in the order the sound goes through them, `around` says that a channel is added after them, `delay_ms` is how long they hold the sound back, `microphone` is the name to choose in other programs while it is offered; `channel` is the position in the mix from 1, `source` is `main`, `fader-1`, `chat`… |
| `mix.strip` | `mix`, `channel`, and `level_db` (-90 to 10), `muted`, `in` (at least one) | `{ok, mix, strip}`: changes one channel of a mix and returns it as `mixes.list` does. `mix` is the number or the name of a mix, `channel` its position, its source or its name; the outputs that read the mix follow at once |
| `mix.create` | optional `start` (`microphones`, `microphones-and-pads`, `everything`, `empty`, the default), `name`, `offer` | `{ok, mix}`: makes a virtual channel and returns it as `mixes.list` does |
| `mix.channels` | `mix`, `channels[]` | `{ok, mix}`: these channels go in, the others are taken out; each is a position, a source or a name. Nothing changes when one is unknown |
| `mix.effect` | `mix`, `effect`, and `on`, `settings` (an object) or `place` (from 1), at least one | `{ok, mix}`: one of `low-cut`, `noise-reduction`, `gate`, `de-esser`, `equaliser`, `compressor`, `gain`, `limiter`; the names and the values of the settings are those of `mixes.list`, and one out of range is `invalid_params` |
| `mix.offer` | `mix`, `on` | `{ok, mix}`: makes it a microphone for other programs, or stops |
| `events.subscribe` / `events.unsubscribe` | see Events | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | local socket only |

`channel` is a number (`3`) or a name: the label (`"V1"`), the name given to the channel on the
Channels page (`"Alice"`) or what the channel plays (`"Combo 1"`), case does not matter. A number
always means the position, even when a channel was given that number as its name. The label is looked
at first; when it matches nothing, the name given to a channel and what a channel plays count
together, so a name given to one channel and played by another is `ambiguous_channel`, like any name
that matches several channels. The names given to channels stay on the computer: they are
never written to the console, and the console that is asked decides which names count (`--console`).

A **level** can only be set on virtual faders. A physical channel's level follows its hardware
fader; writing it from a program was found to cut the sound on a real console, so it is refused.
`raw.set` also refuses `mixLevelWithAnchor`.

A raw write of `channelInputSource` is checked the way the Channels page checks a choice of source. Without
`unsafe: true` (`--unsafe`), the error says why when the source would be on two channels at once, or would be heard
as soon as it arrives (fader up, channel in listen mode, a level of its own in a mix, or a fader whose place the
console does not tell). With it, the write goes through as given: raw access never moves a source off another channel.

`recorder.start` needs an idle recorder, `pause` a recording one, `resume` a paused one, `stop`
and `marker` a running one; anything else is `wrong_state` (not a toggle that does the opposite
of what you meant). The recorder commands press the record button the way the console does;
their effect on a real console has not been checked yet.

`recording.play`, `pause`, `resume` and `stop` drive the player of the console and were checked on a RØDECaster Pro II
(firmware 1.7.7): pause keeps the position and play on a paused recording goes on from it. Moving around and deleting
write requests that were never seen on a real console, so they stay off until their behaviour under test is on (see
below); `recording.delete` also refuses to run without `confirm`, because a deleted recording is gone for good.

### OBS, going on air, the network and the mixes

These methods are about the application, not a console: they take no `console`, they are answered the same with two
consoles connected, and the command line answers `not_running` when the application is not running.

- **OBS.** `obs.scene`, `obs.transition` and `obs.studio` ask OBS through its WebSocket server, with the address and
  password of OBS, Scenes and pads (the password is never in an answer). They work whether or not "Control OBS" is on; `obs.state`
  and the `obs` topic tell what the application knows of OBS, which it only follows while "Control OBS" is on.
- **Going on air.** `streaming.*` drive the radio destinations of Broadcast, Radio, exactly as its Start and Stop
  buttons do (same encoder, same "follow the recording" rule). They need the application window to exist (it may be
  hidden in the tray); `timeout` means it did not answer.
- **The network.** `lan.share` and `lan.output` are the switches of Broadcast, Local network, with the same checks: what a
  switch refuses (no ffmpeg, a port in use, a password to choose) is told in the `text` of the answer.
- **Mixes.** `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` and `mix.offer` read and change the mixes of
  Broadcast, Mixes, which are the virtual channels of the Computer page ([virtual-channels.md](virtual-channels.md)): they
  never write to the console. None of them deletes a mix.

```
-> {"jsonrpc":"2.0","id":1,"method":"streaming.stop","params":{"destination":"Backup"}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"mix.strip","params":{"mix":"Radio","channel":"fader-2","muted":true}}
<- {"jsonrpc":"2.0","id":2,"result":{"ok":true,"mix":1,"strip":{"channel":3,"source":"fader-2","name":"Combo 2","in":true,"muted":true,"level_db":0.0,"pan":0.0,"around":false}}}
```

### Compositions

A composition is a named list of steps that one press runs (see [compositions.md](compositions.md)). The methods take no
`console` and are answered like the ones above; the paired phone may call them and subscribe to the topic.

- `compositions.list` gives `{"compositions":[{"id":1,"name":"Interview","colour":3,"steps":5,"running":false}],"running":null}`.
- `composition.run` takes `id` or `name` (whatever the case) and answers once the composition has started: `{"ok":true,"id":1,"name":"Interview","steps":5}`.
  It refuses with `wrong_state` when another composition runs, when it has no step, or when a step is not finished.
- `composition.stop` ends the one that runs after the step it is on. `composition.answer` with `{"yes":true}` or `{"yes":false}`
  answers the question of an "Ask before going on" step.
- The topic `compositions` sends `{"topic":"composition","id":1,"name":"Interview","state":"step","step":2,"steps":5,"text":"Switch OBS to Interview"}`,
  where `state` is `started`, `step`, `waiting`, `failed`, `done`, `stopped` or `declined`. A step that failed while the
  composition goes on is `failed` too; the end of one that stopped there is `failed` with the reason in `text`.
- Command line: `openstentor composition list`, `composition run Pause`, `composition stop`. A composition is also a
  global shortcut (Settings, Keyboard shortcuts) and an action of a pad (Pads, Computer, Run a composition).

```
-> {"jsonrpc":"2.0","id":1,"method":"composition.run","params":{"name":"Be right back"}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true,"id":2,"name":"Be right back","steps":3}}
```

### Several consoles

Every method that concerns a console takes `console`, besides its own parameters: the name shown by
the application (case does not matter), the number of `consoles.list`, the first characters (4 at
least) of the key, or a word of the name that no other console has (`duo`). `param.set` with `"console": "studio"` is for that one, whatever the window shows.

Without `console`, a command goes to the console the main window shows. With two consoles connected,
what cannot be taken back (`recorder.*` that write, `recording.delete`, `param.set`, `raw.set`, `realign`) is refused
with `ambiguous_console` and the list of names. A name nobody has is `unknown_console`.

Events carry `console`, the name of the console they come from. `events.subscribe` follows the console
shown: after a switch, its whole state is sent. With `"console": "studio"` it follows that one, with
`"console": "*"` all of them.

### Named parameters

`param.get`/`param.set` give stable names to the useful values. `param.list` lists them:

| Name | Type | Writable |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | text | no |
| `recorder.state`, `recorder.elapsed_ms` | text, integer | no |
| `pads.bank` | integer 1 to 8 | yes |
| `channel.<n>.label` | text | no |
| `channel.<n>.mute`, `channel.<n>.listen` | boolean | yes |
| `channel.<n>.level` | number 0 to 1 | yes, virtual faders |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | text, boolean | no |

`<n>` is a number or a name without dot. Booleans accept `true`/`false`, `on`/`off`, `1`/`0`.

### Events

`events.subscribe` with `topics` (empty: every topic of the console but meters), `channels` (empty: all) and
`meters_hz` (1 to 30, default 10) turns the connection into an event stream. Events are
notifications `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Topic | Fields | When |
|---|---|---|
| `connection` | `state`, `detail` | link to the console changes: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | the whole channel as in `channels.list` | mute, listen, level (changes above 0.4 %) or name |
| `pad` | `bank`, `pad`, `name`, `active` | a pad starts or stops, or is renamed |
| `bank` | `bank` | the bank shown on the console changes |
| `recorder` | as `recorder.get` | state change, and every second while recording |
| `meters` | `channels[9]` and `main`, each `{peak_db, rms_db, clip}` | only when asked, at most `meters_hz` per second |
| `obs` | as `obs.state` | anything it tells changes (connection, scenes, scene on air or in preview, studio mode, recording, streaming); only when the application follows OBS |
| `streaming` | as `streaming.state` | a destination or the stream changes state; the time "live for" is not an event |
| `lan` | as `lan.state`, without the private link | an output is turned on or off, starts, fails, or its listeners change |
| `mixes` | as `mixes.list` | a mix or one of its channels changes, from the application or from `mix.strip` |
| `compositions` | `{"topic":"composition","id","name","state","step","steps","text"}` | a composition starts, goes to a step, waits for an answer, fails or ends; no event at subscription |

`obs`, `streaming`, `lan`, `mixes` and `compositions` are about the application, not about a console: they are never part of "everything", a
subscription gets them only when it names them, they carry no `console` and ignore `channels`. The first event of
`streaming`, `lan` and `mixes` comes within a second of subscribing, then one for each change. `watch` prints them too
(`openstentor watch --topic streaming`).

Meters come from the application's audio capture of the console; `watch` without the
application cannot show them.

### Error codes

The `error.data.code` string and the JSON-RPC number never change:

`parse_error` -32700, `invalid_request` -32600, `method_not_found` -32601, `invalid_params`
-32602, `internal` -32603, `not_connected` -32000, `unknown_channel` -32001, `ambiguous_channel`
-32002, `unknown_pad` -32003, `unknown_parameter` -32004, `read_only` -32005, `not_allowed`
-32006, `wrong_state` -32007, `timeout` -32008, `too_large` -32009, `unsupported` -32010,
`failed` -32011, `not_running` -32012, `unknown_console` -32013, `ambiguous_console` -32014,
`unknown_sound` -32015.

## Examples

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (standard library only)

```python
import json, os, socket

class OpenStentor:
    def __init__(self, path=None):
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.connect(path or os.path.join(os.environ["XDG_RUNTIME_DIR"], "openstentor.sock"))
        self.file = self.sock.makefile("rw", encoding="utf-8", newline="\n")
        self.next_id = 0

    def call(self, method, **params):
        self.next_id += 1
        self.file.write(json.dumps({"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params}) + "\n")
        self.file.flush()
        while True:
            message = json.loads(self.file.readline())
            if message.get("id") == self.next_id:
                if "error" in message:
                    raise RuntimeError(message["error"]["data"]["code"] + ": " + message["error"]["message"])
                return message["result"]

oc = OpenStentor()
oc.call("channel.mute", channel="V1", muted=True)
oc.call("events.subscribe", topics=["pad", "recorder"])
while True:                       # events arrive as notifications
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

The application serves a dock for OBS itself. On the OBS page turn on **Dock in OBS** and press "Copy",
then in OBS open the menu Docks, Custom Browser Docks, give the dock a name, paste the address and click Apply. The dock
shows, from top to bottom, a status line; the scenes, the one on air marked and, in studio mode, the preview marked and a
Take key (a sentence replaces them while "Control OBS" is off or OBS is not connected); the pads of the bank with their
colours and names, and the previous and next bank; the recorder of the console (time, start, stop, marker); and a mute key
for each channel. It is dark like OBS, light when the system asks, reconnects by itself and releases a held pad when OBS
loses the focus.

On Linux, OBS has these docks on X11 only. Under Wayland its menu is missing: paste the address in a browser window and keep it beside
OBS, the page is the same. OBS started with `QT_QPA_PLATFORM=xcb` uses X11, but the OBS of Fedora 44 (32.1.1) then closes at start as
soon as it has a browser dock. The dock was tried in the OBS 32.2.0 of its authors on Ubuntu, with the simulated console.

The dock is a page of its own, off by default (`obs_dock_enabled`). It listens on `127.0.0.1` only, whatever `bridge_listen`
says, on port 9176 (`obs_dock_port`, shown in advanced mode). Its address is `http://127.0.0.1:9176/dock?key=<secret>`.
The secret is the dock's own, kept in `obs-dock-key` in the configuration folder (readable by you only); it is neither the
API token nor a paired phone, and it appears in no log, report or answer. The page and its WebSocket (`/dock/ws`) answer 401
without it. "New address" makes a new secret and cuts the open docks at once; turning the dock off cuts them too. The dock may
call `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`,
`bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` and `obs.studio`,
and subscribe to the topics `connection`, `channel`, `pad`, `bank`, `recorder` and `obs`; anything else is `not_allowed`.

To make a dock of your own, load a page of yours in the same menu, served for instance by
`python3 -m http.server --bind 127.0.0.1` (the page's origin must be `localhost`, `127.0.0.1` or listed in the preferences).
Turn the WebSocket on first and copy the token from `~/.config/openstentor/api-token`:

```html
<button id="mute">Mute mic</button> <span id="state"></span>
<script>
  const ws = new WebSocket("ws://127.0.0.1:9171/?token=PASTE_THE_TOKEN");
  const call = (method, params) => ws.send(JSON.stringify({jsonrpc: "2.0", id: 1, method, params}));
  ws.onopen = () => call("events.subscribe", {topics: ["channel"], channels: [1]});
  ws.onmessage = (m) => {
    const e = JSON.parse(m.data).params;
    if (e && e.topic === "channel") document.getElementById("state").textContent = e.muted ? "muted" : "live";
  };
  document.getElementById("mute").onclick = () => call("channel.mute", {channel: 1, muted: true});
</script>
```

Start the console's recorder with OBS, in an OBS Python script (Tools, Scripts):

```python
import subprocess
import obspython as obs

def on_event(event):
    if event == obs.OBS_FRONTEND_EVENT_RECORDING_STARTED:
        subprocess.Popen(["openstentor", "record", "start"])
    elif event == obs.OBS_FRONTEND_EVENT_RECORDING_STOPPED:
        subprocess.Popen(["openstentor", "record", "stop"])

def script_load(settings):
    obs.obs_frontend_add_event_callback(on_event)
```

### Stream Deck

- Simplest: the **System, Open** action with `openstentor channel 3 mute toggle`, or
  `openstentor pad press 1 4`. Each press starts a short command that talks to the running
  application.
- With feedback (a key that shows the mute state), levels, pad colours and the recorder time: the
  Bitfocus Companion module, described next.

### Stream Deck and control surfaces (Companion)

`integrations/companion/` holds a module for [Bitfocus Companion](https://bitfocus.io/companion), which turns a Stream
Deck (and Stream Deck+, Stream Deck Pedal, Loupedeck, X-keys, a phone or tablet, MIDI or OSC controllers) into a control
surface for the console. It talks to the application's WebSocket, so the application must run and the WebSocket must be on
(Settings, Remote control). Add a connection of type "OpenStentor (RØDECaster)" in Companion with the host, the port
(9171) and the token of `~/.config/openstentor/api-token`; the console number is only needed to pin one console when
several are connected.

- **Actions**: mute and listen of a channel (on, off, toggle), the level of a virtual fader (set, step up or down; a
  rotary key turns it), a pad (press, or hold while the key is down), the pad bank (select, next, previous), the recorder
  (start, pause, resume, stop, marker, or one key that picks start, pause or resume), the recording player, the
  soundboard of the computer, OBS (scene, take, studio mode), going on air (start, stop, toggle, one destination or all),
  sharing the sound on the network (on, off, toggle; each output) and a channel of a mix on the computer (mute, in or out,
  level).
- **Feedbacks**: channel muted or listening, pad playing, bank shown, recording, paused, connected; the colour of the pad as
  the console shows it; a level bar (peak, RMS or fader) drawn along the key; OBS scene on air (red) or in preview
  (green), studio mode; on air, a destination live or in trouble; sharing on the network; a mix channel muted or out.
- **Variables**: console name, connection state, recorder state and time (`mm:ss`), current bank, the name and mute
  state of each channel and the name of each pad of the bank shown, the scenes of OBS, the state of going on air and
  of the sharing.
- **Presets**: pages for Channels, Pads, Recorder, Banks, OBS (a key for each scene, take), On air, Network and Mixes to
  drag onto a page.

The status in Companion says whether the application is reachable, whether the token was refused, and what the console is
doing. The module reconnects by itself (1 second, doubling up to 30 seconds) and forgets what it showed while the link
is down. What the API does not offer cannot be a key: loading a show, for instance. Installation and the list of what is
available:
[integrations/companion/README.md](../integrations/companion/README.md).

## WebSocket

Off by default. Turn it on in the preferences (`websocket_enabled`); it listens on
`bridge_listen` (default `127.0.0.1`) and `websocket_port` (default 9171).

- JSON-RPC over text frames, same methods and events as the socket; one message per frame, 64 KiB
  at most.
- The **token is required**: `ws://127.0.0.1:9171/?token=...` or `Authorization: Bearer ...`. It is
  created once, readable by you only, in `~/.config/openstentor/api-token`; delete the file and
  restart to change it.
- A request with an `Origin` header (a web page) is refused unless the host is `localhost`,
  `127.0.0.1` or `[::1]`, or the origin is in `websocket_origins`.
- Not available from the network: `raw.*`, `show.save` with `output`, file paths in answers, the private link of the HTTP
  stream and the address of a radio server (`lan.state`, `streaming.state`), turning on `vban-receive`
  (`lan.output`). No method of any interface returns a password, a key or an API token.

## Remote from a phone

A page served by the application, for a phone or tablet on the same network (Android and iOS alike, no
app to install). It shows the recorder (start, stop, marker, time), the nine faders (mute and listen keys,
a slider on the virtual ones, the level of the physical ones read-only) and the pads of the bank with their
colours, with the previous and next bank, and, once radio destinations are set up (Broadcast, Radio), an "On air"
key that starts and stops the stream and says how it goes. A pad that plays only while held plays while the finger is on it.
The page follows the colours of the system (light or dark) and speaks the language of the application.

Off by default. Turn on **Remote control from a phone or tablet** in the Settings, under Remote control; the
page is then at `http://<address of this computer>:9173/remote` (the Settings show the address). It is its own
listener, on every address of this computer, because the phone is another device: that is your explicit
choice, and it leaves `bridge_listen` and the WebSocket on `127.0.0.1` for everything else.

- **Pairing.** The page asks for the 6-digit code shown in the Settings. A code works once, for 10 minutes,
  and dies after 5 wrong tries (the Settings then show a new one; "New code" makes one at any time). The
  code is traded for a token of 256 random bits that the phone keeps in its browser. This computer keeps only
  the SHA-256 of each token, in `remote-devices` in the configuration folder (readable by you only), for 16
  devices at most. "Forget the paired devices" erases them and cuts the pages that are open.
- **Scope.** A paired token is not the API token. Its WebSocket (`/remote/ws?token=...`) answers `state.get`,
  `consoles.list`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `channel.listen`,
  `channel.level`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`,
  `recorder.marker`, `streaming.state`, `streaming.start`, `streaming.stop` and the events; any other method is
  `not_allowed`. The requests go through the same code as
  the other bridges, so the same guards apply (a physical fader's level is refused, a recorder command needs
  the right state, two consoles need a name for what cannot be taken back).
- **Events.** `events.subscribe` from a paired phone may name the topics `connection`, `channel`, `pad`, `bank`,
  `recorder`, `meters` and `streaming`; `obs`, `lan` and `mixes` are refused with `not_allowed`.
- **Going on air.** The "On air" key of the page asks for a second tap within 4 seconds before it starts the stream (it
  says "Tap again to go on air"); stopping takes one tap.
- **Names.** A caller that is not on the local socket (the phone, the WebSocket from another computer) sees each radio
  destination by the name given in Settings or "Destination N", never by the address of its server, in answers and in
  `streaming` events; it can name a destination by its number, that name or `dN`, not by its address.
- **Origin.** The page and its WebSocket accept only their own origin, and the page is only served to a request
  that names this computer by an IP address, `localhost`, a name without dots or ending in `.local`, so that a
  web page of the internet cannot reach it through a rebinding of its name.
- **Routes.** `GET /remote` (the page), `GET /remote/ws` (WebSocket), `POST /remote/pair` (JSON `{"code":"..."}`,
  answers `{"token":"..."}`); `/` redirects to `/remote`; everything else is 404. Nothing listens when the
  switch is off.
- The traffic is plain HTTP: anyone on the network can read it. Use a network you trust, and forget the
  devices when you are done.

Tried on 19 December 2026 on the whole application (0.7.0 build, Linux, demo console), from the same computer:

- phone: no token, a wrong one and the token of the API are refused (401); a web site is refused even with the right token, and
  so is a request made under the name of a web site (403); five wrong codes end the code, the next tries get 410, no device is
  added, and a phone paired before still gets in; a paired phone mutes a channel and the console follows, moves a virtual
  fader, and is refused a physical one, `raw.*`, `param.set`, `show.save`, `recording.delete`, `lan.*`, `obs.scene` and `mix.strip`;
- WebSocket: no token and the token of the phone are refused (401), a web site too (403); with the token, writing raw properties,
  deleting a recording, opening the intercom and moving a physical fader are refused; no token is in the answers of `state.get`,
  `lan.state`, `streaming.state`, `mixes.list` and `obs.state`, nor in what the application prints.

The pairing of a phone with the right code was not part of it.

## Sharing the sound on the local network

The mix of the console can be served on the local network as an HTTP stream, an RTP stream or a VBAN stream. It is a
setting, and also `lan.state`, `lan.share` and `lan.output` below: see [local-network.md](local-network.md). The phone remote page shows a "Listen to the mix"
button when the stream is on and open to the whole network.

## OSC

Off by default (`osc_enabled`), UDP on `bridge_listen` and `osc_port` (default 9172). Addresses:

| Address | Arguments | Effect |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 or 0 (`i`, `T`, `F`) | mute, unmute |
| `/openstentor/channel/<n>/listen` | 1 or 0 | listen on or off |
| `/openstentor/channel/<n>/level` | float 0 to 1 | virtual fader level |
| `/openstentor/pad/<bank>/<pad>` | none, or non-zero | press a pad (a 0 release is ignored) |
| `/openstentor/bank` | integer 1 to 8 | select the bank |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | none | step |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | none | recorder |
| `/openstentor/show/save` | none | save the show |
| `/openstentor/sync` | none | send every value back to the sender |
| `/openstentor/console/<name>/…` | as above | the same addresses for one console, such as `/openstentor/console/studio/channel/1/mute` |

`<name>` is the name of the console in lower case with `-` between its words, its number, or the
beginning of its key. The addresses without it are for the console shown, except the recorder, which
needs it when several consoles are connected.

Feedback goes to `osc_feedback` (`host:port`) or, when empty, to every sender of the last minute
(at most 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) and `/elapsed` (`i`, ms), `/openstentor/connection` (`s`).
A refused command is answered with `/openstentor/error` and a text. Bundles are accepted.

## MIDI

The console is a class-compliant USB MIDI device ("RODECaster Pro II MIDI 1"). OpenStentor uses
the ALSA raw MIDI device file `/dev/snd/midiC<card>D0` directly, found through
`/proc/asound/cards`: no library, no ALSA headers at build time, no `unsafe`, nothing to install,
and it finds the console again after it is unplugged. (A binding to the `midir` crate was
considered: it needs the ALSA development headers and `pkg-config` to build.) The device file must
be readable by you, which is the case for a desktop session; the port can be used by one program
at a time, so `openstentor midi monitor` and the bindings exclude each other.

`openstentor midi monitor` prints what the console sends: set a pad's MIDI trigger in the console
(or the Pads page) to send a note, press it, and read the channel and number. Then add bindings
to `~/.config/openstentor/preferences.json`:

```json
{
  "midi_enabled": true,
  "midi_bindings": [
    { "name": "Mute the mic",
      "trigger": { "kind": "note_on", "number": 36, "channel": 10 },
      "action": { "type": "api",
                  "command": { "method": "channel.mute", "params": { "channel": 1, "muted": true } } } },
    { "name": "Notify",
      "trigger": { "kind": "control_change", "number": 7, "value": 127 },
      "action": { "type": "shell", "program": "notify-send", "args": ["Fader at the top"] } }
  ]
}
```

A trigger is `note_on`, `note_off`, `control_change` or `program_change` with the `number`, and
optionally the `channel` (1 to 16) and the `value` (velocity or controller value). `api` runs any
command of this document. `shell` starts `program` with `args` **without a shell** (so no
quoting, no `&&`, no pipes: write a script and call it), with the message in
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` and `_VALUE`; at most 8 programs run at once.
With several consoles, a binding acts on the console its message came from; `console`, a name or a
key next to `trigger`, sends it to another one, and `source`, the whole key of a console, makes it answer
that console only. `shell` programs get the name in
`OPENSTENTOR_CONSOLE`. `midi.note` sends notes to the console, which only does
something if the console is set to react to MIDI input. A binding that presses a pad or sends a note does
not run again within 0.4 seconds, so that what the console answers does not start it without end.

### Doing something on this computer

Three more actions act on the computer and not on the console. They are written by the Pads page (below)
and can be written by hand:

```json
{ "name": "Applause",
  "trigger": { "kind": "note_on", "number": 40, "channel": 1 },
  "action": { "type": "sound", "file": "/home/me/Sounds/applause.wav",
              "output": "RODECaster Pro II Game", "volume": 80, "mode": "one_shot" } },
{ "trigger": { "kind": "control_change", "number": 12, "channel": 1, "value": 127 },
  "action": { "type": "keys", "keys": "Ctrl+Shift+M" } },
{ "trigger": { "kind": "control_change", "number": 13, "channel": 1, "value": 127 },
  "action": { "type": "stop_sounds" } }
```

- `sound` plays a file with the program that plays the previews of the library (`pw-play` on Linux,
  `afplay` on macOS, OpenStentor itself on Windows). `output` is the name of a node of the sound system,
  as `pw-dump` gives it, and is the usual output when absent: Linux only. `volume` is 0 to 100 (100 when
  absent), Linux and macOS only. `mode` is `toggle` (the default: a press starts it, the next press stops it),
  `one_shot` (each press plays it from the start, to its end) or `hold` (it plays while the pad is held: the
  pad has to send its release too, which a note does with a note off and a controller with any value but the
  one of the press, or with 0 when the trigger has no `value`; it also stops when the console goes away).
  Several sounds play together, sixteen at most. A file the player cannot read (MP3, for instance) is
  converted once with `ffmpeg` and the copy is kept in the cache folder.
- `keys` presses a shortcut: modifiers `Ctrl`, `Alt`, `Shift` and `Super`, then one key, such as `F5`,
  `Space`, `Page Down` or a letter. The desktop has to allow it, see below.
- `stop_sounds` stops every sound the bindings started. The same action is in the list of the editor of
  Settings, MIDI bindings, as "Stop all sounds of this computer".

The sound comes out of the computer, not of the console. To bring it into the stream, give `output` the
node of a channel of the console (the Computer page lists them): it then reaches the mix through the fader that
carries that channel.

Pressing keys on Linux goes through the RemoteDesktop portal (`org.freedesktop.portal.RemoteDesktop`), which
GNOME and KDE offer: OpenStentor asks for the keyboard only, with `persist_mode` 2 (until revoked), and keeps the
restore token in `keyboard-token` in the state folder, so that the desktop asks once. It then sends the key
symbols with `NotifyKeyboardKeysym`, modifiers first and released last. Nothing is pressed before the
person chose "Allow pressing keys" in the pad editor. If the permission was withdrawn, the desktop may ask once at
a press; when it is refused, or nobody answers within 20 seconds, the token is forgotten and the pad offers "Allow
pressing keys" again. A shortcut that cannot be pressed within a second is dropped, so that it does not go to
another window. The token is readable by you only.

On Windows, macOS and X11 desktops without that portal, the keys are pressed with the `enigo` crate, in the same
order. Windows asks nothing. macOS asks for the Accessibility permission: "Allow pressing keys" shows the question of
the system, and the permission is given in System Settings, Privacy & Security, Accessibility (OpenStentor has to be
switched on there; the page and the error say so). Without it nothing is pressed. On a Wayland desktop without the
portal `keys` does nothing and the Pads page says so; an X11 session under Wayland (XWayland) is not enough, because
it only reaches the windows of X11 programs.

None of this works while OpenStentor is not running: the bindings are run by the application, which has to
be running, in the background when the window is closed (Settings, Background, "Keep running in the
background").

### From a pad

In the editor of a MIDI trigger pad, "On this computer" chooses what the pad does here: nothing, play a sound,
press a keyboard shortcut, run a command, or an action of OpenStentor. The choice is a binding of this very
list: the editor finds the binding whose trigger answers the message of the pad (the channel and the note or
controller number of the pad; for a pad that has no message of its own, controller 0 to 63 on channel 1, numbered
like the pad) and creates, changes or removes it. It shows in Settings, MIDI bindings, where it can be renamed or
deleted, and a sound or a shortcut is kept as it is there. The binding has the key of the console in `source`. In
the arguments of a command, one that has spaces stands between double quotes.

Choosing something never turns "Run the bindings" on: while it is off, the pad says that it does nothing and how
many other bindings would run, with a key to turn it on. A choice that is not complete leaves what the pad did,
and the page says what that is. "Nothing" removes the binding, with an undo on the page. Any other binding that a
press or a release of the pad runs is listed too: one for this pad alone can be removed there; one for any
channel, any value of a controller or, with several consoles, any console is only changed in Settings.

When two pads send the same message, or a pad the one of the record key (controller 17 on channel 1, 1 then 0),
the editor says so and offers the lowest number that nothing else sends.
Using it writes `padTriggerCustom` and `padTriggerControl` of that pad through the same write as the "Own
message" and "Controller" rows. The binding of a pad follows its message when it changes in the editor, unless
another pad sends the old or the new one, or the new one has a binding already: then it stays on the old message,
and the page says so with a key to remove it.

### OBS scenes from a pad

A pad can switch the scene of OBS Studio, or start and stop its recording or its stream. OpenStentor talks to the
WebSocket server built into OBS (obs-websocket 5, OBS 28 and later). In OBS, turn it on in Tools, WebSocket Server
Settings; the port is 4455 by default, and a password is optional on this computer.

In the editor of a pad, "On this computer", "Control OBS" offers "Switch the OBS scene", "Start or stop recording
in OBS" and "Start or stop streaming in OBS". The scene is typed by its name, as OBS shows it, or chosen from the
list that "Load the scenes" asks OBS for (`GetSceneList`). When OBS does not answer, the editor says so and
where to turn the server on. The binding is an ordinary one of this list, and can be written by hand:

```json
{ "trigger": { "kind": "note_on", "number": 44, "channel": 1 },
  "action": { "type": "obs_scene", "scene": "Interview" } },
{ "trigger": { "kind": "note_on", "number": 45, "channel": 1 }, "action": { "type": "obs_recording" } },
{ "trigger": { "kind": "note_on", "number": 46, "channel": 1 }, "action": { "type": "obs_streaming" } }
```

- `obs_scene` sends `SetCurrentProgramScene` with `sceneName`; `obs_recording` and `obs_streaming` send
  `ToggleRecord` and `ToggleStream`: the same pad starts, then stops.
- The address is `obs_address` in the preferences, `host:port` (this computer, port 4455, when empty), and the
  password is kept in OBS, Scenes and pads, in the file `obs-password` of the configuration folder, readable
  by you only, like the access token. It is never written to a log or to an error message, and it is not in
  `preferences.json`.
- OpenStentor connects when a pad runs, with a timeout of two seconds, identifies itself (the password goes through
  the challenge of the protocol, base64 of the SHA-256 of the base64 of the SHA-256 of the password and the salt,
  followed by the challenge; it is never sent as it is) and keeps the connection for five minutes of silence. It
  never waits on the interface: a press that finds OBS closed does nothing else than tell it.
- A problem is told once in the window: OBS closed or its server off, a missing or a wrong password, a scene that does
  not exist. The same problem is not told again until a request worked or the settings changed. At most four presses
  wait for OBS at a time.
- It only works while OpenStentor runs, like the other actions of a pad.

### Running a show with OBS

The Scenes and pads tab of the OBS page turns the console into a small video switcher. Turn on "Control OBS" (off by default): OpenStentor
then keeps a second connection to OBS open, on its own thread, which asks for the events of OBS (the categories
General, Scenes, Inputs, Outputs and Ui of obs-websocket 5) and keeps a small state: the scenes, the scene on air and the
one in preview, the studio mode, the recording, the stream, and the audio inputs with their mute and volume. The page
says in words where the connection stands. When OBS closes the connection is opened again by itself, after 1, 2, 4, 8 and
then every 15 seconds; the interface never waits for it.

Under it, each function has its own switch, off until you turn it on, and shows its settings only while it is on: "Video
pads drive OBS", "Scenes on ordinary pads", "Volumes of OBS on the virtual faders" and "Dock in OBS". Nothing is assigned by
itself. A file of preferences from 0.8.0 or before keeps what worked: the functions that had an effect are on.

**Video pads drive OBS.** The console has video pads (type Video, `padRCVSyncPadType`), made for a RØDECaster Video.
Without one, "Video pads drive OBS" (OBS, Scenes and pads, off by default) gives them a meaning in OBS. In the pad editor a
video pad is chosen by category, as on the console: Contribution (Camera 1 to 6), Scene A to G, Media A to G, Overlay A
to G and Control (Fade to black, Auto, Cut); with the option on, the editor shows beside each choice what it does in OBS.

| Key | In OBS |
|---|---|
| Camera 1 to 6, Scene A to G | the scene chosen (on air, or in preview in studio mode); with "Take the scenes of OBS in their order", a key without a choice takes the scene of the same number |
| Media A to G | restarts the media source chosen (`TriggerMediaInputAction`); a second press stops it while it plays (`GetMediaInputStatus`) |
| Overlay A to G | shows or hides the source chosen in the scene on air (`GetSceneItemId`, `SetSceneItemEnabled`) |
| Fade to black | the scene chosen as black goes on air with a Fade; a second press goes back to the scene before |
| Auto | takes the preview with the transition chosen (studio mode only) |
| Cut | takes the preview with a cut (studio mode only) |

"Make bank 8 the video bank" turns the empty pads of bank 8 into video pads and gives the video pads of the bank a
usual layout (it is not the factory one, which is unknown); a pad of another kind is left alone. "Show the OBS names on
the console" renames the video pads after their scene or source, except the ones you named yourself. Both go through the
editor of a pad and can be undone there. "Light the video pads as the scene on air" colours the video pads like the tally
of the switcher; it is untested, because video pads have no palette colour of their own. The page lists the keys that the
video pads of the console have, with their place; advanced mode lists them all.

**A bank of ordinary pads as a scene switcher.** This is for pads that are not video pads: someone who uses the video pads
leaves it off. Turn on "Scenes on ordinary pads", choose a bank of the console and a scene for each pad you want; "Fill in
the order of OBS" takes the first scenes of OBS. A pad is a MIDI trigger pad: only such a pad sends a message that
OpenStentor can answer. The page says which of the pads that have a scene are empty, are video pads or do something else. "Make the empty pads trigger pads" creates a trigger pad in each empty place that has a scene, with the same
write as choosing the type of an empty pad on the Pads page; it never changes a pad that has a sound or an effect.
Each choice gives the pad its binding at once, through the same code as the editor of a pad, and turns on the MIDI
bindings of Settings. A pad that already does something else is left as it is, and named. Choosing another bank, or turning
the function off, takes the bindings away from the pads left behind. The bindings are ordinary ones of the list, and can be
written by hand:

```json
{ "trigger": { "kind": "control_change", "number": 8, "channel": 1, "value": 127 },
  "action": { "type": "obs_switch", "scene": "Interview" } },
{ "trigger": { "kind": "control_change", "number": 15, "channel": 1, "value": 127 },
  "action": { "type": "obs_take" } }
```

- `obs_switch` asks `GetStudioModeEnabled`. In the normal mode the scene goes on air (`SetCurrentProgramScene`); in the
  studio mode it goes in preview (`SetCurrentPreviewScene`).
- `obs_take` sends `TriggerStudioModeTransition`: the preview goes on air. Outside the studio mode OBS refuses it and
  OpenStentor says so in words.
- The transition is the one chosen in OBS, unless you choose a cut or a fade with its duration in milliseconds. A key
  that cuts or fades to black changes it for that press, and the one chosen in OBS comes back at the next change of scene.
  With a cut or a fade of your own, before a scene goes on air, OpenStentor finds
  the transition by its kind (`cut_transition` or `fade_transition`, since the names follow the language of OBS) in
  `GetSceneTransitionList`, chooses it (`SetCurrentSceneTransition`) when it is not the current one and, for a fade,
  sets its duration (`SetCurrentSceneTransitionDuration`).
- The "Test" key of a pad of the page does the same as the pad: it puts that scene on air, or in preview in the studio mode.

**Tally.** The page draws the pads of the bank with a lamp: red for the scene on air, green for the scene in preview, dark for
the others. "Light the pads as the scene on air" also writes the colour of those pads on the console, trigger pads only:
the pad on air takes palette colour 0 (red) and the pad in preview colour 5 (green); the console has no dim level, so the
others keep their own colour. It writes `padColourIndex` alone, the property of the colour picker of the Pads page, and
only when the colour of a pad has to change. It is off by default, and the colours the pads had are put back when you
turn it off, when OBS goes away and when the application quits. The colours replaced are also kept in `obs-tally.json`
of the state folder, so that a run that was killed gives them back at the next start.

**More actions.** They are bindings like the others, and the editor of a pad offers them under "Control OBS":

| Binding `type` | Fields | Request of OBS |
|----------------|--------|----------------|
| `obs_source` | `scene`, `source`, `show`: `on`, `off` or `flip` (the default) | `GetSceneItemId`, then `SetSceneItemEnabled` (with `GetSceneItemEnabled` to flip) |
| `obs_mute` | `input`, `mute`: `on`, `off` or `flip` (the default) | `SetInputMute`, `ToggleInputMute` |
| `obs_replay` | none | `SaveReplayBuffer` |
| `obs_screenshot` | none | `GetCurrentProgramScene`, then `SaveSourceScreenshot` of that scene as a PNG named `OBS <date and time>.png` in the Pictures folder (`XDG_PICTURES_DIR`, `~/Pictures`, then the home folder); OBS writes the file, so it has to run on this computer |
| `obs_virtual_cam` | none | `ToggleVirtualCam` |

**A fader that follows an input.** With "Volumes of OBS on the virtual faders" on, each virtual fader of the console can be
linked to an input of OBS.
When the fader moves, its level is turned into decibels with the measured curve of the console (`level::position_to_db`),
kept between -100 dB and +26 dB, the range of OBS, and sent with `SetInputVolume` and `inputVolumeDb`, at most about
twenty times a second and only when it changes by 0.1 dB or more. Nothing is sent in the first moments after the console
connects, so that reading the faders never moves OBS. A physical fader is never moved, and nothing is written to the
console for this.

It only works while OpenStentor runs and "Control OBS" is on.

## The soundboard of this computer

The Pads page has two sides, "On the console" and "On this computer". The second is a board of tiles that play
sounds of the library on this computer: as many tiles as you want, in pages that you name. A tile has a name, a
colour, a sound, a volume and a way of acting: toggle (press to play, press again to stop), one shot (each press
plays it from the start) or hold (plays while it is pressed). A tile that plays shows how far it is and stops when it
is pressed again; Escape, the key "Stop all sounds" and the global shortcut of the same name stop everything. Files
are added by dropping them on the board, from the library, or from a sound pad ("Add to the soundboard" in its
menu, when the sound is in the library under the same name). Tiles are moved by dragging, or with Ctrl and the
arrow keys. A sound whose file is gone is marked "Missing" and can be given another.

The output is chosen once for the board: the usual output of the system, or a channel of the console, which brings
the sound to the stream through the fader of that channel. Nothing is written to the console. The board is kept in
`soundboard.json` of the data folder, written to a temporary file then renamed. It carries a `version`; only a
missing file is an empty board, a file that cannot be read is left alone, and a file with a higher version than
this program writes is shown as far as it can be read and never written over, so that nothing a newer version
kept is lost.

A tile can be played by:

- a click or a touch on the page;
- a pad of the console: in the editor of the tile, "Played by a pad of the console" lists the MIDI trigger pads,
  and the choice is the binding of Settings, MIDI bindings, that answers the message of the pad (see From a pad),
  which the tile keeps up to date when its sound, volume, mode or the output changes. The tile only touches that
  binding while it is exactly the sound the tile put there: if the pad does something else by then, or the
  binding was removed in Settings, the tile lets go of the pad and says what the pad does now. Choosing a pad that
  is "already set" replaces its action, names the action that goes and offers "Undo". The tile remembers the
  console of its pad, so a second console never gets the same number written; a pad belongs to one tile;
  a Hold tile on a pad that sends no release says that the sound would play to its end;
- a global keyboard shortcut, in advanced mode: the tile is then listed in Settings, Keyboard shortcuts, as "Play
  NAME on the soundboard", with the command that does the same. Choose the keys again so that the desktop asks for
  it;
- the command line and the local API: `openstentor sound play NAME`, `sound.play` with `name`. An unknown name is
  `unknown_sound`, a name that two tiles share is `invalid_params`, a sound that is gone is `failed`, and when the
  application is not running `sound play` is `not_running` like the other commands that need it. A tile that plays
  while held plays to its end when it is asked this way. Over the network (WebSocket, OSC) the errors never carry
  the path of a file: a sound that is gone is told by the name of its tile only.

A sound that was stopped (Escape, a release, `sound.stop`, removing the tile) while its file was still being
converted does not start when the conversion ends. At most 16 sounds play together. A sound never starts by itself when the application opens, nor after an
import: only a press, a pad, a shortcut or a command starts one. In demonstration mode nothing is heard.

## Desktop: notifications, keyboard shortcuts and the tray

These three live in the application, not in a program of its own, and they act only through the commands
above, with the same guards: nothing is written to the console that the command line could not write.

### Notifications

Settings, Notifications has one switch for each. All are on except the last.

| Notification | When | Button |
|---|---|---|
| Console lost during a recording | a console that was recording stops answering | |
| Recording space nearly full | less than 15 minutes of recording are left, once per recording | |
| Recording ended | a recording ends: its length is told | Copy it: opens the Recordings page on the newest recording, the copy is not started |
| Long copy or export finished | it took more than 20 seconds and the window is not in front | |
| Console is back | the console answers again after it went away | |

The rules: while a recording runs, only the first two speak. Nothing is said about what you have just
done in the window (a recording ended or a copy finished while the window is in front stays silent), and a
single event gives a single notification. A console that is only read again after a hiccup is not "away".

Linux and the BSDs use the service of the desktop, `org.freedesktop.Notifications`, which GNOME, KDE and the other
desktops answer and which a Flatpak may call (its manifest allows it). Windows shows a toast made by PowerShell,
under the name OpenStentor, and macOS uses `osascript`; both show no button for now. When the system refuses, the
message stays in the window.

### Global keyboard shortcuts

Settings, Keyboard shortcuts lists what each shortcut does:

| Action | Command line |
|---|---|
| Start or stop recording | `openstentor record toggle` |
| Add a marker | `openstentor record marker` |
| Mute everything (emergency); a second press unmutes the channels it muted | `openstentor mute-all toggle` |
| Mute or unmute channel 1 to 9 | `openstentor channel N mute toggle` |
| Press pad 1 to 8 of the bank shown | `openstentor pad shown N` |
| Listen to channel 1 to 6 | `openstentor channel N listen toggle` |

Mute everything remembers, for each console, the channels it mutes. While some of them are still muted, the next
press unmutes those and nothing else: a channel you muted yourself stays muted, and one you opened since is not
muted again. When you muted every channel yourself, a press does nothing. The command has no such memory: once every
channel is muted, `mute-all toggle` unmutes them all.

No key is set at first, and OpenStentor never picks one. Where the desktop offers the GlobalShortcuts portal
(GNOME 48 and later, KDE, on Wayland and often on X11), the button "Choose the keys" registers the shortcuts and the
desktop shows its own dialog, where you choose each key. The desktop keeps them and they are registered again at each
start once chosen. Pressing a key is one action even if the window has the focus and hears it too: the same
action heard twice within 0.4 s runs once, and a key held down acts once. When the portal starts again the shortcuts
are registered again; when the desktop ends them, the window and the settings say so.

On Windows, macOS and X11 desktops without the portal, OpenStentor registers the keys itself (the `global-hotkey`
crate). The page then lists every action with a field: press "Record the keys", then the shortcut. It must hold Ctrl,
Alt or Super, unless it is a function key, Pause, Scroll Lock or Print Screen, so that a plain letter is never taken
from every program. Two actions cannot share the same keys, and keys another program already holds are refused with
a sentence. The keys are kept in the settings (`shortcut_keys`) and registered at each start. Letters, digits, the
signs `- = [ ] \ ; ' , . / \``, the named keys and F1 to F24 can be used; F21 to F24 are refused by macOS, which has no
key for them. A Wayland session without the portal has no way to register a global key: the page says so and gives
the exact command of each action with a Copy key, to bind in the keyboard settings of your system. With a
Flatpak the command is `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### The icon of the notification area

While the application stays in the background (Settings, Background), its icon is a red disc while a recording
runs, an orange one when every channel is muted and a grey one when a console is away; its tooltip says it in the
words of your language. Its menu holds the state, Start or Stop recording, Mute everything or Put the channels back,
Add a marker, Show OpenStentor and Quit.

GNOME draws no such icon without its extension "AppIndicator and KStatusNotifierItem Support". When none is
found, Settings says so, and closing the window quits the application instead of hiding it in a tray that never
appears.

For pictures, `OPENSTENTOR_DESKTOP_STATE` takes words in demo mode: `shortcuts-bound` (sample keys),
`shortcuts-none` (no portal), `shortcuts-failed`, `notifications-none`; the Settings states `tray-gnome` and
`tray-ok` come with `--state`. A demonstration never sends a notification to the desktop and never registers a
shortcut with it.

## Preferences

| Key | Default | Meaning |
|---|---|---|
| `api_socket` | `true` | the local socket (and single instance) |
| `bridge_listen` | `"127.0.0.1"` | address of the WebSocket and OSC bridges |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | WebSocket bridge |
| `websocket_origins` | `[]` | web page origins allowed besides localhost |
| `remote_enabled`, `remote_port` | `false`, `9173` | the remote page for phones, on every address of this computer |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | OSC bridge |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | MIDI bindings |
| `obs_address` | `""` | `host:port` of the WebSocket server of OBS, for the pads that control it |
| `obs_control` | `false` | keeps a connection to OBS open to follow what it does (scene on air, tally, faders) |
| `obs_setup` | see "Running a show with OBS" | `pads` (scenes on ordinary pads), `bank`, `scenes` (one per pad of the bank), `take`, `tally`, `transition` (`own`, `fade`, `duration_ms`; `own` is `false` to leave the one of OBS), `faders_on`, `faders` (`channel`, `input`), `video` (`enabled`, `in_order`, `cameras`, `scenes`, `media`, `overlays`, `black`, `tally`) |
| `keep_in_background`, `start_hidden` | `false`, `false` | closing the window keeps the application running (icon in the notification area, Linux); open without a window |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` for the first four, `false` | the five notifications |
| `update_daily` | `false` | looks once a day at most, while the application runs, for a newer version: one ordinary request to `openstentor.baptgosse.eu`, a quiet line only when there is something new (the day of the last look and the version told are kept in `update.json` in the state folder) |
| `shortcuts_chosen` | `false` | the global shortcuts were chosen once: the portal is asked for them at each start |
| `physical_level`, `restore`, `board_import`, `unused_files`, `voice_effects`, `clock_display` | `false` | behaviour under test, see below |

The Settings page of the application edits all of these, applies them at once (no restart),
shows the token on request, copies it or replaces it, and has an editor for the MIDI bindings with
a "Learn" button that reads the trigger from a pad press. `physical_level` (default `false`) switches
on the behaviour under test that sets the level of physical channels; it was found to cut the
sound on a real console, so leave it off unless you help to test it. `restore` lets a saved show be
written back, `board_import` lets a board file replace pads and `unused_files` lets sounds be deleted
from the console. The three have only been tried on a simulated console: save your show on the
console itself before you switch one of them on. `OPENSTENTOR_CAPABILITIES` takes the same names with dashes. Moving around in a recording
the console plays and deleting recordings from its card passed on a real console, need no switch any more, and their
old names are ignored.

A bridge that cannot start (port taken, bad address) is reported on the terminal and the
application keeps running.

## Security

- The socket is created in your runtime folder with mode 0600, and the user id of every
  connecting process is checked, so only your own programs can use it. Any program running as
  you can therefore control the console: that is the point of the interface.
- Stale sockets from a crash are replaced; a socket that answers is never replaced.
- The network bridges are **off by default** and bound to localhost. If you set `bridge_listen` to
  another address, the WebSocket still needs its token and OSC has no authentication at all:
  anyone who can reach the UDP port can press your pads. Keep OSC on a trusted network.
- Shell commands only ever come from the bindings in your own preferences file. No method of any
  interface, local or network, can create, change or run one.
- Developer access (`raw.*`) needs the local socket and an explicit `unsafe: true` (`--unsafe`).
  Credentials (Wi-Fi, accounts) are never part of the normal answers; a saved show leaves them out
  unless you ask for `include_credentials`.
- The dock for OBS is off by default and listens on `127.0.0.1` only. Its address carries a secret of its own, apart from the
  API token and from the paired phones: the page and its WebSocket refuse a missing or wrong secret (401), a `Host` other than
  `127.0.0.1:<port>` or `localhost:<port>` and an `Origin` other than its own (403), and it reaches only the methods and topics
  listed under OBS above. Whoever holds the address can press your pads and the keys of the dock from this computer, so do not
  share it; "New address" replaces it and cuts the open docks.
- Requests are size limited and slow clients are dropped; there is no rate limit, so do not give
  the token to a program you do not trust.
