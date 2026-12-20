# Automatisering og fjernstyring

Hver eneste funktion på konsollen kan styres med et script, og flere programmer kan bruge den på én gang.
Kun én proces taler med konsollen: programmet. Mens det kører, går kommandolinjen og alle
andre programmer gennem dets **lokale socket**; når det ikke kører, åbner kommandolinjen
selv konsollen. De samme kommandoer er tilgængelige, når du slår dem til, over **WebSocket** og
**OSC**, og konsollens **MIDI**-udløsere på padsene kan starte hver af dem.

- Grænsefladens version: **1** (`api.version`). Den ændres kun, når noget fjernes eller
  får en anden betydning; nye metoder og nye felter kan dukke op når som helst, så klienter skal ignorere
  felter, de ikke kender.
- Kommandoerne bruger navne, som mennesker bruger: en kanal er et tal fra 1 til 9 eller et navn, en pad er en bank og en
  pad talt fra 1. Du får aldrig brug for de rå stier ind i konsollens tilstandstræ.

## Kommandolinje

```
openstentor                              # åbner programmet (en ny start viser det første vindue)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # kanal 3, eller V1, V2, "Combo 1", eller det navn, du gav den
openstentor channel Alice mute                  # en kanal, du har kaldt Alice på siden Kanaler
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # kun fysiske kanaler
openstentor channel V2 level 80%                # kun virtuelle fadere (7 til 9); 0.8 virker også
openstentor mute-all [on|off|toggle]            # alle kanaler på én gang, til en nødsituation
openstentor pad press BANK PAD
openstentor pad shown PAD                       # en pad i den bank, som konsollen viser nu
openstentor pad save BANK PAD [--cut] [--output DIR]   # gemmer lyden fra en pad på denne computer
openstentor sound play NAME                     # en flise på soundboardet på denne computer, uanset store og små bogstaver
openstentor sound stop [NAME]                   # én flise, eller alle lyde fra denne computer
openstentor sound list                          # fliserne, side for side
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (også: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # alle konsoller med de navne, som --console tager imod
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # kun for udviklere
openstentor raw watch                                   # hver ændring af en egenskab (konsollen til sig selv)
openstentor realign                                     # viser, hvilke niveauer der ikke er faderens
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # manualside på standardoutput
```

`--console NAME|KEY` vælger en konsol, når flere er tilsluttet, se [Flere
konsoller](#several-consoles). `--json` skriver resultatet af enhver kommando som JSON, `--demo` bruger den simulerede konsol (`--demo duo` den simulerede RØDECaster Duo, `--demo pro-ii` eller `--demo` alene Pro II) (og
programmets demosocket, hvis et demoprogram kører). Gentag `--demo` for at simulere flere
konsoller på én gang: `--demo pro-ii --demo duo`. Afslutningskoder: 0 for succes, 1 for fejl, 2 for forkert
brug. `--page PAGE`, `--screenshot FILE` og `--theme light|dark|system` gælder stadig for programmet
uden en kommando. `--demo` og `--screenshot` er lyse uden `--theme`, uanset computeren.

Installer fuldførelser og manualsiden, for eksempel:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` er nu `raw set PATH NAME VALUE --unsafe`, og det gamle output fra `watch` er
`raw watch`; `watch` skriver nu de begivenheder, der er beskrevet nedenfor.

## Lokal socket

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` for `--demo`, `openstentor-demo-duo.sock` for `--demo duo`, med navnene sat sammen, når der er flere; `OPENSTENTOR_SOCKET`
tilsidesætter stien). JSON-RPC 2.0, én JSON-meddelelse pr. linje, UTF-8. Linjer er begrænset til 64 KiB.
En klient, der læser for langsomt (256 meddelelser bagud), eller som sender en for lang linje, bliver afbrudt.
Forespørgsler uden `id` er notifikationer og får intet svar.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Skrivninger stilles i kø til konsollen og besvares med det samme; læs tilstanden (eller abonner på begivenheder)
for at se virkningen, som konsollen bekræfter nogle få millisekunder senere. Batchforespørgsler
understøttes ikke.

### Metoder

