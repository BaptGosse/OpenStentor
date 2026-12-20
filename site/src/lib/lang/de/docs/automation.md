# Automatisierung und Fernsteuerung

Jede Funktion der Konsole lässt sich per Skript steuern, und mehrere Programme können sie gleichzeitig nutzen.
Nur ein Prozess spricht mit der Konsole: die Anwendung. Solange sie läuft, gehen die Kommandozeile und jedes
andere Programm über ihren **lokalen Socket**. Läuft sie nicht, öffnet die Kommandozeile die
Konsole selbst. Dieselben Befehle gibt es, wenn du sie einschaltest, auch über **WebSocket** und
**OSC**, und die **MIDI**-Auslöser der Pads an der Konsole können jeden davon starten.

- Version der Schnittstelle: **1** (`api.version`). Sie ändert sich nur, wenn etwas entfernt wird oder
  seine Bedeutung wechselt. Neue Methoden und neue Felder können jederzeit hinzukommen, deshalb müssen Clients Felder ignorieren,
  die sie nicht kennen.
- Befehle verwenden Namen, die ein Mensch versteht: Ein Kanal ist eine Zahl von 1 bis 9 oder ein Name, ein Pad ist eine Bank und ein
  Pad, ab 1 gezählt. Rohe Pfade in den Zustandsbaum der Konsole sind nie nötig.

## Kommandozeile

```
openstentor                              # öffnet die Anwendung (ein zweiter Start zeigt das erste Fenster)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # Kanal 3, oder V1, V2, "Combo 1", oder der Name, den du ihm gegeben hast
openstentor channel Alice mute                  # ein Kanal, den du auf der Seite Kanäle Alice genannt hast
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # nur physische Kanäle
openstentor channel V2 level 80%                # nur virtuelle Fader (7 bis 9); 0.8 geht auch
openstentor mute-all [on|off|toggle]            # alle Kanäle auf einmal, für den Notfall
openstentor pad press BANK PAD
openstentor pad shown PAD                       # ein Pad der Bank, die die Konsole gerade zeigt
openstentor pad save BANK PAD [--cut] [--output DIR]   # speichert den Sound eines Pads auf diesem Computer
openstentor sound play NAME                     # eine Kachel des Soundboards dieses Computers, ohne Rücksicht auf die Groß- und Kleinschreibung
openstentor sound stop [NAME]                   # eine Kachel oder alle Sounds dieses Computers
openstentor sound list                          # die Kacheln, Seite für Seite
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (auch: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # alle Konsolen, mit den Namen, die --console annimmt
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # nur für Entwickler
openstentor raw watch                                   # jede Änderung einer Eigenschaft (Konsole an sich selbst)
openstentor realign                                     # zeigt, welche Pegel nicht dem Fader entsprechen
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # Handbuchseite auf der Standardausgabe
```

`--console NAME|KEY` wählt eine Konsole, wenn mehrere angeschlossen sind, siehe [Mehrere
Konsolen](#several-consoles). `--json` gibt das Ergebnis jedes Befehls als JSON aus, `--demo` nutzt die simulierte Konsole (`--demo duo` den simulierten RØDECaster Duo, `--demo pro-ii` oder `--demo` allein den Pro II) (und den
Demo-Socket der Anwendung, falls eine Demo-Anwendung läuft). Wiederhole `--demo`, um mehrere
Konsolen gleichzeitig zu simulieren: `--demo pro-ii --demo duo`. Exit-Codes: 0 Erfolg, 1 Fehler, 2 falsche
Verwendung. `--page PAGE`, `--screenshot FILE` und `--theme light|dark|system` gelten weiterhin für die Anwendung
ohne Befehl. `--demo` und `--screenshot` sind ohne `--theme` hell, unabhängig vom Computer.

Die Vervollständigungen und die Handbuchseite installierst du zum Beispiel so:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` heißt jetzt `raw set PATH NAME VALUE --unsafe`, und die alte Ausgabe von `watch` ist
`raw watch`. `watch` gibt die unten beschriebenen Ereignisse in lesbarer Form aus.

## Lokaler Socket

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` für `--demo`, `openstentor-demo-duo.sock` für `--demo duo`, bei mehreren werden die Namen aneinandergehängt; `OPENSTENTOR_SOCKET`
überschreibt den Pfad). JSON-RPC 2.0, eine JSON-Nachricht pro Zeile, UTF-8. Zeilen sind auf 64 KiB begrenzt.
Ein Client, der zu langsam liest (256 Nachrichten im Rückstand) oder eine zu lange Zeile sendet, wird getrennt.
Anfragen ohne `id` sind Benachrichtigungen und bekommen keine Antwort.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Schreibzugriffe werden für die Konsole in eine Warteschlange gestellt und sofort beantwortet. Lies den Zustand aus (oder abonniere die Ereignisse),
um die Wirkung zu sehen, die die Konsole einige Millisekunden später bestätigt. Batch-Anfragen werden
nicht unterstützt.

### Methoden