| Metode | Parametre | Resultat |
|---|---|---|
| `api.version` | ingen | `{api_version, app, app_version}`; på den lokale socket også `program`, den kopi der svarer, og `folder`, hvor den har sine filer |
| `consoles.list` | ingen | `[{number, name, model, state, shown}]`, med `key` på den lokale socket |
| `state.get` | ingen | forbindelse, konsol, `channels[]`, den aktuelle padbank, optager |
| `channels.list` | ingen | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` er det navn, kanalen er givet, og mangler, når der ikke er noget |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (fysiske kanaler) | `{ok}` |
| `channel.level` | `channel`, `level` 0 til 1 (kun virtuelle fadere) | `{ok}` |
| `pads.list` | ingen | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` 1 til 8, `pad` 1 til 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (kun lokal socket) | `{folder, files[], skipped[]}`; stier kun på den lokale socket |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | ingen | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | ingen | `{ok}` |
| `recordings.list` | ingen | lagervolumener, optager, optagelser |
| `shows.list` | ingen | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (kun lokal socket) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | se nedenfor |
| `midi.note` | `channel` 1 til 16, `note`, `velocity` (100), `duration_ms` (100, højst 5000) | `{ok}` |
| `app.show` | ingen | `{ok}`, henter vinduet frem |
| `sounds.list` | ingen | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`; `file` kun på den lokale socket |
| `sound.play` | `name` | `{ok}`: trykker på soundboardets flise med navnet `name`; der skal ikke bruges nogen konsol |
| `sound.stop` | `name` (uden det alle lyde) | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | se Begivenheder | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | kun lokal socket |

`channel` er et tal (`3`) eller et navn: mærkaten (`"V1"`), det navn, du gav kanalen på siden Kanaler (`"Alice"`),
eller det, kanalen afspiller (`"Combo 1"`); store og små bogstaver er ligegyldige. Et tal betyder altid positionen,
også når en kanal har fået det tal som navn. Mærkaten ses på først; passer den ikke til noget, tæller det navn, en
kanal er givet, og det, en kanal afspiller, sammen: et navn givet til én kanal og afspillet af en anden giver derfor
`ambiguous_channel`, som ethvert navn, der passer til flere kanaler. De navne, kanalerne er givet, bliver på
computeren: de skrives aldrig til konsollen, og den konsol, der spørges, afgør, hvilke navne der tæller (`--console`).

Et **niveau** kan kun sættes på virtuelle fadere. En fysisk kanals niveau følger dens hardwarefader;
da det viste sig at afbryde lyden på en rigtig konsol at skrive det fra et program, afvises det.
`raw.set` afviser også `mixLevelWithAnchor`.

En rå skrivning af `channelInputSource` kontrolleres på samme måde som siden Kanaler kontrollerer valget af en kilde.
Uden `unsafe: true` (`--unsafe`) nævner fejlen årsagen, når kilden ville stå på to kanaler på én gang eller ville
blive hørt, så snart den kommer (fader oppe, kanal i aflytning, et eget niveau i en mix eller en fader, hvis position
konsollen ikke oplyser). Med flaget går skrivningen igennem uændret: rå adgang fjerner aldrig en kilde fra en anden
kanal.

`recorder.start` kræver en optager i hvile, `pause` en, der optager, `resume` en, der er sat på pause, og `stop`
og `marker` en, der kører; alt andet giver `wrong_state` (der er ingen knap, der skifter og gør det modsatte
af det, du mente). Optagerkommandoerne trykker på optageknappen, sådan som konsollen selv gør;
deres virkning på en rigtig konsol er endnu ikke kontrolleret.

### OBS, udsendelse, netværket og mixene

Disse metoder handler om programmet, ikke om en konsol: De tager ikke `console`, svarer ens med to konsoller, og kommandolinjen svarer `not_running`, når programmet ikke kører. `obs.scene`, `obs.transition` og `obs.studio` spørger OBS gennem dets WebSocket-server med adressen og adgangskoden fra OBS, Scener og pads; `obs.state` og emnet `obs` fortæller, hvad programmet ved om OBS, mens »Styr OBS« er slået til. `streaming.state`, `streaming.start` og `streaming.stop` styrer radiodestinationerne i Udsendelse, Radio ligesom dens taster. `lan.state`, `lan.share` og `lan.output` er kontakterne i Udsendelse, Lokalt netværk med de samme kontroller. `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` og `mix.offer` læser og ændrer mixene i Udsendelse, Mix, som er de virtuelle kanaler på siden Computer; de skriver aldrig til konsollen, og ingen af dem sletter et mix. De fulde eksempler står på den [engelske side](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

### Kompositioner

En komposition er en navngiven liste af trin, som ét tryk kører. `compositions.list` viser dem, `composition.run` tager `id` eller `name`, `composition.stop` afslutter den, der kører, efter dens nuværende trin, og `composition.answer` besvarer spørgsmålet i et trin »Spørg, før du fortsætter«. Emnet `compositions` sender tilstandene `started`, `step`, `waiting`, `failed`, `done`, `stopped` og `declined`. Kommandolinje: `openstentor composition list`, `composition run Pause`, `composition stop`.

### Flere konsoller

Hver metode, der angår en konsol, tager `console` ud over sine egne parametre: det navn, programmet viser
(der skelnes ikke mellem store og små bogstaver), nummeret fra `consoles.list`, nøglens første tegn (mindst 4)
eller et ord i navnet, som ingen anden konsol har (`duo`). `param.set` med `"console": "studio"` gælder netop den, uanset hvad vinduet viser.

Uden `console` går en kommando til den konsol, hovedvinduet viser. Når to konsoller er tilsluttet,
afvises alt, der ikke kan fortrydes (`recorder.*`, der skriver, `param.set`, `raw.set`, `realign`),
med `ambiguous_console` og listen over navne. Et navn, ingen har, giver `unknown_console`.

Begivenheder bærer `console`, navnet på den konsol, de kommer fra. `events.subscribe` følger den konsol,
der vises: efter et skift sendes hele dens tilstand. Med `"console": "studio"` følger den netop den, og
med `"console": "*"` dem alle.

### Navngivne parametre

`param.get`/`param.set` giver faste navne til de nyttige værdier. `param.list` viser dem:

| Navn | Type | Kan skrives |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | tekst | nej |
| `recorder.state`, `recorder.elapsed_ms` | tekst, heltal | nej |
| `pads.bank` | heltal 1 til 8 | ja |
| `channel.<n>.label` | tekst | nej |
| `channel.<n>.mute`, `channel.<n>.listen` | boolesk | ja |
| `channel.<n>.level` | tal 0 til 1 | ja, virtuelle fadere |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | tekst, boolesk | nej |

`<n>` er et tal eller et navn uden punktum. Booleske værdier accepterer `true`/`false`, `on`/`off`, `1`/`0`.

### Begivenheder

`events.subscribe` med `topics` (tom: alt undtagen målere), `channels` (tom: alle) og
`meters_hz` (1 til 30, standard 10) gør forbindelsen til en strøm af begivenheder. Begivenhederne er
notifikationer `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Emne | Felter | Hvornår |
|---|---|---|
| `connection` | `state`, `detail` | forbindelsen til konsollen skifter: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | hele kanalen som i `channels.list` | mute, listen, niveau (ændringer over 0,4 %) eller navn |
| `pad` | `bank`, `pad`, `name`, `active` | en pad starter eller stopper eller får nyt navn |
| `bank` | `bank` | den bank, der vises på konsollen, skifter |
| `recorder` | som `recorder.get` | tilstanden skifter, og hvert sekund under optagelse |
| `meters` | `channels[9]` og `main`, hver `{peak_db, rms_db, clip}` | kun når der bliver bedt om det, højst `meters_hz` pr. sekund |

Målerne kommer fra programmets lydoptagelse af konsollen; `watch` uden
programmet kan ikke vise dem.

### Fejlkoder

Strengen `error.data.code` og JSON-RPC-nummeret ændres aldrig:

`parse_error` -32700, `invalid_request` -32600, `method_not_found` -32601, `invalid_params`
-32602, `internal` -32603, `not_connected` -32000, `unknown_channel` -32001, `ambiguous_channel`
-32002, `unknown_pad` -32003, `unknown_parameter` -32004, `read_only` -32005, `not_allowed`
-32006, `wrong_state` -32007, `timeout` -32008, `too_large` -32009, `unsupported` -32010,
`failed` -32011, `not_running` -32012, `unknown_console` -32013, `ambiguous_console` -32014,
`unknown_sound` -32015.

## Eksempler

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (kun standardbiblioteket)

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
while True:                       # begivenhederne kommer som notifikationer
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

Programmet serverer selv en dok til OBS. Slå **Dok i OBS** til på OBS-siden, og tryk på «Kopiér». Åbn derefter menuen Dokker i OBS, vælg Brugerdefinerede browserdokker, giv doken et navn, indsæt adressen og klik på Anvend. Doken viser oppefra og ned en statuslinje; scenerne, hvor den, der er i luften, er markeret, og i studietilstand er forhåndsvisningen markeret og der er en Take-tast (en sætning erstatter dem, mens «Styr OBS» er slået fra, eller OBS ikke er forbundet); banken pads med deres farver og navne samt forrige og næste bank; konsollens optager (tid, start, stop, markør); og en tast til lydløs for hver kanal. Den er mørk som OBS, lys når systemet beder om det, forbinder sig selv igen og slipper en holdt pad, når OBS mister fokus.

På Linux har OBS kun disse dokker med X11. Under Wayland mangler menuen: indsæt adressen i et browservindue, og hav det ved siden af OBS, siden er den samme. Startet med `QT_QPA_PLATFORM=xcb` bruger OBS X11, men OBS fra Fedora 44 (32.1.1) lukker så ved start, så snart den har en browserdok. Dokken er prøvet i OBS 32.2.0 fra dens egne udviklere på Ubuntu, med den simulerede konsol.

Doken er en side for sig og er slået fra som standard (`obs_dock_enabled`). Den lytter kun på `127.0.0.1`, uanset hvad `bridge_listen` siger, på port 9176 (`obs_dock_port`, synlig i avanceret tilstand). Dens adresse er `http://127.0.0.1:9176/dock?key=<hemmelighed>`. Hemmeligheden er dokens egen og ligger i `obs-dock-key` i konfigurationsmappen (kun læsbar for dig). Den er hverken API-tokenet eller en parret telefon, og den optræder i ingen log, rapport eller svar. Uden den svarer siden og dens WebSocket (`/dock/ws`) 401. «Ny adresse» laver en ny hemmelighed og afbryder de åbne dokker med det samme, og at slå doken fra afbryder dem også. Doken må kalde `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` og `obs.studio` og abonnere på emnerne `connection`, `channel`, `pad`, `bank`, `recorder` og `obs`; alt andet er `not_allowed`.

Vil du lave din egen dok, så indlæs en side af dig selv i samme menu, serveret for eksempel af `python3 -m http.server --bind 127.0.0.1` (sidens oprindelse skal være `localhost`, `127.0.0.1` eller stå i indstillingerne). Slå først WebSocket til, og kopier tokenet fra `~/.config/openstentor/api-token`:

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

Start konsollens optager med OBS i et OBS-Python-script (Tools, Scripts):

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

- Det enkleste: handlingen **System, Open** med `openstentor channel 3 mute toggle` eller
  `openstentor pad press 1 4`. Hvert tryk starter en kort kommando, der taler med det kørende
  program.