| Methode | Parameter | Ergebnis |
|---|---|---|
| `api.version` | keine | `{api_version, app, app_version}`; am lokalen Socket auch `program`, die Kopie, die antwortet, und `folder`, wo sie ihre Dateien ablegt |
| `consoles.list` | keine | `[{number, name, model, state, shown}]`, mit `key` am lokalen Socket |
| `state.get` | keine | Verbindung, Konsole, `channels[]`, aktuelle Pad-Bank, Recorder |
| `channels.list` | keine | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` ist der dem Kanal gegebene Name, fehlt, wenn es keinen gibt |
| `channel.mute` | `channel`, `muted`  | `{ok}` |
| `channel.listen` | `channel`, `on` (physische Kanäle) | `{ok}` |
| `channel.level` | `channel`, `level` 0 bis 1 (nur virtuelle Fader) | `{ok}` |
| `pads.list` | keine | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` 1 bis 8, `pad` 1 bis 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (nur lokaler Socket) | `{folder, files[], skipped[]}`; Pfade nur am lokalen Socket |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1)  | `{ok}` |
| `recorder.get` | keine | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | keine | `{ok}` |
| `recordings.list` | keine | Speichermedien, Recorder, Aufnahmen |
| `shows.list` | keine | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (nur lokaler Socket) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | siehe unten |
| `midi.note` | `channel` 1 bis 16, `note`, `velocity` (100), `duration_ms` (100, höchstens 5000) | `{ok}` |
| `app.show` | keine | `{ok}`, holt das Fenster nach vorn |
| `sounds.list` | keine | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`; `file` nur auf dem lokalen Socket |
| `sound.play` | `name` | `{ok}`: drückt die Kachel des Soundboards namens `name`; es wird keine Konsole gebraucht |
| `sound.stop` | `name` (ohne ihn alle Sounds) | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | siehe Ereignisse | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | nur lokaler Socket |

`channel` ist eine Zahl (`3`) oder ein Name: das Label (`"V1"`), der Name, den du dem Kanal auf der Seite
Kanäle gegeben hast (`"Alice"`), oder das, was der Kanal abspielt (`"Combo 1"`); Groß- und Kleinschreibung
spielen keine Rolle. Eine Zahl bedeutet immer die Position, auch wenn ein Kanal diese Zahl als Namen bekommen hat.
Das Label wird zuerst angesehen; passt es auf nichts, zählen der einem Kanal gegebene Name und das, was ein Kanal
abspielt, zusammen: Ein Name, den ein Kanal bekommen hat und den ein anderer abspielt, ergibt also
`ambiguous_channel`, wie jeder Name, der auf mehrere Kanäle passt. Die den Kanälen gegebenen Namen bleiben auf dem
Computer: Sie werden nie in die Konsole geschrieben, und die Konsole, nach der gefragt wird, entscheidet, welche
Namen zählen (`--console`).

Ein **Pegel** lässt sich nur an virtuellen Fadern setzen. Der Pegel eines physischen Kanals folgt seinem Hardware-
Fader. Ihn aus einem Programm zu schreiben, hat an einer echten Konsole den Ton abgeschnitten, deshalb wird es abgelehnt.
`raw.set` lehnt außerdem `mixLevelWithAnchor` ab.

Ein roher Schreibzugriff auf `channelInputSource` wird so geprüft, wie die Seite „Kanäle“ die Wahl einer Quelle prüft.
Ohne `unsafe: true` (`--unsafe`) nennt der Fehler den Grund, wenn die Quelle auf zwei Kanälen zugleich läge oder
gleich beim Eintreffen zu hören wäre (Fader oben, Kanal im Abhörmodus, ein eigener Pegel in einem Mix oder ein Fader,
dessen Stellung die Konsole nicht meldet). Mit der Angabe wird die Änderung unverändert geschrieben: Der Rohzugriff
nimmt nie eine Quelle von einem anderen Kanal weg.

`recorder.start` braucht einen Recorder im Leerlauf, `pause` einen aufnehmenden, `resume` einen pausierten, `stop`
und `marker` einen laufenden. Alles andere ergibt `wrong_state` (kein Umschalter, der das Gegenteil
dessen tut, was du meintest). Die Recorder-Befehle drücken die Aufnahmetaste so, wie es die Konsole tut.
Ihre Wirkung an einer echten Konsole wurde noch nicht geprüft.

### OBS, Sendung, Netzwerk und Mixe

Diese Methoden betreffen die Anwendung, nicht eine Konsole: Sie nehmen kein `console`, antworten mit zwei Konsolen gleich, und die Kommandozeile antwortet `not_running`, wenn die Anwendung nicht läuft. `obs.scene`, `obs.transition` und `obs.studio` fragen OBS über seinen WebSocket-Server mit Adresse und Passwort von OBS, Szenen und Pads; `obs.state` und das Thema `obs` sagen, was die Anwendung von OBS weiß, solange „OBS steuern“ an ist. `streaming.state`, `streaming.start` und `streaming.stop` steuern die Radioziele von Übertragung, Radio wie dessen Tasten. `lan.state`, `lan.share` und `lan.output` sind die Schalter von Übertragung, Lokales Netzwerk, mit denselben Prüfungen. `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` und `mix.offer` lesen und ändern die Mixe von Übertragung, Mixe, die die virtuellen Kanäle der Seite Computer sind; sie schreiben nie in die Konsole, und keine löscht einen Mix. Vollständige Beispiele stehen auf der [englischen Seite](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

### Kompositionen

Eine Komposition ist eine benannte Liste von Schritten, die ein Druck ausführt. `compositions.list` listet sie auf, `composition.run` nimmt `id` oder `name`, `composition.stop` beendet die laufende nach ihrem aktuellen Schritt, und `composition.answer` beantwortet die Frage eines Schritts „Vor dem Weitermachen fragen“. Das Thema `compositions` sendet die Zustände `started`, `step`, `waiting`, `failed`, `done`, `stopped` und `declined`. Kommandozeile: `openstentor composition list`, `composition run Pause`, `composition stop`.

### Mehrere Konsolen

Jede Methode, die eine Konsole betrifft, nimmt neben ihren eigenen Parametern `console` an: den Namen, den die
Anwendung anzeigt (Groß- und Kleinschreibung spielen keine Rolle), die Nummer aus `consoles.list`, die ersten Zeichen (mindestens 4)
des Schlüssels oder ein Wort des Namens, das keine andere Konsole hat (`duo`). `param.set` mit `"console": "studio"` gilt für genau diese, was auch immer das Fenster anzeigt.

Ohne `console` geht ein Befehl an die Konsole, die das Hauptfenster anzeigt. Sind zwei Konsolen angeschlossen,
wird alles, was sich nicht zurücknehmen lässt (schreibende `recorder.*`, `param.set`, `raw.set`, `realign`),
mit `ambiguous_console` und der Liste der Namen abgelehnt. Ein Name, den niemand trägt, ergibt `unknown_console`.

Ereignisse tragen `console`, den Namen der Konsole, von der sie kommen. `events.subscribe` folgt der angezeigten
Konsole: Nach einem Wechsel wird ihr gesamter Zustand gesendet. Mit `"console": "studio"` folgt es genau dieser,
mit `"console": "*"` allen.

### Benannte Parameter

`param.get`/`param.set` geben den nützlichen Werten stabile Namen. `param.list` listet sie auf:

| Name | Typ | Beschreibbar |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | Text | nein |
| `recorder.state`, `recorder.elapsed_ms` | Text, Ganzzahl | nein |
| `pads.bank` | Ganzzahl 1 bis 8 | ja |
| `channel.<n>.label` | Text | nein |
| `channel.<n>.mute`, `channel.<n>.listen` | Boolean | ja |
| `channel.<n>.level` | Zahl 0 bis 1 | ja, virtuelle Fader |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | Text, Boolean | nein |

`<n>` ist eine Zahl oder ein Name ohne Punkt. Booleans akzeptieren `true`/`false`, `on`/`off`, `1`/`0`.

### Ereignisse

`events.subscribe` mit `topics` (leer: alles außer den Pegelanzeigen), `channels` (leer: alle) und
`meters_hz` (1 bis 30, Standard 10) macht aus der Verbindung einen Ereignisstrom. Ereignisse sind
Benachrichtigungen `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Thema | Felder | Wann |
|---|---|---|
| `connection` | `state`, `detail` | die Verbindung zur Konsole ändert sich: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | der ganze Kanal wie in `channels.list` | Mute, Listen, Pegel (Änderungen über 0,4 %) oder Name |
| `pad` | `bank`, `pad`, `name`, `active` | ein Pad startet oder stoppt oder wird umbenannt |
| `bank` | `bank` | die an der Konsole angezeigte Bank wechselt |
| `recorder` | wie `recorder.get` | Zustandswechsel und jede Sekunde während der Aufnahme |
| `meters` | `channels[9]` und `main`, jeweils `{peak_db, rms_db, clip}` | nur auf Anfrage, höchstens `meters_hz` pro Sekunde |