- Med tilbagemelding (en tast, der viser mute-tilstanden): Bitfocus Companion med en generisk OSC- eller
  WebSocket-forbindelse, med de adresser og meddelelser, der står nedenfor.

### Stream Deck og kontrolflader (Companion)

`integrations/companion/` indeholder et modul til [Bitfocus Companion](https://bitfocus.io/companion), der gør et Stream Deck (og andre flader) til en kontrolflade for konsollen. Det taler med programmets WebSocket (Indstillinger, Fjernstyring; port 9171 og token fra `~/.config/openstentor/api-token`). Handlinger: mute, virtuelle fadere, pads, banker, optager, lydbræt, OBS, udsendelse, deling på netværket og kanaler i et mix. Der er også tilbagemeldinger, variabler og presets; det, API’en ikke tilbyder, kan ikke være en tast. Detaljer: `integrations/companion/README.md`.

## WebSocket

Slået fra som standard. Slå den til i indstillingerne (`websocket_enabled`); den lytter på
`bridge_listen` (standard `127.0.0.1`) og `websocket_port` (standard 9171).

- JSON-RPC over tekstrammer, med de samme metoder og begivenheder som socketen; én meddelelse pr. ramme, højst 64 KiB.
- **Tokenet er påkrævet**: `ws://127.0.0.1:9171/?token=...` eller `Authorization: Bearer ...`. Det
  oprettes én gang, kan kun læses af dig, i `~/.config/openstentor/api-token`; slet filen og
  genstart for at skifte det.
- En forespørgsel med en `Origin`-header (en webside) afvises, medmindre værten er `localhost`,
  `127.0.0.1` eller `[::1]`, eller oprindelsen står i `websocket_origins`.
- Ikke tilgængeligt fra netværket: `raw.*`, `show.save` med `output` og filstier i svarene.

## Fjernbetjening fra en telefon

En side, som programmet serverer til en telefon eller tablet på samme netværk, uden noget at installere. Den er slået fra som standard: Slå »Fjernbetjening fra en telefon eller tablet« til i Indstillinger, Fjernstyring; siden ligger så på `http://<denne computers adresse>:9173/remote`. Parringen beder om den sekscifrede kode fra Indstillinger (virker én gang, 10 minutter, 5 forsøg) og giver et token på 256 bit, som telefonen gemmer; computeren gemmer kun aftrykket, for højst 16 enheder, og »Glem de parrede enheder« sletter dem. Et parret token kan kun kalde en fast liste af metoder (tilstand, kanaler, pads, optager, udsendelse). Trafikken er almindelig HTTP: Brug et netværk, du stoler på.

## Del lyden på det lokale netværk

Konsollens mix kan serveres på det lokale netværk som HTTP-, RTP- eller VBAN-stream: Udsendelse, Lokalt netværk, og metoderne `lan.state`, `lan.share` og `lan.output` ovenfor. Se [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md).

## OSC

Slået fra som standard (`osc_enabled`), UDP på `bridge_listen` og `osc_port` (standard 9172). Adresser:

| Adresse | Argumenter | Virkning |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 eller 0 (`i`, `T`, `F`) | mute, slå mute fra |
| `/openstentor/channel/<n>/listen` | 1 eller 0 | listen til eller fra |
| `/openstentor/channel/<n>/level` | kommatal 0 til 1 | virtuel faders niveau |
| `/openstentor/pad/<bank>/<pad>` | ingen, eller forskellig fra nul | tryk på en pad (et slip med 0 ignoreres) |
| `/openstentor/bank` | heltal 1 til 8 | vælg banken |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | ingen | ét skridt |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | ingen | optager |
| `/openstentor/show/save` | ingen | gem showet |
| `/openstentor/sync` | ingen | send hver værdi tilbage til afsenderen |
| `/openstentor/console/<name>/…` | som ovenfor | de samme adresser for én konsol, for eksempel `/openstentor/console/studio/channel/1/mute` |

`<name>` er konsollens navn med små bogstaver og `-` mellem ordene, dens nummer eller
begyndelsen af dens nøgle. Adresserne uden den gælder for den konsol, der vises, undtagen optageren, som
kræver den, når flere konsoller er tilsluttet.

Tilbagemeldingen går til `osc_feedback` (`host:port`) eller, når den er tom, til hver afsender det seneste minut
(højst 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) og `/elapsed` (`i`, ms), `/openstentor/connection` (`s`).
En afvist kommando besvares med `/openstentor/error` og en tekst. Bundter accepteres.

## MIDI

Konsollen er en USB MIDI-enhed efter klassestandarden (»RODECaster Pro II MIDI 1«). OpenStentor bruger
ALSA's rå MIDI-enhedsfil `/dev/snd/midiC<card>D0` direkte, fundet gennem
`/proc/asound/cards`: intet bibliotek, ingen ALSA-headere ved bygning, ingen `unsafe`, intet at installere, og
den finder konsollen igen, efter at den har været taget ud. (En kobling til crate'en `midir` blev
overvejet: den kræver ALSA's udviklingsfiler og `pkg-config` for at kunne bygges.) Enhedsfilen skal kunne
læses af dig, og det kan den i en skrivebordssession; porten kan bruges af ét program ad gangen,
så `openstentor midi monitor` og bindingerne udelukker hinanden.

`openstentor midi monitor` skriver, hvad konsollen sender: sæt en pads MIDI-udløser på konsollen
(eller på siden Pads) til at sende en node, tryk på den, og læs kanalen og nummeret. Tilføj så bindinger
til `~/.config/openstentor/preferences.json`:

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

En udløser er `note_on`, `note_off`, `control_change` eller `program_change` med `number` og
eventuelt `channel` (1 til 16) og `value` (anslagsstyrke eller kontrolværdi). `api` kører enhver
kommando i dette dokument. `shell` starter `program` med `args` **uden en shell** (altså ingen
anførselstegn, ingen `&&`, ingen rør: skriv et script, og kald det), med meddelelsen i
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` og `_VALUE`; højst 8 programmer kører på én gang.
Med flere konsoller virker en binding på den konsol, dens meddelelse kom fra; `console`, et navn eller en
nøgle ved siden af `trigger`, sender den til en anden, og `source`, hele nøglen til en konsol, får den til kun at svare
den konsol. `shell`-programmer får navnet i
`OPENSTENTOR_CONSOLE`. `midi.note` sender noder til konsollen, hvilket kun
virker, hvis konsollen er sat til at reagere på MIDI-indgang. En binding, der trykker på en pad eller sender en node,
kører ikke igen inden for 0,4 sekund, så konsollens svar ikke starter den i det uendelige.

### Gøre noget på denne computer

Tre handlinger mere virker på computeren og ikke på konsollen. De skrives af siden Pads (nedenfor) og kan skrives i
hånden:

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

- `sound` afspiller en fil med det program, der afspiller bibliotekets forhåndsvisninger (`pw-play` på Linux, `afplay`
  på macOS, OpenStentor selv på Windows). `output` er navnet på en node i lydsystemet, som `pw-dump` giver det, og er den
  sædvanlige udgang, når det mangler: kun Linux. `volume` er 0 til 100 (100, når det mangler), kun Linux og macOS.
  `mode` er `toggle` (standarden: et tryk starter lyden, næste tryk stopper den), `one_shot` (hvert tryk afspiller den
  fra begyndelsen til enden) eller `hold` (den spiller, mens padden holdes nede: padden skal også sende sin slip, hvad
  en note gør med en note off og en controller med enhver anden værdi end trykkets, eller med 0, når udløseren ikke har
  nogen `value`; den stopper også, når konsollen forsvinder). Flere lyde spiller sammen, højst seksten. En
  fil, afspilleren ikke kan læse (en MP3, for eksempel), konverteres én gang med `ffmpeg`, og kopien gemmes i
  cachemappen.
- `keys` trykker en genvej: modifikatorerne `Ctrl`, `Alt`, `Shift` og `Super`, så én tast, som `F5`, `Space`,
  `Page Down` eller et bogstav. Skrivebordet skal tillade det, se nedenfor.
- `stop_sounds` stopper alle lyde, bindingerne har startet. Den samme handling står i listen i editoren af
  Indstillinger, MIDI-bindinger, som “Stop alle lyde fra denne computer”.

Lyden kommer ud af computeren, ikke af konsollen. For at få den ind i streamen skal du give `output` noden for en kanal
på konsollen (siden Computer viser dem): den når så mixet gennem den fader, der bærer den kanal.

På Linux går tastetryk gennem RemoteDesktop-portalen (`org.freedesktop.portal.RemoteDesktop`), som GNOME og KDE
tilbyder: OpenStentor beder kun om tastaturet, med `persist_mode` 2 (til det trækkes tilbage), og gemmer
gendannelsesnøglen i `keyboard-token` i tilstandsmappen, så skrivebordet kun spørger én gang. Så sender det
tastesymbolerne med `NotifyKeyboardKeysym`, modifikatorerne først og sluppet sidst. Intet trykkes, før personen har
valgt “Tillad tastetryk” i padeditoren. Er tilladelsen trukket tilbage, kan skrivebordet spørge én gang ved et tryk;
afvises det, eller svarer ingen inden for 20 sekunder, glemmes gendannelsesnøglen, og padden tilbyder igen “Tillad
tastetryk”. En genvej, der ikke kan trykkes inden for et sekund, droppes, så den ikke havner i et andet vindue. Kun du
kan læse gendannelsesnøglen. På Windows og macOS og på et
skrivebord uden denne portal gør `keys` ingenting, og siden Pads siger det.

Intet af dette virker, mens OpenStentor ikke kører: bindingerne køres af programmet, som skal køre, i baggrunden, når
vinduet er lukket (Indstillinger, Baggrund, “Bliv ved med at køre i baggrunden”).

### Fra en pad

I editoren af en pad med MIDI-udløser vælger “På denne computer”, hvad padden gør her: intet, afspille en lyd, trykke
en tastaturgenvej, køre en kommando eller en handling i OpenStentor. Valget er en binding i netop denne liste:
editoren finder den binding, hvis udløser svarer på padens meddelelse (padens kanal og nodens eller controllerens
nummer; for en pad uden egen meddelelse controller 0 til 63 på kanal 1, nummereret som padden), og opretter, ændrer
eller fjerner den. Den vises i Indstillinger, MIDI-bindinger, hvor den kan omdøbes eller slettes, og en lyd eller en
genvej gemmes der, som den er. Bindingen har konsollens nøgle i `source`. I en kommandos argumenter står et med
mellemrum mellem lige anførselstegn.

At vælge noget slår aldrig “Kør bindingerne” til: Så længe det er slået fra, siger padden, at den ingenting gør, og hvor
mange andre bindinger der ville køre, med en tast til at slå det til. Et ufuldstændigt valg lader det være, padden
gjorde, og siden siger, hvad det er. “Ingenting” fjerner bindingen, og det kan fortrydes på siden. Enhver anden binding,
som et tryk eller et slip på padden kører, står der også: En, der kun er til denne pad, kan fjernes dér; en til enhver
kanal, enhver værdi af en controller eller, med flere konsoller, enhver konsol ændres kun i Indstillinger.

Når to pads sender den samme meddelelse, eller en pad sender optagetastens (controller 17 på kanal 1, 1 og så 0), siger
editoren det og tilbyder det laveste nummer, som intet andet sender. At bruge det skriver `padTriggerCustom` og `padTriggerControl` for den pad med den samme skrivning som rækkerne
“Egen meddelelse” og “Controller”. En pads binding følger dens meddelelse, når den ændres i editoren, medmindre en anden
pad sender den gamle eller den nye, eller den nye allerede har en binding: Så bliver den på den gamle meddelelse, og
siden siger det med en tast til at fjerne den.

### OBS-scener fra en pad

En pad kan skifte scene i OBS Studio eller starte og stoppe dets optagelse eller stream. OpenStentor taler med WebSocket-serveren i OBS 28 og nyere (Værktøjer, Indstillinger for WebSocket-server; port 4455). I en pads editor tilbyder »Styr OBS« »Skift OBS-scene« samt start og stop af optagelse og stream; bindingerne hedder `obs_scene`, `obs_recording` og `obs_streaming`. Adgangskoden opbevares i OBS, Scener og pads, i en fil, som kun du kan læse, og kommer aldrig i en log. Et problem fortælles kun én gang, og alt dette virker kun, mens OpenStentor kører.

### Kør et program med OBS

Fanen Scener og pads på siden OBS gør konsollen til en lille videomixer: »Styr OBS« holder en forbindelse åben, der følger scener, studietilstand, optagelse, stream og lydindgange. Konsollens videopads kan styre OBS, og en bank af pads kan fungere som scenevælger (bindingerne `obs_switch` og `obs_take`, overgang som klip eller fade). Tally tænder padsene røde for scenen i luften og grønne for forhåndsvisningen. Andre handlinger: `obs_source`, `obs_mute`, `obs_replay`, `obs_screenshot`, `obs_virtual_cam`; en virtuel fader kan følge lydstyrken på en indgang fra -100 til +26 dB. Hver forespørgsel står på den [engelske side](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

## Soundboardet på denne computer

Siden Pads har to sider, “På konsollen” og “På denne computer”. Den anden er et bræt af fliser, der afspiller lyde fra
lydbiblioteket på denne computer: så mange fliser, som du vil, på sider, som du selv navngiver. En flise har et navn,
en farve, en lyd, en lydstyrke og en måde at virke på: Skift (ét tryk afspiller, endnu et stopper), Én gang (hvert
tryk afspiller den fra begyndelsen) eller Hold (den spiller, så længe du holder den nede). En flise, der spiller,
viser, hvor langt den er, og stopper, når du trykker på den igen; Esc, tasten “Stop alle lyde” og den globale
tastaturgenvej med samme navn stopper alt. Filer tilføjer du ved at slippe dem på brættet, fra biblioteket eller fra
en lyd-pad (“Føj til soundboardet” i dens menu, når lyden ligger i biblioteket under samme navn). Fliser flytter du
ved at trække dem eller med Ctrl og piletasterne. En lyd, hvis fil er væk, markeres “Mangler” og kan få en anden.

Udgangen vælges én gang for brættet: systemets sædvanlige udgang eller en kanal på konsollen, som fører lyden ind i
streamen gennem den kanals fader. Der skrives intet til konsollen. Brættet gemmes i `soundboard.json` i datamappen,
skrevet til en midlertidig fil og derefter omdøbt. Det har en `version`; kun en manglende fil er et tomt bræt, en fil,
der ikke kan læses, lades urørt, og en fil med en højere version end den, dette program skriver, vises, så vidt den
kan læses, og overskrives aldrig, så intet, som en nyere version har gemt, går tabt.

En flise kan afspilles af:

- et klik eller et tryk på siden;
- en pad på konsollen: i flisens editor viser “Afspilles af en pad på konsollen” MIDI-udløserpads, og valget er
  bindingen under Indstillinger, MIDI-bindinger, der svarer på padens meddelelse (se Fra en pad), som flisen holder
  ajour, når dens lyd, lydstyrke, måde eller udgangen ændres. Flisen rører kun ved den binding, så længe den er præcis
  den lyd, som flisen lagde i den: hvis padden i mellemtiden gør noget andet, eller bindingen er fjernet under
  Indstillinger, giver flisen slip på padden og siger, hvad padden gør nu. Vælger du en pad, der er “allerede
  indstillet”, erstatter det dens handling, nævner den handling, der forsvinder, og tilbyder “Fortryd”. Flisen husker
  konsollen for sin pad, så en anden konsol aldrig får skrevet det samme nummer; en pad hører til én flise; en
  Hold-flise på en pad, der ikke sender slip, siger det: Lyden ville spille til ende;
- en global tastaturgenvej, i avanceret tilstand: Flisen står så under Indstillinger, Tastaturgenveje, som “Afspil
  NAME på soundboardet”, med den kommando, der gør det samme. Vælg tasterne igen, så skrivebordet spørger om det;
- kommandolinjen og den lokale API: `openstentor sound play NAME`, `sound.play` med `name`. Et ukendt navn er
  `unknown_sound`, et navn, som to fliser deler, er `invalid_params`, en lyd, der er væk, er `failed`, og når
  programmet ikke kører, er `sound play` `not_running` ligesom de andre kommandoer, der har brug for det. En flise,
  der spiller, mens den holdes, spiller til ende, når den bliver bedt om det på denne måde. Over netværket (WebSocket,
  OSC) indeholder fejlene aldrig stien til en fil: En lyd, der er væk, nævnes kun med navnet på sin flise.

En lyd, der blev stoppet (Esc, et slip, `sound.stop`, fjernelse af flisen), mens dens fil stadig blev konverteret,
starter ikke, når konverteringen er færdig. Højst 16 lyde spiller på én gang. En lyd starter aldrig af sig selv, når
programmet åbnes, eller efter en import: Kun et tryk, en pad, en genvej eller en kommando starter en. I
demonstrationstilstand høres intet.

## Skrivebord: beskeder, tastaturgenveje og meddelelsesfeltet

Disse tre lever i programmet, ikke i et program for sig, og de virker kun gennem kommandoerne ovenfor, med de samme
sikringer: der skrives intet til konsollen, som kommandolinjen ikke kunne skrive.

### Beskeder

Indstillinger, Beskeder har en kontakt til hver af dem. Alle er slået til undtagen den sidste.

| Besked | Hvornår | Knap |
|---|---|---|
| Konsol tabt under optagelse | en konsol, der var i gang med at optage, svarer ikke mere | |
| Optagepladsen er næsten fuld | der er mindre end 15 minutters optagelse tilbage, én gang pr. optagelse | |
| Optagelsen er slut | en optagelse slutter: dens længde oplyses | Kopiér den: åbner siden Optagelser ved den nyeste optagelse, kopieringen startes ikke |
| Lang kopi eller eksport færdig | den tog mere end 20 sekunder, og vinduet er ikke forrest | |
| Konsollen er tilbage | konsollen svarer igen, efter at den var væk | |

Reglerne: mens en optagelse kører, taler kun de to første. Der siges intet om det, du lige har gjort i vinduet (en
optagelse, der slutter, eller en kopi, der bliver færdig, mens vinduet er forrest, forbliver tavs), og én hændelse giver
én besked. En konsol, der kun læses igen efter et hik, er ikke »væk«.

Linux og BSD-systemerne bruger skrivebordets tjeneste, `org.freedesktop.Notifications`, som GNOME, KDE og de andre
skriveborde svarer på, og som en Flatpak må kalde (dens manifest tillader det). Windows viser en toast lavet af
PowerShell, under navnet OpenStentor, og macOS bruger `osascript`; ingen af dem viser en knap for nu. Når systemet
afviser, bliver beskeden i vinduet.

### Globale tastaturgenveje

Indstillinger, Tastaturgenveje viser, hvad hver genvej gør:

| Handling | Kommandolinje |
|---|---|
| Start eller stop optagelse | `openstentor record toggle` |
| Tilføj en markør | `openstentor record marker` |
| Mute alt (nødsituation); et andet tryk slår lyden til igen på de kanaler, det mutede | `openstentor mute-all toggle` |
| Mute eller slå lyden til på kanal 1 til 9 | `openstentor channel N mute toggle` |
| Tryk på pad 1 til 8 i den viste bank | `openstentor pad shown N` |
| Lyt til kanal 1 til 6 | `openstentor channel N listen toggle` |

Mute alt husker for hver konsol de kanaler, det muter. Så længe nogle af dem stadig er mutet, slår det næste tryk
lyden til på dem og intet andet: en kanal, du selv har mutet, forbliver mutet, og en, du har åbnet siden, mutes ikke
igen. Har du selv mutet alle kanaler, gør et tryk ingenting. Kommandoen har ikke den hukommelse: når alle kanaler er
mutet, slår `mute-all toggle` lyden til på dem alle.

Først er ingen tast sat, og OpenStentor vælger aldrig en. Hvor skrivebordet tilbyder portalen GlobalShortcuts (GNOME
48 og nyere, KDE, under Wayland og ofte under X11), registrerer knappen »Vælg taster« genvejene, og skrivebordet viser
sin egen dialog, hvor du vælger hver tast. Skrivebordet husker dem, og når de er valgt, registreres de igen ved hver
start. Et tastetryk er én handling, også selv om vinduet har fokus og hører det med: den samme handling, der høres to
gange inden for 0,4 s, udføres én gang, og en tast, der holdes nede, virker én gang. Når portalen starter igen,
registreres genvejene igen; når skrivebordet afslutter dem, siger vinduet og indstillingerne det.

På Windows, macOS og skriveborde uden portalen sætter OpenStentor endnu ingen genvej selv. Siden siger det og giver den
præcise kommando for hver handling med en knap, Kopiér: knyt den til en tast i dit systems tastaturindstillinger. Med en
Flatpak er kommandoen `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### Ikonet i meddelelsesfeltet

Så længe programmet bliver i baggrunden (Indstillinger, Baggrund), er dets ikon en rød skive, mens en optagelse kører,
en orange, når alle kanaler er mutet, og en grå, når en konsol er væk; værktøjstippet siger det på dit sprog. Menuen
rummer tilstanden, Start optagelse eller Stop optagelsen, Mute alt eller Slå kanalerne til igen, Tilføj en markør, Vis
OpenStentor og Afslut.

GNOME tegner intet sådant ikon uden sin udvidelse »AppIndicator and KStatusNotifierItem Support«. Når ingen findes,
siger Indstillinger det, og når vinduet lukkes, afsluttes programmet i stedet for at gemme sig i et meddelelsesfelt, der
aldrig dukker op.

Til billeder tager `OPENSTENTOR_DESKTOP_STATE` ord i demotilstand: `shortcuts-bound` (eksempeltaster), `shortcuts-none`
(ingen portal), `shortcuts-failed`, `notifications-none`; tilstandene `tray-gnome` og `tray-ok` i Indstillinger kommer
med `--state`. En demonstration sender aldrig en besked til skrivebordet og registrerer aldrig en genvej hos det.

## Indstillinger

| Nøgle | Standard | Betydning |
|---|---|---|
| `api_socket` | `true` | den lokale socket (og kun én kørende udgave) |
| `bridge_listen` | `"127.0.0.1"` | adresse for WebSocket- og OSC-broerne |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | WebSocket-bro |
| `websocket_origins` | `[]` | oprindelser for websider, der tillades ud over localhost |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | OSC-bro |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | MIDI-bindinger |
| `keep_in_background`, `start_hidden` | `false`, `false` | når vinduet lukkes, kører programmet videre (ikon i meddelelsesfeltet, Linux); åbn uden et vindue |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` for de første fire, `false` | de fem beskeder |
| `shortcuts_chosen` | `false` | de globale genveje er valgt én gang: portalen spørges om dem ved hver start |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | adfærd under test, se nedenfor |

Programmets side Indstillinger redigerer alle disse, tager dem i brug med det samme (ingen genstart),
viser tokenet, når du beder om det, kopierer det eller erstatter det, og har en editor til MIDI-bindingerne med
en knap, »Lær«, der aflæser udløseren fra et tryk på en pad. `physical_level` (standard `false`) slår
den adfærd til, der er under test, og som sætter fysiske kanalers niveau; det viste sig at afbryde
lyden på en rigtig konsol, så lad den være slået fra, medmindre du hjælper med at teste den. `restore` gør det muligt at skrive et gemt show
tilbage, `board_import` gør det muligt for en boardfil at erstatte pads, og `unused_files` gør det muligt at slette lyde
fra konsollen. De tre er kun prøvet på en simuleret konsol: gem dit show på
selve konsollen, før du slår en af dem til.

En bro, der ikke kan starte (porten er optaget, forkert adresse), meldes i terminalen, og
programmet bliver ved med at køre.

## Sikkerhed

- Socketen oprettes i din kørselsmappe med tilstanden 0600, og bruger-id'et på hver
  proces, der forbinder, kontrolleres, så kun dine egne programmer kan bruge den. Ethvert program, der kører som
  dig, kan derfor styre konsollen: det er meningen med grænsefladen.
- Forladte sockets efter et nedbrud erstattes; en socket, der svarer, erstattes aldrig.
- Netværksbroerne er **slået fra som standard** og bundet til localhost. Hvis du sætter `bridge_listen` til
  en anden adresse, kræver WebSocket stadig sit token, og OSC har slet ingen godkendelse:
  enhver, der kan nå UDP-porten, kan trykke på dine pads. Brug kun OSC på et netværk, du stoler på.
- Shell-kommandoer kommer kun fra bindingerne i din egen indstillingsfil. Ingen metode i nogen
  grænseflade, lokal eller over netværk, kan oprette, ændre eller køre en.
- Udviklingsadgang (`raw.*`) kræver den lokale socket og et udtrykkeligt `unsafe: true` (`--unsafe`).
  Adgangsoplysninger (Wi-Fi, konti) er aldrig en del af de almindelige svar; et gemt show udelader dem,
  medmindre du beder om `include_credentials`.
- Forespørgsler har en størrelsesgrænse, og langsomme klienter afbrydes; der er ingen grænse for antallet, så giv
  ikke tokenet til et program, du ikke stoler på.
- Doken til OBS er slået fra som standard og lytter kun på `127.0.0.1`. Dens adresse bærer en hemmelighed for sig, adskilt fra API-tokenet og de parrede telefoner: siden og dens WebSocket afviser en manglende eller forkert hemmelighed (401), en anden `Host` end `127.0.0.1:<port>` eller `localhost:<port>` og en anden `Origin` end deres egen (403), og de når kun de metoder og emner, der står ovenfor under OBS. Den, der har adressen, kan trykke på dine pads og dokens taster fra denne computer, så del den ikke. «Ny adresse» erstatter den og afbryder de åbne dokker.