Die Pegelanzeigen stammen aus der Audioaufnahme der Anwendung von der Konsole. `watch` ohne die
Anwendung kann sie nicht zeigen.

### Fehlercodes

Der String `error.data.code` und die JSON-RPC-Nummer ändern sich nie:

`parse_error` -32700, `invalid_request` -32600, `method_not_found` -32601, `invalid_params` -32602,
`internal` -32603, `not_connected` -32000, `unknown_channel` -32001, `ambiguous_channel` -32002,
`unknown_pad` -32003, `unknown_parameter` -32004, `read_only` -32005, `not_allowed` -32006,
`wrong_state` -32007, `timeout` -32008, `too_large` -32009, `unsupported` -32010, `failed` -32011,
`not_running` -32012, `unknown_console` -32013, `ambiguous_console` -32014,
`unknown_sound` -32015.

## Beispiele

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (nur Standardbibliothek)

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
while True:                       # Ereignisse kommen als Benachrichtigungen an
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

Die Anwendung liefert selbst ein Dock für OBS aus. Schalte auf der Seite OBS **Dock in OBS** ein und drücke „Kopieren“. Öffne dann in OBS das Menü Docks, Benutzerdefinierte Browser-Docks, gib dem Dock einen Namen, füge die Adresse ein und klicke auf Anwenden. Das Dock zeigt von oben nach unten eine Statuszeile; die Szenen, die gesendete markiert und im Studiomodus die Vorschau markiert samt Take-Taste (ein Satz ersetzt sie, solange „OBS steuern“ aus ist oder OBS nicht verbunden ist); die Pads der Bank mit Farben und Namen sowie vorherige und nächste Bank; den Recorder der Konsole (Zeit, Start, Stopp, Marker); und eine Stummschalttaste für jeden Kanal. Es ist dunkel wie OBS, hell, wenn das System es verlangt, verbindet sich selbst neu und lässt ein gehaltenes Pad los, wenn OBS den Fokus verliert.

Unter Linux hat OBS diese Docks nur mit X11. Unter Wayland fehlt das Menü: Füge die Adresse in ein Browserfenster ein und lass es neben OBS offen, die Seite ist dieselbe. Mit `QT_QPA_PLATFORM=xcb` gestartet nutzt OBS X11, aber das OBS von Fedora 44 (32.1.1) schließt sich dann beim Start, sobald es ein Browser-Dock hat. Das Dock wurde im OBS 32.2.0 seiner Autoren unter Ubuntu ausprobiert, mit dem simulierten Pult.

Das Dock ist eine eigene Seite und standardmäßig aus (`obs_dock_enabled`). Es hört nur auf `127.0.0.1`, was auch `bridge_listen` sagt, auf Port 9176 (`obs_dock_port`, im erweiterten Modus sichtbar). Seine Adresse ist `http://127.0.0.1:9176/dock?key=<Geheimnis>`. Das Geheimnis gehört nur dem Dock und liegt in `obs-dock-key` im Konfigurationsordner (nur für dich lesbar). Es ist weder der API-Token noch ein gekoppeltes Smartphone und taucht in keinem Protokoll, Bericht oder keiner Antwort auf. Die Seite und ihr WebSocket (`/dock/ws`) antworten ohne es mit 401. „Neue Adresse“ erzeugt ein neues Geheimnis und trennt die offenen Docks sofort, und das Ausschalten des Docks trennt sie auch. Das Dock darf `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` und `obs.studio` aufrufen und die Themen `connection`, `channel`, `pad`, `bank`, `recorder` und `obs` abonnieren; alles andere ist `not_allowed`.

Für ein eigenes Dock lädst du im selben Menü eine eigene Seite, ausgeliefert zum Beispiel von `python3 -m http.server --bind 127.0.0.1` (der Origin der Seite muss `localhost`, `127.0.0.1` sein oder in den Einstellungen stehen). Schalte zuerst den WebSocket ein und kopiere den Token aus `~/.config/openstentor/api-token`:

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

Den Recorder der Konsole mit OBS starten, in einem Python-Skript von OBS (Tools, Scripts):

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

- Am einfachsten: die Aktion **System, Open** mit `openstentor channel 3 mute toggle` oder
  `openstentor pad press 1 4`. Jeder Tastendruck startet einen kurzen Befehl, der mit der laufenden
  Anwendung spricht.
- Mit Rückmeldung (eine Taste, die den Mute-Zustand anzeigt): Bitfocus Companion mit einer allgemeinen OSC- oder
  WebSocket-Verbindung, mit den Adressen und Nachrichten weiter unten.

### Stream Deck und Bedienflächen (Companion)

`integrations/companion/` enthält ein Modul für [Bitfocus Companion](https://bitfocus.io/companion), das ein Stream Deck (und andere Flächen) zur Bedienfläche der Konsole macht. Es spricht mit dem WebSocket der Anwendung (Einstellungen, Fernsteuerung; Port 9171 und Token aus `~/.config/openstentor/api-token`). Aktionen: Stummschaltungen, virtuelle Fader, Pads, Bänke, Recorder, Soundboard, OBS, Sendung, Netzwerkfreigabe und Kanäle eines Mixes. Rückmeldungen, Variablen und Presets gibt es dazu; was die API nicht anbietet, kann keine Taste sein. Einzelheiten: `integrations/companion/README.md`.

## WebSocket

Standardmäßig aus. Schalte ihn in den Einstellungen ein (`websocket_enabled`). Er lauscht auf
`bridge_listen` (Standard `127.0.0.1`) und `websocket_port` (Standard 9171).

- JSON-RPC über Text-Frames, dieselben Methoden und Ereignisse wie am Socket; eine Nachricht pro Frame, höchstens 64 KiB.
- Der **Token ist Pflicht**: `ws://127.0.0.1:9171/?token=...` oder `Authorization: Bearer ...`. Er wird
  einmal angelegt, ist nur für dich lesbar und liegt in `~/.config/openstentor/api-token`. Lösche die Datei und
  starte neu, um ihn zu ändern.
- Eine Anfrage mit einem `Origin`-Header (eine Webseite) wird abgelehnt, es sei denn, der Host ist `localhost`,
  `127.0.0.1` oder `[::1]` oder der Origin steht in `websocket_origins`.
- Nicht aus dem Netzwerk verfügbar: `raw.*`, `show.save` mit `output`, Dateipfade in Antworten.

## Fernbedienung per Smartphone

Eine Seite, die die Anwendung für ein Smartphone oder Tablet im selben Netzwerk ausliefert, ohne etwas zu installieren. Sie ist standardmäßig aus: Schalte „Fernsteuerung per Smartphone oder Tablet“ in Einstellungen, Fernsteuerung ein; die Seite liegt dann unter `http://<Adresse dieses Computers>:9173/remote`. Das Koppeln verlangt den 6-stelligen Code aus den Einstellungen (einmal gültig, 10 Minuten, 5 Versuche) und gibt ein Token mit 256 Bit, das das Smartphone behält; der Computer behält nur den Fingerabdruck, für höchstens 16 Geräte, und „Gekoppelte Geräte vergessen“ löscht sie. Ein gekoppeltes Token darf nur eine feste Liste von Methoden aufrufen (Zustand, Kanäle, Pads, Recorder, Sendung). Der Verkehr ist einfaches HTTP: Nutze ein Netzwerk, dem du vertraust.

## Den Klang im lokalen Netzwerk teilen

Der Mix der Konsole kann im lokalen Netzwerk als HTTP-, RTP- oder VBAN-Stream ausgeliefert werden: Übertragung, Lokales Netzwerk, und die Methoden `lan.state`, `lan.share` und `lan.output` oben. Siehe [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md).

## OSC

Standardmäßig aus (`osc_enabled`), UDP auf `bridge_listen` und `osc_port` (Standard 9172). Adressen:

| Adresse | Argumente | Wirkung |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 oder 0 (`i`, `T`, `F`) | Mute ein, Mute aus |
| `/openstentor/channel/<n>/listen` | 1 oder 0 | Abhören ein oder aus |
| `/openstentor/channel/<n>/level` | Fließkommazahl 0 bis 1 | Pegel eines virtuellen Faders |
| `/openstentor/pad/<bank>/<pad>` | keine oder ungleich null | ein Pad drücken (ein Loslassen mit 0 wird ignoriert) |
| `/openstentor/bank` | Ganzzahl 1 bis 8 | die Bank wählen |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | keine | weiterschalten |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | keine | Recorder |
| `/openstentor/show/save` | keine | die Show speichern |
| `/openstentor/sync` | keine | jeden Wert an den Absender zurückschicken |
| `/openstentor/console/<name>/…` | wie oben | dieselben Adressen für eine bestimmte Konsole, etwa `/openstentor/console/studio/channel/1/mute` |

`<name>` ist der Name der Konsole in Kleinbuchstaben, mit `-` zwischen den Wörtern, ihre Nummer oder der
Anfang ihres Schlüssels. Die Adressen ohne ihn gelten für die angezeigte Konsole, außer beim Recorder, der ihn
braucht, wenn mehrere Konsolen angeschlossen sind.

Die Rückmeldungen gehen an `osc_feedback` (`host:port`) oder, wenn das leer ist, an jeden Absender der letzten Minute
(höchstens 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) und `/elapsed` (`i`, ms), `/openstentor/connection` (`s`).
Auf einen abgelehnten Befehl antwortet `/openstentor/error` mit einem Text. Bundles werden akzeptiert.

## MIDI

Die Konsole ist ein klassenkonformes USB-MIDI-Gerät („RODECaster Pro II MIDI 1“). OpenStentor nutzt
die rohe ALSA-MIDI-Gerätedatei `/dev/snd/midiC<card>D0` direkt, gefunden über
`/proc/asound/cards`: keine Bibliothek, keine ALSA-Header beim Bauen, kein `unsafe`, nichts zu installieren,
und es findet die Konsole wieder, nachdem sie abgezogen wurde. (Eine Anbindung an das Crate `midir` wurde
erwogen: Sie braucht zum Bauen die ALSA-Entwicklungsheader und `pkg-config`.) Die Gerätedatei muss
für dich lesbar sein, was in einer Desktop-Sitzung der Fall ist. Der Port kann nur von einem Programm
gleichzeitig benutzt werden, deshalb schließen sich `openstentor midi monitor` und die Bindungen gegenseitig aus.

`openstentor midi monitor` gibt aus, was die Konsole sendet: Stelle den MIDI-Auslöser eines Pads an der Konsole
(oder auf der Seite Pads) so ein, dass er eine Note sendet, drücke es und lies Kanal und Nummer ab. Dann trage die Bindungen
in `~/.config/openstentor/preferences.json` ein:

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

Ein Auslöser ist `note_on`, `note_off`, `control_change` oder `program_change` mit der `number` und
optional dem `channel` (1 bis 16) und dem `value` (Anschlagstärke oder Reglerwert). `api` führt jeden
Befehl dieses Dokuments aus. `shell` startet `program` mit `args` **ohne Shell** (also kein
Quoting, kein `&&`, keine Pipes: schreibe ein Skript und rufe es auf), mit der Nachricht in
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` und `_VALUE`; höchstens 8 Programme laufen gleichzeitig.
Bei mehreren Konsolen wirkt eine Bindung auf die Konsole, von der ihre Nachricht kam. Mit `console`, einem Namen oder einem
Schlüssel neben `trigger`, schickst du sie an eine andere, und mit `source`, dem ganzen Schlüssel einer Konsole,
antwortet sie nur auf diese. `shell`-Programme bekommen den Namen in
`OPENSTENTOR_CONSOLE`. `midi.note` sendet Noten an die Konsole, was nur
etwas bewirkt, wenn die Konsole auf MIDI-Eingang reagieren soll. Eine Zuordnung, die ein Pad drückt oder eine Note
sendet, läuft innerhalb von 0,4 Sekunden nicht noch einmal, damit die Antwort der Konsole sie nicht endlos auslöst.

### Etwas auf diesem Computer tun

Drei weitere Aktionen wirken auf den Computer und nicht auf die Konsole. Sie werden von der Seite Pads (weiter unten)
geschrieben und lassen sich von Hand schreiben:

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

- `sound` spielt eine Datei mit dem Programm ab, das die Vorhören der Bibliothek spielt (`pw-play` unter Linux,
  `afplay` unter macOS, OpenStentor selbst unter Windows). `output` ist der Name eines Knotens des Audiosystems, wie
  `pw-dump` ihn angibt, und ist ohne Angabe der gewohnte Ausgang: nur Linux. `volume` geht von 0 bis 100 (100 ohne
  Angabe), nur Linux und macOS. `mode` ist `toggle` (der Standard: ein Druck startet den Sound, der nächste stoppt ihn),
  `one_shot` (jeder Druck spielt ihn von vorn bis zum Ende) oder `hold` (er spielt, solange das Pad gehalten wird: Das
  Pad muss auch sein Loslassen senden, was eine Note mit einem Note-off und ein Controller mit jedem anderen Wert als
  dem des Drucks tut, oder mit 0, wenn der Auslöser kein `value` hat; er stoppt auch, wenn die Konsole verschwindet).
  Mehrere Sounds spielen gleichzeitig, höchstens sechzehn. Eine Datei, die der Player nicht lesen kann (zum
  Beispiel MP3), wird einmal mit `ffmpeg` umgewandelt, und die Kopie bleibt im Cache-Ordner.
- `keys` drückt ein Tastenkürzel: die Modifikatoren `Ctrl`, `Alt`, `Shift` und `Super`, dann eine Taste, etwa
  `F5`, `Space`, `Page Down` oder ein Buchstabe. Der Desktop muss es erlauben, siehe unten.
- `stop_sounds` stoppt jeden Sound, den die Zuordnungen gestartet haben. Dieselbe Aktion steht in der Liste des Editors
  von Einstellungen, MIDI-Zuordnungen, als „Alle Sounds dieses Computers stoppen“.

Der Sound kommt aus dem Computer, nicht aus der Konsole. Um ihn in den Stream zu holen, gib `output` den Knoten eines
Kanals der Konsole (die Seite Computer listet sie): Er erreicht dann den Mix über den Fader, der diesen Kanal trägt.

Unter Linux läuft das Drücken von Tasten über das RemoteDesktop-Portal (`org.freedesktop.portal.RemoteDesktop`), das
GNOME und KDE anbieten: OpenStentor bittet nur um die Tastatur, mit `persist_mode` 2 (bis zum Widerruf), und behält
das Wiederherstellungs-Token in `keyboard-token` im Zustandsordner, damit der Desktop nur einmal fragt. Es sendet dann
die Tastensymbole mit `NotifyKeyboardKeysym`, Modifikatoren zuerst und zuletzt losgelassen. Nichts wird gedrückt, bevor
die Person im Pad-Editor „Tastendrücke erlauben“ gewählt hat. Ist die Erlaubnis zurückgezogen, fragt der Desktop
vielleicht einmal bei einem Druck; lehnt er ab oder antwortet 20 Sekunden lang niemand, wird das Token vergessen, und
das Pad bietet wieder „Tastendrücke erlauben“ an. Ein Tastenkürzel, das nicht innerhalb einer Sekunde gedrückt werden
kann, entfällt, damit es nicht in einem anderen Fenster landet. Nur du kannst das Token lesen. Unter Windows und macOS und auf einem Desktop ohne dieses Portal tut `keys` nichts, und die Seite Pads sagt es.

Nichts davon funktioniert, solange OpenStentor nicht läuft: Die Zuordnungen werden von der Anwendung ausgeführt, die
laufen muss, im Hintergrund, wenn das Fenster geschlossen ist (Einstellungen, Im Hintergrund, „Im Hintergrund
weiterlaufen“).

### Von einem Pad aus

Im Editor eines MIDI-Trigger-Pads wählt „Auf diesem Computer“, was das Pad hier tut: nichts, einen Sound spielen,
ein Tastenkürzel drücken, einen Befehl ausführen oder eine Aktion von OpenStentor. Die Wahl ist eine Zuordnung genau
dieser Liste: Der Editor findet die Zuordnung, deren Auslöser auf die Nachricht des Pads antwortet (der Kanal und die
Noten- oder Controller-Nummer des Pads; bei einem Pad ohne eigene Nachricht der Controller 0 bis 63 auf Kanal 1,
nummeriert wie das Pad), und legt sie an, ändert oder entfernt sie. Sie erscheint in Einstellungen,
MIDI-Zuordnungen, wo sie umbenannt oder gelöscht werden kann, und ein Sound oder ein Tastenkürzel bleibt dort
so, wie sie ist. Die Zuordnung trägt den Schlüssel der Konsole in `source`. In den Argumenten eines Befehls steht eines
mit Leerzeichen zwischen geraden Anführungszeichen.

Etwas zu wählen schaltet „Die Zuordnungen ausführen“ nie ein: Solange es aus ist, sagt das Pad, dass es nichts tut und
wie viele andere Zuordnungen laufen würden, mit einer Taste zum Einschalten. Eine unvollständige Wahl lässt, was das
Pad vorher tat, und die Seite sagt, was das ist. „Nichts“ entfernt die Zuordnung, und die Seite kann es rückgängig
machen. Jede andere Zuordnung, die ein Druck oder ein Loslassen des Pads auslöst, steht ebenfalls dort: Eine nur für
dieses Pad lässt sich dort entfernen; eine für jeden Kanal, jeden Wert eines Controllers oder, bei mehreren Konsolen,
jede Konsole wird nur in den Einstellungen geändert.

Senden zwei Pads dieselbe Nachricht, oder ein Pad die der Aufnahmetaste (Controller 17 auf Kanal 1, 1, dann 0), sagt der
Editor es und bietet die niedrigste Nummer an, die nichts anderes sendet.
Sie zu benutzen schreibt `padTriggerCustom` und `padTriggerControl` dieses Pads mit demselben Schreiben wie die Zeilen
„Eigene Nachricht“ und „Controller“. Die Zuordnung eines Pads folgt seiner Nachricht, wenn sie sich im Editor ändert,
außer ein anderes Pad sendet die alte oder die neue, oder die neue hat schon eine Zuordnung: Dann bleibt sie auf der
alten Nachricht, und die Seite sagt es mit einer Taste zum Entfernen.

### OBS-Szenen von einem Pad

Ein Pad kann die Szene von OBS Studio wechseln oder seine Aufnahme oder seinen Stream starten und stoppen. OpenStentor spricht mit dem WebSocket-Server von OBS 28 und neuer (Werkzeuge, WebSocket-Servereinstellungen; Port 4455). Im Editor eines Pads bietet „OBS steuern“ „OBS-Szene wechseln“ sowie Start und Stopp von Aufnahme und Stream; die Zuweisungen heißen `obs_scene`, `obs_recording` und `obs_streaming`. Das Passwort liegt bei OBS, Szenen und Pads, in einer Datei, die nur du lesen kannst, und gelangt nie in ein Protokoll. Ein Problem wird nur einmal gemeldet, und alles funktioniert nur, solange OpenStentor läuft.

### Eine Sendung mit OBS fahren

Der Reiter Szenen und Pads der Seite OBS macht die Konsole zu einem kleinen Videomischer: „OBS steuern“ hält eine Verbindung, die Szenen, Studiomodus, Aufnahme, Stream und Audioeingänge verfolgt. Die Videopads der Konsole können OBS steuern, und eine Bank von Pads kann als Szenenumschalter dienen (Zuweisungen `obs_switch` und `obs_take`, Übergang als Schnitt oder Fade). Das Tally leuchtet rot für die Szene auf Sendung und grün für die Vorschau. Weitere Aktionen: `obs_source`, `obs_mute`, `obs_replay`, `obs_screenshot`, `obs_virtual_cam`; ein virtueller Fader kann die Lautstärke eines Eingangs von -100 bis +26 dB folgen. Jede Anfrage steht auf der [englischen Seite](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

## Das Soundboard dieses Computers

Die Seite Pads hat zwei Seiten, „Auf der Konsole“ und „Auf diesem Computer“. Die zweite ist ein Board aus Kacheln, die
Sounds der Bibliothek auf diesem Computer abspielen: so viele Kacheln, wie du willst, in Seiten, die du benennst. Eine
Kachel hat einen Namen, eine Farbe, einen Sound, eine Lautstärke und eine Art zu wirken: Umschalten (ein Druck spielt,
ein weiterer stoppt), Einmal (jeder Druck spielt von vorn) oder Halten (spielt, solange du drückst). Eine spielende
Kachel zeigt, wie weit sie ist, und stoppt, wenn du sie noch einmal drückst; Esc, die Taste „Alle Sounds stoppen“ und
das globale Tastenkürzel gleichen Namens stoppen alles. Dateien kommen hinzu, indem du sie auf das Board ziehst, aus
der Bibliothek oder von einem Sound-Pad („Zum Soundboard hinzufügen“ in seinem Menü, wenn der Sound unter demselben
Namen in der Bibliothek liegt). Kacheln verschiebst du per Ziehen oder mit Strg und den Pfeiltasten. Ein Sound, dessen
Datei weg ist, wird als „Fehlt“ markiert und kann durch einen anderen ersetzt werden.

Der Ausgang wird einmal für das Board gewählt: der gewohnte Ausgang des Systems oder ein Kanal der Konsole, der den
Sound über den Fader dieses Kanals in den Stream bringt. Auf die Konsole wird nichts geschrieben. Das Board liegt in
`soundboard.json` im Datenordner, geschrieben in eine temporäre Datei und dann umbenannt. Es trägt eine `version`; nur
eine fehlende Datei ist ein leeres Board, eine nicht lesbare Datei bleibt unangetastet, und eine Datei mit höherer
Version, als dieses Programm schreibt, wird so weit gezeigt, wie sie sich lesen lässt, und nie überschrieben, damit
nichts verloren geht, was eine neuere Version gespeichert hat.

Eine Kachel kann gespielt werden durch:

- einen Klick oder eine Berührung auf der Seite;
- ein Pad der Konsole: Im Editor der Kachel listet „Von einem Pad der Konsole abgespielt“ die MIDI-Trigger-Pads, und
  die Wahl ist die Zuordnung unter Einstellungen, MIDI-Zuordnungen, die auf die Nachricht des Pads antwortet (siehe
  Von einem Pad aus). Die Kachel hält sie auf dem neuesten Stand, wenn sich ihr Sound, die Lautstärke, die Art oder
  der Ausgang ändert. Die Kachel rührt diese Zuordnung nur an, solange sie genau der Sound ist, den die Kachel dort
  eingetragen hat: Tut das Pad inzwischen etwas anderes, oder wurde die Zuordnung in den Einstellungen entfernt, lässt
  die Kachel das Pad los und sagt, was das Pad jetzt tut. Wählst du ein Pad, das „schon belegt“ ist, ersetzt das seine
  Aktion, nennt die Aktion, die wegfällt, und bietet „Rückgängig“ an. Die Kachel merkt sich die Konsole ihres Pads,
  damit eine zweite Konsole nie dieselbe Nummer geschrieben bekommt; ein Pad gehört zu einer einzigen Kachel; eine
  Kachel mit „Halten“ auf einem Pad, das kein Loslassen sendet, sagt das: Der Sound würde bis zum Ende spielen;
- ein globales Tastenkürzel, im erweiterten Modus: Die Kachel steht dann unter Einstellungen, Tastenkürzel, als „NAME
  auf dem Soundboard abspielen“, mit dem Befehl, der dasselbe tut. Wähle die Tasten noch einmal, damit der Desktop
  danach fragt;
- die Kommandozeile und die lokale API: `openstentor sound play NAME`, `sound.play` mit `name`. Ein unbekannter Name
  ist `unknown_sound`, ein Name, den zwei Kacheln teilen, ist `invalid_params`, ein fehlender Sound ist `failed`, und
  läuft die Anwendung nicht, ist `sound play` `not_running` wie die anderen Befehle, die sie brauchen. Eine Kachel,
  die nur beim Halten spielt, spielt auf diese Weise angefordert bis zum Ende. Über das Netzwerk (WebSocket, OSC)
  enthalten die Fehler nie den Pfad einer Datei: Ein fehlender Sound wird nur mit dem Namen seiner Kachel genannt.

Ein Sound, der gestoppt wurde (Esc, ein Loslassen, `sound.stop`, das Entfernen der Kachel), während seine Datei noch
umgewandelt wurde, startet nicht, wenn die Umwandlung endet. Höchstens 16 Sounds spielen zugleich. Ein Sound startet
nie von selbst beim Öffnen der Anwendung oder nach einem Import: Nur ein Druck, ein Pad, ein Tastenkürzel oder ein
Befehl startet einen. Im Demonstrationsmodus ist nichts zu hören.

## Desktop: Benachrichtigungen, Tastenkürzel und Infobereich

Diese drei leben in der Anwendung, nicht in einem eigenen Programm, und sie wirken nur über die obigen Befehle, mit
denselben Sicherungen: Es wird nichts auf die Konsole geschrieben, was die Kommandozeile nicht schreiben könnte.

### Benachrichtigungen

Unter Einstellungen, Benachrichtigungen hat jede einen eigenen Schalter. Alle sind eingeschaltet, außer der letzten.

| Benachrichtigung | Wann | Schaltfläche |
|---|---|---|
| Konsole während Aufnahme verloren | eine Konsole, die gerade aufnahm, antwortet nicht mehr | |
| Aufnahmespeicher fast voll | es bleiben weniger als 15 Minuten Aufnahme, einmal pro Aufnahme | |
| Aufnahme beendet | eine Aufnahme endet: ihre Länge wird genannt | Kopieren: öffnet die Seite Aufnahmen bei der neuesten Aufnahme, die Kopie wird nicht gestartet |
| Lange Kopie oder Export fertig | der Vorgang hat länger als 20 Sekunden gedauert und das Fenster ist nicht im Vordergrund | |
| Konsole ist zurück | die Konsole antwortet wieder, nachdem sie weg war | |

Die Regeln: Solange eine Aufnahme läuft, melden sich nur die ersten beiden. Über das, was du gerade im Fenster getan
hast, wird nichts gesagt (eine beendete Aufnahme oder eine fertige Kopie bleibt still, wenn das Fenster im Vordergrund
ist), und ein einzelnes Ereignis ergibt eine einzige Benachrichtigung. Eine Konsole, die nach einem Aussetzer nur neu
gelesen wird, ist nicht „weg“.

Linux und die BSDs nutzen den Dienst des Desktops, `org.freedesktop.Notifications`, den GNOME, KDE und die anderen
Desktops beantworten und den ein Flatpak aufrufen darf (sein Manifest erlaubt es). Windows zeigt einen Toast, den
PowerShell erzeugt, unter dem Namen OpenStentor, und macOS nutzt `osascript`; beide zeigen vorerst keine
Schaltfläche. Wenn das System ablehnt, bleibt die Meldung im Fenster.

### Globale Tastenkürzel

Unter Einstellungen, Tastenkürzel steht, was jedes Kürzel tut:

| Aktion | Kommandozeile |
|---|---|
| Aufnahme starten oder beenden | `openstentor record toggle` |
| Marker setzen | `openstentor record marker` |
| Alles stummschalten (Notfall); ein zweiter Druck hebt die Stummschaltung der Kanäle auf, die er stummgeschaltet hat | `openstentor mute-all toggle` |
| Kanal 1 bis 9 stummschalten oder wieder einschalten | `openstentor channel N mute toggle` |
| Pad 1 bis 8 der angezeigten Bank drücken | `openstentor pad shown N` |
| Kanal 1 bis 6 abhören | `openstentor channel N listen toggle` |

Alles stummschalten merkt sich für jede Konsole die Kanäle, die es stummschaltet. Solange einige davon noch stumm
sind, schaltet der nächste Druck genau diese wieder ein und sonst nichts: Ein Kanal, den du selbst stummgeschaltet
hast, bleibt stumm, und einer, den du seitdem geöffnet hast, wird nicht erneut stummgeschaltet. Hast du alle Kanäle
selbst stummgeschaltet, bewirkt ein Druck nichts. Der Befehl hat kein solches Gedächtnis: Sind alle Kanäle stumm,
schaltet `mute-all toggle` sie alle wieder ein.

Zu Anfang ist keine Taste gesetzt, und OpenStentor wählt nie eine aus. Wo der Desktop das GlobalShortcuts-Portal
anbietet (GNOME 48 und neuer, KDE, unter Wayland und oft auch unter X11), registriert die Schaltfläche „Tasten wählen“
die Kürzel, und der Desktop zeigt seinen eigenen Dialog, in dem du jede Taste wählst. Der Desktop merkt sie sich, und
einmal gewählt, werden sie bei jedem Start neu registriert. Ein Tastendruck ist eine einzige Aktion, auch wenn das
Fenster den Fokus hat und ihn ebenfalls hört: Dieselbe Aktion, die innerhalb von 0,4 s zweimal gehört wird, läuft nur
einmal, und eine gehaltene Taste wirkt nur einmal. Startet das Portal neu, werden die Kürzel neu registriert; beendet
der Desktop sie, sagen es das Fenster und die Einstellungen.

Unter Windows, macOS und auf Desktops ohne das Portal setzt OpenStentor noch kein Kürzel selbst. Die Seite sagt das
und nennt den genauen Befehl jeder Aktion mit einer Schaltfläche Kopieren: Binde ihn in den Tastatureinstellungen
deines Systems. Bei einem Flatpak lautet der Befehl `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### Das Symbol im Benachrichtigungsbereich

Solange die Anwendung im Hintergrund bleibt (Einstellungen, Im Hintergrund), ist ihr Symbol eine rote Scheibe, während
eine Aufnahme läuft, eine orange, wenn alle Kanäle stummgeschaltet sind, und eine graue, wenn eine Konsole weg ist;
der Tooltip sagt es in deiner Sprache. Das Menü enthält den Zustand, Aufnahme starten oder Aufnahme beenden, Alles
stummschalten oder Kanäle wieder einschalten, Marker setzen, OpenStentor anzeigen und Beenden.

GNOME zeichnet ohne seine Erweiterung „AppIndicator and KStatusNotifierItem Support“ kein solches Symbol. Wird keine
gefunden, sagen das die Einstellungen, und das Schließen des Fensters beendet die Anwendung, statt sie in einem
Infobereich zu verstecken, der nie erscheint.

Für Bilder nimmt `OPENSTENTOR_DESKTOP_STATE` im Demomodus Wörter an: `shortcuts-bound` (Beispieltasten),
`shortcuts-none` (kein Portal), `shortcuts-failed`, `notifications-none`; die Zustände `tray-gnome` und `tray-ok` der
Einstellungen kommen mit `--state`. Eine Demonstration sendet nie eine Benachrichtigung an den Desktop und
registriert nie ein Kürzel bei ihm.

## Einstellungen

| Schlüssel | Standard | Bedeutung |
|---|---|---|
| `api_socket` | `true` | der lokale Socket (und einzelne Instanz) |
| `bridge_listen` | `"127.0.0.1"` | Adresse der Brücken für WebSocket und OSC |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | WebSocket-Brücke |
| `websocket_origins` | `[]` | Origins von Webseiten, die neben localhost erlaubt sind |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | OSC-Brücke |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | MIDI-Bindungen |
| `keep_in_background`, `start_hidden` | `false`, `false` | beim Schließen des Fensters läuft die Anwendung weiter (Symbol im Benachrichtigungsbereich, Linux); ohne Fenster öffnen |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` für die ersten vier, `false` | die fünf Benachrichtigungen |
| `shortcuts_chosen` | `false` | die globalen Tastenkürzel wurden einmal gewählt: das Portal wird bei jedem Start danach gefragt |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | Verhalten in der Testphase, siehe unten |

Die Seite Einstellungen der Anwendung bearbeitet all das, wendet es sofort an (ohne Neustart),
zeigt den Token auf Wunsch an, kopiert oder ersetzt ihn und hat einen Editor für die MIDI-Bindungen mit
einer Schaltfläche „Lernen“, die den Auslöser aus einem Pad-Druck abliest. `physical_level` (Standard `false`) schaltet
das Verhalten in der Testphase ein, das den Pegel physischer Kanäle setzt. Es hat an einer echten Konsole
den Ton abgeschnitten, lass es also aus, es sei denn, du hilfst beim Testen. `restore` erlaubt, eine gespeicherte Show
zurückzuschreiben, `board_import` erlaubt, Pads durch eine Board-Datei zu ersetzen, und `unused_files` erlaubt, Sounds
von der Konsole zu löschen. Alle drei wurden nur an einer simulierten Konsole ausprobiert: Sichere deine Show
an der Konsole selbst, bevor du eine davon einschaltest.

Eine Brücke, die nicht starten kann (Port belegt, falsche Adresse), wird im Terminal gemeldet, und die
Anwendung läuft weiter.

## Sicherheit

- Der Socket wird in deinem Laufzeitordner mit dem Modus 0600 angelegt, und die Benutzer-ID jedes
  verbindenden Prozesses wird geprüft, sodass nur deine eigenen Programme ihn nutzen können. Jedes Programm, das als du läuft,
  kann die Konsole also steuern: Das ist der Zweck der Schnittstelle.
- Veraltete Sockets nach einem Absturz werden ersetzt. Ein Socket, der antwortet, wird nie ersetzt.
- Die Netzwerkbrücken sind **standardmäßig aus** und an localhost gebunden. Setzt du `bridge_listen` auf eine
  andere Adresse, braucht der WebSocket weiterhin seinen Token, und OSC hat überhaupt keine Authentifizierung:
  Wer den UDP-Port erreichen kann, kann deine Pads drücken. Betreibe OSC nur in einem vertrauenswürdigen Netzwerk.
- Shell-Befehle kommen immer nur aus den Bindungen in deiner eigenen Einstellungsdatei. Keine Methode irgendeiner
  Schnittstelle, ob lokal oder im Netzwerk, kann einen anlegen, ändern oder ausführen.
- Der Entwicklerzugriff (`raw.*`) braucht den lokalen Socket und ein ausdrückliches `unsafe: true` (`--unsafe`).
  Zugangsdaten (WLAN, Konten) sind nie Teil der normalen Antworten. Eine gespeicherte Show lässt sie weg,
  es sei denn, du verlangst `include_credentials`.
- Anfragen sind in der Größe begrenzt, und langsame Clients werden getrennt. Es gibt keine Ratenbegrenzung, gib den
  Token also nicht an ein Programm weiter, dem du nicht vertraust.
- Das Dock für OBS ist standardmäßig aus und hört nur auf `127.0.0.1`. Seine Adresse trägt ein eigenes Geheimnis, getrennt vom API-Token und von den gekoppelten Smartphones: Die Seite und ihr WebSocket lehnen ein fehlendes oder falsches Geheimnis ab (401), ebenso ein anderes `Host` als `127.0.0.1:<Port>` oder `localhost:<Port>` und ein anderes `Origin` als ihr eigenes (403), und sie erreichen nur die oben unter OBS aufgeführten Methoden und Themen. Wer die Adresse hat, kann von diesem Computer aus deine Pads und die Tasten des Docks drücken. Gib sie nicht weiter. „Neue Adresse“ ersetzt sie und trennt die offenen Docks.
